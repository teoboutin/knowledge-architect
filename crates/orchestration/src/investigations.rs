//! Independent searches and reviews. Selection and interpretation belong to
//! the activity. Both can ask a question without stalling their siblings.
use knowledge_architect_agents::{interpret, AttemptId, ExchangeId, OperationId, Reply, Target};
use knowledge_architect_execution::{
    Action, Attempt, Checkpoint, Driver, Fact, Receipt, Request, Store,
};
use knowledge_architect_local_state::Artifact;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;
mod classification;
pub use classification::Worksheet;

/// The two purposes share execution. Neither a search nor a review
/// establishes correctness by completing.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Purpose {
    /// Explore a question or inspect assigned material.
    Search,
    /// Independently scrutinize a committed revision.
    Review,
}

/// The exact assignment to deliver. Each follow-up has its own revision,
/// comparison and instructions, even in the same native conversation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Brief {
    /// Last journal entry visible by default to this worker, fixed at dispatch.
    #[serde(default)]
    pub journal_through: Option<i64>,
    /// Native source position for the same worker, if available.
    #[serde(default)]
    pub native_through: Option<String>,
    /// Responsibility of this worker.
    pub role: String,
    /// If set, read the role again from the next subject on reassessment.
    #[serde(default)]
    pub handbook_role: bool,
    /// Method or project brief from the selected revision.
    pub instructions: String,
    /// Requested report.
    pub contract: String,
    /// Individual question, including limits on investigation.
    pub scope: String,
    /// Optional per-entry classification of a frozen partition.
    #[serde(default)]
    pub worksheet: Option<Worksheet>,
    /// Optional checkout preparation for this exchange only.
    #[serde(default)]
    pub preparation: Option<String>,
    /// Selected immutable inputs relative to the fresh inputs directory.
    #[serde(default)]
    pub inputs: std::collections::BTreeMap<String, Artifact>,
}

/// A selected assignment before publishing it.
#[derive(Clone, Debug, Serialize)]
pub struct Assignment {
    /// Exact worker text.
    pub brief: Brief,
    /// Selected execution backend.
    pub target: Target,
    /// Concrete commit.
    pub subject: String,
    /// Optional comparison commit.
    pub base: Option<String>,
}

fn commit(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn validate_input(path: &str) -> Result<(), String> {
    if path.split('/').any(|p| matches!(p, "" | "." | ".."))
        || path.chars().any(char::is_control)
        || path.contains('\\')
        || path.contains(':')
    {
        return Err(format!("invalid input name {path:?}"));
    }
    Ok(())
}

impl Assignment {
    fn freeze(&self, db: &Store) -> Result<Request, String> {
        let brief = &self.brief;
        if !commit(&self.subject) || self.base.as_deref().is_some_and(|s| !commit(s)) {
            return Err("resolve the subject and comparison to commits before submission".into());
        }
        if [
            &brief.role,
            &brief.instructions,
            &brief.contract,
            &brief.scope,
            &self.target.harness,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
        {
            return Err("missing worker assignment".into());
        }
        for path in brief.inputs.keys() {
            validate_input(path)?;
        }
        Ok(Request {
            target: self.target.clone(),
            subject: self.subject.to_ascii_lowercase(),
            base: self.base.as_ref().map(|s| s.to_ascii_lowercase()),
            brief: db.put(&serde_json::to_vec(brief).map_err(|e| e.to_string())?)?,
            evidence: brief
                .inputs
                .values()
                .chain(
                    brief
                        .worksheet
                        .iter()
                        .filter_map(|sheet| sheet.draft.as_ref()),
                )
                .cloned()
                .collect(),
        })
    }
}

/// Interpretation of the delivered text, independent of exit status.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Delivery {
    /// A report awaits judgement.
    Report,
    /// The main session can answer this worker.
    Question,
    /// Inspect the original bytes before deciding what to do.
    Ambiguous,
    /// No final reply was observed.
    Missing,
}

/// A collected result. Execution details and the content remain separate.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Outcome {
    /// Exact source of the result.
    pub attempt: AttemptId,
    /// Process outcome, possibly unknown after loss.
    pub receipt: Receipt,
    /// Complete replies, even if execution failed.
    pub answers: Vec<Artifact>,
    /// Interpretation of the answer.
    pub delivery: Delivery,
    /// A mechanically complete classification, independent of the text reply.
    pub classification: Option<Artifact>,
    /// Diagnostics, including partial capture.
    pub gaps: Vec<String>,
}

