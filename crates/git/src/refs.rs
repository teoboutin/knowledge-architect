//! Refs read, created, moved and deleted: the compare-and-swap move, the create that overwrites no
//! ref but in the race `create_ref` names, the delete of a ref still at an expected value, the refs under a prefix, the full
//! name of the ref a revision names, the objects a notes ref annotates, the branch HEAD is on, and
//! when a ref last moved.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.
//!
//! **Every invocation here that creates, moves or deletes a ref carries `-c gc.auto=0`**: a
//! rewriter may write objects and refs and may not reorganise the caller's repository, which an
//! automatic `git gc` started by a write would do. Each is built unrun by a private function of
//! this module, which the tests read.
//!
//! **Each of them also carries `--no-deref`, so it writes the ref it names and never the ref a
//! symbolic ref of that name points to**: without it, `update-ref -d` of a symbolic ref deletes
//! its target, and a create through a dangling symbolic ref creates the ref it points to,
//! measured with git 2.53.0. A caller that means a branch HEAD is on names it, as
//! [`current_branch`] answers it, the chain of symbolic refs followed to its end.
//!
//! Every function that takes a ref name, a prefix of one or a notes ref, `move_ref`, `create_ref`,
//! `create_unique_ref`, `delete_ref`, `list_refs`, `ref_last_moved` and `noted_objects`, refuses
//! one that does not open with `refs/`, or `refs/notes/` for a notes ref, before git runs, so a
//! caller's word never reaches git as an option. `full_ref_name` takes a revision, which it hands
//! git after `--end-of-options`, and `current_branch` takes none. Every read answers a failure of git as an `Err`
//! carrying git's reason, per `design@git@failed-git-is-an-error`: an empty list of refs read from
//! a failed git would read as no other holder of a commit.

use crate::invocation::{git, Invocation};
use crate::objects::{printed_id, ObjectId};
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// `name`, where it is a full ref name; an `Err` naming it otherwise.
fn full_name(name: &str) -> io::Result<&str> {
    if name.starts_with("refs/") {
        Ok(name)
    } else {
        Err(io::Error::other(format!(
            "`{name}` is no full ref name: a ref is named from `refs/`"
        )))
    }
}

/// `git update-ref --no-deref <name> <new> <old>`, unrun, with `gc.auto=0`.
fn move_ref_invocation(root: &Path, name: &str, new: &ObjectId, old: &ObjectId) -> Invocation {
    git(root).args([
        "-c",
        "gc.auto=0",
        "update-ref",
        "--no-deref",
        name,
        new.as_str(),
        old.as_str(),
    ])
}

/// Move the ref `name` to `new`, only where it is at `old`, in one compare-and-swap of git's.
///
/// Where the ref is no longer at `old`, another writer having moved it, nothing moves: the lost
/// swap is an `Err`, never forced. A symbolic ref of that name is itself made a ref at `new`, and
/// the ref it pointed to stays as it was.
///
/// # Errors
///
/// - `name` is no full ref name, before git runs;
/// - the ref is not at `old`, or git fails, with git's reason, the ref as it was, as
///   [`Invocation::output`] says.
pub fn move_ref(root: &Path, name: &str, new: &ObjectId, old: &ObjectId) -> io::Result<()> {
    move_ref_invocation(root, full_name(name)?, new, old)
        .output()
        .map(|_| ())
}

/// `git update-ref --no-deref <name> <id> ""`, unrun, with `gc.auto=0`: the empty old value is
/// git's "must not exist".
fn create_ref_invocation(root: &Path, name: &str, id: &ObjectId) -> Invocation {
    git(root).args([
        "-c",
        "gc.auto=0",
        "update-ref",
        "--no-deref",
        name,
        id.as_str(),
        "",
    ])
}

