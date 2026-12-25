//! Where everything of the pool lies, which slots are ours, and the files that say who used what.
//! The places and their reasons are in `design@worktree-pool@pool-location`.
//!
//! The records under `<common>/klarch` outlive a program, so another version may read them. Write a
//! new field in `to_json`, which the compiler does not ask for, and make it optional in
//! `from_json`. If it is required, a slot or a take from before the update counts as one without a
//! record, and `prune` leaves it.

use crate::lease::{Holder, Lease};
use knowledge_architect_git::{common_dir, registered_worktrees, worktree_lock_holder};
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

/// The slots that Git has registered, each list in ascending order.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Slots {
    /// Detached checkouts at their places. A take still asks [`crate::unrecorded::verify_slot`]
    /// whether the pool made one.
    pub(crate) usable: Vec<u32>,
    /// Slots with something wrong, and what it is. Nothing resets or removes them. A lease on one
    /// can still be ended, unless its directory is gone.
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

/// The pool of one clone, the same from every worktree of it.
pub(crate) struct Pool {
    /// The project's root as the caller gave it. Git runs there.
    pub(crate) root: PathBuf,
    /// `<common>/klarch`.
    pub(crate) dir: PathBuf,
    /// The clone's first checkout, whichever one the command runs in.
    principal: PathBuf,
    /// The pool's directory, `path@agent-config@worktrees/` in the principal checkout.
    pub(crate) working: PathBuf,
}

