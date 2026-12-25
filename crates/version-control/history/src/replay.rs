//! The part that `move-commits` and `squash-scattered` share. It applies each commit's change to
//! its new parent and writes the generated files again, checks the result, and then moves the
//! branch and the files. A command describes what it wants as a [`Rewrite`].
//!
//! `design@history@when-a-rewrite-stops` lists what makes it stop.
//!
//! The plan does everything that comes before the move, and so writes the new commits too. No ref
//! reaches them. Put a new check before the `if !apply` in [`run`]. Otherwise the plan says that
//! `--apply` would succeed, and it does not.

use crate::backup;
use crate::output::outln;
use crate::range::Range;
use crate::rewrite;
use knowledge_architect_git::{self as git, CommitObject, Fold, Merged, ObjectId, ReplayError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

/// Writes the generated files of a commit again, for a rewrite that changes trees.
///
/// `klarch` implements it with its checker, which this crate does not know. See
/// `design@history@generated-files-regenerated-through-a-hook`.
///
/// Every path is that of git, as bytes from the top of the repository with `/` between segments.
/// Convert them if your project lies further down.
pub trait TreeFixer {
    /// Write every generated file of `commit` again, and return the new tree with their paths.
    ///
    /// The plan calls this too, so write objects only, no ref and no file that git tracks.
    ///
    /// `commit` was written for this call and no ref reaches it. It has the merged tree, but the
    /// parents and the message of the original commit. A text file in conflict holds git's
    /// markers.
    ///
    /// Read everything from `commit`, the list of generated files too. A file that is generated at
    /// HEAD can be written by hand here. If you list one that you did not write, the rewrite takes
    /// its conflict for resolved and keeps the markers.
    ///
    /// # Errors
    ///
    /// - [`FixError::Refused`] if the files of this commit do not allow it, such as a changelog line
    ///   that cannot be read. The run refuses and returns 1.
    /// - [`FixError::Failed`] if git fails or the tree cannot be read. The run returns an `Err`.
    fn regenerate(&self, root: &Path, commit: &ObjectId) -> Result<Regenerated, FixError>;
}

/// What [`TreeFixer::regenerate`] returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regenerated {
    /// The tree with every generated file written again.
    pub tree: ObjectId,
    /// The path of every generated file, changed or not.
    pub generated: Vec<Vec<u8>>,
}

/// Why [`TreeFixer::regenerate`] returned no tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixError {
    /// The files of the commit do not allow it. The text names the file.
    Refused(String),
    /// Git failed, or the tree could not be read.
    Failed(String),
}

/// What a command asks of the replay.
#[derive(Clone, Debug)]
pub(crate) struct Rewrite {
    /// The name of the command, for its backup refs.
    pub(crate) command: &'static str,
    /// The parent of the first commit, which is the merge base or the new base of `--onto`.
    pub(crate) onto: ObjectId,
    /// Every commit of the range exactly once in its new order, the folded ones included.
    pub(crate) order: Vec<ObjectId>,
    /// Which commits are folded into which, and the message of each result.
    pub(crate) folds: Vec<Fold>,
    /// The files at HEAD must be the same afterwards. False only for a move onto a new base.
    pub(crate) keeps_head_tree: bool,
    /// The lines that open the plan.
    pub(crate) lines: Vec<String>,
    /// What the command found wrong with its arguments. With any, the replay does not run, since
    /// the order or the folds are not what was asked.
    pub(crate) refusals: Vec<String>,
}

/// How far the replay came.
#[derive(Debug, Default)]
struct Outcome {
    /// Why the rewrite must not go ahead.
    refusals: Vec<String>,
    /// The new head, if the replay reached its end. If you stop earlier, give a refusal, or [`run`]
    /// panics.
    head: Option<ObjectId>,
    /// The commits that lost their signature.
    signatures_dropped: Vec<ObjectId>,
    /// The commits with a conflict in generated files that was settled, and those files.
    resolved: Vec<(ObjectId, Vec<Vec<u8>>)>,
}

/// The commit under which the output names `commit`, which for a folded one is its target.
fn named_as<'a>(commit: &'a ObjectId, folds: &'a [Fold]) -> &'a ObjectId {
    folds
        .iter()
        .find(|f| f.target == *commit || f.fixups.contains(commit))
        .map_or(commit, |f| &f.target)
}

