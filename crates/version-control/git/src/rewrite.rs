//! Writes a range of commits again, with other messages ([`reword`]), with any number of commits in
//! place of each ([`replace_commits`]), onto another parent ([`replay`]), or with some folded into
//! others ([`fold`]). No ref moves and no file on disk
//! changes. The caller moves the branch.
//!
//! `design@git@commits-rewritten-from-the-raw-object` explains how a commit is copied, and
//! `design@git@replay-and-fold-answer-one-commit-at-a-time` how the changes are merged.

use crate::invocation::git;
use crate::objects::{read_commit_object, write_commit_object, CommitObject, ObjectId};
use crate::repository::{version, GitVersion};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// A message that git would refuse, because it holds a NUL byte, per
/// `grounding@version-control@a-commit-message-can-change-when-read-or-written`.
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

/// Refuse a message that holds a NUL byte. This runs no git, so a plan that writes nothing can
/// refuse the message too. Git itself would refuse it only while writing the commit.
///
/// # Errors
///
/// [`MessageError`], with the place of the first NUL byte.
pub fn check_message(message: &[u8]) -> Result<(), MessageError> {
    match message.iter().position(|b| *b == 0) {
        Some(offset) => Err(MessageError { offset }),
        None => Ok(()),
    }
}

/// What a rewrite wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    /// The commit that takes the place of the last commit of the range.
    pub head: ObjectId,
    /// The commits, by their old ids and oldest first, that lost their signature. Nothing in the
    /// new commits says so, so tell the user. Fixups are left out.
    pub signatures_dropped: Vec<ObjectId>,
}

/// Why [`reword`] refused or failed.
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
    /// `commit` is a merge, a root commit, or does not follow the commit before it. The first one
    /// has to follow the base.
    NotLinear {
        /// The commit.
        commit: ObjectId,
        /// The parents stored in the commit, whatever a replace ref or a grafts file says.
        parents: Vec<ObjectId>,
    },
    /// Git failed, with its reason. No ref leads to what was written before that.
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

/// Every reason not to write `commits` again over `base` with `messages`, in the order found. Empty
/// if there is none. Give the commits oldest first, each with its stored object.
///
/// It runs no git and never gives [`RewordError::Git`], so a plan can make the same checks as
/// [`reword`]. The parents come from the stored objects. A replace ref or a grafts file can hide
/// the second parent of a merge, and a rewrite would then drop that side of the history.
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

/// Write `commits` again over `base`, oldest first, each with its message from `messages` or its
/// own. A message is taken byte for byte, and every commit keeps its files.
///
/// The commits before the first changed message keep their ids and signatures. From there on, each
/// one has a new message or parent and loses its signature. Nothing else in it changes.
///
/// # Errors
///
/// - Before anything is written, the first refusal of [`reword_refusals`], or [`RewordError::Git`]
///   if a commit cannot be read.
/// - [`RewordError::Git`] if a commit cannot be written.
///
/// # Panics
///
/// As [`Invocation::output`](crate::Invocation::output).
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
    let replaced = write_over(root, base, &objects, |commit, object| {
        let message = messages.get(commit).map_or(object.message(), Vec::as_slice);
        vec![(object.tree(), message.to_vec())]
    })?;
    Ok(replaced.rewritten)
}

/// The files and the message of one commit that [`replace_commits`] writes. Everything else comes
/// from the commit it replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewCommit {
    /// Its tree.
    pub tree: ObjectId,
    /// Its message, byte for byte.
    pub message: Vec<u8>,
}

/// What [`replace_commits`] wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaced {
    /// The new head, and the commits that lost their signature.
    pub rewritten: Rewritten,
    /// Each commit of the range, oldest first, with those that stand in its place. The list is empty
    /// for one that was dropped, and holds the commit itself where it could stay.
    pub commits: Vec<(ObjectId, Vec<ObjectId>)>,
}

/// Write `commits` again over `base`, oldest first, with those that `new` gives in place of each. An
/// empty list drops the commit. One that `new` does not name keeps its files and its message.
///
/// The new trees are taken as they are, and nothing is merged. So a commit after a changed one
/// shows another difference unless the last tree in place of the changed one is the old one.
/// Compare the result.
///
/// The commits before the first changed one keep their ids and signatures, as with [`reword`].
///
/// # Errors
///
/// - Before anything is written, the first refusal of [`reword_refusals`] for the range, or
///   [`RewordError::NotInRange`] or [`RewordError::Message`] for what `new` holds.
/// - [`RewordError::Git`] if a commit cannot be written.
///
/// # Panics
///
/// As [`Invocation::output`](crate::Invocation::output).
pub fn replace_commits(
    root: &Path,
    base: &ObjectId,
    commits: &[(ObjectId, CommitObject)],
    new: &BTreeMap<ObjectId, Vec<NewCommit>>,
) -> Result<Replaced, RewordError> {
    if let Some(refused) = reword_refusals(base, commits, &BTreeMap::new())
        .into_iter()
        .next()
    {
        return Err(refused);
    }
    for (commit, places) in new {
        if !commits.iter().any(|(c, _)| c == commit) {
            return Err(RewordError::NotInRange(commit.clone()));
        }
        for place in places {
            check_message(&place.message).map_err(|error| RewordError::Message {
                commit: commit.clone(),
                error,
            })?;
        }
    }
    write_over(root, base, commits, |commit, object| {
        match new.get(commit) {
            Some(places) => places
                .iter()
                .map(|n| (n.tree.clone(), n.message.clone()))
                .collect(),
            None => vec![(object.tree(), object.message().to_vec())],
        }
    })
}

