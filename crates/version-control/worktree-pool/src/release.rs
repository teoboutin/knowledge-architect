//! `release` ends leases. It looks at every slot before it ends the first one, so that a refusal
//! changes nothing. Why it needs the take id is `design@worktree-pool@slot-lease`.

use crate::lease::Lease;
use crate::pool::Pool;
use crate::processes;
use crate::time::{now, parse_take_id};
use crate::turn::Turn;
use crate::Warned;
use knowledge_architect_git::unlock_worktree;
use std::path::Path;

/// The arguments of [`release`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseArgs {
    /// End the leases of one take.
    Take {
        /// The take id that `take` printed.
        take: String,
        /// End only these. Each must be free or held by this take. Empty means all of its slots.
        slots: Vec<u32>,
    },
    /// End the leases of these slots, whoever holds them. The holder may still be at work, and the
    /// next take deletes what is in the slot. So only the owner decides this.
    Force {
        /// At least one.
        slots: Vec<u32>,
    },
}

/// A lease that was ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// The number of the slot, which is free now.
    pub slot: u32,
    /// Who held it.
    pub holder: String,
}

/// What a release did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Released {
    /// The leases that were ended. Empty if the slots were free already.
    pub ended: Vec<Ended>,
    /// What could not be done, a sentence for each. The rest was still tried.
    pub failed: Vec<String>,
}

/// End the leases that `args` names. The slots,
/// their builds and the scratch directories stay. The state of each slot, and the record of each
/// take that holds nothing any more, get the time of the release, from which `prune` counts.
///
/// A warning names each program that still works in one of the slots, or says that some may not be
/// visible. The leases end all the same.
///
/// # Errors
///
/// A lease that cannot be ended is named in [`Released::failed`], and the others end. Nothing was
/// changed if:
///
/// - the pool holds no take with this id, or it is no take id
/// - a named slot does not exist, or is held by someone else and [`ReleaseArgs::Force`] was not
///   used
/// - [`ReleaseArgs::Force`] names no slot
/// - a lease cannot be read and may be one of those to end
/// - `root` lies in no repository, `GIT_INDEX_FILE` is set, or a directory of the pool is a link
pub fn release(root: &Path, args: &ReleaseArgs) -> Warned<Released> {
    Warned::collect(|warnings| release_leases(root, args, now(), warnings))
}

