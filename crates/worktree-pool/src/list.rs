//! `list`: each slot with its lease, its last take, kind and use, and the size of its `target/`;
//! each take directory with its age. It writes nothing.

use crate::output::outln;
use crate::pool::{Lease, Pool};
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
    pub(crate) last_kind: Option<String>,
    pub(crate) last_use: Option<u64>,
    pub(crate) target_bytes: u64,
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

/// Print the pool's directory, then each slot, its lease's holder and age, its last take, kind and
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
    outln!(
        "{} slots and {} takes, under {}",
        slots.len(),
        takes.len(),
        pool.display()
    );
    for s in &slots {
        let lease = match &s.lease {
            Some((holder, Some(secs))) => format!("leased by {holder}, {} ago", age(*secs)),
            Some((holder, None)) => format!("leased by {holder}"),
            None => "free".to_string(),
        };
        let last = match (&s.last_take, s.last_use) {
            (Some(take), Some(at)) => format!(
                "last take {take}, kind {}, last use {}",
                s.last_kind.as_deref().unwrap_or("none"),
                utc_time(at)
            ),
            _ => "no slot state".to_string(),
        };
        outln!(
            "slot {}  {}  {lease}  {last}  target {} MB",
            s.slot,
            s.path.display(),
            s.target_bytes / 1_000_000
        );
    }
    for t in &takes {
        let age = t
            .age
            .map_or("no record".to_string(), |a| format!("{} old", age(a)));
        let leased = if t.leased { "  holds a lease" } else { "" };
        outln!("take {}  {}  {age}{leased}", t.take, t.scratch.display());
    }
    Ok(ExitCode::SUCCESS)
}

/// The rows of the pool at `now`: its directory, its slots and its takes.
pub(crate) fn listing(
    root: &Path,
    now: u64,
) -> Result<(PathBuf, Vec<SlotRow>, Vec<TakeRow>), String> {
    let pool = Pool::open(root)?;
    let mut slots = Vec::new();
    for n in pool.slots()? {
        let path = pool.slot_path(n);
        let lease = pool.lease(n)?.map(|lease| match lease {
            Lease::Pool(h) => (h.shown(), Some(now.saturating_sub(h.time))),
            Lease::Other(text) => (format!("another tool: {}", text.trim()), None),
        });
        let state = pool.state(n);
        slots.push(SlotRow {
            slot: n,
            target_bytes: size_of(&path.join("target")),
            path,
            lease,
            last_take: state.as_ref().map(|s| s.take.clone()),
            last_kind: state.as_ref().and_then(|s| s.kind.clone()),
            last_use: state.as_ref().map(|s| s.last_use()),
        });
    }
    let mut takes = Vec::new();
    for take in pool.takes()? {
        takes.push(TakeRow {
            age: pool
                .take_record(&take)
                .map(|r| now.saturating_sub(r.last_use())),
            leased: pool.take_holds_a_lease(&take)?,
            scratch: pool.scratch_of(&take),
            take,
        });
    }
    Ok((pool.dir, slots, takes))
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
                "last_kind": s.last_kind,
                "last_use": s.last_use,
                "target_bytes": s.target_bytes,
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
fn size_of(dir: &Path) -> u64 {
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

    /// The claim: `list` shows each slot with its lease's holder and age, its last take and kind,
    /// and the size of its `target/`, and each take with whether it holds a lease, and, once
    /// released, its age from the end of its last lease. Mutation checked, in `listing`:
    /// `.map(|r| now.saturating_sub(r.last_use()))` made `.map(|r| now.saturating_sub(r.time))`;
    /// caught.
    #[test]
    fn list_shows_each_slot_and_each_take() {
        let repo = Repo::new("list");
        let first = repo.take(&["a=full"], NOW).expect("a take");
        write(&first.slots[0].path, "target/debug/b", "12345");
        let (_, slots, takes) = listing(&repo.root(), NOW + 7200).expect("a listing");
        assert_eq!(slots.len(), 1);
        let (holder, age) = slots[0].lease.clone().expect("leased");
        assert!(holder.contains("agent a"), "{holder}");
        assert_eq!(age, Some(7200));
        assert_eq!(slots[0].last_kind.as_deref(), Some("full"));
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
}
