//! Print what a command returned and choose the exit code, per `design@cli@exit-code-ladder`. The
//! commands themselves print nothing, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`.
//!
//! Warnings go to stderr, so that JSON on stdout stays one value. An `Err` is the reason of a
//! failed command. It is not printed yet, and the caller prints it and exits 2.
//!
//! If stdout cannot be written, these functions end the process with exit 2. [`take`] and
//! [`feature`] undo the command first, since its caller never learned the take id or the path.

use crate::feature::{undo, Made};
use crate::list::{LeaseShown, Listing};
use crate::output::{exit_on, try_write, write};
use crate::prune::{Planned, PruneArgs, Pruned};
use crate::release::{ReleaseArgs, Released};
use crate::take::Taken;
use crate::time::{age, utc_time};
use crate::turn::Turn;
use crate::Warned;
use serde_json::{json, Value};
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

/// Print to stderr. If nobody reads it, go on, since the exit code still counts.
fn stderr(message: &str) {
    let _ = writeln!(std::io::stderr(), "{message}");
}

/// Print the warnings, and hand on the result.
fn warned<T>(outcome: Warned<T>) -> Result<T, String> {
    for warning in &outcome.warnings {
        stderr(&format!("warning: {warning}"));
    }
    outcome.result
}

/// Print what a command could not do while the rest of it went on.
fn failures(failed: &[String]) {
    for why in failed {
        stderr(&format!("error: {why}"));
    }
}

/// Print the take id and the commit, then a line for each agent with its slot, the slot's path, its
/// target directory and its scratch directory. With `json`, print one object, `{"take", "commit",
/// "slots": [{"agent", "slot", "path", "target", "scratch"}]}`.
///
/// If stdout cannot be written, the leases are ended, and stderr says what is left. `root` is the one given to [`crate::take`].
///
/// # Errors
///
/// The take failed.
pub fn take(root: &Path, outcome: Warned<Taken>, json: bool) -> Result<ExitCode, String> {
    let taken = warned(outcome)?;
    let text = if json {
        format!("{}\n", taken_json(&taken))
    } else {
        taken_text(&taken)
    };
    // One write for all of it, so that no caller has only a part.
    if let Err(e) = try_write(&text) {
        let ours = ReleaseArgs::Take {
            take: taken.take.clone(),
            slots: Vec::new(),
        };
        // The warnings of the release are left out. They are about programs that an agent left in a
        // slot, and no agent has been in these.
        let left = match crate::release(root, &ours).result {
            Ok(released) => released.failed,
            Err(why) => vec![why],
        };
        failures(&left);
        if !left.is_empty() {
            let take = taken.take;
            stderr(&format!(
                "error: nobody received the take id. Once that is repaired, `release {take}` ends \
                 the leases it still holds"
            ));
        }
        exit_on(&e);
    }
    Ok(ExitCode::SUCCESS)
}

fn taken_text(taken: &Taken) -> String {
    let mut text = format!("take {} at commit {}\n", taken.take, taken.commit);
    for s in &taken.slots {
        text.push_str(&format!(
            "{}  slot {}  {}  target {}  scratch {}\n",
            s.agent,
            s.slot,
            s.path.display(),
            s.target.display(),
            s.scratch.display()
        ));
    }
    text
}

fn taken_json(taken: &Taken) -> Value {
    let slots: Vec<Value> = taken
        .slots
        .iter()
        .map(|s| {
            json!({
                "agent": s.agent,
                "slot": s.slot,
                "path": s.path.to_string_lossy(),
                "target": s.target.to_string_lossy(),
                "scratch": s.scratch.to_string_lossy(),
            })
        })
        .collect();
    json!({"take": taken.take, "commit": taken.commit.as_str(), "slots": slots})
}

/// Print a line for each lease that ended, and on stderr what could not be done. Returns exit 1 if
/// there was no lease to end or only a part was done, and exit 2 if every lease is still held. `args` are those given to [`crate::release`].
///
/// # Errors
///
/// The release was refused, and nothing was changed.
pub fn release(args: &ReleaseArgs, outcome: Warned<Released>) -> Result<ExitCode, String> {
    let released = warned(outcome)?;
    failures(&released.failed);
    let (text, code) = released_text(args, &released);
    write(&text);
    Ok(ExitCode::from(code))
}

