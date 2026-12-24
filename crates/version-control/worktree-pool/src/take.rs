//! `take`: one slot leased per agent named, at one commit, each reset to that commit, with a
//! scratch directory per agent.
//!
//! Check the target ignore rule before allocation. Hold a Git lock while
//! replacing a verified slot's disposable contents. Recheck after checkout
//! hooks and refuse any uncertainty before delivery.
//!
//! Why: `design@worktree-pool@take-resets-slot`,
//! `design@worktree-pool@build-output-is-ignored`,
//! `design@worktree-pool@slot-naming`,
//! `design@worktree-pool@scratch-per-agent-of-a-take` and
//! `design@worktree-pool@scratch-holds-a-workspace-of-its-own`.

use crate::agent::parse_agent;
use crate::lease::{Holder, Lease, STALE_LEASE_SECONDS};
use crate::output::{exit_on, try_write};
use crate::pool::{Pool, SlotState, TakeRecord};
use crate::target_rule::require_target_ignored;
use crate::time::{now, take_id_base};
use crate::unrecorded::verify_slot;
use knowledge_architect_git::{
    add_detached_worktree, clean_slot, commit_of, lock_worktree, reset_detached_slot, tracked_at,
    unlock_worktree,
};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io;
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@output-nobody-reads`.
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worktree take` takes.
#[derive(Clone, Debug, Default)]
pub struct TakeArgs {
    /// The agents' names, each leased its own slot and given its own scratch directory; at least
    /// one, and no name twice. Each is checked as [`crate::parse_agent`] checks it.
    pub agents: Vec<String>,
    /// The commit every slot is detached at, as a revision `git rev-parse` reads, resolved once
    /// before any write; HEAD of the worktree the take runs in where `None`.
    pub at: Option<String>,
    /// Print one JSON object rather than lines.
    pub json: bool,
}

/// One agent's slot, as a take leased it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Leased {
    /// The agent's name.
    pub(crate) agent: String,
    /// Number identifying the slot within the shared pool.
    pub(crate) slot: u32,
    /// Absolute checkout path.
    pub(crate) path: PathBuf,
    /// Build output directory for this slot.
    pub(crate) target: PathBuf,
    /// This agent's own scratch directory for the take.
    pub(crate) scratch: PathBuf,
}

/// One successful allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Taken {
    /// The id a release names.
    pub(crate) take: String,
    /// Resolved revision shared by the slots.
    pub(crate) commit: String,
    /// One lease per agent in request order.
    pub(crate) slots: Vec<Leased>,
}

/// Lease one slot per agent of `args`, at one commit, and print the take id, then, in the order the
/// agents are named, each agent's slot number, the slot's path, its target directory for `CARGO_TARGET_DIR` and its scratch
/// directory; the target directory is the project's
/// `target/` in the slot, under the project's path from its worktree's top, which is empty unless
/// the project lies in a subdirectory of its repository; with `json`, one JSON object,
/// `{"take", "commit", "slots": [{"agent", "slot", "path", "target", "scratch"}]}`.
/// Every path printed is absolute, as the system writes it.
///
/// A warning goes to stderr, in both modes, so the JSON on stdout stays one value: each lease older
/// than 24 hours, with its holder, and each slot skipped, with why.
/// Releasing a verified slot makes its edits, detached commits, ignored files
/// and mutation records disposable. Only the assigned target cache survives
/// ordinary reuse. A failed reset skips the slot. Each scratch directory
/// is new. It is an empty Git repository, so Git run there does not reach the principal checkout. Its
/// one file is a `Cargo.toml` that holds `[workspace]` and `resolver = "2"` alone, so
/// a package made under it joins that workspace rather than one Cargo finds above it, and a cargo
/// command run there that names a package of the project refuses. No scratch directory of any take
/// is deleted.
///
/// Exit 0 once every agent holds its slot.
///
/// # Errors
///
/// An `Err`, the command could not run, where, writing nothing:
///
/// - `agents` is empty, holds a name [`crate::parse_agent`] refuses, or names an agent twice;
/// - `GIT_INDEX_FILE` is set;
/// - `at` names no commit, with git's reason, or `root` lies in no repository;
/// - `target/` is not ignored in `root` by the project's ignore files or the clone's
///   `.git/info/exclude`: the message names the rule to add.
///
/// - the commit tracks files under `target/`.
///
/// And where, after its first write, a new
/// slot it made is skipped, as its warning says, a directory of the pool cannot be read, a file of
/// the pool cannot be written, or git cannot add a new slot: the take's leases are then removed,
/// its record written with its end. Discarded experiments cannot be restored.
/// A stdout that cannot be written ends
/// the take the same way, then the process with exit 2, since the caller never receives the take
/// id.
pub fn take(root: &Path, args: &TakeArgs) -> Result<ExitCode, String> {
    let now = now();
    let mut warnings = Vec::new();
    let taken = take_slots(root, args, now, &mut warnings);
    for warning in &warnings {
        let _ = writeln!(std::io::stderr(), "warning: {warning}");
    }
    let taken = taken?;
    // The whole output in one write: the take id reaches the caller, who releases by it, only
    // through it, so a take whose output cannot be written ends its leases before it exits 2,
    // rather than leave them held under an id no one received.
    if let Err(e) = try_write(format_args!("{}", taken_text(&taken, args.json))) {
        if let Ok(pool) = Pool::open(root) {
            let leased: Vec<(String, u32)> = taken
                .slots
                .iter()
                .map(|s| (s.agent.clone(), s.slot))
                .collect();
            abandon(&pool, &taken.take, &taken.commit, &leased, now);
        }
        exit_on(&e);
    }
    Ok(ExitCode::SUCCESS)
}

