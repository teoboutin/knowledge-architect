//! The part that `split-by-path` and `prune-dead-paths` share. They put other commits in place of
//! some, and the files at HEAD stay the same. So nothing is merged, uncommitted work can stay, and
//! no file on disk changes.
//!
//! The plan writes the new commits too, which no ref reaches, so that it prints their ids and makes
//! every check that `--apply` makes. See `design@history@report-before-apply`.
//!
//! Call [`refusals`] first. Only without any is [`with_parent_trees`] right, and [`run`] relies on
//! being given what [`refusals`] found. It panics on a detached HEAD otherwise.

use crate::backup::{self, BranchMove};
use crate::output::outln;
use crate::range::Range;
use crate::reword;
use crate::rewrite;
use knowledge_architect_git::{
    self as git, CommitObject, NewCommit, ObjectId, RewordError, TreeChange,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

/// A path as git's bytes, from the top of the repository.
pub(crate) type RepoPath = Vec<u8>;

/// A commit that takes the place of another, or shares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Piece {
    pub(crate) tree: ObjectId,
    pub(crate) message: Vec<u8>,
    /// The files it has to change against the commit before it, no more and no fewer.
    pub(crate) paths: BTreeSet<RepoPath>,
}

/// What a command asks of [`run`].
#[derive(Debug)]
pub(crate) struct Replacement {
    /// The name of the command, for its backup refs.
    pub(crate) command: &'static str,
    /// The lines that open the plan.
    pub(crate) lines: Vec<String>,
    /// Why it cannot be done. With any, nothing is written.
    pub(crate) refusals: Vec<String>,
    /// What stands in place of each commit that does not stay as it is. None for one that goes. A
    /// commit whose files stay belongs here too if those of the commit before it change, since it
    /// then changes other files. [`verify`] refuses the result otherwise.
    pub(crate) places: BTreeMap<ObjectId, Vec<Piece>>,
}

/// Why the range or the place of HEAD allows no such rewrite. Ask before reading what the commits
/// change, since that takes each one's parent for the commit before it.
pub(crate) fn refusals(
    top: &Path,
    range: &Range,
    old: &[(ObjectId, CommitObject)],
) -> Result<Vec<String>, String> {
    let (branch, head_ref) = rewrite::head(top)?;
    let head = rewrite::head_refusal(branch.as_deref(), head_ref.as_deref());
    let commits = git::reword_refusals(&range.merge_base, old, &BTreeMap::new());
    let commits = commits
        .iter()
        // A branch without a commit leaves nothing to do, which is no refusal.
        .filter(|r| !matches!(r, RewordError::EmptyRange))
        .map(reword::worded);
    Ok(head.into_iter().chain(commits).collect())
}

/// Each commit of the range with the tree of the commit before it.
pub(crate) fn with_parent_trees<'a>(
    top: &Path,
    range: &Range,
    old: &'a [(ObjectId, CommitObject)],
) -> Result<Vec<(&'a ObjectId, &'a CommitObject, ObjectId)>, String> {
    let mut before = git::read_commit_object(top, &range.merge_base)
        .map_err(|e| format!("cannot read commit {}: {e}", range.merge_base))?
        .tree();
    Ok(old
        .iter()
        .map(|(id, object)| (id, object, std::mem::replace(&mut before, object.tree())))
        .collect())
}

/// The path that `change` is about.
pub(crate) fn path_of(change: &TreeChange) -> &RepoPath {
    match change {
        TreeChange::Put { path, .. } | TreeChange::Remove { path } => path,
    }
}

/// A path for the output.
pub(crate) fn shown(path: &[u8]) -> String {
    String::from_utf8_lossy(path).into_owned()
}

