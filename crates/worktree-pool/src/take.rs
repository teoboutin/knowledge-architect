//! `take`: one slot leased per agent named, at one commit, each reset to that commit, with a
//! scratch directory per agent and a build job count.
//!
//! The order is fixed by what each step may lose. Every refusal that needs no slot comes before
//! the first write: the arguments, `GIT_INDEX_FILE`, the commit, and whether `target/` is ignored
//! in the worktree the take runs in. Then, for each agent, a slot is leased before anything is
//! read or written in it, so two takes never reset one slot; a slot whose tracked files differ
//! from its HEAD, that holds a mutation record, or that holds a commit no ref reaches past the
//! commit its last take detached it at, is released and
//! skipped, since its reset could lose work the project records nowhere else, as
//! `path@worktree-pool@src/unrecorded.rs` judges it, a slot the take itself makes, which holds
//! nothing of an earlier lease, excepted; the detach comes before the second ignore question, since the rules
//! that count are those of the commit taken; and the clean comes last, so a refusal at the second
//! question deletes nothing.
//!
//! Why: `design@worktree-pool@take-resets-slot`,
//! `design@worktree-pool@take-deletes-unignored-untracked-files`,
//! `design@worktree-pool@clean-needs-no-owner-word`,
//! `design@worktree-pool@clean-keeps-ignored-paths`,
//! `design@worktree-pool@clean-under-the-pin`,
//! `design@worktree-pool@slot-naming`, `design@worktree-pool@kind-is-a-preference`,
//! `design@worktree-pool@scratch-per-agent-of-a-take`,
//! `design@worktree-pool@scratch-holds-a-workspace-of-its-own` and
//! `design@worktree-pool@build-jobs-bound`.

use crate::agent::{check_entry, AgentEntry};
use crate::lease::{Holder, Lease, STALE_LEASE_SECONDS};
use crate::output::{exit_on, try_write};
use crate::pool::{Pool, SlotState, TakeRecord};
use crate::target_rule::{require_target_ignored, target_refusal};
use crate::time::{now, take_id_base};
use crate::unrecorded::unrecorded_work;
use knowledge_architect_git::{
    add_detached_worktree, clean_untracked, commit_of, detach_at, ignores, lock_worktree,
    prune_worktrees, unlock_worktree,
};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io;
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@stderr-written-with-its-error-ignored`.
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worktree take` takes.
#[derive(Clone, Debug, Default)]
pub struct TakeArgs {
    /// One entry per agent, each leased its own slot and given its own scratch directory; at least
    /// one, and no name twice. Each entry is checked as [`crate::parse_agent`] checks it.
    pub agents: Vec<AgentEntry>,
    /// The commit every slot is detached at, as a revision `git rev-parse` reads, resolved once
    /// before any write; HEAD of the worktree the take runs in where `None`.
    pub at: Option<String>,
    /// Print one JSON object rather than lines.
    pub json: bool,
}

/// One agent's slot, as a take leased it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leased {
    /// Agent and preference supplied by the caller.
    pub entry: AgentEntry,
    /// Number identifying the slot within the shared pool.
    pub slot: u32,
    /// Absolute checkout path.
    pub path: PathBuf,
    /// Build output directory for this slot.
    pub target: PathBuf,
    /// This agent's own scratch directory for the take.
    pub scratch: PathBuf,
    /// Suggested parallel build jobs.
    pub jobs: usize,
}

/// One successful allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// Identity required by [`crate::release_take`].
    pub take: String,
    /// Resolved revision shared by the slots.
    pub commit: String,
    /// One lease per agent in request order.
    pub slots: Vec<Leased>,
}

/// The allocation result and any warnings preceding success or failure.
#[derive(Debug)]
#[must_use]
pub struct LeaseOutcome {
    /// Old holders and skipped slots that may require investigation.
    pub warnings: Vec<String>,
    /// Leases to account for, or the reason the allocation failed.
    pub result: Result<Taken, String>,
}

/// Run the same allocation as [`take`] without printing. Record the take
/// identity before dispatch. Release by that identity only when the workers
/// have finished. A missing reply does not authorize reclaiming a lease.
pub fn lease(root: &Path, agents: Vec<AgentEntry>, at: Option<String>) -> LeaseOutcome {
    allocate(
        root,
        &TakeArgs {
            agents,
            at,
            json: false,
        },
        now(),
    )
}

fn allocate(root: &Path, args: &TakeArgs, now: u64) -> LeaseOutcome {
    let parallelism = std::thread::available_parallelism().map_or(1, usize::from);
    let mut warnings = Vec::new();
    let result = take_slots(root, args, now, parallelism, &mut warnings);
    LeaseOutcome { warnings, result }
}

