//! A single paid invocation. Identical operation ids reconcile the prior run.
//! No backend call takes place inside a Work transaction.
use knowledge_architect_agents::{
    Backend, Event as Fact, WorkerRequest, WorkerResponse, WorkerSession,
};
use knowledge_architect_work::{
    Action, Artifact, Attempt, Authority, Effect, Event, Observation, OperationId, Question,
    Status, Store, Work,
};
use knowledge_architect_worktree_pool::{lease, parse_agent, release_take, Taken};
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path, sync::atomic::AtomicBool, time::Duration};

/// Complete, reproducible inputs before allocation of a checkout.
#[derive(Serialize)]
pub struct Assignment {
    /// Unique name in the pool take.
    pub name: String,
    /// Full commit of the reference checkout.
    pub commit: String,
    /// Instructions selected for this worker.
    pub instructions: String,
    /// Grammar and required coverage.
    pub contract: String,
    /// Full evidence in reading order. Labels never become path components.
    pub materials: Vec<(String, String)>,
}

/// External dependencies for a series of independent assignments.
pub struct Execution<'a> {
    /// Project checkout used for pool operations.
    pub root: &'a Path,
    /// Clone-local journal.
    pub store: &'a Store,
    /// Selected execution provider.
    pub backend: &'a mut dyn Backend,
    /// Stop request shared with the caller.
    pub cancel: &'a AtomicBool,
}

/// A durable outcome. A report here is still unchecked.
pub struct Run {
    /// Journal after the invocation.
    pub work: Work,
    /// No report while suspended, failed or awaiting reconciliation.
    pub report: Option<String>,
    /// Allocation and release diagnostics.
    pub warnings: Vec<String>,
}

/// A child operation retains the whole delivery, including unsuccessful
/// events. Check its correlation and replay the original delivery rules.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Delivery {
    attempt: Attempt,
    events: Vec<Fact>,
}

impl Delivery {
    fn report(self, attempt: &Attempt) -> Result<String, String> {
        if &self.attempt != attempt {
            return Err("worker report belongs to a different attempt".into());
        }
        let key = serde_json::to_string(attempt).map_err(|e| e.to_string())?;
        let mut session = WorkerSession::new(key.clone());
        for event in self.events {
            session.observe(&key, event)?;
        }
        match session.response() {
            Some(WorkerResponse::Report(text)) => Ok(text.clone()),
            _ => Err("invalid worker report delivery".into()),
        }
    }
}

