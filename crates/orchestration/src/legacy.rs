//! Read-only inspection of what the previous dispatcher left behind: its
//! worker leases in the pool and its clone-local Work store. Only a minimal
//! typed subset of the old snapshots is decoded. Nothing is created,
//! migrated or translated into new launch requests.
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::{de::IgnoredAny, Deserialize};
use std::path::Path;

#[cfg(test)]
const RULE: &str = "/.knowledge-architect/state/";
const APPLICATION: i64 = 1263296850;
const VERSION: i64 = 5;

/// Report outstanding launches from the previous dispatcher before a batch
/// uses the same pool. Never translate old Work into new launch requests.
///
/// # Errors
/// Cannot inspect the pool or the existing Work store.
pub fn outstanding_workers(root: &Path) -> Result<Vec<String>, String> {
    let mut warnings = Vec::new();
    for (name, lease) in knowledge_architect_worktree_pool::active_leases(root)? {
        if name.starts_with("worker-") {
            warnings.push(format!(
                "Existing worker {name} holds take {} slot {} with scratch {}",
                lease.take,
                lease.slot,
                lease.scratch.display()
            ));
        }
    }
    let Some((db, project)) = existing(root)? else {
        return Ok(warnings);
    };
    let mut statement = db
        .prepare("SELECT id,snapshot FROM work WHERE project=?1 ORDER BY rowid")
        .map_err(message)?;
    let rows = statement
        .query_map([&project], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .map_err(message)?;
    for row in rows {
        let (id, bytes) = row.map_err(message)?;
        let work: Work = serde_json::from_slice(&bytes).map_err(message)?;
        if work.project != project || work.id != id {
            return Err("Work snapshot disagrees with its identity".into());
        }
        for op in work.operations.iter().filter(|op| op.outstanding()) {
            warnings.push(format!(
                "Inspect outstanding launch {} in Work {}",
                serde_json::to_string(&op.id).map_err(message)?,
                serde_json::to_string(&work.id).map_err(message)?
            ));
        }
    }
    Ok(warnings)
}

/// The subset of a stored Work snapshot that settles whether a launch is
/// outstanding. Empty operation lists are omitted from the stored bytes.
#[derive(Deserialize)]
struct Work {
    project: String,
    id: String,
    #[serde(default)]
    operations: Vec<Operation>,
}

#[derive(Deserialize)]
struct Operation {
    id: String,
    pending: Vec<Pending>,
    receipts: Vec<Receipt>,
}

#[derive(Deserialize)]
struct Pending {
    action: Action,
    attempts: Vec<Attempt>,
}

#[derive(Deserialize)]
struct Action {
    effect: Effect,
}

#[derive(Deserialize, PartialEq)]
enum Effect {
    Read,
    Launch,
    Write,
}

/// Compared whole, as the old store did, to pair a receipt with its ticket.
#[derive(Deserialize, PartialEq)]
struct Attempt {
    project: String,
    work: String,
    operation: String,
    action: usize,
    number: u32,
    revision: i64,
}

#[derive(Deserialize)]
struct Receipt {
    event: Event,
    outcome: Status,
}

#[derive(Deserialize)]
struct Event {
    attempt: Attempt,
}

/// Every variant the old store wrote, so an unknown one stays an error.
/// Payloads only validate the shape and are never read.
#[allow(dead_code)]
#[derive(Deserialize)]
enum Status {
    Queued,
    Uncertain,
    Running(IgnoredAny),
    Waiting(IgnoredAny),
    StoppedWaiting(IgnoredAny),
    Answered(IgnoredAny),
    Reported(IgnoredAny),
    Failed(IgnoredAny),
    Absent,
    Stopped,
}

impl Operation {
    // The latest receipt for the last attempt decides, and no receipt means
    // the launch may have happened. Cancellation only changes Queued and
    // Absent, so it never affects this answer.
    fn outstanding(&self) -> bool {
        self.pending.iter().any(|p| {
            p.action.effect == Effect::Launch
                && p.attempts.last().is_some_and(|last| {
                    let receipt = self
                        .receipts
                        .iter()
                        .rev()
                        .find(|r| &r.event.attempt == last);
                    matches!(
                        receipt.map(|r| &r.outcome),
                        None | Some(Status::Running(_) | Status::Uncertain)
                    )
                })
        })
    }
}

/// The read-only connection and project id of an existing store, without
/// creating directories, migrating or registering the project prefix.
fn existing(project: &Path) -> Result<Option<(Connection, String)>, String> {
    let Some((file, prefix)) = knowledge_architect_local_state::Location::legacy_work(project)?
    else {
        return Ok(None);
    };
    let db =
        Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(message)?;
    let app: i64 = db
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .map_err(message)?;
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(message)?;
    if (app, version) != (APPLICATION, VERSION) {
        return Err(format!(
            "incompatible Work database (application {app}, schema {version}). \
             Keep the state directory and reopen with a compatible binary."
        ));
    }
    let id: Option<String> = db
        .query_row("SELECT id FROM projects WHERE prefix=?1", [prefix], |r| {
            r.get(0)
        })
        .optional()
        .map_err(message)?;
    Ok(id.map(|id| (db, id)))
}

fn message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {
    //! Exercise real SQLite files written as the old store wrote them.
    use super::*;
    use crate::repository;
    use knowledge_architect_worktree_pool::{lease, parse_agent};
    use serde_json::{json, Value};

    // The old store's schema after its last migration.
    const SCHEMA: &str = "
        CREATE TABLE projects (prefix TEXT PRIMARY KEY, id TEXT UNIQUE NOT NULL);
        CREATE TABLE work (
            project TEXT NOT NULL REFERENCES projects(id),
            id TEXT PRIMARY KEY,
            revision INTEGER NOT NULL,
            snapshot BLOB NOT NULL
        );
        CREATE TABLE owned (digest TEXT PRIMARY KEY, project TEXT NOT NULL REFERENCES projects(id),
            artifact BLOB NOT NULL, retained INTEGER NOT NULL DEFAULT 0 CHECK(retained IN (0,1)));
        PRAGMA application_id = 1263296850;
    ";

    fn state(root: &Path) -> std::path::PathBuf {
        let dir = root.join(RULE.trim_matches('/'));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn database(root: &Path, version: i64) -> Connection {
        let db = Connection::open(state(root).join("work.sqlite")).unwrap();
        db.execute_batch(SCHEMA).unwrap();
        db.execute_batch(&format!("PRAGMA user_version = {version}"))
            .unwrap();
        db.execute_batch(
            "INSERT INTO projects(prefix,id) VALUES ('','here'),('nested/','elsewhere')",
        )
        .unwrap();
        db
    }

    fn insert(db: &Connection, work: &Value) {
        db.execute(
            "INSERT INTO work(project,id,revision,snapshot) VALUES (?1,?2,?3,?4)",
            rusqlite::params![
                work["project"].as_str().unwrap(),
                work["id"].as_str().unwrap(),
                work["revision"].as_i64().unwrap(),
                serde_json::to_vec(work).unwrap()
            ],
        )
        .unwrap();
    }

    fn attempt(project: &str, work: &str, operation: &str, number: u32, revision: i64) -> Value {
        json!({"project": project, "work": work, "operation": operation,
               "action": 0, "number": number, "revision": revision})
    }

    fn receipt(id: &str, attempt: &Value, observation: Value, outcome: Value) -> Value {
        json!({"event": {"id": id, "attempt": attempt, "observation": observation},
               "outcome": outcome})
    }

    // One action per operation, each attempt at its own revision.
    fn operation(
        project: &str,
        work: &str,
        id: &str,
        effect: &str,
        attempts: u32,
        receipts: impl Fn(&[Value]) -> Vec<Value>,
    ) -> Value {
        let tickets: Vec<_> = (1..=attempts)
            .map(|n| attempt(project, work, id, n, i64::from(n) + 1))
            .collect();
        json!({"id": id, "scope": "check", "reserved_at": 1,
               "pending": [{"action": {"effect": effect, "input": {"digest": "d", "len": 1}},
                            "attempts": tickets}],
               "receipts": receipts(&tickets), "cancelled": false})
    }

    fn work(project: &str, id: &str, operations: Vec<Value>) -> Value {
        let mut work = json!({"project": project, "id": id, "revision": 9, "purpose": "ground",
            "contexts": [{"checkout": "here", "session": null, "reference": null, "commit": "c"}]});
        if !operations.is_empty() {
            work["operations"] = Value::Array(operations);
        }
        work
    }

    fn started(t: &[Value]) -> Value {
        receipt("s", &t[0], json!({"Started": "w"}), json!({"Running": "w"}))
    }

    /// Running and uncertain launches are reported by quoted ids. Settled
    /// launches, a reported read, a queued launch, a retry whose last
    /// attempt settled and other projects are not.
    #[test]
    fn running_and_uncertain_launches_are_reported() {
        let dir = repository();
        let root = dir.path();
        let db = database(root, 5);
        let none = |_: &[Value]| Vec::new();
        let ops = vec![
            operation("here", "a", "running", "Launch", 1, |t| vec![started(t)]),
            operation("here", "a", "uncertain", "Launch", 1, none),
            operation("here", "a", "reported", "Launch", 1, |t| {
                vec![
                    started(t),
                    receipt("r", &t[0], json!({"Report": {}}), json!({"Reported": {}})),
                ]
            }),
            operation("here", "a", "waiting", "Launch", 1, |t| {
                vec![
                    started(t),
                    receipt(
                        "q",
                        &t[0],
                        json!({"Question": {}}),
                        json!({"Waiting": ["q", "Main"]}),
                    ),
                ]
            }),
            operation("here", "a", "retried", "Launch", 2, |t| {
                vec![
                    receipt("n", &t[0], json!({"NotStarted": {}}), json!("Absent")),
                    receipt("f", &t[1], json!({"Failure": {}}), json!({"Failed": {}})),
                ]
            }),
            operation("here", "a", "relaunched", "Launch", 2, |t| {
                vec![receipt(
                    "n",
                    &t[0],
                    json!({"NotStarted": {}}),
                    json!("Absent"),
                )]
            }),
            operation("here", "a", "read", "Read", 1, none),
            operation("here", "a", "queued", "Launch", 0, none),
        ];
        insert(&db, &work("here", "a", ops));
        insert(&db, &work("here", "b", Vec::new()));
        let foreign = operation("elsewhere", "c", "foreign", "Launch", 1, none);
        insert(&db, &work("elsewhere", "c", vec![foreign]));
        drop(db);
        assert_eq!(
            outstanding_workers(root).unwrap(),
            [
                "Inspect outstanding launch \"running\" in Work \"a\"",
                "Inspect outstanding launch \"uncertain\" in Work \"a\"",
                "Inspect outstanding launch \"relaunched\" in Work \"a\"",
            ]
        );
    }

    /// No state directory, an empty one, or a store without this project's
    /// prefix reports nothing and creates nothing. A sidecar without its
    /// database needs recovery.
    #[test]
    fn absent_store_reports_nothing_and_orphans_need_recovery() {
        let dir = repository();
        let root = dir.path();
        assert!(outstanding_workers(root).unwrap().is_empty());
        assert!(!root.join(".knowledge-architect/state").exists());
        let dir_state = state(root);
        assert!(outstanding_workers(root).unwrap().is_empty());
        assert!(!dir_state.join("work.sqlite").exists());
        std::fs::write(dir_state.join("work.sqlite-journal"), "hot").unwrap();
        let error = outstanding_workers(root).unwrap_err();
        assert!(error.contains("recovery files"), "{error}");
        std::fs::remove_file(dir_state.join("work.sqlite-journal")).unwrap();
        let db = database(root, 5);
        db.execute("DELETE FROM projects WHERE prefix=''", [])
            .unwrap();
        drop(db);
        assert!(outstanding_workers(root).unwrap().is_empty());
    }

    /// An earlier or newer schema, an unknown status and a snapshot filed
    /// under another identity are errors and the database is left as it was.
    ///
    #[test]
    fn incompatible_state_is_an_error() {
        let dir = repository();
        let root = dir.path();
        let path = state(root).join("work.sqlite");
        for version in [4, 6] {
            drop(database(root, version));
            let before = std::fs::read(&path).unwrap();
            let error = outstanding_workers(root).unwrap_err();
            assert!(error.contains(&format!("schema {version}")), "{error}");
            assert_eq!(std::fs::read(&path).unwrap(), before);
            std::fs::remove_file(&path).unwrap();
        }
        let db = database(root, 5);
        let unknown = operation("here", "a", "x", "Launch", 1, |t| {
            vec![receipt(
                "s",
                &t[0],
                json!({"Started": "w"}),
                json!({"Paused": "w"}),
            )]
        });
        insert(&db, &work("here", "a", vec![unknown]));
        assert!(outstanding_workers(root).is_err());
        db.execute("DELETE FROM work", []).unwrap();
        let mut moved = work("here", "a", Vec::new());
        insert(&db, &moved);
        moved["id"] = json!("other");
        db.execute(
            "UPDATE work SET snapshot=?1",
            [serde_json::to_vec(&moved).unwrap()],
        )
        .unwrap();
        drop(db);
        let error = outstanding_workers(root).unwrap_err();
        assert!(error.contains("identity"), "{error}");
    }

    /// Only leases named by the old dispatcher are reported. Mutation
    /// caught by dropping the name prefix filter.
    #[test]
    fn only_old_worker_leases_are_reported() {
        let dir = repository();
        let root = dir.path();
        let commit = knowledge_architect_git::rev_parse(root, "HEAD").unwrap();
        let old = lease(
            root,
            vec![parse_agent("worker-old").unwrap()],
            Some(commit.clone()),
        )
        .result
        .unwrap();
        lease(root, vec![parse_agent("klarch-new").unwrap()], Some(commit))
            .result
            .unwrap();
        let warnings = outstanding_workers(root).unwrap();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].contains("worker-old") && warnings[0].contains(&old.take),
            "{warnings:?}"
        );
    }
}