/// What [`take`] prints for `taken`: one JSON object with `json`, lines otherwise, each ending
/// with a line feed.
fn taken_text(taken: &Taken, json: bool) -> String {
    if json {
        return format!("{}\n", taken_json(taken));
    }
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
    json!({"take": taken.take, "commit": taken.commit, "slots": slots})
}

/// The `Cargo.toml` a take writes into each agent's scratch directory, per
/// `design@worktree-pool@scratch-holds-a-workspace-of-its-own`.
const SCRATCH_WORKSPACE: &str = "[workspace]\nresolver = \"2\"\n";

/// What a `target/` left unignored breaks for a take.
const BUILD_VISIBLE: &str = "build output could be tracked as project work";

/// The take itself, at `now`: what [`take`] prints, and each
/// warning pushed onto `warnings`, those before a refusal included.
pub(crate) fn take_slots(
    root: &Path,
    args: &TakeArgs,
    now: u64,
    warnings: &mut Vec<String>,
) -> Result<Taken, String> {
    // The refusals that write nothing.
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
    let pool = Pool::open(root)?;
    // A project can lie in a subdirectory of its repository: its build's `target/` is then under
    // that directory, in `root` and in each slot alike, and the question names that path.
    let prefix = require_target_ignored(root, BUILD_VISIBLE)?;
    // A slot keeps its build there from one take to the next, so a commit's own files would mix
    // with it. Asked before a slot is touched, since the slots themselves are not at fault.
    if tracked_at(root, &commit, "target").map_err(|e| e.to_string())? {
        return Err(format!(
            "the commit {commit} tracks files under {prefix}target/, where a slot keeps its build. \
             Examine that commit in a worktree of its own. Nothing was written."
        ));
    }
    pool.require_allocation()?;
    pool.takes()?;
    warn_about_slots(&pool, now, warnings)?;

    // The first write: the take's scratch directory, created exclusively, which gives it its id.
    let take = new_take_id(&pool, now)?;
    let mut leased: Vec<(String, u32)> = Vec::new();
    let to = ResetTo {
        commit: &commit,
        prefix: &prefix,
    };
    let result = lease_all(&pool, &take, &to, &args.agents, now, &mut leased, warnings);
    if let Err(why) = result {
        abandon(&pool, &take, &commit, &leased, now);
        return Err(why);
    }

    let finish = || -> Result<Vec<Leased>, String> {
        let mut slots = Vec::new();
        for (agent, n) in &leased {
            let scratch = pool.scratch_of(&take).join(agent);
            std::fs::create_dir(&scratch)
                .map_err(|e| format!("cannot create {}: {e}", scratch.display()))?;
            // A workspace of the agent's own, so a package made under its directory joins it
            // rather than the main checkout's, which Cargo finds above, per
            // `design@worktree-pool@scratch-holds-a-workspace-of-its-own`. Written in the directory
            // the line above created, so it overwrites nothing.
            let manifest = scratch.join("Cargo.toml");
            std::fs::write(&manifest, SCRATCH_WORKSPACE)
                .map_err(|e| format!("cannot write {}: {e}", manifest.display()))?;
            // Git looks upwards too, and would otherwise find the principal checkout.
            // Without the sample hooks, which nobody here would use.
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
                commit: commit.clone(),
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
            abandon(&pool, &take, &commit, &leased, now);
            Err(format!("{why}; the take's leases were removed"))
        }
    }
}

