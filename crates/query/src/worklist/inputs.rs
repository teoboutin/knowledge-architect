//! The inputs `--out` and `--titles` both take, and the refusals both apply before they write:
//! the output directory, the planned files and the Components the work touches, and the files of
//! the work with the words they take from the bound. Both writing modes apply the same refusals,
//! so a change to one is read once for both, here, apart from the `--out` writer of
//! `path@query@src/worklist/write.rs`, which changes for reasons of its own.

use super::format::WORK_FILE;
use crate::model::declared::Components;
use crate::Manifest;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// The directory a work list or a title listing is written into, as an absolute path, and the
/// project's root, by its real path; or `Err` refusing a directory inside the project, whose files
/// the walk would read, and one that exists and holds anything.
pub(super) fn output_dir(manifest: &Manifest, dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let dir = absolute(dir)?;
    let root = manifest
        .root()
        .canonicalize()
        .unwrap_or_else(|_| manifest.root().to_path_buf());
    if dir.starts_with(&root) || dir.starts_with(manifest.root()) {
        return Err(format!(
            "{} is inside the project, whose walk would read the files written there: give a \
             directory outside {}. Nothing was written.",
            dir.display(),
            root.display()
        ));
    }
    if dir.exists() {
        let empty = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}. Nothing was written.", dir.display()))?
            .next()
            .is_none();
        if !empty {
            return Err(format!(
                "{} exists and is not empty: give a new or empty directory. Nothing was written.",
                dir.display()
            ));
        }
    }
    Ok((dir, root))
}

/// The planned files, project-relative, each once in the order first given, and the Components
/// the work touches by name, per [`touched_components`]; or `Err` refusing a Component named that
/// is none, and a planned file outside the project, whose real root is `root`, or whose path holds
/// a line break, which `listing`, the file that lists each planned file on a line, cannot hold.
pub(super) fn touched(
    manifest: &Manifest,
    root: &Path,
    planned: &[PathBuf],
    named: &[String],
    listing: &str,
) -> Result<(Vec<PathBuf>, BTreeSet<String>), String> {
    let components = manifest.components();
    for name in named {
        if !components.all().iter().any(|c| &c.name == name) {
            return Err(format!(
                "--component {name}: no Component of the project has that name: give a \
                 Component's name as a reference names it, one of {}. Nothing was written.",
                components
                    .all()
                    .iter()
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let resolved = planned
        .iter()
        .map(|path| Ok((path.clone(), absolute(path)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let files = planned_relative(&[root, manifest.root()], &resolved, listing)?;
    let touched = touched_components(&components, &files, named);
    Ok((files, touched))
}

/// The planned files, each given as typed and by its real path, made relative to the project's
/// root, which `roots` spells by its real path and by the path the manifest was read at: each once,
/// in the order first given, the root itself spelled `.`, as a file of the snapshot's account
/// names something; or `Err` refusing the first whose path holds a line break, which `listing`, the
/// file that lists each planned file on a line, cannot hold, or that is outside the project, since
/// no Component holds it.
pub(super) fn planned_relative(
    roots: &[&Path],
    resolved: &[(PathBuf, PathBuf)],
    listing: &str,
) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    for (given, real) in resolved {
        refuse_a_line_break("the planned file", real, listing)?;
        let Some(rel) = roots.iter().find_map(|root| real.strip_prefix(root).ok()) else {
            return Err(format!(
                "the planned file {}: it is outside the project, so no Component holds it: give \
                 a file of the project, existing or to be created. Nothing was written.",
                given.display()
            ));
        };
        let rel = if rel.as_os_str().is_empty() {
            Path::new(".")
        } else {
            rel
        };
        if !files.iter().any(|p| p == rel) {
            files.push(rel.to_path_buf());
        }
    }
    Ok(files)
}

/// The Components a work touches, by name: for each planned file, project-relative, the deepest
/// Component whose directory holds it and every Component enclosing that one, the root included;
/// and each Component `named`, alone, per `design@query@seeded-selection`.
pub(super) fn touched_components(
    components: &Components,
    planned: &[PathBuf],
    named: &[String],
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = named.iter().cloned().collect();
    for file in planned {
        let deepest = components.owning(file);
        out.extend(
            components
                .all()
                .iter()
                .filter(|c| deepest.path.starts_with(&c.path))
                .map(|c| c.name.clone()),
        );
    }
    out
}

/// Each file of the work, by the real path `absolute` gives it, and its text, in the order given,
/// a file given twice included; or `Err` refusing the first that cannot be read, or whose path
/// holds a line break, which `work.txt` cannot list.
pub(super) fn read_work(work: &[PathBuf]) -> Result<Vec<(PathBuf, String)>, String> {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for path in work {
        let text = std::fs::read_to_string(path).map_err(|e| {
            format!(
                "the file of the work {}: {e}. Nothing was written.",
                path.display()
            )
        })?;
        let real = absolute(path)?;
        refuse_a_line_break("the file of the work", &real, WORK_FILE)?;
        files.push((real, text));
    }
    Ok(files)
}

/// What the work weighs, given each of its files by its real path and its text, in the order
/// given: the real paths, each once, in the order first given; the words of the files so kept; and
/// the words of `bound` they leave.
///
/// Every agent reads the work beside its entries, so its words come out of every agent's bound. A
/// work longer than the bound leaves none, and every group then goes to an agent alone. A file
/// given twice, or by a relative and an absolute spelling, is one file of the work, since both
/// give one real path: it is counted and listed once.
pub(super) fn work_load(files: &[(PathBuf, String)], bound: usize) -> (Vec<PathBuf>, usize, usize) {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut words = 0;
    for (real, text) in files {
        if paths.contains(real) {
            continue;
        }
        words += text.split_whitespace().count();
        paths.push(real.clone());
    }
    (paths, words, bound.saturating_sub(words))
}

/// The directory as an absolute path, its `.` and `..` segments resolved without touching the
/// filesystem, since it may not exist yet.
pub(super) fn absolute(dir: &Path) -> Result<PathBuf, String> {
    let joined = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| format!("cannot read the working directory: {e}"))?
            .join(dir)
    };
    let mut out = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    // The deepest existing ancestor is compared by its real path, so a link into the project, the
    // directory itself or any parent of it, is seen; the segments below it do not exist yet.
    let mut existing = out.clone();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        match (existing.file_name(), existing.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name.to_os_string());
                existing = parent.to_path_buf();
            }
            _ => break,
        }
    }
    let mut real = existing.canonicalize().unwrap_or(existing);
    for name in rest.into_iter().rev() {
        real.push(name);
    }
    Ok(real)
}

/// Refuse a path `work.txt` or the snapshot would write that holds a line break, named as `what`,
/// the file that would list it being `file`.
///
/// Both files are one line per item, a path being the rest of its line, and are read as they are
/// by the searchers, the reviewers and the session as well as by `--verify` and `--left-out`: a
/// line break in a path would end its line early, and an escaped form would give a reader a path
/// that names no file unless it undoes the escape. So such a path is refused before anything is
/// written, where an escape would be owed by every reader.
pub(super) fn refuse_a_line_break(what: &str, path: &Path, file: &str) -> Result<(), String> {
    if path.as_os_str().to_string_lossy().contains(['\n', '\r']) {
        return Err(format!(
            "{what} {}: its path holds a line break, which `{file}` cannot list, one item per \
             line. Nothing was written.",
            path.display()
        ));
    }
    Ok(())
}