fn released_text(args: &ReleaseArgs, released: &Released) -> (String, u8) {
    let Released { ended, failed } = released;
    if ended.is_empty() && failed.is_empty() {
        let text = match args {
            ReleaseArgs::Take { take, slots } if slots.is_empty() => {
                format!("no lease was ended: take {take} holds no slot\n")
            }
            _ => "no lease was ended: the slots named are free\n".to_string(),
        };
        return (text, 1);
    }
    let text = ended
        .iter()
        .map(|e| format!("released slot {}, held by {}\n", e.slot, e.holder))
        .collect();
    let code = match (ended.is_empty(), failed.is_empty()) {
        (_, true) => 0,
        (false, false) => 1,
        // Nothing has changed.
        (true, false) => 2,
    };
    (text, code)
}

/// Print the directory of the pool. Then print for each slot its holder and the age of the lease,
/// its last take and use, and the size of its build, and for each take its scratch directory, its
/// age and whether it holds a lease.
///
/// With `json`, print one object, `{"pool", "slots": [...], "takes": [...]}`. The `holder` of a slot
/// is `null` if it is free, and also if its lease cannot be read. In that case `unusable` is set.
pub fn list(listing: &Listing, json: bool) -> ExitCode {
    if json {
        write(&format!("{}\n", listing_json(listing)));
    } else {
        write(&listing_text(listing));
    }
    ExitCode::SUCCESS
}

fn listing_text(listing: &Listing) -> String {
    let Listing { pool, slots, takes } = listing;
    let mut lines = vec![format!(
        "{} slots and {} takes, under {}",
        slots.len(),
        takes.len(),
        pool.display()
    )];
    for s in slots {
        let lease = match &s.lease {
            LeaseShown::Held(holder, Some(secs)) => {
                format!("leased by {holder}, {} ago", age(*secs))
            }
            LeaseShown::Held(holder, None) => format!("leased by {holder}"),
            LeaseShown::Unknown => "lease unknown".to_string(),
            LeaseShown::Free => "free".to_string(),
        };
        let last = match (&s.last_take, s.last_use) {
            (Some(take), Some(at)) => format!("last take {take}, last use {}", utc_time(at)),
            _ => "no slot state".to_string(),
        };
        lines.push(format!(
            "slot {}  {}  {lease}  {last}  target {} MB",
            s.slot,
            s.path.display(),
            s.target_bytes / 1_000_000
        ));
        if let Some(why) = &s.unusable {
            lines.push(format!("        unusable: {why}"));
        }
    }
    for t in takes {
        let age = t
            .age
            .map_or("no record".to_string(), |a| format!("{} old", age(a)));
        let leased = if t.leased { "  holds a lease" } else { "" };
        lines.push(format!(
            "take {}  {}  {age}{leased}",
            t.take,
            t.scratch.display()
        ));
    }
    lines.join("\n") + "\n"
}

fn listing_json(listing: &Listing) -> Value {
    let Listing { pool, slots, takes } = listing;
    let slots: Vec<Value> = slots
        .iter()
        .map(|s| {
            let (holder, age) = match &s.lease {
                LeaseShown::Held(holder, age) => (Some(holder), *age),
                LeaseShown::Free | LeaseShown::Unknown => (None, None),
            };
            json!({
                "slot": s.slot,
                "path": s.path.to_string_lossy(),
                "holder": holder,
                "lease_age_seconds": age,
                "last_take": s.last_take,
                "last_use": s.last_use,
                "target_bytes": s.target_bytes,
                "unusable": s.unusable,
            })
        })
        .collect();
    let takes: Vec<Value> = takes
        .iter()
        .map(|t| {
            json!({
                "take": t.take,
                "scratch": t.scratch.to_string_lossy(),
                "age_seconds": t.age,
                "leased": t.leased,
            })
        })
        .collect();
    json!({"pool": pool.to_string_lossy(), "slots": slots, "takes": takes})
}

