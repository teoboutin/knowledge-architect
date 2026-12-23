//! One pool per clone. Git's common directory holds lease metadata and the
//! principal checkout holds new working files. See `design@worktree-pool@pool-location`.

use crate::agent::AgentEntry;
use crate::lease::{Holder, Lease};
use knowledge_architect_git::{common_dir, registered_worktrees, worktree_lock_holder};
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
    fn current(principal: &Path) -> Self {
        let base = principal.join(".knowledge-architect/worktrees");
        Self {
            slots: base.join("slots"),
            features: base.join("features"),
            scratch: base.join("scratch"),
        }
    }

    fn legacy(metadata: &Path) -> Self {
        Self {
            slots: metadata.join("worktrees"),
            features: metadata.join("features"),
            scratch: metadata.join("scratch"),
        }
    }
}

/// The registered slots of a pool, in ascending order.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Slots {
    /// The slots a take can consider and a prune can judge.
    pub(crate) usable: Vec<u32>,
    /// Each slot in an unexpected state, with what is wrong. Its lease can still be read and ended.
    /// Nothing resets or removes it.
    pub(crate) unusable: Vec<(u32, String)>,
}

impl Slots {
    pub(crate) fn numbers(&self) -> Vec<u32> {
        let mut all: Vec<u32> = self.unusable.iter().map(|(n, _)| *n).collect();
        all.extend(&self.usable);
        all.sort_unstable();
        all
    }
}

