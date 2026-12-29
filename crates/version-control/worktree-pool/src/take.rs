//! `take` leases a slot to each agent, resets it to one commit, and gives the agent a scratch
//! directory. What it may delete in a slot, and why it checks the result, is
//! `design@worktree-pool@take-resets-slot`.
//!
//! [`take_slots`] first asks the questions that can refuse the take, before it writes anything. A
//! step that you add after its first write has to end in [`abandon`] when it fails, or the slots
//! stay leased under an id that nobody received.

use crate::agent::parse_agent;
use crate::lease::{Holder, Lease, STALE_LEASE_SECONDS};
use crate::pool::{Pool, SlotState, TakeRecord};
use crate::target_rule::require_target_ignored;
use crate::time::{now, take_id_base};
use crate::turn::Turn;
use crate::unrecorded::verify_slot;
use crate::Warned;
use knowledge_architect_git::{
    add_detached_worktree, clean_slot, commit_of, lock_worktree, reset_detached_slot, tracked_at,
    unlock_worktree, ObjectId,
};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// The arguments of [`take`].
#[derive(Clone, Debug, Default)]
pub struct TakeArgs {
    /// The agents, at least one and none twice. A name has to satisfy [`crate::parse_agent`].
    pub agents: Vec<String>,
    /// The commit for every slot, as any revision that Git reads. `None` means the HEAD of the
    /// worktree that `root` lies in.
    pub at: Option<String>,
}

/// What one agent received. The renderer names the fields by hand, once as a line and once as JSON,
/// so add a new one there too. Every path is absolute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leased {
    /// The agent's name.
    pub agent: String,
    /// The number of its slot.
    pub slot: u32,
    /// The slot's checkout.
    pub path: PathBuf,
    /// The project's `target/` in the slot. The build of an earlier holder may be in it.
    pub target: PathBuf,
    /// The agent's scratch directory.
    pub scratch: PathBuf,
}

/// What a take leased.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The id for [`crate::release`].
    pub take: String,
    /// The commit in every slot.
    pub commit: ObjectId,
    /// In the order in which the agents were named.
    pub slots: Vec<Leased>,
}

/// Lease a slot to each agent of `args`, all at one commit. The caller has to end the leases with
/// the take id. [`crate::render::take`] does that if it cannot print the id.
///
/// Everything an earlier holder left in a slot is deleted, except for the build in `target/`, and
/// commits on its detached HEAD are lost too. Only a submodule that it checked out is not reset, per
/// `issue@worktree-pool@a-submodule-in-a-slot-is-not-reset`.
///
/// Each scratch directory is new, and no take deletes one. It is an empty Git repository with a
/// `Cargo.toml` that opens an empty workspace, so that neither `git add` nor `cargo new` changes
/// the principal checkout from it. A `cargo` command for a package of the project refuses there.
///
/// There is a warning for each lease older than 24 hours, with its holder, and one for each slot
/// that is skipped, with the reason. Another warning says if the lease of such a slot stayed. The
/// reason of a failure can point to one of them.
///
/// # Errors
///
/// Nothing was written if:
///
/// - `args.agents` is empty, names an agent twice or holds a name that [`crate::parse_agent`]
///   refuses
/// - `root` lies in no repository, or `GIT_INDEX_FILE` is set
/// - `args.at`, or HEAD, names no commit
/// - neither the project's ignore files in `root` nor the clone's `.git/info/exclude` ignore
///   `target/`, or the commit tracks files in it
/// - the `.gitignore` of the principal checkout has no rule for the pool, or a file in the pool is
///   tracked or a directory of it is a link
///
/// The take began and its leases were ended again if the following happened. The error or a warning
/// names each lease that stayed.
///
/// - a new slot is skipped, for the reason in the warning
/// - Git cannot add a slot, or a file of the pool cannot be read or written
///
/// What was deleted from the slots until then does not come back.
pub fn take(root: &Path, args: &TakeArgs) -> Warned<Taken> {
    Warned::collect(|warnings| take_slots(root, args, now(), warnings))
}

/// The `Cargo.toml` in each scratch directory, per
/// `design@worktree-pool@scratch-holds-a-workspace-of-its-own`. It names the resolver, since a
/// workspace without a package otherwise gets the oldest one. `"3"` would need Cargo 1.84.
const SCRATCH_WORKSPACE: &str = "[workspace]\nresolver = \"2\"\n";

const BUILD_VISIBLE: &str = "build output could be tracked as project work";

