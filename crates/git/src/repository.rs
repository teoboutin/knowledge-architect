//! What git says of the repository a directory lies in: whether the directory is inside a work
//! tree, the top of that work tree, the repository's creation, the directory's path from its worktree's top, the main
//! worktree's path, the commit a revision names, and whether the clone is shallow.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.

use crate::invocation::git;
#[cfg(doc)]
use crate::invocation::Invocation;
use std::io;
use std::path::{Path, PathBuf};

/// Whether `dir`, an existing directory, lies inside a git working tree.
///
/// Inside a repository's own `.git` directory git prints `false`, which is not a working tree
/// either. Outside every repository it exits 128 saying "not a git repository", which is the one
/// failure that answers the question: git exits 128 on every fatal error, a repository it refuses
/// as owned by another user included, and that one is `Err`, since the directory may well lie
/// inside a working tree. The message is read in the C locale, which git does not translate.
///
/// # Errors
///
/// An `Err` where git cannot start, and where it fails for any reason but `dir` lying outside
/// every repository, a repository it refuses as owned by another user included, as
/// [`Invocation::output`] says.
pub fn inside_work_tree(dir: &Path) -> io::Result<bool> {
    match git(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .env("LC_ALL", "C")
        .output()
    {
        Ok(out) => Ok(String::from_utf8_lossy(&out).trim() == "true"),
        Err(e) if e.to_string().contains("not a git repository") => Ok(false),
        Err(e) => Err(e),
    }
}

/// The top of the work tree `dir`, an existing directory, lies in, as `git rev-parse
/// --show-toplevel` prints it, `/` between segments on every system; `None` where `dir` lies in no
/// work tree, inside a bare repository or a `.git` directory included.
///
/// [`inside_work_tree`] is asked first, since `--show-toplevel` exits 128 both outside every
/// repository and in a bare one, as it does on every other fatal error.
///
/// # Errors
///
/// [`inside_work_tree`]'s `Err` is this function's; a failure of `git rev-parse --show-toplevel`
/// is an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn top_level(dir: &Path) -> io::Result<Option<PathBuf>> {
    if !inside_work_tree(dir)? {
        return Ok(None);
    }
    let out = git(dir).args(["rev-parse", "--show-toplevel"]).output()?;
    let text = String::from_utf8_lossy(&out);
    Ok(Some(PathBuf::from(
        text.strip_suffix('\n').unwrap_or(&text),
    )))
}

/// Whether the repository `root` lies in is a shallow clone, whose history stops at the commits a
/// `--depth` or a `--shallow-since` cut it at, as `git rev-parse --is-shallow-repository` answers.
/// A caller that finds no merge base of two commits tells by it a clone cut above their common
/// commit, which `git fetch --unshallow` repairs, from two histories that share none.
///
/// # Errors
///
/// `root` in no repository, or any other failure of `git rev-parse`, or an answer that is neither
/// `true` nor `false`: an `Err` carrying git's reason or the answer, as [`Invocation::output`]
/// says; never read as a clone that is not shallow.
pub fn is_shallow(root: &Path) -> io::Result<bool> {
    let out = git(root)
        .args(["rev-parse", "--is-shallow-repository"])
        .output()?;
    match String::from_utf8_lossy(&out).trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(io::Error::other(format!(
            "`git rev-parse --is-shallow-repository` printed `{other}`, neither `true` nor `false`"
        ))),
    }
}

/// Create a repository at `dir`, an existing directory, as `init` does where its git rule asks.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git init` cannot start or fails, as
/// [`Invocation::output`] says.
pub fn init_repository(dir: &Path) -> io::Result<()> {
    git(dir).args(["init", "-q"]).output().map(|_| ())
}

