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
/// Refuse redirected paths, per-checkout settings and interrupted Git operations.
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
    for name in [
        "config.worktree",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "REBASE_HEAD",
        "rebase-apply",
        "rebase-merge",
        "sequencer",
        "BISECT_START",
        "index.lock",
        "HEAD.lock",
    ] {
        match admin.join(name).symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "inspect private Git state {name}"
                )))
            }
        }
    }
    if git(path)
        .args(["config", "--bool", "--get", "core.sparseCheckout"])
        .accept(1)
        .output()?
        .starts_with(b"true")
    {
        return Err(io::Error::other("sparse checkout in disposable slot"));
    }
    Ok(admin)
}

/// Discard a leased slot's staged and unstaged changes, including entries
/// that a forced checkout alone would leave hidden. Checkout runs hooks,
/// so the caller checks their effects before handing the slot to a worker.
///
/// # Errors
/// Refuses a caller index, ambiguous checkout or Git failure.
pub fn reset_detached_slot(path: &Path, commit: &str) -> io::Result<()> {
    slot_admin(path)?;
    let commit = crate::commit_of(path, commit)?;
    if !crate::hidden_index_entries(path)?.is_empty() {
        git(path).args(["read-tree", "--empty"]).output()?;
    }
    git(path)
        .args(["checkout", "--quiet", "--force", "--detach", &commit])
        .output()?;
    Ok(())
}

/// Remove all untracked files, even ignored files and nested repositories.
/// Only the exact project build directory can survive. The exclusion is a
/// Git ignore pattern, so quote its wildcard characters separately.
///
/// # Errors
/// Invalid project prefix, caller index, failed clean or remaining debris.
pub fn clean_slot(path: &Path, prefix: &str) -> io::Result<()> {
    refuse_index_file("cleaning a disposable slot")?;
    if !prefix.is_empty()
        && (!prefix.ends_with('/')
            || prefix.contains(['\n', '\r'])
            || prefix[..prefix.len() - 1]
                .split('/')
                .any(|p| matches!(p, "" | "." | "..")))
    {
        return Err(io::Error::other("invalid slot project prefix"));
    }
    let mut pattern = String::from("/");
    for c in prefix.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push_str("target/");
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
