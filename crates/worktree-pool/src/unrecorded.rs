//! Feature rollback protects unexpected changes. A slot instead has a
//! disposable checkout whose identity and private paths must be verified.

use crate::pool::Pool;
use knowledge_architect_git::{git_path, tracked_differs_from_head};
use std::{io, path::Path};

/// Status and ordinary worktree removal can both overlook a tracked edit.
fn visible_index(path: &Path) -> io::Result<()> {
    if !knowledge_architect_git::hidden_index_entries(path)?.is_empty() {
        return Err(io::Error::other(format!(
            "inspect hidden index entries (assume-unchanged or skip-worktree) in {}",
            path.display()
        )));
    }
    Ok(())
}

/// Check tracked edits before resetting or pruning and again before delivery.
fn unchanged_files(path: &Path) -> io::Result<()> {
    visible_index(path)?;
    if tracked_differs_from_head(path)? {
        return Err(io::Error::other(format!(
            "its tracked files differ from its HEAD, a change no commit holds; {} holds it",
            path.display()
        )));
    }
    Ok(())
}

/// A hook can move HEAD even when Git reports a clean working tree.
fn expected_head(path: &Path, commit: &str, branch: Option<&str>) -> io::Result<()> {
    let head = knowledge_architect_git::commit_of(path, "HEAD")?;
    if head != commit {
        return Err(io::Error::other(format!(
            "unexpected HEAD {head} in {}, expected {commit}",
            path.display()
        )));
    }
    let target = knowledge_architect_git::full_ref_name(path, "HEAD")?;
    if target.as_deref() != branch {
        return Err(io::Error::other(format!(
            "unexpected HEAD target {target:?} in {}, expected {branch:?}. Inspect the checkout before continuing.",
            path.display()
        )));
    }
    Ok(())
}

/// Verify the requested branch or detachment before relying on a checkout.
pub(crate) fn check_checkout(path: &Path, commit: &str, branch: Option<&str>) -> io::Result<()> {
    expected_head(path, commit, branch)?;
    unchanged_files(path)
}

/// A failed checkout hook can leave hidden work in a newly added worktree.
pub(crate) fn rollback_worktree(
    root: &Path,
    path: &Path,
    commit: &str,
    branch: Option<&str>,
) -> io::Result<()> {
    visible_index(path)?;
    expected_head(path, commit, branch)?;
    knowledge_architect_git::remove_worktree(root, path)
}

/// Verify identity independently of the files left by the last experiment.
/// Return the private mutation directory only after checking its parent.
pub(crate) fn verify_slot(pool: &Pool, n: u32) -> Result<std::path::PathBuf, String> {
    let path = pool.slot_path(n);
    let admin = knowledge_architect_git::slot_admin(&path).map_err(|e| e.to_string())?;
    pool.verify_owner(&path, n)?;
    let record = git_path(&path, crate::MUTATE_RECORD).map_err(|e| e.to_string())?;
    if record != admin.join(crate::MUTATE_RECORD) {
        return Err("mutation record outside private Git directory".into());
    }
    crate::pool::plain_directory(&record)?;
    Ok(record)
}

/// A cache must belong to this checkout and be outside the index. Check
/// ancestors from the root outwards before inspecting their children.
pub(crate) fn verify_cache(path: &Path, prefix: &str) -> Result<(), String> {
    let target = Path::new(prefix).join("target");
    let mut at = path.to_owned();
    for component in target.components() {
        if !matches!(component, std::path::Component::Normal(_)) {
            return Err("invalid build path".into());
        }
        at.push(component);
        if !crate::pool::plain_directory(&at)? {
            break;
        }
    }
    if knowledge_architect_git::indexed_under(path, &target)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err(format!("build path {} is tracked", target.display()));
    }
    Ok(())
}
