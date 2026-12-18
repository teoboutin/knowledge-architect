//! One parent read per required assessment or main ruling. Every actual
//! worker (even a repair) has a separate, recoverable launch operation.
use super::{report, Access, ReviewScope, Step, Subject};
use crate::{Assignment, Execution, Material, MaterialUse};
use knowledge_architect_work::{
    Action, Artifact, Authority, Effect, Event, Observation, Operation, Question, Record, Status,
    Store, Verification, Work,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) const PASS: &str = "verification/pass/v1";

/// A frozen pass. Re-derive requirements before accepting any progress.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pass {
    /// Parameters needed to re-read the sources and select a client.
    pub parameters: String,
    scope: ReviewScope,
    steps: Vec<Step>,
}

/// What the command can establish. Even a complete pass requires judgement
/// about its findings, the actual coverage and subsequent edits.
pub struct ReviewResult {
    /// Journal through the last observation.
    pub work: Work,
    /// Every required report was checked and every barrier answered.
    pub complete: bool,
    /// Slot and recovery diagnostics.
    pub warnings: Vec<String>,
}

fn encode(v: &impl Serialize) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}

fn parent(work: &Work) -> Result<&Operation, String> {
    work.operations()
        .iter()
        .find(|op| op.scope() == PASS && !op.cancelled())
        .ok_or_else(|| "no current verification pass".into())
}

fn input(work: &Work) -> Result<&Artifact, String> {
    Ok(&parent(work)?
        .actions()
        .next()
        .ok_or("missing verification actions")?
        .0
        .input)
}

impl Pass {
    pub(crate) fn scope(&self) -> &ReviewScope {
        &self.scope
    }
    pub(crate) fn steps(&self) -> impl Iterator<Item = (&str, bool)> {
        self.steps
            .iter()
            .map(|s| (s.id.as_str(), s.access.is_some()))
    }
    /// Identify the kind of operation without opening its artifacts.
    pub fn applies(work: &Work) -> bool {
        work.operations().iter().any(|op| op.scope() == PASS)
    }

    /// Commit the complete assignment graph before dispatch.
    ///
    /// # Errors
    ///
    /// The scope is incomplete or this Work already has a pass.
    pub fn begin(
        store: &Store,
        work: &Work,
        parameters: String,
        scope: ReviewScope,
    ) -> Result<Work, String> {
        if !work.operations().is_empty() {
            return Err("verification requires new Work".into());
        }
        let steps = scope.plan()?;
        let n = steps.len();
        let input = store.put(&encode(&Self {
            parameters,
            scope,
            steps,
        })?)?;
        store.reserve(
            work,
            store.operation_id()?,
            PASS.into(),
            vec![
                Action {
                    effect: Effect::Read,
                    input
                };
                n
            ],
        )
    }

    /// Recover the parameters and obligations recorded before launch.
    ///
    /// # Errors
    ///
    /// The pass is missing, cancelled, corrupted or no longer reproducible.
    pub fn load(store: &Store, work: &Work) -> Result<Self, String> {
        let digest = input(work)?;
        let pass: Self = serde_json::from_slice(&store.read(digest)?).map_err(|e| e.to_string())?;
        let op = parent(work)?;
        if pass.steps != pass.scope.plan()?
            || op.actions().count() != pass.steps.len()
            || op
                .actions()
                .any(|(a, _, _)| a.effect != Effect::Read || &a.input != digest)
        {
            return Err("required assignments changed, start a new pass".into());
        }
        Ok(pass)
    }

    /// Invalidate prior checks without deleting their results or concerns.
    ///
    /// # Errors
    ///
    /// Missing scope or concurrent journal change.
    pub fn invalidate(store: &Store, work: &Work, reason: &str) -> Result<(), String> {
        let original = input(work)?;
        if !work
            .records()
            .any(|(_, r)| matches!(r,Record::Change{input,..} if input==original))
        {
            store.record(
                work,
                Record::Change {
                    input: original.clone(),
                    reason: reason.into(),
                    source: store.put(reason.as_bytes())?,
                },
            )?;
        }
        Ok(())
    }

