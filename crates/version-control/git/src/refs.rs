//! Reads, creates, moves and deletes refs. A write says which value it expects to find, per
//! `design@git@ref-writes-never-overwrite-another-writer`.
//!
//! When you add a function here:
//!
//! - Pass `--no-deref` to every write. Git otherwise writes or deletes the ref that a symbolic ref
//!   points to, per `grounding@version-control@writing-a-symbolic-ref-writes-its-target`.
//! - Pass every ref name from the caller through `full_name`. One that begins with `-` would
//!   otherwise reach git as an option. A revision cannot be checked that way and goes after
//!   `--end-of-options`.

use crate::invocation::{git, Invocation};
use crate::objects::{printed_id, ObjectId};
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Refuses a name that does not begin with `refs/`.
fn full_name(name: &str) -> io::Result<&str> {
    if name.starts_with("refs/") {
        Ok(name)
    } else {
        Err(io::Error::other(format!(
            "`{name}` is no full ref name: a ref is named from `refs/`"
        )))
    }
}

/// Move the ref `name` from `old` to `new` in one step.
///
/// If `name` is a symbolic ref, it becomes an ordinary one at `new`, and the ref it pointed to
/// stays as it was. To move the branch HEAD is on, name it with [`current_branch`].
///
/// # Errors
///
/// The ref then stays as it was.
///
/// - `name` does not begin with `refs/`.
/// - The ref is no longer at `old`, since someone else moved it, or git fails. The error carries
///   git's reason, as [`Invocation::output`] says.
pub fn move_ref(root: &Path, name: &str, new: &ObjectId, old: &ObjectId) -> io::Result<()> {
    let name = full_name(name)?;
    git(root)
        .args(["update-ref", "--no-deref", name, new.as_str(), old.as_str()])
        .output()
        .map(|_| ())
}

/// The empty last argument is git's "must not exist". Without it an existing ref is overwritten.
fn create_ref_invocation(root: &Path, name: &str, id: &ObjectId) -> Invocation {
    git(root).args(["update-ref", "--no-deref", name, id.as_str(), ""])
}

/// Create the ref `name` at `id`, only where none exists.
///
/// A symbolic ref is looked for first, since some versions of git replace one that points nowhere.
/// One that another process makes right after that look is still replaced there, per
/// `design@git@ref-writes-never-overwrite-another-writer`.
///
/// # Errors
///
/// - `name` does not begin with `refs/`.
/// - A ref or a symbolic ref of that name exists. It stays as it was.
/// - Git fails, with its reason.
pub(crate) fn create_ref(root: &Path, name: &str, id: &ObjectId) -> io::Result<()> {
    let name = full_name(name)?;
    if is_symbolic_ref(root, name)? {
        return Err(io::Error::other(format!(
            "`{name}` is a symbolic ref: no ref was created"
        )));
    }
    create_ref_invocation(root, name, id).output().map(|_| ())
}

/// Whether `name` is a symbolic ref, also one that points nowhere. `git symbolic-ref -q` exits 1
/// for an ordinary ref and for none. `for-each-ref` cannot answer this, since it leaves out a link
/// that points nowhere (both with git 2.40.0, 2.43.0 and 2.53.0).
fn is_symbolic_ref(root: &Path, name: &str) -> io::Result<bool> {
    let code = git(root)
        .args(["symbolic-ref", "-q", name])
        .accept(1)
        .code()?;
    Ok(code == 0)
}

