//! `prune`: the free slots and the take directories unused for a number of days removed.
//!
//! A slot is removed through `git worktree remove` without `--force`, so git itself refuses a slot
//! that holds a change, an untracked file no ignore rule covers, or a lock taken between the
//! judgement and the removal. Before it, a slot whose tracked files differ from its HEAD, whose
//! git directory holds a mutation record, or that holds a commit no ref reaches past its last
//! take's commit, is skipped, as `take` skips
//! it, so no only copy of a pre-image or of a commit is deleted. A take directory can hold a report's only copy, so the take's record, not
//! the directory's modification time, gives its age, and a take that holds a lease keeps it, per
//! `design@worktree-pool@slot-pruning`.

use crate::output::outln;
use crate::pool::Pool;
use crate::time::now;
use crate::unrecorded::unrecorded_work;
use knowledge_architect_git::{prune_worktrees, remove_worktree};
use std::process::ExitCode;

/// What `worktree prune` removes.
#[derive(Clone, Debug)]
pub struct PruneArgs {
    /// The days a free slot or a take directory has gone unused before it is removed; no default,
    /// since a take directory can hold a report's only copy, so the owner, or a session on the
    /// owner's word, states the age.
    pub unused_for_days: u64,
}

/// What a prune did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pruned {
    pub(crate) slots: Vec<u32>,
    pub(crate) skipped: Vec<(u32, String)>,
    pub(crate) takes: Vec<String>,
}

/// Remove each free slot whose last use is older than `unused_for_days`, then git's records of
/// removed worktrees, and each take directory and take record as old whose take holds no lease;
/// print one line per removal and per slot skipped. A slot's last use is the later of its last take
/// and its last release; a take directory's age counts from the end of its take's last lease.
///
/// It never removes a leased slot, nor a take directory whose take holds a lease. It skips, and
/// prints, a free slot whose index hides entries, whose tracked files differ from HEAD, whose git directory holds a
/// mutation record of `cargo x mutate`, that holds a commit no ref reaches past the commit its
/// last take detached it at, that git refuses to remove without `--force`, such as one
/// holding an untracked file no ignore rule covers, or that holds no slot state; it keeps a take
/// directory with no record. Deleting a take directory cannot be undone, and it can hold a report's
/// only copy.
///
/// Exit 0 where nothing was skipped; exit 1 where a slot was skipped, past its age or holding no
/// slot state, and needs a hand.
///
/// # Errors
///
/// An `Err`, the command could not run, where `root` lies in no repository, `GIT_INDEX_FILE` is
/// set, a directory of the pool or a lease cannot be read, a slot state, a take directory or a take
/// record cannot be removed, or `git worktree prune` fails. Every one but the first two can come
/// after slots or take directories were already removed, which stay removed.
pub fn prune(root: &std::path::Path, args: &PruneArgs) -> Result<ExitCode, String> {
    let pruned = prune_pool(root, args.unused_for_days, now())?;
    let (lines, code) = report(&pruned, args.unused_for_days);
    for line in lines {
        outln!("{line}");
    }
    Ok(ExitCode::from(code))
}

/// What `prune` prints of `pruned`, a prune for `days`, and its exit code: 1 where a slot was
/// skipped, 0 otherwise.
fn report(pruned: &Pruned, days: u64) -> (Vec<String>, u8) {
    let mut lines: Vec<String> = pruned
        .slots
        .iter()
        .map(|n| format!("removed slot {n}"))
        .collect();
    lines.extend(
        pruned
            .skipped
            .iter()
            .map(|(n, why)| format!("skipped slot {n}: {why}")),
    );
    lines.extend(
        pruned
            .takes
            .iter()
            .map(|take| format!("removed take {take}")),
    );
    if lines.is_empty() {
        lines.push(format!("nothing was unused for {days} days or more"));
    }
    (lines, u8::from(!pruned.skipped.is_empty()))
}

