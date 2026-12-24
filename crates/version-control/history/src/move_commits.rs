//! `move-commits`: named commits of the range moved after a destination, or, with `--onto`, every
//! commit of the range moved onto a new base, the rebase onto a moved main, both by the merge
//! replay of `crate::replay`.
//!
//! The order is chosen here, by [`order`], a pure function over the range; the replay, its checks
//! and the move are the replay module's, which every tree-changing rewrite shares.

use crate::output::outln;
use crate::range::{self, Range};
use crate::replay::{self, Rewrite, TreeFixer};
use crate::rewrite;
use knowledge_architect_git::{CommitObject, ObjectId};
use std::path::Path;
use std::process::ExitCode;

/// Where `move-commits` moves its commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// `--after <rev>`: the commits named are placed right after this commit, a commit of the range
    /// not named, or the range's merge base, which puts them first.
    After(String),
    /// `--onto <rev>`: every commit of the range is replayed onto this commit, in its order; no
    /// commit is named.
    Onto(String),
}

/// The arguments of `move-commits`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveCommitsArgs {
    /// The commits named, as revisions; at least one with [`Destination::After`], none with
    /// [`Destination::Onto`], or the arguments are refused, exit 2, before git runs.
    pub commits: Vec<String>,
    /// Where they move.
    pub destination: Destination,
    /// The base, `--base`, a revision, over the manifest's `[project] base`; `None` where the
    /// caller gave none.
    pub base: Option<String>,
    /// Whether to write, `--apply`; the plan alone otherwise.
    pub apply: bool,
}