/// Create a ref at `id` called `name`, or `<name>-2`, `<name>-3` and so on where that is taken, and
/// give the name used. A name that another process takes in the meantime is passed over, so neither
/// overwrites the other. The one exception is a symbolic ref, as
/// `design@git@ref-writes-never-overwrite-another-writer` explains.
///
/// # Errors
///
/// No ref is created then.
///
/// - `name` does not begin with `refs/`.
/// - Git fails, or refuses a name that is free, with its reason. A symbolic ref that points nowhere
///   counts as free here and is refused, so the search ends at it.
pub fn create_unique_ref(root: &Path, name: &str, id: &ObjectId) -> io::Result<String> {
    let name = full_name(name)?;
    let mut n = 1u64;
    loop {
        let candidate = if n == 1 {
            name.to_string()
        } else {
            format!("{name}-{n}")
        };
        n += 1;
        if ref_exists(root, &candidate)? {
            continue;
        }
        match create_ref(root, &candidate, id) {
            Ok(()) => return Ok(candidate),
            Err(_) if ref_exists(root, &candidate)? => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Whether git finds a ref called `name`. A symbolic ref that points nowhere is not found.
fn ref_exists(root: &Path, name: &str) -> io::Result<bool> {
    let code = git(root)
        .args(["show-ref", "--verify", "--quiet", name])
        .accept(1)
        .code()?;
    Ok(code == 0)
}

/// Delete the ref `name` and its reflog, only where it is at `old`. If it is a symbolic ref, the
/// ref it points to stays.
///
/// # Errors
///
/// The ref then stays as it was.
///
/// - `name` does not begin with `refs/`.
/// - The ref is not at `old`, or git fails, with its reason.
pub fn delete_ref(root: &Path, name: &str, old: &ObjectId) -> io::Result<()> {
    let name = full_name(name)?;
    git(root)
        .args(["update-ref", "--no-deref", "-d", name, old.as_str()])
        .output()
        .map(|_| ())
}

/// One ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRef {
    /// Its full name, such as `refs/heads/main`.
    pub name: String,
    /// The object it names. For a symbolic ref, the one its target names.
    pub id: ObjectId,
}

/// The refs under `prefix`, sorted by name. `prefix` is a full ref name or whole segments of one,
/// such as `refs/heads/`, or `refs/` for all. A symbolic ref that points nowhere is left out.
///
/// # Errors
///
/// `prefix` does not begin with `refs/`, or git fails, with its reason.
pub fn list_refs(root: &Path, prefix: &str) -> io::Result<Vec<ListedRef>> {
    let out = git(root)
        .args([
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            full_name(prefix)?,
        ])
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (id, name) = line.split_once(' ').unwrap_or_default();
            Ok(ListedRef {
                name: name.to_string(),
                id: printed_id(id.as_bytes(), "`git for-each-ref`")?,
            })
        })
        .collect()
}

/// The full name of the branch HEAD is on, such as `refs/heads/main`, also before its first commit.
/// Symbolic refs are followed to the last one.
///
/// `None` means that HEAD is detached, or names a ref outside `refs/heads/`, such as a tag.
/// [`full_ref_name`] of `HEAD` tells which.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn current_branch(root: &Path) -> io::Result<Option<String>> {
    let (code, out) = git(root)
        .args(["symbolic-ref", "-q", "HEAD"])
        .accept(1)
        .code_and_output()?;
    if code == 1 {
        return Ok(None);
    }
    let target = String::from_utf8_lossy(&out).trim().to_string();
    Ok(target.starts_with("refs/heads/").then_some(target))
}

/// When the ref `name` last moved, by its reflog. `None` means that the reflog holds no entry. By
/// default git keeps none for a ref outside `refs/heads/`, `refs/remotes/` and `refs/notes/`, and a
/// fresh clone has none for a remote branch such as `refs/remotes/origin/main`.
///
/// # Errors
///
/// - `name` does not begin with `refs/`, or no such ref exists.
/// - Git fails, with its reason, or prints an entry this cannot read.
pub fn ref_last_moved(root: &Path, name: &str) -> io::Result<Option<SystemTime>> {
    // This prints `<name>@{<seconds>}` for the newest entry. `--` keeps git from taking the name
    // for a file.
    let out = git(root)
        .args([
            "reflog",
            "show",
            "--date=unix",
            "--format=%gd",
            "-n",
            "1",
            full_name(name)?,
            "--",
        ])
        .output()?;
    reflog_time(&String::from_utf8_lossy(&out))
}