    /// Re-establish the original facts before resuming and again before
    /// publishing. A later return to an old tree cannot revive invalid checks.
    ///
    /// # Errors
    ///
    /// Stale, foreign or unavailable scope.
    pub fn recheck(&self, store: &Store, work: &Work, current: &ReviewScope) -> Result<(), String> {
        let saved = input(work)?;
        if &Artifact::of(&encode(self)?) != saved {
            return Err("foreign verification pass".into());
        }
        if work
            .records()
            .any(|(_, r)| matches!(r,Record::Change{input,..} if input==saved))
        {
            return Err("verification scope superseded, repeat the pass".into());
        }
        if current != &self.scope {
            let reason = "verification scope changed, repeat the pass against the new inputs";
            Self::invalidate(store, work, reason)?;
            return Err(reason.into());
        }
        Ok(())
    }

    /// Continue until a judgement, blockage or the end of the pass.
    ///
    /// # Errors
    ///
    /// Stale evidence, failed dispatch, invalid response or interrupted journal update.
    pub fn advance(
        &self,
        execution: &mut Execution<'_>,
        work: Work,
        transient: &[(String, String)],
        mut current: impl FnMut() -> Result<ReviewScope, String>,
    ) -> Result<ReviewResult, String> {
        let store = execution.store;
        let check = |work: &Work, result: Result<ReviewScope, String>| match result {
            Ok(now) => self.recheck(store, work, &now),
            Err(e) => {
                Self::invalidate(store, work, &e)?;
                Err(e)
            }
        };
        check(&work, current())?;
        let (shared, private) = match &self.scope.subject {
            Subject::Review {
                sessions,
                local_instructions,
                ..
            } => (sessions.as_slice(), local_instructions.as_slice()),
            Subject::Audit { local, .. } => (local.as_slice(), &[][..]),
            Subject::Application { .. } => (&[][..], &[][..]),
        };
        if !transient
            .iter()
            .map(|(name, data)| (name.clone(), Artifact::of(data.as_bytes())))
            .eq(shared.iter().chain(private).cloned())
        {
            return Err("missing or changed transcript evidence or local instructions".into());
        }
        let mut result = ReviewResult {
            work,
            warnings: vec![],
            complete: false,
        };
        let mut reports = BTreeMap::new();
        for (index, step) in self.steps.iter().enumerate() {
            let op = parent(&result.work)?;
            let status = op
                .actions()
                .nth(index)
                .ok_or("missing assessment")?
                .2
                .clone();
            let key = format!("{} {}", input(&result.work)?.digest(), step.id);
            let artifact = match status {
                Status::Reported(a) => a,
                Status::Waiting(..) | Status::StoppedWaiting(..) => return Ok(result),
                _ => {
                    let observation = if step.access.is_none() {
                        let assessment = result.work.assessment()?;
                        let open = assessment.obligations.iter().any(|o| o.open());
                        if matches!(status, Status::Answered(_)) {
                            if open {
                                return Err("dispositions still outstanding".into());
                            }
                            let source = op
                                .events()
                                .find_map(|e| match &e.observation {
                                    Observation::Answer(a) if e.attempt.action == index => {
                                        Some(a.source.clone())
                                    }
                                    _ => None,
                                })
                                .ok_or("missing ruling")?;
                            Observation::Report(source)
                        } else {
                            let evidence = step
                                .requires
                                .iter()
                                .map(|name| (name, &reports[name]))
                                .collect::<Vec<_>>();
                            Observation::Question(Question {
                                text: step.brief.clone(),
                                alternatives: vec![],
                                required: Authority::Main,
                                source: store.put(&encode(&evidence)?)?,
                            })
                        }
                    } else {
                        let (assignment, extra) =
                            self.brief(step, &key, &reports, &result.work, transient)?;
                        let Some(observation) = collect(
                            execution,
                            &mut result,
                            (index, step),
                            &key,
                            assignment,
                            extra,
                            |work| check(work, current()),
                        )?
                        else {
                            return Ok(result);
                        };
                        observation
                    };
                    check(&result.work, current())?;
                    let op = parent(&result.work)?;
                    let (claimed, attempt) =
                        if matches!(status, Status::Answered(_) | Status::Uncertain) {
                            (
                                result.work.clone(),
                                op.actions()
                                    .nth(index)
                                    .and_then(|(_, t, _)| t.cloned())
                                    .ok_or("missing read attempt")?,
                            )
                        } else {
                            let (claimed, dispatch) = store.claim(&result.work, op.id(), index)?;
                            (claimed, dispatch.attempt)
                        };
                    let event = Event {
                        id: format!("verification-{}-{}", step.id, claimed.revision()),
                        attempt,
                        observation,
                    };
                    let (updated, status) = store.observe(&claimed, event)?;
                    result.work = updated;
                    let Status::Reported(a) = status else {
                        return Ok(result);
                    };
                    a
                }
            };
            if step.access.is_none() {
                continue;
            }
            let raw = String::from_utf8(store.read(&artifact)?).map_err(|e| e.to_string())?;
            let checked = report::check(step, &key, &raw)?;
            if !checked.gaps.is_empty() {
                return Err("unresolved verification gaps".into());
            }
            let attempt = parent(&result.work)?
                .actions()
                .nth(index)
                .and_then(|(_, t, _)| t.cloned())
                .ok_or("missing assessment attempt")?;
            if !result
                .work
                .assessment()?
                .evidence
                .iter()
                .any(|e| e.verification.attempt == attempt && e.invalidated_by.is_none())
            {
                result.work = store.record(
                    &result.work,
                    Record::Verify(Verification {
                        attempt,
                        report: artifact.clone(),
                        source: artifact,
                        coverage: key,
                        dependencies: vec![],
                        findings: checked.findings,
                    }),
                )?;
            }
            reports.insert(step.id.clone(), raw);
        }
        check(&result.work, current())?;
        result.complete = result
            .work
            .assessment()?
            .obligations
            .iter()
            .all(|o| !o.open());
        Ok(result)
    }

