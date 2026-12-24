//! `release`: the leases of one take ended, or those of named slots, and the slots and the scratch
//! directories left as they are.
//!
//! Every named slot is judged before the first lease is removed, so a refusal writes nothing, per
//! `design@worktree-pool@slot-lease`.

use crate::lease::Lease;
use crate::output::outln;
use crate::pool::Pool;
use crate::processes;
use crate::time::{now, parse_take_id};
use knowledge_architect_git::unlock_worktree;
use std::io::Write;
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
/// A warning on stderr names each program that still works in a slot it ends the lease of, or says
/// that it could not see them all. The leases end all the same, and the exit code does not change.
///
/// Exit 0 where it ended a lease; exit 1 where it ended none, the take's leases or the named slots'
/// being already free. A slot named twice is ended and printed once.
///
/// # Errors
///
/// An `Err`, the command could not run, where, writing nothing:
///
/// - under [`ReleaseArgs::Take`], the take id is not of the shape [`crate::parse_take_id`] reads,
///   or the pool holds no take of that id;
/// - under [`ReleaseArgs::Force`], no slot is named;
/// - a named slot does not exist;
/// - under [`ReleaseArgs::Take`], a named slot is leased by another take or another tool;
/// - `root` lies in no repository, `GIT_INDEX_FILE` is set, or a lease cannot be read.
///
/// And, after the leases before it were removed, which stay removed, where a lease file cannot be
/// removed, a slot state or a take record cannot be written, or the directory of the slots cannot
/// be read for the question whether a take still holds a lease.
pub fn release(root: &std::path::Path, args: &ReleaseArgs) -> Result<ExitCode, String> {
    let mut warnings = Vec::new();
    let ended = release_leases(root, args, now(), &mut warnings);
    for warning in &warnings {
        let _ = writeln!(std::io::stderr(), "warning: {warning}");
    }
    let ended = ended?;
    if ended.is_empty() {
        outln!("no lease was ended: the slots named are free");
        return Ok(ExitCode::from(1));
    }
    for e in &ended {
        outln!("released slot {}, held by {}", e.slot, e.holder);
    }
    Ok(ExitCode::SUCCESS)
}

/// The release itself, at `now`: each lease ended. `warnings` gains what still works in the slots.
pub(crate) fn release_leases(
    root: &std::path::Path,
    args: &ReleaseArgs,
    now: u64,
    warnings: &mut Vec<String>,
) -> Result<Vec<Ended>, String> {
    // A take id of another shape could name a directory of the pool that is no take's, such as
    // `..` the pool's own, which would pass the test of a take's existence below.
    if let ReleaseArgs::Take { take, .. } = args {
        parse_take_id(take)?;
    }
    let pool = Pool::open(root)?;
    // A slot in an unexpected state still has a lease its holder can end.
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
            if slots.is_empty() {
                return Err("`--force` ends the leases of the slots named: name one".to_string());
            }
            (slots.clone(), None)
        }
    };
    // A slot named twice is one lease, ended and printed once.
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
    // Judge every slot before the first removal.
    let mut to_end = Vec::new();
    let candidates = if named.is_empty() { &slots } else { &named };
    for &n in candidates {
        let lease = match pool.lease(n) {
            Ok(lease) => lease,
            // Another take's slot. Its state cannot keep this one from ending.
            Err(_)
                if named.is_empty()
                    && pool.state(n).is_some_and(|s| Some(s.take.as_str()) != take) =>
            {
                continue
            }
            Err(why) => {
                // Why the slot was set aside says how to repair it.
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
    // Before the first lease ends. A program seen afterwards could belong to the next holder.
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

    /// The claim: a take id the pool does not hold is refused, and so is a text of another shape
    /// that names a directory of the pool, an empty one, `..` or `../worktrees`, each ending no
    /// lease. Mutation checked, in `release_leases`: `parse_take_id(take)?;` made
    /// `let _ = parse_take_id(take);`; caught, `..` passing the test of existence.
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

    /// The claim: a slot named twice is ended and reported once. Mutation checked, in
    /// `release_leases`: `if !named_once.contains(&n) {` made `if true {`; caught.
    #[test]
    fn a_slot_named_twice_is_released_once() {
        let repo = Repo::new("release-twice");
        let taken = repo.take(&["a"], NOW).expect("a take");
        let ended = release_leases(&repo.root(), &by_take(&taken.take, &[1, 1]), NOW + 60)
            .expect("released");
        assert_eq!(ended.iter().map(|e| e.slot).collect::<Vec<_>>(), vec![1]);
    }

    /// The claim: `--force` with no slot is refused and ends no lease, where a value built by hand
    /// past the declaration's `num_args` reaches it. Mutation checked, in `release_leases`:
    /// `if slots.is_empty() {` made `if false {`, which ends every lease of the pool; caught.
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

    /// The claim: releasing part of a take's slots writes no release time into its record, which
    /// gets one once its last lease ends. Mutation checked, in `release_leases`:
    /// `if pool.take_holds_a_lease(&id)? {` with its `continue;` removed; caught.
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

    /// A command left behind in one slot of a take is named with its slot, and every slot is
    /// released. A free slot is not searched.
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