/// Print a line for each slot and each take that was removed or would be, and for each slot that was
/// skipped, with the reason. What could not be removed goes to stderr. Returns exit 1 for either. A
/// warning on stderr says when some programs in the slots may not be visible. `args` are those given to [`crate::prune`].
pub fn prune(args: &PruneArgs, pruned: &Pruned) -> ExitCode {
    if let Some(blind) = pruned.blind {
        stderr(&format!("warning: {blind}"));
    }
    failures(&pruned.failed);
    let (text, code) = pruned_text(args, pruned);
    write(&text);
    ExitCode::from(code)
}

fn pruned_text(args: &PruneArgs, pruned: &Pruned) -> (String, u8) {
    let mut text = String::new();
    for planned in &pruned.planned {
        text.push_str(&match planned {
            Planned::Slot(n, bytes) => {
                format!("would remove slot {n}, {}\n", shown_size(*bytes))
            }
            Planned::Take(take, Some((scratch, bytes))) => format!(
                "would remove take {take}, {} in {}\n",
                shown_size(*bytes),
                scratch.display()
            ),
            Planned::Take(take, None) => {
                format!("would remove take {take}, whose scratch directory is already gone\n")
            }
        });
    }
    for n in &pruned.slots {
        text.push_str(&format!("removed slot {n}\n"));
    }
    for (n, why) in &pruned.skipped {
        text.push_str(&format!("skipped slot {n}: {why}\n"));
    }
    for take in &pruned.takes {
        text.push_str(&format!("removed take {take}\n"));
    }
    let failed = !pruned.failed.is_empty();
    if text.is_empty() && !failed {
        let what = if args.slots_only {
            "no free slot"
        } else {
            "nothing"
        };
        let days = args.unused_for_days;
        text = format!("{what} was unused for {days} days or more\n");
    }
    (text, u8::from(failed || !pruned.skipped.is_empty()))
}

/// The size in KB below one MB, since a report is that small, and in MB above.
fn shown_size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", bytes.div_ceil(1000))
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

/// Print two lines. The first is the absolute path of the worktree and nothing else, for a session
/// to change into. The second is `branch <branch> at commit <id>`.
///
/// If stdout cannot be written, the worktree and the branch are removed, and stderr says what is
/// left. `root` is the one given to [`crate::feature`].
pub fn feature(root: &Path, made: &Made) -> ExitCode {
    if let Err(e) = try_write(&made_text(made)) {
        let _turn = Turn::wait(root);
        stderr(&undo(root, made));
        exit_on(&e);
    }
    ExitCode::SUCCESS
}