/// End a take that failed after its first write, at `now`: remove the lease of each slot of
/// `leased`, and write the take's record with its release time, so that `prune` ages its scratch
/// directory, which a take directory with no record would keep for ever. Every path that ends a
/// take after its first write calls it, so they leave one state. Nothing is deleted. A lease that
/// cannot be removed stays, which `list` shows and `release` ends; a record that cannot be written
/// stays absent.
fn abandon(pool: &Pool, take: &str, commit: &str, leased: &[(String, u32)], now: u64) {
    for (_, n) in leased {
        let _ = unlock_worktree(&pool.slot_path(*n));
    }
    let record = TakeRecord {
        time: now,
        commit: commit.to_string(),
        agents: leased.to_vec(),
        released: Some(now),
    };
    let _ = pool.write_take_record(take, &record);
}

/// Push a warning for each slot no take can use, with the reason, and for each lease of the pool
/// older than [`STALE_LEASE_SECONDS`], with its holder.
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

/// Create the take's scratch directory under an id made from `now`, `-2`, `-3` and so on added
/// where a take of the same second holds it, and give the id.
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
        // Someone can delete an old report's directory and leave its record.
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

/// Lease a slot for each agent, pushing each onto `leased` as it is leased.
fn lease_all(
    pool: &Pool,
    take: &str,
    to: &ResetTo<'_>,
    agents: &[String],
    now: u64,
    leased: &mut Vec<(String, u32)>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    // Warn once per skipped slot, even in a multi-agent allocation.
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

/// Lease one slot: the lowest free one, or a new slot where none is free. A slot in `skipped` is passed over, and a slot this
/// call skips is added to it.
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
            // Not kept in `skipped`: another holder's lease can end within the take.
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
            // Another take leased the new slot before this one did: the next number is made.
            Reset::Held => {}
            // A new slot holds nothing of an earlier lease, so what skips it would skip every
            // new slot, and making the next would never end.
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

/// What every slot of one take is reset to: the commit, and the project's path from its
/// worktree's top, as [`worktree_prefix`] spells it, under which its `target/` lies.
#[derive(Clone, Copy)]
struct ResetTo<'a> {
    commit: &'a str,
    prefix: &'a str,
}

/// What [`reset_slot`] did with a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reset {
    /// Leased, detached and cleaned.
    Taken,
    /// Leased by another holder, and left as it was.
    Held,
    /// Skipped, with a warning, and left unleased.
    Skipped,
}