/// Write what `asked` puts in place, check it and print the plan. With `apply`, move the branch.
/// `more` gives further lines once the ids of the new commits are known, from each old commit with
/// those in its place.
pub(crate) fn run(
    top: &Path,
    range: &Range,
    base_line: &str,
    old: &[(ObjectId, CommitObject)],
    asked: &Replacement,
    apply: bool,
    more: impl Fn(&[(ObjectId, Vec<ObjectId>)]) -> Vec<String>,
) -> Result<ExitCode, String> {
    let (branch, head_ref) = rewrite::head(top)?;
    for line in &asked.lines {
        outln!("{line}");
    }
    outln!("{base_line}");
    let head = branch
        .as_deref()
        .or(head_ref.as_deref())
        .unwrap_or("a detached HEAD");
    outln!("range: {}..{} on {head}", range.merge_base, range.head);
    if !asked.refusals.is_empty() {
        return Ok(rewrite::refuse(
            "refused",
            &asked.refusals,
            apply,
            "nothing written",
        ));
    }
    let Some(branch) = branch else {
        unreachable!("a HEAD on no branch is a refusal of the plan");
    };
    let new: BTreeMap<ObjectId, Vec<NewCommit>> = asked
        .places
        .iter()
        .map(|(id, pieces)| {
            let commits = pieces.iter().map(|p| NewCommit {
                tree: p.tree.clone(),
                message: p.message.clone(),
            });
            (id.clone(), commits.collect())
        })
        .collect();
    let done = git::replace_commits(top, &range.merge_base, old, &new)
        .map_err(|e| format!("cannot write the new commits: {e}; no ref moved"))?;
    for line in more(&done.commits) {
        outln!("{line}");
    }
    let noted = rewrite::notes(top)?;
    for (id, places) in &done.commits {
        if let Some(refs) = noted.get(id).filter(|_| !places.contains(id)) {
            outln!(
                "note: {id} carries a note in {}, which stays on the old commit",
                refs.join(", ")
            );
        }
    }
    let new_head = done.rewritten.head;
    let problems = verify(top, range, old, asked, &new_head)?;
    if !problems.is_empty() {
        return Ok(rewrite::refuse(
            "verification failed",
            &problems,
            apply,
            "no ref moved",
        ));
    }
    let kept = done.commits.iter().filter(|(id, p)| p.contains(id)).count();
    let written: usize = done.commits.iter().map(|(_, p)| p.len()).sum();
    if !apply {
        outln!(
            "{} commit(s) to write, {kept} stay as they are",
            written - kept
        );
        for id in &done.rewritten.signatures_dropped {
            outln!("signature dropped: {id}, whose signature a rewrite cannot keep");
        }
        outln!("--apply would succeed");
        return Ok(ExitCode::SUCCESS);
    }
    let step = BranchMove {
        branch: &branch,
        old: &range.head,
        new: &new_head,
    };
    let moved = backup::keep_and_move(top, asked.command, &step)?;
    let applied = format!(
        "applied: {} commit(s) written, {kept} left as they were; tree at HEAD unchanged",
        written - kept
    );
    Ok(rewrite::report_move(
        moved,
        &step,
        &applied,
        &done.rewritten.signatures_dropped,
        false,
    ))
}

/// What is wrong with the commits up to `new_head`. Git reads them back and compares their trees, so
/// a mistake in the way we built one shows.
fn verify(
    top: &Path,
    range: &Range,
    old: &[(ObjectId, CommitObject)],
    asked: &Replacement,
    new_head: &ObjectId,
) -> Result<Vec<String>, String> {
    let new = rewrite::commits(top, &range.merge_base, new_head)?;
    let base = git::read_commit_object(top, &range.merge_base)
        .map_err(|e| format!("cannot read commit {}: {e}", range.merge_base))?
        .tree();
    let mut problems = Vec::new();
    let tip = |commits: &[(ObjectId, CommitObject)]| {
        commits.last().map_or(base.clone(), |(_, o)| o.tree())
    };
    if tip(old) != tip(&new) {
        problems.push("the files at HEAD would differ from what they are now".to_string());
    }
    let mut written = new.iter();
    let mut before = base.clone();
    let mut old_before = base.clone();
    for (id, object) in old {
        let same_start = std::mem::replace(&mut old_before, object.tree()) == before;
        let Some(pieces) = asked.places.get(id) else {
            match written.next() {
                Some((_, found)) if found.tree() == object.tree() && same_start => {}
                _ => problems.push(format!(
                    "commit {id} would not make the change it made, and the plan does not say so"
                )),
            }
            before = object.tree();
            continue;
        };
        for piece in pieces {
            let Some((new_id, found)) = written.next() else {
                problems.push(format!("a commit in place of {id} is missing"));
                continue;
            };
            let changed: BTreeSet<RepoPath> = git::changed_paths(top, &before, &found.tree())
                .map_err(|e| format!("cannot compare commit {new_id}: {e}"))?
                .into_iter()
                .collect();
            if changed != piece.paths {
                let wrong: Vec<String> = changed
                    .symmetric_difference(&piece.paths)
                    .map(|p| shown(p))
                    .collect();
                problems.push(format!(
                    "commit {new_id}, in place of {id}, would differ from the plan at {}",
                    wrong.join(", ")
                ));
            }
            before = found.tree();
        }
    }
    if written.next().is_some() {
        problems.push("the result holds more commits than the plan".to_string());
    }
    Ok(problems)
}
