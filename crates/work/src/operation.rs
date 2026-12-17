//! Operations can run concurrently within one purpose. Only an individual
//! action has a dispatch state. The whole Work has no ordered phase.
use crate::{Artifact, ProjectId, Work, WorkId};
use serde::{Deserialize, Serialize};

/// An independent request identity. Reuse it to reconcile a lost reply.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OperationId(pub(crate) String);

/// What can safely happen again after an interrupted call.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    /// A read with no side effects.
    Read,
    /// Starting a worker can incur cost even if its answer is lost.
    Launch,
    /// A write requires evidence before retry.
    Write,
}

/// One part of a request. The input identifies the exact bytes for dispatch.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Action {
    /// The effect the caller intends.
    pub effect: Effect,
    /// Content address of the prepared request.
    pub input: Artifact,
}

/// A capability to correlate an observation with a previously committed
/// attempt. Its revision identifies dispatch, independent of sibling progress.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    /// Scope of this dispatch.
    pub project: ProjectId,
    /// The purpose this action serves.
    pub work: WorkId,
    /// Operation in that Work.
    pub operation: OperationId,
    /// Zero-based index in the immutable request.
    pub action: usize,
    /// Monotonic within the action.
    pub number: u32,
    /// Work revision that committed dispatch intent.
    pub revision: i64,
}

/// A newly committed intent. Only a successful claim returns one.
#[derive(Debug, Eq, PartialEq)]
pub struct Dispatch {
    /// Correlation fields to return with observations.
    pub attempt: Attempt,
    /// The effect that may now run.
    pub action: Action,
}

/// Who can settle a question. Authority is recorded with its source,
/// not inferred from the identity of the worker asking.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Authority {
    /// Within the judgement delegated to the interactive session.
    Main,
    /// Requires a ruling from the project owner.
    Owner,
}

/// A suspension of one action. Its attempt identifies the continuation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Question {
    /// What blocks the worker.
    pub text: String,
    /// Alternatives already identified, possibly none.
    pub alternatives: Vec<String>,
    /// Minimum authority required.
    pub required: Authority,
    /// Relevant source material.
    pub source: Artifact,
}

/// An attributed answer to one specific outstanding question.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    /// Event id of the question.
    pub question: String,
    /// Person or session to whom the decision is attributed.
    pub respondent: String,
    /// Authority exercised in the decision.
    pub authority: Authority,
    /// What was decided.
    pub decision: String,
    /// Evidence supporting the attribution.
    pub source: Artifact,
}

/// A single observation made by a backend or a reconciliation step.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Observation {
    /// A worker has suspended this attempt for judgement.
    Question(Question),
    /// An answer from the main session, recorded through the resume path.
    Answer(Answer),
    /// The backend identified the worker, including after a lost reply.
    Started(String),
    /// Evidence confirms that no effect occurred. Silence is insufficient.
    NotStarted(Artifact),
    /// Result bytes arrived. Their verification is a separate judgement.
    Report(Artifact),
    /// Preserve diagnostics and affected resources. Failure alone does
    /// not establish that the effect never happened.
    Failure(Artifact),
    /// Evidence confirms that cancellation has completed.
    Stopped(Artifact),
}

/// One delivery. Its id is stable across redeliveries within the operation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Backend event identifier.
    pub id: String,
    /// The attempt this event answers.
    pub attempt: Attempt,
    /// The reported facts.
    pub observation: Observation,
}

/// What the main session must account for after a restart.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Status {
    /// No effect has been authorized yet.
    Queued,
    /// Authorization committed. The caller could have died before or after launch.
    Uncertain,
    /// A worker has an external identity.
    Running(String),
    /// The question id and minimum authority for answering.
    Waiting(String, Authority),
    /// The worker stopped but its question still needs a disposition.
    StoppedWaiting(String, Authority),
    /// The answer event id, for the continuation to consume.
    Answered(String),
    /// A report awaits validation.
    Reported(Artifact),
    /// An error needs examination before another effect.
    Failed(Artifact),
    /// External evidence ruled out a previous effect.
    Absent,
    /// No dispatch is pending for this action after cancellation.
    Stopped,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Pending {
    action: Action,
    attempts: Vec<Attempt>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Receipt {
    event: Event,
    outcome: Status,
}

/// One independently resumable request, including every earlier receipt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Operation {
    id: OperationId,
    scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reserved_at: Option<i64>,
    pending: Vec<Pending>,
    receipts: Vec<Receipt>,
    cancelled: bool,
}

impl Operation {
    /// The unique request.
    pub fn id(&self) -> &OperationId {
        &self.id
    }

    /// Journal revision at reservation. Earlier schemas without this field return zero.
    pub fn reserved_at(&self) -> i64 {
        self.reserved_at.unwrap_or(0)
    }