/// Write a checked range over `base`, with the trees and messages that `places` gives for each
/// commit.
fn write_over(
    root: &Path,
    base: &ObjectId,
    commits: &[(ObjectId, CommitObject)],
    places: impl Fn(&ObjectId, &CommitObject) -> Vec<(ObjectId, Vec<u8>)>,
) -> Result<Replaced, RewordError> {
    let mut parent = base.clone();
    let mut signatures_dropped = Vec::new();
    let mut written = Vec::with_capacity(commits.len());
    for (commit, object) in commits {
        let mut ids = Vec::new();
        for (tree, message) in places(commit, object) {
            let new = object.rewritten(&tree, std::slice::from_ref(&parent), &message);
            parent = if new == *object {
                commit.clone()
            } else {
                write_commit_object(root, &new).map_err(RewordError::Git)?
            };
            ids.push(parent.clone());
        }
        if object.is_signed() && !ids.contains(commit) {
            signatures_dropped.push(commit.clone());
        }
        written.push((commit.clone(), ids));
    }
    Ok(Replaced {
        rewritten: Rewritten {
            head: parent,
            signatures_dropped,
        },
        commits: written,
    })
}

/// The oldest git we support, per `design@version-control@git-floor`. Only the replay checks it. An
/// older git may not know `merge-tree --merge-base`, and would answer with its usage.
const GIT_FLOOR: GitVersion = GitVersion {
    major: 2,
    minor: 43,
    patch: 0,
};

/// The result of merging one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Merged {
    /// The merge met no conflict.
    Clean(ObjectId),
    /// The merge met a conflict.
    Conflicted {
        /// The tree git wrote, with conflict markers in the files.
        tree: ObjectId,
        /// The paths in conflict, each once, spelled from the top of the repository, in git's
        /// order.
        paths: Vec<Vec<u8>>,
        /// What git says of each conflict that concerns none of `paths`, which can then be empty.
        /// One comes from adding a file to a directory that the other side split up, per
        /// `grounding@version-control@merge-tree`. **Settling every path does not settle these.**
        elsewhere: Vec<String>,
    },
}

impl Merged {
    /// The tree written, with conflict markers in it if there was a conflict.
    pub fn tree(&self) -> &ObjectId {
        match self {
            Merged::Clean(tree) | Merged::Conflicted { tree, .. } => tree,
        }
    }
}

/// Merge the commits `ours` and `theirs` over the commit `base`. To apply the change of a commit to
/// another, give the other as `ours`, the commit as `theirs` and the commit's parent as `base`.
///
/// Only objects are written. Of the files on disk, git reads `.gitattributes`, per
/// `grounding@version-control@merge-tree`.
///
/// # Errors
///
/// Git fails, with its reason. A conflict is no failure.
fn merge_tree(
    root: &Path,
    base: &ObjectId,
    ours: &ObjectId,
    theirs: &ObjectId,
) -> io::Result<Merged> {
    let (code, out) = git(root)
        .args(["merge-tree", "--write-tree", "-z"])
        .args(["--name-only", "--messages"])
        .args([format!("--merge-base={base}")])
        .args([ours.as_str(), theirs.as_str()])
        // 1 means a conflict. Git has written its tree all the same.
        .accept(1)
        .code_and_output()?;
    parse_merge_tree(code, &out)
}

