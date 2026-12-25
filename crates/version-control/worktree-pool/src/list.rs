//! `list` shows each slot and each take. It writes nothing.

use crate::lease::Lease;
use crate::output::outln;
use crate::pool::Pool;
use crate::time::{age, now, utc_time};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The arguments of [`list`].
#[derive(Clone, Debug, Default)]
pub struct ListArgs {
    /// Print one JSON object in place of lines.
    pub json: bool,
}

/// A slot as `list` shows it. [`listing_lines`] and [`listing_json`] name the fields by hand, so
/// add a new one there too. The same holds for [`TakeRow`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SlotRow {
    pub(crate) slot: u32,
    pub(crate) path: PathBuf,
    pub(crate) lease: LeaseShown,
    pub(crate) last_take: Option<String>,
    pub(crate) last_use: Option<u64>,
    pub(crate) target_bytes: u64,
    /// Why no take can use the slot.
    pub(crate) unusable: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LeaseShown {
    Free,
    /// The holder, and the age of the lease in seconds if a take wrote it.
    Held(String, Option<u64>),
    /// It cannot be read, which only an unusable slot may have.
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TakeRow {
    pub(crate) take: String,
    pub(crate) scratch: PathBuf,
    /// Seconds since its last lease ended, or since the take while it still holds one. `None`
    /// without a record.
    pub(crate) age: Option<u64>,
    pub(crate) leased: bool,
}

/// Print the directory of the pool. Then print for each slot its holder and the age of the lease,
/// its last take and use, and the size of its build, and for each take its scratch directory, its
/// age and whether it holds a lease. With `json`, print one object, `{"pool", "slots": [...],
/// "takes": [...]}`. Every path is absolute. The `holder` of a slot is `null` if it is free, and also
/// if its lease cannot be read. In that case `unusable` is set.
///
/// Returns exit 0, also for an empty pool.
///
/// # Errors
///
/// `root` lies in no repository, `GIT_INDEX_FILE` is set, a directory of the pool is a link, or a
/// directory or a lease cannot be read.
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

fn listing_lines(pool: &Path, slots: &[SlotRow], takes: &[TakeRow]) -> Vec<String> {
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
    lines
}

/// The pool's directory, its slots and its takes, at the time `now`.
pub(crate) fn listing(
    root: &Path,
    now: u64,
) -> Result<(PathBuf, Vec<SlotRow>, Vec<TakeRow>), String> {
    let pool = Pool::open(root)?;
    let names = pool.takes()?;
    let mut active = std::collections::BTreeSet::new();
    let mut slots = Vec::new();
    let known = pool.slots()?;
    // The project can lie in a subdirectory of its repository, with its `target/` there.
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
            Ok(None) => LeaseShown::Free,
            Ok(Some(Lease::Pool(h))) => {
                let shown = h.shown();
                active.insert(h.take);
                LeaseShown::Held(shown, Some(now.saturating_sub(h.time)))
            }
            Ok(Some(Lease::Other(text))) => {
                LeaseShown::Held(format!("another tool: {}", text.trim()), None)
            }
            // There may be no lease to read, and `unusable` says why.
            Err(_) if unusable.is_some() => LeaseShown::Unknown,
            Err(why) => return Err(why),
        };
        // A take asks this of a free slot too, and would skip it.
        let unusable = match (&unusable, &lease) {
            (None, LeaseShown::Free) => crate::unrecorded::verify_slot(&pool, n).err(),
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

/// The size of the files under `dir`. Links are not followed, and what cannot be read counts
/// nothing.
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

    /// A slot held by a take, a free one without a state, one locked by another tool, and one whose
    /// lease cannot be read. A take that holds a slot, and one without a record.
    fn rows() -> (Vec<SlotRow>, Vec<TakeRow>) {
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
        (slots, takes)
    }

    #[test]
    fn the_lines_of_list_show_each_slot_and_each_take() {
        let (slots, takes) = rows();
        let lines = listing_lines(Path::new("/p/worktrees"), &slots, &takes);
        assert_eq!(
            lines,
            vec![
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
        let unknown = &value["slots"][3];
        assert!(unknown["holder"].is_null(), "{unknown}");
        assert_eq!(unknown["unusable"], "its directory is gone");
        assert_eq!(value["takes"][0]["take"], "t1");
        assert_eq!(value["takes"][0]["scratch"], "/p/worktrees/scratch/t1");
        assert_eq!(value["takes"][0]["age_seconds"], 90_000);
        assert_eq!(value["takes"][0]["leased"], true);
        assert!(value["takes"][1]["age_seconds"].is_null());
    }

    /// The age has to be the one that `prune` compares, which counts from the end of the last lease
    /// and not from the take.
    #[test]
    fn list_shows_each_slot_and_each_take() {
        let repo = Repo::new("list");
        let first = repo.take(&["a"], NOW).expect("a take");
        write(&first.slots[0].path, "target/debug/b", "12345");
        let (_, slots, takes) = listing(&repo.root(), NOW + 7200).expect("a listing");
        assert_eq!(slots.len(), 1);
        let LeaseShown::Held(holder, age) = &slots[0].lease else {
            panic!("not leased: {:?}", slots[0]);
        };
        assert!(holder.contains("agent a"), "{holder}");
        assert_eq!(*age, Some(7200));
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

    /// A free slot that a take would skip says so, or its owner would wonder why new ones are made.
    /// The project lies in a subdirectory, and the size is that of its own build.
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