/// The full object name of the one commit `revision` names, any revision git reads as one object,
/// `:/<text>` and a tag included. A revision that starts with `-` is read as a revision, never as
/// an option. Needs `git` 2.30 or newer, which reads `--end-of-options` in `rev-parse`.
///
/// # Errors
///
/// A range, a revision naming no object, and one whose object is no commit, such as a tree, are
/// an `Err` carrying git's reason, per `design@git@failed-git-is-an-error`; so is any other failure
/// of `git rev-parse`, as [`Invocation::output`] says.
pub fn commit_of(root: &Path, revision: &str) -> io::Result<String> {
    // Resolved bare first, then peeled: a peel written after the caller's revision would join a
    // `:/<text>` search, whose pattern runs to the end of the revision. `--verify` refuses a range
    // and a name of nothing; the peel of the full object name refuses an object that is no commit.
    let ask = |revision: &str| -> io::Result<String> {
        let out = git(root)
            .args(["rev-parse", "--verify", "--end-of-options", revision])
            .output()?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    };
    let object = ask(revision)?;
    ask(&format!("{object}^{{commit}}"))
}

/// Where `dir` sits in the worktree it lies in: its path from the worktree's top, as git spells it,
/// with `/` between components and after the last, `git rev-parse --show-prefix`; empty at the
/// top. The same path names the same directory in every worktree of the repository.
///
/// # Errors
///
/// `dir` in no worktree, or any other failure of `git rev-parse`: an `Err` carrying git's reason,
/// as [`Invocation::output`] says.
pub fn worktree_prefix(dir: &Path) -> io::Result<String> {
    let out = git(dir).args(["rev-parse", "--show-prefix"]).output()?;
    let text = String::from_utf8_lossy(&out);
    Ok(text.strip_suffix('\n').unwrap_or(&text).to_string())
}

/// Where `root` sits in the repository's main working tree, when `root` lies in a linked worktree:
/// the same path relative to the main working tree's top, or `None` in the main working tree, in a
/// repository whose common directory is not a `.git` directory, or where git cannot say.
pub fn main_worktree_path(root: &Path) -> Option<PathBuf> {
    let ask = |what: &str| {
        let out = git(root)
            .args(["rev-parse", "--path-format=absolute", what])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out).trim().to_string();
        (!text.is_empty()).then(|| PathBuf::from(text))
    };
    let top = ask("--show-toplevel")?;
    let common = ask("--git-common-dir")?;
    if common.file_name()? != ".git" {
        return None;
    }
    let main = common.parent()?;
    if main == top {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let top = top.canonicalize().ok()?;
    Some(main.join(root.strip_prefix(&top).ok()?))
}

