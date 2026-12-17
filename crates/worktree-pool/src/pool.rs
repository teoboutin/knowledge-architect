//! The pool of one clone on disk, under `<common>/klarch/`: where each slot, each slot state, each
//! take record, each scratch directory and the feature worktrees lie, and the files of the
//! pool's own state.
//!
//! Every path here is under git's common directory, which `common_dir` of the `git` library
//! answers or fails with git's reason, since a pool made elsewhere is a write in the wrong place,
//! per `design@worktree-pool@pool-location`.

use crate::agent::AgentEntry;
use crate::lease::{Holder, Lease};
use knowledge_architect_git::{common_dir, worktree_lock_holder};
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

/// Working files have a placement independent of the slot and take records.
struct WorkingPaths {
    slots: PathBuf,
    features: PathBuf,
    scratch: PathBuf,
}

impl WorkingPaths {
    fn legacy(metadata: &Path) -> Self {
        Self {
            slots: metadata.join("worktrees"),
            features: metadata.join("features"),
            scratch: metadata.join("scratch"),
        }
    }
}

/// The pool of the clone a project's root lies in.
pub(crate) struct Pool {
    /// The project's root, where git is asked.
    pub(crate) root: PathBuf,
    /// `<common>/klarch`.
    pub(crate) dir: PathBuf,
    working: WorkingPaths,
}

impl Pool {
    /// The pool of the clone `root` lies in; nothing is written.
    pub(crate) fn open(root: &Path) -> Result<Pool, String> {
        let common = common_dir(root).map_err(|e| {
            format!(
                "cannot find git's common directory from {}: {e}",
                root.display()
            )
        })?;
        let dir = common.join("klarch");
        Ok(Pool {
            root: root.to_path_buf(),
            working: WorkingPaths::legacy(&dir),
            dir,
        })
    }

    pub(crate) fn worktrees(&self) -> PathBuf {
        self.working.slots.clone()
    }

    /// `<common>/klarch/features`, where `feature` makes the feature worktrees: no slot, so no
    /// verb that reads `worktrees/` sees one.
    pub(crate) fn features(&self) -> PathBuf {
        self.working.features.clone()
    }

    pub(crate) fn slot_path(&self, n: u32) -> PathBuf {
        self.worktrees().join(n.to_string())
    }

    fn state_path(&self, n: u32) -> PathBuf {
        self.dir.join("slots").join(n.to_string())
    }

    fn take_path(&self, take: &str) -> PathBuf {
        self.dir.join("takes").join(take)
    }

    pub(crate) fn scratch_root(&self) -> PathBuf {
        self.working.scratch.clone()
    }

    pub(crate) fn scratch_of(&self, take: &str) -> PathBuf {
        self.scratch_root().join(take)
    }

    /// The numbers of the slots, ascending: each directory of `worktrees/` named by a number from 1
    /// that holds git's `.git` file. A directory without it is no slot yet, such as one a
    /// concurrent `take` has just created and not yet added.
    pub(crate) fn slots(&self) -> Result<Vec<u32>, String> {
        let mut slots: Vec<u32> = read_names(&self.worktrees())?
            .iter()
            .filter_map(|name| name.parse::<u32>().ok())
            .filter(|n| *n > 0 && self.slot_path(*n).join(".git").exists())
            .collect();
        slots.sort_unstable();
        Ok(slots)
    }

    /// The ids of every take the pool holds a scratch directory or a record of, ascending.
    pub(crate) fn takes(&self) -> Result<Vec<String>, String> {
        let mut takes = read_names(&self.scratch_root())?;
        takes.extend(read_names(&self.dir.join("takes"))?);
        takes.sort();
        takes.dedup();
        Ok(takes)
    }

    /// The lease of slot `n`, read from git's lock file of the slot.
    pub(crate) fn lease(&self, n: u32) -> Result<Option<Lease>, String> {
        let text = worktree_lock_holder(&self.slot_path(n))
            .map_err(|e| format!("cannot read the lease of slot {n}: {e}"))?;
        Ok(text.map(|text| match Holder::parse(&text) {
            Some(holder) => Lease::Pool(holder),
            None => Lease::Other(text),
        }))
    }

