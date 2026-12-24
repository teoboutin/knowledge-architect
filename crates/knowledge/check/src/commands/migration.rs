//! Conversions of an older layout that a tool can do without judging anything.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::model::slashed;
use crate::{Manifest, Model};

/// Committed listings can be recovered from Git. Preserve local changes.
#[derive(Debug, Default)]
pub struct RegisterMigration {
    /// Whether verified files were removed.
    pub applied: bool,
    /// Files eligible for removal in preview, or successfully removed on application.
    pub verified: BTreeSet<PathBuf>,
    /// Files needing attention, including failures after a partial application.
    pub retained: BTreeMap<PathBuf, String>,
}

/// Preview or apply the retirement of register indexes in the working tree.
///
/// # Errors
///
/// An invalid declaration or unreadable project prevents identifying candidate files.
/// Once conversion starts, report every individual failure with the other results.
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
    // Status paths are relative to the repository even for a nested project.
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