/// [`take`] at the time `now`.
pub(crate) fn take_slots(
    root: &Path,
    args: &TakeArgs,
    now: u64,
    warnings: &mut Vec<String>,
) -> Result<Taken, String> {
    if args.agents.is_empty() {
        return Err("name at least one agent to take a slot for".to_string());
    }
    let mut names = HashSet::new();
    for agent in &args.agents {
        parse_agent(agent)?;
        if !names.insert(agent.as_str()) {
            return Err(format!(
                "the agent `{}` is named twice: each agent of a take gets a slot and a scratch \
                 directory of its own, named by the agent",
                agent
            ));
        }
    }
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(
            "GIT_INDEX_FILE is set, so the checkout and the clean of a slot would run against an \
             index no commit of the slot records: run `take` without the variable. Nothing was \
             written."
                .to_string(),
        );
    }
    let revision = args.at.as_deref().unwrap_or("HEAD");
    let commit = commit_of(root, revision)
        .map_err(|e| format!("cannot resolve `{revision}` to a commit: {e}"))?;
    let _turn = Turn::wait(root);
    let pool = Pool::open(root)?;
    // The project can lie in a subdirectory of its repository. Its `target/` is then below that
    // directory, in `root` and in every slot.
    let prefix = require_target_ignored(root, BUILD_VISIBLE)?;
    // A slot keeps its build from one take to the next, and files of the commit would mix with it.
    // Ask before we touch a slot, since the slots are not at fault.
    if tracked_at(root, &commit, "target").map_err(|e| e.to_string())? {
        return Err(format!(
            "the commit {commit} tracks files under {prefix}target/, where a slot keeps its build. \
             Examine that commit in a worktree of its own. Nothing was written."
        ));
    }
    pool.require_allocation()?;
    // For its refusal alone. A directory of takes that cannot be read stops us before we write.
    pool.takes()?;
    warn_about_slots(&pool, now, warnings)?;

    // The first write. From here on, `abandon` has to end a take that fails.
    let take = new_take_id(&pool, now)?;
    let mut leased: Vec<(String, u32)> = Vec::new();
    let to = ResetTo {
        commit: &commit,
        prefix: &prefix,
    };
    let result = lease_all(&pool, &take, &to, &args.agents, now, &mut leased, warnings);
    if let Err(why) = result {
        let leases = abandon(&pool, &take, &commit, &leased, now);
        return Err(format!("{why}{leases}"));
    }

    let finish = || -> Result<Vec<Leased>, String> {
        let mut slots = Vec::new();
        for (agent, n) in &leased {
            let scratch = pool.scratch_of(&take).join(agent);
            std::fs::create_dir(&scratch)
                .map_err(|e| format!("cannot create {}: {e}", scratch.display()))?;
            let manifest = scratch.join("Cargo.toml");
            std::fs::write(&manifest, SCRATCH_WORKSPACE)
                .map_err(|e| format!("cannot write {}: {e}", manifest.display()))?;
            // Git run here would otherwise act on the principal checkout, per
            // `design@worktree-pool@git-stays-in-scratch`. The empty template leaves out the sample
            // hooks.
            knowledge_architect_git::git(&scratch)
                .args(["init", "-q", "--initial-branch=main", "--template="])
                .output()
                .map_err(|e| format!("cannot make a repository in {}: {e}", scratch.display()))?;
            pool.write_state(
                *n,
                &SlotState {
                    take: take.clone(),
                    taken: now,
                    released: None,
                },
            )?;
            let path = pool.slot_path(*n);
            slots.push(Leased {
                agent: agent.clone(),
                slot: *n,
                target: path.join(&prefix).join("target"),
                path,
                scratch,
            });
        }
        pool.write_take_record(
            &take,
            &TakeRecord {
                time: now,
                commit: commit.to_string(),
                agents: leased.clone(),
                released: None,
            },
        )?;
        Ok(slots)
    };
    match finish() {
        Ok(slots) => Ok(Taken {
            take,
            commit,
            slots,
        }),
        Err(why) => {
            let leases = abandon(&pool, &take, &commit, &leased, now);
            Err(format!("{why}{leases}"))
        }
    }
}

/// End a take that failed after its first write. Its leases are removed, and its record gets a
/// release time, since `prune` keeps a scratch directory without a record for ever. Nothing else is
/// deleted.
///
/// Returns the leases that stay, to put after the error of the take, since its caller never got the
/// take id. It must not say that all have ended. A slot that was skipped is not in `leased`, and its
/// lease can have stayed, as a warning then says. That the record cannot be written is not said. It
/// costs the disk space of an empty scratch directory.
fn abandon(
    pool: &Pool,
    take: &str,
    commit: &ObjectId,
    leased: &[(String, u32)],
    now: u64,
) -> String {
    let left = leased
        .iter()
        .filter_map(|(_, n)| end_own_lease(pool, *n, take).err())
        .map(|why| format!("; {why}"))
        .collect();
    let record = TakeRecord {
        time: now,
        commit: commit.to_string(),
        agents: leased.to_vec(),
        released: Some(now),
    };
    let _ = pool.write_take_record(take, &record);
    left
}

/// End the lease that `take` has just made on slot `n`. The error says how to end it later. It names
/// the slot, since the take can still succeed, and its id alone would end the leases in use.
fn end_own_lease(pool: &Pool, n: u32, take: &str) -> Result<(), String> {
    unlock_worktree(&pool.slot_path(n))
        .map(|_| ())
        .map_err(|e| {
            format!(
                "slot {n} is still leased: {e}. Once that is repaired, `release {take} {n}` ends \
                 the lease"
            )
        })
}

/// Warn about each slot that no take can use, and about each lease older than
/// [`STALE_LEASE_SECONDS`].
fn warn_about_slots(pool: &Pool, now: u64, warnings: &mut Vec<String>) -> Result<(), String> {
    let slots = pool.slots()?;
    for (n, why) in &slots.unusable {
        warnings.push(format!("slot {n} is skipped: {why}"));
    }
    for n in slots.numbers() {
        if let Ok(Some(Lease::Pool(holder))) = pool.lease(n) {
            if now.saturating_sub(holder.time) > STALE_LEASE_SECONDS {
                warnings.push(format!(
                    "slot {n} has been leased for more than 24 hours, by {}: a session that ended \
                     without its `release` leaves such a lease, and `list` shows it",
                    holder.shown()
                ));
            }
        }
    }
    Ok(())
}

/// Create the take's directory in `scratch/` and return its name, the take id. Creating it
/// exclusively gives two takes in the same second different ids.
fn new_take_id(pool: &Pool, now: u64) -> Result<String, String> {
    let root = pool.scratch_root();
    std::fs::create_dir_all(&root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    let base = take_id_base(now);
    for n in 1u32.. {
        let id = if n == 1 {
            base.clone()
        } else {
            format!("{base}-{n}")
        };
        // Someone may have deleted the directory of an earlier take and left its record.
        if pool.take_record(&id).is_some() {
            continue;
        }
        match std::fs::create_dir(root.join(&id)) {
            Ok(()) => return Ok(id),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("cannot create {}: {e}", root.join(&id).display())),
        }
    }
    unreachable!("a u32 of suffixes runs out before the directory entries of one second")
}

/// Lease a slot to each agent. `leased` is filled one by one, so that the caller can end these
/// leases if a later one fails.
fn lease_all(
    pool: &Pool,
    take: &str,
    to: &ResetTo<'_>,
    agents: &[String],
    now: u64,
    leased: &mut Vec<(String, u32)>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    // The slots we have warned about, so that a second agent does not warn again.
    let mut skipped = HashSet::new();
    for agent in agents {
        let holder = Holder {
            take: take.to_string(),
            agent: agent.clone(),
            time: now,
        };
        let n = lease_one(pool, &holder, to, &mut skipped, warnings)?;
        leased.push((agent.clone(), n));
    }
    Ok(())
}

