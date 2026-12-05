//! The pool of one clone on disk, under `<common>/klarch/`: where each slot, each slot state, each
//! take record and each scratch directory lies, the files of the pool's own state, the text of a
//! lease, the words an agent's entry may hold, and the UTC times the pool prints.
//!
//! Every path here is under git's common directory, which `common_dir` of the `git` library
//! answers or fails with git's reason, since a pool made elsewhere is a write in the wrong place,
//! per `design@worktree-pool@pool-location`.

use knowledge_architect_git::{common_dir, worktree_lock_holder};
use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

/// The age past which [`crate::take`] reports a lease, with its holder: longer than any review or
/// audit pass the pool was designed on, so a lease this old was most likely left by a session that
/// ended without its `release`.
pub(crate) const STALE_LEASE_SECONDS: u64 = 24 * 60 * 60;

/// One entry of a take: an agent's name, and the kind of slot it prefers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentEntry {
    /// The agent's name, the name of its scratch directory: one or more ASCII letters, digits, `-`
    /// and `_`.
    pub name: String,
    /// A word the slot's next take prefers: a free slot whose last take had that word is taken
    /// before any other. The same characters as `name`.
    pub kind: Option<String>,
}

/// Read one agent's entry of a take, `<name>` or `<name>=<kind>`, each word one or more ASCII
/// letters, digits, `-` and `_`, so that each is a directory name on every system and never `..`.
/// A binary's declaration of the argument calls it while parsing, and [`crate::take`] checks each
/// entry again, since its arguments can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the entry where a word is empty or holds another character.
pub fn parse_agent(text: &str) -> Result<AgentEntry, String> {
    let (name, kind) = match text.split_once('=') {
        Some((name, kind)) => (name, Some(kind)),
        None => (text, None),
    };
    let entry = AgentEntry {
        name: name.to_string(),
        kind: kind.map(str::to_string),
    };
    check_entry(&entry)?;
    Ok(entry)
}

/// Refuse an entry whose name or kind is not a word of [`parse_agent`].
pub(crate) fn check_entry(entry: &AgentEntry) -> Result<(), String> {
    let word = |w: &str| {
        !w.is_empty()
            && w.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    if !word(&entry.name) || !entry.kind.as_deref().is_none_or(word) {
        let shown = match &entry.kind {
            Some(kind) => format!("{}={kind}", entry.name),
            None => entry.name.clone(),
        };
        return Err(format!(
            "the agent `{shown}` is refused: an agent's name and its kind are each one or more \
             ASCII letters, digits, `-` and `_`"
        ));
    }
    Ok(())
}

/// Read a take id, as [`crate::take`] makes it: the UTC time of the take, `YYYYMMDD-HHMMSS`,
/// followed by `-<n>` for the second take of one second and later, `<n>` a number from 2. A
/// binary's declaration of the argument calls it while parsing, and [`crate::release`] checks the
/// id again, since its arguments can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the text where it has another shape: an empty text, `..` and a path among them,
/// which would otherwise name a directory of the pool that is no take's.
pub fn parse_take_id(text: &str) -> Result<String, String> {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let mut parts = text.split('-');
    let well_formed = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(day), Some(time), suffix, None) => {
            digits(day, 8)
                && digits(time, 6)
                && suffix.is_none_or(|n| {
                    !n.is_empty()
                        && !n.starts_with('0')
                        && n.bytes().all(|b| b.is_ascii_digit())
                        && n != "1"
                })
        }
        _ => false,
    };
    if well_formed {
        Ok(text.to_string())
    } else {
        Err(format!(
            "`{text}` is no take id: a take id is `YYYYMMDD-HHMMSS`, or that followed by `-<n>`, as \
             `take` prints it"
        ))
    }
}

/// The pool of the clone a project's root lies in.
pub(crate) struct Pool {
    /// The project's root, where git is asked.
    pub(crate) root: PathBuf,
    /// `<common>/klarch`.
    pub(crate) dir: PathBuf,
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
        Ok(Pool {
            root: root.to_path_buf(),
            dir: common.join("klarch"),
        })
    }

    pub(crate) fn worktrees(&self) -> PathBuf {
        self.dir.join("worktrees")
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
        self.dir.join("scratch")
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

/// What a slot's lock file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lease {
    /// A lease a `take` wrote.
    Pool(Holder),
    /// A lock another tool wrote, such as `git worktree lock`, whose text this is.
    Other(String),
}

/// The holder of a lease a `take` wrote: its take id, the agent's name and the time of the take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Holder {
    pub(crate) take: String,
    pub(crate) agent: String,
    /// Seconds since the Unix epoch.
    pub(crate) time: u64,
}

impl Holder {
    /// The text of the lock file: three lines a person reads as they are, beside git's own
    /// `git worktree list -v` and `--porcelain`, which print it as the lock's reason.
    pub(crate) fn text(&self) -> String {
        format!(
            "klarch worktree take {}\nagent {}\ntime {}\n",
            self.take, self.agent, self.time
        )
    }

    pub(crate) fn parse(text: &str) -> Option<Holder> {
        let mut lines = text.lines();
        let take = lines.next()?.strip_prefix("klarch worktree take ")?;
        let agent = lines.next()?.strip_prefix("agent ")?;
        let time = lines.next()?.strip_prefix("time ")?.parse().ok()?;
        Some(Holder {
            take: take.to_string(),
            agent: agent.to_string(),
            time,
        })
    }