/// Lease one slot per agent of `args`, at one commit, and print the take id, then, in the order the
/// agents are named, each agent's slot number, the slot's path, its target directory for `CARGO_TARGET_DIR`, its scratch
/// directory and its job count for `CARGO_BUILD_JOBS`; the target directory is the project's
/// `target/` in the slot, under the project's path from its worktree's top, which is empty unless
/// the project lies in a subdirectory of its repository; with `json`, one JSON object,
/// `{"take", "commit", "slots": [{"agent", "kind", "slot", "path", "target", "scratch", "jobs"}]}`.
/// Every path printed is absolute, as the system writes it.
///
/// A warning goes to stderr, in both modes, so the JSON on stdout stays one value: each lease older
/// than 24 hours, with its holder, and each slot skipped, with why. A slot is skipped where its
/// index hides entries, where tracked files differ from HEAD, where its git directory holds a mutation record of
/// `cargo x mutate`, where its HEAD reaches a commit that no ref reaches and that the commit its
/// last take detached it at does not reach, such as one an agent made in it, which a detach would
/// leave to the slot's reflog alone, or where git cannot detach or clean it; another free slot is
/// taken, or a new one made. A slot at its last take's commit is never skipped on that ground,
/// whether a ref reaches that commit or not, so a reword or a rebase of the branch it was taken at
/// skips no slot. A legacy slot without readable state and a current slot missing its own
/// Git administration marker are skipped. A slot whose state or take record is missing has no such commit, and is skipped
/// where its HEAD itself is a commit no ref reaches. Every slot taken is detached at the commit and cleaned of its untracked files that no
/// ignore rule covers, under the project's ignore files and the clone's `.git/info/exclude`; every
/// ignored file stays, unless the commit tracks its path: the detach then writes the commit's file
/// over it, as `git checkout` treats an ignored file as one it may overwrite. Each scratch directory
/// is new, and holds one file, a `Cargo.toml` that holds `[workspace]` and `resolver = "2"` alone, so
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
/// - `agents` is empty, holds an entry [`crate::parse_agent`] refuses, or names an agent twice;
/// - `GIT_INDEX_FILE` is set;
/// - `at` names no commit, with git's reason, or `root` lies in no repository;
/// - `target/` is not ignored in `root` by the project's ignore files or the clone's
///   `.git/info/exclude`: the message names the rule to add.
///
/// And where, after its first write, a slot it took at the commit leaves `target/` unignored, a new
/// slot it made is skipped, as its warning says, a directory of the pool cannot be read, a file of
/// the pool cannot be written, or git cannot add a new slot: the take's leases are then removed,
/// its record written with its end, and nothing is deleted but a worktree git made at a new slot's
/// path before it failed, as a failing `post-checkout` hook makes it, which holds no slot state. A stdout that cannot be written ends
/// the take the same way, then the process with exit 2, since the caller never receives the take
/// id.
pub fn take(root: &Path, args: &TakeArgs) -> Result<ExitCode, String> {
    let now = now();
    let LeaseOutcome {
        warnings,
        result: taken,
    } = allocate(root, args, now);
    for warning in &warnings {
        let _ = writeln!(std::io::stderr(), "warning: {warning}");
    }
    let taken = taken?;
    // The whole output in one write: the take id reaches the caller, who releases by it, only
    // through it, so a take whose output cannot be written ends its leases before it exits 2,
    // rather than leave them held under an id no one received.
    if let Err(e) = try_write(format_args!("{}", taken_text(&taken, args.json))) {
        if let Ok(pool) = Pool::open(root) {
            let leased: Vec<(AgentEntry, u32)> = taken
                .slots
                .iter()
                .map(|s| (s.entry.clone(), s.slot))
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
            "{}  slot {}  {}  target {}  scratch {}  jobs {}\n",
            s.entry.name,
            s.slot,
            s.path.display(),
            s.target.display(),
            s.scratch.display(),
            s.jobs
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
                "agent": s.entry.name,
                "kind": s.entry.kind,
                "slot": s.slot,
                "path": s.path.to_string_lossy(),
                "target": s.target.to_string_lossy(),
                "scratch": s.scratch.to_string_lossy(),
                "jobs": s.jobs,
            })
        })
        .collect();
    json!({"take": taken.take, "commit": taken.commit, "slots": slots})
}

/// The `Cargo.toml` a take writes into each agent's scratch directory, per
/// `design@worktree-pool@scratch-holds-a-workspace-of-its-own`.
const SCRATCH_WORKSPACE: &str = "[workspace]\nresolver = \"2\"\n";

/// What a `target/` left unignored breaks for a take.
const SLOT_CLEAN_WOULD_DELETE: &str = "the clean of a slot would delete its build";

