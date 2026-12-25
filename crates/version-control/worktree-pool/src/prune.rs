//! `prune` removes free slots and scratch directories that nobody used for a number of days. What
//! it may remove, and who may run it, is `design@worktree-pool@slot-pruning`.

use crate::list::size_of;
use crate::output::outln;
use crate::pool::Pool;
use crate::processes;
use crate::time::now;
use crate::unrecorded::verify_slot;
use knowledge_architect_git::remove_slot;
use std::io::Write;
use std::process::ExitCode;

/// The arguments of [`prune`].
#[derive(Clone, Debug)]
pub struct PruneArgs {
    /// Remove what has not been used for this many days. There is no default, since a scratch
    /// directory can hold the only copy of a report.
    pub unused_for_days: u64,
    /// Leave every scratch directory, however old.
    pub slots_only: bool,
    /// Remove nothing, and print what would go with its size.
    pub dry_run: bool,
}

/// What a prune did. [`report`] prints the fields by hand, except `blind`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pruned {
    pub(crate) slots: Vec<u32>,
    pub(crate) skipped: Vec<(u32, String)>,
    pub(crate) takes: Vec<String>,
    /// What a dry run would remove, one line for each. `slots` and `takes` are then empty.
    pub(crate) planned: Vec<String>,
    /// Why a program that works in a slot may have been missed.
    pub(crate) blind: Option<&'static str>,
}

/// Remove each free slot and each scratch directory that was not used for `args.unused_for_days`,
/// and print a line for each. Nothing brings them back, and a scratch directory can hold the only
/// copy of a report. With `slots_only` all of those stay, so that an agent can free disk space
/// without deciding about someone's report.
///
/// A slot counts as used when it is taken and when it is released, and a scratch directory until
/// the last lease of its take ends. Whatever is still leased stays. A scratch directory without a
/// record of its take stays too.
///
/// A free slot is skipped, with a line that says why, if a program still works in it, if something
/// is wrong with it, if its last use is not known, or if Git cannot remove it. A warning on stderr
/// says when some programs may not be visible.
///
/// With `dry_run`, print what would be removed. The removal itself can still fail, or a take can
/// lease a slot before it.
///
/// Returns exit 0, or exit 1 if a slot was skipped.
///
/// # Errors
///
/// - `root` lies in no repository, or `GIT_INDEX_FILE` is set. Nothing was removed.
/// - A directory of the pool is a link, or the principal checkout tracks a file in the pool.
///   Nothing was removed.
/// - A lease or a directory cannot be read, or a file or a scratch directory cannot be removed.
///   What was removed before that is gone.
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

/// The lines that `prune` prints, and its exit code.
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

/// The size in KB below one MB, since a report is that small, and in MB above.
fn shown_size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", bytes.div_ceil(1000))
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

/// The work of [`prune`], which prints the result.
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
        // The holder of a leased one repairs it.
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
        // An agent can prune without asking anybody, and a program can outlive the release of its
        // slot.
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
        // `remove_slot` passes one `--force` to Git, which refuses a slot that a take has leased in
        // the meantime. With two it would remove that as well.
        if let Err(e) = remove_slot(&pool.root, &path) {
            // Git forgets a worktree before it deletes the files. If it cannot delete one, a
            // directory is left that no command lists. Ask Git whether it has forgotten the slot,
            // since the `.git` file can be left too.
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
        // Ask for the leases after reading the record. A take writes its record last, so once there
        // is one, all its leases can be seen.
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

    /// A free slot that was not used for long goes, with its state, which a new slot of that number
    /// would otherwise take over. One released recently and one still held stay, and the held one
    /// is no reason for exit 1.
    #[test]
    fn prune_removes_a_free_slot_past_its_age_and_keeps_a_leased_one() {
        let repo = Repo::new("prune-slots");
        let old = repo.take(&["a"], NOW).expect("a take");
        let leased = repo.take(&["b"], NOW).expect("a take");
        let recent = repo.take(&["c"], NOW).expect("a take");
        release(&repo, &old.take, NOW);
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

    /// The agent of a long take is still at work, and its report is in the scratch directory.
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

    /// A take of 20 days ended yesterday. Counted from its start, its reports would go before
    /// anyone could read them.
    #[test]
    fn a_take_directory_is_aged_from_the_end_of_its_last_lease() {
        let repo = Repo::new("prune-long-take");
        let long = repo.take(&["a"], NOW).expect("a take");
        release(&repo, &long.take, NOW + 20 * DAY);
        let pruned = prune_pool(&repo.root(), &unused_for(7), NOW + 21 * DAY).expect("pruned");
        assert!(pruned.takes.is_empty(), "{:?}", pruned.takes);
        assert!(long.slots[0].scratch.is_dir());
    }

    /// We cannot tell how old the slot is. It has to be reported, or its disk space would never be
    /// noticed.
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

    /// Agents run this without asking, so every report has to stay. The record stays too, and a
    /// later prune still knows the age of the take.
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

    /// Git forgets the slot and then cannot delete a read-only directory. No command lists the slot
    /// any more, so the message has to say where the rest is.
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
        // Root can delete it all the same, and there is then nothing to test.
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