    /// The state of slot `n`; `None` where the file is missing or cannot be read as one.
    pub(crate) fn state(&self, n: u32) -> Option<SlotState> {
        SlotState::from_json(&read_json(&self.state_path(n))?)
    }

    pub(crate) fn write_state(&self, n: u32, state: &SlotState) -> Result<(), String> {
        write_json(&self.state_path(n), &state.to_json())
    }

    pub(crate) fn remove_state(&self, n: u32) -> Result<(), String> {
        remove_file(&self.state_path(n))
    }

    /// The record of take `take`; `None` where the file is missing or cannot be read as one.
    pub(crate) fn take_record(&self, take: &str) -> Option<TakeRecord> {
        TakeRecord::from_json(&read_json(&self.take_path(take))?)
    }

    pub(crate) fn write_take_record(&self, take: &str, record: &TakeRecord) -> Result<(), String> {
        write_json(&self.take_path(take), &record.to_json())
    }

    pub(crate) fn remove_take_record(&self, take: &str) -> Result<(), String> {
        remove_file(&self.take_path(take))
    }

    /// Whether any slot's lease is held by take `take`. A slot whose lease cannot be read counts
    /// as held, so that a caller that deletes on the answer deletes nothing it cannot judge.
    pub(crate) fn take_holds_a_lease(&self, take: &str) -> Result<bool, String> {
        for n in self.slots()? {
            match self.lease(n) {
                Ok(Some(Lease::Pool(holder))) if holder.take == take => return Ok(true),
                Ok(_) => {}
                Err(_) => return Ok(true),
            }
        }
        Ok(false)
    }
}

/// The names of the entries of `dir`, none where it does not exist.
fn read_names(dir: &Path) -> Result<Vec<String>, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot read {}: {e}", dir.display())),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        if let Some(name) = entry.file_name().to_str() {
            names.push(name.to_string());
        }
    }
    Ok(names)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(path, format!("{value:#}\n"))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn remove_file(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot remove {}: {e}", path.display())),
    }
}

/// The pool's own state of one slot: its last take id and kind, and the times of its last take and
/// its last release, in seconds since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SlotState {
    pub(crate) take: String,
    pub(crate) kind: Option<String>,
    pub(crate) taken: u64,
    pub(crate) released: Option<u64>,
}

impl SlotState {
    /// The slot's last use: the later of its two times.
    pub(crate) fn last_use(&self) -> u64 {
        self.released.map_or(self.taken, |r| r.max(self.taken))
    }

    fn to_json(&self) -> Value {
        json!({
            "take": self.take,
            "kind": self.kind,
            "taken": self.taken,
            "released": self.released,
        })
    }

    fn from_json(value: &Value) -> Option<SlotState> {
        Some(SlotState {
            take: value.get("take")?.as_str()?.to_string(),
            kind: value
                .get("kind")
                .and_then(Value::as_str)
                .map(str::to_string),
            taken: value.get("taken")?.as_u64()?,
            released: value.get("released").and_then(Value::as_u64),
        })
    }
}

/// The record of one take: its time, its commit, each agent with its kind and its slot, and the
/// time `release` ended its last lease, in seconds since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TakeRecord {
    pub(crate) time: u64,
    pub(crate) commit: String,
    pub(crate) agents: Vec<(AgentEntry, u32)>,
    pub(crate) released: Option<u64>,
}

impl TakeRecord {
    /// The time a take directory's age counts from: the end of its last lease, or the take's own
    /// time where no release was written.
    pub(crate) fn last_use(&self) -> u64 {
        self.released.map_or(self.time, |r| r.max(self.time))
    }

    fn to_json(&self) -> Value {
        let agents: Vec<Value> = self
            .agents
            .iter()
            .map(|(entry, slot)| json!({"agent": entry.name, "kind": entry.kind, "slot": slot}))
            .collect();
        json!({
            "time": self.time,
            "commit": self.commit,
            "agents": agents,
            "released": self.released,
        })
    }