/// The paths for the output, separated by commas.
fn printed(paths: &[Vec<u8>]) -> String {
    paths
        .iter()
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The `paths` in conflict that writing the `generated` files again did not settle.
fn unresolved(paths: &[Vec<u8>], generated: &[Vec<u8>]) -> Vec<Vec<u8>> {
    paths
        .iter()
        .filter(|p| !generated.contains(p))
        .cloned()
        .collect()
}

/// Whether neither `named` nor any commit folded into it changed a file before the rewrite. Such a
/// commit may stay empty. `trees` holds the tree of each commit of the range and of the merge base.
fn was_empty(
    named: &ObjectId,
    rewrite: &Rewrite,
    objects: &BTreeMap<&ObjectId, &CommitObject>,
    trees: &BTreeMap<ObjectId, ObjectId>,
) -> bool {
    let fixups = rewrite
        .folds
        .iter()
        .find(|f| f.target == *named)
        .map_or(&[][..], |f| f.fixups.as_slice());
    std::iter::once(named).chain(fixups).all(|c| {
        let object = objects[c];
        object
            .parents()
            .first()
            .and_then(|p| trees.get(p))
            .is_some_and(|t| *t == object.tree())
    })
}

/// The refusal of a commit that would end up changing nothing.
fn empties(named: &ObjectId) -> String {
    format!(
        "commit {named}: the rewrite empties it, as its change is already in the commits before it"
    )
}

/// The refusal of a conflict at `stopping`.
fn conflict_refusal(named: &ObjectId, stopping: &[Vec<u8>]) -> String {
    format!(
        "commit {named}: its change conflicts at {}, which no regeneration resolves: the rewrite \
         stops there; reorder by hand, or rebase",
        printed(stopping)
    )
}

/// The refusal of a working tree where `paths` are not committed. `None` for a clean one.
/// See `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`.
fn dirty_refusal(paths: &[Vec<u8>]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    Some(format!(
        "the working tree is not clean, and a rewrite that changes trees brings it to the new tip: \
         {}; commit, move or remove each, or ignore an untracked one in the project's \
         `.gitignore` or in `.git/info/exclude`, since the per-user excludes file is not read",
        printed(paths)
    ))
}

/// What would be lost if git wrote the paths `changed`. `standing` holds what is on disk in their
/// place, by [`git::standing_at`]. Since the tree is clean, only ignored files can be lost, and no
/// commit holds them. See `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.
///
/// An entry of `untracked` with a `/` at its end is a directory without a tracked file, and git does
/// not list what is in it. Another file in there is no obstacle. Git deletes a whole directory
/// where the new tip has a file, so an entry below something in the way is lost as well.
///
/// An empty directory there is refused too, and so is a nested repository where the new tip has a
/// submodule. Git would lose nothing in either, but both are too rare for a check of their own.
fn overwritten(standing: &[Vec<u8>], untracked: &[Vec<u8>]) -> BTreeSet<Vec<u8>> {
    let within = |path: &[u8], dir: &[u8]| {
        path.strip_prefix(dir)
            .is_some_and(|rest| rest.is_empty() || rest[0] == b'/')
    };
    let mut lost = BTreeSet::new();
    for found in standing {
        for entry in untracked {
            let bare = entry.strip_suffix(b"/").unwrap_or(entry);
            if within(bare, found) {
                lost.insert(entry.clone());
            } else if within(found, bare) {
                lost.insert(found.clone());
            }
        }
    }
    lost
}

/// Replay `rewrite` over `range`, check the result and print the plan. With `apply`, move the
/// branch and update the files.
pub(crate) fn run(
    top: &Path,
    range: &Range,
    base_line: &str,
    rewrite: &Rewrite,
    apply: bool,
    hook: Option<&dyn TreeFixer>,
) -> Result<ExitCode, String> {
    let (branch, head_ref) = rewrite::head(top)?;
    let mut refusals: Vec<String> = rewrite::head_refusal(branch.as_deref(), head_ref.as_deref())
        .into_iter()
        .collect();
    let dirty = git::worktree_clean(top)
        .map_err(|e| format!("cannot read whether the working tree is clean: {e}"))?;
    refusals.extend(dirty_refusal(&dirty));
    refusals.extend(rewrite.refusals.iter().cloned());
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let outcome = if rewrite.refusals.is_empty() {
        replay(top, rewrite, &range.merge_base, &old, hook)?
    } else {
        Outcome::default()
    };
    refusals.extend(outcome.refusals.iter().cloned());

    let head = branch
        .as_deref()
        .or(head_ref.as_deref())
        .unwrap_or("a detached HEAD");
    for line in &rewrite.lines {
        outln!("{line}");
    }
    outln!("{base_line}");
    outln!("range: {}..{} on {head}", range.merge_base, range.head);
    for id in &outcome.signatures_dropped {
        outln!("signature dropped: {id}, whose signature a rewrite cannot keep");
    }
    for (id, paths) in &outcome.resolved {
        outln!(
            "conflict resolved by regenerating: {id}: {}",
            printed(paths)
        );
    }
    if !refusals.is_empty() {
        for refusal in &refusals {
            outln!("refused: {refusal}");
        }
        outln!(
            "{}",
            if apply {
                "nothing written"
            } else {
                "--apply would refuse"
            }
        );
        return Ok(ExitCode::from(1));
    }
    let (Some(branch), Some(new_head)) = (branch, outcome.head.clone()) else {
        unreachable!("a HEAD on no branch, and a replay that stopped, are refusals of the plan");
    };
    // The plan checks this too, since its exit code 0 promises that `--apply` succeeds, per
    // `design@history@report-before-apply`.
    let new = rewrite::commits(top, &rewrite.onto, &new_head)?;
    let kept: BTreeSet<&ObjectId> = new.iter().map(|(id, _)| id).collect();
    let noted = rewrite::notes(top)?;
    for (id, _) in old.iter().filter(|(id, _)| !kept.contains(id)) {
        if let Some(refs) = noted.get(id) {
            outln!(
                "note: {id} carries a note in {}, which stays on the old commit",
                refs.join(", ")
            );
        }
    }
    let problems = verify(top, rewrite, &old, &new)?;
    if !problems.is_empty() {
        for problem in &problems {
            outln!("verification failed: {problem}");
        }
        outln!(
            "{}",
            if apply {
                "no ref moved"
            } else {
                "--apply would refuse"
            }
        );
        return Ok(ExitCode::from(1));
    }
    // This has to come before the branch moves. Git would replace an untracked file without a word,
    // and stop at a hidden one that was edited.
    let changed = git::changed_paths(top, &range.head, &new_head)
        .map_err(|e| format!("cannot read the paths the new tip changes: {e}"))?;
    let untracked = git::untracked_entries(top)
        .map_err(|e| format!("cannot read the untracked entries of the working tree: {e}"))?;
    let mut in_the_way = Vec::new();
    let standing = changed
        .iter()
        .filter_map(|path| git::standing_at(top, path).transpose())
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| format!("cannot read what stands where the new tip writes: {e}"))?;
    let lost: Vec<Vec<u8>> = overwritten(&standing, &untracked).into_iter().collect();
    if !lost.is_empty() {
        in_the_way.push(format!(
            "the new tip tracks a path where the working tree holds an untracked entry, ignored, \
             that no commit holds, and the update to the new tip would overwrite it: {}; move or \
             remove each",
            printed(&lost)
        ));
    }
    let mut hidden = git::hidden_files(top)
        .map_err(|e| format!("cannot read which files git status does not report: {e}"))?;
    hidden.retain(|path| changed.contains(path));
    if !hidden.is_empty() {
        in_the_way.push(format!(
            "the new tip changes a file marked `assume-unchanged` or `skip-worktree`, where git \
             does not show an edit and could stop the update to the new tip: {}; clear the mark \
             with `git update-index --no-assume-unchanged <path>` or `git update-index \
             --no-skip-worktree <path>`, then see in `git status` whether you edited it",
            printed(&hidden)
        ));
    }
    if !in_the_way.is_empty() {
        for refusal in &in_the_way {
            outln!("refused: {refusal}");
        }
        outln!(
            "{}",
            if apply {
                "no ref moved"
            } else {
                "--apply would refuse"
            }
        );
        return Ok(ExitCode::from(1));
    }
    if !apply {
        outln!("--apply would succeed");
        return Ok(ExitCode::SUCCESS);
    }
    let moved = backup::keep_and_move(top, rewrite.command, &branch, &range.head, &new_head)?;
    // From here on a failure returns 1. An `Err` would say that no ref was created.
    if let backup::Moved::Done { backup } = &moved {
        if let Err(e) = git::update_worktree(top, &range.head, &new_head) {
            // Git refuses before it writes a file, so the way back moves the branch alone.
            outln!(
                "not updated: the working tree and the index, from {} to {new_head}: {e}",
                range.head
            );
            outln!("backup: {backup}, which holds the old head {}", range.head);
            outln!("undo:   {}", backup::undo(&branch, &range.head, &new_head));
            return Ok(ExitCode::from(1));
        }
    }
    let before: BTreeSet<&ObjectId> = old.iter().map(|(id, _)| id).collect();
    let applied = format!(
        "applied: {} commit(s) written, {} left as they were{}",
        kept.difference(&before).count(),
        kept.intersection(&before).count(),
        if rewrite.keeps_head_tree {
            "; tree at HEAD unchanged"
        } else {
            ""
        }
    );
    Ok(rewrite::report_move(
        moved,
        &branch,
        &range.head,
        &new_head,
        &applied,
        &outcome.signatures_dropped,
        true,
    ))
}

