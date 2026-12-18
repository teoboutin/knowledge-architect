//! Resume a single grounding activity from journal receipts. A Read action
//! selects a report from separately recorded Launch operations.
use super::{Grounded, SearchState};
use crate::{Assignment, Execution};
use knowledge_architect_methodology::{
    Activity, Condition, GuidanceRequest, Project, Purpose, Role,
};
use knowledge_architect_work::{
    Action, Answer, Artifact, Authority, Effect, Event, Observation, Operation, OperationId,
    Question, Record, Status, Store, Work,
};
use serde::{Deserialize, Serialize};

const REVIEW: &str = "ground/selection/v1";
const PARTS: &str = "ground/partitions/v1";

/// Immutable request material, including the transport-independent selection
/// parameters required to recompute the snapshot after interruption.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    /// Caller-provided serialized arguments.
    pub parameters: String,
    /// Full versioned control files and original evidence.
    snapshot: super::Frozen,
}

/// Progress returned to the calling session after each suspension or completion.
pub struct Progress {
    /// Durable operations and questions.
    pub work: Work,
    /// Only present after all reports and coverage checks.
    pub complete: Option<Grounded>,
    /// Pool diagnostics for every invocation in this call.
    pub warnings: Vec<String>,
}

fn operation<'a>(work: &'a Work, scope: &str) -> Option<&'a Operation> {
    work.operations().iter().find(|op| op.scope() == scope)
}

fn encode<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}

impl Selection {
    /// Recover the initial parameters without inferring identity from checkout or branch.
    ///
    /// # Errors
    ///
    /// Missing selection or damaged input.
    pub fn load(store: &Store, work: &Work) -> Result<Self, String> {
        let (action, _, _) = operation(work, REVIEW)
            .and_then(|op| op.actions().next())
            .ok_or("no grounding request")?;
        serde_json::from_slice(&store.read(&action.input)?).map_err(|e| e.to_string())
    }

    /// Save a proposal before any worker can be launched.
    ///
    /// # Errors
    ///
    /// Stale Work or a conflicting proposal.
    pub fn begin(
        store: &Store,
        work: &Work,
        parameters: String,
        state: &SearchState,
    ) -> Result<Work, String> {
        let input = store.put(&encode(&Self {
            parameters,
            snapshot: state.frozen.clone(),
        })?)?;
        let id = identity(store, work, REVIEW)?;
        store.reserve(
            work,
            id,
            REVIEW.into(),
            vec![Action {
                effect: Effect::Read,
                input,
            }],
        )
    }

    /// The main session's recorded decision about selection, if any.
    pub fn ruling(work: &Work) -> Option<&Answer> {
        let op = operation(work, REVIEW)?;
        answer(op, 0).filter(|a| a.question.starts_with("ruling-"))
    }

    /// Check the original proposal before using a ruling or dispatching.
    ///
    /// # Errors
    ///
    /// Changed request. Invalidate any derived partition evidence first.
    pub fn recheck(&self, store: &Store, work: &Work, state: &SearchState) -> Result<(), String> {
        if encode(&self.snapshot)? != state.bytes()? {
            return invalidate(store, work, state);
        }
        Ok(())
    }
}

fn invalidate<T>(store: &Store, work: &Work, state: &SearchState) -> Result<T, String> {
    supersede(store, work, "grounding inputs changed", &state.bytes()?)?;
    Err("grounding inputs changed. Inspect prior evidence and start a new selection".into())
}

/// Withdraw coverage when required inputs cannot be reconstructed.
/// Keep the diagnostics as evidence without claiming why the read failed.
///
/// # Errors
///
/// The change could not be persisted.
pub fn unavailable(store: &Store, work: &Work, error: &str) -> Result<(), String> {
    supersede(
        store,
        work,
        "could not reestablish grounding inputs",
        error.as_bytes(),
    )
}

fn supersede(store: &Store, work: &Work, reason: &str, bytes: &[u8]) -> Result<(), String> {
    if let Some((action, _, _)) = operation(work, PARTS).and_then(|op| op.actions().next()) {
        if !work
            .records()
            .any(|(_, r)| matches!(r,Record::Change{input,..} if input==&action.input))
        {
            store.record(
                work,
                Record::Change {
                    input: action.input.clone(),
                    reason: reason.into(),
                    source: store.put(bytes)?,
                },
            )?;
        }
    }
    Ok(())
}

fn identity(store: &Store, work: &Work, scope: &str) -> Result<OperationId, String> {
    match operation(work, scope) {
        Some(op) if op.cancelled() => Err(format!("cancelled {scope}")),
        Some(op) => Ok(op.id().clone()),
        None => store.operation_id(),
    }
}

fn answer(op: &Operation, index: usize) -> Option<&Answer> {
    op.events()
        .filter(|e| e.attempt.action == index)
        .filter_map(|e| match &e.observation {
            Observation::Answer(a) => Some(a),
            _ => None,
        })
        .last()
}

