//! The worktrees that git has on record for a repository. A record can outlive its worktree, and
//! something else can stand at its path since, so call [`Registration::verify`] before you act on
//! one. Missing worktrees are listed too, because git refuses to add another at such a path without
//! `--force`, per `grounding@version-control@worktree-records`.

use super::{common_dir, refuse_index_file, rev_parse_two};
use crate::invocation::{as_path, git};
use crate::ObjectId;
use std::io;
use std::path::{Path, PathBuf};

/// The main worktree of a repository and all linked ones on record, missing ones included.
#[derive(Debug, PartialEq, Eq)]
pub struct Worktrees {
    /// The top of the main worktree, which exists and belongs to this repository.
    pub principal: PathBuf,
    /// The git directory that they all share, as [`common_dir`] gives it.
    pub common: PathBuf,
    /// The linked ones in git's order. Check each before you act on it.
    pub linked: Vec<Registration>,
}

/// One worktree on record. Its lock can come or go right after the listing. To be sure of having
/// it, take it with [`crate::lock_worktree`].
#[derive(Debug, PartialEq, Eq)]
pub struct Registration {
    /// The absolute path on record.
    pub path: PathBuf,
    /// The full name of its branch as bytes, or `None` for a detached HEAD.
    pub branch: Option<Vec<u8>>,
    /// It is locked, with or without a reason.
    pub locked: bool,
    /// Git would drop the record in a prune, because the worktree is missing.
    pub prunable: bool,
}

impl Registration {
    /// Check that the worktree is still the one on record, in the repository whose common directory
    /// is `common`, as in [`Worktrees::common`]. The `.git` file has to lead to git's record, and
    /// the record back to it. The first alone does not settle it, since a directory on record can
    /// hold the `.git` file of another worktree.
    ///
    /// # Errors
    ///
    /// The check fails, the worktree is missing, or git fails.
    pub fn verify(&self, common: &Path) -> io::Result<()> {
        let marker = self.path.join(".git");
        let unexpected = || invalid("unexpected repository at a registered path");
        if !marker.symlink_metadata()?.is_file() {
            return Err(unexpected());
        }
        let (admin, found) = rev_parse_two(&self.path, "--git-dir", "--git-common-dir")?;
        if found.canonicalize()? != common.canonicalize()? {
            return Err(unexpected());
        }
        verify_backlink(&admin, &marker)
    }
}

pub(super) fn verify_backlink(admin: &Path, marker: &Path) -> io::Result<()> {
    let bytes = std::fs::read(admin.join("gitdir"))?;
    let path = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    #[cfg(windows)]
    let path = path.strip_suffix(b"\r").unwrap_or(path);
    if admin.join(registry_path(path)?).canonicalize()? != marker.canonicalize()? {
        return Err(invalid("the registration points back to another worktree"));
    }
    Ok(())
}

fn registry_path(bytes: &[u8]) -> io::Result<PathBuf> {
    #[cfg(not(unix))]
    std::str::from_utf8(bytes).map_err(|_| invalid("unrepresentable path"))?;
    Ok(as_path(bytes))
}

/// The worktrees on record. The answer is the same from every worktree of the repository.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason, or its answer is incomplete.
/// - The repository is bare, or the first path is not its main worktree.
pub fn registered_worktrees(dir: &Path) -> io::Result<Worktrees> {
    refuse_index_file("listing registered worktrees")?;
    let out = listed(dir)?;
    let (principal, linked) = parse(&out)?;
    let common = common_dir(dir)?;
    verify_principal(&principal, &common)?;
    Ok(Worktrees {
        principal,
        common,
        linked,
    })
}

/// What git prints. Git fails if the lock file of a worktree goes away while it lists them, per
/// `grounding@version-control@worktree-lock`. Asking again is enough. We know that failure by its
/// message, so `LC_ALL` keeps git from translating it.
fn listed(dir: &Path) -> io::Result<Vec<u8>> {
    let ask = || {
        git(dir)
            .args(["worktree", "list", "--porcelain", "-z"])
            .env("LC_ALL", "C")
            .output()
    };
    for _ in 0..9 {
        match ask() {
            Err(e) if lock_went_away(&e.to_string()) => {}
            other => return other,
        }
    }
    ask()
}

fn lock_went_away(said: &str) -> bool {
    said.contains("fatal: failed to read '") && said.contains("/locked'")
}

