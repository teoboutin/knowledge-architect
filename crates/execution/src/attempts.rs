use super::*;
use knowledge_architect_agents::Binding;

/// A runner's independently recorded observation.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Observation {
    /// Stable within the attempt, including across collection retries.
    pub identity: String,
    /// What was observed.
    pub fact: Fact,
}

/// Observations can arrive before process completion or after a coordinator exits.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub enum Fact {
    /// A handle allocated locally before the first launch.
    Requested(String),
    /// A handle returned by the harness and an optional resume location.
    Confirmed(String, Option<String>),
    /// Correlated answer bytes.
    Answer(Artifact),
    /// Other collected output, with its source.
    Capture(String, Artifact),
    /// A missing, incomplete or unreadable capture.
    Gap(String),
    /// Matching checkout lease.
    Acquired(String),
    /// Release after verified termination.
    Released(String),
    /// External evidence that this runner can no longer launch and its processes stopped.
    Stopped(String),
}

/// The runner's exit report. Process success implies nothing about an answer.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Receipt {
    /// Exit code when available.
    pub code: Option<i32>,
    /// Failure or recovery explanation when needed.
    pub detail: Option<String>,
}

/// Inspection does not need to decode the driver checkpoint.
#[derive(Debug)]
pub struct Attempt {
    /// Identity of this effort.
    pub id: AttemptId,
    /// Assignment at this position.
    pub request: Request,
    /// Runner and supervision scope, absent before a claim.
    pub claim: Option<(String, String)>,
    /// Current conversation identity, including any unconfirmed request.
    pub binding: Binding,
    /// Facts in collection order.
    pub observations: Vec<Observation>,
    /// Report from the runner or recovery.
    pub receipt: Option<Receipt>,
    /// Driver revision that consumed the report.
    pub incorporated: Option<i64>,
}

impl Store {
    /// Claim a ready attempt. Only the successful caller may launch.
    ///
    /// # Errors
    /// The attempt is unavailable or the commit failed. Do not launch on error.
    pub fn claim(&self, id: &AttemptId, runner: &str, scope: &str) -> Result<(), String> {
        if runner.is_empty() || scope.is_empty() {
            return Err("missing runner or supervision identity".into());
        }
        let sql = "UPDATE attempts SET runner=?,scope=?,claimed=unixepoch()
            WHERE conversation=? AND position=? AND number=? AND runner IS NULL AND conversation IN
            (SELECT c.id FROM conversations c JOIN operations o ON c.operation=o.id WHERE o.project=?)";
        let changed = self
            .db
            .execute(
                sql,
                params![
                    runner,
                    scope,
                    id.exchange.conversation.0,
                    id.exchange.position,
                    id.number,
                    self.project
                ],
            )
            .map_err(message)?;
        if changed != 1 {
            return Err("attempt absent or already claimed, reconcile before retry".into());
        }
        Ok(())
    }

