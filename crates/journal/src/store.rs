use super::*;
use knowledge_architect_local_state::Location;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::path::Path;

const APP: i64 = 0x4b414a52;
const FORMAT: i64 = 1;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// One project in a clone-wide database. Local sequence numbers are
/// unique across projects but do not grant access to sibling records.
pub struct Journal {
    pub(crate) db: Connection,
    pub(crate) location: Location,
}

fn schema(db: &Connection, initialize: bool) -> Result<(), String> {
    let app: i64 = db
        .pragma_query_value(None, "application_id", |r| r.get(0))
        .map_err(error)?;
    let format: i64 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(error)?;
    if (app, format) == (APP, FORMAT) {
        return Ok(());
    }
    if initialize
        && (app, format) == (0, 0)
        && !db
            .prepare("SELECT 1 FROM sqlite_schema")
            .map_err(error)?
            .exists([])
            .map_err(error)?
    {
        db.execute_batch(include_str!("schema.sql"))
            .map_err(error)?;
        db.pragma_update(None, "application_id", APP)
            .map_err(error)?;
        db.pragma_update(None, "user_version", FORMAT)
            .map_err(error)?;
        return Ok(());
    }
    Err(format!(
        "incompatible journal (application {app}, schema {format}). Use a compatible build."
    ))
}

impl Journal {
    /// Initialize if absent. This requires no execution database.
    ///
    /// # Errors
    /// Unsafe paths, database error or incompatible format.
    pub fn open(project: &Path) -> Result<Self, String> {
        let location = Location::open(project)?;
        let (path, _) = location.journal_database()?;
        let mut db = Connection::open(path).map_err(error)?;
        db.pragma_update(None, "foreign_keys", true)
            .map_err(error)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        schema(&tx, true)?;
        tx.commit().map_err(error)?;
        Ok(Self { db, location })
    }

    /// Open an existing journal for inspection without creating or migrating it.
    ///
    /// # Errors
    /// Unsafe paths, database error or incompatible format.
    pub fn existing(project: &Path) -> Result<Option<Self>, String> {
        let Some(location) = Location::existing(project)? else {
            return Ok(None);
        };
        let (path, present) = location.journal_database()?;
        if !present {
            return Ok(None);
        }
        let db =
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(error)?;
        schema(&db, false)?;
        Ok(Some(Self { db, location }))
    }

    /// Allocate an independent invocation or note identity.
    ///
    /// # Errors
    /// SQLite is unavailable.
    pub fn identity(&self) -> Result<String, String> {
        self.db
            .query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))
            .map_err(error)
    }

    /// Look up an observation key for catch-up after an interrupted offer.
    ///
    /// # Errors
    /// SQLite read failure.
    pub fn observed(&self, key: &str) -> Result<bool, String> {
        self.db
            .prepare("SELECT 1 FROM entries WHERE project=? AND identity=?")
            .map_err(error)?
            .exists(params![self.location.prefix(), key])
            .map_err(error)
    }

    /// Retrieve verified bytes without opening an execution database.
    ///
    /// # Errors
    /// Missing or damaged artifact.
    pub fn read(&self, id: &Artifact) -> Result<Vec<u8>, String> {
        self.location.read(id)
    }

    /// Publish an original and its derived associations atomically.
    /// Re-offering the same observation returns the original sequence.
    ///
    /// # Errors
    /// Conflicting observation, missing artifact or storage failure.
    pub fn append(&mut self, key: &str, context: &Context, event: &Event) -> Result<i64, String> {
        if key.is_empty() {
            return Err("empty observation identity".into());
        }
        if let Event::Worker { observation, .. } = event {
            match observation {
                WorkerEvent::Assignment {
                    brief, evidence, ..
                } => {
                    for id in std::iter::once(brief).chain(evidence) {
                        self.location.read(id)?;
                    }
                }
                WorkerEvent::Prompt { file } | WorkerEvent::Report { file } => {
                    self.location.read(file)?;
                }
                _ => (),
            }
        }
        let project = self.location.prefix();
        let ctx = serde_json::to_string(context).map_err(error)?;
        let body = serde_json::to_string(event).map_err(error)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        let existing: Option<(i64, String, String)> = tx
            .query_row(
                "SELECT seq,context,event FROM entries WHERE project=? AND identity=?",
                params![project, key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(error)?;
        if let Some((id, old_ctx, old_body)) = existing {
            return if old_ctx == ctx && old_body == body {
                Ok(id)
            } else {
                Err("conflicting journal observation".into())
            };
        }
        tx.execute(
            "INSERT INTO entries(project,identity,context,event) VALUES(?,?,?,?)",
            params![project, key, ctx, body],
        )
        .map_err(error)?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO listing SELECT * FROM projection WHERE seq=?",
            [id],
        )
        .map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(id)
    }

    /// Upper bound on observations available at the time of this read.
    ///
    /// # Errors
    /// SQLite read failure.
    pub fn position(&self) -> Result<i64, String> {
        self.db
            .query_row(
                "SELECT coalesce(max(seq),0) FROM entries WHERE project=?",
                [self.location.prefix()],
                |row| row.get(0),
            )
            .map_err(error)
    }

    /// Read one original even if its derived entry is missing.
    ///
    /// # Errors
    /// Database or decoding failure.
    pub fn get(&self, id: i64) -> Result<Option<Record>, String> {
        let data: Option<(String, i64, String, String)> = self
            .db
            .query_row(
                "SELECT identity,recorded,context,event FROM entries WHERE project=? AND seq=?",
                params![self.location.prefix(), id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(error)?;
        data.map(|(key, recorded, ctx, body)| {
            Ok(Record {
                id,
                key,
                recorded,
                context: serde_json::from_str(&ctx).map_err(error)?,
                event: serde_json::from_str(&body).map_err(error)?,
            })
        })
        .transpose()
    }

    /// Compare the full derived index in both directions within one snapshot.
    ///
    /// # Errors
    /// Database or projection failure.
    pub fn verify_index(&self) -> Result<bool, String> {
        self.db.query_row("SELECT NOT EXISTS(SELECT * FROM projection EXCEPT SELECT * FROM listing) AND NOT EXISTS(SELECT * FROM listing EXCEPT SELECT * FROM projection)",[],|r|r.get(0)).map_err(error)
    }

    /// Recreate the clone's derived rows from immutable originals.
    ///
    /// # Errors
    /// Database or projection failure.
    pub fn rebuild(&mut self) -> Result<(), String> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        tx.execute_batch("DELETE FROM listing; INSERT INTO listing SELECT * FROM projection;")
            .map_err(error)?;
        tx.commit().map_err(error)
    }
}