/// Inputs assembled from the configured project for this call.
pub struct Grounding<'a> {
    /// Tracked project additions.
    pub project: &'a Project,
    /// Occasion for the judgement.
    pub purpose: Purpose,
    /// Resolved checkout commit.
    pub commit: &'a str,
}

impl Grounding<'_> {
    /// Review the initial proposal or apply the recorded ruling to the recomputed selection.
    /// Always supply the original proposal. Supply a revision only with a ruling.
    ///
    /// # Errors
    ///
    /// Changed inputs, failed invocation, malformed controls or failed publication.
    pub fn advance(
        &self,
        execution: &mut Execution<'_>,
        work: Work,
        original: &SearchState,
        revised: Option<&SearchState>,
        before_publish: impl FnOnce() -> Result<SearchState, String>,
    ) -> Result<Progress, String> {
        let store = execution.store;
        let selection = Selection::load(store, &work)?;
        selection.recheck(store, &work, original)?;
        let mut progress = Progress {
            work,
            complete: None,
            warnings: vec![],
        };
        let Some(ruling) = Selection::ruling(&progress.work) else {
            if revised.is_some() {
                return Err("selection changes require a ruling".into());
            }
            self.collect(execution, &mut progress, original, None)?;
            return Ok(progress);
        };
        let state = revised.unwrap_or(original);
        if state.frozen.evidence != original.frozen.evidence
            || state.frozen.revision != original.frozen.revision
        {
            return Err("a ruling cannot replace the original work or revision".into());
        }
        let decision = ruling.decision.clone();
        let id = identity(store, &progress.work, PARTS)?;
        if let Some((action, _, _)) =
            operation(&progress.work, PARTS).and_then(|op| op.actions().next())
        {
            if progress
                .work
                .records()
                .any(|(_, r)| matches!(r, Record::Change{input,..} if input == &action.input))
            {
                return Err("prior selection invalidated. Start a new search".into());
            }
            if store.read(&action.input)? != state.bytes()? {
                return invalidate(store, &progress.work, state);
            }
        }
        progress.work = state.reserve(store, &progress.work, id.clone())?;
        for index in 0..state.agents.len() {
            if !self.collect(execution, &mut progress, state, Some((index, &decision)))? {
                return Ok(progress);
            }
        }
        let latest = match before_publish() {
            Ok(s) => s,
            Err(error) => {
                unavailable(store, &progress.work, &error)?;
                return Err(error);
            }
        };
        if state.bytes()? != latest.bytes()? {
            return invalidate(store, &progress.work, &latest);
        }
        let (work, complete) = state.publish(store, &progress.work, &id)?;
        progress.work = work;
        progress.complete = Some(complete);
        Ok(progress)
    }

    fn collect(
        &self,
        execution: &mut Execution<'_>,
        progress: &mut Progress,
        state: &SearchState,
        partition: Option<(usize, &str)>,
    ) -> Result<bool, String> {
        let store = execution.store;
        let (scope, index, name, role) = match partition {
            None => (REVIEW, 0, "seed-review", Role::SeedReviewer),
            Some((index, _)) => (PARTS, index, state.agents[index].as_str(), Role::Searcher),
        };
        let op = operation(&progress.work, scope).ok_or("missing selection")?;
        let id = op.id().clone();
        let (_, _, status) = op.actions().nth(index).ok_or("missing assignment")?;
        match status {
            Status::Reported(_) => return Ok(true),
            Status::Waiting(..) => return Ok(false),
            Status::Queued | Status::Uncertain | Status::Answered(_) => (),
            _ => return Err(format!("inspect {scope} action {index} before continuing")),
        }
        let frozen = &state.frozen;
        let mut materials: Vec<_> = frozen
            .evidence
            .iter()
            .map(|(p, s)| (format!("original work {}", p.display()), s.clone()))
            .collect();
        materials.push(("subjects and scope".into(), frozen.work.clone()));
        let contract = if let Some((_, decision)) = partition {
            let (entries, template) = &frozen.partitions[name];
            materials.push(("selection ruling".into(), decision.into()));
            materials.push(("assigned entries".into(), entries.clone()));
            materials.push(("report template".into(), template.clone()));
            "Fill the supplied template exactly. Keep both closing headings. Append ## Demands on its own line. For every graded reference give one line per substantive requirement, including light verdicts, as '- reference | requirement', or '- reference | none' when none apply. Finish with ## End demands on its own line."
        } else {
            materials.push(("seed listing".into(), frozen.titles.clone()));
            "Include exactly the sections ## Seed doubts, ## Omissions and ## Outside findings in that order. Write none in each empty section."
        };
        let mut rejected = 0;
        for round in 0.. {
            let launch = format!("ground/worker/v1/{name}/{round}");
            let request = GuidanceRequest {
                activity: Activity::Ground,
                role,
                purpose: Some(self.purpose),
                revision: frozen.revision.clone(),
                observed: if rejected > 0 {
                    [Condition::ReportRejected].into()
                } else {
                    Default::default()
                },
                topics: Default::default(),
                budget: Default::default(),
            };
            let instructions = request.assemble(self.project)?.document.units.join("\n\n");
            let job = Assignment {
                name: name.into(),
                commit: self.commit.into(),
                instructions,
                contract: contract.into(),
                materials: materials.clone(),
            };
            let child = identity(store, &progress.work, &launch)?;
            let result = execution.run(&progress.work, child, launch.clone(), &job)?;
            progress.work = result.work;
            let retained = format!("{:?}", result.warnings);
            progress.warnings.extend(result.warnings);
            let Some(raw) = result.report else {
                let op = operation(&progress.work, &launch).ok_or("missing worker")?;
                if let Some((_, _, status)) = op.actions().next() {
                    match status {
                        Status::Failed(_) | Status::Uncertain | Status::Running(_) => {
                            return Err(format!(
                                "{launch} has an unresolved launch. Inspect the worker identity, \
                                 evidence and pool before any replacement search. \
                                 Resume cannot repeat this launch. {retained}"
                            ));
                        }
                        Status::Absent => {
                            return Err(format!(
                                "{launch} did not start. Inspect diagnostics, correct the cause and resume."
                            ));
                        }
                        _ => (),
                    }
                }
                let Some(a) = answer(op, 0) else {
                    return Ok(false);
                };
                let question = op
                    .events()
                    .find(|e| e.id == a.question)
                    .ok_or("missing question")?;
                let Observation::Question(q) = &question.observation else {
                    return Err("invalid question".into());
                };
                materials.push(("earlier response".into(), text(store, &q.source)?));
                materials.push(("main session answer".into(), a.decision.clone()));
                continue;
            };
            let report = store.put(raw.as_bytes())?;
            let checked = if partition.is_some() {
                state.check(name, &raw).map(|_| ())
            } else {
                check_review(&raw)
            };
            let label = if checked.is_ok() && partition.is_none() {
                "ruling"
            } else {
                "selection"
            };
            let observation = match checked {
                Ok(()) if partition.is_some() => Observation::Report(report),
                Ok(()) => Observation::Question(Question {
                    text: "Review seed doubts, omissions and outside findings. Justify retaining or revising the selection.".into(),
                    alternatives: vec!["retain".into(), "revise".into()],
                    required: Authority::Main,
                    source: report,
                }),
                Err(errors) => {
                    rejected += 1;
                    materials.push(("rejected report".into(), raw));
                    let diagnostics = errors.join("\n");
                    materials.push(("verification diagnostics".into(), diagnostics.clone()));
                    if rejected >= 3 {
                        return Err(format!("third rejected report for {name}. Search stopped. Inspect the reports before starting a new search. {diagnostics}"));
                    }
                    if rejected == 1 {
                        continue;
                    }
                    // Further paid attempts require an explicit ruling.
                    let op = operation(&progress.work, scope).ok_or("missing assignment")?;
                    let direction = op.events()
                        .filter(|e| e.attempt.action == index)
                        .filter_map(|e| match &e.observation {
                            Observation::Answer(a) => Some(a),
                            _ => None,
                        })
                        .nth(rejected - 2);
                    if let Some(a) = direction {
                        materials.push(("main session repair direction".into(), a.decision.clone()));
                        continue;
                    }
                    Observation::Question(Question {
                        text: format!("Repair failed for {name}. Give direction before retrying. {diagnostics}"),
                        alternatives: vec![],
                        required: Authority::Main,
                        source: report,
                    })
                }
            };
            let done = matches!(observation, Observation::Report(_));
            let (current, ticket) = if let Some((_, Some(ticket), Status::Answered(_))) =
                operation(&progress.work, scope).and_then(|op| op.actions().nth(index))
            {
                (progress.work.clone(), ticket.clone())
            } else {
                let (claimed, dispatch) = store.claim(&progress.work, &id, index)?;
                (claimed, dispatch.attempt)
            };
            progress.work = store
                .observe(
                    &current,
                    Event {
                        id: format!("{label}-{}-{round}", ticket.revision),
                        attempt: ticket,
                        observation,
                    },
                )?
                .0;
            return Ok(done);
        }
        unreachable!()
    }
}

fn text(store: &Store, artifact: &Artifact) -> Result<String, String> {
    String::from_utf8(store.read(artifact)?).map_err(|e| e.to_string())
}

fn check_review(raw: &str) -> Result<(), Vec<String>> {
    let mut sections = raw.split("\n## ");
    for title in ["## Seed doubts", "Omissions", "Outside findings"] {
        if !sections
            .next()
            .and_then(|s| s.split_once('\n'))
            .is_some_and(|(heading, body)| heading.trim() == title && !body.trim().is_empty())
        {
            return Err(vec![format!(
                "missing or empty seed review section {title}"
            )]);
        }
    }
    if sections.next().is_some() {
        return Err(vec!["unexpected seed review section".into()]);
    }
    Ok(())
}