/// [`release`] at the time `now`.
pub(crate) fn release_leases(
    root: &Path,
    args: &ReleaseArgs,
    now: u64,
    warnings: &mut Vec<String>,
) -> Result<Released, String> {
    // `..` would otherwise name a directory that exists, and pass for a take.
    if let ReleaseArgs::Take { take, .. } = args {
        parse_take_id(take)?;
    }
    let _turn = Turn::wait(root);
    let pool = Pool::open(root)?;
    // The holder of a slot that no take can use can still end the lease.
    let known = pool.slots()?;
    let slots = known.numbers();
    let (named, take) = match args {
        ReleaseArgs::Take { take, slots } => {
            if pool.take_record(take).is_none() && !pool.scratch_of(take).is_dir() {
                return Err(format!(
                    "the pool holds no take `{take}`: `list` shows the takes it holds"
                ));
            }
            (slots.clone(), Some(take.as_str()))
        }
        ReleaseArgs::Force { slots } => {
            // Without this, an empty list would end every lease in the pool. See `candidates`
            // below.
            if slots.is_empty() {
                return Err("`--force` ends the leases of the slots named: name one".to_string());
            }
            (slots.clone(), None)
        }
    };
    let mut named_once: Vec<u32> = Vec::new();
    for n in named {
        if !slots.contains(&n) {
            return Err(format!("the pool holds no slot {n}"));
        }
        if !named_once.contains(&n) {
            named_once.push(n);
        }
    }
    let named = named_once;
    // Look at every slot before the first lease ends.
    let mut to_end = Vec::new();
    let candidates = if named.is_empty() { &slots } else { &named };
    for &n in candidates {
        let lease = match pool.lease(n) {
            Ok(lease) => lease,
            // Another take used this slot last, so an unreadable lease is not ours to end.
            Err(_)
                if named.is_empty()
                    && pool.state(n).is_some_and(|s| Some(s.take.as_str()) != take) =>
            {
                continue
            }
            Err(why) => {
                // What is wrong with the slot also says how to repair it.
                let state = known.unusable.iter().find(|(at, _)| *at == n);
                return Err(state.map_or(why, |(_, state)| format!("slot {n}: {state}")));
            }
        };
        let Some(lease) = lease else {
            continue;
        };
        let holder = match &lease {
            Lease::Pool(h) => h.shown(),
            Lease::Other(text) => format!("another tool, whose lock reads {:?}", text.trim()),
        };
        match (take, &lease) {
            (None, _) => to_end.push((n, lease, holder)),
            (Some(id), Lease::Pool(h)) if h.take == id => to_end.push((n, lease, holder)),
            (Some(_), _) if named.is_empty() => {}
            (Some(id), _) => {
                return Err(format!(
                    "slot {n} is leased by {holder}, not by take {id}: nothing was released; \
                     `--force` ends it whoever holds it, which the owner decides, since the \
                     holder may still run"
                ))
            }
        }
    }
    // Search before the first lease ends. A program seen later could belong to the next holder.
    if !to_end.is_empty() {
        let search = processes::search();
        for (n, ..) in &to_end {
            if let Some(programs) = search.working_in(&pool.slot_path(*n)) {
                warnings.push(format!(
                    "programs still work in slot {n} and can write under its next holder. Stop \
                     those you started and ask about the others:{programs}"
                ));
            }
        }
        warnings.extend(search.blind.map(str::to_string));
    }
    // From here on nothing returns early, or the caller would not learn which leases have ended.
    let mut released = Released::default();
    let mut takes = Vec::new();
    for (n, lease, holder) in to_end {
        if let Err(e) = unlock_worktree(&pool.slot_path(n)) {
            let left = format!("cannot end the lease of slot {n}: {e}");
            released.failed.push(left);
            continue;
        }
        if let Some(mut state) = pool.state(n) {
            state.released = Some(now);
            if let Err(why) = pool.write_state(n, &state) {
                released.failed.push(format!(
                    "slot {n} is free, but the time of its release could not be recorded, so `prune` \
                     may count its age from the take or leave it: {why}"
                ));
            }
        }
        if let Lease::Pool(h) = lease {
            if !takes.contains(&h.take) {
                takes.push(h.take);
            }
        }
        released.ended.push(Ended { slot: n, holder });
    }
    for id in takes {
        let recorded = pool.take_holds_a_lease(&id).and_then(|held| {
            match pool.take_record(&id).filter(|_| !held) {
                Some(mut record) => {
                    record.released = Some(now);
                    pool.write_take_record(&id, &record)
                }
                None => Ok(()),
            }
        });
        if let Err(why) = recorded {
            released.failed.push(format!(
                "the end of take {id} could not be recorded, so `prune` may delete its scratch \
                 directories too early or leave them for good: {why}"
            ));
        }
    }
    Ok(released)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_leases(root: &Path, args: &ReleaseArgs, now: u64) -> Result<Vec<Ended>, String> {
        let released = super::release_leases(root, args, now, &mut Vec::new())?;
        assert!(released.failed.is_empty(), "{:?}", released.failed);
        Ok(released.ended)
    }
    use crate::test_support::*;

    fn by_take(take: &str, slots: &[u32]) -> ReleaseArgs {
        ReleaseArgs::Take {
            take: take.to_string(),
            slots: slots.to_vec(),
        }
    }

    /// Another session's take must keep its slot.
    #[test]
    fn releasing_a_take_ends_its_leases_alone() {
        let repo = Repo::new("release-take");
        let first = repo.take(&["a", "b"], NOW).expect("a take");
        let second = repo.take(&["c"], NOW + 1).expect("a take");
        let ended =
            release_leases(&repo.root(), &by_take(&first.take, &[]), NOW + 60).expect("released");
        assert_eq!(ended.iter().map(|e| e.slot).collect::<Vec<_>>(), vec![1, 2]);
        for s in &first.slots {
            assert!(holder(&s.path).is_none());
            assert!(s.path.join(".git").is_file(), "the slot stays");
            assert!(s.scratch.is_dir(), "the scratch stays");
        }
        assert_eq!(
            holder(&second.slots[0].path).map(|h| h.take),
            Some(second.take.clone())
        );
        let pool = Pool::open(&repo.root()).expect("the pool");
        assert_eq!(pool.state(1).and_then(|s| s.released), Some(NOW + 60));
        assert_eq!(
            pool.take_record(&first.take).and_then(|r| r.released),
            Some(NOW + 60)
        );
        assert_eq!(
            pool.take_record(&second.take).and_then(|r| r.released),
            None
        );
    }

    /// An agent gives a wrong slot number. Nothing may end, not even its own lease in the same
    /// command.
    #[test]
    fn a_named_slot_of_another_take_is_refused_without_force() {
        let repo = Repo::new("release-other");
        let first = repo.take(&["a"], NOW).expect("a take");
        let second = repo.take(&["b"], NOW + 1).expect("a take");
        let why = release_leases(&repo.root(), &by_take(&first.take, &[1, 2]), NOW + 60)
            .expect_err("refused");
        assert!(why.contains("slot 2 is leased by take"), "{why}");
        assert!(
            holder(&first.slots[0].path).is_some(),
            "nothing was released"
        );
        assert!(holder(&second.slots[0].path).is_some());
        let ended = release_leases(
            &repo.root(),
            &ReleaseArgs::Force { slots: vec![2] },
            NOW + 60,
        )
        .expect("forced");
        assert_eq!(ended.len(), 1);
        assert!(holder(&second.slots[0].path).is_none());
        assert!(holder(&first.slots[0].path).is_some());
    }

    /// `..` and the like name directories that exist, so a test for existence alone would accept
    /// them.
    #[test]
    fn an_unknown_take_is_refused() {
        let repo = Repo::new("release-unknown");
        let taken = repo.take(&["a"], NOW).expect("a take");
        let why = release_leases(&repo.root(), &by_take("19700101-000000", &[]), NOW)
            .expect_err("refused");
        assert!(why.contains("holds no take"), "{why}");
        for id in ["", "..", "../worktrees", "."] {
            let why = release_leases(&repo.root(), &by_take(id, &[]), NOW).expect_err(id);
            assert!(why.contains("is no take id"), "{id:?}: {why}");
        }
        assert!(holder(&taken.slots[0].path).is_some(), "no lease was ended");
    }

    #[test]
    fn a_slot_named_twice_is_released_once() {
        let repo = Repo::new("release-twice");
        let taken = repo.take(&["a"], NOW).expect("a take");
        let ended = release_leases(&repo.root(), &by_take(&taken.take, &[1, 1]), NOW + 60)
            .expect("released");
        assert_eq!(ended.iter().map(|e| e.slot).collect::<Vec<_>>(), vec![1]);
    }

    /// The program refuses this while it parses its arguments. A caller of the library can still
    /// pass an empty list, which must not mean every slot of the pool.
    #[test]
    fn force_with_no_slot_is_refused_and_ends_nothing() {
        let repo = Repo::new("release-force-none");
        let taken = repo.take(&["a"], NOW).expect("a take");
        let why = release_leases(
            &repo.root(),
            &ReleaseArgs::Force { slots: vec![] },
            NOW + 60,
        )
        .expect_err("refused");
        assert!(why.contains("name one"), "{why}");
        assert!(holder(&taken.slots[0].path).is_some(), "no lease was ended");
    }

    /// `prune` counts the age of a take from this time. It must not begin while an agent of the
    /// take still works.
    #[test]
    fn a_partial_release_leaves_the_take_record_unreleased() {
        let repo = Repo::new("release-partial");
        let taken = repo.take(&["a", "b"], NOW).expect("a take");
        release_leases(&repo.root(), &by_take(&taken.take, &[1]), NOW + 60).expect("released");
        let pool = Pool::open(&repo.root()).expect("the pool");
        assert_eq!(pool.take_record(&taken.take).and_then(|r| r.released), None);
        release_leases(&repo.root(), &by_take(&taken.take, &[2]), NOW + 120).expect("released");
        assert_eq!(
            pool.take_record(&taken.take).and_then(|r| r.released),
            Some(NOW + 120)
        );
        let again = release_leases(&repo.root(), &by_take(&taken.take, &[]), NOW + 180);
        assert_eq!(again, Ok(vec![]), "a second release ends nothing");
    }

    /// The program is named with its slot, and both slots are released. The second release finds
    /// the slots free and does not search. Linux alone has `/proc`, per
    /// `design@knowledge-architect@platform-skips`.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_command_left_in_a_slot_is_named_and_the_slot_released() {
        let repo = Repo::new("release-leftover");
        let taken = repo.take(&["a", "b"], NOW).expect("a take");
        let left = Left::in_dir(&taken.slots[1].path);
        let mut warnings = Vec::new();
        let args = by_take(&taken.take, &[]);
        let ended = super::release_leases(&repo.root(), &args, NOW + 60, &mut warnings);
        assert_eq!(ended.expect("released").ended.len(), 2);
        let named: Vec<_> = warnings.iter().filter(|w| w.contains("in slot")).collect();
        assert_eq!(named.len(), 1, "{warnings:?}");
        assert!(named[0].contains("in slot 2 "), "{warnings:?}");
        assert!(named[0].contains(&left.shown()), "{warnings:?}");
        warnings.clear();
        let again = super::release_leases(&repo.root(), &args, NOW + 90, &mut warnings);
        assert_eq!((again, warnings), (Ok(Released::default()), vec![]));
    }

    /// One lease cannot be ended. The other slot is free and may be taken at once, so the caller has
    /// to hear of it. The take still holds a slot, so its age does not begin.
    #[cfg(unix)]
    #[test]
    fn a_lease_that_stays_hides_no_other_that_ended() {
        let repo = Repo::new("release-stuck");
        let taken = repo.take(&["a", "b"], NOW).unwrap();
        let lock = knowledge_architect_git::git_path(&taken.slots[0].path, "locked").unwrap();
        let args = by_take(&taken.take, &[]);
        let run = || super::release_leases(&repo.root(), &args, NOW + 60, &mut Vec::new());
        let Some(released) = with_mode(0o555, &[lock.parent().unwrap()], run) else {
            return;
        };
        let released = released.unwrap();
        assert!(
            matches!(released.ended[..], [Ended { slot: 2, .. }]),
            "{released:?}"
        );
        assert_eq!(released.failed.len(), 1, "{released:?}");
        assert!(released.failed[0].contains("slot 1"), "{released:?}");
        assert!(holder(&taken.slots[1].path).is_none());
        let record = Pool::open(&repo.root()).unwrap().take_record(&taken.take);
        assert_eq!(record.unwrap().released, None);
    }

    /// The time of the release cannot be written. The slot is free all the same, and the caller
    /// hears that `prune` may delete the reports too early.
    #[cfg(unix)]
    #[test]
    fn a_release_whose_time_cannot_be_written_says_so() {
        let repo = Repo::new("release-unwritten");
        let taken = repo.take(&["a"], NOW).unwrap();
        let state = repo.pool_dir().join("slots").join("1");
        let record = repo.pool_dir().join("takes").join(&taken.take);
        let args = by_take(&taken.take, &[]);
        let run = || super::release_leases(&repo.root(), &args, NOW + 60, &mut Vec::new());
        let Some(released) = with_mode(0o555, &[&state, &record], run) else {
            return;
        };
        let released = released.unwrap();
        assert_eq!(released.ended.len(), 1);
        assert_eq!(released.failed.len(), 2, "{released:?}");
        assert!(released.failed[1].contains("too early"), "{released:?}");
        assert!(holder(&taken.slots[0].path).is_none());
    }
}
