//! `prune`: the free slots and the take directories unused for a number of days removed.
//!
//! One force flag discards experiments while respecting a racing Git lock.
//! Scratch can hold a report's only copy, so the take record, independent of
//! the directory's modification time, gives its age, and a take that holds a lease keeps it, per
//! `design@worktree-pool@slot-pruning`.

use crate::list::size_of;
use crate::output::outln;
use crate::pool::Pool;
use crate::processes;
use crate::time::now;
use crate::unrecorded::verify_slot;
use knowledge_architect_git::remove_slot;
use std::io::Write;
use std::process::ExitCode;

/// What `worktree prune` removes.
#[derive(Clone, Debug)]
pub struct PruneArgs {
    /// The days a free slot or a take directory has gone unused before it is removed; no default,
    /// since a take directory can hold a report's only copy and nobody would have chosen its age.
    pub unused_for_days: u64,
    /// Leave every take directory and take record, however old.
    pub slots_only: bool,
    /// Remove nothing, and print what would go with its size.
    pub dry_run: bool,
}

/// What a prune did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pruned {
    pub(crate) slots: Vec<u32>,
    pub(crate) skipped: Vec<(u32, String)>,
    pub(crate) takes: Vec<String>,
    /// What a dry run would remove, one line each. It leaves `slots` and `takes` empty.
    pub(crate) planned: Vec<String>,
    /// Why a program working in a slot could have been missed.
    pub(crate) blind: Option<&'static str>,
}

/// Remove each free slot whose last use is older than `unused_for_days`, and each take directory and take record as old whose take holds no lease;
/// print one line per removal and per slot skipped. A slot's last use is the later of its last take
/// and its last release; a take directory's age counts from the end of its take's last lease.
///
/// It never removes a leased slot, nor a take directory whose take holds a lease. It skips
/// unverifiable slots and those a program still works in, which it names, and keeps a take
/// directory with no record. Where it cannot see every program, a warning on stderr says so. Deleting a take directory cannot be undone, and it can hold a report's
/// only copy. `slots_only` leaves them all, so that an agent can free disk space without deciding
/// about someone's report.
///
/// With `dry_run` it prints what it would remove and removes nothing. A removal can still fail, or
/// a take can lease a slot in between.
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
    let pruned = prune_pool(root, args, now())?;
    if let Some(blind) = pruned.blind {
        let _ = writeln!(std::io::stderr(), "warning: {blind}");
    }
    let (lines, code) = report(&pruned, args);
    for line in lines {
        outln!("{line}");
    }
    Ok(ExitCode::from(code))
}

/// What `prune` prints of `pruned`, a prune with `args`, and its exit code: 1 where a slot was
/// skipped, 0 otherwise.
fn report(pruned: &Pruned, args: &PruneArgs) -> (Vec<String>, u8) {
    let mut lines = pruned.planned.clone();
    lines.extend(pruned.slots.iter().map(|n| format!("removed slot {n}")));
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
        let what = if args.slots_only {
            "no free slot"
        } else {
            "nothing"
        };
        let days = args.unused_for_days;
        lines.push(format!("{what} was unused for {days} days or more"));
    }
    (lines, u8::from(!pruned.skipped.is_empty()))
}

/// A size for a person to weigh: a report has kilobytes and a build gigabytes.
fn shown_size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", bytes.div_ceil(1000))
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

