//! The rewrites of a range of commits, composed of the objects and refs of the library: today the
//! reword, which replaces the messages of commits and keeps every tree.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`. A rewrite writes objects through
//! `path@git@src/objects.rs`, whose writing invocations carry `-c gc.auto=0`, and moves no ref:
//! which ref moves, and when, is its caller's.

use crate::objects::{
    check_commit_object, read_commit_object, write_commit_object, CommitCheck, CommitObject,
    ObjectId,
};
use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::Path;

/// Why a message cannot be a commit's: it holds a NUL byte, which a commit object cannot carry,
/// since git reads the message as text ending at the first NUL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageError {
    offset: usize,
}

impl MessageError {
    /// The offset of the first NUL byte in the message.
    pub fn offset(&self) -> usize {
        self.offset
    }
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the message holds a NUL byte at byte {}, which a commit object cannot carry",
            self.offset
        )
    }
}

impl std::error::Error for MessageError {}

/// Whether `message` can be a commit's message: an `Err` where it holds a NUL byte.
///
/// Pure: it runs no git and writes nothing, so a plan that writes nothing refuses the message too.
/// It holds on every git version, where git's own check of a commit, from git 2.40, refuses such a
/// message only as it writes it, and an older git writes it. [`reword`] runs it on every message
/// before any write.
///
/// # Errors
///
/// [`MessageError`], naming the offset of the first NUL byte.
pub fn check_message(message: &[u8]) -> Result<(), MessageError> {
    match message.iter().position(|b| *b == 0) {
        Some(offset) => Err(MessageError { offset }),
        None => Ok(()),
    }
}

/// What a rewrite wrote: the new head, and each old commit whose rewrite dropped its signature
/// headers, oldest first, which a caller names to its user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    /// The commit that takes the place of the last commit of the range.
    pub head: ObjectId,
    /// Each commit of the range, by its old id, that carried a signature and was rewritten.
    pub signatures_dropped: Vec<ObjectId>,
}

/// Why [`reword`] wrote nothing, or stopped.
#[derive(Debug)]
pub enum RewordError {
    /// No commit to replay was given.
    EmptyRange,
    /// A message is given for a commit that is not among those replayed.
    NotInRange(ObjectId),
    /// The message given for `commit` cannot be a commit's.
    Message {
        /// The commit the message is for.
        commit: ObjectId,
        /// Why.
        error: MessageError,
    },
    /// `commit` does not have exactly one parent, the commit before it, or, for the first, the
    /// base: a merge, a root commit, or a list that is no chain. `parents` is what its own object
    /// names, whatever a replace ref or a grafts file says.
    NotLinear {
        /// The commit.
        commit: ObjectId,
        /// The parents its object names.
        parents: Vec<ObjectId>,
    },
    /// git failed, with its reason; objects written before the failure are reached by no ref.
    Git(io::Error),
}