/// The full name of the ref `revision` names, such as `refs/remotes/origin/main` for `origin/main`.
/// Symbolic refs are followed, so `HEAD` gives its branch.
///
/// `None` means that it names an object but no ref under `refs/`, as an object name, `HEAD~1`, a
/// detached HEAD or `ORIG_HEAD` do, or that it fits several refs.
///
/// # Errors
///
/// `revision` names nothing, or git fails, with its reason. One that begins with `-` is read as a
/// revision, not as an option.
pub fn full_ref_name(root: &Path, revision: &str) -> io::Result<Option<String>> {
    // Without `--verify`, git prints `--end-of-options` as the first line of its answer, per
    // `grounding@version-control@configuration-changes-output`.
    let out = git(root)
        .args([
            "rev-parse",
            "--verify",
            "--symbolic-full-name",
            "--end-of-options",
            revision,
        ])
        .output()?;
    // A detached HEAD prints `HEAD`, and `ORIG_HEAD` its own name.
    let name = String::from_utf8_lossy(&out).trim().to_string();
    Ok(name.starts_with("refs/").then_some(name))
}

/// Whether git accepts `name` for a branch. `feat/x` is accepted, and `..`, `a b` and `-x` are not.
/// `@{-1}` is not either, since git expands it to the name of another branch.
///
/// Git also exits 128 when it cannot read its configuration. The answer is then `false` too.
///
/// # Errors
///
/// Git cannot start, or fails with another code than the 128 it gives a refused name.
pub fn is_branch_name(root: &Path, name: &str) -> io::Result<bool> {
    let (code, out) = git(root)
        .args(["check-ref-format", "--branch", name])
        .accept(128)
        .code_and_output()?;
    let printed = out.strip_suffix(b"\n").unwrap_or(&out);
    Ok(code == 0 && printed == name.as_bytes())
}

/// Whether a branch, a remote-tracking branch or a tag holds the commit `id`. Other refs do not
/// count, such as a stash or a backup, since a clone does not receive them.
///
/// # Errors
///
/// Git fails, as when this clone has no such commit.
pub fn on_a_branch_or_tag(root: &Path, id: &ObjectId) -> io::Result<bool> {
    git(root)
        .args(["for-each-ref", "--count=1", "--format=%(refname)"])
        .args([format!("--contains={id}")])
        .args(["refs/heads", "refs/remotes", "refs/tags"])
        .output()
        .map(|out| !out.is_empty())
}

/// The objects that have a note in `notes_ref`, such as `refs/notes/commits`, in git's order. A
/// note belongs to an id, so a rewritten commit leaves its note behind.
///
/// # Errors
///
/// - `notes_ref` does not begin with `refs/notes/`.
/// - Git fails, with its reason, or prints a line this cannot read.
pub fn noted_objects(root: &Path, notes_ref: &str) -> io::Result<Vec<ObjectId>> {
    if !notes_ref.starts_with("refs/notes/") {
        return Err(io::Error::other(format!(
            "`{notes_ref}` is no notes ref: a notes ref is named from `refs/notes/`"
        )));
    }
    let out = git(root)
        .args(["notes", &format!("--ref={notes_ref}"), "list"])
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let annotated = line.split_once(' ').map_or("", |(_, object)| object);
            printed_id(annotated.as_bytes(), "`git notes list`")
        })
        .collect()
}