/// Lease the lowest free slot, or a new one if none is free, per
/// `design@worktree-pool@slot-naming`. Slots in `skipped` are passed over, and those skipped here
/// are added.
fn lease_one(
    pool: &Pool,
    holder: &Holder,
    to: &ResetTo<'_>,
    skipped: &mut HashSet<u32>,
    warnings: &mut Vec<String>,
) -> Result<u32, String> {
    for n in pool.slots()?.usable {
        if skipped.contains(&n) {
            continue;
        }
        match reset_slot(pool, n, holder, to, warnings)? {
            Reset::Taken => return Ok(n),
            // Not added to `skipped`, since its holder can release it before the next agent's turn.
            Reset::Held => {}
            Reset::Skipped => {
                skipped.insert(n);
            }
        }
    }
    loop {
        let n = new_slot(pool, to.commit, &holder.take, holder.time)?;
        match reset_slot(pool, n, holder, to, warnings)? {
            Reset::Taken => return Ok(n),
            // Another take was faster. Make another slot.
            Reset::Held => {}
            // Nobody has used a new slot, so the reason would hold for the next one too, and we
            // would make slots for ever.
            Reset::Skipped => {
                return Err(format!(
                    "the new slot {n} is skipped, as the warning above says, so no slot can be \
                     taken for the agent `{}`",
                    holder.agent
                ))
            }
        }
    }
}

/// The commit for all slots of a take, and the project's path in its worktree, which ends in `/`
/// unless it is empty.
#[derive(Clone, Copy)]
struct ResetTo<'a> {
    commit: &'a ObjectId,
    prefix: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reset {
    /// The slot is leased and holds the commit.
    Taken,
    /// Someone else has a lease on it. Nothing was changed.
    Held,
    /// Something is wrong with it, and a warning says what. It has no lease of ours, or a second
    /// warning says that one stayed.
    Skipped,
}

/// Make a slot at `commit`, with the lowest number that is not in use, and return the number. It is
/// not leased yet, so another take can get it first.
///
/// Creating the directory exclusively decides between two takes that want the same number. Git
/// would accept an existing empty directory. The state is written at once, so that `prune` can
/// remove the slot if the take fails.
fn new_slot(pool: &Pool, commit: &ObjectId, take: &str, now: u64) -> Result<u32, String> {
    let worktrees = pool.worktrees();
    std::fs::create_dir_all(&worktrees)
        .map_err(|e| format!("cannot create {}: {e}", worktrees.display()))?;
    // A held slot whose directory someone deleted looks free on disk, and Git refuses its place.
    let registered = pool.slots()?.numbers();
    for n in (1u32..).filter(|n| !registered.contains(n)) {
        let path = worktrees.join(n.to_string());
        match std::fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
        }
        let added = add_detached_worktree(&pool.root, &path, commit);
        if let Err(e) = added {
            if let Some(refusal) = made_then_failed(pool, &path, commit, &e) {
                return Err(refusal);
            }
            // Only an empty directory, so nothing of anybody is lost.
            let _ = std::fs::remove_dir(&path);
            return Err(format!("cannot add a slot at {}: {e}", path.display()));
        }
        pool.write_state(
            n,
            &SlotState {
                take: take.to_string(),
                taken: now,
                released: Some(now),
            },
        )?;
        pool.mark_slot(n)?;
        return Ok(n);
    }
    unreachable!("a u32 of slot numbers runs out before the directory entries of one directory")
}

/// The refusal for a slot that Git made before it failed, or `None` if Git made nothing. A failing
/// `post-checkout` hook does this, and may leave the files incomplete.
///
/// The worktree has no mark of the pool yet. If it stayed, every later take would skip it with a
/// warning, so it is removed unless the hook left something in it.
fn made_then_failed(pool: &Pool, path: &Path, commit: &ObjectId, e: &io::Error) -> Option<String> {
    if !path.join(".git").exists() {
        return None;
    }
    let left = match crate::unrecorded::rollback_worktree(&pool.root, path, commit, None) {
        Ok(()) => "The worktree git made there was removed.".to_string(),
        Err(r) => format!("The worktree git made there could not be removed: {r}"),
    };
    Some(format!(
        "git failed after it made a slot at {}: {e}. {left}",
        path.display()
    ))
}

