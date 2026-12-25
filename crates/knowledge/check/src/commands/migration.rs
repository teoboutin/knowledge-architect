//! Convert an older layout where no judgement is needed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::model::slashed;
use crate::{Manifest, Model};

/// What became of the generated listings that registers had up to version 0.12.
#[derive(Debug, Default)]
pub struct RegisterMigration {
    /// Whether the run was asked to remove files, and not only to preview.
    pub applied: bool,
    /// The files that were removed, or that `apply` would remove.
    pub verified: BTreeSet<PathBuf>,
    /// The files left in place, each with the reason. A removal that failed is here too.
    pub retained: BTreeMap<PathBuf, String>,
}

/// Find the old listings of registers, and remove them if `apply` is set.
///
/// Only a file that Git can restore is removed. One that is untracked, changed or hidden from `git
/// status` is kept and reported.
///
/// # Errors
///
/// When the manifest has findings, or when the project or Git's status cannot be read. Nothing has
/// been removed then. A removal that fails is no error. It is in [`RegisterMigration::retained`].
pub fn migrate_registers(
    manifest: &Manifest,
    checker: &[&Path],
    apply: bool,
) -> Result<RegisterMigration, String> {
    if !manifest.complaints().is_empty() {
        return Err("resolve the manifest findings from check before migrating registers".into());
    }
    let model =
        Model::build(manifest, checker).map_err(|e| format!("cannot read the project: {e}"))?;
    let root = manifest.root();
    // Git's status names paths from the top of the repository, which can be above the project.
    let prefix = crate::git::worktree_prefix(root).map_err(|e| e.to_string())?;
    let mut protected = crate::git::worktree_clean(root).map_err(|e| e.to_string())?;
    protected.extend(crate::git::hidden_index_entries(root).map_err(|e| e.to_string())?);
    let protected: BTreeSet<_> = protected.into_iter().collect();
    let mut report = RegisterMigration {
        applied: apply,
        ..Default::default()
    };
    let reserved = crate::model::generated::register_index_paths(manifest, model.listing());
    for path in reserved {
        if !model.listing().iter().any(|p| p.starts_with(&path)) {
            continue;
        }
        let name = format!("{prefix}{}", slashed(&path));
        if model.untracked().contains(&path) || protected.contains(name.as_bytes()) {
            report
                .retained
                .insert(path, "uncommitted or hidden from Git status".into());
            continue;
        }
        match retire_index(root, &path, apply) {
            Ok(()) => {
                report.verified.insert(path);
            }
            Err(reason) => {
                report.retained.insert(path, reason);
            }
        }
    }
    Ok(report)
}

fn retire_index(root: &Path, path: &Path, apply: bool) -> Result<(), String> {
    let mut file = root.to_path_buf();
    for part in path.components() {
        let std::path::Component::Normal(name) = part else {
            return Err("unexpected register path".into());
        };
        file.push(name);
        let metadata = file.symlink_metadata().map_err(|e| e.to_string())?;
        if metadata.is_symlink() {
            return Err("symbolic link in register path".into());
        }
    }
    if !file.is_file() {
        return Err("expected a regular file".into());
    }
    if apply {
        std::fs::remove_file(file).map_err(|e| e.to_string())?;
    }
    Ok(())
}
