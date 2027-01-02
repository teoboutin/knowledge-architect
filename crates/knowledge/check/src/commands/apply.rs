//! Writes generated files to the working tree or to Git's index.
//!
//! An extension can request a fix. We therefore admit one only if its path is listed as generated
//! and its text is what the generator computed, and we validate the whole set before the first
//! write. See `design@check@fix-scope`.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use super::FixedFile;
use crate::model::{slashed, Fix};

/// Where `apply` writes. A command chooses it, and a [`Fix`] never names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// The files under the project's root.
    WorkingTree,
    /// The entries of git's index, in one locked write, per `design@check@generate-staged-writes-only-the-index`.
    Index,
}

#[derive(Debug, Default)]
pub(crate) struct Listed {
    /// Each generated file with the text its generator computed. A fix may write nothing else.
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

/// What was written, in order, and the reason if a write failed part-way.
#[derive(Debug, Default)]
pub(crate) struct Applied {
    pub done: Vec<FixedFile>,
    pub failure: Option<String>,
}

/// Writes or removes the files that `fixes` name, in the order of `listed`.
///
/// # Errors
///
/// Nothing was written when this returns an error, which is the path of the refused fix and the
/// message. It does so in these cases:
/// - a path is reserved for the project, is not listed for that kind of fix, or is not plain, being
///   empty, absolute or holding a `..` or `.`;
/// - a text differs from the one the generator computed;
/// - in the working tree, the destination cannot be inspected, is a link, lies behind a link or below
///   a file, has another hard link or is no regular file.
///
/// A write that fails later is in [`Applied::failure`]. So is a destination that the index refuses.
pub(crate) fn apply(
    root: &Path,
    fixes: &[&Fix],
    listed: &Listed,
    destination: Destination,
) -> Result<Applied, (PathBuf, String)> {
    // Every admitted fix for a path asks for the same thing, so the map drops no contradictory one.
    let mut paths = BTreeMap::new();
    for fix in fixes {
        admitted(fix, listed).map_err(|why| (fix.path().to_path_buf(), why))?;
        paths.insert(fix.path(), *fix);
    }
    match destination {
        Destination::WorkingTree => {
            for path in paths.keys() {
                refuse_a_link(root, path).map_err(|why| (path.to_path_buf(), why))?;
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
    // An extension could declare one of the project's own files as its output, so being listed as
    // generated is not enough. Many disks ignore case, so we compare the path in lowercase. Write
    // each name below in lowercase too, or it protects nothing.
    let folded = path.as_os_str().to_ascii_lowercase();
    let lower = Path::new(&folded);
    let handbook_page = listed.handbook && crate::model::handbook::published(path);
    if (!handbook_page && crate::model::handbook::shadows_published(path))
        || lower.iter().any(|part| part == ".git")
        || [
            ".knowledge-architect/handbook-src",
            ".knowledge-architect/history",
            ".gitignore",
            "knowledge-architect.toml",
            ".knowledge-architect/local.md",
            ".knowledge-architect/worktrees",
        ]
        .iter()
        .any(|protected| lower.starts_with(protected))
    {
        return Err(format!("{}: reserved project path. Inspect the generator declaration before retrying. Nothing was written.", slashed(path)));
    }
    // Paths compare by component, so the separator does not matter on Windows.
    if matches!(fix, Fix::Remove { .. }) && listed.retired.iter().any(|rel| rel == path) {
        return Ok(());
    }
    let expected = listed.generated.iter().find(|(rel, _)| rel == path);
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

/// Refuses a link on the way to the destination, because the write would land elsewhere, and a file
/// with a second name, because replacing it would separate the two. Another process can still swap a
/// file afterwards, so nobody else may use the checkout while we write.
///
/// On Windows, `0x400` is `FILE_ATTRIBUTE_REPARSE_POINT`, which symbolic links and junctions carry.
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
            // Another process that replaces the file at this instant can show zero links. The
            // message about several names is then wrong. Nobody has met it.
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

// Replaces a file in one step, so a write that fails leaves the old one whole. A file cut short can
// lose its first line, and the next run would take it for handwritten and refuse to replace it. The
// temporary file sits beside the other because a rename works only within one file system.
fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension(format!("klarch-{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&temporary)?;
    let result = file
        .write_all(text.as_bytes())
        .and_then(|()| match std::fs::metadata(path) {
            Ok(old) => file.set_permissions(old.permissions()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        });
    drop(file);
    let result = result.and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

/// Writes in the working tree, in the order of `listed`, and stops at the first failure. Files are
/// removed last, so that a failed write leaves the retired ones in place.
fn into_working_tree(root: &Path, paths: &BTreeMap<&Path, &Fix>, listed: &Listed) -> Applied {
    let mut applied = Applied::default();
    for (rel, _) in &listed.generated {
        let Some(Fix::Write { text, .. }) = paths.get(rel.as_path()) else {
            continue;
        };
        let publish = || {
            if listed.handbook && crate::model::handbook::published(rel) {
                if let Some(parent) = rel.parent() {
                    std::fs::create_dir_all(root.join(parent))?;
                }
            }
            replace(&root.join(rel), text)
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
