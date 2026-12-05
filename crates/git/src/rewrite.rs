//! The rewrites of a range of commits, composed of the objects and refs of the library: today the
//! reword, which replaces the messages of commits and keeps every tree.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`. A rewrite writes objects through
//! `path@git@src/objects.rs`, whose writing invocations carry `-c gc.auto=0`, and moves no ref:
//! which ref moves, and when, is its caller's.

use crate::objects::{read_commit_object, write_commit_object, CommitObject, ObjectId};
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
    /// `commit` does not have exactly one parent, the commit before it, or, for the first, any
    /// one parent: a merge, a root commit, or a list that is no chain. `parents` is what its own
    /// object names, whatever a replace ref or a grafts file says.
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

/// Replay `commits`, oldest first, each with the message `messages` gives it or its own, every
/// tree kept, and give the new head with each commit whose signature was dropped.
///
/// **Nothing is written until every check has passed**: each message goes through
/// [`check_message`]; each commit of `messages` is one of `commits`; and each commit's raw object,
/// read by [`read_commit_object`], names exactly one parent, the commit before it in `commits`, or
/// for the first any one. The parents are read from the objects themselves, so a merge stays a
/// merge where a replace ref or a grafts file shows it with one parent.
///
/// Then each commit is written again by [`CommitObject::rewritten`] with its tree, its new
/// parent and its message: the commits before the first one `messages` names change in nothing
/// and keep their ids and their signatures, and every commit after it differs from its old self in
/// its `parent` line, its message where `messages` names it, and its dropped signature headers. A
/// message is taken byte for byte, its end included. No ref moves.
///
/// # Errors
///
/// - before any write: [`RewordError::EmptyRange`], [`RewordError::Message`],
///   [`RewordError::NotInRange`] and [`RewordError::NotLinear`], and [`RewordError::Git`] where
///   git fails to read a commit;
/// - [`RewordError::Git`] where git fails to write a commit, with git's reason.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`crate::Invocation::output`] says.
pub fn reword(
    root: &Path,
    commits: &[ObjectId],
    messages: &BTreeMap<ObjectId, Vec<u8>>,
) -> Result<Rewritten, RewordError> {
    if commits.is_empty() {
        return Err(RewordError::EmptyRange);
    }
    for (commit, message) in messages {
        check_message(message).map_err(|error| RewordError::Message {
            commit: commit.clone(),
            error,
        })?;
        if !commits.contains(commit) {
            return Err(RewordError::NotInRange(commit.clone()));
        }
    }
    let mut objects: Vec<CommitObject> = Vec::with_capacity(commits.len());
    for (i, commit) in commits.iter().enumerate() {
        let object = read_commit_object(root, commit).map_err(RewordError::Git)?;
        let parents = object.parents();
        let linear = match (&parents[..], i) {
            ([_], 0) => true,
            ([parent], _) => *parent == commits[i - 1],
            _ => false,
        };
        if !linear {
            return Err(RewordError::NotLinear {
                commit: commit.clone(),
                parents,
            });
        }
        objects.push(object);
    }
    let mut parent = objects[0].parents().remove(0);
    let mut signatures_dropped = Vec::new();
    for (commit, object) in commits.iter().zip(&objects) {
        let message = messages.get(commit).map_or(object.message(), Vec::as_slice);
        let new = object.rewritten(&object.tree(), std::slice::from_ref(&parent), message);
        parent = if new == *object {
            commit.clone()
        } else {
            if object.is_signed() {
                signatures_dropped.push(commit.clone());
            }
            write_commit_object(root, &new).map_err(RewordError::Git)?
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
    /// pure assertion; and the call of `check_message` removed from `reword`, caught, since git
    /// 2.40 or newer refuses the message only as it writes it, an `Err` of another variant.
    #[test]
    fn a_message_holding_a_nul_byte_is_refused_before_any_write() {
        assert_eq!(check_message(b"sub\0ject").map_err(|e| e.offset()), Err(3));
        assert_eq!(check_message(b"subject\n\n# body\n"), Ok(()));
        let scratch = isolated_repository("reword-nul");
        let repo = scratch.path();
        commit_all(repo, "base");
        write(repo, "a.md", "a\n");
        let one = commit_all(repo, "one");
        let two = commit_all(repo, "two");
        let before = object_counts(repo);
        let messages = BTreeMap::from([(one.clone(), b"bad\0message\n".to_vec())]);
        match reword(repo, &[one.clone(), two], &messages) {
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
    /// Mutations checked: `"--no-replace-objects",` removed from `read_commit_object`, which the
    /// replace case sees as a merge accepted; `let parents = object.parents();` in `reword` made a
    /// read of `git --no-replace-objects rev-list --parents -n 1`, which the grafts case sees as a
    /// merge accepted; each caught.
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
            match reword(repo, &range, &messages) {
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

        match reword(repo, &[x.clone(), after.clone()], &messages) {
            Err(RewordError::NotLinear { commit, .. }) => assert_eq!(commit, after),
            other => panic!("no chain: {other:?}"),
        }
        assert!(matches!(
            reword(repo, std::slice::from_ref(&x), &messages),
            Err(RewordError::NotInRange(c)) if c == after
        ));
        assert!(matches!(
            reword(repo, &[], &BTreeMap::new()),
            Err(RewordError::EmptyRange)
        ));
    }
}