    /// How the holder reads in a message: its take, its agent and its time.
    pub(crate) fn shown(&self) -> String {
        format!(
            "take {}, agent {}, since {}",
            self.take,
            self.agent,
            utc_time(self.time)
        )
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

/// The current time, in seconds since the Unix epoch; 0 for a clock set before it.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The year, month and day of a day counted from 1970-01-01, in the proleptic Gregorian calendar:
/// Howard Hinnant's `civil_from_days`, over the 400-year era of 146097 days.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// The UTC date and time of `secs`, as numbers: year, month, day, hour, minute, second.
fn utc_parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let (year, month, day) = civil_from_days(secs / 86_400);
    let rest = secs % 86_400;
    (year, month, day, rest / 3600, rest / 60 % 60, rest % 60)
}

/// The base of a take id: the UTC time of the take, `YYYYMMDD-HHMMSS`, which reads in order in a
/// listing and by eye.
pub(crate) fn take_id_base(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// A time as it is printed, `YYYY-MM-DD HH:MM:SS UTC`.
pub(crate) fn utc_time(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(secs);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC")
}

/// An age as it is printed: whole days, else whole hours, else whole minutes.
pub(crate) fn age(seconds: u64) -> String {
    match seconds {
        s if s >= 86_400 => format!("{} d", s / 86_400),
        s if s >= 3600 => format!("{} h", s / 3600),
        s => format!("{} min", s / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: a take id is the UTC time of the take, `YYYYMMDD-HHMMSS`, and a printed time
    /// reads the same instant. 1796465730 is 2026-12-05 10:15:30 UTC, as `date -u -d
    /// 2026-12-05T10:15:30 +%s` prints it; 951782400 is 2000-02-29, a leap day of a year divisible
    /// by 400. Mutation checked, in `civil_from_days`: `u64::from(month <= 2)` made
    /// `u64::from(month < 2)`, which puts February in the year before; caught.
    #[test]
    fn a_take_id_is_the_utc_time_of_the_take() {
        assert_eq!(take_id_base(1_796_465_730), "20261205-101530");
        assert_eq!(utc_time(1_796_465_730), "2026-12-05 10:15:30 UTC");
        assert_eq!(take_id_base(0), "19700101-000000");
        assert_eq!(take_id_base(951_782_400), "20000229-000000");
    }

    /// The claim: an agent's entry is a name and an optional kind, each one or more ASCII letters,
    /// digits, `-` and `_`; any other character, an empty word and `..` are refused. Mutation
    /// checked, in `check_entry`: `|| b == b'_'` made `|| b == b'.'`, which accepts `..`; caught.
    #[test]
    fn an_agent_entry_is_a_name_and_a_kind_of_plain_words() {
        assert_eq!(
            parse_agent("adversarial-1=full_build"),
            Ok(AgentEntry {
                name: "adversarial-1".to_string(),
                kind: Some("full_build".to_string()),
            })
        );
        assert_eq!(parse_agent("code_claims").map(|e| e.kind), Ok(None));
        for refused in ["..", "a/b", "a b", "", "a=", "=k", "a=b=c", "é", "a=.."] {
            assert!(parse_agent(refused).is_err(), "{refused:?} is refused");
        }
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

    /// The claim: a take id is the shape `take` makes, `YYYYMMDD-HHMMSS` with an optional `-<n>`
    /// from 2, and any other text is refused, an empty one, `..`, `.`, `/` and a path among them.
    /// Mutation checked, in `parse_take_id`: `&& digits(time, 6)` made
    /// `&& (digits(time, 6) || true)`, which accepts `20261205-..`; caught.
    #[test]
    fn a_take_id_is_the_shape_take_makes() {
        for id in ["20261205-101530", "20261205-101530-2", "19700101-000000-12"] {
            assert_eq!(parse_take_id(id).as_deref(), Ok(id), "{id}");
        }
        for refused in [
            "",
            ".",
            "..",
            "/",
            "../worktrees",
            "20261205",
            "20261205-10153",
            "20261205-..",
            "20261205-101530-",
            "20261205-101530-1",
            "20261205-101530-02",
            "20261205-101530-2-3",
            "2026120a-101530",
        ] {
            assert!(parse_take_id(refused).is_err(), "{refused:?} is refused");
        }
        assert_eq!(
            parse_take_id(&take_id_base(1_796_465_730)).as_deref(),
            Ok("20261205-101530")
        );
    }

    /// The claim: a lease's text reads back as the holder that wrote it, and a lock another tool
    /// wrote reads as no holder of the pool. Mutation checked, in `Holder::parse`:
    /// `strip_prefix("agent ")` made `strip_prefix("agent")`; caught.
    #[test]
    fn a_holder_reads_back_from_its_text() {
        let holder = Holder {
            take: "20261205-101530-2".to_string(),
            agent: "code-claims".to_string(),
            time: 1_796_465_730,
        };
        assert_eq!(Holder::parse(&holder.text()), Some(holder));
        assert_eq!(Holder::parse("locked by hand\n"), None);
    }
}