/// Read what `git merge-tree --write-tree -z --name-only --messages` printed when it exited `code`.
/// The tree's id comes first. After a conflict come the conflicted paths, an empty field and the
/// messages. A message is the number of its paths, the paths, its type and its text, and each field
/// ends in NUL. Git translates the text and not the type, which starts with `CONFLICT` for a
/// conflict.
fn parse_merge_tree(code: i32, out: &[u8]) -> io::Result<Merged> {
    let unread = || {
        io::Error::other(format!(
            "`git merge-tree` printed `{}`, which cannot be read",
            String::from_utf8_lossy(out)
        ))
    };
    let mut fields = out.split(|b| *b == 0);
    let tree = fields
        .next()
        .and_then(|f| std::str::from_utf8(f).ok())
        .and_then(ObjectId::from_hex)
        .ok_or_else(unread)?;
    if code == 0 {
        return Ok(Merged::Clean(tree));
    }
    let paths: Vec<Vec<u8>> = fields
        .by_ref()
        .take_while(|f| !f.is_empty())
        .map(<[u8]>::to_vec)
        .collect();
    let mut elsewhere = Vec::new();
    while let Some(count) = fields.next().filter(|f| !f.is_empty()) {
        let count: usize = std::str::from_utf8(count)
            .ok()
            .and_then(|n| n.trim().parse().ok())
            .ok_or_else(unread)?;
        let about: Vec<&[u8]> = fields.by_ref().take(count).collect();
        let kind = fields.next().ok_or_else(unread)?;
        let text = fields.next().ok_or_else(unread)?;
        if kind.starts_with(b"CONFLICT") && !paths.iter().any(|p| about.contains(&p.as_slice())) {
            elsewhere.push(String::from_utf8_lossy(text).trim().to_string());
        }
    }
    if paths.is_empty() && elsewhere.is_empty() {
        elsewhere.push("git reports a conflict and does not say where".to_string());
    }
    Ok(Merged::Conflicted {
        tree,
        paths,
        elsewhere,
    })
}

/// The commits `fixups` folded into the commit `target`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fold {
    /// It keeps its place among the commits.
    pub target: ObjectId,
    /// Their order here does not count. The changes of a fold are applied in the order of the
    /// commits replayed.
    pub fixups: Vec<ObjectId>,
    /// The message of the folded commit, taken byte for byte.
    pub message: Vec<u8>,
}

