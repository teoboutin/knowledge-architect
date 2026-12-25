//! `release` ends leases. It looks at every slot before it ends the first one, so that a refusal
//! changes nothing. Why it needs the take id is `design@worktree-pool@slot-lease`.

use crate::lease::Lease;
use crate::output::outln;
use crate::pool::Pool;
use crate::processes;
use crate::time::{now, parse_take_id};
use knowledge_architect_git::unlock_worktree;
use std::io::Write;
use std::process::ExitCode;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    pub(crate) slot: u32,
    pub(crate) holder: String,
}

/// End the leases that `args` names and print a line for each. The slots, their builds and the
/// scratch directories stay. The state of each slot, and the record of each take that holds nothing
/// any more, get the time of the release, from which `prune` counts.
///
/// A warning on stderr names each program that still works in one of the slots, or says that some
/// may not be visible. The leases end all the same, and the exit code does not change.
///
/// Returns exit 0 if a lease was ended, and exit 1 if the slots were free already.
///
/// # Errors
///
/// Nothing was changed if:
///
/// - the pool holds no take with this id, or it is no take id
/// - a named slot does not exist, or is held by someone else and [`ReleaseArgs::Force`] was not
///   used
/// - [`ReleaseArgs::Force`] names no slot
/// - a lease cannot be read and may be one of those to end
/// - `root` lies in no repository, `GIT_INDEX_FILE` is set, or a directory of the pool is a link
///
/// Some leases may have ended if a lease cannot be removed, or a file of the pool cannot be read or
/// written after that.
pub fn release(root: &std::path::Path, args: &ReleaseArgs) -> Result<ExitCode, String> {
    let mut warnings = Vec::new();
    let ended = release_leases(root, args, now(), &mut warnings);
    for warning in &warnings {
        let _ = writeln!(std::io::stderr(), "warning: {warning}");
    }
    let ended = ended?;
    if ended.is_empty() {
        match args {
            ReleaseArgs::Take { take, slots } if slots.is_empty() => {
                outln!("no lease was ended: take {take} holds no slot");
            }
            _ => outln!("no lease was ended: the slots named are free"),
        }
        return Ok(ExitCode::from(1));
    }
    for e in &ended {
        outln!("released slot {}, held by {}", e.slot, e.holder);
    }
    Ok(ExitCode::SUCCESS)
}

/// The work of [`release`], which prints the result. `warnings` gets the programs that still work
/// in the slots.
pub(crate) fn release_leases(
    root: &std::path::Path,
    args: &ReleaseArgs,
    now: u64,
    warnings: &mut Vec<String>,
) -> Result<Vec<Ended>, String> {
    // `..` would otherwise name a directory that exists, and pass for a take.
    if let ReleaseArgs::Take { take, .. } = args {
        parse_take_id(take)?;
    }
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

    fn release_leases(
        root: &std::path::Path,
        args: &ReleaseArgs,
        now: u64,
    ) -> Result<Vec<Ended>, String> {
        super::release_leases(root, args, now, &mut Vec::new())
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
    /// the slots free and does not search.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_command_left_in_a_slot_is_named_and_the_slot_released() {
        struct Stopped(std::process::Child);
        impl Drop for Stopped {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let repo = Repo::new("release-leftover");
        let taken = repo.take(&["a", "b"], NOW).expect("a take");
        let left = Stopped(
            std::process::Command::new("sleep")
                .arg("300")
                .current_dir(&taken.slots[1].path)
                .spawn()
                .expect("a command"),
        );
        let mut warnings = Vec::new();
        let args = by_take(&taken.take, &[]);
        let ended = super::release_leases(&repo.root(), &args, NOW + 60, &mut warnings);
        assert_eq!(ended.expect("released").len(), 2);
        let named: Vec<_> = warnings.iter().filter(|w| w.contains("in slot")).collect();
        assert_eq!(named.len(), 1, "{warnings:?}");
        assert!(named[0].contains("in slot 2 "), "{warnings:?}");
        assert!(
            named[0].contains(&format!("\n  {}  sleep 300", left.0.id())),
            "{warnings:?}"
        );
        warnings.clear();
        let again = super::release_leases(&repo.root(), &args, NOW + 90, &mut warnings);
        assert_eq!((again, warnings), (Ok(vec![]), vec![]));
    }
}