impl Outcome {
    /// Whether this result needs attention before ordinary aggregation.
    pub fn needs_attention(&self) -> bool {
        self.delivery != Delivery::Report
            || self.receipt.code != Some(0)
            || self.receipt.detail.is_some()
            || !self.gaps.is_empty()
    }
}

/// A branch awaiting one worker or judgement on its last result.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Member {
    /// Current request in the conversation.
    pub exchange: ExchangeId,
    /// Earlier exchanges remain available from the attempt history.
    pub outcome: Option<Outcome>,
}

/// One group in selection order.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Batch {
    /// All current worksheets in assignment order after reports and section checks succeed.
    pub combined: Option<Artifact>,
    /// Reason for dispatch.
    pub purpose: Purpose,
    /// Results never change order when the arrival order changes.
    pub members: Vec<Member>,
}

impl Driver for Batch {
    const NAME: &'static str = "investigations";
    const VERSION: u32 = 4;
}

impl Batch {
    /// Commit the complete selection before any runner is started.
    ///
    /// # Errors
    /// Empty or incomplete assignment, invalid revision or failed publication.
    pub fn start(
        db: &mut Store,
        session: &str,
        description: &str,
        purpose: Purpose,
        assignments: &[Assignment],
        workers: Option<NonZeroU32>,
    ) -> Result<Checkpoint<Self>, String> {
        if assignments.is_empty() {
            return Err("select at least one investigation".into());
        }
        let mut members = vec![];
        let mut actions = vec![];
        for job in assignments {
            let conversation = db.conversation_id()?;
            actions.push(Action::Start(conversation.clone(), job.freeze(db)?));
            members.push(Member {
                exchange: ExchangeId {
                    conversation,
                    position: 1,
                },
                outcome: None,
            });
        }
        db.submit_limited(
            session,
            description,
            Self {
                purpose,
                members,
                combined: None,
            },
            &actions,
            workers,
        )
    }

    fn accept(&mut self, outcome: Outcome) -> Result<(), String> {
        let member = self
            .members
            .iter_mut()
            .find(|m| m.exchange == outcome.attempt.exchange)
            .ok_or("foreign exchange")?;
        if member.outcome.is_some() {
            return Err("already incorporated".into());
        }
        member.outcome = Some(outcome);
        Ok(())
    }

    /// All latest reports in assignment order, only after every branch
    /// delivered one without an outstanding question or execution problem.
    pub fn reports(&self) -> Option<Vec<&Artifact>> {
        self.members
            .iter()
            .map(|m| {
                let outcome = m.outcome.as_ref()?;
                if outcome.needs_attention() {
                    return None;
                }
                outcome.answers.first()
            })
            .collect()
    }
}

fn delivery(replies: &[String]) -> Delivery {
    match replies {
        [] => Delivery::Missing,
        [one] => match interpret(one) {
            Reply::Text(_) => Delivery::Report,
            Reply::Question { .. } => Delivery::Question,
            Reply::Ambiguous(_) => Delivery::Ambiguous,
        },
        _ => Delivery::Ambiguous,
    }
}

fn outcome(db: &Store, attempt: &Attempt) -> Option<Outcome> {
    let receipt = attempt.receipt.clone()?;
    let mut answers = vec![];
    let mut texts = vec![];
    let mut gaps = vec![];
    let mut held = false;
    let mut stopped = false;
    for o in &attempt.observations {
        match &o.fact {
            Fact::Answer(id) => {
                match db
                    .read(id)
                    .and_then(|bytes| String::from_utf8(bytes).map_err(|e| e.to_string()))
                {
                    Ok(text) => texts.push(text),
                    Err(error) => gaps.push(format!("cannot read answer {}: {error}", id.digest())),
                }
                answers.push(id.clone());
            }
            Fact::Gap(reason) => gaps.push(reason.clone()),
            Fact::Stopped(_) => stopped = true,
            Fact::Acquired(_) => held = true,
            Fact::Released(_) => held = false,
            _ => (),
        }
    }
    if held || !stopped {
        return None;
    }
    let classification = match classification::evaluate(db, attempt) {
        Ok(file) => file,
        Err(errors) => {
            gaps.extend(errors);
            None
        }
    };
    Some(Outcome {
        classification,
        attempt: attempt.id.clone(),
        receipt,
        delivery: if texts.len() == answers.len() {
            delivery(&texts)
        } else {
            Delivery::Ambiguous
        },
        answers,
        gaps,
    })
}

