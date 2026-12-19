use super::*;

/// Versioned state supplied by one kind of operation.
pub trait Driver: Serialize + serde::de::DeserializeOwned {
    /// Stable driver name.
    const NAME: &'static str;
    /// Change whenever an earlier checkpoint cannot be advanced.
    const VERSION: u32;
}

/// State read at one revision. Only a successful commit advances it.
#[derive(Debug)]
pub struct Checkpoint<D> {
    operation: OperationId,
    revision: i64,
    /// Saved decisions.
    pub state: D,
}

impl<D> Checkpoint<D> {
    /// Operation to inspect or recover.
    pub fn operation(&self) -> &OperationId {
        &self.operation
    }
    /// Revision on which the next decision depends.
    pub fn revision(&self) -> i64 {
        self.revision
    }
}

/// Immutable inputs for one exchange.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Request {
    /// Selected provider and model.
    pub target: Target,
    /// Revision under investigation.
    pub subject: String,
    /// Optional comparison revision.
    pub base: Option<String>,
    /// Exact worker assignment.
    pub brief: Artifact,
    /// Other supplied material.
    pub evidence: Vec<Artifact>,
}

/// Worker actions committed with the decisions that requested them.
#[derive(Clone, Debug)]
pub enum Action {
    /// Start a distinct context.
    Start(ConversationId, Request),
    /// Address a confirmed context after its previous exchange.
    Continue(ExchangeId, Request),
    /// Retry this exact attempt's request after reconciliation.
    Retry(AttemptId),
}

/// Recent request metadata, available even without a matching driver.
#[derive(Debug)]
pub struct Summary {
    /// Operation to inspect.
    pub operation: OperationId,
    /// Time of submission in Unix seconds.
    pub created: i64,
    /// Short description including the intended investigation target.
    pub description: String,
    /// Most recently scheduled exchange, if any. Earlier targets remain in the attempt history.
    pub latest: Option<Request>,
    /// Driver that owns the checkpoint.
    pub driver: String,
    /// Required driver version.
    pub version: u32,
}

impl Store {
    /// Allocate an identity before encoding the driver's next state.
    ///
    /// # Errors
    /// SQLite cannot supply a random identity.
    pub fn conversation_id(&self) -> Result<ConversationId, String> {
        self.db
            .query_row("SELECT lower(hex(randomblob(16)))", [], |row| {
                row.get(0).map(ConversationId)
            })
            .map_err(message)
    }

    /// Submit an independent initial checkpoint. Identical submissions are distinct.
    ///
    /// # Errors
    /// Encoding, storage or any requested action fails.
    pub fn submit<D: Driver>(
        &mut self,
        session: &str,
        description: &str,
        state: D,
        actions: &[Action],
    ) -> Result<Checkpoint<D>, String> {
        self.submit_limited(session, description, state, actions, None)
    }

    /// Submit an operation and its optional concurrency limit atomically.
    ///
    /// # Errors
    /// Encoding, storage or any requested action fails.
    pub fn submit_limited<D: Driver>(
        &mut self,
        session: &str,
        description: &str,
        state: D,
        actions: &[Action],
        workers: Option<std::num::NonZeroU32>,
    ) -> Result<Checkpoint<D>, String> {
        let bytes = encode(&state)?;
        self.validate_inputs(actions)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(message)?;
        let operation = tx
            .query_row(
                "INSERT INTO operations(project, session, summary, driver, version, checkpoint, workers)
           VALUES(?,?,?,?,?,?,?) RETURNING id",
                params![
                    self.project,
                    session,
                    description,
                    D::NAME,
                    D::VERSION,
                    bytes, workers.map(std::num::NonZeroU32::get)
                ],
                |row| row.get(0).map(OperationId),
            )
            .map_err(message)?;
        schedule(&tx, &operation, actions)?;
        tx.commit().map_err(message)?;
        Ok(Checkpoint {
            operation,
            revision: 0,
            state,
        })
    }

    /// Discover requests for this project and session without executing them.
    ///
    /// # Errors
    /// SQLite cannot read the request metadata.
    pub fn recent(&self, session: &str, limit: u32) -> Result<Vec<Summary>, String> {
        self.discover(Some(session), limit)
    }