    fn brief(
        &self,
        step: &Step,
        key: &str,
        reports: &BTreeMap<String, String>,
        work: &Work,
        transient: &[(String, String)],
    ) -> Result<(Assignment, Vec<Material>), String> {
        let history = if step.access == Some(Access::Transcript) {
            Some(transcript_history(step, work)?)
        } else {
            None
        };
        let (materials, extra) =
            select_evidence(&self.scope, step, key, reports, history, transient)?;
        let investigate = match step.access {
            Some(Access::Cold | Access::Specification) => "Respect the independent reading boundary above throughout the investigation.",
            _ => "Choose proportionate history lookups and targeted experiments. Check for missed dependencies outside the selection.",
        };
        let instructions = format!(
            "{}\n\nRead the standards and relevant files at the frozen head. {investigate}\n\n\
             The implementer handles routine verification. Reproduce relevant claims and give locations. \
             Keep experiments in the disposable checkout. Never repair the change under review.\n\n\
             Report each concern separately. Put unverified requirements under Gaps and other limitations under Outside. Omit private details.",
            step.brief
        );
        Ok((
            Assignment {
                name: step.id.clone(),
                commit: self.scope.snapshot.head.clone(),
                materials,
                instructions,
                contract: report::CONTRACT.into(),
            },
            extra,
        ))
    }
}

/// Freeze each transcript step separately. A ruling made during repair
/// must not change its earlier launch input.
fn transcript_history(step: &Step, work: &Work) -> Result<String, String> {
    let first = worker_scope(step, 0);
    let cutoff = work
        .operations()
        .iter()
        .find(|op| op.scope() == first)
        .map(Operation::reserved_at);
    // A retry can leave findings in the journal that no final report
    // mentions. Bind their ids to the exact originating record, even for
    // equal records. Preserve artifact references without reading private
    // sources.
    let assessment = work.assessment()?;
    let mut concerns = assessment.obligations.iter().peekable();
    let mut history = Vec::new();
    for (revision, record) in work
        .records()
        .take_while(|(rev, _)| cutoff.is_none_or(|end| *rev < end))
    {
        let mut raised = Vec::new();
        while let Some(item) = concerns.next_if(|o| std::ptr::eq(o.source, record)) {
            raised.push(&item.id);
        }
        history.push(serde_json::json!({
            "revision": revision,
            "record": record,
            "raised": raised,
        }));
    }
    serde_json::to_string(&history).map_err(|e| e.to_string())
}

/// Required durable materials in reading order, then further sources.
pub(crate) type Selected = (Vec<(String, String)>, Vec<Material>);