/// Incorporate all newly collected workers without waiting for siblings.
///
/// # Errors
/// A competing decision won, the driver version differs or observations are unreadable.
pub fn collect(db: &mut Store, op: &OperationId) -> Result<Checkpoint<Batch>, String> {
    let checkpoint = db.checkpoint::<Batch>(op)?;
    let attempts = db.attempts(op)?;
    let mut state = checkpoint.state.clone();
    let mut consumed = vec![];
    for a in attempts.iter().filter(|a| a.incorporated.is_none()) {
        if let Some(result) = outcome(db, a) {
            state.accept(result)?;
            consumed.push(a);
        }
    }
    if consumed.is_empty() {
        return Ok(checkpoint);
    }
    if let Some(files) = state
        .members
        .iter()
        .map(|m| {
            let outcome = m.outcome.as_ref()?;
            if outcome.needs_attention() {
                return None;
            }
            outcome.classification.as_ref()
        })
        .collect::<Option<Vec<_>>>()
    {
        let mut combined = vec![];
        for file in files {
            combined.extend(db.read(file)?);
            combined.extend(b"\n\n");
        }
        state.combined = Some(db.put(&combined)?);
    }
    db.advance(&checkpoint, state, &consumed, &[])
}

/// Commit a follow-up to one specific, completed exchange. The expected
/// position prevents a repeated answer from continuing a later request.
///
/// # Errors
/// The exchange is stale, incomplete or lacks a confirmed native identity.
pub fn follow_up(
    db: &mut Store,
    op: &OperationId,
    previous: &ExchangeId,
    assignment: &Assignment,
) -> Result<Checkpoint<Batch>, String> {
    resubmit(db, op, previous, assignment, false)
}

/// Explicitly reconstruct one branch with a new conversation and selected
/// material. Earlier exchanges remain available under the prior identity.
///
/// # Errors
/// The exchange is stale or unfinished, or the new request cannot be published.
pub fn replace(
    db: &mut Store,
    op: &OperationId,
    previous: &ExchangeId,
    assignment: &Assignment,
) -> Result<Checkpoint<Batch>, String> {
    resubmit(db, op, previous, assignment, true)
}

fn resubmit(
    db: &mut Store,
    op: &OperationId,
    previous: &ExchangeId,
    assignment: &Assignment,
    replacement: bool,
) -> Result<Checkpoint<Batch>, String> {
    let checkpoint = db.checkpoint::<Batch>(op)?;
    let mut state = checkpoint.state.clone();
    let member = state
        .members
        .iter_mut()
        .find(|m| &m.exchange == previous && m.outcome.is_some())
        .ok_or("expected a collected current exchange")?;
    let action = if replacement {
        let mut job = assignment.clone();
        job.brief.scope=format!("Reconstructed context from conversation {} exchange {}. You have a fresh conversation. Only selected material carries over from the previous exchange.\n{}",previous.conversation.0,previous.position,job.brief.scope);
        let id = db.conversation_id()?;
        member.exchange = ExchangeId {
            conversation: id.clone(),
            position: 1,
        };
        Action::Start(id, job.freeze(db)?)
    } else {
        member.exchange.position = previous
            .position
            .checked_add(1)
            .ok_or("exchange sequence exhausted")?;
        Action::Continue(previous.clone(), assignment.freeze(db)?)
    };
    member.outcome = None;
    state.combined = None;
    db.advance(&checkpoint, state, &[], &[action])
}

#[cfg(target_os = "linux")]
mod drive;
#[cfg(target_os = "linux")]
pub use drive::{coordinate, run_one};
#[cfg(test)]
mod tests;