impl Execution<'_> {
    /// Dispatch one assignment or recover its previous result.
    ///
    /// # Errors
    ///
    /// Conflicting input, unavailable slot, lost journal update or backend error.
    /// Inspect the operation before deciding whether a new launch is safe.
    pub fn run(
        &mut self,
        work: &Work,
        id: OperationId,
        scope: String,
        job: &Assignment,
    ) -> Result<Run, String> {
        let input = self
            .store
            .put(&serde_json::to_vec(job).map_err(|e| e.to_string())?)?;
        let work = self.store.reserve(
            work,
            id.clone(),
            scope,
            vec![Action {
                effect: Effect::Launch,
                input: input.clone(),
            }],
        )?;
        let op = work
            .operations()
            .iter()
            .find(|op| op.id() == &id)
            .ok_or("missing launch")?;
        let (_, ticket, status) = op.actions().next().ok_or("missing action")?;
        if op.cancelled() || !matches!(status, Status::Queued | Status::Absent) {
            let report = match status {
                Status::Reported(a) if !op.cancelled() => {
                    let delivery: Delivery =
                        serde_json::from_slice(&self.store.read(a)?).map_err(|e| e.to_string())?;
                    Some(delivery.report(ticket.ok_or("missing launch attempt")?)?)
                }
                _ => None,
            };
            return Ok(Run {
                work,
                report,
                warnings: vec![],
            });
        }
        // A crash between allocation and Started must still leave a searchable
        // correlation in the pool listing.
        let key = serde_json::to_value(&id).map_err(|e| e.to_string())?;
        let key = key.as_str().ok_or("missing operation key")?;
        let outcome = lease(
            self.root,
            vec![parse_agent(&format!("worker-{key}"))?],
            Some(job.commit.clone()),
        );
        let mut warnings = outcome.warnings;
        let taken = outcome.result.map_err(|e| format!("{e} {warnings:?}"))?;
        let mut safe = true;
        let result = self.invoke(&work, &id, job, &input, &taken, &mut safe);
        let location = format!(
            "take {} slot {} scratch {}",
            taken.take,
            taken.slots[0].slot,
            taken.slots[0].scratch.display()
        );
        if safe {
            if let Err(e) = release_take(self.root, &taken.take, &[]) {
                warnings.push(format!("inspect {location} after release error: {e}"));
            }
        } else {
            warnings.push(format!("retained {location} pending reconciliation"));
        }
        let (work, report) = result.map_err(|e| format!("{e} ({location}) {warnings:?}"))?;
        Ok(Run {
            work,
            report,
            warnings,
        })
    }

    fn invoke(
        &mut self,
        work: &Work,
        id: &OperationId,
        job: &Assignment,
        input: &Artifact,
        taken: &Taken,
        safe: &mut bool,
    ) -> Result<(Work, Option<String>), String> {
        let slot = &taken.slots[0];
        if job.commit != taken.commit || job.materials.is_empty() {
            return Err("missing materials or unpinned checkout".into());
        }
        let mut scope = format!(
            "Read each numbered file in full in this directory. The reference checkout is {}. Use it only for requested supplements.",
            slot.path.display()
        );
        for (i, (label, text)) in job.materials.iter().enumerate() {
            let name = format!("material-{}.md", i + 1);
            let mut file =
                std::fs::File::create_new(slot.scratch.join(&name)).map_err(|e| e.to_string())?;
            file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
            scope.push_str(&format!("\n{name}: {label:?}"));
        }
        let (mut current, dispatch) = self.store.claim(work, id, 0)?;
        let ticket = dispatch.attempt;
        let key = serde_json::to_string(&ticket).map_err(|e| e.to_string())?;
        let request = WorkerRequest {
            attempt: key.clone(),
            role: job.name.clone(),
            instructions: job.instructions.clone(),
            contract: job.contract.clone(),
            revision: input.digest().into(),
            scope,
            directory: slot.scratch.clone(),
            timeout: Duration::from_secs(900),
        };
        let mut session = WorkerSession::new(key.clone());
        *safe = false;
        self.backend.run(&request, self.cancel, &mut |event| {
            if let Fact::Started(identity) = &event {
                let identity = format!("take={} slot={} {identity}", taken.take, slot.slot);
                current = observe(
                    self.store,
                    &current,
                    &ticket,
                    "started",
                    Observation::Started(identity),
                )?;
            }
            session.observe(&key, event)
        })?;
        let delivery = Delivery {
            attempt: ticket.clone(),
            events: session.events().to_vec(),
        };
        let source = self
            .store
            .put(&serde_json::to_vec(&delivery).map_err(|e| e.to_string())?)?;
        let (observation, report) = match session.response() {
            Some(WorkerResponse::Report(text)) => {
                *safe = true;
                (Observation::Report(source), Some(text.clone()))
            }
            Some(response) => {
                let (text, alternatives) = match response {
                    WorkerResponse::Question {
                        question,
                        alternatives,
                        ..
                    } => (question.clone(), alternatives.clone()),
                    _ => (
                        "Incomplete assignment. Review the worker response before continuing."
                            .into(),
                        vec![],
                    ),
                };
                *safe = true;
                (
                    Observation::Question(Question {
                        text,
                        alternatives,
                        source,
                        required: Authority::Main,
                    }),
                    None,
                )
            }
            None => {
                let fact = if matches!(session.events(), [Fact::NotStarted(_)]) {
                    *safe = true;
                    Observation::NotStarted(source)
                } else {
                    Observation::Failure(source)
                };
                (fact, None)
            }
        };
        Ok((
            observe(self.store, &current, &ticket, "result", observation)?,
            report,
        ))
    }
}

fn observe(
    store: &Store,
    work: &Work,
    ticket: &Attempt,
    label: &str,
    observation: Observation,
) -> Result<Work, String> {
    store
        .observe(
            work,
            Event {
                id: format!("{label}-{}", ticket.revision),
                attempt: ticket.clone(),
                observation,
            },
        )
        .map(|(w, _)| w)
}