/// The prune itself, at `now`.
pub(crate) fn prune_pool(root: &std::path::Path, days: u64, now: u64) -> Result<Pruned, String> {
    let pool = Pool::open(root)?;
    let cutoff = now.saturating_sub(days.saturating_mul(86_400));
    pool.require_untracked()?;
    let takes = pool.takes()?;
    let mut pruned = Pruned::default();
    for n in pool.slots()? {
        if pool.lease(n)?.is_some() {
            continue;
        }
        let Some(state) = pool.state(n) else {
            pruned.skipped.push((
                n,
                "it holds no slot state, so its last use is unknown".to_string(),
            ));
            continue;
        };
        if state.last_use() > cutoff {
            continue;
        }
        let path = pool.slot_path(n);
        if let Some(why) = unrecorded_work(&pool, n) {
            pruned.skipped.push((n, why));
            continue;
        }
        if let Err(e) = remove_worktree(&pool.root, &path) {
            pruned
                .skipped
                .push((n, format!("git refuses to remove it: {e}")));
            continue;
        }
        pool.remove_state(n)?;
        pruned.slots.push(n);
    }
    if !pruned.slots.is_empty() {
        prune_worktrees(&pool.root)
            .map_err(|e| format!("cannot prune git's worktree records: {e}"))?;
    }
    for take in takes {
        let Some(record) = pool.take_record(&take) else {
            continue;
        };
        if record.last_use() > cutoff || pool.take_holds_a_lease(&take)? {
            continue;
        }
        let scratch = pool.scratch_of(&take);
        if scratch.exists() {
            std::fs::remove_dir_all(&scratch)
                .map_err(|e| format!("cannot remove {}: {e}", scratch.display()))?;
        }
        pool.remove_take_record(&take)?;
        pruned.takes.push(take);
    }
    Ok(pruned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release::{release_leases, ReleaseArgs};
    use crate::test_support::*;

    const DAY: u64 = 86_400;

    fn release(repo: &Repo, take: &str, now: u64) {
        release_leases(
            &repo.root(),
            &ReleaseArgs::Take {
                take: take.to_string(),
                slots: Vec::new(),
            },
            now,
        )
        .expect("released");
    }

    /// The claim: `prune` removes a free slot past its age, and git's record of it, and keeps a
    /// free slot used more recently, its last use its release, and a leased slot however old.
    /// Its state is removed with it. Mutations checked, in `prune_pool`: `pool.remove_state(n)?;`
    /// removed, which leaves the removed slot's state to a later slot of its number; caught. The
    /// lease's test made `if false {`, so the leased slot
    /// reaches `git worktree remove`, which refuses it as locked, and it is reported as skipped
    /// rather than passed over; caught. `if state.last_use() > cutoff {` made
    /// `if state.taken > cutoff {`, which ages a slot from its last take alone; caught.
    #[test]
    fn prune_removes_a_free_slot_past_its_age_and_keeps_a_leased_one() {
        let repo = Repo::new("prune-slots");
        let old = repo.take(&["a"], NOW).expect("a take");
        let leased = repo.take(&["b"], NOW).expect("a take");
        let recent = repo.take(&["c"], NOW).expect("a take");
        release(&repo, &old.take, NOW);
        // Its release is its last use.
        release(&repo, &recent.take, NOW + 9 * DAY);
        let pruned = prune_pool(&repo.root(), 7, NOW + 10 * DAY).expect("pruned");
        assert_eq!(pruned.slots, vec![old.slots[0].slot]);
        assert!(pruned.skipped.is_empty(), "{:?}", pruned.skipped);
        assert!(!old.slots[0].path.exists());
        let pool = crate::pool::Pool::open(&repo.root()).expect("the pool");
        assert!(
            pool.state(old.slots[0].slot).is_none(),
            "its state is removed"
        );
        assert!(leased.slots[0].path.join(".git").is_file());
        assert!(recent.slots[0].path.join(".git").is_file());
        let worktrees = git(&repo.root())
            .args(["worktree", "list", "--porcelain"])
            .output()
            .expect("the worktrees");
        let worktrees = String::from_utf8_lossy(&worktrees);
        assert!(
            !worktrees.contains(&format!("worktrees/slots/{}\n", old.slots[0].slot)),
            "{worktrees}"
        );
    }

    /// The claim: `prune` removes a take directory past its age whose take holds no lease, its
    /// reports with it, and never one whose take holds a lease, however old. Mutation checked, in
    /// `prune_pool`: `|| pool.take_holds_a_lease(&take)?` removed; caught.
    #[test]
    fn prune_never_removes_a_take_directory_whose_take_holds_a_lease() {
        let repo = Repo::new("prune-takes");
        let done = repo.take(&["a"], NOW).expect("a take");
        let live = repo.take(&["b"], NOW).expect("a take");
        std::fs::write(live.slots[0].scratch.join("report.md"), "a report\n").expect("a report");
        release(&repo, &done.take, NOW);
        let pruned = prune_pool(&repo.root(), 7, NOW + 30 * DAY).expect("pruned");
        assert_eq!(pruned.takes, vec![done.take.clone()]);
        assert!(!done.slots[0].scratch.exists());
        assert!(live.slots[0].scratch.join("report.md").is_file());
    }

    /// The claim: a take directory's age counts from the end of its take's last lease, not from the
    /// take's start: a take released a day ago keeps its directory under a 7-day age, however long
    /// ago it began. Mutation checked, in `prune_pool`: `if record.last_use() > cutoff` made
    /// `if record.time > cutoff`; caught.
    #[test]
    fn a_take_directory_is_aged_from_the_end_of_its_last_lease() {
        let repo = Repo::new("prune-long-take");
        let long = repo.take(&["a"], NOW).expect("a take");
        release(&repo, &long.take, NOW + 20 * DAY);
        let pruned = prune_pool(&repo.root(), 7, NOW + 21 * DAY).expect("pruned");
        assert!(pruned.takes.is_empty(), "{:?}", pruned.takes);
        assert!(long.slots[0].scratch.is_dir());
    }

    /// The claim: `prune` skips, and reports, a free slot that holds no slot state, whose last use
    /// is unknown, such as one whose state was deleted by hand, and keeps it. Mutation checked, in
    /// `prune_pool`: the `pruned.skipped.push(...)` of the slot with no state removed, which passes
    /// over it in silence; caught.
    #[test]
    fn prune_skips_a_slot_with_no_state() {
        let repo = Repo::new("prune-stateless");
        let taken = repo.take(&["a"], NOW).expect("a take");
        release(&repo, &taken.take, NOW);
        std::fs::remove_file(repo.pool_dir().join("slots").join("1")).expect("the state deleted");
        let pruned = prune_pool(&repo.root(), 1, NOW + 10 * DAY).expect("pruned");
        assert_eq!(pruned.skipped.len(), 1, "{:?}", pruned.skipped);
        assert!(pruned.skipped[0].1.contains("no slot state"));
        assert!(taken.slots[0].path.join(".git").is_file());
    }

    /// The claim: `prune` skips, and reports, a free slot past its age whose tracked files differ
    /// from its HEAD, whose git directory holds a mutation record, or that holds a commit no ref
    /// reaches past its last take's commit, and keeps all three. The judgement is `unrecorded_work` of
    /// `path@worktree-pool@src/unrecorded.rs`, which `take` calls too. Mutations checked, in
    /// `prune_pool`: `if let Some(why) = unrecorded_work(&pool, n) {` made
    /// `if let Some(why) = None::<String> {`; caught. In `unrecorded_work`: `Ok(None) => None,`
    /// made `Ok(_) => None,`; caught, `git worktree remove` deleting the slot of the commit.
    #[test]
    fn prune_skips_a_slot_with_tracked_changes_a_mutation_record_or_an_unreached_commit() {
        let repo = Repo::new("prune-skips");
        let taken = repo.take(&["a", "b", "c"], NOW).expect("a take");
        release(&repo, &taken.take, NOW);
        std::fs::write(taken.slots[0].path.join("README.md"), "a change\n").expect("a change");
        let record = mutation_record(&taken.slots[1].path);
        let made = commit_in(&taken.slots[2].path, "an agent's commit");
        let pruned = prune_pool(&repo.root(), 1, NOW + 10 * DAY).expect("pruned");
        assert!(pruned.slots.is_empty(), "{:?}", pruned.slots);
        let reasons: Vec<&str> = pruned.skipped.iter().map(|(_, w)| w.as_str()).collect();
        assert_eq!(pruned.skipped.len(), 3, "{reasons:?}");
        assert!(
            reasons[0].starts_with("its tracked files differ"),
            "{reasons:?}"
        );
        assert!(
            reasons[1].starts_with("its git directory holds the record"),
            "{reasons:?}"
        );
        assert!(reasons[2].starts_with("it holds"), "{reasons:?}");
        assert!(record.join("pre-image").is_file());
        assert!(taken.slots[0].path.join("README.md").is_file());
        assert_eq!(
            knowledge_architect_git::commit_of(&taken.slots[2].path, "HEAD").expect("HEAD"),
            made
        );
    }

    /// The claim: a free slot past its age that holds an untracked file no ignore rule covers is
    /// skipped and reported, the file kept, since `git worktree remove` without `--force` refuses
    /// it.
    #[test]
    fn prune_skips_a_slot_holding_an_untracked_unignored_file() {
        let repo = Repo::new("prune-untracked");
        let taken = repo.take(&["a"], NOW).expect("a take");
        release(&repo, &taken.take, NOW);
        write(&taken.slots[0].path, "notes.txt", "kept\n");
        let pruned = prune_pool(&repo.root(), 1, NOW + 10 * DAY).expect("pruned");
        assert_eq!(pruned.skipped.len(), 1, "{:?}", pruned.skipped);
        assert!(pruned.skipped[0].1.starts_with("git refuses to remove it"));
        assert!(taken.slots[0].path.join("notes.txt").is_file());
    }

    /// The claim: `prune` prints one line per slot removed, per slot skipped with why, and per
    /// take removed, or one line saying nothing was unused, and exits 1 exactly where a slot was
    /// skipped. Mutations checked, in `report`: `u8::from(!pruned.skipped.is_empty())` made
    /// `u8::from(pruned.skipped.is_empty())`; caught. `if lines.is_empty() {` made `if true {`;
    /// caught.
    #[test]
    fn the_report_of_prune_exits_1_where_a_slot_was_skipped() {
        let nothing = Pruned::default();
        assert_eq!(
            report(&nothing, 14),
            (
                vec!["nothing was unused for 14 days or more".to_string()],
                0
            )
        );
        let removed = Pruned {
            slots: vec![2],
            skipped: Vec::new(),
            takes: vec!["t1".to_string()],
        };
        assert_eq!(
            report(&removed, 14),
            (
                vec!["removed slot 2".to_string(), "removed take t1".to_string()],
                0
            )
        );
        let skipped = Pruned {
            slots: Vec::new(),
            skipped: vec![(3, "a reason".to_string())],
            takes: Vec::new(),
        };
        assert_eq!(
            report(&skipped, 14),
            (vec!["skipped slot 3: a reason".to_string()], 1)
        );
    }

    use knowledge_architect_git::git;
}