impl fmt::Display for RewordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RewordError::EmptyRange => f.write_str("no commit to reword was given"),
            RewordError::NotInRange(commit) => {
                write!(f, "commit {commit} is not among the commits replayed")
            }
            RewordError::Message { commit, error } => write!(f, "commit {commit}: {error}"),
            RewordError::NotLinear { commit, parents } => write!(
                f,
                "commit {commit} names {} parent(s), and a reword replays only commits whose one \
                 parent is the commit before them",
                parents.len()
            ),
            RewordError::Git(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for RewordError {}

/// Every reason [`reword`] refuses to replay `commits`, oldest first, each with its raw object, over
/// `base`, with `messages`, in the order found; empty where the replay may run. Pure: it runs no git,
/// so a caller that plans a reword and writes nothing makes the same checks over objects it read.
///
/// The checks, each reported as the variant of [`RewordError`] it names:
///
/// - [`RewordError::EmptyRange`]: `commits` is empty;
/// - [`RewordError::NotLinear`]: a commit whose object does not name exactly one parent, the
///   commit before it, or `base` for the first; the parents are read from the objects themselves,
///   so a merge stays a merge where a replace ref or a grafts file shows it with one parent;
/// - [`RewordError::Message`]: a message [`check_message`] refuses;
/// - [`RewordError::NotInRange`]: a commit of `messages` that is not one of `commits`.
///
/// It never gives [`RewordError::Git`].
pub fn reword_refusals(
    base: &ObjectId,
    commits: &[(ObjectId, CommitObject)],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
) -> Vec<RewordError> {
    let mut refusals = Vec::new();
    if commits.is_empty() {
        refusals.push(RewordError::EmptyRange);
    }
    let mut previous = base;
    for (commit, object) in commits {
        let parents = object.parents();
        if !matches!(&parents[..], [one] if one == previous) {
            refusals.push(RewordError::NotLinear {
                commit: commit.clone(),
                parents,
            });
        }
        previous = commit;
    }
    for (commit, message) in messages {
        if let Err(error) = check_message(message) {
            refusals.push(RewordError::Message {
                commit: commit.clone(),
                error,
            });
        }
        if !commits.iter().any(|(c, _)| c == commit) {
            refusals.push(RewordError::NotInRange(commit.clone()));
        }
    }
    refusals
}

/// Replay `commits`, oldest first, over `base`, each with the message `messages` gives it or its
/// own, every tree kept, and give the new head with each commit whose signature was dropped.
///
/// **Nothing is written until every check has passed**: each commit's raw object is read by
/// [`read_commit_object`], and [`reword_refusals`] makes every check over the objects; the first
/// refusal it finds is the error.
///
/// Then each commit is written again by [`CommitObject::rewritten`] with its tree, its new
/// parent and its message: the commits before the first one `messages` names change in nothing
/// and keep their ids and their signatures, and every commit after it differs from its old self in
/// its `parent` line, its message where `messages` names it, and its dropped signature headers. A
/// message is taken byte for byte, its end included. No ref moves.
///
/// # Errors
///
/// - before any write: each refusal of [`reword_refusals`], and [`RewordError::Git`] where git
///   fails to read a commit;
/// - [`RewordError::Git`] where git fails to write a commit, with git's reason.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`crate::Invocation::output`] says.
pub fn reword(
    root: &Path,
    base: &ObjectId,
    commits: &[ObjectId],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
) -> Result<Rewritten, RewordError> {
    let mut objects: Vec<(ObjectId, CommitObject)> = Vec::with_capacity(commits.len());
    for commit in commits {
        let object = read_commit_object(root, commit).map_err(RewordError::Git)?;
        objects.push((commit.clone(), object));
    }
    if let Some(refused) = reword_refusals(base, &objects, messages).into_iter().next() {
        return Err(refused);
    }
    replay(base, &objects, messages, |_, new| {
        write_commit_object(root, new).map_err(RewordError::Git)
    })
}

/// The first commit of `commits`, oldest first, each with its raw object, whose new object, as
/// [`reword`] would write it over `base` with `messages`, git's own object check refuses, with
/// git's reason; `None` where git accepts every one. Nothing is written: each new object is hashed
/// without `-w`, which makes the check [`write_commit_object`] makes, and its id is the next
/// commit's parent, as in the replay, so the check runs over the objects [`reword`] would write.
/// The commits after a refused one are not checked, since their parent has no id; [`reword`]
/// stops at the same commit.
///
/// The caller has found no refusal of [`reword_refusals`] over the same arguments, which
/// [`reword`] makes before it writes; over a range those refuse, the answer is that of a replay
/// [`reword`] never runs. The check is git's: from git 2.40 it refuses, among others, an author or
/// committer line with no email and a message holding a NUL byte.
///
/// # Errors
///
/// An `Err` carrying git's reason where git fails, as distinct from refusing an object.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`crate::Invocation::output`] says.
pub fn reword_object_refusal(
    root: &Path,
    base: &ObjectId,
    commits: &[(ObjectId, CommitObject)],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
) -> io::Result<Option<(ObjectId, String)>> {
    let stopped = replay(
        base,
        commits,
        messages,
        |commit, new| match check_commit_object(root, new).map_err(Stop::Git)? {
            CommitCheck::Accepted(id) => Ok(id),
            CommitCheck::Refused(reason) => Err(Stop::Refused(commit.clone(), reason)),
        },
    );
    match stopped {
        Ok(_) => Ok(None),
        Err(Stop::Refused(commit, reason)) => Ok(Some((commit, reason))),
        Err(Stop::Git(e)) => Err(e),
    }
}

/// Why [`reword_object_refusal`] stopped its replay.
enum Stop {
    Refused(ObjectId, String),
    Git(io::Error),
}

/// Each of `commits`, oldest first, written again over `base` by [`CommitObject::rewritten`] with
/// its tree, its new parent and the message `messages` gives it or its own, `hash` giving the id
/// of each object that differs from the old, its old commit beside it; a commit that does not
/// differ keeps its id. The one replay [`reword`] writes and [`reword_object_refusal`] checks.
fn replay<E>(
    base: &ObjectId,
    commits: &[(ObjectId, CommitObject)],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
    mut hash: impl FnMut(&ObjectId, &CommitObject) -> Result<ObjectId, E>,
) -> Result<Rewritten, E> {
    let mut parent = base.clone();
    let mut signatures_dropped = Vec::new();
    for (commit, object) in commits {
        let message = messages.get(commit).map_or(object.message(), Vec::as_slice);
        let new = object.rewritten(&object.tree(), std::slice::from_ref(&parent), message);
        parent = if new == *object {
            commit.clone()
        } else {
            if object.is_signed() {
                signatures_dropped.push(commit.clone());
            }
            hash(commit, &new)?
        };
    }
    Ok(Rewritten {
        head: parent,
        signatures_dropped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::git;
    use crate::invocation::tests::{
        commit_all, hash_raw, isolated_repository, object_counts, write,
    };

    /// A tree holding one file `a.md` with `text`.
    fn tree_of(repo: &Path, text: &str) -> ObjectId {
        let blob = hash_raw(repo, "blob", text.as_bytes());
        crate::make_tree(
            repo,
            &[crate::TreeEntry {
                mode: "100644".to_string(),
                kind: crate::ObjectKind::Blob,
                id: blob,
                name: b"a.md".to_vec(),
            }],
        )
        .expect("a tree")
    }

    const SIGNATURE: &str =
        "gpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEz\n -----END PGP SIGNATURE-----\n";

    /// A signed commit with fixed dates, an `encoding` header and a message holding `#` lines and
    /// trailing blank lines, written raw.
    fn signed(repo: &Path, tree: &ObjectId, parent: &ObjectId, n: u32) -> (ObjectId, String) {
        let raw = format!(
            "tree {tree}\nparent {parent}\nauthor A <a@x> 100000000{n} +0100\n\
             committer C <c@x> 100000010{n} +0100\nencoding ISO-8859-1\n{SIGNATURE}\n\
             subject {n}\n\n# a line opening with a hash\nbody\n\n\n"
        );
        (hash_raw(repo, "commit", raw.as_bytes()), raw)
    }

    fn raw_of(repo: &Path, id: &ObjectId) -> String {
        String::from_utf8(
            crate::read_commit_object(repo, id)
                .expect("a commit")
                .raw()
                .to_vec(),
        )
        .expect("UTF-8")
    }

    /// The claim (C2): a commit before the first one reworded keeps its id and its signature; the
    /// one reworded differs from the old only in its message and its dropped signature headers;
    /// one after it differs only in its `parent` line and its dropped signature headers; and the
    /// run names each commit whose signature it dropped, and no unsigned commit it rewrote.
    /// Mutations checked: `SIGNATURE_HEADERS.contains(&name)` made `false` in
    /// `CommitObject::rewritten`, which keeps the signature; `write_commit_object(root, &new)`
    /// replaced in `reword` by a `git commit-tree` of the new tree and parent, which drops every
    /// other header; `if object.is_signed() {` made `if true {` in `reword`, which names the
    /// unsigned commit; each caught.
    #[test]
    fn a_reword_changes_the_message_it_names_and_the_parents_after_it_and_nothing_else() {
        let scratch = isolated_repository("reword");
        let repo = scratch.path();
        write(repo, "a.md", "base\n");
        let base = commit_all(repo, "base");
        let (one, raw_one) = signed(repo, &tree_of(repo, "one\n"), &base, 1);
        let (two, raw_two) = signed(repo, &tree_of(repo, "two\n"), &one, 2);
        let (three, raw_three) = signed(repo, &tree_of(repo, "three\n"), &two, 3);
        let four = hash_raw(
            repo,
            "commit",
            format!(
                "tree {}\nparent {three}\nauthor A <a@x> 1000000004 +0100\n\
                 committer C <c@x> 1000000104 +0100\n\nunsigned\n",
                tree_of(repo, "four\n")
            )
            .as_bytes(),
        );
        let message = b"reworded\n\n# kept as given\n\n".to_vec();
        let messages = BTreeMap::from([(two.clone(), message)]);

        let done = reword(
            repo,
            &base,
            &[one.clone(), two.clone(), three.clone(), four],
            &messages,
        )
        .expect("reworded");

        assert_eq!(done.signatures_dropped, [two.clone(), three.clone()]);
        assert_eq!(raw_of(repo, &one), raw_one);
        let parent_of = |id: &ObjectId| {
            crate::read_commit_object(repo, id)
                .expect("a commit")
                .parents()
                .remove(0)
        };
        let new_three = parent_of(&done.head);
        let new_two = parent_of(&new_three);
        let unsigned_two = raw_two.replace(SIGNATURE, "");
        let expected_two = format!(
            "{}\nreworded\n\n# kept as given\n\n",
            &unsigned_two[..unsigned_two.find("\n\n").expect("a blank line") + 1]
        );
        assert_eq!(raw_of(repo, &new_two), expected_two);
        let expected_three = raw_three
            .replace(SIGNATURE, "")
            .replace(&format!("parent {two}"), &format!("parent {new_two}"));
        assert_eq!(raw_of(repo, &new_three), expected_three);
    }

    /// The claim (C18, `git`'s part): a message holding a NUL byte is refused by
    /// `check_message`, which writes nothing, and `reword` refuses it naming the commit before it
    /// writes any object, on every git version. Mutations checked: `Some(offset) =>
    /// Err(MessageError { offset })` made `Some(_) => Ok(())` in `check_message`, caught by the
    /// pure assertion; and the call of `check_message` removed from `reword_refusals`, caught, since git
    /// 2.40 or newer refuses the message only as it writes it, an `Err` of another variant.
    #[test]
    fn a_message_holding_a_nul_byte_is_refused_before_any_write() {
        assert_eq!(check_message(b"sub\0ject").map_err(|e| e.offset()), Err(3));
        assert_eq!(check_message(b"subject\n\n# body\n"), Ok(()));
        let scratch = isolated_repository("reword-nul");
        let repo = scratch.path();
        let base = commit_all(repo, "base");
        write(repo, "a.md", "a\n");
        let one = commit_all(repo, "one");
        let two = commit_all(repo, "two");
        let before = object_counts(repo);
        let messages = BTreeMap::from([(one.clone(), b"bad\0message\n".to_vec())]);
        match reword(repo, &base, &[one.clone(), two], &messages) {
            Err(RewordError::Message { commit, error }) => {
                assert_eq!(commit, one);
                assert_eq!(error.offset(), 3);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(object_counts(repo), before);
    }

    /// The claim (C15, `git`'s part): `reword` writes nothing for a range holding a merge, nor
    /// where a replace ref or a `.git/info/grafts` line makes the merge look single-parent, since
    /// it reads each commit's parents from its raw object; nor for a list that is no chain.
    /// Mutation checked: `"--no-replace-objects",` removed from `read_commit_object`, which the
    /// replace case sees as a merge accepted; caught. The grafts case is a regression guard: the
    /// parents are read from the object's bytes, which no grafts line changes, and a read of
    /// `git --no-replace-objects rev-list --parents -n 1` in their place was caught by it when the
    /// check sat in `reword` itself.
    #[test]
    fn a_reword_writes_nothing_over_a_merge_whatever_hides_its_parents() {
        let scratch = isolated_repository("reword-merge");
        let repo = scratch.path();
        write(repo, "a.md", "base\n");
        let base = commit_all(repo, "base");
        write(repo, "a.md", "x\n");
        let x = commit_all(repo, "x");
        let tree = tree_of(repo, "merged\n");
        let merge = hash_raw(
            repo,
            "commit",
            format!(
                "tree {tree}\nparent {x}\nparent {base}\nauthor A <a@x> 1000000000 +0000\n\
                 committer C <c@x> 1000000000 +0000\n\nmerge\n"
            )
            .as_bytes(),
        );
        let after = hash_raw(
            repo,
            "commit",
            format!(
                "tree {tree}\nparent {merge}\nauthor A <a@x> 1000000001 +0000\n\
                 committer C <c@x> 1000000001 +0000\n\nafter\n"
            )
            .as_bytes(),
        );
        let range = [merge.clone(), after.clone()];
        let messages = BTreeMap::from([(after.clone(), b"new\n".to_vec())]);
        let refused = |what: &str| {
            let before = object_counts(repo);
            match reword(repo, &x, &range, &messages) {
                Err(RewordError::NotLinear { commit, parents }) => {
                    assert_eq!(commit, merge, "{what}");
                    assert_eq!(parents, [x.clone(), base.clone()], "{what}");
                }
                other => panic!("{what}: {other:?}"),
            }
            assert_eq!(object_counts(repo), before, "{what}");
        };
        refused("a merge");

        git(repo)
            .args(["replace", "--graft", merge.as_str(), x.as_str()])
            .output()
            .expect("a replace graft");
        refused("a replace graft");
        git(repo)
            .args(["replace", "-d", merge.as_str()])
            .output()
            .expect("the graft removed");

        std::fs::create_dir_all(repo.join(".git/info")).expect("info");
        std::fs::write(repo.join(".git/info/grafts"), format!("{merge} {x}\n")).expect("grafts");
        refused("a grafts line");
        std::fs::remove_file(repo.join(".git/info/grafts")).expect("grafts removed");

        match reword(repo, &base, &[x.clone(), after.clone()], &messages) {
            Err(RewordError::NotLinear { commit, .. }) => assert_eq!(commit, after),
            other => panic!("no chain: {other:?}"),
        }
        assert!(matches!(
            reword(repo, &base, std::slice::from_ref(&x), &messages),
            Err(RewordError::NotInRange(c)) if c == after
        ));
        assert!(matches!(
            reword(repo, &base, &[], &BTreeMap::new()),
            Err(RewordError::EmptyRange)
        ));
    }

    /// A commit object over the empty tree, `n` in its dates, with `parents` and `message`, built
    /// from its bytes with no git.
    fn object(parents: &[&ObjectId], n: u32, message: &str) -> CommitObject {
        let mut raw = format!("tree {}\n", "4b825dc642cb6eb9a060e54bf8d69288fbee4904");
        for p in parents {
            raw.push_str(&format!("parent {p}\n"));
        }
        raw.push_str(&format!(
            "author A <a@x> {n} +0000\ncommitter C <c@x> {n} +0000\n\n{message}"
        ));
        CommitObject::parse(raw.into_bytes()).expect("a commit object")
    }

    /// The claim (C15, the checks of the replay, built once): `reword_refusals` gives nothing for
    /// a chain over the base with messages for its commits, and otherwise each refusal: an empty
    /// range; a first commit whose one parent is not the base, the stricter rule the plan of the
    /// history crate made; a commit whose one parent is not the commit before it; a merge; a
    /// message holding a NUL byte; a message for a commit outside the range. Mutations checked, in
    /// `reword_refusals`: `let mut previous = base;` made
    /// `let mut previous = commits.first().map_or(base, |(c, _)| c);`,
    /// which no longer reads the first parent against the base; `if commits.is_empty() {` made
    /// `if false {`; `if !commits.iter().any(|(c, _)| c == commit) {` made `if false {`; and
    /// `if let Err(error) = check_message(message) {` made `if let Err(error) =
    /// check_message(b"") {`; each caught.
    #[test]
    fn the_refusals_of_a_reword_are_read_from_the_objects_alone() {
        let id = |n: u8| ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id");
        let (base, other) = (id(1), id(9));
        let (a, b) = (id(2), id(3));
        let chain = vec![
            (a.clone(), object(&[&base], 1, "a\n")),
            (b.clone(), object(&[&a], 2, "b\n")),
        ];
        let named = BTreeMap::from([(b.clone(), b"new\n".to_vec())]);
        assert!(reword_refusals(&base, &chain, &named).is_empty());

        let kinds = |refusals: Vec<RewordError>| -> Vec<String> {
            refusals
                .iter()
                .map(|r| match r {
                    RewordError::EmptyRange => "empty".to_string(),
                    RewordError::NotLinear { commit, parents } => {
                        format!("linear {commit} {}", parents.len())
                    }
                    RewordError::Message { commit, .. } => format!("message {commit}"),
                    RewordError::NotInRange(commit) => format!("outside {commit}"),
                    RewordError::Git(e) => format!("git {e}"),
                })
                .collect()
        };
        assert_eq!(
            kinds(reword_refusals(&other, &chain, &named)),
            [format!("linear {a} 1")],
            "the first parent is not the base"
        );
        let unchained = vec![
            (a.clone(), object(&[&base], 1, "a\n")),
            (b.clone(), object(&[&base], 2, "b\n")),
        ];
        assert_eq!(
            kinds(reword_refusals(&base, &unchained, &named)),
            [format!("linear {b} 1")]
        );
        let merged = vec![(a.clone(), object(&[&base, &other], 1, "a\n"))];
        assert_eq!(
            kinds(reword_refusals(&base, &merged, &BTreeMap::new())),
            [format!("linear {a} 2")]
        );
        assert_eq!(
            kinds(reword_refusals(&base, &[], &named)),
            ["empty".to_string(), format!("outside {b}")]
        );
        let bad = BTreeMap::from([(a.clone(), b"x\0y\n".to_vec())]);
        assert_eq!(
            kinds(reword_refusals(&base, &chain, &bad)),
            [format!("message {a}")]
        );
    }

    /// The claim (finding F5 of the decision-record re-review of the repairs after the harvest of
    /// slice 1): `reword_object_refusal` names the first commit whose new object git's own object
    /// check refuses, with git's reason, here a commit after the one reworded whose author line
    /// names no email, written with `--literally`; it answers `None` where git accepts every new
    /// object, a commit before the one reworded not hashed since it does not change; it writes no
    /// object either way; and a failed git, a root that is no directory, is an `Err`, never a
    /// refusal. Mutations checked: in `check_commit_object` of `path@git@src/objects.rs`,
    /// `hashed(true)?;` removed, which reads every failure as a refusal; in
    /// `reword_object_refusal`, `CommitCheck::Refused(reason) => Err(Stop::Refused(commit.clone(),
    /// reason)),` made `CommitCheck::Refused(_) => Ok(commit.clone()),`; each caught.
    #[test]
    fn git_s_object_check_is_made_over_the_new_objects_with_nothing_written() {
        let scratch = isolated_repository("object-check");
        let repo = scratch.path();
        write(repo, "a.md", "base\n");
        let base = commit_all(repo, "base");
        write(repo, "a.md", "one\n");
        let one = commit_all(repo, "one");
        let tree = crate::read_commit_object(repo, &one).expect("one").tree();
        let raw = format!(
            "tree {tree}\nparent {one}\nauthor no-email 1000000000 +0000\n\
             committer C <c@x> 1000000000 +0000\n\nbad\n"
        );
        let out = git(repo)
            .args([
                "hash-object",
                "-t",
                "commit",
                "-w",
                "--literally",
                "--stdin",
            ])
            .stdin(raw.into_bytes())
            .output()
            .expect("a malformed commit written");
        let bad = ObjectId::from_hex(String::from_utf8_lossy(&out).trim()).expect("an id");
        let objects = |ids: &[&ObjectId]| -> Vec<(ObjectId, CommitObject)> {
            ids.iter()
                .map(|id| {
                    let object = crate::read_commit_object(repo, id).expect("a commit");
                    ((*id).clone(), object)
                })
                .collect()
        };
        let chain = objects(&[&one, &bad]);
        let counts = object_counts(repo);

        let reworded = BTreeMap::from([(one.clone(), b"one, reworded\n".to_vec())]);
        let (refused, reason) = reword_object_refusal(repo, &base, &chain, &reworded)
            .expect("checked")
            .expect("a refusal");
        assert_eq!(refused, bad);
        assert!(reason.contains("missingEmail"), "{reason}");

        let good = objects(&[&one]);
        assert_eq!(
            reword_object_refusal(repo, &base, &good, &reworded).expect("checked"),
            None
        );
        let unchanged = BTreeMap::from([(bad.clone(), b"bad\n".to_vec())]);
        assert_eq!(
            reword_object_refusal(repo, &base, &chain, &unchanged).expect("checked"),
            None,
            "a commit that does not change is not hashed"
        );
        assert_eq!(object_counts(repo), counts, "an object was written");

        assert!(
            reword_object_refusal(&repo.join("no-such-directory"), &base, &chain, &reworded)
                .is_err()
        );
    }
}