fn made_text(made: &Made) -> String {
    format!(
        "{}\nbranch {} at commit {}\n",
        made.path.display(),
        made.branch,
        made.commit
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::{SlotRow, TakeRow};
    use crate::take::Leased;
    use crate::test_support::{unused_for, NOW};
    use knowledge_architect_git::ObjectId;
    use std::path::PathBuf;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn commit() -> ObjectId {
        ObjectId::from_hex(COMMIT).expect("an id")
    }

    fn taken() -> Taken {
        let leased = |agent: &str, slot: u32| Leased {
            agent: agent.to_string(),
            slot,
            path: PathBuf::from(format!("/p/slots/{slot}")),
            target: PathBuf::from(format!("/p/slots/{slot}/sub/target")),
            scratch: PathBuf::from(format!("/p/scratch/t1/{agent}")),
        };
        Taken {
            take: "t1".to_string(),
            commit: commit(),
            slots: vec![leased("a", 2), leased("b", 1)],
        }
    }

    #[test]
    fn a_take_shows_its_id_and_a_line_for_each_agent() {
        assert_eq!(
            taken_text(&taken()),
            format!(
                "take t1 at commit {COMMIT}\n\
                 a  slot 2  /p/slots/2  target /p/slots/2/sub/target  scratch /p/scratch/t1/a\n\
                 b  slot 1  /p/slots/1  target /p/slots/1/sub/target  scratch /p/scratch/t1/b\n"
            )
        );
    }

    /// A script that reads this object breaks if a key is renamed.
    #[test]
    fn the_json_of_a_take_is_one_object_with_every_field() {
        let mut taken = taken();
        taken.slots.pop();
        assert_eq!(
            taken_json(&taken),
            json!({"take": "t1", "commit": COMMIT, "slots": [{
                "agent": "a",
                "slot": 2,
                "path": "/p/slots/2",
                "target": "/p/slots/2/sub/target",
                "scratch": "/p/scratch/t1/a",
            }]})
        );
    }

    #[test]
    fn a_release_that_ends_nothing_exits_1_and_says_why() {
        let take = |slots: &[u32]| ReleaseArgs::Take {
            take: "t1".to_string(),
            slots: slots.to_vec(),
        };
        let ended = Released {
            ended: vec![crate::release::Ended {
                slot: 2,
                holder: "take t1, agent a".to_string(),
            }],
            failed: Vec::new(),
        };
        assert_eq!(
            released_text(&take(&[]), &ended),
            ("released slot 2, held by take t1, agent a\n".to_string(), 0)
        );
        assert_eq!(
            released_text(&take(&[]), &Released::default()),
            ("no lease was ended: take t1 holds no slot\n".to_string(), 1)
        );
        let free = "no lease was ended: the slots named are free\n";
        for args in [take(&[2]), ReleaseArgs::Force { slots: vec![2] }] {
            let text = released_text(&args, &Released::default());
            assert_eq!(text, (free.to_string(), 1));
        }
        let mut stuck = ended;
        stuck.failed = vec!["a reason".to_string()];
        assert_eq!(released_text(&take(&[]), &stuck).1, 1);
        // The slot is still held, so the text must not say that it is free.
        stuck.ended.clear();
        assert_eq!(released_text(&take(&[2]), &stuck), (String::new(), 2));
    }

    /// Callers take the whole first line as the path.
    #[test]
    fn a_feature_shows_its_path_alone_on_the_first_line() {
        let made = Made {
            path: PathBuf::from("/p/features/feat+x"),
            branch: "feat/x".to_string(),
            commit: commit(),
        };
        assert_eq!(
            made_text(&made),
            format!("/p/features/feat+x\nbranch feat/x at commit {COMMIT}\n")
        );
    }

    /// A slot held by a take, a free one without a state, one locked by another tool, and one whose
    /// lease cannot be read. A take that holds a slot, and one without a record.
    fn rows() -> Listing {
        let slots = vec![
            SlotRow {
                slot: 1,
                path: PathBuf::from("/p/worktrees/slots/1"),
                lease: LeaseShown::Held("take t1, agent a, since x".to_string(), Some(7200)),
                last_take: Some("t1".to_string()),
                last_use: Some(NOW),
                target_bytes: 3_500_000,
                unusable: None,
            },
            SlotRow {
                slot: 2,
                path: PathBuf::from("/p/worktrees/slots/2"),
                lease: LeaseShown::Free,
                last_take: None,
                last_use: None,
                target_bytes: 0,
                unusable: None,
            },
            SlotRow {
                slot: 3,
                path: PathBuf::from("/p/worktrees/slots/3"),
                lease: LeaseShown::Held("another tool: by hand".to_string(), None),
                last_take: Some("t0".to_string()),
                last_use: Some(NOW),
                target_bytes: 0,
                unusable: Some("it is on `fix`".to_string()),
            },
            SlotRow {
                slot: 4,
                path: PathBuf::from("/p/worktrees/slots/4"),
                lease: LeaseShown::Unknown,
                last_take: None,
                last_use: None,
                target_bytes: 0,
                unusable: Some("its directory is gone".to_string()),
            },
        ];
        let takes = vec![
            TakeRow {
                take: "t1".to_string(),
                scratch: PathBuf::from("/p/worktrees/scratch/t1"),
                age: Some(90_000),
                leased: true,
            },
            TakeRow {
                take: "t2".to_string(),
                scratch: PathBuf::from("/p/worktrees/scratch/t2"),
                age: None,
                leased: false,
            },
        ];
        Listing {
            pool: PathBuf::from("/p/worktrees"),
            slots,
            takes,
        }
    }

    #[test]
    fn the_lines_of_list_show_each_slot_and_each_take() {
        let text = listing_text(&rows());
        assert!(text.ends_with('\n'));
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "4 slots and 2 takes, under /p/worktrees".to_string(),
                format!(
                    "slot 1  /p/worktrees/slots/1  leased by take t1, agent a, since x, 2 h ago  \
                     last take t1, last use {}  target 3 MB",
                    utc_time(NOW)
                ),
                "slot 2  /p/worktrees/slots/2  free  no slot state  target 0 MB".to_string(),
                format!(
                    "slot 3  /p/worktrees/slots/3  leased by another tool: by hand  last take t0, \
                     last use {}  target 0 MB",
                    utc_time(NOW)
                ),
                "        unusable: it is on `fix`".to_string(),
                "slot 4  /p/worktrees/slots/4  lease unknown  no slot state  target 0 MB"
                    .to_string(),
                "        unusable: its directory is gone".to_string(),
                "take t1  /p/worktrees/scratch/t1  1 d old  holds a lease".to_string(),
                "take t2  /p/worktrees/scratch/t2  no record".to_string(),
            ]
        );
    }

    /// A missing value is `null`, so that a script can tell it from a zero.
    #[test]
    fn the_json_of_list_holds_each_field() {
        let value = listing_json(&rows());
        assert_eq!(value["pool"], "/p/worktrees");
        let first = &value["slots"][0];
        assert_eq!(first["slot"], 1);
        assert_eq!(first["path"], "/p/worktrees/slots/1");
        assert_eq!(first["holder"], "take t1, agent a, since x");
        assert_eq!(first["lease_age_seconds"], 7200);
        assert_eq!(first["last_take"], "t1");
        assert_eq!(first["last_use"], NOW);
        assert_eq!(first["target_bytes"], 3_500_000);
        let free = &value["slots"][1];
        for key in ["holder", "lease_age_seconds", "last_take", "last_use"] {
            assert!(free[key].is_null(), "{key}: {free}");
        }
        assert!(value["slots"][2]["lease_age_seconds"].is_null());
        let unknown = &value["slots"][3];
        assert!(unknown["holder"].is_null(), "{unknown}");
        assert_eq!(unknown["unusable"], "its directory is gone");
        assert_eq!(value["takes"][0]["take"], "t1");
        assert_eq!(value["takes"][0]["scratch"], "/p/worktrees/scratch/t1");
        assert_eq!(value["takes"][0]["age_seconds"], 90_000);
        assert_eq!(value["takes"][0]["leased"], true);
        assert!(value["takes"][1]["age_seconds"].is_null());
    }

    #[test]
    fn a_prune_exits_1_where_a_slot_was_skipped() {
        let shown = |pruned: &Pruned| pruned_text(&unused_for(14), pruned);
        assert_eq!(
            shown(&Pruned::default()),
            ("nothing was unused for 14 days or more\n".to_string(), 0)
        );
        let slots_only = PruneArgs {
            slots_only: true,
            ..unused_for(14)
        };
        assert_eq!(
            pruned_text(&slots_only, &Pruned::default()).0,
            "no free slot was unused for 14 days or more\n"
        );
        let removed = Pruned {
            slots: vec![2],
            takes: vec!["t1".to_string()],
            ..Pruned::default()
        };
        assert_eq!(
            shown(&removed),
            ("removed slot 2\nremoved take t1\n".to_string(), 0)
        );
        let skipped = Pruned {
            skipped: vec![(3, "a reason".to_string())],
            ..Pruned::default()
        };
        assert_eq!(
            shown(&skipped),
            ("skipped slot 3: a reason\n".to_string(), 1)
        );
        let failed = Pruned {
            failed: vec!["a reason".to_string()],
            ..removed
        };
        assert_eq!(shown(&failed).1, 1);
        // Something was unused, so the text must not say that nothing was.
        let failed = Pruned {
            failed: failed.failed,
            ..Pruned::default()
        };
        assert_eq!(shown(&failed), (String::new(), 1));
    }

    #[test]
    fn a_dry_run_shows_what_would_go_with_its_size() {
        let scratch = PathBuf::from("/p/scratch/t1");
        let pruned = Pruned {
            planned: vec![
                Planned::Slot(1, 2_900_000),
                Planned::Take("t1".to_string(), Some((scratch, 5_500))),
                Planned::Take("t0".to_string(), None),
            ],
            ..Pruned::default()
        };
        assert_eq!(
            pruned_text(&unused_for(1), &pruned),
            (
                "would remove slot 1, 2 MB\n\
                 would remove take t1, 6 KB in /p/scratch/t1\n\
                 would remove take t0, whose scratch directory is already gone\n"
                    .to_string(),
                0
            )
        );
    }
}
