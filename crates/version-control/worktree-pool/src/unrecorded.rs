//! What has to hold before we hand out a checkout, remove one that was just made, or reset a slot.
//!
//! A checkout whose creation failed may hold work of a hook, so [`rollback_worktree`] leaves it
//! when it finds something unexpected. A released slot is disposable, and [`verify_slot`] asks only
//! whether it is ours and whether a Git command may still run in it.

use crate::pool::Pool;
use knowledge_architect_git::{git_path, tracked_differs_from_head, ObjectId};
use std::{io, path::Path};

/// Refuse if a file is marked `assume-unchanged` or `skip-worktree`. `git status` does not report
/// an edit in one, and `git worktree remove` would delete it. A marked file that is absent holds no
/// edit. Sparse checkouts mark those they leave out.
fn visible_index(path: &Path) -> io::Result<()> {
    if !knowledge_architect_git::hidden_files(path)?.is_empty() {
        return Err(io::Error::other(format!(
            "inspect hidden index entries (assume-unchanged or skip-worktree) in {}",
            path.display()
        )));
    }
    Ok(())
}

/// Refuse if a tracked file differs from HEAD. Call [`visible_index`] first, since this cannot see
/// an edit in a marked file.
fn unchanged_files(path: &Path) -> io::Result<()> {
    if tracked_differs_from_head(path)? {
        return Err(io::Error::other(format!(
            "its tracked files differ from its HEAD, a change no commit holds; {} holds it",
            path.display()
        )));
    }
    Ok(())
}

/// Refuse unless HEAD is at `commit` and on `branch`, a full ref name, or detached for `None`. A
/// `post-checkout` hook can move HEAD and leave the files clean.
fn expected_head(path: &Path, commit: &ObjectId, branch: Option<&str>) -> io::Result<()> {
    let head = knowledge_architect_git::commit_of(path, "HEAD")?;
    if head != *commit {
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

/// Refuse unless the checkout at `path` is what was asked for. With `None` for `branch` it is a
/// slot, which holds every file of its commit, so there a marked file is refused even if it is
/// absent.
pub(crate) fn check_checkout(
    path: &Path,
    commit: &ObjectId,
    branch: Option<&str>,
) -> io::Result<()> {
    expected_head(path, commit, branch)?;
    let hidden = knowledge_architect_git::hidden_index_entries;
    if branch.is_none() && !hidden(path)?.is_empty() {
        return Err(io::Error::other(format!(
            "{} has hidden index entries (assume-unchanged or skip-worktree) after its checkout, \
             as a post-checkout hook can leave them",
            path.display()
        )));
    }
    visible_index(path)?;
    unchanged_files(path)
}

/// Remove a worktree that was just made, unless a hook left an edit, an untracked file or a commit
/// in it. Git itself refuses for the first two, and does not see the marked files and the commits
/// checked here. An ignored file is deleted with the worktree.
pub(crate) fn rollback_worktree(
    root: &Path,
    path: &Path,
    commit: &ObjectId,
    branch: Option<&str>,
) -> io::Result<()> {
    visible_index(path)?;
    expected_head(path, commit, branch)?;
    knowledge_architect_git::remove_worktree(root, path)
}

/// Make sure that slot `n` was made by the pool and that no Git command seems to run in it. What
/// the last holder left does not matter.
///
/// Returns where a mutation run keeps its record for this slot, which the caller may then delete.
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