/// Make a new slot, the lowest number that has no directory and that git does not list, detached at `commit`, and
/// write its slot state, its last take `take` and its last use `now`, so a slot whose take then
/// fails is aged by `prune` like any other, rather than skipped for ever as one with no state. The
/// directory is created exclusively before git adds the worktree into it, since git accepts an
/// existing empty directory, so two takes that pick one number at once never add two worktrees at
/// one path: the loser moves to the next number.
fn new_slot(pool: &Pool, commit: &str, take: &str, now: u64) -> Result<u32, String> {
    let worktrees = pool.worktrees();
    std::fs::create_dir_all(&worktrees)
        .map_err(|e| format!("cannot create {}: {e}", worktrees.display()))?;
    // Git refuses the place of a held slot whose directory was deleted by hand.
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
            // The empty directory this run created, and nothing else.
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

/// The refusal of a take whose add of the slot at `path` failed with `e` after git made and
/// registered the worktree, as a `post-checkout` hook that fails makes it, a linked worktree
/// holding a `.git` file; `None` where git made none. Such a worktree holds no slot state and no
/// lease, and its checkout ran a hook that failed, so its tree may be incomplete, as an LFS
/// checkout's is where `git-lfs` is missing: a later take would lease it as a slot, so it is
/// removed, as `feature` removes its own, and the refusal names git's error and whether the
/// removal succeeded.
fn made_then_failed(pool: &Pool, path: &Path, commit: &str, e: &io::Error) -> Option<String> {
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

/// Reclaim only a verified slot under this take's lock.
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
        if pool.lease(n).ok().flatten() == Some(Lease::Pool(holder.clone())) {
            let _ = unlock_worktree(&path);
        }
        warnings.push(format!("slot {n} is skipped: {why}"));
        Ok(Reset::Skipped)
    };
    let prepare = || -> Result<(), String> {
        let record = verify_slot(pool, n)?;
        if crate::pool::plain_directory(&record)? {
            std::fs::remove_dir_all(&record).map_err(|e| e.to_string())?;
        }
        reset_detached_slot(&path, commit).map_err(|e| e.to_string())?;
        // A post-checkout hook can alter the index, checkout or private state.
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

    /// If Git refuses both attempts before checkout, the next take can still
    /// claim the lowest number. Mutation caught in `new_slot` by removing the
    /// call to `std::fs::remove_dir` on the empty directory.
    #[test]
    fn a_refused_add_leaves_no_empty_directory() {
        let repo = Repo::new("refused-slot");
        let pool = Pool::open(&repo.root()).unwrap();
        let error = new_slot(&pool, "absent-revision", &take_id_base(NOW), NOW).unwrap_err();
        assert!(error.contains("cannot add a slot"), "{error}");
        assert!(!pool.slot_path(1).try_exists().unwrap());
        assert_eq!(slot_numbers(&repo.take(&["reader"], NOW).unwrap()), [1]);
    }

    /// The claim: a package that `cargo new` makes in an agent's scratch directory joins the
    /// workspace the take wrote there, and leaves the main checkout's manifest unchanged, where the
    /// main checkout is a workspace whose directory holds the pool. Mutation checked, in
    /// `take_slots`: the write of `SCRATCH_WORKSPACE` made `std::io::Result::Ok(())`, no file
    /// written, so `cargo new` adds the package to the main checkout's `members`; caught.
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

    /// The claim: a take of N agents leases N distinct slots and N distinct scratch directories,
    /// each slot detached at the commit with its lease held by the take, and a second take while
    /// they are leased makes N new slots; each scratch directory holds an empty repository and the
    /// workspace manifest, its resolver named. Mutation checked, in `reset_slot`: `Ok(false) => return
    /// Ok(Reset::Held)` made `Ok(false) => {}`, so a leased slot is taken again; caught. Mutation
    /// checked, in `SCRATCH_WORKSPACE`: the `resolver` line removed, which the test of `cargo new`
    /// lets pass; caught.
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

    /// The claim: two takes that run at once never share a slot: each slot is leased by one take,
    /// the loser of a slot number or of a lease moving to the next (P3), and two takes in one
    /// second get distinct ids, the second with `-2`. Mutations checked: in `new_take_id`,
    /// `format!("{base}-{n}")` made `format!("{base}.{n}")`; caught. In `new_slot`:
    /// the `AlreadyExists` arm's `continue` made `{}`, so two takes add a worktree at one path;
    /// caught.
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

    /// The claim: a take of several agents judges a free slot it skips once, so the slot's warning
    /// is printed once, not once per agent, and each agent takes another slot. Mutation checked, in
    /// `lease_one`: `skipped.insert(n);` made `let _ = n;`; caught.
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

    /// The claim: where the rules that count do not ignore `target/` in the worktree the take runs
    /// in, the take refuses, names the rule to add, and writes nothing: no pool directory, no
    /// slot, no scratch. Mutation checked, in `require_target_ignored` of the module `target_rule`:
    /// `if !ignored {` made `if false {`; caught, as `a_refused_feature_writes_nothing` catches it.
    #[test]
    fn an_unignored_target_is_refused_naming_the_rule_and_nothing_is_written() {
        let repo = Repo::with_files("unignored", &[("README.md", "# R\n")]);
        let why = repo.take(&["a"], NOW).expect_err("refused");
        assert!(why.contains("add the rule `/target/`"), "{why}");
        assert!(why.contains(".git/info/exclude"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    /// The build survives a take at a commit older than the ignore rule. The clean names the
    /// directory it keeps, so the rules of the commit do not matter.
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

    /// A commit that tracks `target/` is refused before any slot is touched, and an index that
    /// tracks it does not keep a slot from the next take.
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

    /// A released slot is taken again in whatever state Git was left, and shows none of it.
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
                // Each stops on its conflict, which is the state wanted here.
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

    /// A holder's `git merge --autostash` stopped on a conflict. Git keeps the edit beside the
    /// slot, and a checkout would then put it on the stash that every session shares.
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
        run(&slot, &["merge", "--autostash", &repo.head()]).expect_err("a conflict");
        repo.release_all(&taken);
        let next = repo.take(&["b"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&next), [1]);
        assert!(run(&repo.root(), &["stash", "list"]).unwrap().is_empty());
    }

    /// The older way to make a sparse checkout is a setting that all worktrees share.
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

    /// A held slot whose directory was deleted by hand stays registered, and git refuses its place.
    /// The next number is used.
    #[test]
    fn a_held_slot_without_its_directory_does_not_stop_a_take() {
        let repo = Repo::new("directory-gone");
        let held = repo.take(&["a"], NOW).expect("a take");
        std::fs::remove_dir_all(&held.slots[0].path).expect("deleted");
        let next = repo.take(&["b"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&next), [2]);
    }

    /// Git copies a sparse checkout into each worktree it adds. A slot still gets every file, since
    /// its user is there to examine the commit, and a feature worktree keeps the clone's choice.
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
        let made = crate::feature::feature_worktree(&repo.root(), &args).expect("a feature");
        assert!(made.path.join("src/lib.rs").is_file());
        assert!(!made.path.join("big").exists());
    }

    /// The claim: a take that fails after its first write, here where the pool's slot states
    /// cannot be written, ends every lease it made and writes its take record with its release
    /// time, as a take that fails while leasing does, so `prune` can age its scratch directory.
    /// Mutations checked, in `abandon`: the loop `for (_, n) in leased { let _ =
    /// unlock_worktree(&pool.slot_path(*n)); }` removed; caught. `let _ =
    /// pool.write_take_record(take, &record);` made `let _ = &record;`; caught.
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
        assert!(why.contains("the take's leases were removed"), "{why}");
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

    /// The claim: a slot whose directory was deleted by hand, whose record git keeps, is made
    /// again by the next take that needs a new slot.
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

    /// The claim: where git fails after it made the worktree of a new slot, as a `post-checkout`
    /// hook that exits 1 makes it, the take is refused and the worktree removed, so a take with the
    /// hook gone leases slot 1; the refusal carries git's first error, not that of a second add at
    /// the path. Mutations checked, in `new_slot`: `if path.join(".git").exists() {` made `if false
    /// {`; the removal's `remove_worktree(&pool.root, &path)` made `Ok::<(), std::io::Error>(())`; and
    /// the refusal's `{e}` removed; each caught.
    #[cfg(unix)]
    #[test]
    fn a_failure_of_git_after_it_made_a_slot_removes_its_worktree() {
        use std::os::unix::fs::PermissionsExt as _;
        let repo = Repo::new("take-hook-fails");
        let hooks = repo.root().join(".git").join("failing-hooks");
        std::fs::create_dir_all(&hooks).expect("a hooks directory");
        let hook = hooks.join("post-checkout");
        std::fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("a hook");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
        let set_hooks = |dir: &Path| {
            git(&repo.root())
                .args([
                    "config",
                    "core.hooksPath",
                    dir.to_str().expect("a UTF-8 path"),
                ])
                .output()
                .expect("configured")
        };
        set_hooks(&hooks);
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
        set_hooks(&repo.root().join(".git").join("no-hooks"));
        let taken = repo.take(&["b"], NOW + 10).expect("a take with no hook");
        assert_eq!(slot_numbers(&taken), vec![1]);
    }

    /// The claim: for a project in a subdirectory of its repository, whose own `.gitignore` ignores
    /// `/target/` and whose repository's top ignores nothing, a take run from the project's
    /// directory is not refused in the slot, and the target it prints is the project's `target/`
    /// in the slot. Mutations checked, in `reset_slot`: `&format!("{prefix}target/")` made
    /// `"target/"`, which asks of the slot's top; caught. In `take_slots`:
    /// `path.join(&prefix).join("target")` made `path.join("target")`; caught.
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

    /// The claim: for a project in a subdirectory of its repository whose ignore rules leave its
    /// `target/` unignored, the refusal before any write names the project's own `.gitignore`.
    /// Mutation checked, in `take_slots`: the refusal's `&prefix,` made `"",`; caught.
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

    /// The claim: a take into a new slot, which holds no `target/` yet, under a `/target/` rule
    /// of `.gitignore`, does not refuse, since the question spells `target/` with its trailing
    /// slash.
    #[test]
    fn a_new_slot_without_a_target_under_a_directory_rule_is_not_refused() {
        let repo = Repo::with_files(
            "new-slot",
            &[(".gitignore", BOTH_RULES), ("README.md", "# R\n")],
        );
        let taken = repo.take(&["a"], NOW).expect("not refused");
        assert!(!taken.slots[0].target.exists());
        assert_eq!(taken.slots[0].target, taken.slots[0].path.join("target"));
    }

    /// The claim: an agent named twice, and a name outside the plain words, are refused before any
    /// write. Mutation checked, in `take_slots`: `if !names.insert(entry.name.as_str())` made
    /// `if false && !names.insert(entry.name.as_str())`; caught.
    #[test]
    fn a_repeated_or_malformed_agent_name_is_refused_writing_nothing() {
        let repo = Repo::new("names");
        let why = repo.take(&["a", "b", "a"], NOW).expect_err("refused");
        assert!(why.contains("named twice"), "{why}");
        let args = TakeArgs {
            agents: vec!["../up".to_string()],
            at: None,
            json: false,
        };
        let why = take_slots(&repo.root(), &args, NOW, &mut Vec::new()).expect_err("refused");
        assert!(why.contains("is refused"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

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

    #[cfg(unix)]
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
            std::os::unix::fs::symlink(&outside, path).unwrap();
        }
        repo.release_all(&taken);
        let next = repo.take(&["next"], NOW + 1).unwrap();
        assert_eq!(slot_numbers(&next), [1]);
        assert!(!next.slots[0].target.exists(), "the link is gone");
        assert_eq!(
            std::fs::read_to_string(outside.join("valuable")).unwrap(),
            "keep"
        );
    }

    /// The claim: a take deletes no scratch directory of an earlier take, and the clean of a slot
    /// reaches no scratch directory, while it deletes a file left in the slot under the earlier
    /// lease and keeps the slot's ignored `target/`. Mutations checked: in `reset_slot`,
    /// the call of `clean_slot` made `Ok::<(), io::Error>(())`, so the left file stays; caught. In
    /// `take_slots`, the scratch's `std::fs::create_dir(&scratch)` preceded by
    /// `let _ = std::fs::remove_dir_all(pool.scratch_root());`, a take that empties the scratch of
    /// earlier takes; caught.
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

    /// The claim: a lease older than 24 hours is reported with its holder, and a younger one is
    /// not (P2). The lease is made old by its holder's time, not by waiting. Mutations checked, in
    /// `warn_stale_leases`: `> STALE_LEASE_SECONDS` made `> STALE_LEASE_SECONDS * 2`; caught.
    /// `now.saturating_sub(holder.time) > STALE_LEASE_SECONDS` made
    /// `now.saturating_sub(holder.time) >= STALE_LEASE_SECONDS / 2`; caught, the young lease aged
    /// 23 hours.
    #[test]
    fn a_lease_older_than_a_day_is_reported_with_its_holder() {
        let repo = Repo::new("stale");
        let old = repo.take(&["sleeper"], NOW).expect("a take");
        // 23 hours old at the third take, so a bound lowered from below is caught too.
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

    /// The claim: the JSON of a take is one object holding the take id, the commit, and per agent
    /// its name, its slot and its paths.
    #[test]
    fn the_json_of_a_take_is_one_object_with_every_field() {
        let repo = Repo::new("json");
        let taken = repo.take(&["a"], NOW).expect("a take");
        let value = taken_json(&taken);
        assert_eq!(value["take"], taken.take);
        assert_eq!(value["commit"], repo.head());
        let slot = &value["slots"][0];
        assert_eq!(slot["agent"], "a");
        assert_eq!(slot["slot"], 1);
        for key in ["path", "target", "scratch"] {
            assert!(Path::new(slot[key].as_str().expect(key)).is_absolute());
        }
    }

    /// The claim: a take that fails still names the old holders and the slots it skipped, which can
    /// be why it failed. Mutation checked, in `take_slots`: `warn_about_slots` handed a vector of its
    /// own in place of `warnings`; caught.
    #[test]
    fn a_failed_take_keeps_its_warnings() {
        let repo = Repo::new("take-failed-warns");
        let old = repo.take(&["prior"], NOW).expect("a take");
        let mut warnings = Vec::new();
        let later = NOW + STALE_LEASE_SECONDS + 1;
        // A directory where the state of the next slot goes makes the take fail.
        std::fs::create_dir(repo.pool_dir().join("slots/2")).expect("a directory");
        let args = repo.args(&["new"], None);
        take_slots(&repo.root(), &args, later, &mut warnings).expect_err("refused");
        assert!(warnings.iter().any(|w| w.contains("prior")), "{warnings:?}");
        assert!(holder(&old.slots[0].path).is_some());
    }
}