    /// Save a single fact. Reusing an observation identity requires identical content.
    ///
    /// # Errors
    /// The attempt is unclaimed, the evidence is invalid or persistence fails.
    pub fn observe(
        &mut self,
        id: &AttemptId,
        scope: &str,
        observation: &Observation,
    ) -> Result<(), String> {
        match &observation.fact {
            Fact::Answer(a) | Fact::Capture(_, a) => {
                self.read(a)?;
            }
            _ => (),
        }
        let bytes = encode(&observation.fact)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(message)?;
        let cid = &id.exchange.conversation.0;
        let status = "SELECT finished IS NOT NULL, stopped IS NOT NULL
            FROM attempts a JOIN conversations c ON a.conversation=c.id
            JOIN operations o ON c.operation=o.id
            WHERE a.conversation=? AND a.position=? AND a.number=? AND a.scope=? AND o.project=?";
        let (finished, stopped): (bool, bool) = tx
            .query_row(
                status,
                params![cid, id.exchange.position, id.number, scope, self.project],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(message)?
            .ok_or("no matching claim in this project")?;
        let prior: Option<Vec<u8>> = tx
            .query_row(
                "SELECT fact FROM observations
            WHERE conversation=? AND position=? AND number=? AND identity=?",
                params![cid, id.exchange.position, id.number, observation.identity],
                |r| r.get(0),
            )
            .optional()
            .map_err(message)?;
        if let Some(prior) = prior {
            return if prior == bytes {
                Ok(())
            } else {
                Err("conflicting observation identity".into())
            };
        }
        // A receipt seals the answer seen by the driver. Replays above remain
        // valid. Supervision can still record termination and lease release.
        match &observation.fact {
            Fact::Stopped(reason) => {
                if reason.trim().is_empty() {
                    return Err("termination needs evidence".into());
                }
                let sql = "UPDATE attempts SET stopped=? WHERE conversation=? AND position=? AND number=?";
                tx.execute(sql, params![reason, cid, id.exchange.position, id.number])
                    .map_err(message)?;
            }
            Fact::Released(lease) => {
                let sql = "UPDATE attempts SET released=1
                    WHERE lease=? AND conversation=? AND position=? AND number=?
                    AND stopped IS NOT NULL AND released=0";
                if tx
                    .execute(sql, params![lease, cid, id.exchange.position, id.number])
                    .map_err(message)?
                    != 1
                {
                    return Err("release needs the held lease and verified termination".into());
                }
            }
            _ if finished => return Err("report already sealed".into()),
            Fact::Acquired(lease) => {
                let sql =
                    "UPDATE attempts SET lease=? WHERE conversation=? AND position=? AND number=?
                    AND lease IS NULL AND stopped IS NULL";
                if lease.is_empty()
                    || tx
                        .execute(sql, params![lease, cid, id.exchange.position, id.number])
                        .map_err(message)?
                        != 1
                {
                    return Err("attempt cannot acquire another lease".into());
                }
            }
            Fact::Requested(handle) => {
                let sql = "UPDATE conversations SET requested=? WHERE id=? AND confirmed IS NULL
                    AND (requested IS NULL OR requested=?)";
                if stopped
                    || handle.is_empty()
                    || tx
                        .execute(sql, params![handle, cid, handle])
                        .map_err(message)?
                        != 1
                {
                    return Err("invalid or conflicting handle request".into());
                }
            }
            Fact::Confirmed(handle, location) => {
                let sql = "UPDATE conversations SET confirmed=?,location=COALESCE(?,location)
                    WHERE id=? AND (requested IS NULL OR requested=?) AND (confirmed IS NULL OR confirmed=?)";
                if handle.is_empty()
                    || tx
                        .execute(sql, params![handle, location, cid, handle, handle])
                        .map_err(message)?
                        != 1
                {
                    return Err("conflicting native handle, investigate before continuing".into());
                }
            }
            _ => (),
        }
        tx.execute(
            "INSERT INTO observations VALUES(?,?,?,?,?)",
            params![
                cid,
                id.exchange.position,
                id.number,
                observation.identity,
                bytes
            ],
        )
        .map_err(message)?;
        tx.commit().map_err(message)
    }

    /// Seal the collected outputs after draining them. A report alone establishes
    /// neither termination nor an answer. Recovery must first exclude a live runner.
    ///
    /// # Errors
    /// The attempt has no claim, an incompatible report or a storage fault.
    pub fn finish(&self, id: &AttemptId, scope: &str, report: &Receipt) -> Result<(), String> {
        let bytes = encode(report)?;
        let sql = "UPDATE attempts SET finished=? WHERE conversation=? AND position=? AND number=?
            AND scope=? AND (finished IS NULL OR finished=?) AND conversation IN
            (SELECT c.id FROM conversations c JOIN operations o ON c.operation=o.id WHERE o.project=?)";
        if self
            .db
            .execute(
                sql,
                params![
                    bytes,
                    id.exchange.conversation.0,
                    id.exchange.position,
                    id.number,
                    scope,
                    bytes,
                    self.project
                ],
            )
            .map_err(message)?
            != 1
        {
            return Err("missing claim or conflicting report".into());
        }
        Ok(())
    }
}

impl Store {
    /// Read all attempts from one consistent snapshot, including earlier
    /// attempts and reports that have yet to reach the driver.
    ///
    /// # Errors
    /// The operation is absent or stored observations cannot be decoded.
    pub fn attempts(&self, operation: &OperationId) -> Result<Vec<Attempt>, String> {
        let tx = self.db.unchecked_transaction().map_err(message)?;
        if !tx
            .prepare("SELECT 1 FROM operations WHERE id=? AND project=?")
            .map_err(message)?
            .exists(params![operation.0, self.project])
            .map_err(message)?
        {
            return Err("unknown operation".into());
        }
        let sql = "SELECT a.conversation,a.position,a.number,e.request,a.runner,a.scope,
            c.confirmed,c.location,a.finished,a.incorporated,c.harness,c.requested FROM attempts a
            JOIN exchanges e USING(conversation,position) JOIN conversations c ON c.id=a.conversation
            WHERE c.operation=? ORDER BY a.rowid";
        let mut query = tx.prepare(sql).map_err(message)?;
        let sql = "SELECT identity,fact FROM observations WHERE conversation=? AND position=? AND number=? ORDER BY rowid";
        let mut facts = tx.prepare(sql).map_err(message)?;
        let mut rows = query.query([&operation.0]).map_err(message)?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(message)? {
            let cid: String = row.get(0).map_err(message)?;
            let position = row.get(1).map_err(message)?;
            let number = row.get(2).map_err(message)?;
            let mut observed = facts
                .query(params![cid, position, number])
                .map_err(message)?;
            let mut observations = Vec::new();
            while let Some(fact) = observed.next().map_err(message)? {
                observations.push(Observation {
                    identity: fact.get(0).map_err(message)?,
                    fact: decode(&fact.get::<_, Vec<u8>>(1).map_err(message)?)?,
                });
            }
            let handle: Option<String> = row.get(6).map_err(message)?;
            let location: Option<String> = row.get(7).map_err(message)?;
            let receipt: Option<Vec<u8>> = row.get(8).map_err(message)?;
            result.push(Attempt {
                id: AttemptId {
                    exchange: ExchangeId {
                        conversation: ConversationId(cid),
                        position,
                    },
                    number,
                },
                request: decode(&row.get::<_, Vec<u8>>(3).map_err(message)?)?,
                claim: row
                    .get::<_, Option<String>>(4)
                    .map_err(message)?
                    .zip(row.get(5).map_err(message)?),
                binding: Binding {
                    harness: row.get(10).map_err(message)?,
                    requested: row.get(11).map_err(message)?,
                    confirmed: handle,
                    location: location.map(Into::into),
                },
                observations,
                receipt: receipt.as_deref().map(decode).transpose()?,
                incorporated: row.get(9).map_err(message)?,
            });
        }
        Ok(result)
    }
}
