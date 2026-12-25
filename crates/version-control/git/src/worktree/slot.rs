//! Functions for a detached worktree that its caller knows to be disposable. **They throw away what
//! is in it**, so never give them a feature worktree. `design@git@slot-operations` explains each
//! step.

use super::{git, refuse_index_file, rev_parse_two};
use crate::ObjectId;
use std::{
    io,
    path::{Path, PathBuf},
};

/// Check that `path` is the top of a detached linked worktree, and return the worktree's own git
/// directory. Its `.git` file and git's record have to lead to each other, and no symbolic link may
/// stand in for any of this. Whether the worktree is a slot, and whose, is for the caller to check.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set.
/// - `path` is not such a worktree.
/// - A lock file of git is there, which can belong to a command that still runs. An unfinished
///   rebase or merge is no error, since [`reset_detached_slot`] clears it.
pub fn slot_admin(path: &Path) -> io::Result<PathBuf> {
    refuse_index_file("checking a disposable slot")?;
    let (admin, common) = rev_parse_two(path, "--git-dir", "--git-common-dir")?;
    let parent = common.join("worktrees");
    if admin.parent() != Some(parent.as_path())
        || !parent.symlink_metadata()?.is_dir()
        || !admin.symlink_metadata()?.is_dir()
        || !admin.join("HEAD").symlink_metadata()?.is_file()
        || !admin.join("gitdir").symlink_metadata()?.is_file()
        || !admin.join("commondir").symlink_metadata()?.is_file()
        || !admin.join("index").symlink_metadata()?.is_file()
        || crate::full_ref_name(path, "HEAD")?.is_some()
        || crate::top_level(path)?.as_deref() != Some(path)
    {
        return Err(io::Error::other(
            "expected an unredirected detached linked checkout",
        ));
    }
    // A hook may have changed the `.git` file since the caller listed the worktrees.
    let marker = path.join(".git");
    if !marker.symlink_metadata()?.is_file() {
        return Err(io::Error::other("redirected worktree marker"));
    }
    super::registry::verify_backlink(&admin, &marker)?;
    for name in ["index.lock", "HEAD.lock"] {
        match admin.join(name).symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "{} exists. A Git command may still run there. If none does, remove that file",
                    admin.join(name).display()
                )))
            }
        }
    }
    Ok(admin)
}

/// Bring a slot to `commit` and discard its changes, staged and hidden ones too, any unfinished
/// operation of git, and the settings it has of its own. Every file of the commit is written, also
/// where a sparse checkout is configured. Untracked files stay, except those in the way.
/// [`clean_slot`] removes them.
///
/// Checking out runs hooks, so look at the result before you hand the slot on.
///
/// # Errors
///
/// Those of [`slot_admin`], `commit` names no commit, or git fails.
pub fn reset_detached_slot(path: &Path, commit: &ObjectId) -> io::Result<()> {
    let admin = slot_admin(path)?;
    let commit = commit.as_str();
    // A forced checkout leaves a rebase and a series of picks under way, per
    // `grounding@version-control@unfinished-operations`, so their traces are deleted by name. If
    // git learns another unfinished state, add it here. `git rebase --quit` is no way out, since it
    // can add the holder's edit to the stash that all worktrees share. The checkout would do the
    // same with `MERGE_AUTOSTASH`.
    //
    // `config.worktree` holds the slot's own settings. `git worktree add` copies them from the
    // worktree it runs in, and a sparse checkout with them, per
    // `grounding@version-control@what-a-new-worktree-copies`.
    for name in ["rebase-merge", "rebase-apply", "sequencer"] {
        absent_is_fine(std::fs::remove_dir_all(admin.join(name)))?;
    }
    for name in ["REBASE_HEAD", "config.worktree", "MERGE_AUTOSTASH"] {
        absent_is_fine(std::fs::remove_file(admin.join(name)))?;
    }
    // A forced checkout does not restore a file marked `skip-worktree`. With an empty index it
    // writes every file.
    if !crate::hidden_index_entries(path)?.is_empty() {
        git(path).args(["read-tree", "--empty"]).output()?;
    }
    // The settings that all worktrees share can ask for a sparse checkout too.
    let whole = ["-c", "core.sparseCheckout=false"];
    git(path)
        .args(whole)
        .args(["checkout", "--quiet", "--force", "--detach", commit])
        .output()?;
    // After the checkout, since this one is not forced and refuses to overwrite changes.
    if admin.join("BISECT_START").try_exists()? {
        git(path)
            .args(whole)
            .args(["bisect", "reset", commit])
            .output()?;
    }
    Ok(())
}

fn absent_is_fine(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Delete everything untracked, with ignored files and nested repositories, except the directory
/// `kept`. Give it from the top of the worktree, with `/` between its names.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set.
/// - `kept` holds a line break, or a part that is empty, `.` or `..`.
/// - Git fails, or something untracked is still there afterwards.
pub fn clean_slot(path: &Path, kept: &str) -> io::Result<()> {
    refuse_index_file("cleaning a disposable slot")?;
    if kept.contains(['\n', '\r']) || kept.split('/').any(|p| matches!(p, "" | "." | "..")) {
        return Err(io::Error::other("invalid directory to keep in a slot"));
    }
    // `kept` as an ignore pattern. The first `/` ties it to the top. Without it, every directory of
    // that name would be spared.
    let mut pattern = String::from("/");
    for c in kept.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('/');
    // Git skips a nested repository unless `-f` is given twice.
    let clean = || git(path).args(["clean", "-ffdx", "-e", &pattern]);
    clean().args(["--quiet", "--", ":/"]).output()?;
    if !clean().args(["--dry-run", "--", ":/"]).output()?.is_empty() {
        return Err(io::Error::other("slot still holds untracked experiments"));
    }
    Ok(())
}

/// Remove a slot with everything in it.
///
/// # Errors
///
/// Those of [`slot_admin`], or git refuses, as for a slot that is locked.
pub fn remove_slot(root: &Path, path: &Path) -> io::Result<()> {
    slot_admin(path)?;
    // A second `--force` would also remove a slot that someone has just locked.
    git(root)
        .args(["worktree", "remove", "--force", "--"])
        .args([path])
        .output()?;
    Ok(())
}