    /// List this project's latest requests, optionally scoped to a session.
    ///
    /// # Errors
    /// SQLite cannot read the operation metadata.
    pub fn discover(&self, session: Option<&str>, limit: u32) -> Result<Vec<Summary>, String> {
        let sql = "SELECT id, created, summary, driver, version,
                 (SELECT e.request FROM exchanges e JOIN conversations c ON c.id=e.conversation
                  WHERE c.operation=operations.id ORDER BY e.rowid DESC LIMIT 1)
            FROM operations WHERE project=? AND (?2 IS NULL OR session=?2) ORDER BY created DESC,rowid DESC LIMIT ?";
        let mut query = self.db.prepare(sql).map_err(message)?;
        let mut rows = query
            .query(params![self.project, session, limit])
            .map_err(message)?;
        let mut summaries = Vec::new();
        while let Some(row) = rows.next().map_err(message)? {
            let bytes: Option<Vec<u8>> = row.get(5).map_err(message)?;
            summaries.push(Summary {
                operation: OperationId(row.get(0).map_err(message)?),
                created: row.get(1).map_err(message)?,
                description: row.get(2).map_err(message)?,
                driver: row.get(3).map_err(message)?,
                version: row.get(4).map_err(message)?,
                latest: bytes.as_deref().map(decode).transpose()?,
            });
        }
        Ok(summaries)
    }

    /// Original session family supplied at submission. An empty value
    /// means no reliable session identity was supplied.
    ///
    /// # Errors
    /// The operation cannot be read in this project.
    pub fn session(&self, id: &OperationId) -> Result<Option<String>, String> {
        let value: String = self
            .db
            .query_row(
                "SELECT session FROM operations WHERE project=? AND id=?",
                params![self.project, id.0],
                |r| r.get(0),
            )
            .map_err(message)?;
        Ok((!value.is_empty()).then_some(value))
    }