/// The new order of `range`, the commits of the range oldest first, with `moved`, commits of it,
/// placed right after `after`, a commit of it or `base`, the range's merge base, which puts them
/// first; the moved commits keep their order in the range. `Err` names a refusal of the plan: a
/// commit named that is not in the range, a destination that is neither in the range nor its base,
/// and a destination among the commits named.
fn order(
    range: &[ObjectId],
    base: &ObjectId,
    moved: &[ObjectId],
    after: &ObjectId,
) -> Result<Vec<ObjectId>, Vec<String>> {
    let mut refusals = Vec::new();
    for commit in moved {
        if !range.contains(commit) {
            refusals.push(format!("commit {commit} is not in the range"));
        }
    }
    if moved.contains(after) {
        refusals.push(format!(
            "the destination {after} is one of the commits named: name a commit the move leaves \
             in place"
        ));
    } else if after != base && !range.contains(after) {
        refusals.push(format!(
            "the destination {after} is neither a commit of the range nor its base"
        ));
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    let block: Vec<ObjectId> = range
        .iter()
        .filter(|c| moved.contains(c))
        .cloned()
        .collect();
    let mut order: Vec<ObjectId> = range
        .iter()
        .filter(|c| !moved.contains(c))
        .cloned()
        .collect();
    let at = if after == base {
        0
    } else {
        order.iter().position(|c| c == after).expect("kept") + 1
    };
    order.splice(at..at, block);
    Ok(order)
}

/// The lines of a plan listing `order`, the commits in their new order, each `moved` one marked.
fn listed(order: &[ObjectId], old: &[(ObjectId, CommitObject)], moved: &[ObjectId]) -> Vec<String> {
    order
        .iter()
        .map(|id| {
            let subject = old
                .iter()
                .find(|(c, _)| c == id)
                .map(|(_, o)| rewrite::subject(o.message()))
                .unwrap_or_default();
            if moved.contains(id) {
                format!("→ {id} {subject}    (moved here)")
            } else {
                format!("  {id} {subject}")
            }
        })
        .collect()
}

/// Run `move-commits` in the repository whose top level is `top`, `configured` the manifest's
/// `[project] base`, with the hook `hook` where one is given.
pub(crate) fn move_commits(
    top: &Path,
    args: &MoveCommitsArgs,
    configured: Option<&str>,
    hook: Option<&dyn TreeFixer>,
) -> Result<ExitCode, String> {
    match (&args.destination, args.commits.is_empty()) {
        (Destination::After(_), true) => {
            return Err(
                "no commit named: `move-commits --after` takes at least one commit to move; \
                 nothing was written"
                    .to_string(),
            );
        }
        (Destination::Onto(_), false) => {
            return Err(
                "`move-commits --onto` moves every commit of the range and takes no commit \
                 named; nothing was written"
                    .to_string(),
            );
        }
        _ => {}
    }
    let base = range::base(args.base.as_deref(), configured)?;
    let range = range::range(top, base)?;
    let mut moved: Vec<ObjectId> = Vec::with_capacity(args.commits.len());
    for revision in &args.commits {
        let id = rewrite::resolve(top, revision)?;
        if moved.contains(&id) {
            return Err(format!(
                "commit {id} is named twice, the second time as `{revision}`: name each commit once"
            ));
        }
        moved.push(id);
    }
    let base_line = range::base_line(top, &range)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let ids: Vec<ObjectId> = old.iter().map(|(id, _)| id.clone()).collect();
    let rewrite = match &args.destination {
        Destination::After(after) => after_rewrite(top, &range, &old, &ids, &moved, after)?,
        Destination::Onto(onto) => onto_rewrite(top, &ids, onto)?,
    };
    // `--apply` would change nothing either, so the state of the working tree does not matter, per
    // `design@cli@exit-code-ladder`. Two cases only look as if nothing had to move, and go on to be
    // refused. During a rebase HEAD is detached on commits already in place while the branch is not.
    // In a range with a merge, neighbours in Git's list need not follow each other.
    let (branch, head_ref) = rewrite::head(top)?;
    let on_a_branch = rewrite::head_refusal(branch.as_deref(), head_ref.as_deref()).is_none();
    let linear = old.iter().all(|(_, c)| c.parents().len() == 1);
    let in_place = rewrite.onto == range.merge_base && rewrite.order == ids;
    if rewrite.refusals.is_empty() && in_place && on_a_branch && linear {
        outln!("{base_line}");
        outln!("range: {}..{}", range.merge_base, range.head);
        outln!("nothing to move: the commits are already in place");
        return Ok(ExitCode::SUCCESS);
    }
    replay::run(top, &range, &base_line, &rewrite, args.apply, hook)
}

/// The rewrite of `--after`: the range replayed onto its merge base in the order [`order`] gives.
fn after_rewrite(
    top: &Path,
    range: &Range,
    old: &[(ObjectId, CommitObject)],
    ids: &[ObjectId],
    moved: &[ObjectId],
    after: &str,
) -> Result<Rewrite, String> {
    let destination = rewrite::resolve(top, after)?;
    let (new, refusals) = match order(ids, &range.merge_base, moved, &destination) {
        Ok(new) => (new, Vec::new()),
        Err(refusals) => (ids.to_vec(), refusals),
    };
    let first = ids.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let mut lines = vec![format!(
        "plan: move {} commit(s) after {destination}, rewrite {}",
        moved.len(),
        ids.len() - first
    )];
    lines.extend(listed(&new, old, moved));
    Ok(Rewrite {
        command: "move-commits",
        onto: range.merge_base.clone(),
        order: new,
        folds: Vec::new(),
        keeps_head_tree: true,
        lines,
        refusals,
    })
}

/// The rewrite of `--onto`: every commit of the range replayed onto the commit `onto` names, in
/// its order.
fn onto_rewrite(top: &Path, ids: &[ObjectId], onto: &str) -> Result<Rewrite, String> {
    let new_base = rewrite::resolve(top, onto)?;
    Ok(Rewrite {
        command: "move-commits",
        onto: new_base.clone(),
        order: ids.to_vec(),
        folds: Vec::new(),
        keeps_head_tree: false,
        lines: vec![format!(
            "plan: move the range's {} commit(s) onto {new_base} (`{onto}`)",
            ids.len()
        )],
        refusals: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> ObjectId {
        ObjectId::from_hex(&format!("{n:040x}")).expect("an id")
    }

    /// The claim: the commits named move, in their range order, right after the destination, or
    /// first after the base; each refusal of the plan is named: a commit out of the range, a
    /// destination named or out of the range. Commits already in place keep the range's order. Mutation
    /// checked, in `order`: `order.iter().position(|c| c == after).expect("kept") + 1` made
    /// `order.iter().position(|c| c == after).expect("kept")`, which places the block before the
    /// destination; caught.
    #[test]
    fn the_commits_named_move_after_the_destination_in_their_range_order() {
        let (base, a, b, c, d) = (id(9), id(1), id(2), id(3), id(4));
        let range = [a.clone(), b.clone(), c.clone(), d.clone()];
        assert_eq!(
            order(&range, &base, &[d.clone(), b.clone()], &a),
            Ok(vec![a.clone(), b.clone(), d.clone(), c.clone()])
        );
        assert_eq!(
            order(&range, &base, std::slice::from_ref(&c), &base),
            Ok(vec![c.clone(), a.clone(), b.clone(), d.clone()])
        );
        let refused = |r: Result<Vec<ObjectId>, Vec<String>>| r.expect_err("refused").join("; ");
        assert!(refused(order(&range, &base, &[id(7)], &a)).contains("not in the range"));
        assert!(refused(order(&range, &base, std::slice::from_ref(&b), &b))
            .contains("one of the commits"));
        assert!(
            refused(order(&range, &base, std::slice::from_ref(&b), &id(8))).contains("neither")
        );
        assert_eq!(
            order(&range, &base, std::slice::from_ref(&b), &a),
            Ok(range.to_vec()),
            "already in place"
        );
    }
}
