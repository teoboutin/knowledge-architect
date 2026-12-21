//! Write only generated files with the exact bytes computed for this tree.
//! Validate the whole set before writing, including fixes from extensions.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use super::FixedFile;
use crate::model::{slashed, Fix};

/// Where `apply` writes. A command chooses it, and a [`Fix`] never names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// The files under the project's root.
    WorkingTree,
    /// The entries of git's index, in one locked write, per `design@check@index-staged-write`.
    Index,
}

#[derive(Debug, Default)]
pub(crate) struct Listed {
    /// The generated files, each with the bytes its generator computed over the tree, which a fix
    /// may write and no other.
    pub generated: Vec<(PathBuf, String)>,
    pub retired: Vec<PathBuf>,
    handbook: bool,
}

pub(super) fn owned(manifest: &crate::Manifest, rel: &Path) -> bool {
    crate::model::handbook::classify(manifest, rel) == Some(crate::model::handbook::Kind::Generated)
}
impl Listed {
    pub(super) fn new(
        manifest: &crate::Manifest,
        inputs: &crate::check::Inputs,
        generated: &[(PathBuf, String)],
    ) -> Self {
        Self {
            generated: generated.to_vec(),
            retired: crate::check::handbook::retired(
                manifest,
                inputs,
                generated.iter().map(|(rel, _)| rel),
            ),
            handbook: manifest.handbook(),
        }
    }
}

/// What `apply` did: each file written, in the order it did, and the failure that
/// stopped it part-way, which names the path and the system's or git's reason.
#[derive(Debug, Default)]
pub(crate) struct Applied {
    pub done: Vec<FixedFile>,
    pub failure: Option<String>,
}

/// Write generated files in the order the caller listed them.
///
/// # Errors
///
/// Returns the refusal, with nothing written, of a fix whose path is absolute, holds a `..` or a
/// `.` component, or is no listed file of the fix's kind, of two different fixes for one file, of a
/// path one component of which is a symbolic link in the working tree, which a write would follow
/// out of the project. A write that fails after
/// the checks is no error: it is the [`Applied`]'s failure, beside what was done before it.
pub(crate) fn apply(
    root: &Path,
    fixes: &[&Fix],
    listed: &Listed,
    destination: Destination,
) -> Result<Applied, String> {
    // Every admitted fix for a path has the same generator bytes.
    // Two contradictory requests therefore cannot both pass admission.
    let mut paths = BTreeMap::new();
    for fix in fixes {
        admitted(fix, listed)?;
        paths.insert(fix.path(), *fix);
    }
    match destination {
        Destination::WorkingTree => {
            for path in paths.keys() {
                refuse_a_link(root, path)?;
            }
            Ok(into_working_tree(root, &paths, listed))
        }
        Destination::Index => {
            let staged: Vec<(PathBuf, String)> = listed
                .generated
                .iter()
                .filter_map(|(rel, _)| match paths.get(rel.as_path()) {
                    Some(Fix::Write { text, .. }) => Some((rel.clone(), text.clone())),
                    _ => None,
                })
                .collect();
            let mut applied = Applied::default();
            let remove = listed
                .retired
                .iter()
                .filter(|rel| paths.contains_key(rel.as_path()))
                .cloned()
                .collect::<Vec<_>>();
            match crate::git::stage_edition(root, &staged, &remove) {
                Ok(()) => applied.done.extend(
                    staged
                        .into_iter()
                        .map(|(rel, _)| FixedFile::Regenerated(rel))
                        .chain(remove.into_iter().map(FixedFile::Retired)),
                ),
                Err(e) => applied.failure = Some(e.to_string()),
            }
            Ok(applied)
        }
    }
}