    /// Load decisions only when this driver understands their encoding.
    ///
    /// # Errors
    /// The operation is absent, incompatible or unreadable.
    pub fn checkpoint<D: Driver>(&self, id: &OperationId) -> Result<Checkpoint<D>, String> {
        let (driver,version,revision,bytes):(String,u32,i64,Vec<u8>)=self.db.query_row(
            "SELECT driver,version,revision,checkpoint FROM operations WHERE project=? AND id=?",
            params![self.project,id.0],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(message)?;
        if driver != D::NAME || version != D::VERSION {
            return Err(format!("use a compatible driver for {driver} version {version} or inspect attempts directly"));
        }
        Ok(Checkpoint {
            operation: id.clone(),
            revision,
            state: decode(&bytes)?,
        })
    }

    /// Commit decisions, consumed outcomes and new requests together.
    ///
    /// # Errors
    /// A stale revision, invalid input, repeated consumption or storage failure
    /// rolls back the entire transition.
    pub fn advance<D: Driver>(
        &mut self,
        previous: &Checkpoint<D>,
        state: D,
        consumed: &[&Attempt],
        actions: &[Action],
    ) -> Result<Checkpoint<D>, String> {
        let operation = &previous.operation;
        let bytes = encode(&state)?;
        self.validate_inputs(actions)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(message)?;
        let revision = previous
            .revision
            .checked_add(1)
            .ok_or("revision exhausted")?;
        if tx
            .execute(
                "UPDATE operations SET revision=?,checkpoint=?
           WHERE project=? AND id=? AND driver=? AND version=? AND revision=? AND (cancelled=0 OR ?)",
                params![
                    revision,
                    bytes,
                    self.project,
                    operation.0,
                    D::NAME,
                    D::VERSION,
                    previous.revision, actions.is_empty()
                ],
            )
            .map_err(message)?
            != 1
        {
            return Err("stale or incompatible checkpoint, reload before advancing".into());
        }
        for snapshot in consumed {
            let id = &snapshot.id;
            let report = snapshot
                .receipt
                .as_ref()
                .ok_or("inspect the finished attempt first")?;
            let sql = "UPDATE attempts SET incorporated=? WHERE conversation=? AND position=? AND number=?
                AND finished=? AND incorporated IS NULL
                AND (SELECT count(*) FROM observations o WHERE o.conversation=attempts.conversation
                    AND o.position=attempts.position AND o.number=attempts.number)=?
                AND conversation IN (SELECT id FROM conversations WHERE operation=?)";
            if tx
                .execute(
                    sql,
                    params![
                        revision,
                        id.exchange.conversation.0,
                        id.exchange.position,
                        id.number,
                        encode(report)?,
                        i64::try_from(snapshot.observations.len()).map_err(message)?,
                        operation.0
                    ],
                )
                .map_err(message)?
                != 1
            {
                return Err("outcome stale, unavailable or already incorporated".into());
            }
        }
        schedule(&tx, operation, actions)?;
        tx.commit().map_err(message)?;
        Ok(Checkpoint {
            operation: operation.clone(),
            revision,
            state,
        })
    }

    fn validate_inputs(&self, actions: &[Action]) -> Result<(), String> {
        for action in actions {
            if let Action::Start(_, request) | Action::Continue(_, request) = action {
                for id in std::iter::once(&request.brief).chain(&request.evidence) {
                    self.read(id)?;
                }
            }
        }
        Ok(())
    }
}

fn schedule(tx: &Connection, operation: &OperationId, actions: &[Action]) -> Result<(), String> {
    for action in actions {
        let (conversation, position, number, request) = match action {
            Action::Start(id, request) => {
                tx.execute(
                    "INSERT INTO conversations(id,operation,harness) VALUES(?,?,?)",
                    params![id.0, operation.0, request.target.harness],
                )
                .map_err(message)?;
                (id, 1, 1, Some(request))
            }
            Action::Continue(previous, request) => {
                ready(tx, operation, previous, None)?;
                let sql = "SELECT 1 FROM conversations WHERE id=? AND harness=? AND confirmed IS NOT NULL";
                let valid = tx
                    .prepare(sql)
                    .map_err(message)?
                    .exists(params![previous.conversation.0, request.target.harness])
                    .map_err(message)?;
                if !valid {
                    return Err("continuation needs a matching confirmed native handle. Inspect the attempt or explicitly request a replacement conversation".into());
                }
                (
                    &previous.conversation,
                    previous
                        .position
                        .checked_add(1)
                        .ok_or("exchange sequence exhausted")?,
                    1,
                    Some(request),
                )
            }
            Action::Retry(previous) => {
                ready(tx, operation, &previous.exchange, Some(previous.number))?;
                (
                    &previous.exchange.conversation,
                    previous.exchange.position,
                    previous
                        .number
                        .checked_add(1)
                        .ok_or("attempt sequence exhausted")?,
                    None,
                )
            }
        };
        if let Some(request) = request {
            tx.execute(
                "INSERT INTO exchanges VALUES(?,?,?)",
                params![conversation.0, position, encode(request)?],
            )
            .map_err(message)?;
        }
        tx.execute(
            "INSERT INTO attempts(conversation,position,number) VALUES(?,?,?)",
            params![conversation.0, position, number],
        )
        .map_err(message)?;
    }
    Ok(())
}

// Only the tip can have a successor. An answer can be incorporated before
// cleanup, but another runner must wait until the old one cannot launch.
fn ready(
    tx: &Connection,
    operation: &OperationId,
    id: &ExchangeId,
    attempt: Option<u32>,
) -> Result<(), String> {
    let ready = tx
        .query_row(
            "SELECT a.position=? AND (? IS NULL OR a.number=?)
        AND a.stopped IS NOT NULL AND a.incorporated IS NOT NULL
        FROM attempts a JOIN conversations c ON a.conversation=c.id
        WHERE c.operation=? AND c.id=? ORDER BY a.position DESC,a.number DESC LIMIT 1",
            params![
                id.position,
                attempt,
                attempt,
                operation.0,
                id.conversation.0
            ],
            |r| r.get::<_, bool>(0),
        )
        .optional()
        .map_err(message)?;
    if ready != Some(true) {
        return Err("expected the current, reconciled and incorporated attempt".into());
    }
    Ok(())
}
