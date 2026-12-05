//! `release`: the leases of one take ended, or those of named slots, and the slots and the scratch
//! directories left as they are.
//!
//! Every named slot is judged before the first lease is removed, so a refusal writes nothing, per
//! `design@worktree-pool@slot-lease`.

use crate::output::outln;
use crate::pool::{now, Lease, Pool};
use knowledge_architect_git::unlock_worktree;
use std::process::ExitCode;

/// What `worktree release` ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseArgs {
    /// The leases of one take: every lease it holds where `slots` is empty, otherwise those of the
    /// named slots, each of which must be free or leased by that take.
    Take {
        /// The take id `take` printed.
        take: String,
        /// Slot numbers, as `take` printed them.
        slots: Vec<u32>,
    },
    /// The leases of the named slots, whatever take or tool holds them. The holder may still run,
    /// and the next take resets the slot under it, which cannot be undone, so the owner runs it, or
    /// a session on the owner's word.
    Force {
        /// Slot numbers, at least one.
        slots: Vec<u32>,
    },
}

/// One lease ended: its slot, and its holder as it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    pub(crate) slot: u32,
    pub(crate) holder: String,
}

/// End the leases `args` names, print one line per lease ended, and write the release time into
/// each slot's state and into the record of each take that then holds no lease. The slots, their
/// `target/` and the scratch directories stay.
///
/// Exit 0 where it ended a lease; exit 1 where it ended none, the take's leases or the named slots'
/// being already free.
///
/// # Errors
///
/// An `Err`, the command could not run, where, writing nothing:
///
/// - under [`ReleaseArgs::Take`], the pool holds no take of that id;
/// - under [`ReleaseArgs::Force`], no slot is named;
/// - a named slot does not exist;
/// - under [`ReleaseArgs::Take`], a named slot is leased by another take or another tool;
/// - `root` lies in no repository, `GIT_INDEX_FILE` is set, or a lease cannot be read.
///
/// And where a lease file cannot be removed, after the leases before it were.
pub fn release(root: &std::path::Path, args: &ReleaseArgs) -> Result<ExitCode, String> {
    let ended = release_leases(root, args, now())?;
    if ended.is_empty() {
        outln!("no lease was ended: the slots named are free");
        return Ok(ExitCode::from(1));
    }
    for e in &ended {
        outln!("released slot {}, held by {}", e.slot, e.holder);
    }
    Ok(ExitCode::SUCCESS)
}

/// The release itself, at `now`: each lease ended.
pub(crate) fn release_leases(
    root: &std::path::Path,
    args: &ReleaseArgs,
    now: u64,
) -> Result<Vec<Ended>, String> {
    let pool = Pool::open(root)?;
    let slots = pool.slots()?;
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
            if slots.is_empty() {
                return Err("`--force` ends the leases of the slots named: name one".to_string());
            }
            (slots.clone(), None)
        }
    };
    for n in &named {
        if !slots.contains(n) {
            return Err(format!("the pool holds no slot {n}"));
        }
    }
    // Judge every slot before the first removal.
    let mut to_end = Vec::new();
    let candidates = if named.is_empty() { &slots } else { &named };
    for &n in candidates {
        let Some(lease) = pool.lease(n)? else {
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
    let mut ended = Vec::new();
    let mut takes = Vec::new();
    for (n, lease, holder) in to_end {
        unlock_worktree(&pool.slot_path(n))
            .map_err(|e| format!("cannot end the lease of slot {n}: {e}"))?;
        if let Some(mut state) = pool.state(n) {
            state.released = Some(now);
            pool.write_state(n, &state)?;
        }
        if let Lease::Pool(h) = lease {
            if !takes.contains(&h.take) {
                takes.push(h.take);
            }
        }
        ended.push(Ended { slot: n, holder });
    }
    for id in takes {
        if pool.take_holds_a_lease(&id)? {
            continue;
        }
        if let Some(mut record) = pool.take_record(&id) {
            record.released = Some(now);
            pool.write_take_record(&id, &record)?;
        }
    }
    Ok(ended)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    fn by_take(take: &str, slots: &[u32]) -> ReleaseArgs {
        ReleaseArgs::Take {
            take: take.to_string(),
            slots: slots.to_vec(),
        }
    }

    /// The claim: releasing a take ends that take's leases alone, writes the release time into
    /// their slot states and the take's record, and leaves the slots and the scratch directories.
    /// Mutation checked, in `release_leases`: `if h.take == id` made `if true`, which ends every
    /// lease of the pool; caught.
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

    /// The claim: a named slot of another take is refused without `--force`, ending nothing, and
    /// ended with it. Mutation checked, in `release_leases`: `(Some(_), _) if named.is_empty() =>
    /// {}` made `(Some(_), _) => {}`, which passes over the other take's slot; caught.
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

    /// The claim: a take id the pool does not hold is refused.
    #[test]
    fn an_unknown_take_is_refused() {
        let repo = Repo::new("release-unknown");
        repo.take(&["a"], NOW).expect("a take");
        let why = release_leases(&repo.root(), &by_take("19700101-000000", &[]), NOW)
            .expect_err("refused");
        assert!(why.contains("holds no take"), "{why}");
    }
}