/// Merge each commit of `old`, the range, in its new order and write it, until one cannot be
/// written.
fn replay(
    top: &Path,
    rewrite: &Rewrite,
    merge_base: &ObjectId,
    old: &[(ObjectId, CommitObject)],
    hook: Option<&dyn TreeFixer>,
) -> Result<Outcome, String> {
    let mut outcome = Outcome::default();
    let mut replay = match git::fold(top, &rewrite.onto, &rewrite.order, &rewrite.folds) {
        Ok(replay) => replay,
        Err(ReplayError::Git(e)) => return Err(format!("git failed: {e}")),
        Err(e @ ReplayError::GitTooOld(_)) => return Err(format!("{e}; nothing was written")),
        // Any other error is taken for a refusal. A new one that is a failure needs an arm above.
        Err(refused) => {
            outcome.refusals.push(refused.to_string());
            return Ok(outcome);
        }
    };
    let objects: BTreeMap<&ObjectId, &CommitObject> = old.iter().map(|(id, o)| (id, o)).collect();
    // The trees before the rewrite, to tell a commit that was always empty from one that would
    // become so.
    let mut trees: BTreeMap<ObjectId, ObjectId> =
        old.iter().map(|(id, o)| (id.clone(), o.tree())).collect();
    let base_tree = git::read_commit_object(top, merge_base)
        .map_err(|e| format!("cannot read commit {merge_base}: {e}"))?
        .tree();
    trees.insert(merge_base.clone(), base_tree);
    while let Some(step) = replay.step() {
        let step = step.map_err(|e| format!("git failed to merge: {e}"))?;
        let named = named_as(&step.commit, &rewrite.folds).clone();
        let mut tree = step.merged.tree().clone();
        let conflicted: &[Vec<u8>] = match &step.merged {
            // Git names no path for these, so writing files again cannot settle them.
            Merged::Conflicted { elsewhere, .. } if !elsewhere.is_empty() => {
                outcome.refusals.push(format!(
                    "commit {named}: git cannot tell where its change goes: {}. Rebase by hand and \
                     decide it there",
                    elsewhere.join(" ")
                ));
                return Ok(outcome);
            }
            Merged::Conflicted { paths, .. } => paths,
            Merged::Clean(_) => &[],
        };
        // Inside a fold only the last step writes a commit that stays. An earlier one may hold the
        // very mistake that a later one repairs, and the generator may be unable to read it. So it
        // is asked there only to settle a conflict.
        if let Some(hook) = hook.filter(|_| step.closes || !conflicted.is_empty()) {
            let object = objects
                .get(&step.commit)
                .expect("each step is a commit of the range");
            let provisional = object.rewritten(&tree, &object.parents(), object.message());
            let commit = git::write_commit_object(top, &provisional)
                .map_err(|e| format!("git failed to write a commit for the hook: {e}"))?;
            tree = match hook.regenerate(top, &commit) {
                Ok(regenerated) => {
                    let stopping = unresolved(conflicted, &regenerated.generated);
                    if !stopping.is_empty() {
                        outcome.refusals.push(conflict_refusal(&named, &stopping));
                        return Ok(outcome);
                    }
                    if !conflicted.is_empty() {
                        outcome.resolved.push((named.clone(), conflicted.to_vec()));
                    }
                    regenerated.tree
                }
                Err(FixError::Refused(reason)) => {
                    // The reason names the commit written for the hook, which nobody can find in
                    // the branch. The text says which commit it stands for.
                    let what = if conflicted.is_empty() {
                        String::new()
                    } else {
                        format!("its change conflicts at {}, and ", printed(conflicted))
                    };
                    outcome.refusals.push(format!(
                        "commit {named}: {what}its generated files cannot be written again: \
                         {reason}; commit {commit} is {named} as the rewrite would write it, \
                         which no ref reaches"
                    ));
                    return Ok(outcome);
                }
                Err(FixError::Failed(reason)) => {
                    return Err(format!(
                        "cannot write the generated files of commit {named} again: {reason}"
                    ));
                }
            };
        } else if !conflicted.is_empty() {
            outcome.refusals.push(conflict_refusal(&named, conflicted));
            return Ok(outcome);
        }
        // Judge a fold by its last step alone. One fixup may undo the target and the next change it
        // again. The loop goes on, so the plan names every commit that would be empty.
        if step.closes && tree == step.parent_tree && !was_empty(&named, rewrite, &objects, &trees)
        {
            outcome.refusals.push(empties(&named));
        }
        replay
            .write(&tree)
            .map_err(|e| format!("git failed to write commit {named}: {e}"))?;
    }
    let written = replay.finish();
    outcome.head = Some(written.head);
    outcome.signatures_dropped = written.signatures_dropped;
    Ok(outcome)
}