/// Select what one worker receives from the subject, then its access,
/// then the agent-text step id. Pure: the frozen scope, the step's declared
/// prerequisite reports, the transcript step's frozen history and the
/// recaptured scratch-only sources (sessions, then local instructions or
/// audit materials) decide it. Returns the required durable materials in
/// reading order and the further sources. Emits only available items.
/// Main judgements launch no worker and receive nothing here.
///
/// # Errors
///
/// A review without a range, or a missing prerequisite report.
pub(crate) fn select_evidence(
    scope: &ReviewScope,
    step: &Step,
    key: &str,
    reports: &BTreeMap<String, String>,
    history: Option<String>,
    transient: &[(String, String)],
) -> Result<Selected, String> {
    let durable = |items: &[(String, String)], handling| {
        items
            .iter()
            .map(|(label, content)| Material {
                label: label.clone(),
                content: content.clone(),
                handling,
                scratch_only: false,
            })
            .collect::<Vec<_>>()
    };
    let private = |items: &[(String, String)], handling| {
        items
            .iter()
            .map(|(label, content)| Material {
                label: label.clone(),
                content: content.clone(),
                handling,
                scratch_only: true,
            })
            .collect::<Vec<_>>()
    };
    let mut materials = vec![(
        "scope".into(),
        format!(
            "Assignment key: {key}\nTask: {}\nHead: {}{}\nStandards: {:?}\nSubjects:\n{}",
            scope.task,
            scope.snapshot.head,
            scope
                .snapshot
                .range
                .as_ref()
                .map(|r| format!("\nBase: {}", r.base))
                .unwrap_or_default(),
            scope.standards,
            step.subjects.join("\n")
        ),
    )];
    let mut extra = Vec::new();
    match &scope.subject {
        Subject::Review {
            grounding,
            specifications,
            sessions,
            ..
        } => {
            let range = scope
                .snapshot
                .range
                .as_ref()
                .ok_or("missing review range")?;
            let (shared, local) = transient.split_at(sessions.len().min(transient.len()));
            let change = [
                ("commit messages".to_string(), range.messages.clone()),
                ("patch".to_string(), range.diff.clone()),
            ];
            use MaterialUse::{Optional, Required};
            match step.access {
                Some(Access::Cold) | None => {}
                Some(Access::Specification) => materials.extend(specifications.clone()),
                Some(Access::Change) => {
                    materials.extend(change);
                    if step.id == "agent-text" {
                        extra.extend(private(local, Required));
                    }
                    extra.extend(durable(specifications, Optional));
                    extra.extend(durable(grounding, Optional));
                    extra.extend(private(shared, Optional));
                }
                Some(Access::Grounding) => {
                    materials.extend(change);
                    materials.extend(specifications.clone());
                    materials.extend(grounding.clone());
                    extra.extend(private(shared, Optional));
                }
                Some(Access::Transcript) => {
                    materials.extend(change);
                    materials.push((
                        "independent findings and dispositions".into(),
                        history.ok_or("missing transcript history")?,
                    ));
                    extra.extend(private(shared, Required));
                    extra.extend(durable(specifications, Optional));
                    extra.extend(durable(grounding, Optional));
                }
            }
        }
        Subject::Application {
            history,
            changed,
            deleted,
            ..
        } => {
            let range = scope
                .snapshot
                .range
                .as_ref()
                .ok_or("missing application range")?;
            materials.push(("commit messages".into(), range.messages.clone()));
            materials.push(("patch".into(), range.diff.clone()));
            materials.push((
                "changed and removed subjects".into(),
                serde_json::to_string(&(changed, deleted)).map_err(|e| e.to_string())?,
            ));
            materials.extend(history.clone());
        }
        Subject::Audit {
            inventory,
            exclusions,
            history,
            ..
        } => {
            let selected = inventory
                .iter()
                .filter(|(k, _)| step.subjects.contains(k))
                .collect::<Vec<_>>();
            materials.push((
                "inventory and exclusions".into(),
                serde_json::to_string(&(selected, exclusions)).map_err(|e| e.to_string())?,
            ));
            materials.extend(history.clone());
            extra.extend(private(transient, MaterialUse::Required));
        }
    }
    for prior in &step.requires {
        materials.push((
            format!("prerequisite {prior}"),
            reports.get(prior).ok_or("missing prior report")?.clone(),
        ));
    }
    Ok((materials, extra))
}