/// Lease slot `n` to `holder` and bring it to the commit. The order matters.
///
/// - The lease comes first, since nobody else may be in the slot when we delete.
/// - A `post-checkout` hook can change the files, the slot's private directory and the lease, so
///   all of it is checked after the checkout.
/// - The clean comes last, so that it also deletes the untracked files of a hook.
fn reset_slot(
    pool: &Pool,
    n: u32,
    holder: &Holder,
    to: &ResetTo<'_>,
    warnings: &mut Vec<String>,
) -> Result<Reset, String> {
    let ResetTo { commit, prefix } = *to;
    let path = pool.slot_path(n);
    match lock_worktree(&path, &holder.text()) {
        Ok(true) => {}
        Ok(false) => return Ok(Reset::Held),
        Err(e) => {
            warnings.push(format!("slot {n} is skipped: {e}"));
            return Ok(Reset::Skipped);
        }
    }
    let mut skip = |why: String| {
        warnings.push(format!("slot {n} is skipped: {why}"));
        match pool.lease(n) {
            Ok(Some(Lease::Pool(h))) if h == *holder => {
                warnings.extend(end_own_lease(pool, n, &holder.take).err());
            }
            // A hook put another lease there, or ended ours.
            Ok(_) => {}
            Err(e) => warnings.push(format!(
                "slot {n} may still be leased: {e}. Once that is repaired, `release {} {n}` ends \
                 the lease",
                holder.take
            )),
        }
        Ok(Reset::Skipped)
    };
    let prepare = || -> Result<(), String> {
        let record = verify_slot(pool, n)?;
        if crate::pool::plain_directory(&record)? {
            std::fs::remove_dir_all(&record).map_err(|e| e.to_string())?;
        }
        reset_detached_slot(&path, commit).map_err(|e| e.to_string())?;
        if verify_slot(pool, n)? != record
            || crate::pool::plain_directory(&record)?
            || pool.lease(n)? != Some(Lease::Pool(holder.clone()))
        {
            return Err("unexpected slot state after checkout".into());
        }
        crate::unrecorded::check_checkout(&path, commit, None).map_err(|e| e.to_string())
    };
    if let Err(why) = prepare() {
        return skip(why);
    }
    if let Err(e) = clean_slot(&path, &format!("{prefix}target")) {
        return skip(format!("git cannot clean it: {e}"));
    }
    Ok(Reset::Taken)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;
    use knowledge_architect_git::git;

    /// An empty directory left behind would keep its number from every later take.
    #[test]
    fn a_refused_add_leaves_no_empty_directory() {
        let repo = Repo::new("refused-slot");
        let pool = Pool::open(&repo.root()).unwrap();
        let absent = ObjectId::from_hex(&"1".repeat(40)).unwrap();
        let error = new_slot(&pool, &absent, &take_id_base(NOW), NOW).unwrap_err();
        assert!(error.contains("cannot add a slot"), "{error}");
        assert!(!pool.slot_path(1).try_exists().unwrap());
        assert_eq!(slot_numbers(&repo.take(&["reader"], NOW).unwrap()), [1]);
    }

    /// `cargo new` adds a package to the first workspace it finds above. Without the one in
    /// scratch, that is the project's, and its `Cargo.toml` is edited.
    #[test]
    fn a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged() {
        let root_manifest = "[workspace]\nresolver = \"2\"\n";
        let repo = Repo::with_files(
            "cargo-new",
            &[(".gitignore", BOTH_RULES), ("Cargo.toml", root_manifest)],
        );
        let taken = repo.take(&["a"], NOW).expect("the take");
        let scratch = &taken.slots[0].scratch;
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let out = std::process::Command::new(cargo)
            .args(["new", "--vcs", "none", "--lib", "--quiet", "p"])
            .current_dir(scratch)
            .output()
            .expect("cargo runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            std::fs::read_to_string(repo.root().join("Cargo.toml")).expect("the root manifest"),
            root_manifest
        );
        let own =
            std::fs::read_to_string(scratch.join("Cargo.toml")).expect("the scratch manifest");
        assert!(own.contains("\"p\""), "{own}");
    }

    /// Three agents get three slots, and a second take while they are held gets three more. The
    /// text of the manifest is compared, since `cargo new` works without the `resolver` line too.
    #[test]
    fn n_agents_lease_n_distinct_slots_and_a_second_take_makes_new_ones() {
        let repo = Repo::new("distinct");
        let first = repo.take(&["a", "b", "c"], NOW).expect("the first take");
        assert_eq!(slot_numbers(&first), vec![1, 2, 3]);
        let scratches: HashSet<_> = first.slots.iter().map(|s| s.scratch.clone()).collect();
        assert_eq!(scratches.len(), 3);
        for s in &first.slots {
            assert!(s.scratch.is_dir(), "{}", s.scratch.display());
            assert_eq!(dir_names(&s.scratch), [".git", "Cargo.toml"]);
            assert_eq!(
                std::fs::read_to_string(s.scratch.join("Cargo.toml")).expect("the manifest"),
                "[workspace]\nresolver = \"2\"\n"
            );
            assert_eq!(commit_of(&s.path, "HEAD").expect("HEAD"), repo.head());
            assert_eq!(holder(&s.path).map(|h| h.take), Some(first.take.clone()));
        }
        let second = repo
            .take(&["a", "b", "c"], NOW + 1)
            .expect("the second take");
        assert_eq!(slot_numbers(&second), vec![4, 5, 6]);
        assert_ne!(first.take, second.take);
    }

    /// Take ids are chosen by creating their directory, also where commands cannot wait for one
    /// another. No Git runs here, since it can fail when two of them add worktrees at once.
    #[test]
    fn takes_that_start_together_get_different_ids() {
        let repo = Repo::new("ids");
        let pool = Pool::open(&repo.root()).expect("the pool");
        let start = std::sync::Barrier::new(8);
        let ids: HashSet<String> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| {
                        start.wait();
                        (0..20)
                            .map(|_| new_take_id(&pool, NOW).expect("an id"))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            runs.into_iter()
                .flat_map(|run| run.join().expect("joined"))
                .collect()
        });
        assert_eq!(ids.len(), 160);
    }

    /// Two takes at the same moment both succeed, with slots and an id of their own. They wait for
    /// one another, per `design@worktree-pool@one-command-at-a-time`, so this shows nothing about
    /// commands that go on without the lock.
    #[test]
    fn two_racing_takes_never_share_a_slot() {
        let repo = Repo::new("race");
        let agents = ["a", "b", "c", "d"];
        let (left, right) = std::thread::scope(|s| {
            let left = s.spawn(|| repo.take(&agents, NOW));
            let right = s.spawn(|| repo.take(&agents, NOW));
            (left.join().expect("joined"), right.join().expect("joined"))
        });
        let (left, right) = (left.expect("a take"), right.expect("a take"));
        let mut ids = vec![left.take.clone(), right.take.clone()];
        ids.sort();
        assert_eq!(
            ids,
            vec![take_id_base(NOW), format!("{}-2", take_id_base(NOW))]
        );
        let mut all: Vec<u32> = slot_numbers(&left);
        all.extend(slot_numbers(&right));
        let distinct: HashSet<_> = all.iter().collect();
        assert_eq!(distinct.len(), 8, "{all:?}");
        for taken in [&left, &right] {
            for s in &taken.slots {
                assert_eq!(holder(&s.path).map(|h| h.take), Some(taken.take.clone()));
                assert_eq!(commit_of(&s.path, "HEAD").expect("HEAD"), repo.head());
            }
        }
    }

    #[test]
    fn released_experiments_leave_only_the_assigned_cache() {
        let repo = Repo::new("dirty");
        let taken = repo.take(&["a", "b"], NOW).unwrap();
        let slot = &taken.slots[0].path;
        let other = &taken.slots[1].path;
        write(&repo.root(), "README.md", "principal");
        write(other, "README.md", "other");
        commit_in(slot, "local commit");
        write(slot, "README.md", "staged");
        git(slot).args(["add", "README.md"]).output().unwrap();
        write(slot, "README.md", "unstaged");
        write(slot, ".gitignore", "/.env\n/target/\n");
        write(slot, ".env", "ignored");
        write(slot, "target/debug/cached", "warm");
        write(slot, "elsewhere/target/debug/cached", "unrelated");
        write(slot, "nested/readme", "nested");
        git(&slot.join("nested"))
            .args(["init", "-q"])
            .output()
            .unwrap();
        let record = mutation_record(slot);
        let outside = mutation_record(&repo.root());
        repo.release_all(&taken);
        let next = repo.take(&["a"], NOW + 1).unwrap();
        assert_eq!(slot_numbers(&next), [1]);
        assert_eq!(commit_of(slot, "HEAD").unwrap(), repo.head());
        assert_eq!(
            std::fs::read_to_string(slot.join("README.md")).unwrap(),
            "# R\n"
        );
        assert!(!record.exists());
        assert!(outside.join("pre-image").exists());
        for name in [".env", "nested", "elsewhere"] {
            assert!(!slot.join(name).exists(), "{name}");
        }
        assert_eq!(
            std::fs::read_to_string(next.slots[0].target.join("debug/cached")).unwrap(),
            "warm"
        );
        assert_eq!(
            std::fs::read_to_string(repo.root().join("README.md")).unwrap(),
            "principal"
        );
        assert_eq!(
            std::fs::read_to_string(other.join("README.md")).unwrap(),
            "other"
        );
    }

    /// A free slot that no take can use is reported once, and not once for each agent.
    #[test]
    fn a_take_of_several_agents_warns_once_on_a_skipped_slot() {
        let repo = Repo::new("dirty-several");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let slot = &first.slots[0].path;
        std::fs::write(
            knowledge_architect_git::git_path(slot, "HEAD.lock").unwrap(),
            "",
        )
        .unwrap();
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a", "b", "c"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![2, 3, 4]);
        let skips = warnings
            .iter()
            .filter(|w| w.starts_with("slot 1 is skipped"))
            .count();
        assert_eq!(skips, 1, "{warnings:?}");
    }

    #[test]
    fn a_slot_at_its_last_take_s_commit_that_no_ref_reaches_is_taken() {
        let repo = Repo::new("rewritten");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        git(&repo.root())
            .args([
                "commit",
                "-q",
                "--amend",
                "-m",
                "the first commit, reworded",
            ])
            .output()
            .expect("the branch rewritten");
        assert_ne!(
            repo.head(),
            first.commit,
            "no ref reaches the first take's commit"
        );
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![1], "{warnings:?}");
        assert_eq!(
            commit_of(&second.slots[0].path, "HEAD").expect("HEAD"),
            repo.head()
        );
    }
    #[test]
    fn ownership_survives_expiry_of_the_take_record() {
        let repo = Repo::new("no-record");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let pool = Pool::open(&repo.root()).expect("the pool");
        pool.remove_take_record(&first.take)
            .expect("the record removed");
        git(&repo.root())
            .args([
                "commit",
                "-q",
                "--amend",
                "-m",
                "the first commit, reworded",
            ])
            .output()
            .expect("the branch rewritten");
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), [1], "{warnings:?}");
    }

    #[test]
    fn a_take_at_a_commit_no_ref_reaches_takes_the_slots_it_makes() {
        let repo = Repo::new("unreached-at");
        let unreached = repo.head();
        git(&repo.root())
            .args([
                "commit",
                "-q",
                "--amend",
                "-m",
                "the first commit, reworded",
            ])
            .output()
            .expect("the branch rewritten");
        assert_ne!(repo.head(), unreached, "no ref reaches the commit taken");
        let taken = repo
            .take_at(&["a", "b"], &unreached, NOW)
            .expect("a take at a commit no ref reaches");
        assert_eq!(slot_numbers(&taken), vec![1, 2]);
        for s in &taken.slots {
            assert_eq!(commit_of(&s.path, "HEAD").expect("HEAD"), unreached);
        }
    }

    #[test]
    fn an_unignored_target_is_refused_naming_the_rule_and_nothing_is_written() {
        let repo = Repo::with_files("unignored", &[("README.md", "# R\n")]);
        let why = repo.take(&["a"], NOW).expect_err("refused");
        assert!(why.contains("add the rule `/target/`"), "{why}");
        assert!(why.contains(".git/info/exclude"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    /// The rule for `target/` does not exist at this commit. The build must survive all the same,
    /// since the clean spares the directory by its name.
    #[test]
    fn a_commit_older_than_the_ignore_rule_can_be_taken() {
        let repo = Repo::new("old-rule");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let slot = &first.slots[0].path;
        write(slot, "target/debug/build.txt", "a build\n");
        write(slot, "notes.txt", "an untracked file\n");
        let old = repo.commit_files(&[(".gitignore", WORKTREES_ONLY)], "no rule yet");
        repo.commit_files(&[(".gitignore", BOTH_RULES)], "the rule");
        let next = repo.take_at(&["b"], &old, NOW + 10).expect("a take");
        assert_eq!(next.slots[0].path, *slot);
        assert!(slot.join("target/debug/build.txt").is_file());
        assert!(!slot.join("notes.txt").exists());
    }

    /// The commit is refused before a slot is touched, so the slot stays free. A slot in which an
    /// agent staged a file of `target/` can be taken again too.
    #[test]
    fn a_commit_tracking_target_is_refused_and_spoils_no_slot() {
        let repo = Repo::new("tracks-target");
        let first = repo.take(&["a"], NOW).expect("a take");
        write(&first.slots[0].path, "target/kept", "generated");
        git(&first.slots[0].path)
            .args(["add", "-f", "target/kept"])
            .output()
            .expect("staged");
        repo.release_all(&first);
        let good = repo.head();
        write(&repo.root(), "target/kept", "generated");
        git(&repo.root())
            .args(["add", "-f", "target/kept"])
            .output()
            .expect("staged");
        let bad = repo.commit_files(&[("other", "x")], "tracks target");
        git(&repo.root())
            .args(["rm", "-q", "--cached", "target/kept"])
            .output()
            .expect("removed");
        repo.commit_files(&[("other", "y")], "no longer tracks it");
        let why = repo.take_at(&["a"], &bad, NOW + 1).expect_err("refused");
        assert!(why.contains("tracks files under target/"), "{why}");
        let mut warnings = Vec::new();
        let next = repo.take_at(&["b"], &good, NOW + 2).expect("a take");
        assert_eq!(slot_numbers(&next), [1]);
        repo.release_all(&next);
        let args = repo.args(&["c"], Some(&good));
        take_slots(&repo.root(), &args, NOW + 3, &mut warnings).expect("a take");
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// A released slot can be taken whatever Git operation was left unfinished in it, and shows
    /// none of it.
    #[test]
    fn a_slot_left_in_the_middle_of_a_git_operation_is_taken_again() {
        let repo = Repo::new("unfinished");
        let base = repo.head();
        let one = repo.commit_files(&[("README.md", "one\n")], "one");
        repo.commit_files(&[("README.md", "more\n")], "more");
        repo.commit_files(&[("README.md", "last\n")], "last");
        let series = format!("{base}..{}", repo.head());
        let steps: [(&str, &[&[&str]]); 5] = [
            ("merge", &[&["merge", "ONE"]]),
            ("cherry-pick", &[&["cherry-pick", "SERIES"]]),
            ("rebase", &[&["rebase", "ONE"]]),
            ("revert", &[&["revert", "--no-edit", "ONE"]]),
            ("bisect", &[&["bisect", "start", "ONE", "BASE"]]),
        ];
        for (at, (name, commands)) in steps.into_iter().enumerate() {
            let taken = repo.take_at(&["a"], &base, NOW + at as u64).expect(name);
            let slot = taken.slots[0].path.clone();
            assert_eq!(slot_numbers(&taken), [1], "after the step before {name}");
            write(&slot, "README.md", "two\n");
            git(&slot).args(["add", "-A"]).output().expect("staged");
            commit_in(&slot, "two");
            for command in commands {
                let args = command.iter().map(|a| match *a {
                    "ONE" => one.as_str(),
                    "BASE" => base.as_str(),
                    "SERIES" => series.as_str(),
                    other => other,
                });
                // All but `bisect` stop at a conflict, which is the state we want.
                let _ = git(&slot).args(args).output();
            }
            let status = |slot: &Path| {
                let out = git(slot).args(["status"]).output().expect("a status");
                String::from_utf8(out).expect("UTF-8").to_lowercase()
            };
            assert!(
                !status(&slot).contains("nothing to commit, working tree clean")
                    || status(&slot).contains("bisecting"),
                "{name} left nothing"
            );
            repo.release_all(&taken);
            let next = repo.take_at(&["b"], &base, NOW + 10).expect(name);
            assert_eq!(slot_numbers(&next), [1], "{name}");
            let after = status(&slot);
            assert!(after.contains("nothing to commit"), "{name}: {after}");
            for word in ["rebas", "bisect", "merg", "cherry", "revert"] {
                assert!(!after.contains(word), "{name}: {after}");
            }
            repo.release_all(&next);
        }
    }

    /// `git merge --autostash` stopped at a conflict and has put an edit aside. An ordinary
    /// checkout would add it to the stash, which every session shares.
    #[test]
    fn a_take_adds_nothing_to_the_shared_stash() {
        let repo = Repo::new("autostash");
        let run = |at: &Path, args: &[&str]| git(at).args(args).output();
        repo.commit_files(&[("a", "base"), ("b", "base")], "base");
        let base = repo.head();
        repo.commit_files(&[("a", "ours")], "ours");
        let taken = repo.take_at(&["a"], &base, NOW).expect("a take");
        let slot = taken.slots[0].path.clone();
        std::fs::write(slot.join("a"), "theirs").expect("an edit");
        run(&slot, &["commit", "-qam", "theirs"]).expect("a commit");
        std::fs::write(slot.join("b"), "unfinished").expect("an edit");
        run(&slot, &["merge", "--autostash", repo.head().as_str()]).expect_err("a conflict");
        repo.release_all(&taken);
        let next = repo.take(&["b"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&next), [1]);
        assert!(run(&repo.root(), &["stash", "list"]).unwrap().is_empty());
    }

    /// This older way to make a sparse checkout is a setting of the whole clone, so deleting the
    /// slot's own settings does not end it.
    #[test]
    fn a_clone_with_a_shared_sparse_setting_gets_whole_slots() {
        let repo = Repo::new("shared-sparse");
        repo.commit_files(&[("big/file", "x"), ("src/lib.rs", "")], "two directories");
        git(&repo.root())
            .args(["config", "core.sparseCheckout", "true"])
            .output()
            .expect("the setting");
        let info = repo.root().join(".git/info");
        std::fs::create_dir_all(&info).expect("a directory");
        std::fs::write(info.join("sparse-checkout"), "/src/\n").expect("the patterns");
        for now in [NOW, NOW + 1] {
            let taken = repo.take(&["a"], now).expect("a take");
            assert_eq!(slot_numbers(&taken), [1]);
            assert!(taken.slots[0].path.join("big/file").is_file());
            repo.release_all(&taken);
        }
    }

    /// Git still lists the slot and refuses its place, so the take has to use the next number.
    #[test]
    fn a_held_slot_without_its_directory_does_not_stop_a_take() {
        let repo = Repo::new("directory-gone");
        let held = repo.take(&["a"], NOW).expect("a take");
        std::fs::remove_dir_all(&held.slots[0].path).expect("deleted");
        let next = repo.take(&["b"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&next), [2]);
    }

    /// Git copies the sparse checkout into each worktree it adds. An agent examines the commit, so
    /// its slot has every file. A feature worktree keeps the clone's choice.
    #[test]
    fn a_sparse_clone_gets_whole_slots() {
        let repo = Repo::new("sparse");
        repo.commit_files(&[("big/file", "x"), ("src/lib.rs", "")], "two directories");
        git(&repo.root())
            .args(["sparse-checkout", "set", "src"])
            .output()
            .expect("sparse");
        assert!(!repo.root().join("big").exists());
        let mut warnings = Vec::new();
        for now in [NOW, NOW + 1] {
            let taken = repo
                .take_warned(&["a"], now, &mut warnings)
                .expect("a take");
            assert_eq!(slot_numbers(&taken), [1]);
            assert!(taken.slots[0].path.join("big/file").is_file());
            repo.release_all(&taken);
        }
        assert!(warnings.is_empty(), "{warnings:?}");
        let args = crate::FeatureArgs {
            branch: "topic".to_string(),
            at: None,
        };
        let made = crate::feature::feature(&repo.root(), &args).expect("a feature");
        assert!(made.path.join("src/lib.rs").is_file());
        assert!(!made.path.join("big").exists());
    }

    /// A hook makes the private directory of slot 1 read-only, so its lease cannot be ended. The take
    /// skips the slot and succeeds with another, or fails, before or after all its leases are made.
    /// Each time it has to name the slot, and a command that ends this lease and no other. Root can
    /// end the lease all the same, and nothing may then be said. Windows has no Unix mode bits, per
    /// `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_lease_that_stays_is_named_with_the_command_that_ends_it() {
        use std::os::unix::fs::PermissionsExt;
        // What the hook does in slot 1 and in the others, the agents, and whether the take succeeds.
        for (in_first, in_others, agents, succeeds) in [
            ("echo keep >README.md", ":", &["b"][..], true),
            ("echo keep >README.md", "exit 1", &["b"], false),
            (":", "exit 1", &["b", "c"], false),
            (":", ":", &["b"], false),
        ] {
            let repo = Repo::new("lease-stays");
            let first = repo.take(&["a"], NOW).unwrap();
            repo.release_all(&first);
            let slot = &first.slots[0].path;
            let private = knowledge_architect_git::git_path(slot, "locked").unwrap();
            let private = private.parent().unwrap();
            if (in_first, in_others) == (":", ":") {
                // The take fails at the end, since it cannot write the state.
                let state = repo.pool_dir().join("slots/1");
                std::fs::remove_file(&state).unwrap();
                std::fs::create_dir(&state).unwrap();
            }
            let hook = format!(
                "if test \"$PWD\" -ef '{}'; then chmod 555 '{}'; {in_first}; else {in_others}; fi",
                slot.display(),
                private.display()
            );
            checkout_hook(&repo, &hook);
            let mut said = Vec::new();
            let result = repo.take_warned(agents, NOW + 10, &mut said);
            let stays = holder(slot);
            std::fs::set_permissions(private, std::fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(result.is_ok(), succeeds, "{result:?}");
            said.extend(result.err());
            let said = said.join("\n");
            let named = said.contains("slot 1 is still leased");
            assert_eq!(named, stays.is_some(), "{said}");
            if let Some(stays) = stays {
                let command = format!("`release {} 1` ends the lease", stays.take);
                assert!(said.contains(&command), "{said}");
            }
        }
    }

    /// A hook deletes the `.git` file of a new slot. Git no longer finds the lease from there, so
    /// nobody can tell whether it is ours, and the take says that it may have stayed.
    #[test]
    fn a_lease_that_cannot_be_read_after_a_skip_is_named() {
        let repo = Repo::new("lease-unread");
        let first = repo.take(&["a"], NOW).unwrap();
        repo.release_all(&first);
        // Only the first run deletes it.
        checkout_hook(
            &repo,
            "if mkdir \"$(git rev-parse --git-common-dir)/once\"; then rm .git; fi",
        );
        let mut warnings = Vec::new();
        let taken = repo.take_warned(&["b"], NOW + 10, &mut warnings).unwrap();
        assert_eq!(slot_numbers(&taken), [2]);
        let command = format!("`release {} 1`", taken.take);
        let named = |w: &String| w.contains("slot 1 may still be leased") && w.contains(&command);
        assert!(warnings.iter().any(named), "{warnings:?}");
    }

    /// The state of the slot cannot be written, since a directory is in its place. The leases must
    /// end, and the record must say so, or `prune` never removes the scratch directory.
    #[test]
    fn a_take_that_fails_after_its_first_write_ends_its_leases_and_records_its_end() {
        let repo = Repo::new("finish-fails");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let state = repo.pool_dir().join("slots/1");
        std::fs::remove_file(&state).expect("the state removed");
        std::fs::create_dir(&state).expect("a directory where the slot state goes");
        let why = repo
            .take(&["b"], NOW + 10)
            .expect_err("the state cannot be written");
        assert!(!why.contains("lease"), "{why}");
        assert!(
            holder(&first.slots[0].path).is_none(),
            "the lease is removed"
        );
        let pool = Pool::open(&repo.root()).expect("the pool");
        let failed: Vec<String> = pool
            .takes()
            .expect("the takes")
            .into_iter()
            .filter(|t| *t != first.take)
            .collect();
        assert_eq!(failed.len(), 1, "{failed:?}");
        assert_eq!(
            pool.take_record(&failed[0]).and_then(|r| r.released),
            Some(NOW + 10)
        );
    }

    /// Git still lists the deleted slot. Its number is used again as if it had never been.
    #[test]
    fn a_slot_deleted_by_hand_is_made_again() {
        let repo = Repo::new("deleted-slot");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        std::fs::remove_dir_all(&first.slots[0].path).expect("deleted by hand");
        let second = repo.take(&["b", "c"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&second), vec![1, 2]);
        assert!(second.slots[0].path.join("README.md").is_file());
    }

    /// A `post-checkout` hook fails after Git made the slot. The error has to be the one that Git
    /// gave then. A second try at the same path would replace it with `already exists`.
    #[test]
    fn a_failure_of_git_after_it_made_a_slot_removes_its_worktree() {
        let repo = Repo::new("take-hook-fails");
        checkout_hook(&repo, "exit 1");
        let why = repo.take(&["a"], NOW).expect_err("refused");
        assert!(why.contains("git failed after it made a slot"), "{why}");
        assert!(why.contains("was removed"), "{why}");
        assert!(why.contains("`git worktree add"), "git's error: {why}");
        assert!(
            !why.contains("already exists"),
            "git's first error, not a retry's: {why}"
        );
        assert!(
            !repo.working_dir().join("slots").join("1").exists(),
            "the worktree removed"
        );
        checkout_hook(&repo, "");
        let taken = repo
            .take(&["b"], NOW + 10)
            .expect("a take whose hook passes");
        assert_eq!(slot_numbers(&taken), vec![1]);
    }

    /// The target directory that we print is the project's, not one at the top of the slot.
    #[test]
    fn a_project_in_a_subdirectory_takes_with_its_own_target() {
        let repo = Repo::with_files(
            "subdirectory",
            &[("sub/.gitignore", "/target/\n"), ("sub/README.md", "# R\n")],
        );
        let project = repo.root().join("sub");
        let args = repo.args(&["a"], None);
        let taken = take_slots(&project, &args, NOW, &mut Vec::new()).expect("not refused");
        let slot = &taken.slots[0];
        assert_eq!(slot.target, slot.path.join("sub").join("target"));
    }

    /// The rule belongs in the project's own `.gitignore`, so the message must not name the one at
    /// the top of the repository.
    #[test]
    fn the_refusal_names_the_gitignore_of_a_project_in_a_subdirectory() {
        let repo = Repo::with_files("subdirectory-refused", &[("sub/README.md", "# R\n")]);
        let project = repo.root().join("sub");
        let args = repo.args(&["a"], None);
        let why = take_slots(&project, &args, NOW, &mut Vec::new()).expect_err("refused");
        assert!(why.contains("the project's sub/.gitignore"), "{why}");
        assert!(why.contains("`/sub/target/`"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    #[test]
    fn a_repeated_or_malformed_agent_name_is_refused_writing_nothing() {
        let repo = Repo::new("names");
        let why = repo.take(&["a", "b", "a"], NOW).expect_err("refused");
        assert!(why.contains("named twice"), "{why}");
        let args = TakeArgs {
            agents: vec!["../up".to_string()],
            at: None,
        };
        let why = take_slots(&repo.root(), &args, NOW, &mut Vec::new()).expect_err("refused");
        assert!(why.contains("is refused"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    /// The directory `project[1]` is a Git pattern that matches `project1` too. If it is not
    /// quoted, the clean spares the `target/` of both.
    #[test]
    fn only_the_nested_projects_target_is_cached() {
        let repo = Repo::with_files("nested-project", &[("project[1]/.gitignore", "/target/\n")]);
        let project = repo.root().join("project[1]");
        let args = repo.args(&["one"], None);
        let taken = take_slots(&project, &args, NOW, &mut Vec::new()).unwrap();
        let slot = &taken.slots[0];
        write(&slot.target, "kept", "cache");
        write(&slot.path, "project1/target/not-kept", "experiment");
        write(&slot.path, "target/unassigned", "experiment");
        repo.release_all(&taken);
        let next = take_slots(&project, &args, NOW + 1, &mut Vec::new()).unwrap();
        assert_eq!(next.slots[0].path, slot.path);
        assert!(slot.target.join("kept").exists());
        assert!(!slot.path.join("project1").exists());
        assert!(!slot.path.join("target").exists());
    }

    /// An agent replaced `target/` or the mutation record with a link. The next take must not delete
    /// what it points to. It removes the first link and skips the slot with the second.
    #[test]
    fn redirected_recovery_and_cache_paths_cannot_delete_external_content() {
        let repo = Repo::new("redirected");
        let taken = repo.take(&["one", "two"], NOW).unwrap();
        let outside = repo.root().join("preserve");
        write(&outside, "valuable", "keep");
        for path in [
            taken.slots[0].target.clone(),
            knowledge_architect_git::git_path(&taken.slots[1].path, crate::MUTATE_RECORD).unwrap(),
        ] {
            link_dir(&outside, path);
        }
        repo.release_all(&taken);
        let next = repo.take(&["next", "other"], NOW + 1).unwrap();
        assert_eq!(slot_numbers(&next), [1, 3]);
        assert!(!next.slots[0].target.exists(), "the link is gone");
        assert_eq!(
            std::fs::read_to_string(outside.join("valuable")).unwrap(),
            "keep"
        );
    }

    /// Often nobody has read an agent's report when its slot gets a new holder, so it has to stay.
    #[test]
    fn a_take_preserves_earlier_scratch_and_its_build_cache() {
        let repo = Repo::new("scratch");
        let first = repo.take(&["a"], NOW).expect("a take");
        let report = first.slots[0].scratch.join("report.md");
        std::fs::write(&report, "a report\n").expect("a report");
        write(&first.slots[0].path, "left.txt", "throwaway\n");
        write(&first.slots[0].path, "target/debug/build.txt", "a build\n");
        repo.release_all(&first);
        let second = repo.take(&["a"], NOW + 10).expect("a take");
        assert_eq!(second.slots[0].slot, first.slots[0].slot);
        assert!(report.is_file(), "the earlier take's report is kept");
        assert!(!first.slots[0].path.join("left.txt").exists());
        assert!(first.slots[0].path.join("target/debug/build.txt").is_file());
    }

    #[test]
    fn a_lease_older_than_a_day_is_reported_with_its_holder() {
        let repo = Repo::new("stale");
        let old = repo.take(&["sleeper"], NOW).expect("a take");
        // 23 hours old at the third take, so a lower limit would fail the test too.
        let young = repo.take(&["awake"], NOW + 2 * 3600).expect("a take");
        let mut warnings = Vec::new();
        repo.take_warned(&["late"], NOW + 25 * 3600, &mut warnings)
            .expect("a take");
        let stale: Vec<_> = warnings
            .iter()
            .filter(|w| w.contains("leased for more than 24 hours"))
            .collect();
        assert_eq!(stale.len(), 1, "{warnings:?}");
        assert!(
            stale[0].contains(&format!("take {}, agent sleeper", old.take)),
            "{warnings:?}"
        );
        assert!(!stale[0].contains(&young.take), "{warnings:?}");
    }

    /// The warnings can say why the take failed, so they must not be lost with it.
    #[test]
    fn a_failed_take_keeps_its_warnings() {
        let repo = Repo::new("take-failed-warns");
        let old = repo.take(&["prior"], NOW).expect("a take");
        let mut warnings = Vec::new();
        let later = NOW + STALE_LEASE_SECONDS + 1;
        // A directory in place of the state of the next slot makes the take fail.
        std::fs::create_dir(repo.pool_dir().join("slots/2")).expect("a directory");
        let args = repo.args(&["new"], None);
        take_slots(&repo.root(), &args, later, &mut warnings).expect_err("refused");
        assert!(warnings.iter().any(|w| w.contains("prior")), "{warnings:?}");
        assert!(holder(&old.slots[0].path).is_some());
    }
}
