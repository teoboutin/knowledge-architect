//! The merge replay every tree-changing rewrite runs, `move-commits` and `squash-scattered`: the
//! refusal of a dirty tree, the loop over `git`'s step API that decides which conflicts the hook
//! resolves and runs the hook on each new commit's tree, the plan's refusals, the verification
//! before the move, the backup ref, the move, and the working tree brought to the new tip, per
//! `design@history@a-tree-changing-rewrite-replays-by-merge-tree`,
//! `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`,
//! `design@history@a-replay-is-verified-before-the-move`,
//! `design@history@a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`,
//! `design@history@generated-files-regenerated-through-a-hook` and
//! `design@history@report-before-apply`.
//!
//! A module of its own, and not one command's, since both commands run it whole and differ only in
//! the commits they choose, their order and their folds, which each hands it as a [`Rewrite`].
//!
//! **A plan run writes objects and no ref**: the merge of each step writes its tree, and each
//! commit is written so that the next step merges onto it and the hook reads it, as `--apply`
//! writes them; no ref reaches them, and git's gc removes them. So a plan run makes every check
//! `--apply` makes before the move, the hook's and the verification included, over the same
//! objects.

use crate::backup;
use crate::output::outln;
use crate::range::Range;
use crate::rewrite;
use knowledge_architect_git::{
    self as git, CommitObject, Fold, Merged, ObjectId, ReplayError, TreeChange,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

/// The hook a tree-changing rewrite runs on each new commit's tree: the tree with its generated
/// files written again, and their paths. `cli` implements it over `check` where a manifest is
/// found, so the history crate depends on `git` alone; with no manifest, the rewrite runs with
/// none, and any conflict stops it.
///
/// Every path is the repository's, from its top level, git's bytes with `/` between segments; an
/// implementation over a project that lies below the top level maps a path in and out.
pub trait TreeFixer {
    /// The tree of `commit`, a commit of the repository whose top level is `root`, with every
    /// generated file written again from the rest of the tree, as a commit of the project's
    /// branch would hold it, and the path of each file written. The rewrite writes each merged
    /// tree as a commit no ref reaches before it calls this, so the hook reads a commit as every
    /// reader of a revision does, and a conflict is resolved only where each of its paths is one
    /// this commit's regeneration writes, since a generated file is a function of the rest of its
    /// own tree.
    ///
    /// # Errors
    ///
    /// [`FixError::Refused`] where the tree cannot have its generated files written, such as a
    /// crate's changelog holding a line the parse cannot read, which the rewrite reports as a
    /// refusal of its plan, exit 1; [`FixError::Failed`] where git or the reading of the tree
    /// fails, which the rewrite reports as a run that could not answer, exit 2.
    fn regenerate(&self, root: &Path, commit: &ObjectId) -> Result<Regenerated, FixError>;
}

/// What [`TreeFixer::regenerate`] wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regenerated {
    /// The tree with every generated file written again.
    pub tree: ObjectId,
    /// The repository path of each generated file the tree holds.
    pub generated: Vec<Vec<u8>>,
}

/// Why [`TreeFixer::regenerate`] gave no tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixError {
    /// The tree cannot have its generated files written: the reason, naming the file.
    Refused(String),
    /// git, or the reading of the tree, failed: the reason.
    Failed(String),
}

/// What one tree-changing command asks of the replay: the commits of the range in their new order,
/// onto which commit, with which folds.
#[derive(Clone, Debug)]
pub(crate) struct Rewrite {
    /// The command's name, which names its backup refs.
    pub(crate) command: &'static str,
    /// The commit the first replayed commit takes as its parent: the range's merge base, or the
    /// new base of `move-commits --onto`.
    pub(crate) onto: ObjectId,
    /// Every commit of the range, in its new order, the fixups of each fold included.
    pub(crate) order: Vec<ObjectId>,
    /// The folds, each target taking its fixups and the message given.
    pub(crate) folds: Vec<Fold>,
    /// Whether the tree at HEAD stays as it is: every rewrite but the one onto a new base.
    pub(crate) keeps_head_tree: bool,
    /// The lines the command prints first, describing what it does.
    pub(crate) lines: Vec<String>,
    /// The refusals the command found in its arguments against the range, each naming its commit:
    /// a commit named that is not in the range, a fixup whose target it does not hold. With any,
    /// the replay is not run, since the order or the folds it would run are not the ones asked.
    pub(crate) refusals: Vec<String>,
}

