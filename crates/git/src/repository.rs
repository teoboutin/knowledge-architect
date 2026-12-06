//! What git says of the repository a directory lies in: whether the directory is inside a work
//! tree, the top of that work tree, the repository's creation, the directory's path from its worktree's top, the main
//! worktree's path, the commit a revision names, alone or with the full name of the ref it names,
//! and whether the clone is shallow.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.

use crate::invocation::git;
#[cfg(doc)]
use crate::invocation::Invocation;
use crate::objects::{printed_id, ObjectId};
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

/// A revision resolved once, by [`resolve_revision`]: the commit it names and the full name of the
/// ref it names, read from one run of git.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// The commit the revision names, a tag peeled to it.
    pub commit: ObjectId,
    /// The full name of the ref the revision names, such as `refs/remotes/origin/main` for
    /// `origin/main` and the branch HEAD is on for `HEAD`, a symbolic ref followed to the end of
    /// its chain; `None` where it names an object and no ref, such as a hex object name, `HEAD~1`
    /// or a detached HEAD, where it names a pseudo-ref outside `refs/`, such as `ORIG_HEAD`, and
    /// where it names more than one ref, which git reports on stderr.
    pub ref_name: Option<String>,
}

/// Resolve `revision` once, to the commit it names and the full name of the ref it names, so a
/// caller that needs both never hands git the revision a second time, and a ref moved between two
/// readings cannot give it the commit of one state and the name of another.
///
/// One run of `git rev-parse <revision> --symbolic-full-name <revision> --` gives the object and
/// the name, then the object, a full object name, is peeled to its commit. A revision that starts
/// with `-` is refused before git runs, since the first mention stands before any option and would
/// be read as one: a ref whose short name starts with `-` is named by its full name.
///
/// # Errors
///
/// A revision that starts with `-` or is empty, before git runs; a revision naming no object, a
/// range, and one whose object is no commit, such as a tree, each an `Err` carrying git's reason
/// where git gives one, per `design@git@failed-git-is-an-error`; and any other failure of
/// `git rev-parse`, as [`Invocation::output`] says.
pub fn resolve_revision(root: &Path, revision: &str) -> io::Result<Resolved> {
    if revision.is_empty() || revision.starts_with('-') {
        return Err(io::Error::other(format!(
            "`{revision}` is no revision this resolves: a revision does not start with `-` and is \
             not empty; name a ref whose short name starts with `-` by its full name"
        )));
    }
    // `--` after the revisions makes git refuse a word that names no revision rather than read it
    // as a path; git echoes it as the last line.
    let out = git(root)
        .args([
            "rev-parse",
            revision,
            "--symbolic-full-name",
            revision,
            "--",
        ])
        .output()?;
    let (object, name) = resolved_lines(&String::from_utf8_lossy(&out)).ok_or_else(|| {
        io::Error::other(format!(
            "`{revision}` names no single revision: `git rev-parse` printed `{}`",
            String::from_utf8_lossy(&out).trim()
        ))
    })?;
    let peeled = git(root)
        .args([
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{object}^{{commit}}"),
        ])
        .output()?;
    Ok(Resolved {
        commit: printed_id(&peeled, "`git rev-parse`")?,
        ref_name: name,
    })
}

