//! `prune`: the free slots and the take directories unused for a number of days removed.
//!
//! One force flag discards experiments while respecting a racing Git lock.
//! Scratch can hold a report's only copy, so the take record, independent of
//! the directory's modification time, gives its age, and a take that holds a lease keeps it, per
//! `design@worktree-pool@slot-pruning`.

use crate::output::outln;
use crate::pool::Pool;
use crate::time::now;
use crate::unrecorded::verify_slot;
use knowledge_architect_git::remove_slot;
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

/// Remove each free slot whose last use is older than `unused_for_days`, and each take directory and take record as old whose take holds no lease;
/// print one line per removal and per slot skipped. A slot's last use is the later of its last take
/// and its last release; a take directory's age counts from the end of its take's last lease.
///
/// It never removes a leased slot, nor a take directory whose take holds a lease. It skips
/// unverifiable slots and keeps a take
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
/// record cannot be removed. Every one but the first two can come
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
    let slots = pool.slots()?;
    for (n, why) in slots.unusable {
        // One that someone still holds is theirs to repair.
        if !matches!(pool.lease(n), Ok(Some(_))) {
            pruned.skipped.push((n, why));
        }
    }
    for n in slots.usable {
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
        if let Err(why) = verify_slot(&pool, n) {
            pruned.skipped.push((n, why));
            continue;
        }
        if let Err(e) = remove_slot(&pool.root, &path) {
            // Git forgets a worktree before it deletes the files, so a file it cannot delete
            // leaves a directory that no verb lists any more.
            let forgotten = !path.join(".git").exists();
            let next = if forgotten {
                let shown = path.display();
                format!(". Git no longer lists it. Delete what is left in {shown} yourself")
            } else {
                String::new()
            };
            pruned
                .skipped
                .push((n, format!("git could not remove it: {e}{next}")));
            continue;
        }
        pool.remove_state(n)?;
        pruned.slots.push(n);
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

    #[test]
    fn prune_discards_released_experiments_and_cache() {
        let repo = Repo::new("prune-experiments");
        let taken = repo.take(&["a"], NOW).unwrap();
        let slot = &taken.slots[0].path;
        commit_in(slot, "an experiment");
        write(slot, "README.md", "edited");
        write(slot, "target/build", "warm");
        write(slot, "notes", "untracked");
        let record = mutation_record(slot);
        release(&repo, &taken.take, NOW);
        let pruned = prune_pool(&repo.root(), 1, NOW + 10 * DAY).unwrap();
        assert_eq!(pruned.slots, [1]);
        assert!(!slot.exists());
        assert!(!record.exists());
    }

    #[test]
    fn a_lock_after_verification_still_defeats_removal() {
        let repo = Repo::new("late-lock");
        let taken = repo.take(&["a"], NOW).unwrap();
        let slot = &taken.slots[0].path;
        release(&repo, &taken.take, NOW);
        verify_slot(&Pool::open(&repo.root()).unwrap(), 1).unwrap();
        assert!(knowledge_architect_git::lock_worktree(slot, "another user").unwrap());
        assert!(remove_slot(&repo.root(), slot).is_err());
        assert!(slot.join("README.md").is_file());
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