// After `git init --separate-git-dir` and in a submodule, git lists the git directory in place of the
// main worktree (2.53.0). Git refuses `--show-toplevel` in the first. A submodule sets
// `core.worktree`, so there it succeeds and names another directory than the one listed.
fn verify_principal(principal: &Path, common: &Path) -> io::Result<()> {
    let (top, found) = rev_parse_two(principal, "--show-toplevel", "--git-common-dir")?;
    if top.canonicalize()? != principal.canonicalize()? {
        return Err(invalid("no principal working tree"));
    }
    if found.canonicalize()? != common.canonicalize()? {
        return Err(invalid("the principal path belongs to another checkout"));
    }
    Ok(())
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("git worktree list: {reason}"),
    )
}

/// The path of the first worktree in the listing, and the others.
fn parse(out: &[u8]) -> io::Result<(PathBuf, Vec<Registration>)> {
    let bytes = out
        .strip_suffix(b"\0")
        .ok_or_else(|| invalid("missing terminator"))?;
    let mut fields = bytes.split(|b| *b == 0);
    let first = fields
        .next()
        .ok_or_else(|| invalid("missing principal checkout"))?;
    let principal = registration(first, &mut fields)?.path;
    let mut linked = Vec::new();
    let mut paths = std::collections::BTreeSet::from([principal.clone()]);
    while let Some(first) = fields.next() {
        let row = registration(first, &mut fields)?;
        if !paths.insert(row.path.clone()) {
            return Err(invalid("duplicate worktree path"));
        }
        linked.push(row);
    }
    Ok((principal, linked))
}