fn admitted(fix: &Fix, listed: &Listed) -> Result<(), String> {
    let path = fix.path();
    let plain = path.components().all(|c| matches!(c, Component::Normal(_)));
    if !plain || path.as_os_str().is_empty() {
        return Err(format!(
            "{}: a fix names a file by a plain path under the project's root, with no `..`, no \
             `.` and no root; nothing was written",
            slashed(path)
        ));
    }
    // A generation declaration cannot confer ownership of the project's
    // entry, configuration or private data. Check both destinations here.
    let folded = path.as_os_str().to_ascii_lowercase();
    let lower = Path::new(&folded);
    let handbook_page = listed.handbook
        && (path == Path::new("AGENTS.md") || path.starts_with(crate::model::handbook::OUTPUT));
    if (!handbook_page
        && (lower.starts_with("agents.md") || lower.starts_with(crate::model::handbook::OUTPUT)))
        || lower.iter().any(|part| part == ".git")
        || [
            ".knowledge-architect/handbook-src",
            ".knowledge-architect/history",
            ".gitignore",
            "knowledge-architect.toml",
            ".knowledge-architect/local.md",
            ".knowledge-architect/methodology.toml",
            ".knowledge-architect/state",
            ".knowledge-architect/worktrees",
        ]
        .iter()
        .any(|protected| lower.starts_with(protected))
    {
        return Err(format!("{}: reserved project path. Inspect the generator declaration before retrying. Nothing was written.", slashed(path)));
    }
    // Compared component by component, so a listed path matches the same path spelled with the
    // system's other separator on Windows.
    if matches!(fix, Fix::Remove { .. }) && listed.retired.iter().any(|rel| rel == path) {
        return Ok(());
    }
    let expected = listed
        .generated
        .iter()
        .find(|(rel, _)| rel.components().eq(path.components()));
    if let (Fix::Write { text, .. }, Some((_, expected))) = (fix, expected) {
        if expected == text {
            return Ok(());
        }
        return Err(format!(
            "{}: a fix writes bytes other than those its generator computes over the tree, \
             so it is refused; nothing was written",
            slashed(path)
        ));
    }
    Err(format!(
        "{}: `--fix` writes only listed generated files; nothing was written",
        slashed(path)
    ))
}

/// Check every destination before the first write. The checkout must remain
/// exclusive throughout. A hard-linked output would truncate its other names.
fn refuse_a_link(root: &Path, rel: &Path) -> Result<(), String> {
    let mut at = root.to_path_buf();
    for component in rel.components() {
        at.push(component);
        let meta = match at.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) => return Err(format!("cannot inspect {}: {e}", at.display())),
        };
        #[cfg(windows)]
        let redirected = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
        #[cfg(not(windows))]
        let redirected = meta.is_symlink();
        if redirected {
            return Err(format!(
                "{} is a symbolic link or redirect. Inspect the destination before retrying.",
                at.display()
            ));
        }
        if at != root.join(rel) && !meta.is_dir() {
            return Err(format!("expected a directory at {}", at.display()));
        }
        if at == root.join(rel) {
            if !meta.is_file() {
                return Err(format!("expected a regular file at {}", at.display()));
            }
            #[cfg(unix)]
            let links = std::os::unix::fs::MetadataExt::nlink(&meta);
            #[cfg(windows)]
            let links = std::fs::File::open(&at)
                .and_then(winapi_util::file::information)
                .map_err(|e| format!("cannot inspect {}: {e}", at.display()))?
                .number_of_links();
            #[cfg(any(unix, windows))]
            if links != 1 {
                return Err(format!(
                    "{} has multiple names. Inspect the hard links before retrying.",
                    at.display()
                ));
            }
        }
    }
    Ok(())
}

// Publish one complete page at a time. Never truncate a previously
// readable entry point if the new content cannot be written in full.
fn replace_page(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension(format!("klarch-{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&temporary)?;
    let result = file.write_all(text.as_bytes());
    drop(file);
    let result = result.and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

/// Write in the working tree, in the order of `listed`, stopping at the first failure.
fn into_working_tree(root: &Path, paths: &BTreeMap<&Path, &Fix>, listed: &Listed) -> Applied {
    let mut applied = Applied::default();
    for (rel, _) in &listed.generated {
        let Some(Fix::Write { text, .. }) = paths.get(rel.as_path()) else {
            continue;
        };
        let publish = || {
            if listed.handbook && rel.starts_with(crate::model::handbook::OUTPUT) {
                if let Some(parent) = rel.parent() {
                    std::fs::create_dir_all(root.join(parent))?;
                }
            }
            if listed.handbook
                && (rel.starts_with(crate::model::handbook::OUTPUT)
                    || rel == Path::new("AGENTS.md"))
            {
                replace_page(&root.join(rel), text)
            } else {
                std::fs::write(root.join(rel), text)
            }
        };
        if let Err(e) = publish() {
            applied.failure = Some(format!("{}: {e}", slashed(rel)));
            return applied;
        }
        applied.done.push(FixedFile::Regenerated(rel.clone()));
    }
    for rel in &listed.retired {
        if !matches!(paths.get(rel.as_path()), Some(Fix::Remove { .. })) {
            continue;
        }
        if let Err(e) = std::fs::remove_file(root.join(rel)) {
            applied.failure = Some(format!("{}: {e}", slashed(rel)));
            return applied;
        }
        applied.done.push(FixedFile::Retired(rel.clone()));
    }
    applied
}