/// Create the ref `name` at `id`, only where no ref of that name exists: git's create refuses a
/// ref of that name, and a symbolic ref of that name is refused first, by a read of its own, per
/// `design@git@a-ref-write-never-reaches-a-symbolic-ref-s-target`, which says on which git a symbolic
/// ref made between the read and the create is still replaced.
///
/// # Errors
///
/// - `name` is no full ref name, before git runs;
/// - a symbolic ref of that name exists, its target existing or not, which stays as it was;
/// - a ref of that name exists, which stays as it was, or git fails, with git's reason, as
///   [`Invocation::output`] says.
pub fn create_ref(root: &Path, name: &str, id: &ObjectId) -> io::Result<()> {
    let name = full_name(name)?;
    if is_symbolic_ref(root, name)? {
        return Err(io::Error::other(format!(
            "`{name}` is a symbolic ref: no ref was created"
        )));
    }
    create_ref_invocation(root, name, id).output().map(|_| ())
}

/// Whether the full name `name`, which opens with `refs/` and so reads as no option, is a symbolic ref, its target existing or not: `git symbolic-ref
/// -q` exits 0 for one, and 1 for a ref that is none or for no ref, measured with git 2.40.0,
/// 2.43.0 and 2.53.0. `for-each-ref`, which `list_refs` runs, lists no symbolic ref whose target
/// does not exist, measured on the same three.
fn is_symbolic_ref(root: &Path, name: &str) -> io::Result<bool> {
    let code = git(root)
        .args(["symbolic-ref", "-q", name])
        .accept(1)
        .code()?;
    Ok(code == 0)
}

/// Create a ref at `id` named `name`, or, where that name exists, `<name>-<n>` with the smallest
/// `n` from 2 that names no ref, and give the name created.
///
/// Each attempt is [`create_ref`]'s create, so no existing ref changes, whatever another writer
/// creates meanwhile, but in the race [`create_ref`] names: a name taken between the check and the
/// create is passed over for the next.
///
/// # Errors
///
/// - `name` is no full ref name, before git runs;
/// - git fails asked whether a name exists, or fails to create a name that does not exist, with
///   git's reason, as [`Invocation::output`] says; no ref is then created. A dangling symbolic
///   ref at a candidate name is such a name: `git show-ref --verify` reads it as no ref, and
///   [`create_ref`] refuses it, so the run ends there rather than passing over it, and nothing is
///   lost.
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

/// Whether a ref of the full name `name` exists: `git show-ref --verify --quiet` exits 0 for one,
/// 1 for none.
fn ref_exists(root: &Path, name: &str) -> io::Result<bool> {
    let code = git(root)
        .args(["show-ref", "--verify", "--quiet", name])
        .accept(1)
        .code()?;
    Ok(code == 0)
}

/// `git update-ref --no-deref -d <name> <old>`, unrun, with `gc.auto=0`.
fn delete_ref_invocation(root: &Path, name: &str, old: &ObjectId) -> Invocation {
    git(root).args([
        "-c",
        "gc.auto=0",
        "update-ref",
        "--no-deref",
        "-d",
        name,
        old.as_str(),
    ])
}

/// Delete the ref `name`, only where it is at `old`, with its reflog. A symbolic ref of that name
/// is deleted itself, and the ref it points to stays.
///
/// # Errors
///
/// - `name` is no full ref name, before git runs;
/// - the ref is not at `old`, or git fails, with git's reason, the ref as it was, as
///   [`Invocation::output`] says.
pub fn delete_ref(root: &Path, name: &str, old: &ObjectId) -> io::Result<()> {
    delete_ref_invocation(root, full_name(name)?, old)
        .output()
        .map(|_| ())
}

/// One ref, as [`list_refs`] lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRef {
    /// Its full name, such as `refs/heads/main`.
    pub name: String,
    /// The object it names, a symbolic ref's being its target's.
    pub id: ObjectId,
    /// The type of that object, as git names it: `commit`, `tree`, `blob` or `tag`, an annotated
    /// tag being `tag` and never peeled.
    pub object_type: String,
    /// The full name of the ref at the end of its chain of symbolic refs, where it is a symbolic
    /// ref, as `%(symref)` of `git for-each-ref` prints it, measured with git 2.53.0 over a chain
    /// of two; `None` otherwise.
    pub symref: Option<String>,
}

