//! `list`: each slot with its lease, its last take and use, and the size of its `target/`;
//! each take directory with its age. It writes nothing.

use crate::lease::Lease;
use crate::output::outln;
use crate::pool::Pool;
use crate::time::{age, now, utc_time};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worktree list` lists.
#[derive(Clone, Debug, Default)]
pub struct ListArgs {
    /// Print one JSON object, with a `slots` array and a `takes` array, rather than lines.
    pub json: bool,
}

/// One slot as `list` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SlotRow {
    pub(crate) slot: u32,
    pub(crate) path: PathBuf,
    /// The lease's holder as it reads, and its age in seconds where the pool wrote it.
    pub(crate) lease: Option<(String, Option<u64>)>,
    pub(crate) last_take: Option<String>,
    pub(crate) last_use: Option<u64>,
    pub(crate) target_bytes: u64,
    /// Why no take can use the slot, where something is wrong with it.
    pub(crate) unusable: Option<String>,
}

/// One take directory as `list` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TakeRow {
    pub(crate) take: String,
    pub(crate) scratch: PathBuf,
    /// Seconds since its last use, where its record says.
    pub(crate) age: Option<u64>,
    pub(crate) leased: bool,
}

/// Print the pool's directory, then each slot, its lease's holder and age, its last take and
/// use, and the size of its `target/`, then each take directory with its age and whether its take
/// holds a lease; with `json`, one object, `{"pool", "slots": [...], "takes": [...]}`. Every path is
/// absolute, as the system writes it.
///
/// Exit 0, a pool with no slot included.
///
/// # Errors
///
/// An `Err`, the command could not run, where `root` lies in no repository, `GIT_INDEX_FILE` is
/// set, or a directory of the pool or a lease cannot be read.
pub fn list(root: &Path, args: &ListArgs) -> Result<ExitCode, String> {
    let now = now();
    let (pool, slots, takes) = listing(root, now)?;
    if args.json {
        outln!("{}", listing_json(&pool, &slots, &takes));
        return Ok(ExitCode::SUCCESS);
    }
    for line in listing_lines(&pool, &slots, &takes) {
        outln!("{line}");
    }
    Ok(ExitCode::SUCCESS)
}

/// The lines `list` prints without `json`: the pool's directory with the counts, then one line per
/// slot and one per take.
fn listing_lines(pool: &Path, slots: &[SlotRow], takes: &[TakeRow]) -> Vec<String> {
    let mut lines = vec![format!(
        "{} slots and {} takes, under {}",
        slots.len(),
        takes.len(),
        pool.display()
    )];
    for s in slots {
        let lease = match &s.lease {
            Some((holder, Some(secs))) => format!("leased by {holder}, {} ago", age(*secs)),
            Some((holder, None)) => format!("leased by {holder}"),
            None => "free".to_string(),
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
    lines
}

/// The rows of the pool at `now`: the directory that holds the slots and scratch directories, then
/// its slots and its takes.
pub(crate) fn listing(
    root: &Path,
    now: u64,
) -> Result<(PathBuf, Vec<SlotRow>, Vec<TakeRow>), String> {
    let pool = Pool::open(root)?;
    let names = pool.takes()?;
    let mut active = std::collections::BTreeSet::new();
    let mut slots = Vec::new();
    let known = pool.slots()?;
    // The project's build lies under its own directory where the project is in a subdirectory.
    let prefix = knowledge_architect_git::worktree_prefix(root)
        .map_err(|e| format!("cannot ask git where {} lies: {e}", root.display()))?;
    for n in known.numbers() {
        let path = pool.slot_path(n);
        let unusable = known
            .unusable
            .iter()
            .find(|(at, _)| *at == n)
            .map(|(_, why)| why.clone());
        let lease = match pool.lease(n) {
            Ok(lease) => lease.map(|lease| match lease {
                Lease::Pool(h) => {
                    let shown = h.shown();
                    active.insert(h.take);
                    (shown, Some(now.saturating_sub(h.time)))
                }
                Lease::Other(text) => (format!("another tool: {}", text.trim()), None),
            }),
            // A slot in an unexpected state can have no lease to read. The row says what is wrong.
            Err(why) if unusable.is_some() => Some((why, None)),
            Err(why) => return Err(why),
        };
        // What a take or a prune would refuse of a free slot.
        let unusable = match (&unusable, &lease) {
            (None, None) => crate::unrecorded::verify_slot(&pool, n).err(),
            _ => unusable,
        };
        let state = pool.state(n);
        slots.push(SlotRow {
            slot: n,
            target_bytes: size_of(&path.join(&prefix).join("target")),
            path,
            lease,
            last_take: state.as_ref().map(|s| s.take.clone()),
            last_use: state.as_ref().map(|s| s.last_use()),
            unusable,
        });
    }
    let mut takes = Vec::new();
    for take in names {
        takes.push(TakeRow {
            age: pool
                .take_record(&take)
                .map(|r| now.saturating_sub(r.last_use())),
            leased: active.contains(&take),
            scratch: pool.scratch_of(&take),
            take,
        });
    }
    Ok((pool.working, slots, takes))
}

fn listing_json(pool: &Path, slots: &[SlotRow], takes: &[TakeRow]) -> Value {
    let slots: Vec<Value> = slots
        .iter()
        .map(|s| {
            json!({
                "slot": s.slot,
                "path": s.path.to_string_lossy(),
                "holder": s.lease.as_ref().map(|(h, _)| h),
                "lease_age_seconds": s.lease.as_ref().and_then(|(_, a)| *a),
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

/// The bytes of the files under `dir`, links not followed; what cannot be read counts nothing.
pub(crate) fn size_of(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(t) if t.is_dir() => size_of(&entry.path()),
            Ok(t) if t.is_file() => entry.metadata().map_or(0, |m| m.len()),
            _ => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    /// Two slots, one leased by a take of the pool and one free with no state, another leased by
    /// another tool, and two takes, one with a record and a lease and one with neither.
    fn rows() -> (Vec<SlotRow>, Vec<TakeRow>) {
        let slots = vec![
            SlotRow {
                slot: 1,
                path: PathBuf::from("/p/worktrees/slots/1"),
                lease: Some(("take t1, agent a, since x".to_string(), Some(7200))),
                last_take: Some("t1".to_string()),
                last_use: Some(NOW),
                target_bytes: 3_500_000,
                unusable: None,
            },
            SlotRow {
                slot: 2,
                path: PathBuf::from("/p/worktrees/slots/2"),
                lease: None,
                last_take: None,
                last_use: None,
                target_bytes: 0,
                unusable: None,
            },
            SlotRow {
                slot: 3,
                path: PathBuf::from("/p/worktrees/slots/3"),
                lease: Some(("another tool: by hand".to_string(), None)),
                last_take: Some("t0".to_string()),
                last_use: Some(NOW),
                target_bytes: 0,
                unusable: Some("it is on `fix`".to_string()),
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
        (slots, takes)
    }

    /// The claim: the lines of `list` give the counts and the pool, then per slot its lease with
    /// its age, or "free", or another tool's lock without an age, its last take and use or
    /// "no slot state", and its target in MB, then per take its age or "no record" and whether it
    /// holds a lease. Mutations checked, in `listing_lines`: `Some((holder, Some(secs))) =>
    /// format!("leased by {holder}, {} ago", age(*secs)),` made `Some((holder, Some(_secs))) =>
    /// format!("leased by {holder}"),`; caught. `if t.leased { "  holds a lease" } else { "" }`
    /// made `if t.leased { "" } else { "" }`; caught.
    #[test]
    fn the_lines_of_list_show_each_slot_and_each_take() {
        let (slots, takes) = rows();
        let lines = listing_lines(Path::new("/p/worktrees"), &slots, &takes);
        assert_eq!(
            lines,
            vec![
                "3 slots and 2 takes, under /p/worktrees".to_string(),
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
                "take t1  /p/worktrees/scratch/t1  1 d old  holds a lease".to_string(),
                "take t2  /p/worktrees/scratch/t2  no record".to_string(),
            ]
        );
    }

    /// The claim: `list --json` is one object holding the pool, each slot with its holder, the
    /// lease's age, its last take and use and its target's bytes, and each take with its
    /// scratch, its age and whether it holds a lease, a missing value as `null`. Mutation checked,
    /// in `listing_json`: `"lease_age_seconds": s.lease.as_ref().and_then(|(_, a)| *a),` made
    /// `"lease_age_seconds": None::<u64>,`; caught.
    #[test]
    fn the_json_of_list_holds_each_field() {
        let (slots, takes) = rows();
        let value = listing_json(Path::new("/p/worktrees"), &slots, &takes);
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
        assert_eq!(value["takes"][0]["take"], "t1");
        assert_eq!(value["takes"][0]["scratch"], "/p/worktrees/scratch/t1");
        assert_eq!(value["takes"][0]["age_seconds"], 90_000);
        assert_eq!(value["takes"][0]["leased"], true);
        assert!(value["takes"][1]["age_seconds"].is_null());
    }

    /// Mutation caught by setting the `leased` field to false.
    /// The claim: `list` shows each slot with its lease's holder and age, its last take
    /// and the size of its `target/`, and each take with whether it holds a lease, and, once
    /// released, its age from the end of its last lease. Mutation checked, in `listing`:
    /// `.map(|r| now.saturating_sub(r.last_use()))` made `.map(|r| now.saturating_sub(r.time))`;
    /// caught.
    #[test]
    fn list_shows_each_slot_and_each_take() {
        let repo = Repo::new("list");
        let first = repo.take(&["a"], NOW).expect("a take");
        write(&first.slots[0].path, "target/debug/b", "12345");
        let (_, slots, takes) = listing(&repo.root(), NOW + 7200).expect("a listing");
        assert_eq!(slots.len(), 1);
        let (holder, age) = slots[0].lease.clone().expect("leased");
        assert!(holder.contains("agent a"), "{holder}");
        assert_eq!(age, Some(7200));
        assert_eq!(slots[0].target_bytes, 5);
        assert_eq!(takes.len(), 1);
        assert!(takes[0].leased);
        repo.release_all(&first);
        let mut record = crate::pool::Pool::open(&repo.root())
            .expect("the pool")
            .take_record(&first.take)
            .expect("the record");
        record.released = Some(NOW + 3600);
        crate::pool::Pool::open(&repo.root())
            .expect("the pool")
            .write_take_record(&first.take, &record)
            .expect("written");
        let (_, _, takes) = listing(&repo.root(), NOW + 7200).expect("a listing");
        assert_eq!(takes[0].age, Some(3600));
        assert!(!takes[0].leased);
    }

    /// A free slot that a take would refuse says so, and a project in a subdirectory shows the size
    /// of its own build.
    #[test]
    fn list_shows_a_slot_no_take_can_use_and_the_build_of_a_nested_project() {
        let repo = Repo::with_files("list-nested", &[("sub/.gitignore", "/target/\n")]);
        let project = repo.root().join("sub");
        let args = repo.args(&["a"], None);
        let taken = crate::take::take_slots(&project, &args, NOW, &mut Vec::new()).unwrap();
        write(&taken.slots[0].target, "b", "12345");
        repo.release_all(&taken);
        let row = || listing(&project, NOW).expect("a listing").1.remove(0);
        assert_eq!(row().target_bytes, 5);
        assert_eq!(row().unusable, None);
        let lock = knowledge_architect_git::git_path(&taken.slots[0].path, "index.lock").unwrap();
        std::fs::write(lock, "").unwrap();
        assert!(row().unusable.expect("a reason").contains("index.lock"));
    }
}
