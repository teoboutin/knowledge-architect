//! Operations restricted to a caller-verified disposable, detached worktree.
//! Ordinary feature checkouts keep the conservative worktree operations.

use super::{git, refuse_index_file, rev_parse_path, PATHSPEC_VARIABLES};
use std::{
    io,
    path::{Path, PathBuf},
};

/// Check the private Git directory before reclaiming a pool checkout.
/// The caller separately verifies the registration and pool ownership.
///
/// # Errors
/// Refuse redirected paths and a Git lock, which can belong to a command still running. What an
/// earlier user left unfinished is no reason to refuse, since [`reset_detached_slot`] clears it.
pub fn slot_admin(path: &Path) -> io::Result<PathBuf> {
    refuse_index_file("checking a disposable slot")?;
    let admin = rev_parse_path(path, &["--git-dir"])?;
    let parent = super::common_dir(path)?.join("worktrees");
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
    // A hook may have changed the link since the original registry walk.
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

/// Discard a leased slot's staged and unstaged changes, including entries
/// that a forced checkout alone would leave hidden, and whatever Git operation
/// was left unfinished. Checkout runs hooks, so the caller checks their effects
/// before handing the slot to a worker.
///
/// The slot also loses settings of its own. `git worktree add` copies those of the
/// checkout it runs in, and a sparse checkout would then hide files from the worker.
/// Every file of the commit is written, also where the clone's shared settings are sparse.
///
/// # Errors
/// Refuses a caller index, ambiguous checkout or Git failure.
pub fn reset_detached_slot(path: &Path, commit: &str) -> io::Result<()> {
    let admin = slot_admin(path)?;
    let commit = crate::commit_of(path, commit)?;
    // A forced checkout ends a merge, a cherry-pick or a revert, and leaves these but the last. We
    // delete them, since `git rebase --quit` and the checkout after a `git merge --autostash` would
    // add the holder's edit to the stash every worktree shares.
    for name in ["rebase-merge", "rebase-apply", "sequencer"] {
        absent_is_fine(std::fs::remove_dir_all(admin.join(name)))?;
    }
    for name in ["REBASE_HEAD", "config.worktree", "MERGE_AUTOSTASH"] {
        absent_is_fine(std::fs::remove_file(admin.join(name)))?;
    }
    if !crate::hidden_index_entries(path)?.is_empty() {
        git(path).args(["read-tree", "--empty"]).output()?;
    }
    // The clone's shared settings can ask for a sparse checkout too.
    let whole = ["-c", "core.sparseCheckout=false"];
    git(path)
        .args(whole)
        .args(["checkout", "--quiet", "--force", "--detach", &commit])
        .output()?;
    // After the checkout, since it checks out too and refuses over local changes.
    if admin.join("BISECT_START").try_exists()? {
        git(path)
            .args(whole)
            .args(["bisect", "reset", &commit])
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

/// Remove all untracked files, even ignored files and nested repositories,
/// except the directory `kept`, given from the top of the worktree with `/`
/// between its names. The exclusion is a
/// Git ignore pattern, so quote its wildcard characters separately.
///
/// # Errors
/// Invalid `kept`, caller index, failed clean or remaining debris.
pub fn clean_slot(path: &Path, kept: &str) -> io::Result<()> {
    refuse_index_file("cleaning a disposable slot")?;
    if kept.contains(['\n', '\r']) || kept.split('/').any(|p| matches!(p, "" | "." | "..")) {
        return Err(io::Error::other("invalid directory to keep in a slot"));
    }
    let mut pattern = String::from("/");
    for c in kept.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('/');
    let clean = || {
        let mut cmd = git(path);
        for var in PATHSPEC_VARIABLES {
            cmd = cmd.env_remove(var);
        }
        cmd.args(["clean", "-ffdx", "-e", &pattern])
    };
    clean().args(["--quiet", "--", ":/"]).output()?;
    if !clean().args(["--dry-run", "--", ":/"]).output()?.is_empty() {
        return Err(io::Error::other("slot still holds untracked experiments"));
    }
    Ok(())
}

/// Remove a disposable slot including local edits. Exactly one force
/// flag lets Git refuse a lock acquired after the pool's eligibility check.
///
/// # Errors
/// A caller index, unsafe administrative state or failed Git removal.
pub fn remove_slot(root: &Path, path: &Path) -> io::Result<()> {
    slot_admin(path)?;
    git(root)
        .args(["worktree", "remove", "--force", "--"])
        .args([path])
        .output()?;
    Ok(())
}
