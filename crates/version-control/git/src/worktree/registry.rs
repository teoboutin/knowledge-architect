//! The registry of a clone. History can skip a prunable HEAD when checking reachability.
//! Its path still occupies a name when the pool allocates worktrees.

use super::{common_dir, refuse_index_file};
use crate::invocation::{as_path, git};
use crate::{top_level, ObjectId};
use std::io;
use std::path::{Path, PathBuf};

/// Git's principal checkout and all linked registrations, including missing worktrees.
#[derive(Debug, PartialEq, Eq)]
pub struct Worktrees {
    /// An existing worktree root in the same repository.
    pub principal: PathBuf,
    /// Registrations in Git's order. A caller must check a path before acting on it.
    pub linked: Vec<Registration>,
}

/// One registered checkout. A lock seen here is a snapshot, never a lease acquisition.
#[derive(Debug, PartialEq, Eq)]
pub struct Registration {
    /// The absolute path from the registry.
    pub path: PathBuf,
    /// The full branch ref as bytes, or None for a detached HEAD.
    pub branch: Option<Vec<u8>>,
    /// Git reported a lock, with or without a reason.
    pub locked: bool,
    /// Git reported the registration as prunable.
    pub prunable: bool,
}

impl Registration {
    /// Verify the live link in both directions. A stale record can name a directory
    /// that now contains another worktree's `.git` file.
    ///
    /// # Errors
    ///
    /// The path is not a linked worktree of the given common directory, its
    /// administrative link points elsewhere or Git cannot answer.
    pub fn verify(&self, common: &Path) -> io::Result<()> {
        let marker = self.path.join(".git");
        if !marker.symlink_metadata()?.is_file()
            || common_dir(&self.path)?.canonicalize()? != common.canonicalize()?
        {
            return Err(invalid("unexpected repository at a registered path"));
        }
        let admin = super::rev_parse_path(&self.path, &["--git-dir"])?;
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

/// The same registry from the principal checkout or any linked worktree.
///
/// # Errors
///
/// Refuses a caller's index, a failed or incomplete listing, a bare repository,
/// or a first path that cannot be verified as the checkout of this repository.
pub fn registered_worktrees(dir: &Path) -> io::Result<Worktrees> {
    refuse_index_file("listing registered worktrees")?;
    let out = git(dir)
        .args(["worktree", "list", "--porcelain", "-z"])
        .output()?;
    let registry = parse(&out)?;
    verify_principal(dir, &registry.principal)?;
    Ok(registry)
}

// Git may report a separate metadata directory in the principal position.
fn verify_principal(dir: &Path, principal: &Path) -> io::Result<()> {
    let top = top_level(principal)?.ok_or_else(|| invalid("no principal working tree"))?;
    if top.canonicalize()? != principal.canonicalize()?
        || common_dir(principal)?.canonicalize()? != common_dir(dir)?.canonicalize()?
    {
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

fn parse(out: &[u8]) -> io::Result<Worktrees> {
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
    Ok(Worktrees { principal, linked })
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
            _ => {}
        }
    }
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

    /// A linked caller sees the same principal, full branch, locked detached slot
    /// and missing registration as the main caller.
    /// Mutation caught in `registration` by setting `row.prunable` to false.
    #[test]
    fn registry_is_shared_and_keeps_unavailable_slots() {
        let repo = isolated_repository("registry");
        let root = repo.path();
        let head = commit_all(root, "first");
        let feature = root.join("a feature");
        let slot = root.join("a slot");
        let missing = root.join("missing");
        add_branch_worktree(root, &feature, "feature/topic", head.as_str()).unwrap();
        add_detached_worktree(root, &slot, head.as_str()).unwrap();
        add_detached_worktree(root, &missing, head.as_str()).unwrap();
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

    /// Mutation caught in `verify` by removing the administrative backlink comparison.
    /// Two linked checkouts of the same repository cannot exchange registrations.
    #[test]
    fn redirected_link_is_refused() {
        let repo = isolated_repository("redirected");
        let root = repo.path();
        let head = commit_all(root, "first");
        let first = root.join("first");
        let second = root.join("second");
        for path in [&first, &second] {
            add_detached_worktree(root, path, head.as_str()).unwrap();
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

    /// Metadata and a different clone both fail the principal checkout check.
    /// Mutation caught in `verify_principal` by dropping the common directory comparison.
    #[test]
    fn principal_is_a_worktree_of_this_repository() {
        let repo = isolated_repository("principal");
        let other = isolated_repository("other");
        assert!(verify_principal(repo.path(), &repo.path().join(".git")).is_err());
        assert!(verify_principal(repo.path(), other.path()).is_err());
    }

    /// Unix paths keep even bytes that UTF-8 cannot express.
    /// Mutation caught before extracting `registry_path` by decoding the path with `String::from_utf8_lossy`.
    #[cfg(unix)]
    #[test]
    fn registry_preserves_path_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let mut row = b"worktree /a\xff\nname".to_vec();
        row.extend(format!("\0HEAD {}\0detached\0\0", "0".repeat(40)).as_bytes());
        assert_eq!(
            parse(&row).unwrap().principal.as_os_str().as_bytes(),
            b"/a\xff\nname"
        );
    }

    /// A bare or truncated response cannot promote a linked checkout to principal.
    /// Mutation caught in `parse` by accepting duplicate paths.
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