/// Every ref under `prefix`, a full ref name or a part of one ending at a `/`, such as
/// `refs/heads/`, with the object it names, that object's type, and the ref it points to where it
/// is a symbolic ref, sorted by name: `git for-each-ref`, which matches a prefix by whole
/// segments, and lists no symbolic ref whose target does not exist. `refs/` lists every ref.
///
/// # Errors
///
/// - `prefix` does not open with `refs/`, before git runs;
/// - git fails, with git's reason, as [`Invocation::output`] says; never an empty list.
pub fn list_refs(root: &Path, prefix: &str) -> io::Result<Vec<ListedRef>> {
    let out = git(root)
        .args([
            "for-each-ref",
            "--format=%(objectname) %(objecttype) %(refname) %(symref)",
            full_name(prefix)?,
        ])
        .output()?;
    // A ref name holds no space and no newline, which git refuses in one, and an object type is
    // one word; `%(symref)` is empty for a ref that is not symbolic.
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut fields = line.splitn(4, ' ');
            let mut field = || fields.next().unwrap_or_default();
            let (id, object_type, name, symref) = (field(), field(), field(), field());
            Ok(ListedRef {
                name: name.to_string(),
                id: printed_id(id.as_bytes(), "`git for-each-ref`")?,
                object_type: object_type.to_string(),
                symref: (!symref.is_empty()).then(|| symref.to_string()),
            })
        })
        .collect()
}

/// The full name of the branch HEAD is on, such as `refs/heads/main`, a branch with no commit yet
/// included, a chain of symbolic refs followed to its end; `None` where HEAD is on no branch:
/// detached, which `git symbolic-ref -q HEAD` tells by its exit code 1, or a symbolic ref to a ref
/// outside `refs/heads/`, such as a tag or a remote-tracking ref, which [`full_ref_name`] of
/// `HEAD` names.
///
/// # Errors
///
/// Any other failure of git, with git's reason, as [`Invocation::output`] says: never read as a
/// HEAD on no branch.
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

/// When the ref `name` last moved: the time of the newest entry of its reflog, read by
/// `git reflog show`; `None` where its reflog holds no entry, as for a ref git keeps no reflog
/// for, such as one outside `refs/heads/`, `refs/remotes/` and `refs/notes/` by default.
///
/// # Errors
///
/// - `name` is no full ref name, before git runs;
/// - no ref of that name exists, or git fails, with git's reason, as [`Invocation::output`] says;
/// - git prints an entry whose time this cannot read.
pub fn ref_last_moved(root: &Path, name: &str) -> io::Result<Option<SystemTime>> {
    // `%gd` with `--date=unix` prints `<name>@{<seconds>}`; the reflog is listed newest first, so
    // `-n 1` is the newest entry. `--` ends the revisions, so a file of the same name is no path.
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

/// The full name of the ref `revision` names, such as `refs/remotes/origin/main` for
/// `origin/main` and the branch HEAD is on for `HEAD`, a symbolic ref followed to the ref it
/// names; `None` where `revision` names an object and no ref, such as a hex object name, `HEAD~1`
/// or a detached HEAD, where it names a pseudo-ref outside `refs/`, such as `ORIG_HEAD`, and where
/// it names more than one ref, which git reports on stderr. A
/// revision that starts with `-` is read as a revision, never as an option. Needs `git` 2.30 or
/// newer, which reads `--end-of-options` in `rev-parse`.
///
/// # Errors
///
/// A revision that names nothing, or any other failure of git, with git's reason, as
/// [`Invocation::output`] says: never read as a revision that names no ref.
pub fn full_ref_name(root: &Path, revision: &str) -> io::Result<Option<String>> {
    // `--verify`: without it, git 2.53.0 prints `--end-of-options` itself as a line of the
    // answer, as it echoes every argument that is no revision; with it, the answer is the ref's
    // name alone, or no line where the revision names no ref.
    let out = git(root)
        .args([
            "rev-parse",
            "--verify",
            "--symbolic-full-name",
            "--end-of-options",
            revision,
        ])
        .output()?;
    // A detached HEAD prints `HEAD`, and a pseudo-ref its own name, measured with git 2.53.0:
    // neither is a ref under `refs/`.
    let name = String::from_utf8_lossy(&out).trim().to_string();
    Ok(name.starts_with("refs/").then_some(name))
}

/// Whether `name` is a valid branch name, as `git check-ref-format --branch` reads one: `feat/x`
/// is one, and `..`, `a..b`, a name with a space and a name that starts with `-` are not. A name
/// git expands, such as `@{-1}` for the branch checked out before, is no branch name here, since
/// the branch it names is another name: the answer is `true` only where git prints `name` back
/// unchanged.
///
/// # Errors
///
/// git cannot start, or exits with a code other than 0 and 128, which it gives a name it refuses;
/// an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn is_branch_name(root: &Path, name: &str) -> io::Result<bool> {
    let (code, out) = git(root)
        .args(["check-ref-format", "--branch", name])
        .accept(128)
        .code_and_output()?;
    let printed = out.strip_suffix(b"\n").unwrap_or(&out);
    Ok(code == 0 && printed == name.as_bytes())
}