fn registration<'a>(
    first: &[u8],
    fields: &mut impl Iterator<Item = &'a [u8]>,
) -> io::Result<Registration> {
    let path = first
        .strip_prefix(b"worktree ")
        .ok_or_else(|| invalid("missing path"))?;
    let path = registry_path(path)?;
    if !path.is_absolute() {
        return Err(invalid("relative path"));
    }
    let mut row = Registration {
        path,
        branch: None,
        prunable: false,
        locked: false,
    };
    let mut detached = false;
    let mut head = false;
    loop {
        let field = fields.next().ok_or_else(|| invalid("incomplete record"))?;
        if field.is_empty() {
            break;
        }
        let mut parts = field.splitn(2, |b| *b == b' ');
        match (parts.next().unwrap_or_default(), parts.next()) {
            (b"bare", _) => return Err(invalid("a bare repository has no principal checkout")),
            (b"worktree", _) => return Err(invalid("missing record boundary")),
            (b"locked", _) => row.locked = true,
            (b"prunable", _) => row.prunable = true,
            (b"detached", None) if !detached => detached = true,
            (b"branch", Some(name)) if row.branch.is_none() && !name.is_empty() => {
                row.branch = Some(name.to_vec())
            }
            (b"HEAD", Some(id)) if !head => {
                if std::str::from_utf8(id)
                    .ok()
                    .and_then(ObjectId::from_hex)
                    .is_none()
                {
                    return Err(invalid("invalid HEAD"));
                }
                head = true;
            }
            (b"HEAD" | b"branch" | b"detached", _) => {
                return Err(invalid("invalid or repeated identity field"))
            }
            // Nothing we need. A later git may add fields.
            _ => {}
        }
    }
    // A worktree is on a branch or detached, never both or neither.
    if !head || detached == row.branch.is_some() {
        return Err(invalid("missing or ambiguous checkout identity"));
    }
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, isolated_repository};
    use crate::{add_branch_worktree, add_detached_worktree, lock_worktree};

    /// Another process locks and unlocks a worktree all the time. Git alone fails about once in
    /// twenty listings then.
    #[test]
    fn a_lock_that_comes_and_goes_does_not_stop_the_listing() {
        let repo = isolated_repository("registry-race");
        let root = repo.path();
        let head = commit_all(root, "first");
        add_detached_worktree(root, &root.join("slot"), &head).unwrap();
        let lock = root.join(".git/worktrees/slot/locked");
        let stop = std::sync::atomic::AtomicBool::new(false);
        let failed = std::thread::scope(|s| {
            s.spawn(|| {
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    // Windows can refuse either while git has the file open.
                    let _ = std::fs::write(&lock, "busy");
                    let _ = std::fs::remove_file(&lock);
                }
            });
            let failed = (0..150).find_map(|_| registered_worktrees(root).err());
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            failed
        });
        assert!(failed.is_none(), "{failed:?}");
    }

    /// Every worktree sees the same list, and one that is locked or missing stays in it.
    #[test]
    fn registry_is_shared_and_keeps_unavailable_slots() {
        let repo = isolated_repository("registry");
        let root = repo.path();
        let head = commit_all(root, "first");
        let feature = root.join("a feature");
        let slot = root.join("a slot");
        let missing = root.join("missing");
        add_branch_worktree(root, &feature, "feature/topic", &head).unwrap();
        add_detached_worktree(root, &slot, &head).unwrap();
        add_detached_worktree(root, &missing, &head).unwrap();
        assert!(lock_worktree(&slot, "one\ntwo").unwrap());
        std::fs::remove_dir_all(&missing).unwrap();
        let registry = registered_worktrees(&feature).unwrap();
        assert_eq!(registry, registered_worktrees(root).unwrap());
        assert_eq!(
            registry.principal.canonicalize().unwrap(),
            root.canonicalize().unwrap()
        );
        let find = |name| {
            registry
                .linked
                .iter()
                .find(|r| r.path.ends_with(name))
                .unwrap()
        };
        assert_eq!(
            find("a feature").branch.as_deref(),
            Some(b"refs/heads/feature/topic".as_slice())
        );
        assert!(find("a slot").branch.is_none());
        assert!(find("a slot").locked);
        assert!(find("missing").prunable);
    }

    /// Both directories are worktrees of this repository, so only the record that leads back tells
    /// them apart.
    #[test]
    fn redirected_link_is_refused() {
        let repo = isolated_repository("redirected");
        let root = repo.path();
        let head = commit_all(root, "first");
        let first = root.join("first");
        let second = root.join("second");
        for path in [&first, &second] {
            add_detached_worktree(root, path, &head).unwrap();
        }
        let registry = registered_worktrees(root).unwrap();
        let link = registry
            .linked
            .iter()
            .find(|r| r.path.ends_with("first"))
            .unwrap();
        let common = common_dir(root).unwrap();
        link.verify(&common).unwrap();
        std::fs::copy(second.join(".git"), first.join(".git")).unwrap();
        assert!(link.verify(&common).is_err());
    }

    /// Git itself can print a git directory in this place.
    #[test]
    fn principal_is_a_worktree_of_this_repository() {
        let repo = isolated_repository("principal");
        let other = isolated_repository("other");
        let common = common_dir(repo.path()).unwrap();
        assert!(verify_principal(repo.path(), &common).is_ok());
        assert!(verify_principal(&repo.path().join(".git"), &common).is_err());
        assert!(verify_principal(other.path(), &common).is_err());
        // As in a submodule, whose working tree is not at the listed path.
        git(repo.path())
            .args(["config", "core.worktree"])
            .args([other.path()])
            .output()
            .unwrap();
        assert!(verify_principal(repo.path(), &common).is_err());
    }

    /// `git rev-parse` ends each path with a line break, and a directory's name can hold one too.
    /// Windows refuses such a name, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_repository_whose_path_holds_a_line_break_is_listed() {
        let scratch = isolated_repository("line-break");
        let repo = scratch.path().join("a\nb");
        std::fs::create_dir(&repo).unwrap();
        git(&repo).args(["init", "-q"]).output().unwrap();
        let registry = registered_worktrees(&repo).unwrap();
        assert_eq!(
            registry.principal.canonicalize().unwrap(),
            repo.canonicalize().unwrap()
        );
    }

    /// A name can hold a line break and bytes that are not UTF-8. A name on Windows is not made of
    /// bytes, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn registry_preserves_path_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let mut row = b"worktree /a\xff\nname".to_vec();
        row.extend(format!("\0HEAD {}\0detached\0\0", "0".repeat(40)).as_bytes());
        assert_eq!(
            parse(&row).unwrap().0.as_os_str().as_bytes(),
            b"/a\xff\nname"
        );
    }

    /// If the part about the main worktree were missing or cut, the first linked one would be taken
    /// for it.
    #[test]
    fn refuse_incomplete_registry() {
        let path = if cfg!(windows) { "C:/repo" } else { "/repo" };
        let row = format!("worktree {path}\0HEAD {}\0detached\0\0", "0".repeat(40));
        assert!(parse(row.as_bytes()).is_ok());
        assert!(parse(row.repeat(2).as_bytes()).is_err());
        let bare = format!("worktree {path}\0bare\0\0{row}");
        assert!(parse(bare.as_bytes()).is_err());
        assert!(parse(&row.as_bytes()[..row.len() - 1]).is_err());
        assert!(parse(
            row.replace("detached", "detached\0branch refs/heads/x")
                .as_bytes()
        )
        .is_err());
    }
}