/// What is wrong with `new`, the commits written for `old`. Git can merge every step without a
/// conflict and still end with other files, as when a gather carries a change across another
/// commit. Whether each commit still makes the same change is not checked, per
/// `design@history@when-a-rewrite-stops`.
///
/// # Errors
///
/// Git cannot compare the two trees.
fn verify(
    top: &Path,
    rewrite: &Rewrite,
    old: &[(ObjectId, CommitObject)],
    new: &[(ObjectId, CommitObject)],
) -> Result<Vec<String>, String> {
    // Compare the order with the range. Compared with the result alone, an order that lost a commit
    // would agree with itself.
    let mut ordered: Vec<&ObjectId> = rewrite.order.iter().collect();
    let mut ranged: Vec<&ObjectId> = old.iter().map(|(id, _)| id).collect();
    ordered.sort();
    ranged.sort();
    if ordered != ranged {
        return Ok(vec![
            "the plan's order does not hold each commit of the range exactly once".to_string(),
        ]);
    }
    let fixups: BTreeSet<&ObjectId> = rewrite.folds.iter().flat_map(|f| &f.fixups).collect();
    let planned = ordered.len() - fixups.len();
    if planned != new.len() {
        return Ok(vec![format!(
            "the result holds {} commit(s) where the plan writes {planned}",
            new.len(),
        )]);
    }
    if rewrite.keeps_head_tree {
        if let (Some((_, was)), Some((_, now))) = (old.last(), new.last()) {
            if was.tree() != now.tree() {
                let paths = git::changed_paths(top, &was.tree(), &now.tree()).map_err(|e| {
                    format!("cannot compare the tree at HEAD with the new one: {e}")
                })?;
                return Ok(vec![format!(
                    "the files at HEAD would differ from what they are now, at {}",
                    printed(&paths)
                )]);
            }
        }
    }
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each pair is what stands in the way and what is lost. `a.md` is tracked, and the last three
    /// names only begin like an untracked one.
    #[test]
    fn what_is_untracked_and_in_the_way_is_lost() {
        let v = |items: &[&str]| -> Vec<Vec<u8>> {
            items.iter().map(|s| s.as_bytes().to_vec()).collect()
        };
        let untracked = v(&["local.md", "target/", "docs/x.log", "loc"]);
        for (standing, lost) in [
            ("local.md", &["local.md"][..]),
            ("target/x", &["target/x"]),
            ("target", &["target/"]),
            ("docs", &["docs/x.log"]),
            ("a.md", &[]),
            ("local.md.bak", &[]),
            ("targets", &[]),
            ("docs/x", &[]),
        ] {
            let found: Vec<_> = overwritten(&v(&[standing]), &untracked)
                .into_iter()
                .collect();
            assert_eq!(found, v(lost), "{standing}");
        }
    }

    /// A commit can get lost in the order that a command asks for, or in the replay. Either must be
    /// noticed before the branch moves.
    #[test]
    fn a_commit_lost_by_the_order_or_by_the_result_is_named() {
        let dir = tempfile::TempDir::with_prefix("klarch-history-verify-").expect("a directory");
        let top = dir.path();
        let id = |c: char| ObjectId::from_hex(&c.to_string().repeat(40)).expect("an id");
        let object = |c: char| {
            let raw = format!(
                "tree {}\nauthor A <a@x> 1 +0000\ncommitter A <a@x> 1 +0000\n\n{c}\n",
                id('f')
            );
            (
                id(c),
                CommitObject::parse(raw.into_bytes()).expect("a commit"),
            )
        };
        let old = vec![object('1'), object('2')];
        let planned = |order: Vec<ObjectId>| Rewrite {
            command: "move-commits",
            onto: id('0'),
            order,
            folds: Vec::new(),
            keeps_head_tree: true,
            lines: Vec::new(),
            refusals: Vec::new(),
        };
        let whole = planned(vec![id('2'), id('1')]);
        assert!(verify(top, &whole, &old, &old)
            .expect("verified")
            .is_empty());
        let fewer = verify(top, &whole, &old, &old[..1]).expect("verified");
        assert!(fewer[0].contains("holds 1 commit(s) where the plan writes 2"));
        let lost = verify(top, &planned(vec![id('1')]), &old, &old[..1]).expect("verified");
        assert!(lost[0].contains("does not hold each commit of the range exactly once"));
    }
}