/// Why [`replay`] or [`fold`] did not start. Nothing is written in any of these cases.
#[derive(Debug)]
pub enum ReplayError {
    /// Git is older than 2.43.0. This is the version found.
    GitTooOld(GitVersion),
    /// `commit` is a merge or a root commit.
    NotOneParent {
        /// The commit.
        commit: ObjectId,
        /// The parents stored in the commit, whatever a replace ref or a grafts file says.
        parents: Vec<ObjectId>,
    },
    /// A fold names `commit`, which is not among the commits replayed.
    NotInRange(ObjectId),
    /// The folds name `commit` twice.
    NamedTwice(ObjectId),
    /// The message of the fold of `target` cannot be a commit's.
    Message {
        /// The target of the fold.
        target: ObjectId,
        /// Why.
        error: MessageError,
    },
    /// Git could not give its version or read a commit, with its reason.
    Git(io::Error),
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::GitTooOld(found) => write!(
                f,
                "git {found} serves the repository, and these tools need git {GIT_FLOOR} or newer"
            ),
            ReplayError::NotOneParent { commit, parents } => write!(
                f,
                "commit {commit} names {} parent(s), and the merge replay replays only commits \
                 with one parent",
                parents.len()
            ),
            ReplayError::NotInRange(commit) => {
                write!(f, "commit {commit} is not among the commits replayed")
            }
            ReplayError::NamedTwice(commit) => {
                write!(f, "commit {commit} is named by more than one fold")
            }
            ReplayError::Message { target, error } => write!(f, "commit {target}: {error}"),
            ReplayError::Git(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ReplayError {}

/// One commit to write, as [`Replay::step`] gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The commit of the range whose change this step applies.
    pub commit: ObjectId,
    /// The tree of the parent that the finished commit will have. For a fold, that is the commit
    /// before the target. If a closing step writes this same tree, its commit is left without a
    /// change.
    pub parent_tree: ObjectId,
    /// The merged tree, or the conflict.
    pub merged: Merged,
    /// Whether [`Replay::write`] writes a commit of the new history for this step. It does not for
    /// a step of a fold before the last. That commit is only there for the next step to merge onto.
    pub closes: bool,
}

/// How the commit of one change is written.
#[derive(Debug)]
enum Finish {
    /// Alone, with its own message.
    Own,
    /// A step of a fold before the last.
    Provisional,
    /// The last step of a fold. The target's commit is written, with the fold's message.
    Fold {
        target: ObjectId,
        object: CommitObject,
        message: Vec<u8>,
    },
}

/// One commit whose change is to be applied.
#[derive(Debug)]
struct Change {
    commit: ObjectId,
    object: CommitObject,
    /// Its one parent, over which its change is merged.
    parent: ObjectId,
    finish: Finish,
}

/// A rewrite under way, from [`replay`] or [`fold`]. Call [`Replay::step`] and then
/// [`Replay::write`] until `step` gives `None`, and then [`Replay::finish`]. Between the two calls
/// you can stop at a conflict, or make another tree than the merged one.
///
/// A commit that is in no fold and already follows the right one is kept without a step, with its
/// id and its signature. No ref moves, and the index and the files on disk do not change. The
/// `.gitattributes` on disk can change the result, since git takes merge drivers from it.
#[derive(Debug)]
pub struct Replay {
    root: PathBuf,
    changes: VecDeque<Change>,
    /// The commit written or kept last, and its tree.
    tip: ObjectId,
    tip_tree: ObjectId,
    /// While a fold is under way, the commit that its result will follow, and its tree.
    fold_parent: Option<(ObjectId, ObjectId)>,
    /// The step given and not written yet.
    pending: Option<Change>,
    signatures_dropped: Vec<ObjectId>,
}

/// Write `commits` again on top of `onto`, in the order given. The change of each one, from its own
/// parent, is merged onto the commit before it. Give them in another order to move commits within
/// the range, or another `onto` to move the range. The message, the author and the committer stay
/// byte for byte.
///
/// # Errors
///
/// Nothing is written in these cases.
///
/// - [`ReplayError::GitTooOld`].
/// - [`ReplayError::NotOneParent`].
/// - [`ReplayError::Git`].
pub fn replay(root: &Path, onto: &ObjectId, commits: &[ObjectId]) -> Result<Replay, ReplayError> {
    fold(root, onto, commits, &[])
}

/// As [`replay`], with the commits of each fold written as one. That commit stands where the target
/// stood. It is the target's commit with the merged files and the fold's message.
///
/// # Errors
///
/// Nothing is written in these cases.
///
/// - Those of [`replay`].
/// - [`ReplayError::NotInRange`] and [`ReplayError::NamedTwice`].
/// - [`ReplayError::Message`], for a message that [`check_message`] refuses.
pub fn fold(
    root: &Path,
    onto: &ObjectId,
    commits: &[ObjectId],
    folds: &[Fold],
) -> Result<Replay, ReplayError> {
    let in_range: BTreeSet<&ObjectId> = commits.iter().collect();
    let mut named = BTreeSet::new();
    for f in folds {
        for commit in std::iter::once(&f.target).chain(&f.fixups) {
            if !in_range.contains(commit) {
                return Err(ReplayError::NotInRange(commit.clone()));
            }
            if !named.insert(commit) {
                return Err(ReplayError::NamedTwice(commit.clone()));
            }
        }
        check_message(&f.message).map_err(|error| ReplayError::Message {
            target: f.target.clone(),
            error,
        })?;
    }
    let found = version(root).map_err(ReplayError::Git)?;
    if found < GIT_FLOOR {
        return Err(ReplayError::GitTooOld(found));
    }
    let read = |commit: &ObjectId| -> Result<(CommitObject, ObjectId), ReplayError> {
        let object = read_commit_object(root, commit).map_err(ReplayError::Git)?;
        match &object.parents()[..] {
            [parent] => {
                let parent = parent.clone();
                Ok((object, parent))
            }
            _ => Err(ReplayError::NotOneParent {
                commit: commit.clone(),
                parents: object.parents(),
            }),
        }
    };
    let fixups: BTreeSet<&ObjectId> = folds.iter().flat_map(|f| &f.fixups).collect();
    let mut changes = VecDeque::new();
    for commit in commits {
        if fixups.contains(commit) {
            continue;
        }
        let (object, parent) = read(commit)?;
        let Some(f) = folds.iter().find(|f| f.target == *commit) else {
            changes.push_back(Change {
                commit: commit.clone(),
                object,
                parent,
                finish: Finish::Own,
            });
            continue;
        };
        // In the order of `commits`, so that a change is merged after the older one it builds on,
        // also where the target is the newest of the group.
        let mut group = vec![(commit.clone(), object.clone(), parent)];
        for fixup in &f.fixups {
            let (o, p) = read(fixup)?;
            group.push((fixup.clone(), o, p));
        }
        let at = |c: &ObjectId| commits.iter().position(|x| x == c);
        group.sort_by_key(|(c, _, _)| at(c));
        let last = group.len() - 1;
        for (i, (c, o, p)) in group.into_iter().enumerate() {
            let finish = if i == last {
                Finish::Fold {
                    target: commit.clone(),
                    object: object.clone(),
                    message: f.message.clone(),
                }
            } else {
                Finish::Provisional
            };
            changes.push_back(Change {
                commit: c,
                object: o,
                parent: p,
                finish,
            });
        }
    }
    let tip_tree = read_commit_object(root, onto)
        .map_err(ReplayError::Git)?
        .tree();
    Ok(Replay {
        root: root.to_path_buf(),
        changes,
        tip: onto.clone(),
        tip_tree,
        fold_parent: None,
        pending: None,
        signatures_dropped: Vec::new(),
    })
}

impl Replay {
    /// The next commit to write, with its change merged. `None` at the end.
    ///
    /// # Errors
    ///
    /// Git fails, with its reason. A conflict is no failure. **Stop after an error.** The commit
    /// has left the queue, so the next call would go on without it.
    ///
    /// # Panics
    ///
    /// If the last step is not written yet.
    pub fn step(&mut self) -> Option<io::Result<Step>> {
        assert!(
            self.pending.is_none(),
            "a step of the replay was given and not written"
        );
        loop {
            let change = self.changes.pop_front()?;
            let onto_tip = change.parent == self.tip;
            if onto_tip && matches!(change.finish, Finish::Own) {
                // It already follows the right commit, so it stays as it is.
                self.tip_tree = change.object.tree();
                self.tip = change.commit;
                continue;
            }
            let merged = if onto_tip {
                Merged::Clean(change.object.tree())
            } else {
                match merge_tree(&self.root, &change.parent, &self.tip, &change.commit) {
                    Ok(merged) => merged,
                    Err(e) => return Some(Err(e)),
                }
            };
            if self.fold_parent.is_none() && !matches!(change.finish, Finish::Own) {
                self.fold_parent = Some((self.tip.clone(), self.tip_tree.clone()));
            }
            let parent_tree = match &self.fold_parent {
                Some((_, tree)) => tree.clone(),
                None => self.tip_tree.clone(),
            };
            let step = Step {
                commit: change.commit.clone(),
                parent_tree,
                merged,
                closes: !matches!(change.finish, Finish::Provisional),
            };
            self.pending = Some(change);
            return Some(Ok(step));
        }
    }

