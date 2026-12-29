//! `list` shows each slot and each take. It changes nothing in the pool.

use crate::lease::Lease;
use crate::pool::Pool;
use crate::time::now;
use crate::turn::Turn;
use std::path::{Path, PathBuf};

/// What the pool holds. The renderer names the fields of [`SlotRow`] and [`TakeRow`] by hand, once as
/// lines and once as JSON, so add a new one there too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    /// The directory of the pool. Every path of a listing is absolute.
    pub pool: PathBuf,
    /// By number.
    pub slots: Vec<SlotRow>,
    /// By id, and so by age.
    pub takes: Vec<TakeRow>,
}

/// One slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRow {
    /// Its number.
    pub slot: u32,
    /// Its checkout.
    pub path: PathBuf,
    /// Who holds it.
    pub lease: LeaseShown,
    /// The last take that used it.
    pub last_take: Option<String>,
    /// When it was last taken or released, in seconds since 1970.
    pub last_use: Option<u64>,
    /// The size of its build.
    pub target_bytes: u64,
    /// Why no take can use the slot.
    pub unusable: Option<String>,
}

/// Who holds a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseShown {
    /// Nobody.
    Free,
    /// The holder, and the age of the lease in seconds if a take wrote it.
    Held(String, Option<u64>),
    /// It cannot be read, which only an unusable slot may have.
    Unknown,
}

/// One take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakeRow {
    /// Its id.
    pub take: String,
    /// The directory that holds the scratch directories of its agents.
    pub scratch: PathBuf,
    /// Seconds since its last lease ended, or since the take while it still holds one. `None`
    /// without a record.
    pub age: Option<u64>,
    /// Whether it still holds a slot.
    pub leased: bool,
}

/// Read what the pool holds. It changes nothing there.
///
/// # Errors
///
/// `root` lies in no repository, `GIT_INDEX_FILE` is set, a directory of the pool is a link, or a
/// directory or a lease cannot be read.
pub fn list(root: &Path) -> Result<Listing, String> {
    listing(root, now())
}

/// [`list`] at the time `now`.
pub(crate) fn listing(root: &Path, now: u64) -> Result<Listing, String> {
    let turn = Turn::wait(root);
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
            target_bytes: 0,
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
    // Measuring large builds takes seconds, and nobody has to wait for that.
    drop(turn);
    for row in &mut slots {
        row.target_bytes = size_of(&row.path.join(&prefix).join("target"));
    }
    Ok(Listing {
        pool: pool.working,
        slots,
        takes,
    })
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

    /// The age has to be the one that `prune` compares, which counts from the end of the last lease
    /// and not from the take.
    #[test]
    fn list_shows_each_slot_and_each_take() {
        let repo = Repo::new("list");
        let first = repo.take(&["a"], NOW).expect("a take");
        write(&first.slots[0].path, "target/debug/b", "12345");
        let Listing { slots, takes, .. } = listing(&repo.root(), NOW + 7200).expect("a listing");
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
        let Listing { takes, .. } = listing(&repo.root(), NOW + 7200).expect("a listing");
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
        let row = || listing(&project, NOW).expect("a listing").slots.remove(0);
        assert_eq!(row().target_bytes, 5);
        assert_eq!(row().unusable, None);
        let lock = knowledge_architect_git::git_path(&taken.slots[0].path, "index.lock").unwrap();
        std::fs::write(lock, "").unwrap();
        assert!(row().unusable.expect("a reason").contains("index.lock"));
    }
}