/// The pool of the clone a project's root lies in.
pub(crate) struct Pool {
    /// The project's root, where git is asked.
    pub(crate) root: PathBuf,
    /// `<common>/klarch`.
    pub(crate) dir: PathBuf,
    principal: PathBuf,
    working: WorkingPaths,
    legacy: WorkingPaths,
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
        let principal = registered_worktrees(root)
            .map_err(|e| format!("cannot list worktrees: {e}"))?
            .principal;
        let working = WorkingPaths::current(&principal);
        let legacy = WorkingPaths::legacy(&dir);
        let parent = principal.join(".knowledge-architect");
        for path in [
            &dir,
            &parent,
            &parent.join("worktrees"),
            &working.slots,
            &working.features,
            &working.scratch,
            &legacy.slots,
            &legacy.features,
            &legacy.scratch,
        ] {
            plain_directory(path)?;
        }
        for records in [dir.join("slots"), dir.join("takes")] {
            if plain_directory(&records)? {
                for name in read_names(&records)? {
                    unredirected(&records.join(name))?;
                }
            }
        }
        Ok(Pool {
            root: root.to_path_buf(),
            principal,
            legacy,
            working,
            dir,
        })
    }

    pub(crate) fn require_allocation(&self) -> Result<(), String> {
        const RULE: &str = "/.knowledge-architect/worktrees/";
        let root = &self.principal;
        if !knowledge_architect_git::anchored_ignore_rule(root, RULE)
            .map_err(|e| format!("cannot check {}: {e}", root.display()))?
        {
            return Err(format!(
                "add {RULE} to {} before allocating working files",
                root.join(".gitignore").display()
            ));
        }
        self.require_untracked()
    }

    pub(crate) fn require_untracked(&self) -> Result<(), String> {
        if let Some(path) = knowledge_architect_git::indexed_under(
            &self.principal,
            Path::new(".knowledge-architect/worktrees"),
        )
        .map_err(|e| format!("cannot check tracked files: {e}"))?
        {
            return Err(format!(
                "the pool contains a tracked file: {}",
                path.display()
            ));
        }
        Ok(())
    }

    pub(crate) fn reserve_take(&self, id: &str) -> Result<bool, String> {
        if unredirected(&self.take_path(id))?.is_some() {
            return Ok(false);
        }
        reserve(&self.legacy.scratch, id)
    }

    /// Even a missing old directory can retain a registration. Keep it
    /// separate from the current layout until Git forgets the old path.
    pub(crate) fn legacy_numbers(&self) -> Result<std::collections::BTreeSet<u32>, String> {
        let registry = registered_worktrees(&self.root).map_err(|e| e.to_string())?;
        Ok(registry
            .linked
            .iter()
            .filter(|r| r.path.parent() == Some(&self.legacy.slots))
            .filter_map(|r| r.path.file_name()?.to_str()?.parse().ok())
            .collect())
    }

    pub(crate) fn reserve_slot(&self, n: u32) -> Result<bool, String> {
        reserve(&self.legacy.slots, &n.to_string())
    }

    /// The number reservation persists after prune. The second marker goes
    /// away with this particular worktree's Git administration directory.
    pub(crate) fn mark_slot(&self, n: u32) -> Result<(), String> {
        let marker = slot_marker(&self.slot_path(n), n)?;
        use std::io::Write;
        std::fs::File::create_new(&marker)
            .and_then(|mut file| file.write_all(RESERVED))
            .map_err(|e| format!("cannot mark slot {n} at {}: {e}", marker.display()))
    }

    pub(crate) fn verify_owner(&self, path: &Path, n: u32) -> Result<(), String> {
        if path.parent() == Some(&self.legacy.slots) {
            if self.state(n).is_none() {
                return Err(format!("legacy slot {n} has no readable slot state"));
            }
            return Ok(());
        }
        require_reservation(&slot_marker(path, n)?)
    }

    pub(crate) fn reserve_feature(&self, name: &str) -> Result<bool, String> {
        reserve(&self.legacy.features, name)
    }

    pub(crate) fn legacy_features(&self) -> &Path {
        &self.legacy.features
    }

    pub(crate) fn worktrees(&self) -> PathBuf {
        self.working.slots.clone()
    }

    /// New feature worktrees live separately from numbered slots.
    pub(crate) fn features(&self) -> PathBuf {
        self.working.features.clone()
    }

    pub(crate) fn slot_path(&self, n: u32) -> PathBuf {
        let old = self.legacy.slots.join(n.to_string());
        if old.is_dir() {
            old
        } else {
            self.worktrees().join(n.to_string())
        }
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
        let old = self.legacy.scratch.join(take);
        if old.is_dir() {
            old
        } else {
            self.scratch_root().join(take)
        }
    }

    /// Visit only registered detached slots. A concurrent creator can hold a
    /// directory before Git registers it. Its number stays occupied on disk.
    ///
    /// One slot in an unexpected state leaves the others usable, per
    /// `design@worktree-pool@take-resets-slot`.
    pub(crate) fn slots(&self) -> Result<Slots, String> {
        let mut slots = Slots::default();
        // A take can finish between opening the pool and reading its take record.
        // Discover registrations after that read before deciding to delete scratch.
        let registry =
            registered_worktrees(&self.root).map_err(|e| format!("cannot list worktrees: {e}"))?;
        let mut seen = std::collections::BTreeSet::new();
        for row in &registry.linked {
            let legacy = row.path.parent() == Some(&self.legacy.slots);
            if !legacy && row.path.parent() != Some(&self.working.slots) {
                continue;
            }
            let Some(n) = row
                .path
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };
            let name = n.to_string();
            let other = if legacy {
                unredirected(&self.working.slots.join(&name))?.is_some()
            } else {
                legacy_directory(&self.legacy.slots.join(&name))?
            };
            if n == 0 || other || !seen.insert(n) || row.path.file_name() != Some(name.as_ref()) {
                return Err(format!("ambiguous slot number at {}", row.path.display()));
            }
            let judge = || -> Result<bool, String> {
                if !plain_directory(&row.path)? {
                    if row.locked {
                        return Err(format!(
                            "its directory {0} is gone and git still holds its lease. \
                             `git worktree remove -f -f {0}` makes git forget it",
                            row.path.display()
                        ));
                    }
                    return Ok(false);
                }
                if let Some(branch) = &row.branch {
                    // Whoever reads this may be another agent. Detaching a slot under its holder
                    // would send the holder's next commit to no branch.
                    let advice = if matches!(self.lease(n), Ok(None)) {
                        "`git switch --detach` there makes it usable again. The branch stays, and \
                         the next take discards what is not committed"
                    } else {
                        "Leave it to the agent that holds it"
                    };
                    return Err(format!(
                        "{} is on `{}`, and a slot has to be detached. {advice}",
                        row.path.display(),
                        String::from_utf8_lossy(branch)
                    ));
                }
                if row.prunable {
                    return Err(format!("git finds no worktree at {}", row.path.display()));
                }
                if !legacy {
                    require_reservation(&self.legacy.slots.join(&name))?;
                }
                row.verify(self.dir.parent().expect("metadata has a parent"))
                    .map_err(|e| format!("cannot verify {}: {e}", row.path.display()))?;
                Ok(true)
            };
            match judge() {
                Ok(true) => slots.usable.push(n),
                Ok(false) => {}
                Err(why) => slots.unusable.push((n, why)),
            }
        }
        slots.usable.sort_unstable();
        slots.unusable.sort_unstable();
        Ok(slots)
    }

    /// The ids of every take the pool holds a scratch directory or a record of, ascending.
    ///
    /// Anything in the scratch root that the pool did not make is left out, whatever its name, so
    /// `prune` never deletes it and it stops no verb.
    pub(crate) fn takes(&self) -> Result<Vec<String>, String> {
        let (mut takes, foreign): (Vec<String>, Vec<String>) = read_names(&self.scratch_root())?
            .into_iter()
            .partition(|take| {
                plain_directory(&self.working.scratch.join(take)).is_ok()
                    && require_reservation(&self.legacy.scratch.join(take)).is_ok()
            });
        for name in read_names(&self.legacy.scratch)? {
            if legacy_directory(&self.legacy.scratch.join(&name))? {
                if unredirected(&self.working.scratch.join(&name))?.is_some() {
                    return Err(format!("ambiguous scratch directory for take {name}"));
                }
                takes.push(name);
            }
        }
        takes.extend(read_names(&self.dir.join("takes"))?);
        takes.retain(|take| !foreign.contains(take));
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
        crate::parse_take_id(take).ok()?;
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
        Ok(self.slots_hold_lease(&self.slots()?.numbers(), take))
    }

    fn slots_hold_lease(&self, slots: &[u32], take: &str) -> bool {
        for &n in slots {
            match self.lease(n) {
                Ok(Some(Lease::Pool(holder))) if holder.take == take => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
        false
    }
}

// Older binaries reserve names with create_dir. An exclusive file blocks that
// operation even when two versions start together. Keep the reservation across
// reuse. Concurrent new binaries arbitrate with create_dir at the current path.
const RESERVED: &[u8] = b"klarch: reserved in principal checkout\n";

fn reserve(root: &Path, name: &str) -> Result<bool, String> {
    use std::io::Write;
    let path = root.join(name);
    std::fs::create_dir_all(root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    match std::fs::File::create_new(&path) {
        Ok(mut f) => f
            .write_all(RESERVED)
            .map(|()| true)
            .map_err(|e| format!("cannot reserve {}: {e}", path.display())),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            Ok(!legacy_directory(&path)? && reserved(&path))
        }
        // Windows reports access denied for exclusive file creation
        // over a directory. Only a verified old directory explains
        // that collision. Keep real permission failures visible.
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied && legacy_directory(&path)? => {
            Ok(false)
        }
        Err(e) => Err(format!("cannot reserve {}: {e}", path.display())),
    }
}

fn slot_marker(path: &Path, n: u32) -> Result<PathBuf, String> {
    knowledge_architect_git::git_path(path, &format!("klarch-slot-{n}")).map_err(|e| e.to_string())
}

fn reserved(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|bytes| bytes == RESERVED)
}