    /// Write the commit of the last step with `tree`, the merged one or another that you made from
    /// it. **Look at [`Step::merged`] first.** The tree of a conflict is written too, with git's
    /// markers in its files. A commit that changes loses its signature. Its author, its committer
    /// and its other headers stay.
    ///
    /// # Errors
    ///
    /// Git fails, with its reason. You can then call this again.
    ///
    /// # Panics
    ///
    /// If no step is waiting to be written, and as
    /// [`Invocation::output`](crate::Invocation::output).
    pub fn write(&mut self, tree: &ObjectId) -> io::Result<()> {
        let change = self
            .pending
            .take()
            .expect("a step of the replay was given and not written");
        let (commit, object, parent, message, provisional) = match &change.finish {
            Finish::Own => (
                &change.commit,
                &change.object,
                self.tip.clone(),
                change.object.message(),
                false,
            ),
            Finish::Provisional => (
                &change.commit,
                &change.object,
                self.tip.clone(),
                change.object.message(),
                true,
            ),
            Finish::Fold {
                target,
                object,
                message,
            } => {
                let (parent, _) = self.fold_parent.clone().expect("a fold under way");
                (target, object, parent, message.as_slice(), false)
            }
        };
        let new = object.rewritten(tree, std::slice::from_ref(&parent), message);
        let id = match write_commit_object(&self.root, &new) {
            Ok(id) => id,
            Err(e) => {
                self.pending = Some(change);
                return Err(e);
            }
        };
        if !provisional && new != *object && object.is_signed() {
            self.signatures_dropped.push(commit.clone());
        }
        if matches!(change.finish, Finish::Fold { .. }) {
            self.fold_parent = None;
        }
        self.tip = id.clone();
        self.tip_tree = tree.clone();
        Ok(())
    }