/// The prune itself, at `now`.
pub(crate) fn prune_pool(
    root: &std::path::Path,
    args: &PruneArgs,
    now: u64,
) -> Result<Pruned, String> {
    let pool = Pool::open(root)?;
    let cutoff = now.saturating_sub(args.unused_for_days.saturating_mul(86_400));
    pool.require_untracked()?;
    let takes = pool.takes()?;
    let mut pruned = Pruned::default();
    let mut search = None;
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
        // An agent may prune without asking, and a program can outlive the release of its slot.
        let search = search.get_or_insert_with(processes::search);
        pruned.blind = search.blind;
        if let Some(programs) = search.working_in(&path) {
            let why = format!("programs still work in it:{programs}");
            pruned.skipped.push((n, why));
            continue;
        }
        if args.dry_run {
            let size = shown_size(size_of(&path));
            pruned
                .planned
                .push(format!("would remove slot {n}, {size}"));
            continue;
        }
        if let Err(e) = remove_slot(&pool.root, &path) {
            // Git forgets a worktree before it deletes the files, so a file it cannot delete
            // leaves a directory that no verb lists any more.
            // Its `.git` can be among them, so only Git can tell.
            let forgotten = knowledge_architect_git::registered_worktrees(&pool.root)
                .is_ok_and(|all| all.linked.iter().all(|row| row.path != path));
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
    if args.slots_only {
        return Ok(pruned);
    }
    for take in takes {
        let Some(record) = pool.take_record(&take) else {
            continue;
        };
        if record.last_use() > cutoff || pool.take_holds_a_lease(&take)? {
            continue;
        }
        let scratch = pool.scratch_of(&take);
        if args.dry_run {
            let what = if scratch.exists() {
                format!("{} in {}", shown_size(size_of(&scratch)), scratch.display())
            } else {
                "whose scratch directory is already gone".to_string()
            };
            pruned
                .planned
                .push(format!("would remove take {take}, {what}"));
            continue;
        }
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
            &mut Vec::new(),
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
        let pruned = prune_pool(&repo.root(), &unused_for(7), NOW + 10 * DAY).expect("pruned");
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
        let pruned = prune_pool(&repo.root(), &unused_for(7), NOW + 30 * DAY).expect("pruned");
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
        let pruned = prune_pool(&repo.root(), &unused_for(7), NOW + 21 * DAY).expect("pruned");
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
        let pruned = prune_pool(&repo.root(), &unused_for(1), NOW + 10 * DAY).expect("pruned");
        assert_eq!(pruned.skipped.len(), 1, "{:?}", pruned.skipped);
        assert!(pruned.skipped[0].1.contains("no slot state"));
        assert!(taken.slots[0].path.join(".git").is_file());
    }

    /// An agent runs `slots_only` without asking, so it must leave every report. A later prune still
    /// knows the age of the take, whose record stays too.
    #[test]
    fn slots_only_removes_the_slot_and_keeps_the_report() {
        let repo = Repo::new("prune-slots-only");
        let taken = repo.take(&["a"], NOW).unwrap();
        let report = taken.slots[0].scratch.join("report.md");
        std::fs::write(&report, "the only copy\n").unwrap();
        release(&repo, &taken.take, NOW);
        let args = PruneArgs {
            slots_only: true,
            ..unused_for(1)
        };
        let pruned = prune_pool(&repo.root(), &args, NOW + 10 * DAY).unwrap();
        assert_eq!((pruned.slots, pruned.takes), (vec![1], vec![]));
        assert!(!taken.slots[0].path.exists());
        assert!(report.is_file());
        let pruned = prune_pool(&repo.root(), &unused_for(1), NOW + 10 * DAY).unwrap();
        assert_eq!(pruned.takes, [taken.take]);
        assert!(!report.exists());
    }

    /// Git forgets a slot and then fails to delete a read-only directory. Its `.git` file can be left
    /// too, and no command lists the slot any more, so prune has to say where the rest is.
    #[cfg(unix)]
    #[test]
    fn a_slot_git_forgot_but_could_not_delete_is_named() {
        use std::os::unix::fs::PermissionsExt;
        let repo = Repo::new("prune-read-only");
        let taken = repo.take(&["a"], NOW).unwrap();
        let slot = &taken.slots[0].path;
        write(slot, "kept/file", "x");
        let kept = slot.join("kept");
        let mode = |m| std::fs::set_permissions(&kept, PermissionsExt::from_mode(m)).unwrap();
        mode(0o555);
        // Root deletes it all the same, so there is nothing to observe.
        let root = std::fs::write(kept.join("probe"), "").is_ok();
        release(&repo, &taken.take, NOW);
        let pruned = prune_pool(&repo.root(), &unused_for(1), NOW + 10 * DAY);
        if kept.exists() {
            mode(0o755);
        }
        let pruned = pruned.unwrap();
        if root {
            return;
        }
        assert_eq!(pruned.skipped.len(), 1, "{pruned:?}");
        let why = &pruned.skipped[0].1;
        assert!(why.contains("Delete what is left in"), "{why}");
    }

    /// A dry run names the slot and the scratch directory the same prune would remove, with their
    /// sizes, and removes neither. With `slots_only` it names the slot alone.
    #[test]
    fn a_dry_run_names_what_would_go_and_removes_nothing() {
        let repo = Repo::new("prune-dry");
        let taken = repo.take(&["a"], NOW).unwrap();
        let slot = &taken.slots[0];
        write(&slot.path, "target/build", &"x".repeat(2_000_000));
        write(&slot.scratch, "report.md", &"x".repeat(5_500));
        release(&repo, &taken.take, NOW);
        let mut args = PruneArgs {
            dry_run: true,
            ..unused_for(1)
        };
        let run = |args: &PruneArgs| prune_pool(&repo.root(), args, NOW + 10 * DAY).unwrap();
        let (lines, code) = report(&run(&args), &args);
        assert_eq!((lines.len(), code), (2, 0), "{lines:?}");
        assert_eq!(lines[0], "would remove slot 1, 2 MB");
        let scratch = slot.scratch.parent().unwrap().display();
        assert_eq!(
            lines[1],
            format!("would remove take {}, 6 KB in {scratch}", taken.take)
        );
        args.slots_only = true;
        assert_eq!(run(&args).planned, ["would remove slot 1, 2 MB"]);
        assert!(slot.path.join("target/build").is_file());
        assert!(slot.scratch.join("report.md").is_file());
        assert_eq!(run(&unused_for(1)).slots, [1], "it was there to remove");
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
        let pruned = prune_pool(&repo.root(), &unused_for(1), NOW + 10 * DAY).unwrap();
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
            report(&nothing, &unused_for(14)),
            (
                vec!["nothing was unused for 14 days or more".to_string()],
                0
            )
        );
        let removed = Pruned {
            slots: vec![2],
            skipped: Vec::new(),
            takes: vec!["t1".to_string()],
            ..Pruned::default()
        };
        assert_eq!(
            report(&removed, &unused_for(14)),
            (
                vec!["removed slot 2".to_string(), "removed take t1".to_string()],
                0
            )
        );
        let skipped = Pruned {
            slots: Vec::new(),
            skipped: vec![(3, "a reason".to_string())],
            ..Pruned::default()
        };
        assert_eq!(
            report(&skipped, &unused_for(14)),
            (vec!["skipped slot 3: a reason".to_string()], 1)
        );
    }

    use knowledge_architect_git::git;
}
