//! The rewrites of a range of commits, composed of the objects and refs of the library: the reword,
//! which replaces the messages of commits and keeps every tree, and the merge replay, which writes
//! each commit again onto a new parent, by [`replay`], or folds commits into others, by [`fold`],
//! each step merged by [`merge_tree`].
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`. A rewrite writes objects through
//! `path@git@src/objects.rs`, whose writing invocations carry `-c gc.auto=0`, and moves no ref:
//! which ref moves, and when, is its caller's.

use crate::invocation::{git, Invocation};
use crate::objects::{
    check_commit_object, read_commit_object, write_commit_object, CommitCheck, CommitObject,
    ObjectId,
};
use crate::repository::{version, GitVersion};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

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
    rewrite_each(base, &objects, messages, |_, new| {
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
    let stopped = rewrite_each(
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
fn rewrite_each<E>(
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

/// The first version of git whose `merge-tree` takes `--merge-base`, which every step of the merge
/// replay passes, per the release notes of git 2.40.0.
pub const MERGE_TREE_FLOOR: GitVersion = GitVersion {
    major: 2,
    minor: 40,
    patch: 0,
};

/// What [`merge_tree`] wrote: the merged tree, or a tree holding git's conflict markers with the
/// paths in conflict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Merged {
    /// The merge met no conflict.
    Clean(ObjectId),
    /// The merge met a conflict at each of `paths`, as git spells them from the top of the
    /// repository, in git's order, each once; `tree` holds the conflicted files with git's markers.
    Conflicted {
        /// The tree git wrote.
        tree: ObjectId,
        /// The paths in conflict.
        paths: Vec<Vec<u8>>,
    },
}

impl Merged {
    /// The tree written, clean or with conflict markers.
    pub fn tree(&self) -> &ObjectId {
        match self {
            Merged::Clean(tree) | Merged::Conflicted { tree, .. } => tree,
        }
    }
}

/// Why [`merge_tree`] merged nothing.
#[derive(Debug)]
pub enum MergeTreeError {
    /// The git that serves the repository is older than [`MERGE_TREE_FLOOR`]; the version found.
    GitTooOld(GitVersion),
    /// git failed, with its reason.
    Git(io::Error),
}

impl fmt::Display for MergeTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MergeTreeError::GitTooOld(found) => write!(
                f,
                "git {found} serves the repository, and the merge replay needs git \
                 {MERGE_TREE_FLOOR} or newer, whose `merge-tree` takes `--merge-base`"
            ),
            MergeTreeError::Git(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for MergeTreeError {}

/// `Ok` where `found` is [`MERGE_TREE_FLOOR`] or newer, [`MergeTreeError::GitTooOld`] otherwise.
/// Pure, so the floor is tested over any version.
fn check_floor(found: GitVersion) -> Result<(), MergeTreeError> {
    if found < MERGE_TREE_FLOOR {
        return Err(MergeTreeError::GitTooOld(found));
    }
    Ok(())
}

/// Merge the commits `ours` and `theirs` over the commit `base`, as
/// `git merge-tree --write-tree --merge-base=<base> <ours> <theirs>` does, and give the tree it
/// writes: [`Merged::Clean`], or [`Merged::Conflicted`] with the paths in conflict. Applying the
/// change of a commit `C` onto `N` is the merge of `N` and `C` over `C`'s parent. Nothing is
/// written but objects, which no ref reaches; the index and the working tree are not read.
///
/// The version of git is asked first, by [`version`]: `--merge-base` needs [`MERGE_TREE_FLOOR`].
///
/// # Errors
///
/// - [`MergeTreeError::GitTooOld`] below [`MERGE_TREE_FLOOR`], before any merge runs;
/// - [`MergeTreeError::Git`] where git fails, as distinct from meeting a conflict, with git's
///   reason, as [`crate::Invocation::output`] says.
pub fn merge_tree(
    root: &Path,
    base: &ObjectId,
    ours: &ObjectId,
    theirs: &ObjectId,
) -> Result<Merged, MergeTreeError> {
    check_floor(version(root).map_err(MergeTreeError::Git)?)?;
    merge_tree_unchecked(root, base, ours, theirs).map_err(MergeTreeError::Git)
}

/// [`merge_tree`] without its version check, for a caller that made it once.
fn merge_tree_unchecked(
    root: &Path,
    base: &ObjectId,
    ours: &ObjectId,
    theirs: &ObjectId,
) -> io::Result<Merged> {
    let (code, out) = merge_tree_invocation(root, base, ours, theirs).code_and_output()?;
    parse_merge_tree(code, &out)
}

/// The invocation [`merge_tree_unchecked`] runs, built unrun so a test reads its arguments, per
/// `design@git@writes-turn-automatic-gc-off`.
fn merge_tree_invocation(
    root: &Path,
    base: &ObjectId,
    ours: &ObjectId,
    theirs: &ObjectId,
) -> Invocation {
    git(root)
        .args(["-c", "gc.auto=0", "merge-tree", "--write-tree", "-z"])
        .args(["--name-only", "--no-messages"])
        .args([format!("--merge-base={base}")])
        .args([ours.as_str(), theirs.as_str()])
        // git exits 1 where the merge met a conflict, having written its tree.
        .accept(1)
}

/// The output of `git merge-tree --write-tree -z --name-only --no-messages`, which exited `code`:
/// the tree's id ending in a NUL byte, then, after a conflict, each conflicted path ending in one,
/// a path named once per stage it holds.
fn parse_merge_tree(code: i32, out: &[u8]) -> io::Result<Merged> {
    let mut fields = out.split(|b| *b == 0).filter(|f| !f.is_empty());
    let tree = fields
        .next()
        .and_then(|f| std::str::from_utf8(f).ok())
        .and_then(ObjectId::from_hex)
        .ok_or_else(|| {
            io::Error::other(format!(
                "`git merge-tree` printed `{}`, which names no tree",
                String::from_utf8_lossy(out)
            ))
        })?;
    if code == 0 {
        return Ok(Merged::Clean(tree));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for path in fields {
        if paths.last().map(Vec::as_slice) != Some(path) {
            paths.push(path.to_vec());
        }
    }
    Ok(Merged::Conflicted { tree, paths })
}

/// One fold of [`fold`]: the commits `fixups` folded into the commit `target`, which takes the
/// message `message`, byte for byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fold {
    /// The commit the fixups are folded into, which keeps its place in the range.
    pub target: ObjectId,
    /// The commits folded into it; their changes and the target's are applied in the order the
    /// commits replayed list them.
    pub fixups: Vec<ObjectId>,
    /// The message of the commit written in the target's place.
    pub message: Vec<u8>,
}

/// Why [`replay`] or [`fold`] wrote nothing.
#[derive(Debug)]
pub enum ReplayError {
    /// The git that serves the repository is older than [`MERGE_TREE_FLOOR`]; the version found.
    GitTooOld(GitVersion),
    /// `commit` does not have exactly one parent: a merge, or a root commit. `parents` is what its
    /// own object names, whatever a replace ref or a grafts file says.
    NotOneParent {
        /// The commit.
        commit: ObjectId,
        /// The parents its object names.
        parents: Vec<ObjectId>,
    },
    /// A fold names `commit`, as a target or a fixup, and it is not among the commits replayed.
    NotInRange(ObjectId),
    /// `commit` is named twice across the folds, as a target or a fixup.
    NamedTwice(ObjectId),
    /// The message of the fold of `target` cannot be a commit's.
    Message {
        /// The target of the fold.
        target: ObjectId,
        /// Why.
        error: MessageError,
    },
    /// git failed, with its reason; objects written before the failure are reached by no ref.
    Git(io::Error),
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::GitTooOld(found) => MergeTreeError::GitTooOld(*found).fmt(f),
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

/// One step of a [`Replay`]: the change of `commit` merged onto the commit written last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The commit of the range whose change this step applies.
    pub commit: ObjectId,
    /// The tree of the commit the commit this step closes will name as its parent: the commit
    /// written last for a commit replayed alone, the commit written before the target for a fold.
    /// A closing tree equal to it is a commit the rewrite empties.
    pub parent_tree: ObjectId,
    /// The tree the merge wrote, or the paths in conflict.
    pub merged: Merged,
    /// Whether [`Replay::write`] for this step writes a commit of the new history: a commit
    /// replayed alone, or the last step of a fold. A step that does not close writes a provisional
    /// commit, which the next step of its fold merges onto and no ref or later commit reaches.
    pub closes: bool,
}

/// How the commit of one change is written.
#[derive(Debug)]
enum Finish {
    /// Alone, with its own message.
    Own,
    /// A step of a fold before its last: a provisional commit.
    Provisional,
    /// The last step of a fold: the target, given by its object, with the fold's message.
    Fold {
        target: ObjectId,
        object: CommitObject,
        message: Vec<u8>,
    },
}

/// One commit of the range, as the replay applies it.
#[derive(Debug)]
struct Change {
    commit: ObjectId,
    object: CommitObject,
    /// The one parent its object names, the base of its merge.
    parent: ObjectId,
    finish: Finish,
}

/// A merge replay under way, which [`replay`] and [`fold`] give: one step per commit of the range,
/// the caller asking each step's merge with [`Replay::step`], deciding which conflicts it accepts,
/// changing the tree where it chooses, and writing it with [`Replay::write`]; then
/// [`Replay::finish`] gives the new head. A commit replayed alone whose parent is the commit
/// written last is kept as it is, with no step: the start of the range the rewrite leaves alone
/// keeps its ids and its signatures. No ref moves, and the index and the working tree are not read.
#[derive(Debug)]
pub struct Replay {
    root: PathBuf,
    changes: VecDeque<Change>,
    /// The commit written last, or kept, and its tree.
    tip: ObjectId,
    tip_tree: ObjectId,
    /// The commit the fold under way will name as its parent, and its tree.
    fold_parent: Option<(ObjectId, ObjectId)>,
    /// The change of the step given and not yet written.
    pending: Option<Change>,
    signatures_dropped: Vec<ObjectId>,
}

/// Replay `commits`, oldest first, onto the commit `onto`: each commit's change, the difference
/// from the one parent its object names to it, is merged onto the commit written before it, `onto`
/// for the first, as [`Replay`] says. Every commit keeps its message, its author and its committer
/// headers byte for byte; the replay of a list in another order than the range's moves commits, and
/// the replay of the range onto another base moves the range.
///
/// # Errors
///
/// Before any write: [`ReplayError::GitTooOld`], as [`merge_tree`] refuses;
/// [`ReplayError::NotOneParent`] for a merge or a root commit; [`ReplayError::Git`] where git fails
/// to read a commit or its version.
pub fn replay(root: &Path, onto: &ObjectId, commits: &[ObjectId]) -> Result<Replay, ReplayError> {
    fold(root, onto, commits, &[])
}

/// Replay `commits`, oldest first, onto the commit `onto`, as [`replay`] does, each fold of `folds`
/// applied: at its target's place, the changes of the target and of each of its fixups are merged
/// in the order `commits` lists them, and one commit is written, the target's object with the merged tree and
/// the fold's message; a fixup writes no commit of its own. The commits named by no fold are
/// replayed as [`replay`] replays them.
///
/// # Errors
///
/// Before any write: each refusal of [`replay`]; [`ReplayError::NotInRange`] for a target or a
/// fixup that is not one of `commits`; [`ReplayError::NamedTwice`] for a commit two folds name, or
/// one fold twice; [`ReplayError::Message`] for a message [`check_message`] refuses.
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
    check_floor(found).map_err(|_| ReplayError::GitTooOld(found))?;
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
        // The changes of the target and its fixups in the order `commits` gives them, so a
        // change that builds on an older one of the group is merged after it, whichever commit
        // of the group is the target.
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
    /// The next step, its merge run; `None` once every commit is written or kept.
    ///
    /// # Errors
    ///
    /// git fails to merge, as distinct from meeting a conflict, with git's reason.
    ///
    /// # Panics
    ///
    /// When the step given last is not written yet.
    pub fn step(&mut self) -> Option<io::Result<Step>> {
        assert!(
            self.pending.is_none(),
            "a step of the replay was given and not written"
        );
        loop {
            let change = self.changes.pop_front()?;
            let onto_tip = change.parent == self.tip;
            if onto_tip && matches!(change.finish, Finish::Own) {
                // Its change already sits on the tip: the commit stays as it is.
                self.tip_tree = change.object.tree();
                self.tip = change.commit;
                continue;
            }
            let merged = if onto_tip {
                Merged::Clean(change.object.tree())
            } else {
                match merge_tree_unchecked(&self.root, &change.parent, &self.tip, &change.commit) {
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

    /// Write the commit of the step given last, with `tree`, the merged tree or the tree its caller
    /// made from it: a commit replayed alone or a fold's provisional commit is its own object with
    /// `tree` and the tip as parent; the last step of a fold writes the target's object with `tree`,
    /// the commit before the fold as parent, and the fold's message. Every other header is kept, as
    /// [`CommitObject::rewritten`] says, which drops the signature of an object it changes.
    ///
    /// # Errors
    ///
    /// git fails to write the commit, with git's reason.
    ///
    /// # Panics
    ///
    /// When no step is given and unwritten, and when the operating system cannot create the thread
    /// that writes git's input, as [`crate::Invocation::output`] says.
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

    /// The new head, the commit written or kept last, `onto` for an empty range, and each commit,
    /// by its old id, whose rewrite dropped its signature, oldest first.
    ///
    /// # Panics
    ///
    /// When a step remains, or was given and not written.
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

    /// The claim (`design@git@writes-turn-automatic-gc-off`): the invocation `merge_tree` runs turns
    /// automatic gc off. Mutation checked, in `merge_tree_invocation`: `"gc.auto=0"` made `"gc.auto=1"`; caught.
    #[test]
    fn the_merge_runs_with_automatic_gc_off() {
        let a = ObjectId::from_hex("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").expect("an id");
        let b = ObjectId::from_hex("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").expect("an id");
        let args: Vec<String> = merge_tree_invocation(
            Path::new("."),
            &a,
            &b,
            &ObjectId::from_hex("cccccccccccccccccccccccccccccccccccccccc").expect("an id"),
        )
        .arguments()
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
        assert_eq!(
            args,
            [
                "-c",
                "gc.auto=0",
                "merge-tree",
                "--write-tree",
                "-z",
                "--name-only",
                "--no-messages",
                "--merge-base=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                "cccccccccccccccccccccccccccccccccccccccc"
            ]
        );
    }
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

    /// Write `text` into `file` of `repo` and commit every change with `message`.
    fn change(repo: &Path, file: &str, text: &str, message: &str) -> ObjectId {
        write(repo, file, text);
        commit_all(repo, message)
    }

    /// Run `replay` to its end, writing each step's merged tree as it is: the steps, and the result.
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

    /// The claim (C2, the floor): every version below 2.40.0 is refused, naming the version found,
    /// and 2.40.0 and every later one pass. Mutation checked: `found < MERGE_TREE_FLOOR` made
    /// `found <= MERGE_TREE_FLOOR`; caught.
    #[test]
    fn the_merge_replay_needs_git_2_40() {
        let v = |major, minor, patch| GitVersion {
            major,
            minor,
            patch,
        };
        assert!(matches!(
            check_floor(v(2, 39, 9)),
            Err(MergeTreeError::GitTooOld(found)) if found == v(2, 39, 9)
        ));
        assert!(check_floor(v(1, 99, 0)).is_err());
        assert!(check_floor(v(2, 40, 0)).is_ok());
        assert!(check_floor(v(3, 0, 0)).is_ok());
    }

    /// The claim (C2, the answer): a clean merge is its tree, and a conflict is its tree with each
    /// conflicted path once, whatever number of stages git names it with. Mutation checked: the
    /// check against the last path pushed removed, which keeps each stage's line; caught.
    #[test]
    fn the_output_of_merge_tree_is_a_tree_or_the_conflicted_paths() {
        let tree = "1234567890123456789012345678901234567890";
        let id = ObjectId::from_hex(tree).expect("an id");
        assert_eq!(
            parse_merge_tree(0, format!("{tree}\0").as_bytes()).expect("clean"),
            Merged::Clean(id.clone())
        );
        assert_eq!(
            parse_merge_tree(1, format!("{tree}\0a.md\0a.md\0a.md\0b.md\0").as_bytes())
                .expect("conflicted"),
            Merged::Conflicted {
                tree: id,
                paths: vec![b"a.md".to_vec(), b"b.md".to_vec()],
            }
        );
        assert!(parse_merge_tree(0, b"no tree\0").is_err());
    }

    /// The claim (C2, the merge): `merge_tree` applies a commit's change onto another commit, and
    /// names the path where both changed the same lines.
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

    /// The claim: replayed onto another base, each commit is written again onto the commit written
    /// before it, with its change, its message and its author and committer headers; a commit whose
    /// parent is the tip already is kept with no step. Mutation checked: in `Replay::write`, the
    /// parent `self.tip.clone()` of a commit replayed alone made `change.parent.clone()`, which
    /// writes it onto its old parent; caught.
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

    /// The claim: a replay in another order moves commits, and a change that clashes with the tip
    /// is a step naming its conflicted path, with the tree of the commit it would close onto.
    /// Mutations checked, in `Replay::step`, each caught: `let onto_tip = change.parent == self.tip;`
    /// made `let onto_tip = true;`; the `None => self.tip_tree.clone(),` arm of `parent_tree` made
    /// `None => change.object.tree(),`.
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

    /// The claim: a fold writes its target with the merged change of each fixup and the fold's
    /// message, in the target's place, its steps before the last provisional; the commits after it
    /// are replayed, so the head keeps its tree with one commit fewer per fixup. Mutation checked: in
    /// `Replay::write`, the fold's parent `self.fold_parent` made the tip, which writes the target
    /// onto its own provisional commit; caught.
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

    /// The claim: a fold whose target is newer than its fixup merges their changes in range
    /// order at the target's place, so a target that changes what the older fixup added merges
    /// cleanly there. Mutation checked, in `fold`: `group.sort_by_key(|(c, _, _)| at(c));`
    /// removed, which merges the target's change first, onto a tip that lacks the file; caught.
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

    /// The claim: a fold naming a commit out of the range, a commit named twice, or a message
    /// holding a NUL byte, and a replay over a merge, are refused before any write. Mutations
    /// checked, in `fold`, each caught: `if !in_range.contains(commit) {` made `if false {`;
    /// `if !named.insert(commit) {` made `if false && !named.insert(commit) {`; the
    /// `check_message(..)?` of each fold made `let _ = check_message(&f.message);`; and the
    /// `[parent] => {` arm of `read` made `[parent, ..] => {`.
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
        let merge = crate::ObjectId::from_hex(&crate::commit_of(repo, "HEAD").expect("HEAD"))
            .expect("an id");
        let before_merge = object_counts(repo);
        assert!(matches!(
            replay(repo, &base, std::slice::from_ref(&merge)).expect_err("refused"),
            ReplayError::NotOneParent { commit, parents } if commit == merge && parents.len() == 2
        ));
        assert_eq!(object_counts(repo), before_merge);
    }

    /// The claim: a signed commit written again is named among the signatures dropped, oldest
    /// first; a signed commit kept as it is, folded as a fixup, written as a provisional commit, or
    /// written back byte for byte as a fold's target whose fixup changes nothing and whose message
    /// stays, is not. Mutations checked, in `Replay::write`: `!provisional &&` removed from the test
    /// of a dropped signature, which names the target twice; `new != *object && ` removed, which
    /// names the target written back; each caught.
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
        // Onto another base, so the fold's provisional commit differs from the target too.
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