    /// The scope given at reservation.
    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// All actions, including those still uncertain after cancellation.
    pub fn actions(&self) -> impl Iterator<Item = (&Action, Option<&Attempt>, &Status)> {
        self.pending
            .iter()
            .map(|p| (&p.action, p.attempts.last(), self.status(p)))
    }

    /// All accepted observations in acceptance order.
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.receipts.iter().map(|r| &r.event)
    }

    /// Unanswered questions, including those from cancelled workers.
    pub fn questions(&self) -> impl Iterator<Item = (&Event, &Question)> {
        self.events().filter_map(|event| {
            let Observation::Question(question) = &event.observation else {
                return None;
            };
            (!self.events().any(
                |e| matches!(&e.observation, Observation::Answer(a) if a.question == event.id),
            ))
            .then_some((event, question))
        })
    }

    /// Whether this operation forbids new dispatch.
    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    // A queued flag must never be able to override a recorded attempt.
    // Derive the status from the latest receipt for that exact ticket.
    fn status(&self, p: &Pending) -> &Status {
        let status = match p.attempts.last() {
            None => &Status::Queued,
            Some(last) => self
                .receipts
                .iter()
                .rev()
                .find(|r| &r.event.attempt == last)
                .map_or(&Status::Uncertain, |r| &r.outcome),
        };
        if self.cancelled && matches!(status, Status::Queued | Status::Absent) {
            &Status::Stopped
        } else {
            status
        }
    }

    fn outcome(&self, effect: Effect, status: &Status, event: &Event) -> Result<Status, String> {
        let outcome = match (status, &event.observation) {
            (Status::Uncertain, Observation::Started(id))
                if effect == Effect::Launch && !id.trim().is_empty() =>
            {
                Status::Running(id.clone())
            }
            (
                Status::Uncertain | Status::Running(_) | Status::Answered(_),
                Observation::Question(question),
            ) if !question.text.trim().is_empty() => {
                Status::Waiting(event.id.clone(), question.required)
            }
            (
                Status::Waiting(id, required) | Status::StoppedWaiting(id, required),
                Observation::Answer(answer),
            ) if *id == answer.question
                && (*required == Authority::Main || answer.authority == Authority::Owner)
                && !answer.respondent.trim().is_empty()
                && !answer.decision.trim().is_empty() =>
            {
                if matches!(status, Status::StoppedWaiting(..)) {
                    Status::Stopped
                } else {
                    Status::Answered(event.id.clone())
                }
            }
            (Status::Waiting(id, required), Observation::Stopped(_)) if self.cancelled => {
                Status::StoppedWaiting(id.clone(), *required)
            }
            (Status::Uncertain, Observation::NotStarted(_)) => Status::Absent,
            (
                Status::Uncertain | Status::Running(_) | Status::Answered(_),
                Observation::Report(result),
            ) => Status::Reported(result.clone()),
            (
                Status::Uncertain | Status::Running(_) | Status::Answered(_),
                Observation::Failure(details),
            ) => Status::Failed(details.clone()),
            (
                Status::Uncertain | Status::Running(_) | Status::Failed(_) | Status::Answered(_),
                Observation::Stopped(_),
            ) if self.cancelled => Status::Stopped,
            _ => return Err("observation conflicts with action state".into()),
        };
        Ok(outcome)
    }

    fn observe(&mut self, event: Event) -> Result<Status, String> {
        let p = self
            .pending
            .get(event.attempt.action)
            .ok_or("unknown action")?;
        if p.attempts.last() != Some(&event.attempt) {
            return Err("foreign or stale attempt".into());
        }
        let outcome = self.outcome(p.action.effect, self.status(p), &event)?;
        self.receipts.push(Receipt {
            event,
            outcome: outcome.clone(),
        });
        Ok(outcome)
    }
}