    /// The new head, and the commits that lost their signature. Without any commits the head is
    /// `onto`.
    ///
    /// # Panics
    ///
    /// If a step is left.
    pub fn finish(self) -> Rewritten {
        assert!(
            self.pending.is_none() && self.changes.is_empty(),
            "the replay finished before its last step was written"
        );
        Rewritten {
            head: self.tip,
            signatures_dropped: self.signatures_dropped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{
        commit_all, hash_raw, isolated_repository, object_counts, write,
    };

    /// A tree holding one file `a.md` with `text`.
    fn tree_of(repo: &Path, text: &str) -> ObjectId {
        let blob = hash_raw(repo, "blob", text.as_bytes());
        crate::objects::make_tree(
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

    /// A signed commit with an `encoding` header. Its message has a line that begins with `#`, and
    /// blank lines at its end. An editor or `git commit-tree` would lose some of this.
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

    /// Whole stored commits are compared, since a header that the rewrite does not know has to
    /// survive too. The commit without a signature must not be reported as having lost one.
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

    /// The first commit stays with its id and its signature, the second becomes two and the third
    /// goes. The fourth keeps its files. Each new one has the headers of the one it replaces.
    #[test]
    fn commits_are_replaced_by_several_or_none() {
        let scratch = isolated_repository("replace");
        let repo = scratch.path();
        write(repo, "a.md", "base\n");
        let base = commit_all(repo, "base");
        let mut commits = Vec::new();
        let mut parent = base.clone();
        for n in 1..=4 {
            let (id, _) = signed(repo, &tree_of(repo, &format!("{n}\n")), &parent, n);
            commits.push((id.clone(), read_commit_object(repo, &id).expect("a commit")));
            parent = id;
        }
        let id = |n: usize| commits[n].0.clone();
        let half = tree_of(repo, "half\n");
        let piece = |tree: &ObjectId, message: &str| NewCommit {
            tree: tree.clone(),
            message: message.as_bytes().to_vec(),
        };
        let two = vec![
            piece(&half, "one half\n"),
            piece(&commits[1].1.tree(), "other\n"),
        ];
        let new = BTreeMap::from([(id(1), two), (id(2), Vec::new())]);
        let done = replace_commits(repo, &base, &commits, &new).expect("replaced");

        let counts: Vec<usize> = done.commits.iter().map(|(_, new)| new.len()).collect();
        assert_eq!(counts, [1, 2, 0, 1]);
        assert_eq!(done.commits[0].1, [id(0)]);
        assert_eq!(done.rewritten.head, done.commits[3].1[0]);
        assert_eq!(done.rewritten.signatures_dropped, [id(1), id(2), id(3)]);
        let read = |id: &ObjectId| read_commit_object(repo, id).expect("a commit");
        let (first, second) = (&done.commits[1].1[0], &done.commits[1].1[1]);
        assert_eq!(read(first).parents(), [id(0)]);
        assert_eq!(read(second).parents(), std::slice::from_ref(first));
        assert_eq!(
            read(&done.rewritten.head).parents(),
            std::slice::from_ref(second)
        );
        assert_eq!(read(first).tree(), half);
        assert_eq!(read(first).message(), b"one half\n");
        assert_eq!(read(&done.rewritten.head).message(), commits[3].1.message());
        for header in ["author", "committer", "encoding"] {
            assert_eq!(read(first).header(header), commits[1].1.header(header));
        }

        let outside = BTreeMap::from([(base.clone(), Vec::new())]);
        let nul = BTreeMap::from([(id(1), vec![piece(&half, "a\0b")])]);
        for new in [outside, nul] {
            let before = object_counts(repo);
            replace_commits(repo, &base, &commits, &new).expect_err("refused");
            assert_eq!(object_counts(repo), before, "nothing was written");
        }
    }

    /// Git would refuse the message only while writing its commit, and `reword` has to refuse it
    /// before writing anything.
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

    /// If the second parent stayed hidden, the merge would be written again as an ordinary commit,
    /// without that side of the history. A grafts line hides it even from
    /// `git --no-replace-objects rev-list --parents`, per
    /// `grounding@version-control@replaced-objects`.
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

    /// A commit of the empty tree, made without git. `n` is its date.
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

    /// The first commit has to follow the base, just as each later one has to follow the one before
    /// it.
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

    fn change(repo: &Path, file: &str, text: &str, message: &str) -> ObjectId {
        write(repo, file, text);
        commit_all(repo, message)
    }

    /// Take every step and write its merged tree as it is.
    fn drive(mut replay: Replay) -> (Vec<Step>, Rewritten) {
        let mut steps = Vec::new();
        while let Some(step) = replay.step() {
            let step = step.expect("a step");
            replay.write(step.merged.tree()).expect("written");
            steps.push(step);
        }
        (steps, replay.finish())
    }

    fn object_of(repo: &Path, id: &ObjectId) -> CommitObject {
        read_commit_object(repo, id).expect("a commit")
    }

    /// A conflict that concerns no listed path must not be lost, or the caller would take the merge
    /// for settled once the paths are.
    #[test]
    fn the_output_of_merge_tree_is_a_tree_or_the_conflicted_paths() {
        let tree = "1234567890123456789012345678901234567890";
        let id = ObjectId::from_hex(tree).expect("an id");
        assert_eq!(
            parse_merge_tree(0, format!("{tree}\0").as_bytes()).expect("clean"),
            Merged::Clean(id.clone())
        );
        assert_eq!(
            parse_merge_tree(
                1,
                format!(
                    "{tree}\0a.md\0b.md\0\0\
                     1\0d\0CONFLICT(directory rename unclear split)\0Unclear where to rename d to\n\0\
                     1\0a.md\0Auto-merging\0Auto-merging a.md\n\0\
                     1\0a.md\0CONFLICT (contents)\0Merge conflict in a.md\n\0"
                )
                .as_bytes()
            )
            .expect("conflicted"),
            Merged::Conflicted {
                tree: id,
                paths: vec![b"a.md".to_vec(), b"b.md".to_vec()],
                elsewhere: vec!["Unclear where to rename d to".to_string()],
            }
        );
        assert!(parse_merge_tree(0, b"no tree\0").is_err());
    }

    #[test]
    fn a_merge_is_clean_or_names_its_conflicted_paths() {
        let scratch = isolated_repository("merge-tree");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let ours = change(repo, "b.md", "b\n", "ours");
        git(repo)
            .args(["checkout", "-q", "-b", "side", base.as_str()])
            .output()
            .expect("a side branch");
        let theirs = change(repo, "c.md", "c\n", "theirs");
        let Merged::Clean(tree) = merge_tree(repo, &base, &ours, &theirs).expect("merged") else {
            panic!("a clean merge");
        };
        let names: Vec<Vec<u8>> = crate::read_tree_entries(repo, &tree)
            .expect("entries")
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(
            names,
            [b"a.md".to_vec(), b"b.md".to_vec(), b"c.md".to_vec()]
        );
        let clash = change(repo, "b.md", "other\n", "clash");
        let merged = merge_tree(repo, &base, &ours, &clash).expect("merged");
        assert!(
            matches!(&merged, Merged::Conflicted { paths, .. } if paths == &[b"b.md".to_vec()]),
            "{merged:?}"
        );
    }

    /// On its own base a range is kept as it is, without a step.
    #[test]
    fn a_replay_onto_another_base_carries_every_change() {
        let scratch = isolated_repository("replay-onto");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let first = change(repo, "b.md", "b\n", "first");
        let second = change(repo, "c.md", "c\n", "second");
        git(repo)
            .args(["checkout", "-q", "-b", "main2", base.as_str()])
            .output()
            .expect("a new base");
        let onto = change(repo, "d.md", "d\n", "onto");

        let kept = replay(repo, &base, &[first.clone(), second.clone()]).expect("a replay");
        let (steps, rewritten) = drive(kept);
        assert!(steps.is_empty(), "a range on its own base takes no step");
        assert_eq!(rewritten.head, second);

        let moved = replay(repo, &onto, &[first.clone(), second.clone()]).expect("a replay");
        let (steps, rewritten) = drive(moved);
        assert_eq!(steps.len(), 2);
        assert!(steps.iter().all(|s| s.closes));
        let head = object_of(repo, &rewritten.head);
        let names: Vec<Vec<u8>> = crate::read_tree_entries(repo, &head.tree())
            .expect("entries")
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(
            names,
            [
                b"a.md".to_vec(),
                b"b.md".to_vec(),
                b"c.md".to_vec(),
                b"d.md".to_vec()
            ]
        );
        let new_first = head.parents()[0].clone();
        assert_eq!(object_of(repo, &new_first).parents(), vec![onto]);
        for (old, new) in [(&first, &new_first), (&second, &rewritten.head)] {
            let (old, new) = (object_of(repo, old), object_of(repo, new));
            assert_eq!(old.message(), new.message());
            assert_eq!(old.header("author"), new.header("author"));
            assert_eq!(old.header("committer"), new.header("committer"));
        }
        assert!(rewritten.signatures_dropped.is_empty());
    }

    #[test]
    fn a_replay_in_another_order_moves_commits_and_names_a_conflict() {
        let scratch = isolated_repository("replay-order");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let first = change(repo, "b.md", "b\n", "first");
        let second = change(repo, "c.md", "c\n", "second");
        let (steps, rewritten) =
            drive(replay(repo, &base, &[second.clone(), first.clone()]).expect("a replay"));
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].parent_tree, object_of(repo, &base).tree());
        let head = object_of(repo, &rewritten.head);
        assert_eq!(head.tree(), object_of(repo, &second).tree());
        assert_eq!(head.message(), object_of(repo, &first).message());

        let third = change(repo, "b.md", "changed\n", "third");
        let mut clash = replay(repo, &base, std::slice::from_ref(&third)).expect("a replay");
        let step = clash.step().expect("a step").expect("merged");
        assert_eq!(step.commit, third);
        assert!(
            matches!(&step.merged, Merged::Conflicted { paths, .. } if paths == &[b"b.md".to_vec()]),
            "{step:?}"
        );
    }

    /// The target is written on the commit before the fold, and not on the commit that its first
    /// step wrote.
    #[test]
    fn a_fold_writes_its_target_once_with_each_fixup_and_its_message() {
        let scratch = isolated_repository("fold");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let target = change(repo, "b.md", "b\n", "target");
        let other = change(repo, "c.md", "c\n", "other");
        let fixup = change(repo, "b.md", "b fixed\n", "fixup! target");
        let range = [target.clone(), other.clone(), fixup.clone()];
        let folds = [Fold {
            target: target.clone(),
            fixups: vec![fixup.clone()],
            message: b"target\n\n# kept\n".to_vec(),
        }];
        let (steps, rewritten) = drive(fold(repo, &base, &range, &folds).expect("a fold"));
        let closes: Vec<bool> = steps.iter().map(|s| s.closes).collect();
        assert_eq!(closes, [false, true, true]);
        assert_eq!(steps[1].parent_tree, object_of(repo, &base).tree());
        let head = object_of(repo, &rewritten.head);
        assert_eq!(head.tree(), object_of(repo, &fixup).tree());
        assert_eq!(head.message(), b"other\n");
        let folded = object_of(repo, &head.parents()[0]);
        assert_eq!(folded.message(), b"target\n\n# kept\n");
        assert_eq!(folded.parents(), vec![base]);
        assert_eq!(
            folded.header("author"),
            object_of(repo, &target).header("author")
        );
    }

    /// The newer target changes a file that the older fixup added. Merged first, its change would
    /// find no such file.
    #[test]
    fn a_fold_onto_a_newer_target_merges_its_changes_in_range_order() {
        let scratch = isolated_repository("fold-newest");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let older = change(repo, "x.md", "1\n", "older");
        let between = change(repo, "b.md", "b\n", "between");
        let newer = change(repo, "x.md", "2\n", "newer");
        let range = [older.clone(), between.clone(), newer.clone()];
        let folds = [Fold {
            target: newer.clone(),
            fixups: vec![older.clone()],
            message: b"gathered\n".to_vec(),
        }];
        let (steps, rewritten) = drive(fold(repo, &base, &range, &folds).expect("a fold"));
        assert!(
            steps.iter().all(|s| matches!(s.merged, Merged::Clean(_))),
            "{steps:?}"
        );
        let head = object_of(repo, &rewritten.head);
        assert_eq!(head.tree(), object_of(repo, &newer).tree());
        assert_eq!(head.message(), b"gathered\n");
        assert_eq!(object_of(repo, &head.parents()[0]).message(), b"between\n");
    }

    #[test]
    fn a_replay_refuses_a_bad_fold_and_a_merge_before_any_write() {
        let scratch = isolated_repository("replay-refusals");
        let repo = scratch.path();
        let base = change(repo, "a.md", "a\n", "base");
        let one = change(repo, "b.md", "b\n", "one");
        let two = change(repo, "c.md", "c\n", "two");
        let fold_of = |target: &ObjectId, fixups: &[&ObjectId], message: &[u8]| Fold {
            target: target.clone(),
            fixups: fixups.iter().map(|f| (*f).clone()).collect(),
            message: message.to_vec(),
        };
        let range = [one.clone(), two.clone()];
        let before = object_counts(repo);
        let refused = |folds: &[Fold]| fold(repo, &base, &range, folds).expect_err("refused");
        assert!(matches!(
            refused(&[fold_of(&one, &[&base], b"m")]),
            ReplayError::NotInRange(c) if c == base
        ));
        assert!(matches!(
            refused(&[fold_of(&one, &[&two], b"m"), fold_of(&two, &[], b"m")]),
            ReplayError::NamedTwice(c) if c == two
        ));
        assert!(matches!(
            refused(&[fold_of(&one, &[&two], b"m\0")]),
            ReplayError::Message { target, .. } if target == one
        ));
        assert_eq!(object_counts(repo), before, "a refused fold writes nothing");
        git(repo)
            .args(["checkout", "-q", "-b", "side", base.as_str()])
            .output()
            .expect("a side branch");
        change(repo, "d.md", "d\n", "side");
        git(repo)
            .args(["merge", "-q", "--no-edit", "main"])
            .output()
            .expect("a merge");
        let merge = crate::commit_of(repo, "HEAD").expect("HEAD");
        let before_merge = object_counts(repo);
        assert!(matches!(
            replay(repo, &base, std::slice::from_ref(&merge)).expect_err("refused"),
            ReplayError::NotOneParent { commit, parents } if commit == merge && parents.len() == 2
        ));
        assert_eq!(object_counts(repo), before_merge);
    }

    /// Only a signature that the history loses is worth telling the user about. One on a fixup, on
    /// a commit in the middle of a fold, or on a commit that comes out unchanged is not.
    #[test]
    fn a_replay_names_each_signed_commit_it_writes_again() {
        let scratch = isolated_repository("replay-signed");
        let repo = scratch.path();
        let base = change(repo, "z.md", "z\n", "base");
        let (one, _) = signed(repo, &tree_of(repo, "1"), &base, 1);
        let (two, _) = signed(repo, &tree_of(repo, "2"), &one, 2);
        let (_, kept) = drive(replay(repo, &base, &[one.clone(), two.clone()]).expect("a"));
        assert!(kept.signatures_dropped.is_empty());
        let (_, reordered) =
            drive(replay(repo, &base, &[two.clone(), one.clone()]).expect("a replay"));
        assert_eq!(reordered.signatures_dropped, vec![two.clone(), one.clone()]);
        let unchanged = hash_raw(
            repo,
            "commit",
            format!(
                "tree {}\nparent {one}\nauthor A <a@x> 1 +0000\ncommitter C <c@x> 1 +0000\n\n\
                 fixup! subject 1\n",
                tree_of(repo, "1")
            )
            .as_bytes(),
        );
        let message = crate::read_commit_object(repo, &one)
            .expect("a commit")
            .message()
            .to_vec();
        let back = [Fold {
            target: one.clone(),
            fixups: vec![unchanged.clone()],
            message,
        }];
        let (_, written_back) =
            drive(fold(repo, &base, &[one.clone(), unchanged], &back).expect("a fold"));
        assert!(written_back.signatures_dropped.is_empty());
        // Onto another base, so that the first commit of the fold differs from the target too.
        let elsewhere = change(repo, "y.md", "y\n", "elsewhere");
        let folds = [Fold {
            target: one.clone(),
            fixups: vec![two.clone()],
            message: b"one\n".to_vec(),
        }];
        let (_, folded) =
            drive(fold(repo, &elsewhere, &[one.clone(), two], &folds).expect("a fold"));
        assert_eq!(folded.signatures_dropped, vec![one]);
    }
}
