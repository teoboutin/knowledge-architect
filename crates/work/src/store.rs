//! Transaction boundary for clone-local Work. Callers hold plain snapshots,
//! never a transaction while a worker runs.
use super::{
    Action, Context, Dispatch, Event, Observation, OperationId, ProjectId, Status, Work, WorkId,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::path::{Path, PathBuf};

const RULE: &str = "/.knowledge-architect/state/";
mod cleanup;
pub use cleanup::{ArtifactReview, Disposition as ArtifactDisposition};

const OWNERSHIP: &str = "
    CREATE TABLE owned (digest TEXT PRIMARY KEY, project TEXT NOT NULL REFERENCES projects(id),
        artifact BLOB NOT NULL, retained INTEGER NOT NULL DEFAULT 0 CHECK(retained IN (0,1)));
    PRAGMA user_version = 5;
";
const SCHEMA: &str = "
    CREATE TABLE projects (prefix TEXT PRIMARY KEY, id TEXT UNIQUE NOT NULL);
    CREATE TABLE work (
        project TEXT NOT NULL REFERENCES projects(id),
        id TEXT PRIMARY KEY,
        revision INTEGER NOT NULL,
        snapshot BLOB NOT NULL
    );
    PRAGMA application_id = 1263296850;
    PRAGMA user_version = 4;
";

/// A connection scoped to one project in a clone. Its database lives outside
/// every feature checkout. Independent connections can race on a revision.
pub struct Store {
    db: Connection,
    project: ProjectId,
    root: PathBuf,
}

fn message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Store {
    /// Open the local record for the project at `project`.
    ///
    /// # Errors
    ///
    /// Git cannot verify the principal checkout, storage is unprotected,
    /// redirected or unreadable, or the database format is incompatible.
    pub fn open(project: &Path) -> Result<Self, String> {
        let principal = knowledge_architect_git::registered_worktrees(project)
            .map_err(message)?
            .principal;
        let prefix = knowledge_architect_git::worktree_prefix(project).map_err(message)?;
        Self::check_location(&principal)?;
        let rel = RULE.trim_matches('/');
        let mut root = principal;
        for part in rel.split('/') {
            root.push(part);
            match std::fs::create_dir(&root) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(message(e)),
            }
            if !plain(&root)?.is_some_and(|m| m.is_dir()) {
                return Err(format!("expected a plain directory at {}", root.display()));
            }
        }
        Self::connect(root, &prefix)
    }

    /// Discover an existing project for inspection without creating directories,
    /// migrating the database or registering a new project prefix. The returned
    /// connection is read-only. Use [`Self::open`] for changes.
    ///
    /// # Errors
    ///
    /// Location checks fail, state needs recovery or migration, or SQLite
    /// cannot read the existing database.
    pub fn existing(project: &Path) -> Result<Option<Self>, String> {
        let principal = knowledge_architect_git::registered_worktrees(project)
            .map_err(message)?
            .principal;
        let prefix = knowledge_architect_git::worktree_prefix(project).map_err(message)?;
        let mut root = principal.clone();
        for part in RULE.trim_matches('/').split('/') {
            root.push(part);
            let Some(meta) = plain(&root)? else {
                return Ok(None);
            };
            if !meta.is_dir() {
                return Err(format!("expected a plain directory at {}", root.display()));
            }
        }
        Self::check_location(&principal)?;
        if !Self::database_present(&root)? {
            return Ok(None);
        }
        let db = Connection::open_with_flags(
            root.join("work.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(message)?;
        let (app, version) = format_version(&db)?;
        if (app, version) != (1263296850, 5) {
            return Err(incompatible(app, version));
        }
        let id: Option<String> = db
            .query_row("SELECT id FROM projects WHERE prefix=?1", [prefix], |r| {
                r.get(0)
            })
            .optional()
            .map_err(message)?;
        Ok(id.map(|id| Self {
            db,
            project: ProjectId(id),
            root,
        }))
    }

    fn check_location(principal: &Path) -> Result<(), String> {
        use knowledge_architect_git::{anchored_ignore_rule, indexed_under};
        if !anchored_ignore_rule(principal, RULE).map_err(message)?
            || indexed_under(principal, Path::new(RULE.trim_matches('/')))
                .map_err(message)?
                .is_some()
        {
            return Err(format!(
                "require {RULE} in {} and no tracked state",
                principal.join(".gitignore").display()
            ));
        }
        Ok(())
    }

    fn database_present(root: &Path) -> Result<bool, String> {
        let path = root.join("work.sqlite");
        let initialized = plain(&path)?.is_some_and(|m| m.len() > 0);
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let file = root.join(format!("work.sqlite{suffix}"));
            if let Some(meta) = plain(&file)? {
                if !initialized && !suffix.is_empty() {
                    return Err(recover(root));
                }
                check_database_file(&file, &meta)?;
            }
        }
        if !initialized
            && (plain(&root.join("artifacts"))?.is_some()
                || plain(&root.join("retained"))?.is_some())
        {
            return Err(recover(root));
        }
        Ok(initialized)
    }

    fn connect(root: PathBuf, prefix: &str) -> Result<Self, String> {
        Self::database_present(&root)?;
        let mut db = Connection::open(root.join("work.sqlite")).map_err(message)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(message)?;
        migrate(&tx, SCHEMA)?;
        tx.execute(
            "INSERT INTO projects(prefix,id) VALUES (?1,lower(hex(randomblob(16))))
             ON CONFLICT(prefix) DO NOTHING",
            [prefix],
        )
        .map_err(message)?;
        let project = ProjectId(
            tx.query_row("SELECT id FROM projects WHERE prefix=?1", [prefix], |r| {
                r.get(0)
            })
            .map_err(message)?,
        );
        tx.commit().map_err(message)?;
        Ok(Self { db, project, root })
    }

    /// Location of local state, for recovery diagnostics.
    pub fn directory(&self) -> &Path {
        &self.root
    }

    /// Store immutable bytes before publishing their reference.
    ///
    /// # Errors
    ///
    /// A write failed or an existing file failed integrity checks.
    pub fn put(&self, bytes: &[u8]) -> Result<crate::Artifact, String> {
        let tx = self.writer()?;
        let artifact = crate::Artifact::of(bytes);
        let owner = tx
            .query_row(
                "SELECT project,artifact,retained FROM owned WHERE digest=?1",
                [artifact.digest()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Vec<u8>>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(message)?;
        let encoded = serde_json::to_vec(&artifact).map_err(message)?;
        let backup = self.root.join("retained");
        if plain(&backup)?.is_some() && plain(&backup.join(artifact.digest()))?.is_some() {
            return Err("retained path occupied, inspect before restoring".into());
        }
        if let Some((project, data, retained)) = &owner {
            if *retained != 0 || data != &encoded {
                return Err("inspect recorded ownership and location before publication".into());
            }
            if *project != self.project.0 {
                self.read(&artifact)?;
                return Ok(artifact);
            }
        }
        let created = crate::artifact::publish(&self.root, bytes, &artifact)?;
        if created && owner.is_none() {
            tx.execute(
                "INSERT INTO owned(digest,project,artifact) VALUES (?1,?2,?3)",
                params![artifact.digest(), self.project.0, encoded],
            )
            .map_err(message)?;
        }
        tx.commit().map_err(message)?;
        Ok(artifact)
    }

    /// Retrieve verified bytes.
    ///
    /// # Errors
    ///
    /// The file is missing, redirected, unreadable or damaged.
    pub fn read(&self, artifact: &crate::Artifact) -> Result<Vec<u8>, String> {
        crate::artifact::read(&self.root, artifact)
    }

    /// Begin independent Work even where another request has the same context.
    ///
    /// # Errors
    ///
    /// The purpose is empty or the initial snapshot cannot be committed.
    pub fn create(&self, purpose: String, context: Context) -> Result<Work, String> {
        if purpose.trim().is_empty() {
            return Err("Work requires a purpose".into());
        }
        let id = WorkId(
            self.db
                .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
                .map_err(message)?,
        );
        let work = Work {
            project: self.project.clone(),
            id,
            revision: 0,
            purpose,
            contexts: vec![context],
            operations: Vec::new(),
            records: Vec::new(),
        };
        self.db
            .execute(
                "INSERT INTO work(project,id,revision,snapshot) VALUES (?1,?2,0,?3)",
                params![
                    self.project.0,
                    work.id.0,
                    serde_json::to_vec(&work).map_err(message)?
                ],
            )
            .map_err(message)?;
        Ok(work)
    }

    /// Read by explicit identity. An unknown or foreign identity returns no Work.
    ///
    /// # Errors
    ///
    /// The read failed or the stored identity or revision disagrees with the row.
    pub fn inspect(&self, id: &WorkId) -> Result<Option<Work>, String> {
        let row: Option<(i64, Vec<u8>)> = self
            .db
            .query_row(
                "SELECT revision,snapshot FROM work WHERE project=?1 AND id=?2",
                params![self.project.0, id.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(message)?;
        row.map(|(revision, bytes)| Self::decode(&self.project, id, revision, &bytes))
            .transpose()
    }

    fn decode(
        project: &ProjectId,
        id: &WorkId,
        revision: i64,
        bytes: &[u8],
    ) -> Result<Work, String> {
        let work: Work = serde_json::from_slice(bytes).map_err(message)?;
        if revision < 0 || work.project != *project || work.id != *id || work.revision != revision {
            return Err("Work snapshot disagrees with its identity or revision".into());
        }
        if work.purpose.trim().is_empty()
            || work.contexts.is_empty()
            || serde_json::to_vec(&work).map_err(message)? != bytes
        {
            return Err("invalid or noncanonical Work snapshot".into());
        }
        work.validate_operations()?;
        work.assessment()?;
        Ok(work)
    }

    /// Return all Work in this project, including ambiguous matches. A caller
    /// can select by identity after comparing the purposes and contexts.
    ///
    /// # Errors
    ///
    /// A database read or snapshot validation failed.
    pub fn candidates(&self) -> Result<Vec<Work>, String> {
        let mut statement = self
            .db
            .prepare("SELECT id FROM work WHERE project=?1 ORDER BY rowid")
            .map_err(message)?;
        let rows = statement
            .query_map([&self.project.0], |row| row.get::<_, String>(0))
            .map_err(message)?;
        rows.map(|row| {
            self.inspect(&WorkId(row.map_err(message)?))?
                .ok_or_else(|| "Work disappeared during listing".to_string())
        })
        .collect()
    }

    /// Add a session, rename or rebase observation without changing identity.
    ///
    /// # Errors
    ///
    /// The snapshot is stale, foreign or cannot be saved.
    pub fn associate(&self, work: &Work, context: Context) -> Result<Work, String> {
        let mut next = work.clone();
        if !next.contexts.contains(&context) {
            next.contexts.push(context);
        }
        self.save(work, next)
    }

    /// Record a verification, input change, explicit concern or disposition.
    /// A caller must first store the material it cites.
    ///
    /// # Errors
    ///
    /// A source is unavailable, the transition is invalid or the snapshot is stale.
    pub fn record(&self, work: &Work, record: crate::Record) -> Result<Work, String> {
        for artifact in record.sources() {
            self.read(artifact)?;
        }
        if let crate::Record::Verify(v) = &record {
            let (action, _, _) = work
                .operations()
                .iter()
                .find(|op| op.id() == &v.attempt.operation)
                .and_then(|op| op.actions().nth(v.attempt.action))
                .ok_or("unknown action")?;
            self.read(&action.input)?;
        }
        let mut next = work.clone();
        let revision = work.revision.checked_add(1).ok_or("revision exhausted")?;
        next.records
            .push(crate::evidence::Entry { revision, record });
        self.save(work, next)
    }

    /// Allocate an identity before the first attempt so a lost reservation
    /// response can be reconciled by the same identity.
    ///
    /// # Errors
    ///
    /// The database cannot allocate an id.
    pub fn operation_id(&self) -> Result<OperationId, String> {
        self.db
            .query_row("SELECT lower(hex(randomblob(16)))", [], |row| {
                row.get(0).map(OperationId)
            })
            .map_err(message)
    }

    /// Commit the complete set of requested actions without running any.
    ///
    /// # Errors
    ///
    /// A request is empty, conflicting, stale, or references missing input.
    pub fn reserve(
        &self,
        work: &Work,
        id: OperationId,
        scope: String,
        actions: Vec<Action>,
    ) -> Result<Work, String> {
        for action in &actions {
            self.read(&action.input)?;
        }
        let current = self.for_replay(work)?;
        let next = current.reserve(id, scope, actions)?;
        self.save_or_replay(work, &current, next)
    }

    /// Persist dispatch intent before returning the action. Never claim an
    /// uncertain launch or write twice.
    ///
    /// # Errors
    ///
    /// The claim is stale or unsafe, its input is damaged or persistence fails.
    pub fn claim(
        &self,
        work: &Work,
        id: &OperationId,
        index: usize,
    ) -> Result<(Work, Dispatch), String> {
        work.validate_operations()?;
        let (next, dispatch) = work.claim(id, index)?;
        self.read(&dispatch.action.input)?;
        if let Some(op) = work.operations().iter().find(|op| op.id() == id) {
            for event in op.events().filter(|e| e.attempt.action == index) {
                if let Observation::NotStarted(proof) = &event.observation {
                    self.read(proof)?;
                }
            }
        }
        let saved = self.save(work, next)?;
        Ok((saved, dispatch))
    }

    /// Record one observation and return its original outcome on exact replay.
    ///
    /// # Errors
    ///
    /// An identity conflicts, evidence is unavailable or the snapshot is stale.
    pub fn observe(&self, work: &Work, event: Event) -> Result<(Work, Status), String> {
        if matches!(event.observation, Observation::Answer(_)) {
            return Err("only the main session can supply an answer through resume".into());
        }
        self.deliver(work, event)
    }

    /// Record the main session's attributed answer without starting an effect.
    ///
    /// # Errors
    ///
    /// The attempt, question, authority, evidence or revision does not match.
    pub fn resume(
        &self,
        work: &Work,
        attempt: crate::Attempt,
        id: String,
        answer: crate::Answer,
    ) -> Result<(Work, Status), String> {
        self.deliver(
            work,
            Event {
                id,
                attempt,
                observation: Observation::Answer(answer),
            },
        )
    }

    /// Receive an external fact by dispatch ticket, even after sibling progress.
    /// No snapshot supplied by a caller can authorize a decision here.
    ///
    /// # Errors
    ///
    /// Reject decisions, unmatched attempts, missing evidence and conflicting receipts.
    pub fn receive(&self, event: Event) -> Result<(Work, Status), String> {
        if matches!(
            event.observation,
            Observation::Answer(_) | Observation::Stopped(_)
        ) {
            return Err("decisions and stop confirmations require a current snapshot".into());
        }
        let tx = self.writer()?;
        let current = self.inspect(&event.attempt.work)?.ok_or("unknown Work")?;
        self.validate_evidence(&event)?;
        let (next, outcome) = current.observe(event)?;
        if next == current {
            return Ok((current, outcome));
        }
        Ok((self.save_locked(&current, next, tx)?, outcome))
    }

    fn validate_evidence(&self, event: &Event) -> Result<(), String> {
        match &event.observation {
            Observation::Question(question) => {
                self.read(&question.source)?;
            }
            Observation::Answer(answer) => {
                self.read(&answer.source)?;
            }
            Observation::Started(_) => (),
            Observation::NotStarted(a)
            | Observation::Report(a)
            | Observation::Failure(a)
            | Observation::Stopped(a) => {
                self.read(a)?;
            }
        }
        Ok(())
    }

    fn deliver(&self, work: &Work, event: Event) -> Result<(Work, Status), String> {
        self.validate_evidence(&event)?;
        let current = self.for_replay(work)?;
        let (next, outcome) = current.observe(event)?;
        Ok((self.save_or_replay(work, &current, next)?, outcome))
    }

    /// Stop new dispatch while retaining all unfinished attempts for reconciliation.
    ///
    /// # Errors
    ///
    /// The operation is unknown or the update cannot commit.
    pub fn cancel(&self, work: &Work, id: &OperationId) -> Result<Work, String> {
        self.save(work, work.cancel(id)?)
    }

    // A caller can retry with the snapshot it held before losing a response.
    // Only an exact replay can succeed with that stale snapshot.
    fn for_replay(&self, expected: &Work) -> Result<Work, String> {
        if expected.project != self.project {
            return Err("foreign project".into());
        }
        self.inspect(&expected.id)?
            .ok_or_else(|| "unknown Work".into())
    }

    fn save_or_replay(&self, expected: &Work, current: &Work, next: Work) -> Result<Work, String> {
        if next == *current {
            return Ok(next);
        }
        if expected != current {
            return Err("stale revision, inspect before retry".into());
        }
        self.save(current, next)
    }

    fn writer(&self) -> Result<rusqlite::Transaction<'_>, String> {
        // SQLite can grant BEGIN IMMEDIATE on a read-only connection.
        // Refuse before any artifact operation writes outside SQLite.
        if self.db.is_readonly("main").map_err(message)? {
            return Err("inspection connection cannot write Work".into());
        }
        rusqlite::Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)
            .map_err(message)
    }

    fn save(&self, before: &Work, next: Work) -> Result<Work, String> {
        if self.project != next.project {
            return Err("foreign project".into());
        }
        if *before == next {
            return self
                .inspect(before.id())?
                .filter(|current| current == before)
                .ok_or_else(|| "unknown Work or stale revision, inspect before retry".into());
        }
        self.save_locked(before, next, self.writer()?)
    }

    fn save_locked(
        &self,
        before: &Work,
        mut next: Work,
        tx: rusqlite::Transaction<'_>,
    ) -> Result<Work, String> {
        let previous = next.revision;
        next.revision = previous.checked_add(1).ok_or("revision exhausted")?;
        next.assessment()?;
        // Cleanup and publication serialize on the same writer. Check new
        // references inside the transaction even if prepared outside it.
        for artifact in next.artifacts().difference(&before.artifacts()) {
            self.read(artifact)?;
        }
        // The predicate compares serialized bytes too. A format change needs compatible
        // encoding or a migration before existing writers can advance.
        let updated = tx
            .execute(
                "UPDATE work SET revision=?1,snapshot=?2
             WHERE project=?3 AND id=?4 AND revision=?5 AND snapshot=?6",
                params![
                    next.revision,
                    serde_json::to_vec(&next).map_err(message)?,
                    self.project.0,
                    next.id.0,
                    previous,
                    serde_json::to_vec(before).map_err(message)?,
                ],
            )
            .map_err(message)?;
        if updated != 1 {
            return Err("unknown Work or stale revision, inspect before retry".into());
        }
        tx.commit().map_err(message)?;
        Ok(next)
    }
}

fn recover(root: &Path) -> String {
    format!("missing Work database with recovery files in {}. Preserve the directory and reconcile before creating new state.",root.display())
}

fn check_database_file(file: &Path, meta: &std::fs::Metadata) -> Result<(), String> {
    if !meta.is_file() {
        return Err(format!("expected a plain file at {}", file.display()));
    }
    #[cfg(unix)]
    let links = std::os::unix::fs::MetadataExt::nlink(meta);
    #[cfg(windows)]
    let links = winapi_util::file::information(std::fs::File::open(file).map_err(message)?)
        .map_err(message)?
        .number_of_links();
    #[cfg(any(unix, windows))]
    if links != 1 {
        return Err(format!("hard-linked database file at {}", file.display()));
    }
    Ok(())
}

pub(super) fn plain(path: &Path) -> Result<Option<std::fs::Metadata>, String> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(message(e)),
    };
    #[cfg(windows)]
    let redirected = {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let redirected = meta.is_symlink();
    if redirected {
        return Err(format!("redirected state path {}", path.display()));
    }
    Ok(Some(meta))
}

fn format_version(tx: &Connection) -> Result<(i64, i64), String> {
    let app: i64 = tx
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .map_err(message)?;
    let version: i64 = tx
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(message)?;
    Ok((app, version))
}

fn migrate(tx: &rusqlite::Transaction<'_>, schema: &str) -> Result<(), String> {
    let (app, version) = format_version(tx)?;
    if app == 1263296850 && matches!(version, 1..=4) {
        // Empty lists are omitted, preserving the bytes of earlier snapshots.
        return tx.execute_batch(OWNERSHIP).map_err(message);
    }
    if (app, version) == (1263296850, 5) {
        return Ok(());
    }
    if (app, version) == (0, 0) {
        let occupied: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                r.get(0)
            })
            .map_err(message)?;
        if !occupied {
            tx.execute_batch(schema).map_err(message)?;
            return tx.execute_batch(OWNERSHIP).map_err(message);
        }
    }
    Err(incompatible(app, version))
}

fn incompatible(app: i64, version: i64) -> String {
    format!(
        "incompatible Work database (application {app}, schema {version}). \
         Keep the state directory and reopen with a compatible binary."
    )
}

#[cfg(test)]
mod tests;