    fn from_json(value: &Value) -> Option<TakeRecord> {
        let mut agents = Vec::new();
        for agent in value.get("agents")?.as_array()? {
            let entry = AgentEntry {
                name: agent.get("agent")?.as_str()?.to_string(),
                kind: agent
                    .get("kind")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            };
            let slot = u32::try_from(agent.get("slot")?.as_u64()?).ok()?;
            agents.push((entry, slot));
        }
        Some(TakeRecord {
            time: value.get("time")?.as_u64()?,
            commit: value.get("commit")?.as_str()?.to_string(),
            agents,
            released: value.get("released").and_then(Value::as_u64),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One checkout can take a slot and another list and release it. The scratch
    /// directory still belongs to the take after release.
    /// Mutation caught in `Pool::open` by giving `WorkingPaths::legacy` the caller’s
    /// root instead of the shared metadata directory.
    #[test]
    fn linked_take_and_principal_release_share_the_pool() {
        use crate::list::listing;
        use crate::release::{release_leases, ReleaseArgs};
        use crate::take::take_slots;
        use crate::test_support::{holder, Repo, NOW};
        use knowledge_architect_git::add_branch_worktree;

        let repo = Repo::new("one-pool");
        let outside = tempfile::TempDir::with_prefix("klarch-linked-").unwrap();
        let linked = outside.path().join("feature");
        add_branch_worktree(&repo.root(), &linked, "a-feature", &repo.head()).unwrap();
        let taken = take_slots(
            &linked,
            &repo.args(&["reader"], None),
            NOW,
            1,
            &mut Vec::new(),
        )
        .unwrap();
        let (metadata, slots, takes) = listing(&repo.root(), NOW).unwrap();
        assert_eq!(slots.len(), 1);
        assert_eq!(takes.len(), 1);
        assert_eq!(
            metadata.canonicalize().unwrap(),
            repo.pool_dir().canonicalize().unwrap()
        );
        assert_eq!(slots[0].path, metadata.join("worktrees/1"));
        assert_eq!(slots[0].path, taken.slots[0].path);
        assert_eq!(takes[0].scratch, metadata.join("scratch").join(&taken.take));
        assert_eq!(taken.slots[0].scratch, takes[0].scratch.join("reader"));
        assert_eq!(holder(&slots[0].path).unwrap().take, taken.take);
        assert_eq!(
            Pool::open(&linked).unwrap().features(),
            metadata.join("features")
        );
        let args = ReleaseArgs::Take {
            take: taken.take,
            slots: Vec::new(),
        };
        assert_eq!(release_leases(&repo.root(), &args, NOW).unwrap().len(), 1);
        assert!(holder(&slots[0].path).is_none());
        assert!(taken.slots[0].scratch.is_dir());
    }

    /// The claim: a slot whose lease cannot be read counts as held by any take, so `prune`, which
    /// deletes a take directory on the answer, deletes none it cannot judge. The lease is made
    /// unreadable as a directory where its file goes. Mutation checked, in `take_holds_a_lease`:
    /// `Err(_) => return Ok(true),` made `Err(_) => {}`; caught.
    #[test]
    fn a_lease_that_cannot_be_read_counts_as_held() {
        let repo = crate::test_support::Repo::new("unreadable-lease");
        let taken = repo.take(&["a"], crate::test_support::NOW).expect("a take");
        repo.release_all(&taken);
        let lock =
            knowledge_architect_git::git_path(&taken.slots[0].path, "locked").expect("a path");
        std::fs::create_dir(&lock).expect("a directory where the lock goes");
        let pool = Pool::open(&repo.root()).expect("the pool");
        assert!(pool
            .take_holds_a_lease("19700101-000000")
            .expect("an answer"));
    }

    /// The claim: a numbered directory of `worktrees/` that holds no `.git`, such as one a racing
    /// take created and has not yet added, is no slot. Mutation checked, in `Pool::slots`:
    /// `.filter(|n| *n > 0 && self.slot_path(*n).join(".git").exists())` made
    /// `.filter(|n| *n > 0)`; caught.
    #[test]
    fn a_directory_without_git_s_file_is_no_slot() {
        let repo = crate::test_support::Repo::new("no-slot-yet");
        repo.take(&["a"], crate::test_support::NOW).expect("a take");
        let pool = Pool::open(&repo.root()).expect("the pool");
        std::fs::create_dir(pool.slot_path(7)).expect("an empty numbered directory");
        assert_eq!(pool.slots().expect("the slots"), vec![1]);
    }
}