/// What the loop found and wrote.
#[derive(Debug, Default)]
struct Outcome {
    /// Each refusal of the plan, naming its commit.
    refusals: Vec<String>,
    /// The new head, where the loop ran to its end.
    head: Option<ObjectId>,
    /// Each commit whose rewrite dropped its signature.
    signatures_dropped: Vec<ObjectId>,
    /// Each commit, or fold target, with the conflicted paths the regeneration resolved.
    resolved: Vec<(ObjectId, Vec<Vec<u8>>)>,
    /// Each commit, or fold target, with the paths of the generated files its regeneration wrote.
    generated: BTreeMap<ObjectId, Vec<Vec<u8>>>,
}

/// The commit the plan names for a step of `commit`: the target of the fold it belongs to, or
/// itself.
fn named_as<'a>(commit: &'a ObjectId, folds: &'a [Fold]) -> &'a ObjectId {
    folds
        .iter()
        .find(|f| f.target == *commit || f.fixups.contains(commit))
        .map_or(commit, |f| &f.target)
}

/// The paths, for a reader, one per line's end, `, ` between them.
fn printed(paths: &[Vec<u8>]) -> String {
    paths
        .iter()
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Which conflicted `paths` of a step stop the run: those `generated`, the paths the step's
/// regeneration wrote, does not hold. Empty where the regeneration resolves the conflict whole.
fn unresolved(paths: &[Vec<u8>], generated: &[Vec<u8>]) -> Vec<Vec<u8>> {
    paths
        .iter()
        .filter(|p| !generated.contains(p))
        .cloned()
        .collect()
}

/// Whether the commit `named`, a fold's target or a commit of its own, changed no file before the
/// rewrite, nor did any commit the fold gathers into it: such a commit stays empty, as it was,
/// where a commit with a change the rewrite empties is refused. `trees` holds the tree of each
/// commit of the range and of the merge base.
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

/// The refusal of a commit the rewrite empties.
fn empties(named: &ObjectId) -> String {
    format!(
        "commit {named}: the rewrite empties it, as its change is already in the commits before it"
    )
}

/// The refusal of a step whose change conflicts at `stopping`, which no regeneration resolves.
fn conflict_refusal(named: &ObjectId, stopping: &[Vec<u8>]) -> String {
    format!(
        "commit {named}: its change conflicts at {}, which no regeneration resolves: the rewrite \
         stops there; reorder by hand, or rebase",
        printed(stopping)
    )
}

/// The refusal of a dirty tree, naming each path `git status` lists, untracked files included,
/// read with the per-user excludes file pinned away; `None` where the tree is clean.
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

/// The untracked entries of `untracked`, as `git::untracked_entries` lists them, at which the
/// update to the new tip would write one of the paths `changed`: the entry is that path, a
/// directory that holds it, or a file where the path needs a directory. The clean tree leaves only
/// ignored entries there, which no commit holds, so the update would lose them, per
/// `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.
fn overwritten(changed: &[Vec<u8>], untracked: &[Vec<u8>]) -> Vec<Vec<u8>> {
    untracked
        .iter()
        .filter(|entry| {
            changed.iter().any(|path| {
                path == *entry
                    || (entry.ends_with(b"/") && path.starts_with(entry))
                    || (path.starts_with(entry) && path.get(entry.len()) == Some(&b'/'))
            })
        })
        .cloned()
        .collect()
}

/// Run the merge replay of `rewrite` over `range` in the repository whose top level is `top`,
/// with the hook `hook` where one is given: print the plan, verify the commits written against it and
/// refuse an untracked entry the update would overwrite, then, with `apply`, keep the old head,
/// move the branch and bring the working tree to the new tip.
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
    let noted = rewrite::notes(top)?;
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
    for (id, _) in &old {
        if let Some(refs) = noted.get(id) {
            outln!(
                "note: {id} carries a note in {}, which stays on the old commit",
                refs.join(", ")
            );
        }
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
    // The plan run verifies too, since it wrote the same commits `--apply` writes: an exit 0 of
    // the plan promises an `--apply` that moves the branch, per `design@history@report-before-apply`.
    let new = rewrite::commits(top, &rewrite.onto, &new_head)?;
    let problems = verify(top, rewrite, &old, &new, &outcome)?;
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
    // Read after the verification, since it needs the new tip; before any ref moves, so the plan
    // run refuses where `--apply` would.
    let changed = git::changed_paths(top, &range.head, &new_head)
        .map_err(|e| format!("cannot read the paths the new tip changes: {e}"))?;
    let untracked = git::untracked_entries(top)
        .map_err(|e| format!("cannot read the untracked entries of the working tree: {e}"))?;
    let lost = overwritten(&changed, &untracked);
    if !lost.is_empty() {
        outln!(
            "refused: the new tip tracks a path where the working tree holds an untracked entry, \
             ignored, that no commit holds, and the update to the new tip would overwrite it: {}; \
             move or remove each",
            printed(&lost)
        );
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
    if let backup::Moved::Done { backup } = &moved {
        if let Err(e) = git::update_worktree(top, &range.head, &new_head) {
            outln!(
                "not updated: the working tree and the index, from {} to {new_head}: {e}",
                range.head
            );
            outln!("backup: {backup}, which holds the old head {}", range.head);
            outln!("undo:   {}", backup::undo(&branch, &range.head, &new_head));
            return Ok(ExitCode::from(1));
        }
    }
    let applied = format!(
        "applied: {} commit(s) written; {}; messages and authors kept",
        new.len(),
        if rewrite.keeps_head_tree {
            "tree at HEAD unchanged"
        } else {
            "each commit's change carried onto the new base"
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

/// The loop of the merge replay over `old`, the range's commits with their objects: each step
/// merged, its conflict resolved by the hook where every conflicted path is generated, and refused
/// otherwise, the hook run on its tree, and its commit written; a closing step whose tree is its
/// parent's, for a commit that changed something, is a commit the rewrite empties, refused.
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
        Err(refused) => {
            outcome.refusals.push(refused.to_string());
            return Ok(outcome);
        }
    };
    let objects: BTreeMap<&ObjectId, &CommitObject> = old.iter().map(|(id, o)| (id, o)).collect();
    // The tree of each commit's old parent, so a commit that changed nothing, which the rewrite
    // keeps empty, is told from one the rewrite empties.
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
            Merged::Conflicted { paths, .. } => paths,
            Merged::Clean(_) => &[],
        };
        if let Some(hook) = hook {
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
                    outcome
                        .generated
                        .insert(named.clone(), regenerated.generated);
                    regenerated.tree
                }
                Err(FixError::Refused(reason)) => {
                    // The commit the reason names is the one written for the hook, which no ref
                    // reaches, so the line says which commit of the range it stands for.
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

/// What differs between what the replay wrote, `new`, the commits of `onto..<new head>`, and what
/// it planned from `old`, the range's commits, each checked byte for byte, per `design@history@a-replay-is-verified-before-the-move`:
/// the tree at HEAD, where the rewrite keeps it; the count of commits; each commit's `author`,
/// `committer` and `encoding` headers, and its message, the fold's for a target; and, for each
/// commit that is no fold target and met no conflict, the patch-id of its change over the paths
/// other than the generated files its regeneration wrote. Empty where the replay kept everything it must.
///
/// # Errors
///
/// git fails to read a tree or a commit, with git's reason.
fn verify(
    top: &Path,
    rewrite: &Rewrite,
    old: &[(ObjectId, CommitObject)],
    new: &[(ObjectId, CommitObject)],
    outcome: &Outcome,
) -> Result<Vec<String>, String> {
    // The order is checked against the range, not against itself, so an order that drops or
    // repeats a commit cannot certify the result it planned.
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
    let planned: Vec<&ObjectId> = rewrite
        .order
        .iter()
        .filter(|c| !fixups.contains(c))
        .collect();
    if planned.len() != new.len() {
        return Ok(vec![format!(
            "the result holds {} commit(s) where the plan writes {}",
            new.len(),
            planned.len()
        )]);
    }
    let mut problems = Vec::new();
    let objects: BTreeMap<&ObjectId, &CommitObject> = old.iter().map(|(id, o)| (id, o)).collect();
    if rewrite.keeps_head_tree {
        let (Some((_, was)), Some((_, now))) = (old.last(), new.last()) else {
            return Ok(problems);
        };
        if was.tree() != now.tree() {
            problems.push("the tree at HEAD changed".to_string());
        }
    }
    let resolved: BTreeSet<&ObjectId> = outcome.resolved.iter().map(|(id, _)| id).collect();
    let tree_of = |id: &ObjectId| -> Result<ObjectId, String> {
        git::read_commit_object(top, id)
            .map(|o| o.tree())
            .map_err(|e| format!("cannot read commit {id}: {e}"))
    };
    for (old_id, (new_id, now)) in planned.into_iter().zip(new) {
        let was = objects[old_id];
        for header in ["author", "committer", "encoding"] {
            if was.header(header) != now.header(header) {
                problems.push(format!(
                    "{old_id} -> {new_id}: its `{header}` header changed"
                ));
            }
        }
        let fold = rewrite.folds.iter().find(|f| f.target == *old_id);
        let wanted = fold.map_or(was.message(), |f| f.message.as_slice());
        if now.message() != wanted {
            problems.push(format!(
                "{old_id} -> {new_id}: its message is not the one planned"
            ));
        }
        if fold.is_some() || resolved.contains(old_id) {
            continue;
        }
        let old_parent = tree_of(&was.parents()[0])?;
        let new_parent = tree_of(&now.parents()[0])?;
        let generated = outcome.generated.get(old_id).map_or(&[][..], Vec::as_slice);
        let before = change_id(top, &old_parent, &was.tree(), generated)?;
        let after = change_id(top, &new_parent, &now.tree(), generated)?;
        if before != after {
            problems.push(format!(
                "{old_id} -> {new_id}: its change is not the one it made, by its patch-id"
            ));
        }
    }
    Ok(problems)
}

/// The patch-id of the change from the tree `from` to the tree `to`, the paths of `generated`, the
/// generated files the new commit's regeneration wrote, left out of both, since the regeneration
/// changes them by design; `None` for no change.
fn change_id(
    top: &Path,
    from: &ObjectId,
    to: &ObjectId,
    generated: &[Vec<u8>],
) -> Result<Option<String>, String> {
    let failed = |e: std::io::Error| format!("cannot read the change from {from} to {to}: {e}");
    let left_out: Vec<TreeChange> = if generated.is_empty() {
        Vec::new()
    } else {
        git::changed_paths(top, from, to)
            .map_err(failed)?
            .into_iter()
            .filter(|p| generated.contains(p))
            .map(|path| TreeChange::Remove { path })
            .collect()
    };
    if left_out.is_empty() {
        return git::patch_id(top, from, to).map_err(failed);
    }
    let from = git::write_tree(top, Some(from), &left_out).map_err(failed)?;
    let to = git::write_tree(top, Some(to), &left_out).map_err(failed)?;
    git::patch_id(top, &from, &to).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of commits with their objects.
    type Commits = Vec<(ObjectId, CommitObject)>;

    /// The claim (C11, `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`): an untracked
    /// entry is overwritten where a changed path is that entry, lies under that directory, or
    /// needs that file to be a directory; an entry that only shares a prefix of its name with a
    /// path is not. Mutations checked, in `overwritten`: `path == *entry` made `false`;
    /// `entry.ends_with(b"/") && path.starts_with(entry)` made `false`;
    /// `path.get(entry.len()) == Some(&b'/')` made `true`.
    #[test]
    fn an_untracked_entry_at_a_path_the_update_writes_is_overwritten() {
        let v = |items: &[&str]| -> Vec<Vec<u8>> {
            items.iter().map(|s| s.as_bytes().to_vec()).collect()
        };
        let untracked = v(&["local.md", "target/", "notes", "loc"]);
        assert_eq!(overwritten(&v(&["local.md"]), &untracked), v(&["local.md"]));
        assert_eq!(
            overwritten(&v(&["target/x/y.rs"]), &untracked),
            v(&["target/"])
        );
        assert_eq!(overwritten(&v(&["notes/a.md"]), &untracked), v(&["notes"]));
        assert!(overwritten(&v(&["local.md.bak", "targets", "notes.md"]), &untracked).is_empty());
    }

    /// A repository with `base`, then on `main` two commits by `fixture`, and on `other` the same
    /// two changes, the second by another author and the first making another change; each list
    /// read back with its objects.
    fn histories() -> (tempfile::TempDir, ObjectId, Commits, Commits) {
        let dir = tempfile::TempDir::with_prefix("klarch-history-verify-").expect("a directory");
        let top = dir.path();
        git::init_repository(top).expect("a repository");
        let run = |args: &[&str]| {
            git::git(top).args(args).output().expect("git runs");
        };
        run(&["config", "user.name", "fixture"]);
        run(&["config", "user.email", "fixture@example.invalid"]);
        run(&["config", "commit.gpgsign", "false"]);
        let commit = |path: &str, text: &str, message: &str, author: &str| {
            std::fs::write(top.join(path), text).expect("a file");
            run(&["add", "-A"]);
            run(&[
                "-c",
                &format!("user.name={author}"),
                "commit",
                "-q",
                "-m",
                message,
            ]);
        };
        commit("a.md", "a\n", "base", "fixture");
        let base = rewrite::resolve(top, "HEAD").expect("base");
        run(&["branch", "other"]);
        commit("b.md", "b\n", "one", "fixture");
        commit("c.md", "c\n", "two", "fixture");
        let main = rewrite::resolve(top, "HEAD").expect("main");
        run(&["checkout", "-q", "other"]);
        commit("b.md", "B\n", "one", "fixture");
        commit("c.md", "c\n", "two", "another");
        let other = rewrite::resolve(top, "HEAD").expect("other");
        let old = rewrite::commits(top, &base, &main).expect("old");
        let new = rewrite::commits(top, &base, &other).expect("new");
        (dir, base, old, new)
    }

    /// The claim (C17): the verification before the move names each departure from the plan: a
    /// commit whose author, committer, encoding or message changed, one whose change is not its own
    /// by its patch-id, and a count of commits other than planned; it names none for the history
    /// the plan wrote. Mutations checked, in `verify`: `for header in ["author", "committer",
    /// "encoding"]` made `for header in ["encoding"]`, made `["author", "encoding"]` and made
    /// `["author", "committer"]`; `if now.message() != wanted {` made `if false {`;
    /// `if before != after {` made `if false {`; each caught.
    #[test]
    fn the_verification_names_each_departure_from_the_plan() {
        let (dir, base, old, new) = histories();
        let top = dir.path();
        let rewrite = Rewrite {
            command: "move-commits",
            onto: base,
            order: old.iter().map(|(id, _)| id.clone()).collect(),
            folds: Vec::new(),
            keeps_head_tree: false,
            lines: Vec::new(),
            refusals: Vec::new(),
        };
        let outcome = Outcome::default();
        assert!(verify(top, &rewrite, &old, &old, &outcome)
            .expect("verified")
            .is_empty());
        let problems = verify(top, &rewrite, &old, &new, &outcome).expect("verified");
        let text = problems.join("\n");
        assert!(text.contains("`author` header changed"), "{text}");
        assert!(text.contains("by its patch-id"), "{text}");
        let fewer = verify(top, &rewrite, &old, &new[..1], &outcome).expect("verified");
        assert!(
            fewer[0].contains("holds 1 commit(s) where the plan writes 2"),
            "{fewer:?}"
        );
        let dropped = Rewrite {
            order: vec![old[0].0.clone()],
            ..rewrite.clone()
        };
        let lost = verify(top, &dropped, &old, &old[..1], &outcome).expect("verified");
        assert!(
            lost[0].contains("does not hold each commit of the range exactly once"),
            "{lost:?}"
        );
        // The first commit's object, its committer, its encoding or its message changed alone.
        let raw = String::from_utf8(old[0].1.raw().to_vec()).expect("UTF-8");
        for (changed, wanted) in [
            (
                raw.replacen("committer fixture", "committer another", 1),
                "`committer` header changed",
            ),
            (
                raw.replacen("\n\n", "\nencoding ISO-8859-1\n\n", 1),
                "`encoding` header changed",
            ),
            (format!("{raw}more\n"), "its message is not the one planned"),
        ] {
            let object = CommitObject::parse(changed.into_bytes()).expect("a commit");
            let mut departed = old.clone();
            departed[0].1 = object;
            let problems = verify(top, &rewrite, &old, &departed, &outcome).expect("verified");
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].contains(wanted), "{problems:?}");
        }
    }
}