/// The object and the full ref name `git rev-parse <revision> --symbolic-full-name <revision> --`
/// printed in `printed`: one full object name, then at most one name, then `--`. The name is kept
/// where it opens with `refs/`; a pseudo-ref's own name, such as `HEAD` for a detached HEAD, is no
/// ref. `None` for any other shape: a range, which prints a second object opening with `^`, and a
/// revision naming two objects, such as `<merge>^@`, which prints a second full object name,
/// measured with git 2.53.0.
fn resolved_lines(printed: &str) -> Option<(ObjectId, Option<String>)> {
    let mut lines: Vec<&str> = printed.lines().collect();
    if lines.last() != Some(&"--") {
        return None;
    }
    lines.pop();
    let (first, rest) = lines.split_first()?;
    let object = ObjectId::from_hex(first)?;
    match rest {
        [] => Some((object, None)),
        [name] if !name.starts_with('^') && ObjectId::from_hex(name).is_none() => Some((
            object,
            name.starts_with("refs/").then(|| (*name).to_string()),
        )),
        _ => None,
    }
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
    /// The claim: `resolve_revision` gives, from one run, the commit a revision names, a tag
    /// peeled, and the full name of the ref it names, or none for an object that is no ref, a
    /// detached HEAD and an expression; it refuses a range, a range of two object names, which
    /// names no ref at its right end, a revision naming two commits, a name of nothing and a tree
    /// with git's reason, and a revision that starts with `-` before git runs. Mutations checked,
    /// in `resolved_lines`: `name.starts_with("refs/").then(|| (*name).to_string())` made
    /// `Some((*name).to_string())`, which names `HEAD` as a ref; the arm `[] => Some((object,
    /// None)),` removed, which refuses a revision that names no ref; the guard
    /// `!name.starts_with('^') && ObjectId::from_hex(name).is_none()` made
    /// `ObjectId::from_hex(name).is_none()`, which resolves `<hex>..<hex>` to its right end, and
    /// made `!name.starts_with('^')`, which resolves `<merge>^@` to its first parent; in
    /// `resolve_revision`, the peel made `Ok(Resolved { commit: object, ref_name: name })`, which
    /// gives the tag's object; and `revision.is_empty() || revision.starts_with('-')` made
    /// `revision.is_empty()`, which hands `-q` to git; each caught.
    #[test]
    fn a_revision_resolves_once_to_its_commit_and_the_ref_it_names() {
        let scratch = scratch_repository("resolve");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        for subject in ["first", "second"] {
            git(repo)
                .args(["commit", "-q", "--allow-empty", "-m", subject])
                .output()
                .expect("a commit");
        }
        let id =
            |r: &str| ObjectId::from_hex(&commit_of(repo, r).expect("a commit")).expect("an id");
        let (head, first) = (id("HEAD"), id("HEAD~1"));
        git(repo)
            .args(["update-ref", "refs/remotes/origin/main", first.as_str()])
            .output()
            .expect("a remote-tracking ref");
        git(repo)
            .args(["tag", "-a", "-m", "a tag", "v1", first.as_str()])
            .output()
            .expect("an annotated tag");
        let branch = String::from_utf8_lossy(
            &git(repo)
                .args(["symbolic-ref", "HEAD"])
                .output()
                .expect("the branch"),
        )
        .trim()
        .to_string();
        for (revision, commit, name) in [
            ("origin/main", &first, Some("refs/remotes/origin/main")),
            ("v1", &first, Some("refs/tags/v1")),
            ("HEAD", &head, Some(branch.as_str())),
            ("HEAD~1", &first, None),
            (head.as_str(), &head, None),
            (":/first", &first, None),
        ] {
            assert_eq!(
                resolve_revision(repo, revision).expect(revision),
                Resolved {
                    commit: commit.clone(),
                    ref_name: name.map(str::to_string)
                },
                "{revision}"
            );
        }
        git(repo)
            .args(["checkout", "-q", "--detach"])
            .output()
            .expect("a detached HEAD");
        assert_eq!(
            resolve_revision(repo, "HEAD").expect("HEAD"),
            Resolved {
                commit: head.clone(),
                ref_name: None
            }
        );
        let merge = String::from_utf8_lossy(
            &git(repo)
                .args(["commit-tree", "HEAD^{tree}", "-p", head.as_str(), "-p"])
                .args([first.as_str(), "-m", "a merge"])
                .output()
                .expect("a merge commit"),
        )
        .trim()
        .to_string();
        for refused in [
            "HEAD~1..HEAD",
            &format!("{first}..{head}"),
            &format!("{merge}^@"),
            "nowhere-at-all",
            "HEAD^{tree}",
        ] {
            assert!(resolve_revision(repo, refused).is_err(), "{refused}");
        }
        let outside = tempfile::TempDir::with_prefix("klarch-git-resolve-").expect("a directory");
        for refused in ["-q", ""] {
            let e = resolve_revision(outside.path(), refused)
                .expect_err(refused)
                .to_string();
            assert!(e.contains("does not start with `-`"), "{refused}: {e}");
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