/// The take itself, at `now`, with `parallelism` the machine's: what [`take`] prints, and each
/// warning pushed onto `warnings`, those before a refusal included.
pub(crate) fn take_slots(
    root: &Path,
    args: &TakeArgs,
    now: u64,
    parallelism: usize,
    warnings: &mut Vec<String>,
) -> Result<Taken, String> {
    // The refusals that write nothing.
    if args.agents.is_empty() {
        return Err("name at least one agent to take a slot for".to_string());
    }
    let mut names = HashSet::new();
    for entry in &args.agents {
        check_entry(entry)?;
        if !names.insert(entry.name.as_str()) {
            return Err(format!(
                "the agent `{}` is named twice: each agent of a take gets a slot and a scratch \
                 directory of its own, named by the agent",
                entry.name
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
    let prefix = require_target_ignored(root, SLOT_CLEAN_WOULD_DELETE)?;
    pool.require_allocation()?;
    pool.takes()?;
    let jobs = jobs(parallelism, args.agents.len());
    warn_stale_leases(&pool, now, warnings)?;

    // The first write: the take's scratch directory, created exclusively, which gives it its id.
    let take = new_take_id(&pool, now)?;
    let mut leased: Vec<(AgentEntry, u32)> = Vec::new();
    let to = ResetTo {
        commit: &commit,
        prefix: &prefix,
    };
    let result = lease_all(&pool, &take, &to, &args.agents, now, &mut leased, warnings);
    // Leased in the order of `lease_order`, printed and recorded in the command line's.
    leased.sort_by_key(|(entry, _)| args.agents.iter().position(|a| a == entry));
    if let Err(why) = result {
        abandon(&pool, &take, &commit, &leased, now);
        return Err(why);
    }

    let finish = || -> Result<Vec<Leased>, String> {
        let mut slots = Vec::new();
        for (entry, n) in &leased {
            let scratch = pool.scratch_of(&take).join(&entry.name);
            std::fs::create_dir(&scratch)
                .map_err(|e| format!("cannot create {}: {e}", scratch.display()))?;
            // A workspace of the agent's own, so a package made under its directory joins it
            // rather than the main checkout's, which Cargo finds above, per
            // `design@worktree-pool@scratch-holds-a-workspace-of-its-own`. Written in the directory
            // the line above created, so it overwrites nothing.
            let manifest = scratch.join("Cargo.toml");
            std::fs::write(&manifest, SCRATCH_WORKSPACE)
                .map_err(|e| format!("cannot write {}: {e}", manifest.display()))?;
            pool.write_state(
                *n,
                &SlotState {
                    take: take.clone(),
                    kind: entry.kind.clone(),
                    taken: now,
                    released: None,
                },
            )?;
            let path = pool.slot_path(*n);
            slots.push(Leased {
                entry: entry.clone(),
                slot: *n,
                target: path.join(&prefix).join("target"),
                path,
                scratch,
                jobs,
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
fn abandon(pool: &Pool, take: &str, commit: &str, leased: &[(AgentEntry, u32)], now: u64) {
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

/// Push a warning for each lease of the pool older than [`STALE_LEASE_SECONDS`], with its holder.
fn warn_stale_leases(pool: &Pool, now: u64, warnings: &mut Vec<String>) -> Result<(), String> {
    for n in pool.slots()? {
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
        if !pool.reserve_take(&id)? {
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

/// The build job count of each slot of a take of `agents` agents: the machine's `parallelism`
/// divided among them, at least 1, per `design@worktree-pool@build-jobs-bound`.
fn jobs(parallelism: usize, agents: usize) -> usize {
    (parallelism / agents.max(1)).max(1)
}

/// The order in which a take leases its entries: every entry with a kind first, then every entry
/// without, each group in the command line's order, as indices into `agents`. An entry without a
/// kind takes any free slot, the lowest first, so leased before an entry with a kind it would take
/// the free slot whose last kind that entry names, which `design@worktree-pool@kind-is-a-preference`
/// gives that entry.
fn lease_order(agents: &[AgentEntry]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..agents.len()).collect();
    // A stable sort keeps the command line's order within each group.
    order.sort_by_key(|&i| agents[i].kind.is_none());
    order
}

/// The order in which an entry of kind `kind` tries the free slots, each given with its last kind:
/// the slots whose last kind is `kind` first, then the others, each group ascending as given. An
/// entry without a kind prefers no slot.
fn slot_order(slots: &[(u32, Option<String>)], kind: Option<&str>) -> Vec<u32> {
    let mut ordered: Vec<&(u32, Option<String>)> = slots.iter().collect();
    // A stable sort keeps the ascending order within each group.
    ordered.sort_by_key(|(_, last)| !(kind.is_some() && last.as_deref() == kind));
    ordered.into_iter().map(|(n, _)| *n).collect()
}

/// Lease a slot for each agent, in the order of [`lease_order`], pushing each onto `leased` as it
/// is leased.
fn lease_all(
    pool: &Pool,
    take: &str,
    to: &ResetTo<'_>,
    agents: &[AgentEntry],
    now: u64,
    leased: &mut Vec<(AgentEntry, u32)>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    // The slots this take skipped, each judged and warned on once. What skips a slot is either
    // what `unrecorded_work` finds, work no commit holds, a mutation record or a commit no ref
    // reaches, which stays for the length of one take, or a failure of git on the slot: its lock, a
    // detach, a question or a clean. A judgement again for the next agent would ask git the same
    // question and print the same warning. The cost, for a failure that ends within the take, is
    // one new slot for each later agent that would have taken this one.
    let mut skipped = HashSet::new();
    for entry in lease_order(agents).into_iter().map(|i| &agents[i]) {
        let holder = Holder {
            take: take.to_string(),
            agent: entry.name.clone(),
            time: now,
        };
        let n = lease_one(pool, entry, &holder, to, &mut skipped, warnings)?;
        leased.push((entry.clone(), n));
    }
    Ok(())
}

/// Lease one slot for `entry`: a free slot whose last kind is the entry's kind first, then any free
/// slot, in ascending order, then a new slot. A slot in `skipped` is passed over, and a slot this
/// call skips is added to it.
fn lease_one(
    pool: &Pool,
    entry: &AgentEntry,
    holder: &Holder,
    to: &ResetTo<'_>,
    skipped: &mut HashSet<u32>,
    warnings: &mut Vec<String>,
) -> Result<u32, String> {
    let existing: Vec<(u32, Option<String>)> = pool
        .slots()?
        .into_iter()
        .filter(|n| !skipped.contains(n))
        .map(|n| (n, pool.state(n).and_then(|s| s.kind)))
        .collect();
    for n in slot_order(&existing, entry.kind.as_deref()) {
        match reset_slot(pool, n, holder, to, Made::Earlier, warnings)? {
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
        match reset_slot(pool, n, holder, to, Made::ByThisTake, warnings)? {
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

/// Who made the slot [`reset_slot`] is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// An earlier take: the slot may hold what an earlier lease left, and is judged by
    /// [`unrecorded_work`] before it is reset.
    Earlier,
    /// This take, by [`new_slot`], detached at the take's own commit: the slot holds nothing of an
    /// earlier lease, and is never judged against an earlier take. Its state names this take,
    /// whose record is written only once every slot is leased, so the judgement would find no
    /// last take's commit, and would skip it wherever no ref reaches the commit `--at` names.
    ByThisTake,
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

/// Make a new slot, the lowest number whose directory does not exist, detached at `commit`, and
/// write its slot state, its last take `take` and its last use `now`, so a slot whose take then
/// fails is aged by `prune` like any other, rather than skipped for ever as one with no state. The
/// directory is created exclusively before git adds the worktree into it, since git accepts an
/// existing empty directory, so two takes that pick one number at once never add two worktrees at
/// one path: the loser moves to the next number.
fn new_slot(pool: &Pool, commit: &str, take: &str, now: u64) -> Result<u32, String> {
    let worktrees = pool.worktrees();
    std::fs::create_dir_all(&worktrees)
        .map_err(|e| format!("cannot create {}: {e}", worktrees.display()))?;
    let legacy = pool.legacy_numbers()?;
    for n in 1u32.. {
        if legacy.contains(&n)
            || worktrees
                .join(n.to_string())
                .try_exists()
                .map_err(|e| e.to_string())?
            || !pool.reserve_slot(n)?
        {
            continue;
        }
        let path = worktrees.join(n.to_string());
        match std::fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
        }
        // git keeps the record of a slot whose directory was deleted by hand, and refuses to add a
        // worktree at its path, "missing but already registered": `git worktree prune` deletes
        // the records of the worktrees whose directory is gone, a locked one's excepted, and the
        // add is tried once more. The prune is the one `prune` runs; a worktree of the clone whose
        // directory is gone loses its record to it, as to `git gc`. A worktree git made before it
        // failed ends the run at either add, as `made_then_failed` says, so the retry runs only
        // where git made nothing, and a second add never fails on the path the first one filled.
        let mut added = add_detached_worktree(&pool.root, &path, commit);
        if let Err(e) = &added {
            if let Some(refusal) = made_then_failed(pool, &path, commit, e) {
                return Err(refusal);
            }
        }
        if let Err(first) = added {
            added = prune_worktrees(&pool.root)
                .map_err(|_| first)
                .and_then(|()| add_detached_worktree(&pool.root, &path, commit));
        }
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
                kind: None,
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

/// Lease slot `n` for `holder` and reset it to `to`'s commit, as [`Reset`] says; `Err`, the slot
/// unleased and nothing deleted, where the project's `target/` is not ignored at that commit. A
/// slot `made` by an earlier take is first judged by [`unrecorded_work`], as [`Made`] says.
fn reset_slot(
    pool: &Pool,
    n: u32,
    holder: &Holder,
    to: &ResetTo<'_>,
    made: Made,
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
        let _ = unlock_worktree(&path);
        warnings.push(format!("slot {n} is skipped: {why}"));
        Ok(Reset::Skipped)
    };
    if made == Made::Earlier {
        if let Some(why) = unrecorded_work(pool, n) {
            return skip(why);
        }
    } else if let Err(e) = crate::unrecorded::check_checkout(&path, commit, None) {
        return skip(e.to_string());
    }
    if let Err(e) = detach_at(&path, commit) {
        return skip(format!("git cannot detach it at {commit}: {e}"));
    }
    // A hook can change files or the index on checkout, even in a new slot.
    if let Err(e) = crate::unrecorded::check_checkout(&path, commit, None) {
        return skip(e.to_string());
    }
    // Asked from the slot's top, where the directory of a project in a subdirectory may not exist
    // at `commit`, of the path that directory's `target/` has there.
    match ignores(&path, &format!("{prefix}target/")) {
        Ok(true) => {}
        Ok(false) => {
            let _ = unlock_worktree(&path);
            return Err(target_refusal(
                &format!("in slot {n}, {}, at commit {commit},", path.display()),
                prefix,
                SLOT_CLEAN_WOULD_DELETE,
                "The take's leases were removed, and nothing was deleted.",
            ));
        }
        Err(e) => return skip(e.to_string()),
    }
    if let Err(e) = clean_untracked(&path) {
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
    /// call to `std::fs::remove_dir` on the empty reservation.
    #[test]
    fn refused_add_releases_the_empty_reservation() {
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
    /// they are leased makes N new slots; each scratch directory holds the workspace manifest alone,
    /// its resolver named. Mutation checked, in `reset_slot`: `Ok(false) => return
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
            assert_eq!(dir_names(&s.scratch), vec!["Cargo.toml".to_string()]);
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

    /// The claim: a free slot whose tracked file is modified is skipped, its change kept, and
    /// reported; another slot is taken. Mutation checked, in `unrecorded_work` of
    /// `path@worktree-pool@src/unrecorded.rs`: the tracked-changes match's `Ok(false) => {}` made
    /// `Ok(_) => {}`; caught.
    #[test]
    fn a_slot_with_a_modified_tracked_file_is_skipped_and_reported() {
        let repo = Repo::new("dirty");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let slot = &first.slots[0].path;
        std::fs::write(slot.join("README.md"), "a change no commit holds\n").expect("a change");
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![2]);
        assert_eq!(
            std::fs::read_to_string(slot.join("README.md")).expect("the file"),
            "a change no commit holds\n"
        );
        assert!(holder(slot).is_none(), "the skipped slot is left unleased");
        assert!(
            warnings
                .iter()
                .any(|w| w.starts_with("slot 1 is skipped: its tracked files differ")),
            "{warnings:?}"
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
        std::fs::write(slot.join("README.md"), "a change no commit holds\n").expect("a change");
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

    /// The claim: a free slot whose git directory holds a mutation record is skipped and reported,
    /// the record kept. Mutation checked, in `unrecorded_work`: `Ok(record) if record.exists()`
    /// made `Ok(record) if !record.exists()`; caught.
    #[test]
    fn a_slot_with_a_mutation_record_is_skipped_and_reported() {
        let repo = Repo::new("record");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let record = mutation_record(&first.slots[0].path);
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![2]);
        assert!(record.join("pre-image").is_file(), "the record is kept");
        assert!(
            warnings
                .iter()
                .any(|w| w.starts_with("slot 1 is skipped: its git directory holds the record")),
            "{warnings:?}"
        );
    }

    /// The claim: a free slot holding a commit made in it past its last take's commit, which no
    /// ref reaches, is skipped and reported, its HEAD kept; another slot is taken. Mutation
    /// checked, in `unrecorded_work` of `path@worktree-pool@src/unrecorded.rs`:
    /// `Ok(None) => None,` made `Ok(_) => None,`; caught.
    #[test]
    fn a_slot_holding_a_commit_no_ref_reaches_is_skipped_and_reported() {
        let repo = Repo::new("unreached");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let slot = &first.slots[0].path;
        let made = commit_in(slot, "an agent's commit");
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![2]);
        assert_eq!(
            commit_of(slot, "HEAD").expect("HEAD"),
            made,
            "its HEAD is kept"
        );
        assert!(holder(slot).is_none(), "the skipped slot is left unleased");
        let expected = format!(
            "slot 1 is skipped: it holds {made}, a commit no ref reaches, such as one made in the \
             slot, past {}",
            first.commit
        );
        assert!(
            warnings.iter().any(|w| w.starts_with(&expected)),
            "{warnings:?}"
        );
    }

    /// The claim: a free slot detached at its last take's commit is taken where no ref reaches
    /// that commit any longer, the branch that held it rewritten as a reword or a rebase rewrites
    /// it. Mutation checked, in `unrecorded_work`:
    /// `.map(|record| record.commit);` made `.map(|record| record.commit).filter(|_| false);`,
    /// which judges every slot as one with no record of its last take; caught.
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

    /// The claim: a free slot holding a commit made in it that a ref reaches, a branch made at it,
    /// is taken. Mutation checked, in `unreached_commit_since` of `path@git@src/worktree.rs`:
    /// `"--glob=refs/*"` made `"--glob=refs/tags/*"`, which counts no branch as a ref; caught.
    #[test]
    fn a_slot_holding_a_commit_a_ref_reaches_is_taken() {
        let repo = Repo::new("reached");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        let slot = &first.slots[0].path;
        commit_in(slot, "an agent's commit");
        git(slot)
            .args(["branch", "kept"])
            .output()
            .expect("a branch at the agent's commit");
        let mut warnings = Vec::new();
        let second = repo
            .take_warned(&["a"], NOW + 10, &mut warnings)
            .expect("a take");
        assert_eq!(slot_numbers(&second), vec![1], "{warnings:?}");
    }

    /// The claim: a free slot whose last take has no record, at a commit no ref reaches any
    /// longer, is skipped and reported, since the pool cannot tell that commit from one made in
    /// the slot. Mutation checked, in `unrecorded_work`:
    /// `unreached_commit_since(path, since.as_deref())` made
    /// `unreached_commit_since(path, Some(since.as_deref().unwrap_or("HEAD")))`, which reads a
    /// missing record as the slot's HEAD; caught.
    #[test]
    fn a_slot_with_no_record_of_its_last_take_at_a_commit_no_ref_reaches_is_skipped() {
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
        assert_eq!(slot_numbers(&second), vec![2]);
        assert!(
            warnings
                .iter()
                .any(|w| w.starts_with("slot 1 is skipped: it holds")
                    && w.contains("the pool holds no record")),
            "{warnings:?}"
        );
    }

    /// The claim: a take whose `--at` names a commit no ref reaches takes the new slots it makes,
    /// each detached at that commit, since a slot the take itself made is never judged against an
    /// earlier take. Mutation checked, in `reset_slot`: `if made == Made::Earlier {` made
    /// `if true {`, which judges a new slot whose state names a take with no record yet; caught.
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

    /// The claim: a take at a commit whose rules leave `target/` unignored, refused in the slot
    /// after the detach, deletes nothing of the slot, its untracked file and its build included,
    /// and leaves the slot unleased (P6). Mutations checked, in `reset_slot`: the refusal's
    /// `let _ = unlock_worktree(&path);` made `let _ = clean_untracked(&path);`, which deletes and
    /// keeps the lease; caught. The refusal comes in the first agent's slot, since every slot of
    /// one take is detached at one commit, whose rules decide alike, so no test reaches the removal
    /// of an earlier slot's lease in `take_slots`.
    #[test]
    fn a_refusal_in_a_slot_after_the_detach_deletes_nothing() {
        let repo = Repo::new("late-refusal");
        let first = repo.take(&["a", "b"], NOW).expect("a take");
        repo.release_all(&first);
        for s in &first.slots {
            write(&s.path, "target/debug/build.txt", "a build\n");
            write(&s.path, "notes.txt", "an untracked file\n");
        }
        // A commit whose .gitignore holds no target rule, then HEAD with the rule again, so the question
        // asked in the worktree the take runs in passes and the one asked in a slot does not.
        let old = repo.commit_files(&[(".gitignore", WORKTREES_ONLY)], "the rule is dropped");
        repo.commit_files(&[(".gitignore", BOTH_RULES)], "the rule is back");
        let why = repo
            .take_at(&["a", "b"], &old, NOW + 10)
            .expect_err("refused in a slot");
        assert!(why.contains("in slot 1"), "{why}");
        assert!(why.contains("nothing was deleted"), "{why}");
        for s in &first.slots {
            assert!(s.path.join("target/debug/build.txt").is_file());
            assert!(s.path.join("notes.txt").is_file());
            assert!(holder(&s.path).is_none(), "the take's leases are removed");
        }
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

    /// The claim: a new slot made by a take that is then refused holds a slot state, so `prune`
    /// removes it once it is past the age, rather than skipping it for ever as a slot with no
    /// state. Mutation checked, in `new_slot`: its `pool.write_state(n, &SlotState { ... })?;`
    /// made `let _ = (take, now);`; caught.
    #[test]
    fn a_new_slot_of_a_refused_take_is_pruned_by_its_age() {
        let repo = Repo::with_files(
            "refused-new",
            &[(".gitignore", WORKTREES_ONLY), ("README.md", "# R\n")],
        );
        let old = repo.head();
        repo.commit_files(&[(".gitignore", BOTH_RULES)], "the rule");
        let why = repo
            .take_at(&["a"], &old, NOW)
            .expect_err("refused in the slot");
        assert!(why.contains("in slot 1"), "{why}");
        let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 1).expect("pruned");
        assert_eq!(pruned.slots, vec![1], "{:?}", pruned.skipped);
        assert!(pruned.skipped.is_empty(), "{:?}", pruned.skipped);
    }

    /// The claim: a slot whose directory was deleted by hand, whose record git keeps, is made
    /// again by the next take that needs a new slot. Mutation checked, in `new_slot`: the retry's
    /// body made `Err(first)`, which keeps git's refusal; caught.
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

    /// The claim: where a slot's directory was deleted by hand, so the first add fails and the
    /// retry after the prune runs, and git fails after it made the worktree on that retry, the
    /// worktree is removed too, so a later take makes slot 1 anew rather than leasing it. Mutation
    /// checked: in `new_slot`, the check after the retry, `if let Some(refusal) =
    /// made_then_failed(pool, &path, commit, &e) {`, made `if let Some(refusal) = None::<String> {`; caught.
    #[cfg(unix)]
    #[test]
    fn a_failure_of_git_after_it_made_a_slot_on_the_retry_removes_its_worktree() {
        use std::os::unix::fs::PermissionsExt as _;
        let repo = Repo::new("take-hook-fails-on-retry");
        let first = repo.take(&["a"], NOW).expect("a take");
        repo.release_all(&first);
        std::fs::remove_dir_all(&first.slots[0].path).expect("deleted by hand");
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
        let why = repo.take(&["b"], NOW + 10).expect_err("refused");
        assert!(why.contains("git failed after it made a slot"), "{why}");
        assert!(
            !repo.working_dir().join("slots").join("1").exists(),
            "the worktree removed"
        );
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
        let taken = take_slots(&project, &args, NOW, 4, &mut Vec::new()).expect("not refused");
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
        let why = take_slots(&project, &args, NOW, 4, &mut Vec::new()).expect_err("refused");
        assert!(why.contains("the project's sub/.gitignore"), "{why}");
        assert!(why.contains("`/sub/target/`"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    /// The claim: a take into a new slot, which holds no `target/` yet, under a `/target/` rule
    /// of `.gitignore`, does not refuse, since the question spells `target/` with its trailing
    /// slash. Mutation checked, in `reset_slot`: `ignores(&path, "target/")` made
    /// `ignores(&path, "target")`; caught.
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
            agents: vec![AgentEntry {
                name: "../up".to_string(),
                kind: None,
            }],
            at: None,
            json: false,
        };
        let why = take_slots(&repo.root(), &args, NOW, 4, &mut Vec::new()).expect_err("refused");
        assert!(why.contains("is refused"), "{why}");
        assert!(!repo.pool_dir().exists(), "nothing is written");
        assert!(!repo.working_dir().exists(), "nothing is written");
    }

    /// The claim: a take deletes no scratch directory of an earlier take, and the clean of a slot
    /// reaches no scratch directory, while it deletes a file left in the slot under the earlier
    /// lease and keeps the slot's ignored `target/`. Mutations checked: in `reset_slot`,
    /// `clean_untracked(&path)` made `Ok::<(), io::Error>(())`, so the left file stays; caught. In
    /// `take_slots`, the scratch's `std::fs::create_dir(&scratch)` preceded by
    /// `let _ = std::fs::remove_dir_all(pool.scratch_root());`, a take that empties the scratch of
    /// earlier takes; caught.
    #[test]
    fn a_take_deletes_no_earlier_scratch_and_cleans_only_the_slot_s_unignored_files() {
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

    /// The claim: a kind picks the free slot whose last take had that kind where one exists, and
    /// any free slot otherwise; the integrated half of `slot_order`'s claim. Mutation checked, in
    /// `lease_one`: `slot_order(&existing, entry.kind.as_deref())` made
    /// `slot_order(&existing, None)`; caught.
    #[test]
    fn a_kind_prefers_the_free_slot_of_that_last_kind() {
        let repo = Repo::new("kind");
        let first = repo
            .take(&["a=partial", "b=full", "c"], NOW)
            .expect("a take");
        assert_eq!(slot_numbers(&first), vec![1, 2, 3]);
        repo.release_all(&first);
        let second = repo.take(&["x=full"], NOW + 10).expect("a take");
        assert_eq!(slot_numbers(&second), vec![2]);
        let third = repo.take(&["y=nightly"], NOW + 20).expect("a take");
        assert_eq!(
            slot_numbers(&third),
            vec![1],
            "any free slot, the lowest first"
        );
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

    /// The claim: the job count is the machine's parallelism divided by the number of agents, at
    /// least 1. Mutation checked, in `jobs`: `(parallelism / agents.max(1)).max(1)` made
    /// `parallelism / agents.max(1)`; caught. That a take prints it is
    /// `the_json_of_a_take_is_one_object_with_every_field`.
    #[test]
    fn the_job_count_divides_the_parallelism_and_is_at_least_one() {
        assert_eq!(jobs(8, 3), 2);
        assert_eq!(jobs(8, 9), 1);
        assert_eq!(jobs(1, 1), 1);
    }

    fn entries(texts: &[&str]) -> Vec<AgentEntry> {
        texts
            .iter()
            .map(|t| crate::agent::parse_agent(t).expect("an entry"))
            .collect()
    }

    /// The claim: a take leases every entry with a kind before every entry without, each group in
    /// the command line's order. Mutation checked, in `lease_order`:
    /// `order.sort_by_key(|&i| agents[i].kind.is_none());` removed; caught.
    #[test]
    fn the_entries_with_a_kind_are_leased_first() {
        assert_eq!(
            lease_order(&entries(&["spec", "adv=probe", "b", "c=full"])),
            vec![1, 3, 0, 2]
        );
    }

    /// The claim: an entry with a kind tries the free slots of that last kind first, each group
    /// ascending, and an entry without a kind tries the slots in ascending order, preferring none,
    /// those of no last kind included. Mutations checked, in `slot_order`: `kind.is_some() && `
    /// removed, which makes an entry with no kind prefer the slots of no last kind; caught.
    /// `!(kind.is_some() && ...)` made `(kind.is_some() && ...)`, which puts the slots of that kind
    /// last; caught.
    #[test]
    fn a_kind_orders_its_slots_first_and_no_kind_prefers_none() {
        let slots = vec![
            (1, Some("full".to_string())),
            (2, None),
            (3, Some("partial".to_string())),
            (4, Some("full".to_string())),
        ];
        assert_eq!(slot_order(&slots, Some("full")), vec![1, 4, 2, 3]);
        assert_eq!(slot_order(&slots, Some("nightly")), vec![1, 2, 3, 4]);
        assert_eq!(slot_order(&slots, None), vec![1, 2, 3, 4]);
    }

    /// The claim: an entry with no kind named before an entry with a kind does not take the free
    /// slot whose last kind that entry names, and the take prints its slots in the command line's
    /// order. The defect this holds: `--agent spec --agent adv=probe` gave `spec` the one slot of
    /// kind `probe`. Mutation checked, in `lease_all`:
    /// `lease_order(agents).into_iter().map(|i| &agents[i])` made `agents.iter()`; caught. And in
    /// `take_slots`, the `leased.sort_by_key(...)` that restores the command line's order removed;
    /// caught.
    #[test]
    fn an_entry_without_a_kind_leaves_the_slot_of_a_later_entry_s_kind() {
        let repo = Repo::new("kind-order");
        let first = repo.take(&["x=probe", "y"], NOW).expect("a take");
        assert_eq!(slot_numbers(&first), vec![1, 2]);
        repo.release_all(&first);
        let second = repo.take(&["spec", "adv=probe"], NOW + 10).expect("a take");
        let printed: Vec<(&str, u32)> = second
            .slots
            .iter()
            .map(|s| (s.entry.name.as_str(), s.slot))
            .collect();
        assert_eq!(printed, vec![("spec", 2), ("adv", 1)]);
    }

    /// The claim: the JSON of a take is one object holding the take id, the commit, and per agent
    /// its name, its kind, its slot, its paths and its job count.
    #[test]
    fn the_json_of_a_take_is_one_object_with_every_field() {
        let repo = Repo::new("json");
        let taken = repo.take(&["a=full"], NOW).expect("a take");
        let value = taken_json(&taken);
        assert_eq!(value["take"], taken.take);
        assert_eq!(value["commit"], repo.head());
        let slot = &value["slots"][0];
        assert_eq!(slot["agent"], "a");
        assert_eq!(slot["kind"], "full");
        assert_eq!(slot["slot"], 1);
        assert_eq!(slot["jobs"], 4);
        for key in ["path", "target", "scratch"] {
            assert!(Path::new(slot[key].as_str().expect(key)).is_absolute());
        }
    }
}