/// Reads the time in `<name>@{<seconds>}`, or `None` where nothing was printed.
fn reflog_time(printed: &str) -> io::Result<Option<SystemTime>> {
    let line = printed.trim();
    if line.is_empty() {
        return Ok(None);
    }
    line.rsplit_once("@{")
        .and_then(|(_, rest)| rest.strip_suffix('}'))
        .and_then(|s| s.parse::<u64>().ok())
        .map(|s| Some(SystemTime::UNIX_EPOCH + Duration::from_secs(s)))
        .ok_or_else(|| {
            io::Error::other(format!(
                "`git reflog show` printed `{line}`, whose time this cannot read"
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, isolated_repository, write};

    /// Git exits 0 for `@{-1}` once another branch was checked out, and prints that branch.
    #[test]
    fn a_branch_name_is_checked_as_git_checks_one() {
        let scratch = isolated_repository("branch-name");
        let root = scratch.path();
        write(root, "a.md", "# A\n");
        commit_all(root, "the first commit");
        git(root)
            .args(["checkout", "-q", "-b", "other"])
            .output()
            .expect("a branch");
        git(root)
            .args(["checkout", "-q", "-"])
            .output()
            .expect("back");
        assert!(is_branch_name(root, "feat/x").expect("an answer"));
        for refused in ["..", "a..b", "a b", "-x", "@{-1}", "HEAD", ""] {
            assert!(
                !is_branch_name(root, refused).expect("an answer"),
                "`{refused}` read as a branch name"
            );
        }
    }

    fn at(root: &Path, name: &str) -> Option<String> {
        list_refs(root, name)
            .expect("a listing")
            .into_iter()
            .find(|r| r.name == name)
            .map(|r| r.id.to_string())
    }

    /// A stale move or delete, and a create over an existing ref, would lose another session's
    /// work. The ref `clash/a` makes git refuse the name `clash` although no ref of that name
    /// exists. The search must then stop, not go on to `clash-2`.
    #[test]
    fn a_stale_move_and_a_create_over_an_existing_ref_fail_and_leave_it_as_it_was() {
        let scratch = isolated_repository("refs");
        let root = scratch.path();
        write(root, "a.md", "a\n");
        let first = commit_all(root, "first");
        write(root, "a.md", "b\n");
        let second = commit_all(root, "second");
        let name = "refs/heads/topic";
        create_ref(root, name, &first).expect("created");
        assert_eq!(at(root, name).as_deref(), Some(first.as_str()));

        assert!(
            move_ref(root, name, &first, &second).is_err(),
            "stale old value"
        );
        assert_eq!(at(root, name).as_deref(), Some(first.as_str()));
        move_ref(root, name, &second, &first).expect("moved");
        assert_eq!(at(root, name).as_deref(), Some(second.as_str()));

        assert!(create_ref(root, name, &first).is_err(), "it exists");
        assert_eq!(at(root, name).as_deref(), Some(second.as_str()));

        let backup = "refs/klarch-test/main/20261205T101530Z";
        let names: Vec<String> = (0..3)
            .map(|_| create_unique_ref(root, backup, &first).expect("a free name"))
            .collect();
        assert_eq!(
            names,
            [
                backup.to_string(),
                format!("{backup}-2"),
                format!("{backup}-3")
            ]
        );

        let clash = "refs/klarch-test/clash";
        create_ref(root, &format!("{clash}/a"), &first).expect("a ref under the name");
        assert!(
            create_unique_ref(root, clash, &first).is_err(),
            "a ref under the name"
        );
        assert_eq!(at(root, &format!("{clash}-2")), None);

        assert!(delete_ref(root, name, &first).is_err(), "stale old value");
        assert_eq!(at(root, name).as_deref(), Some(second.as_str()));
        delete_ref(root, name, &second).expect("deleted");
        assert_eq!(at(root, name), None);

        for refused in ["HEAD", "main", "-d"] {
            assert!(
                move_ref(root, refused, &first, &second).is_err(),
                "{refused}"
            );
            assert!(create_ref(root, refused, &first).is_err(), "{refused}");
            assert!(list_refs(root, refused).is_err(), "{refused}");
        }
    }
    /// The library refuses to create over a symbolic ref. The last lines run git's own command
    /// without that check, since a link can appear in between, and show that the target stays
    /// untouched.
    #[test]
    fn a_write_of_a_symbolic_ref_never_reaches_its_target() {
        let scratch = isolated_repository("symbolic");
        let root = scratch.path();
        write(root, "a.md", "a\n");
        let first = commit_all(root, "first");
        write(root, "a.md", "b\n");
        let second = commit_all(root, "second");
        create_ref(root, "refs/heads/side", &first).expect("a branch");
        let symbolic = |name: &str, target: &str| {
            git(root)
                .args(["symbolic-ref", name, target])
                .output()
                .expect("a symbolic ref");
        };
        let link = "refs/klarch-test/link";
        symbolic(link, "refs/heads/side");
        move_ref(root, link, &second, &first).expect("moved");
        assert_eq!(at(root, "refs/heads/side").as_deref(), Some(first.as_str()));
        assert_eq!(at(root, link).as_deref(), Some(second.as_str()));

        symbolic(link, "refs/heads/side");
        delete_ref(root, link, &first).expect("deleted");
        assert_eq!(at(root, link), None);
        assert_eq!(at(root, "refs/heads/side").as_deref(), Some(first.as_str()));

        symbolic(link, "refs/heads/nowhere");
        let refused = create_ref(root, link, &first).expect_err("a dangling link");
        assert!(
            refused.to_string().contains("is a symbolic ref"),
            "the library's own refusal: {refused}"
        );
        // Git 2.40.0 and 2.43.0 replace the link and 2.53.0 refuses. None writes the target.
        let _ = create_ref_invocation(root, link, &first).output();
        assert_eq!(at(root, "refs/heads/nowhere"), None);
    }

    /// A caller that took a tag or a remote ref for the current branch would move it. A failure
    /// must not read as a detached HEAD either.
    #[test]
    fn the_current_branch_is_none_on_a_detached_head_and_an_error_outside_a_repository() {
        let scratch = isolated_repository("current-branch");
        let root = scratch.path();
        let first = commit_all(root, "first");
        assert_eq!(
            current_branch(root).expect("a branch").as_deref(),
            Some("refs/heads/main")
        );
        let symbolic = |name: &str, target: &str| {
            git(root)
                .args(["symbolic-ref", name, target])
                .output()
                .expect("a symbolic ref");
        };
        symbolic("refs/heads/alias", "refs/heads/main");
        symbolic("HEAD", "refs/heads/alias");
        assert_eq!(
            current_branch(root).expect("a chain").as_deref(),
            Some("refs/heads/main")
        );
        create_ref(root, "refs/tags/base", &first).expect("a tag");
        create_ref(root, "refs/remotes/origin/main", &first).expect("a remote-tracking ref");
        for target in ["refs/tags/base", "refs/remotes/origin/main"] {
            symbolic("HEAD", target);
            assert_eq!(current_branch(root).expect(target), None, "{target}");
        }
        symbolic("HEAD", "refs/heads/main");
        git(root)
            .args(["checkout", "-q", "--detach"])
            .output()
            .expect("detached");
        assert_eq!(current_branch(root).expect("detached"), None);
        let outside =
            tempfile::TempDir::with_prefix("klarch-git-branch-nonrepo-").expect("a directory");
        assert!(current_branch(outside.path()).is_err());
        assert!(list_refs(outside.path(), "refs/").is_err());
    }

    /// The reflog is written by hand so that the two times are known.
    #[test]
    fn a_ref_last_moved_at_its_newest_reflog_entry() {
        let scratch = isolated_repository("reflog");
        let root = scratch.path();
        let first = commit_all(root, "first");
        let second = commit_all(root, "second");
        let name = "refs/remotes/origin/main";
        create_ref(root, name, &second).expect("created");
        let zero = "0".repeat(40);
        std::fs::write(
            root.join(".git/logs/refs/remotes/origin/main"),
            format!(
                "{zero} {first} f <f@x> 1000000000 +0000\tfetch: one\n\
                 {first} {second} f <f@x> 1000000500 +0000\tfetch: two\n"
            ),
        )
        .expect("a reflog");
        assert_eq!(
            ref_last_moved(root, name).expect("a time"),
            Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_500))
        );
        create_ref(root, "refs/klarch-test/x", &first).expect("created");
        assert_eq!(
            ref_last_moved(root, "refs/klarch-test/x").expect("no reflog"),
            None
        );
        assert!(ref_last_moved(root, "refs/remotes/origin/none").is_err());
    }

    /// `HEAD~1` shows whether git's echo of `--end-of-options` is taken for a ref.
    #[test]
    fn a_revision_names_its_ref_in_full_or_none() {
        let scratch = isolated_repository("full-ref-name");
        let root = scratch.path();
        let first = commit_all(root, "first");
        commit_all(root, "second");
        create_ref(root, "refs/remotes/origin/main", &first).expect("created");
        let name = |rev: &str| full_ref_name(root, rev).expect(rev);
        assert_eq!(
            name("origin/main").as_deref(),
            Some("refs/remotes/origin/main")
        );
        assert_eq!(name("HEAD").as_deref(), Some("refs/heads/main"));
        assert_eq!(name("main").as_deref(), Some("refs/heads/main"));
        assert_eq!(name("HEAD~1"), None);
        assert_eq!(name(first.as_str()), None);
        assert!(full_ref_name(root, "nothing-here").is_err());
        assert!(full_ref_name(root, "-x").is_err());
        git(root)
            .args(["update-ref", "ORIG_HEAD", first.as_str()])
            .output()
            .expect("a pseudo-ref");
        assert_eq!(name("ORIG_HEAD"), None);
        git(root)
            .args(["checkout", "-q", "--detach"])
            .output()
            .expect("detached");
        assert_eq!(name("HEAD"), None);
    }

    /// A ref outside the three places keeps a commit in this clone alone.
    #[test]
    fn branches_remote_branches_and_tags_hold_a_commit_and_other_refs_do_not() {
        let scratch = isolated_repository("holders");
        let root = scratch.path();
        let parent = commit_all(root, "parent");
        let child = commit_all(root, "child");
        git(root)
            .args(["checkout", "-q", "--orphan", "other"])
            .output()
            .expect("an orphan branch");
        commit_all(root, "other");
        git(root)
            .args(["branch", "-q", "-D", "main"])
            .output()
            .expect("deleted");
        let held = || on_a_branch_or_tag(root, &parent).expect("an answer");
        create_ref(root, "refs/backup/main", &child).expect("created");
        assert!(!held());
        for name in ["refs/heads/a", "refs/remotes/origin/a", "refs/tags/a"] {
            create_ref(root, name, &child).expect("created");
            assert!(held(), "{name}");
            delete_ref(root, name, &child).expect("deleted");
            assert!(!held(), "{name}");
        }
    }

    /// Each line of the listing names the note first and the object second.
    #[test]
    fn the_objects_a_notes_ref_annotates() {
        let scratch = isolated_repository("notes");
        let root = scratch.path();
        let first = commit_all(root, "first");
        let second = commit_all(root, "second");
        for (commit, text) in [(&first, "one"), (&second, "two")] {
            git(root)
                .args([
                    "notes",
                    "--ref=refs/notes/review",
                    "add",
                    "-m",
                    text,
                    commit.as_str(),
                ])
                .output()
                .expect("a note");
        }
        let mut noted = noted_objects(root, "refs/notes/review").expect("a listing");
        noted.sort();
        let mut expected = vec![first.clone(), second.clone()];
        expected.sort();
        assert_eq!(noted, expected);
        assert_eq!(
            noted_objects(root, "refs/notes/none").expect("empty"),
            vec![]
        );
        assert!(noted_objects(root, "refs/heads/main").is_err());
        let outside =
            tempfile::TempDir::with_prefix("klarch-git-notes-nonrepo-").expect("a directory");
        assert!(noted_objects(outside.path(), "refs/notes/commits").is_err());
    }
}