/// What one revision expression resolves to, or `None` when it names nothing.
///
/// A missing revision is an answer rather than a failure here: the caller asks whether HEAD is
/// in a range and whether a commit has a first parent, and a root commit having none is
/// ordinary. Every other git failure answers `None` too, which its contract does not intend, per
/// `issue@git@rev-parse-answers-none-for-every-git-failure`.
pub fn rev_parse(root: &Path, expression: &str) -> Option<String> {
    let out = git(root)
        .args(["rev-parse", "--verify", "--quiet", expression])
        .accept(1)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out).trim().to_string();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{scratch_repository, write};

    /// The claim: a directory's path from its worktree's top is empty at the top and ends with `/`
    /// below it, as git spells it. Mutation checked, in `worktree_prefix`: `"--show-prefix"` made
    /// `"--show-cdup"`, which answers the way up; caught.
    #[test]
    fn a_worktree_prefix_is_the_path_from_the_top() {
        let scratch = scratch_repository("worktree-prefix");
        let repo = scratch.path();
        write(repo, "sub/deeper/a.md", "# A\n");
        assert_eq!(worktree_prefix(repo).expect("the top"), "");
        assert_eq!(
            worktree_prefix(&repo.join("sub/deeper")).expect("a subdirectory"),
            "sub/deeper/"
        );
        let outside = tempfile::TempDir::with_prefix("klarch-git-prefix-nonrepo-")
            .expect("a scratch directory");
        assert!(worktree_prefix(outside.path()).is_err());
    }

    /// The claim: in the main working tree there is no other checkout to point at, so the answer
    /// is `None`, in its top and in a directory below it, and never the directory itself.
    #[test]
    fn the_main_working_tree_has_no_main_worktree_path() {
        let scratch = tempfile::TempDir::with_prefix("klarch-git-main-worktree-")
            .expect("a scratch directory");
        let dir = scratch.path();
        std::fs::create_dir_all(dir.join("sub")).expect("a temporary directory");
        init_repository(dir).expect("git init");
        assert_eq!(main_worktree_path(dir), None);
        assert_eq!(main_worktree_path(&dir.join("sub")), None);
    }

    /// The claim: `commit_of` gives the commit a revision names, `:/<text>` included, and refuses
    /// with git's reason a range, a name of nothing, a tree, and a revision that starts with `-`,
    /// which it reads as a revision rather than as an option. Mutations checked, in `commit_of`:
    /// `"--end-of-options"` removed, which reads `-q` as the option and refuses it with no reason
    /// but its exit status; the peel `ask(&format!("{object}^{{commit}}"))` made `Ok(object)`,
    /// which gives a tree; and the two asks made one, `ask(&format!("{revision}^{{commit}}"))`,
    /// whose peel joins the `:/<text>` search; each caught.
    #[test]
    fn a_revision_resolves_to_its_one_commit_or_is_refused_with_git_s_reason() {
        let scratch = scratch_repository("commit-of");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "the first commit"])
            .output()
            .expect("a commit");
        let head = commit_of(repo, "HEAD").expect("HEAD");
        assert_eq!(head.len(), 40, "{head}");
        assert_eq!(commit_of(repo, ":/the first").expect("a search"), head);
        for refused in ["HEAD..HEAD", "nowhere-at-all", "HEAD^{tree}", "-q"] {
            let e = commit_of(repo, refused).expect_err(refused).to_string();
            assert!(e.contains("Needed a single revision"), "{refused}: {e}");
        }
    }
    /// The claim: the top level of the work tree a directory lies in is answered from a
    /// subdirectory, and `None` outside every repository and in a bare one, where
    /// `--show-toplevel` fails. Mutation checked, in `top_level`: the `inside_work_tree` question
    /// removed, which fails in a bare repository; caught.
    #[test]
    fn the_top_level_is_none_outside_a_work_tree_and_in_a_bare_repository() {
        let scratch = scratch_repository("top-level");
        let repo = scratch.path();
        write(repo, "sub/a.md", "# A\n");
        let top = top_level(&repo.join("sub"))
            .expect("asked")
            .expect("a work tree");
        assert_eq!(
            top.canonicalize().expect("the top"),
            repo.canonicalize().expect("the repository")
        );
        let outside =
            tempfile::TempDir::with_prefix("klarch-git-top-nonrepo-").expect("a directory");
        assert_eq!(top_level(outside.path()).expect("asked"), None);
        let bare = tempfile::TempDir::with_prefix("klarch-git-top-bare-").expect("a directory");
        git(bare.path())
            .args(["init", "-q", "--bare"])
            .output()
            .expect("a bare repository");
        assert_eq!(top_level(bare.path()).expect("asked"), None);
    }

    /// The claim: a clone cut by `--depth` is shallow, and the repository it was cloned from is
    /// not. Mutation checked, in `is_shallow`: `"true" => Ok(true)` made `"true" => Ok(false)`;
    /// caught.
    #[test]
    fn a_clone_cut_by_a_depth_is_shallow() {
        let scratch = scratch_repository("shallow-source");
        let repo = scratch.path();
        for n in ["1", "2"] {
            write(repo, "a.md", n);
            git(repo).args(["add", "-A"]).output().expect("staged");
            git(repo)
                .args(["commit", "-qm", n])
                .output()
                .expect("a commit");
        }
        assert!(!is_shallow(repo).expect("asked"));
        let into = tempfile::TempDir::with_prefix("klarch-git-shallow-").expect("a directory");
        let clone = into.path().join("clone");
        let url = format!("file://{}", repo.display());
        git(into.path())
            .args(["clone", "-q", "--depth", "1", &url, "clone"])
            .output()
            .expect("a shallow clone");
        assert!(is_shallow(&clone).expect("asked"));
    }
}