/// Every object the notes ref `notes_ref` annotates, such as `refs/notes/commits`: the second
/// field of each line of `git notes --ref=<notes_ref> list`, in git's order. A note is bound to an
/// object's id, so a rewritten commit leaves the note on its old id.
///
/// # Errors
///
/// - `notes_ref` does not open with `refs/notes/`, before git runs;
/// - git fails, with git's reason, as [`Invocation::output`] says, or prints a line this cannot
///   read; never an empty list, which would read as no commit carrying a note.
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

/// The time `<name>@{<seconds>}` names, or `None` for no line.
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

    /// The claim: `is_branch_name` accepts a branch name with a `/` and refuses a name git refuses
    /// as a branch's, a name that starts with `-` included, and a name git expands to another
    /// branch's, `@{-1}` once a branch was checked out before. Mutation checked, in
    /// `is_branch_name`: `printed == name.as_bytes()` made `!printed.is_empty()`, which reads
    /// `@{-1}` as a branch name; caught.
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

    /// The claim (C4): a ref move whose expected old value is stale fails and leaves the ref as
    /// it was; a create over an existing ref fails and leaves it as it was; a create that must
    /// find a free name takes the next suffix `-<n>`, n from 2; a delete at a stale value fails;
    /// a name outside `refs/` is refused. Mutations checked: `old.as_str()` removed from
    /// `move_ref_invocation`, which forces the stale move; `""` removed from
    /// `create_ref_invocation`, which overwrites; `format!("{name}-{n}")` made
    /// `format!("{name}-{}", n + 1)`; and `Err(_) if ref_exists(root, &candidate)? => continue,`
    /// made `Err(_) => continue,` in `create_unique_ref`, which passes over a name git refuses for
    /// another reason than its existence, a ref under it, and creates the next; each caught.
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

    /// The claim (C5, refs): every invocation of this module that creates, moves or deletes a ref
    /// carries `-c gc.auto=0` before its subcommand, and `--no-deref`, with the old value of a move
    /// and of a delete.
    /// Mutation checked: `"gc.auto=0",` removed from `delete_ref_invocation`; caught.
    #[test]
    fn every_writing_invocation_of_the_refs_turns_automatic_gc_off() {
        let root = Path::new(".");
        let new = ObjectId::from_hex(&"a".repeat(40)).expect("an id");
        let old = ObjectId::from_hex(&"b".repeat(40)).expect("an id");
        let (a, b) = (new.as_str(), old.as_str());
        let expected: [(&str, Invocation, Vec<&str>); 3] = [
            (
                "move_ref",
                move_ref_invocation(root, "refs/heads/x", &new, &old),
                vec![
                    "-c",
                    "gc.auto=0",
                    "update-ref",
                    "--no-deref",
                    "refs/heads/x",
                    a,
                    b,
                ],
            ),
            (
                "create_ref",
                create_ref_invocation(root, "refs/heads/x", &new),
                vec![
                    "-c",
                    "gc.auto=0",
                    "update-ref",
                    "--no-deref",
                    "refs/heads/x",
                    a,
                    "",
                ],
            ),
            (
                "delete_ref",
                delete_ref_invocation(root, "refs/heads/x", &old),
                vec![
                    "-c",
                    "gc.auto=0",
                    "update-ref",
                    "--no-deref",
                    "-d",
                    "refs/heads/x",
                    b,
                ],
            ),
        ];
        for (function, invocation, args) in expected {
            assert_eq!(invocation.arguments(), args, "{function}");
        }
    }

    /// The claim (B1 of the adversarial review of `backups`): a delete, a move and a create of a
    /// name that is a symbolic ref write that name alone, never the ref it points to, and
    /// `list_refs` lists each ref's object type and the target of a symbolic ref; a create of a
    /// dangling symbolic ref's name is refused by the library itself, whatever git's version.
    /// Mutations checked: `"--no-deref",` removed from `delete_ref_invocation`, which deletes the
    /// target; from `move_ref_invocation`, which moves it; in `create_ref`, `if
    /// is_symbolic_ref(root, name)? {` made `if false && is_symbolic_ref(root, name)? {`; and in
    /// `list_refs`, `symref: (!symref.is_empty()).then(|| symref.to_string()),` made `symref:
    /// None,`; each caught. `"--no-deref",` removed from `create_ref_invocation` is caught by
    /// `every_writing_invocation_of_the_refs_turns_automatic_gc_off`, since the library's refusal
    /// comes first here.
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
        let listed = list_refs(root, "refs/").expect("a listing");
        let found = listed.iter().find(|r| r.name == link).expect("listed");
        assert_eq!(found.symref.as_deref(), Some("refs/heads/side"));
        assert_eq!(found.object_type, "commit");
        let side = listed
            .iter()
            .find(|r| r.name == "refs/heads/side")
            .expect("listed");
        assert_eq!(side.symref, None);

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
        assert_eq!(at(root, "refs/heads/nowhere"), None);
    }

    /// The claim: the branch HEAD is on is its full name, through a chain of symbolic refs; a
    /// detached HEAD, and a HEAD that is a symbolic ref to a tag or to a remote-tracking ref, are
    /// `None`; and a failure of git is an `Err`, never read as a detached HEAD. Mutations checked,
    /// in `current_branch`: `.accept(1)` removed, which reads a detached HEAD as a failure; and
    /// `Ok(target.starts_with("refs/heads/").then_some(target))` made `Ok(Some(target))`, which
    /// answers a tag as the branch; each caught.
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

    /// The claim: when a ref last moved is the time of its reflog's newest entry; a ref with no
    /// reflog entry answers `None`, and a ref that does not exist an `Err`. The reflog is written
    /// by hand, with fixed times. Mutation checked, in `ref_last_moved`: `"1",` made `"2",`, which
    /// reads the older entry of two; caught.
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

    /// The claim: a revision that names a ref answers its full name, a symbolic ref followed; one
    /// that names an object and no ref answers `None`, and so do a detached HEAD and a pseudo-ref
    /// outside `refs/`; one that names nothing is an `Err`, never `None`; and no line of git's own
    /// echo of `--end-of-options` is read as a name. Mutations checked, in `full_ref_name`:
    /// `"--verify",` removed, which reads the echoed `--end-of-options` as the name of `HEAD~1`;
    /// and `Ok(name.starts_with("refs/").then_some(name))` made
    /// `Ok((!name.is_empty()).then_some(name))`, which names a detached HEAD `HEAD`; each caught.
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

    /// The claim: the objects a notes ref annotates are read from every line of its listing, a
    /// notes ref with no note answers none, a name outside `refs/notes/` is refused before git
    /// runs, and a failure of git is an `Err`. Mutation checked, in `noted_objects`:
    /// `map_or("", |(_, object)| object)` made `map_or("", |(note, _)| note)`, which reads the
    /// note's own blob; caught.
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