impl Work {
    /// Every operation, including cancelled ones.
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// Recheck correlations before trusting a decoded operation. A false
    /// absence receipt could otherwise authorize a second external effect.
    pub(crate) fn validate_operations(&self) -> Result<(), String> {
        use std::collections::{BTreeMap, BTreeSet};
        let mut operations = BTreeSet::new();
        let mut revisions = BTreeSet::new();
        for op in &self.operations {
            if !operations.insert(&op.id.0) || op.pending.is_empty() || op.scope.trim().is_empty() {
                return Err("invalid operation identity or scope".into());
            }
            if op.reserved_at() < 0 || op.reserved_at() > self.revision {
                return Err("invalid reservation revision".into());
            }
            let mut states = BTreeMap::new();
            for (index, p) in op.pending.iter().enumerate() {
                let mut last_revision = op.reserved_at();
                for (i, t) in p.attempts.iter().enumerate() {
                    if t.project != self.project
                        || t.work != self.id
                        || t.operation != op.id
                        || t.action != index
                        || t.number as usize != i + 1
                        || t.revision <= last_revision
                        || t.revision > self.revision
                        || !revisions.insert(t.revision)
                    {
                        return Err("invalid stored attempt".into());
                    }
                    last_revision = t.revision;
                    states.insert(t.revision, (t, p.action.effect, Status::Uncertain));
                }
            }
            let mut seen = BTreeSet::new();
            for receipt in &op.receipts {
                let event = &receipt.event;
                let (ticket, effect, status) = states
                    .get_mut(&event.attempt.revision)
                    .ok_or("receipt without an attempt")?;
                if **ticket != event.attempt
                    || event.id.trim().is_empty()
                    || !seen.insert(&event.id)
                    || op.outcome(*effect, status, event)? != receipt.outcome
                {
                    return Err("invalid stored event receipt".into());
                }
                *status = receipt.outcome.clone();
            }
            for p in &op.pending {
                for earlier in p.attempts.iter().rev().skip(1) {
                    let status = &states[&earlier.revision].2;
                    if *status != Status::Absent
                        && !(p.action.effect == Effect::Read
                            && matches!(status, Status::Uncertain | Status::Failed(_)))
                    {
                        return Err("unreconciled effect was retried".into());
                    }
                }
            }
        }
        Ok(())
    }

    fn operation_mut(&mut self, id: &OperationId) -> Result<&mut Operation, String> {
        self.operations
            .iter_mut()
            .find(|op| &op.id == id)
            .ok_or_else(|| "unknown operation".into())
    }

    pub(crate) fn reserve(
        &self,
        id: OperationId,
        scope: String,
        actions: Vec<Action>,
    ) -> Result<Self, String> {
        if scope.trim().is_empty() || actions.is_empty() {
            return Err("an operation needs a scope and actions".into());
        }
        let mut next = self.clone();
        if let Some(op) = self.operations.iter().find(|op| op.id == id) {
            if op.scope == scope && op.pending.iter().map(|p| &p.action).eq(&actions) {
                return Ok(next);
            }
            return Err("different request for an existing operation".into());
        }
        let pending = actions
            .into_iter()
            .map(|action| Pending {
                action,
                attempts: Vec::new(),
            })
            .collect();
        next.operations.push(Operation {
            id,
            scope,
            reserved_at: Some(self.revision.checked_add(1).ok_or("revision exhausted")?),
            pending,
            receipts: Vec::new(),
            cancelled: false,
        });
        Ok(next)
    }

    pub(crate) fn claim(&self, id: &OperationId, index: usize) -> Result<(Self, Dispatch), String> {
        let mut next = self.clone();
        let op = next.operation_mut(id)?;
        if op.cancelled {
            return Err("operation cancelled".into());
        }
        let p = op.pending.get(index).ok_or("unknown action")?;
        if self.records().any(|(at, r)| {
            at > op.reserved_at()
                && matches!(r, crate::Record::Change { input, .. } if *input == p.action.input)
        }) {
            return Err("request changed after reservation".into());
        }
        match op.status(p) {
            Status::Queued | Status::Absent => (),
            Status::Uncertain | Status::Failed(_) if p.action.effect == Effect::Read => (),
            _ => return Err("reconcile the existing attempt before retry".into()),
        }
        let number = p
            .attempts
            .last()
            .map_or(0, |t| t.number)
            .checked_add(1)
            .ok_or("attempts exhausted")?;
        let attempt = Attempt {
            project: self.project.clone(),
            work: self.id.clone(),
            operation: id.clone(),
            action: index,
            number,
            revision: self.revision.checked_add(1).ok_or("revision exhausted")?,
        };
        let action = p.action.clone();
        op.pending[index].attempts.push(attempt.clone());
        Ok((next, Dispatch { attempt, action }))
    }

    pub(crate) fn observe(&self, event: Event) -> Result<(Self, Status), String> {
        if event.id.trim().is_empty() {
            return Err("missing event identity".into());
        }
        let mut next = self.clone();
        let op = next.operation_mut(&event.attempt.operation)?;
        if let Some(receipt) = op.receipts.iter().find(|r| r.event.id == event.id) {
            if receipt.event != event {
                return Err("conflicting delivery for an existing event".into());
            }
            let prior = receipt.outcome.clone();
            return Ok((next, prior));
        }
        let outcome = op.observe(event)?;
        Ok((next, outcome))
    }

    pub(crate) fn cancel(&self, id: &OperationId) -> Result<Self, String> {
        let mut next = self.clone();
        let op = next.operation_mut(id)?;
        op.cancelled = true;
        Ok(next)
    }
}