fn require_reservation(path: &Path) -> Result<(), String> {
    if unredirected(path)?.is_some_and(|meta| meta.is_file() && meta.len() == RESERVED.len() as u64)
        && reserved(path)
    {
        Ok(())
    } else {
        Err(format!("missing pool reservation at {}", path.display()))
    }
}

fn legacy_directory(path: &Path) -> Result<bool, String> {
    let Some(meta) = unredirected(path)? else {
        return Ok(false);
    };
    if meta.is_dir() {
        return Ok(true);
    }
    if meta.is_file()
        && meta.len() <= RESERVED.len() as u64
        && std::fs::read(path).is_ok_and(|bytes| RESERVED.starts_with(&bytes))
    {
        // A concurrent creator may still be writing its reservation.
        return Ok(false);
    }
    Err(format!("unexpected file at {}", path.display()))
}

/// A missing directory can be created. Never follow a redirected working root.
pub(crate) fn plain_directory(path: &Path) -> Result<bool, String> {
    match unredirected(path)? {
        None => Ok(false),
        Some(meta) if meta.is_dir() => Ok(true),
        Some(_) => Err(format!("{} must be a plain directory", path.display())),
    }
}

fn unredirected(path: &Path) -> Result<Option<std::fs::Metadata>, String> {
    let metadata = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot inspect {}: {e}", path.display())),
    };
    #[cfg(windows)]
    let redirected = {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    };
    #[cfg(not(windows))]
    let redirected = metadata.is_symlink();
    if redirected {
        return Err(format!(
            "{} must not be a symlink or reparse point",
            path.display()
        ));
    }
    Ok(Some(metadata))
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
    if !unredirected(path).ok()??.is_file() {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    unredirected(path)?;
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
    /// Mutation caught by deriving the working paths from the caller’s root.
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
        assert_eq!(slots[0].path, repo.working_dir().join("slots/1"));
        assert_eq!(slots[0].path, taken.slots[0].path);
        assert_eq!(
            takes[0].scratch,
            repo.working_dir().join("scratch").join(&taken.take)
        );
        assert_eq!(taken.slots[0].scratch, takes[0].scratch.join("reader"));
        assert_eq!(holder(&slots[0].path).unwrap().take, taken.take);
        assert_eq!(
            Pool::open(&linked).unwrap().features(),
            repo.working_dir().join("features")
        );
        let args = ReleaseArgs::Take {
            take: taken.take,
            slots: Vec::new(),
        };
        assert_eq!(release_leases(&repo.root(), &args, NOW).unwrap().len(), 1);
        assert!(holder(&slots[0].path).is_none());
        assert!(taken.slots[0].scratch.is_dir());
    }

    /// A prune that opened the pool before a new take must see the lease
    /// before it removes the take's scratch. The fixture failed with the registry
    /// cached at open. Mutation caught by passing no slots to `slots_hold_lease`.
    #[test]
    fn a_later_take_keeps_its_scratch() {
        use crate::test_support::{Repo, NOW};
        let repo = Repo::new("fresh-registry");
        let pool = Pool::open(&repo.root()).unwrap();
        let taken = repo.take(&["a"], NOW).unwrap();
        assert!(pool.take_record(&taken.take).is_some());
        assert!(pool.take_holds_a_lease(&taken.take).unwrap());
    }

    /// The claim: a slot whose lease cannot be read counts as held by any take, so `prune`, which
    /// deletes a take directory on the answer, deletes none it cannot judge. The lease is made
    /// unreadable as a directory where its file goes. Mutation checked, in `slots_hold_lease`:
    /// `Err(_) => return true,` made `Err(_) => {}`; caught.
    #[test]
    fn a_lease_that_cannot_be_read_counts_as_held() {
        let repo = crate::test_support::Repo::new("unreadable-lease");
        let taken = repo.take(&["a"], crate::test_support::NOW).expect("a take");
        repo.release_all(&taken);
        let lock =
            knowledge_architect_git::git_path(&taken.slots[0].path, "locked").expect("a path");
        let pool = Pool::open(&repo.root()).expect("the pool");
        let slots = pool.slots().unwrap().numbers();
        std::fs::create_dir(&lock).expect("a directory where the lock goes");
        assert!(pool.slots_hold_lease(&slots, "19700101-000000"));
        assert_ne!(pool.take_holds_a_lease("19700101-000000").ok(), Some(false));
    }

    /// Mutation caught in `Pool::slots` by ignoring `row.branch.is_some()`.
    /// A checkout on a branch must never be treated as a reusable detached slot.
    #[test]
    fn branch_in_slot_directory_is_left_alone() {
        use crate::test_support::{Repo, NOW};
        let repo = Repo::new("occupied-slot");
        let pool = Pool::open(&repo.root()).unwrap();
        let slot = pool.slot_path(1);
        knowledge_architect_git::add_branch_worktree(&repo.root(), &slot, "live", &repo.head())
            .unwrap();
        let note = slot.join("notes");
        std::fs::write(&note, "kept").unwrap();
        let taken = repo.take(&["a"], NOW).unwrap();
        assert_eq!(crate::test_support::slot_numbers(&taken), [2]);
        assert_eq!(std::fs::read_to_string(note).unwrap(), "kept");
        assert_eq!(
            repo.head(),
            knowledge_architect_git::commit_of(&repo.root(), "live").unwrap()
        );
    }

    /// An agent switches its slot to a branch. That once stopped every verb for every other agent.
    /// The slot is reported, its lease still ends, prune leaves it alone, and it serves again once
    /// it is detached.
    #[test]
    fn a_slot_switched_to_a_branch_stops_no_other_slot() {
        use crate::test_support::{slot_numbers, Repo, NOW};
        let repo = Repo::new("switched-slot");
        let first = repo.take(&["a", "b"], NOW).unwrap();
        let slot = first.slots[0].path.clone();
        let switch = |args: &[&str]| {
            knowledge_architect_git::git(&slot)
                .args(args.iter().copied())
                .output()
                .unwrap();
        };
        switch(&["switch", "--quiet", "-c", "fix"]);

        let mut warnings = Vec::new();
        let second = repo.take_warned(&["c"], NOW, &mut warnings).unwrap();
        assert_eq!(slot_numbers(&second), [3]);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        // Its holder still works there, so nobody else is told to detach it.
        assert!(warnings[0].contains("Leave it"), "{warnings:?}");
        assert!(!warnings[0].contains("--detach"), "{warnings:?}");

        let (_, rows, _) = crate::list::listing(&repo.root(), NOW).unwrap();
        let said: Vec<_> = rows
            .iter()
            .map(|r| (r.slot, r.unusable.is_some()))
            .collect();
        assert_eq!(said, [(1, true), (2, false), (3, false)]);
        assert!(rows[0].lease.is_some());

        // The holder's report stays while it works, even with its other slot released.
        let report = first.slots[0].scratch.join("report.md");
        std::fs::write(&report, "the only copy").unwrap();
        knowledge_architect_git::unlock_worktree(&first.slots[1].path).unwrap();
        let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 5).unwrap();
        assert!(!pruned.takes.contains(&first.take), "{:?}", pruned.takes);
        assert_eq!(pruned.slots, [2]);
        assert!(report.is_file());

        knowledge_architect_git::unlock_worktree(&slot).unwrap();
        let (_, rows, _) = crate::list::listing(&repo.root(), NOW).unwrap();
        let why = rows[0].unusable.as_deref().unwrap();
        assert!(why.contains("git switch --detach"), "{why}");
        repo.release_all(&second);
        let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 10).unwrap();
        assert_eq!(pruned.slots, [3]);
        assert_eq!(pruned.skipped.len(), 1);
        assert!(slot.is_dir());

        switch(&["switch", "--quiet", "--detach"]);
        assert_eq!(slot_numbers(&repo.take(&["d"], NOW + 20).unwrap()), [1]);
    }

    /// Someone deletes a leased slot's directory to free disk space. Other takes still work and
    /// end, `list` shows it, and the refusal to end its own lease says how to make git forget it.
    #[test]
    fn a_leased_slot_whose_directory_is_gone_says_how_to_forget_it() {
        use crate::release::{release_leases, ReleaseArgs};
        use crate::test_support::{slot_numbers, Repo, NOW};
        let repo = Repo::new("gone-slot");
        let gone = repo.take(&["a"], NOW).unwrap();
        let other = repo.take(&["b"], NOW + 1).unwrap();
        let path = gone.slots[0].path.clone();
        std::fs::remove_dir_all(&path).unwrap();

        let (_, rows, _) = crate::list::listing(&repo.root(), NOW + 2).unwrap();
        assert!(rows[0].unusable.is_some());
        assert!(rows[1].unusable.is_none());
        let release = |take: &str| {
            let args = ReleaseArgs::Take {
                take: take.to_string(),
                slots: Vec::new(),
            };
            release_leases(&repo.root(), &args, NOW + 3)
        };
        assert_eq!(release(&other.take).unwrap().len(), 1);
        let why = release(&gone.take).unwrap_err();
        assert!(why.contains("git worktree remove -f -f"), "{why}");

        knowledge_architect_git::git(&repo.root())
            .args(["worktree", "remove", "-f", "-f"])
            .args([&path])
            .output()
            .unwrap();
        assert_eq!(
            slot_numbers(&repo.take(&["c", "d"], NOW + 4).unwrap()),
            [2, 1]
        );
    }

    /// Someone unpacks a file into the scratch root. The pool did not make it, so no verb stops at
    /// it and prune deletes neither it nor what a record of the same name would point to.
    #[test]
    fn what_the_pool_did_not_make_in_scratch_is_left_alone() {
        use crate::test_support::{Repo, NOW};
        let repo = Repo::new("stray-scratch");
        repo.release_all(&repo.take(&["a"], NOW).unwrap());
        let pool = Pool::open(&repo.root()).unwrap();
        let stray = pool.scratch_root().join("20260101-000000");
        std::fs::create_dir(&stray).unwrap();
        std::fs::write(stray.join("notes"), "kept").unwrap();
        let record = TakeRecord {
            time: 1,
            commit: repo.head(),
            agents: Vec::new(),
            released: Some(1),
        };
        pool.write_take_record("20260101-000000", &record).unwrap();
        repo.release_all(&repo.take(&["b"], NOW + 1).unwrap());
        crate::list::listing(&repo.root(), NOW).unwrap();
        let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 10).unwrap();
        assert_eq!(pruned.takes.len(), 2, "{:?}", pruned.takes);
        assert_eq!(
            std::fs::read_to_string(stray.join("notes")).unwrap(),
            "kept"
        );
    }

    /// Mutation caught by dropping the plain directory check in `Pool::open`.
    /// The pool must refuse a redirected scratch root before allocating a take.
    #[cfg(unix)]
    #[test]
    fn redirected_scratch_is_not_used() {
        use crate::test_support::{dir_names, Repo, NOW};
        let repo = Repo::new("redirected-scratch");
        let pool = Pool::open(&repo.root()).unwrap();
        let outside = tempfile::TempDir::with_prefix("klarch-unrelated-").unwrap();
        let scratch = pool.scratch_root();
        std::fs::create_dir_all(scratch.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(outside.path(), &scratch).unwrap();
        let error = repo.take(&["a"], NOW).unwrap_err();
        assert!(error.contains("symlink"), "{error}");
        assert!(dir_names(outside.path()).is_empty());
    }

    /// Mutation caught by removing the record check in `Pool::open`.
    /// A redirected state file cannot turn a release into a write outside the pool.
    #[cfg(unix)]
    #[test]
    fn redirected_slot_state_blocks_release_before_unlocking() {
        use crate::release::{release_leases, ReleaseArgs};
        use crate::test_support::{holder, Repo, NOW};
        let repo = Repo::new("redirected-state");
        let taken = repo.take(&["a"], NOW).unwrap();
        let state = repo.pool_dir().join("slots/1");
        let other = repo.root().join("unrelated");
        std::fs::rename(&state, &other).unwrap();
        let before = std::fs::read(&other).unwrap();
        std::os::unix::fs::symlink(&other, &state).unwrap();
        let args = ReleaseArgs::Take {
            take: taken.take,
            slots: Vec::new(),
        };
        assert!(release_leases(&repo.root(), &args, NOW + 1).is_err());
        assert_eq!(std::fs::read(&other).unwrap(), before);
        assert!(holder(&taken.slots[0].path).is_some());
    }

    /// Mutation caught by seeding `Pool::slots` with every numbered directory.
    /// An independent repository at a numbered path is outside the clone's registry.
    /// Its directory still occupies the number for exclusive creation.
    #[test]
    fn unregistered_directory_is_reserved_and_untouched() {
        use crate::test_support::{slot_numbers, Repo, NOW};
        let repo = Repo::new("unregistered-slot");
        let pool = Pool::open(&repo.root()).unwrap();
        let occupied = pool.slot_path(1);
        std::fs::create_dir_all(&occupied).unwrap();
        knowledge_architect_git::init_repository(&occupied).unwrap();
        let note = occupied.join("notes");
        std::fs::write(&note, "kept").unwrap();
        let taken = repo.take(&["a"], NOW).unwrap();
        assert_eq!(slot_numbers(&taken), [2]);
        assert_eq!(
            Pool::open(&repo.root()).unwrap().slots().unwrap().numbers(),
            [2]
        );
        assert_eq!(std::fs::read_to_string(note).unwrap(), "kept");
    }

    /// The claim: a numbered directory of `worktrees/` that holds no `.git`, such as one a racing
    /// take created and has not yet added, is no slot. A registry scan excludes it
    /// together with the occupied directory of the preceding test. The same mutation
    /// of `Pool::slots` was caught here too.
    #[test]
    fn a_directory_without_git_s_file_is_no_slot() {
        let repo = crate::test_support::Repo::new("no-slot-yet");
        repo.take(&["a"], crate::test_support::NOW).expect("a take");
        let pool = Pool::open(&repo.root()).expect("the pool");
        std::fs::create_dir(pool.slot_path(7)).expect("an empty numbered directory");
        assert_eq!(
            Pool::open(&repo.root())
                .unwrap()
                .slots()
                .expect("the slots")
                .numbers(),
            vec![1]
        );
    }
}

#[cfg(test)]
mod placement;