fn worker_scope(step: &Step, round: usize) -> String {
    format!("verification/worker/v1/{}/{round}", step.id)
}

fn collect(
    execution: &mut Execution<'_>,
    result: &mut ReviewResult,
    (index, step): (usize, &Step),
    key: &str,
    mut job: Assignment,
    extra: Vec<Material>,
    mut recheck: impl FnMut(&Work) -> Result<(), String>,
) -> Result<Option<Observation>, String> {
    let store = execution.store;
    let mut directions = 0;
    for round in 0..3 {
        if round > 0 {
            recheck(&result.work)?;
        }
        let scope = worker_scope(step, round);
        let id = match result
            .work
            .operations()
            .iter()
            .find(|op| op.scope() == scope)
        {
            Some(op) => op.id().clone(),
            None => store.operation_id()?,
        };
        let delivery =
            execution.run_with_evidence(&result.work, id.clone(), scope, &job, extra.clone())?;
        result.work = delivery.work;
        // The current launch diagnostic must precede routine allocation warnings
        // from earlier reviews in the bounded CLI and MCP response.
        result.warnings.splice(..0, delivery.warnings);
        let Some(raw) = delivery.report else {
            let op = result
                .work
                .operations()
                .iter()
                .find(|op| op.id() == &id)
                .ok_or("lost worker operation")?;
            if let Some(answer) = op.events().find_map(|e| match &e.observation {
                Observation::Answer(a) => Some(a),
                _ => None,
            }) {
                let source = op
                    .events()
                    .find_map(|e| match &e.observation {
                        Observation::Question(q) if e.id == answer.question => Some(&q.source),
                        _ => None,
                    })
                    .ok_or("missing worker question")?;
                job.materials.push((
                    "earlier response".into(),
                    String::from_utf8(store.read(source)?).map_err(|e| e.to_string())?,
                ));
                job.materials
                    .push(("main ruling".into(), answer.decision.clone()));
                continue;
            }
            if op.questions().next().is_some() {
                return Ok(None);
            }
            return Err(format!("{} did not deliver a report. Inspect worker receipts, launch status and leases before retrying. {:?}",step.id,result.warnings));
        };
        let problem = match report::check(step, key, &raw) {
            Ok(checked) if checked.gaps.is_empty() => {
                return Ok(Some(Observation::Report(store.put(raw.as_bytes())?)))
            }
            Ok(checked) => {
                let source = store.put(raw.as_bytes())?;
                for reason in checked.findings {
                    let record = Record::Raise {
                        reason,
                        source: source.clone(),
                    };
                    if !result.work.records().any(|(_, r)| r == &record) {
                        result.work = store.record(&result.work, record)?;
                    }
                }
                format!("Missing coverage: {}", checked.gaps.join("; "))
            }
            Err(e) if round == 0 => {
                job.materials.push(("rejected report".into(), raw));
                job.materials.push(("format problem".into(), e));
                continue;
            }
            Err(e) => e,
        };
        let source = store.put(raw.as_bytes())?;
        // Two workers can return identical bytes. Each question consumes
        // only its own ruling, in the order raised for this assessment.
        let op = parent(&result.work)?;
        let answered = op
            .events()
            .filter(|e| e.attempt.action == index)
            .filter_map(|e| match &e.observation {
                Observation::Answer(a) => Some(a),
                _ => None,
            })
            .nth(directions);
        if let Some(a) = answered {
            if !op.events().any(|e|matches!(&e.observation,Observation::Question(q) if e.id==a.question && q.source==source)){
                return Err("answer refers to a different report".into());
            }
            directions += 1;
            job.materials.push(("prior assessment".into(), raw));
            job.materials.push(("direction".into(), a.decision.clone()));
            if round >= 2 {
                return Err(
                    "repeated incomplete report, investigate before starting another pass".into(),
                );
            }
            continue;
        }
        return Ok(Some(Observation::Question(Question{
            text:format!("{problem}. Investigate the original report, record every concern and give direction for a new independent attempt. A ruling alone cannot supply coverage."),
            alternatives:vec![],required:Authority::Main,source,
        })));
    }
    Err("repeated incomplete responses, investigate before starting another pass".into())
}
