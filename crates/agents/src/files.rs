//! Named outputs and voluntary supplements live apart from the checkout.
//! Like the rest of the lease, scratch assumes cooperative local processes.
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

/// A file the assignment expects in the attempt's scratch space.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OutputFile {
    /// Scratch-relative destination.
    pub path: PathBuf,
    /// Starter content, superseded by a selected earlier draft.
    pub template: Option<Vec<u8>>,
    /// Exact invocation offered to the worker for local validation.
    pub check: String,
}

/// A collector preserves the submitted bytes even when evaluation fails.
#[derive(Debug)]
pub struct Draft<T> {
    /// Original submission.
    pub bytes: Vec<u8>,
    /// Independent result of validating these bytes against the assignment.
    pub verdict: Result<T, Vec<String>>,
}

fn plain(path: &Path) -> Result<fs::Metadata, String> {
    let metadata = path
        .symlink_metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    #[cfg(windows)]
    let redirected = {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let redirected = metadata.is_symlink();
    if redirected {
        return Err(format!("redirected output: {}", path.display()));
    }
    Ok(metadata)
}

fn directory(path: &Path) -> Result<(), String> {
    if plain(path)?.is_dir() {
        Ok(())
    } else {
        Err(format!("expected directory: {}", path.display()))
    }
}

fn content(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let meta = plain(path)?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(format!(
            "expected a plain file of at most {limit} bytes at {}",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| {
            f.take((limit as u64).saturating_add(1))
                .read_to_end(&mut bytes)
        })
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 != meta.len() {
        return Err(format!("file size changed: {}", path.display()));
    }
    Ok(bytes)
}

impl OutputFile {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.check.trim().is_empty()
            || self.path.file_name().is_none()
            || self.path.starts_with("supplements")
            || self
                .path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err("give an output path inside scratch and its local check command".into());
        }
        Ok(())
    }

    fn destination(&self, scratch: &Path, create: bool) -> Result<PathBuf, String> {
        directory(scratch)?;
        self.validate()?;
        let mut path = scratch.to_owned();
        let mut parts = self.path.components().peekable();
        while let Some(part) = parts.next() {
            path.push(part);
            if parts.peek().is_some() {
                if create {
                    match fs::create_dir(&path) {
                        Ok(()) => (),
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                        Err(e) => return Err(format!("{}: {e}", path.display())),
                    }
                }
                directory(&path)?;
            }
        }
        Ok(path)
    }

    /// Prepare a fresh destination. Supplying an earlier draft copies its
    /// bytes without editing the earlier attempt.
    ///
    /// # Errors
    /// Missing command, unsafe destination, collision or write failure.
    pub fn prepare(&self, scratch: &Path, earlier: Option<&[u8]>) -> Result<(), String> {
        let path = self.destination(scratch, true)?;
        if let Some(bytes) = earlier.or(self.template.as_deref()) {
            fs::File::create_new(&path)
                .and_then(|mut file| file.write_all(bytes))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        } else {
            match path.symlink_metadata() {
                Ok(_) => return Err(format!("output already exists: {}", path.display())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Ok(())
    }

    /// Reapply the operation's own validator to what was actually submitted.
    ///
    /// # Errors
    /// A missing, unsafe or oversized file has no complete bytes to judge.
    pub fn collect<T>(
        &self,
        scratch: &Path,
        limit: usize,
        validate: impl FnOnce(&[u8]) -> Result<T, Vec<String>>,
    ) -> Result<Draft<T>, String> {
        let bytes = content(&self.destination(scratch, false)?, limit)?;
        Ok(Draft {
            verdict: validate(&bytes),
            bytes,
        })
    }
}

/// Voluntarily offered evidence. Never execute collected files automatically.
#[derive(Debug, Default)]
pub struct Supplements {
    /// Names relative to the supplements directory, in lexical order.
    pub files: std::collections::BTreeMap<PathBuf, Vec<u8>>,
    /// Incomplete collection does not invalidate a worker's text answer.
    pub gaps: Vec<String>,
}

impl Supplements {
    /// Collect only the dedicated output tree. Hidden files and Cargo targets
    /// stay local. The caller budgets total bytes and directory entries visited.
    pub fn collect(scratch: &Path, mut bytes: usize, mut entries: usize) -> Self {
        let mut out = Self::default();
        let root = scratch.join("supplements");
        if let Err(e) = directory(scratch) {
            out.gaps.push(e);
            return out;
        }
        if root
            .symlink_metadata()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            return out;
        }
        let mut dirs = vec![PathBuf::new()];
        while let Some(rel) = dirs.pop() {
            let dir = root.join(&rel);
            if let Err(e) = directory(&dir) {
                out.gaps.push(e);
                continue;
            }
            let children = match fs::read_dir(&dir) {
                Ok(items) => items,
                Err(e) => {
                    out.gaps.push(format!("{}: {e}", dir.display()));
                    continue;
                }
            };
            for child in children {
                if entries == 0 {
                    out.gaps.push("supplement entry limit reached".into());
                    return out;
                }
                entries -= 1;
                let child = match child {
                    Ok(item) => item,
                    Err(e) => {
                        out.gaps.push(e.to_string());
                        continue;
                    }
                };
                let name = child.file_name();
                if name.to_string_lossy().starts_with('.') || name.eq_ignore_ascii_case("target") {
                    continue;
                }
                let path = child.path();
                let key = rel.join(name);
                match plain(&path) {
                    Ok(meta) if meta.is_dir() => dirs.push(key),
                    Ok(_) => match content(&path, bytes) {
                        Ok(data) => {
                            bytes -= data.len();
                            out.files.insert(key, data);
                        }
                        Err(e) => out.gaps.push(e),
                    },
                    Err(e) => out.gaps.push(e),
                }
            }
        }
        out
    }
}