impl Pool {
    /// Find the pool of the clone that `root` lies in. It writes nothing.
    ///
    /// It refuses if one of the pool's own directories or records is a link, since we write and
    /// delete through them. Add a new directory of the pool to the list here.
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
        let parent = principal.join(".knowledge-architect");
        let working = parent.join("worktrees");
        for path in [
            &dir,
            &parent,
            &working,
            &working.join("slots"),
            &working.join("features"),
            &working.join("scratch"),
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
            working,
            dir,
        })
    }

    /// Refuse unless the principal checkout ignores the pool and tracks nothing in it. Call it
    /// before the first write of a command that puts files there.
    ///
    /// `klarch init` and `klarch setup` write the same rule, from `WORKTREES_RULE` in
    /// `path@model@src/phases.rs`. Change both.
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

    /// Refuse if the principal checkout tracks a file in the pool. Such a file is the project's,
    /// and a reset or a prune would delete it.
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

    /// Mark the worktree of slot `n` as made by the pool. The mark lies in the worktree's private
    /// Git directory and goes away with it, so a checkout that someone puts at the same path later
    /// is not taken for a slot.
    pub(crate) fn mark_slot(&self, n: u32) -> Result<(), String> {
        let marker = slot_marker(&self.slot_path(n), n)?;
        std::fs::File::create_new(&marker)
            .map(|_| ())
            .map_err(|e| format!("cannot mark slot {n} at {}: {e}", marker.display()))
    }

    /// Refuse unless [`Pool::mark_slot`] has marked the worktree at `path` as slot `n`.
    pub(crate) fn verify_owner(&self, path: &Path, n: u32) -> Result<(), String> {
        if unredirected(&slot_marker(path, n)?)?.is_some_and(|meta| meta.is_file()) {
            Ok(())
        } else {
            Err(format!(
                "{0} was not made by the pool, or its take was interrupted or still runs, so its \
                 contents are left alone. Once you have made sure that nobody needs them, `git \
                 worktree remove {0}` removes it",
                path.display()
            ))
        }
    }

    pub(crate) fn worktrees(&self) -> PathBuf {
        self.working.join("slots")
    }

    /// The directory of the feature worktrees.
    pub(crate) fn features(&self) -> PathBuf {
        self.working.join("features")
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
        self.working.join("scratch")
    }

    pub(crate) fn scratch_of(&self, take: &str) -> PathBuf {
        self.scratch_root().join(take)
    }

    /// The slots that Git has registered. One with something wrong leaves the others usable, per
    /// `design@worktree-pool@take-resets-slot`.
    ///
    /// A directory that Git does not list is left out, and still keeps its number from being used.
    /// A take that is making a slot has one for a moment. A free slot whose directory is gone is
    /// left out as well, and a take can make it again under its number.
    pub(crate) fn slots(&self) -> Result<Slots, String> {
        let mut slots = Slots::default();
        // Ask Git at each call. If `open` kept the list, a prune would not see the slots of a take
        // that began after it opened the pool, and could delete the scratch directories of its
        // agents.
        let registry =
            registered_worktrees(&self.root).map_err(|e| format!("cannot list worktrees: {e}"))?;
        for row in &registry.linked {
            if row.path.parent() != Some(&self.worktrees()) {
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
            // `01` is a number too, but not a name that the pool gives.
            if n == 0 || row.path.file_name() != Some(n.to_string().as_ref()) {
                continue;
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
                    // Another agent may read this. If it detached a slot that someone holds, the
                    // holder's next commit would be on no branch.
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

    /// The ids of all takes that have a scratch directory or a record, in ascending order. An entry
    /// with another name in the scratch directory is someone's own and is left out.
    pub(crate) fn takes(&self) -> Result<Vec<String>, String> {
        let mut takes = read_names(&self.scratch_root())?;
        takes.extend(read_names(&self.dir.join("takes"))?);
        takes.retain(|take| crate::parse_take_id(take).is_ok());
        takes.sort();
        takes.dedup();
        Ok(takes)
    }

    /// The lease on slot `n`, or `None` if it is free.
    pub(crate) fn lease(&self, n: u32) -> Result<Option<Lease>, String> {
        let text = worktree_lock_holder(&self.slot_path(n))
            .map_err(|e| format!("cannot read the lease of slot {n}: {e}"))?;
        Ok(text.map(|text| match Holder::parse(&text) {
            Some(holder) => Lease::Pool(holder),
            None => Lease::Other(text),
        }))
    }

    /// What we know of the use of slot `n`. `None` if the file is missing or cannot be read.
    pub(crate) fn state(&self, n: u32) -> Option<SlotState> {
        SlotState::from_json(&read_json(&self.state_path(n))?)
    }

    pub(crate) fn write_state(&self, n: u32, state: &SlotState) -> Result<(), String> {
        write_json(&self.state_path(n), &state.to_json())
    }

    pub(crate) fn remove_state(&self, n: u32) -> Result<(), String> {
        remove_file(&self.state_path(n))
    }

    /// The record of `take`. `None` if the file is missing or cannot be read.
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

    /// Whether `take` still holds a slot. A lease that cannot be read counts as one of its own,
    /// since `prune` deletes the scratch directory of a take that holds none.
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

fn slot_marker(path: &Path, n: u32) -> Result<PathBuf, String> {
    knowledge_architect_git::git_path(path, &format!("klarch-slot-{n}")).map_err(|e| e.to_string())
}

/// Whether there is a directory at `path`. `false` means that nothing is there. Anything else is
/// refused, a link included, so that we never write or delete behind one.
pub(crate) fn plain_directory(path: &Path) -> Result<bool, String> {
    match unredirected(path)? {
        None => Ok(false),
        Some(meta) if meta.is_dir() => Ok(true),
        Some(_) => Err(format!("{} must be a plain directory", path.display())),
    }
}

/// What is at `path`, or `None` for nothing. A link is refused, and on Windows every other reparse
/// point. No test runs the code for Windows, per
/// `issue@worktree-pool@the-guard-on-redirected-directories-was-never-run-on-windows`.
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

/// The names in `dir`, or none if it does not exist. A name that is not UTF-8 is left out, since
/// nothing of the pool has one.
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

/// The last use of a slot. Times are in seconds since the Unix epoch. Before you add a field, read
/// the introduction of this file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SlotState {
    pub(crate) take: String,
    pub(crate) taken: u64,
    pub(crate) released: Option<u64>,
}

impl SlotState {
    /// When a take last leased the slot or a release freed it, whichever is later.
    pub(crate) fn last_use(&self) -> u64 {
        self.released.map_or(self.taken, |r| r.max(self.taken))
    }

    fn to_json(&self) -> Value {
        json!({
            "take": self.take,
            "taken": self.taken,
            "released": self.released,
        })
    }

    fn from_json(value: &Value) -> Option<SlotState> {
        Some(SlotState {
            take: value.get("take")?.as_str()?.to_string(),
            taken: value.get("taken")?.as_u64()?,
            released: value.get("released").and_then(Value::as_u64),
        })
    }
}

/// What a take was given, and since when it holds nothing. `released` is the time when its last
/// lease ended. Times are in seconds since the Unix epoch. Before you add a field, read the
/// introduction of this file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TakeRecord {
    pub(crate) time: u64,
    pub(crate) commit: String,
    pub(crate) agents: Vec<(String, u32)>,
    pub(crate) released: Option<u64>,
}

impl TakeRecord {
    /// When the last lease of the take ended, or when the take was made if that is not recorded.
    pub(crate) fn last_use(&self) -> u64 {
        self.released.map_or(self.time, |r| r.max(self.time))
    }

    fn to_json(&self) -> Value {
        let agents: Vec<Value> = self
            .agents
            .iter()
            .map(|(agent, slot)| json!({"agent": agent, "slot": slot}))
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
            let name = agent.get("agent")?.as_str()?.to_string();
            let slot = u32::try_from(agent.get("slot")?.as_u64()?).ok()?;
            agents.push((name, slot));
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

    /// A session in a feature worktree takes a slot, and another in the principal checkout lists
    /// and releases it. If the paths came from the directory a command runs in, each would have a
    /// pool.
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
        let taken =
            take_slots(&linked, &repo.args(&["reader"], None), NOW, &mut Vec::new()).unwrap();
        let (directory, slots, takes) = listing(&repo.root(), NOW).unwrap();
        assert_eq!(slots.len(), 1);
        assert_eq!(takes.len(), 1);
        assert_eq!(
            directory.canonicalize().unwrap(),
            repo.working_dir().canonicalize().unwrap()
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
        assert_eq!(
            release_leases(&repo.root(), &args, NOW, &mut Vec::new())
                .unwrap()
                .len(),
            1
        );
        assert!(holder(&slots[0].path).is_none());
        assert!(taken.slots[0].scratch.is_dir());
    }

    /// A prune has opened the pool when a take begins. It must still see the new lease. Otherwise
    /// it deletes the scratch directory of an agent at work.
    #[test]
    fn a_later_take_keeps_its_scratch() {
        use crate::test_support::{Repo, NOW};
        let repo = Repo::new("fresh-registry");
        let pool = Pool::open(&repo.root()).unwrap();
        let taken = repo.take(&["a"], NOW).unwrap();
        assert!(pool.take_record(&taken.take).is_some());
        assert!(pool.take_holds_a_lease(&taken.take).unwrap());
    }

    /// `prune` asks this before it deletes a scratch directory. A directory in place of the lock
    /// file makes the lease unreadable.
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

    /// Someone put a worktree on a branch where slot 1 would go. No take may reset it.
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

    /// An agent switches its slot to a branch. The other slots still work, the lease can be ended,
    /// and `prune` leaves the slot alone. It can be taken again once it is detached.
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
        assert!(matches!(rows[0].lease, crate::list::LeaseShown::Held(..)));

        // The holder's report stays while it works, even with its other slot released.
        let report = first.slots[0].scratch.join("report.md");
        std::fs::write(&report, "the only copy").unwrap();
        knowledge_architect_git::unlock_worktree(&first.slots[1].path).unwrap();
        let pruned =
            crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 5)
                .unwrap();
        assert!(!pruned.takes.contains(&first.take), "{:?}", pruned.takes);
        assert_eq!(pruned.slots, [2]);
        assert!(report.is_file());

        knowledge_architect_git::unlock_worktree(&slot).unwrap();
        let (_, rows, _) = crate::list::listing(&repo.root(), NOW).unwrap();
        let why = rows[0].unusable.as_deref().unwrap();
        assert!(why.contains("git switch --detach"), "{why}");
        repo.release_all(&second);
        let pruned =
            crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 10)
                .unwrap();
        assert_eq!(pruned.slots, [3]);
        assert_eq!(pruned.skipped.len(), 1);
        assert!(slot.is_dir());

        switch(&["switch", "--quiet", "--detach"]);
        assert_eq!(slot_numbers(&repo.take(&["d"], NOW + 20).unwrap()), [1]);
    }

    /// Someone deletes the directory of a leased slot to free disk space. Other takes still work
    /// and end. The refusal to release this one says how to make Git forget it.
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
        assert_eq!(rows[0].lease, crate::list::LeaseShown::Unknown);
        assert!(rows[0].unusable.is_some());
        assert!(rows[1].unusable.is_none());
        let release = |take: &str| {
            let args = ReleaseArgs::Take {
                take: take.to_string(),
                slots: Vec::new(),
            };
            release_leases(&repo.root(), &args, NOW + 3, &mut Vec::new())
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

    /// Someone keeps directories of their own in the scratch directory. Nothing refuses because of
    /// them, and `prune` leaves them, even one whose name is a take id, since no record goes with
    /// it.
    #[test]
    fn what_the_pool_did_not_make_in_scratch_is_left_alone() {
        use crate::test_support::{Repo, NOW};
        let repo = Repo::new("stray-scratch");
        repo.release_all(&repo.take(&["a"], NOW).unwrap());
        let root = Pool::open(&repo.root()).unwrap().scratch_root();
        let strays = [root.join("notes"), root.join("20260101-000000")];
        for stray in &strays {
            std::fs::create_dir(stray).unwrap();
        }
        repo.release_all(&repo.take(&["b"], NOW + 1).unwrap());
        crate::list::listing(&repo.root(), NOW).unwrap();
        let pruned =
            crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 10)
                .unwrap();
        assert_eq!(pruned.takes.len(), 2, "{:?}", pruned.takes);
        assert!(strays.iter().all(|stray| stray.is_dir()));
    }

    /// The scratch directory is a link. A take that followed it would write into a stranger's
    /// directory.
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

    /// The state file of a slot is a link. A release that followed it would overwrite a file
    /// outside the pool. The refusal comes before the lease ends.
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
        assert!(release_leases(&repo.root(), &args, NOW + 1, &mut Vec::new()).is_err());
        assert_eq!(std::fs::read(&other).unwrap(), before);
        assert!(holder(&taken.slots[0].path).is_some());
    }

    /// A repository of its own lies where slot 1 would go. Git does not list it, so it is no slot.
    /// A take leaves it alone and uses the next number.
    #[test]
    fn unregistered_directory_is_untouched() {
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

    /// A take that runs at the same time has created the directory of its slot and not added it
    /// yet.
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
