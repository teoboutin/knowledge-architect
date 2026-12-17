//! Run the working checker. Only its observed output can supply evidence.
//! Reading an immutable result into Work can safely resume after a lost reply.
use super::{find, json, render, view, Manifest, Page};
use crate::check::commands::{self, CheckMode};
use crate::cli::workflow;
use crate::extension::Extension;
use knowledge_architect_orchestration::review::snapshot;
use knowledge_architect_work::{
    Action, Artifact, Effect, Event, Observation, Record, Status, Store, Verification, Work, WorkId,
};
use std::path::Path;

/// Check the clean committed checkout and retain the result in existing Work.
#[derive(clap::Args, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyArgs {
    /// Work id printed by orient.
    pub id: String,
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
}

impl VerifyArgs {
    pub(in crate::cli) fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("supply the Work id".into());
        }
        Ok(())
    }

    pub(in crate::cli) fn run(
        self,
        manifest: &Manifest,
        checker: &[&Path],
        extensions: &mut [Box<dyn Extension>],
        loaded: &mut Option<WorkId>,
    ) -> Result<Page, String> {
        self.validate()?;
        let root = manifest.root();
        let existing = Store::existing(root)?.ok_or("no Work recorded")?;
        let work = find(&existing, &self.id)?;
        *loaded = Some(work.id().clone());
        drop(existing);

        let snapshot = snapshot::capture(root, None)?;
        let build = workflow::build()?;
        let outcome = commands::check(manifest, CheckMode::Working, checker, extensions)?;
        let judged = outcome
            .judgement()
            .ok_or("working check returned no judgement")?;
        let report = &judged.report;
        let findings: Vec<_> = report
            .findings
            .iter()
            .map(|finding| finding.rendered(&judged.context))
            .collect();
        let result = if judged.failed() { "failed" } else { "passed" };
        let coverage = format!(
            "Historical working check at {} with build {build} {result}",
            snapshot.head
        );
        let text = json(&serde_json::json!({
            "head": snapshot.head,
            "build": build,
            "result": result,
            "phase": format!("{:?}", report.phase),
            "checks": report.checks,
            "not_run": report.not_run,
            "structure": format!("{:?}", report.structure),
            "summaries": report.summaries,
            "findings": findings,
        }))?;
        if snapshot::capture(root, None)? != snapshot || workflow::build()? != build {
            return Err("checkout or executable changed during check, repeat verify".into());
        }
        let store = Store::open(root)?;
        let report = store.put(text.as_bytes())?;
        let updated = publish(&store, work, report, coverage, findings)?;
        let mut page = render(view(&store, &updated, None, None)?, None)?.for_work(&updated);
        page.check_passed = Some(!judged.failed());
        if judged.failed() {
            page.warnings.push(
                "Working check failed. Inspect the recorded findings before proceeding.".into(),
            );
        }
        Ok(page)
    }
}

// Use the report itself as the read input. Even under the same commit and
// executable, a different observation must not inherit an earlier verdict.
fn publish(
    store: &Store,
    mut work: Work,
    report: Artifact,
    coverage: String,
    findings: Vec<String>,
) -> Result<Work, String> {
    let scope = format!("check/working/v1/{}", report.digest());
    let id = work
        .operations()
        .iter()
        .find(|op| op.scope() == scope)
        .map(|op| op.id().clone());
    let id = match id {
        Some(id) => id,
        None => store.operation_id()?,
    };
    work = store.reserve(
        &work,
        id.clone(),
        scope,
        vec![Action {
            effect: Effect::Read,
            input: report.clone(),
        }],
    )?;
    let op = work
        .operations()
        .iter()
        .find(|op| op.id() == &id)
        .ok_or("missing working check")?;
    if op.cancelled() {
        return Err("working check cancelled".into());
    }
    let (_, ticket, status) = op.actions().next().ok_or("missing check action")?;
    let attempt = match status {
        Status::Reported(bytes) if bytes == &report => {
            ticket.cloned().ok_or("missing check attempt")?
        }
        Status::Queued | Status::Uncertain => {
            let attempt = if let Some(ticket) = ticket {
                ticket.clone()
            } else {
                let (claimed, dispatch) = store.claim(&work, &id, 0)?;
                work = claimed;
                dispatch.attempt
            };
            let event = Event {
                id: format!("check-{}", attempt.number),
                attempt: attempt.clone(),
                observation: Observation::Report(report.clone()),
            };
            work = store.observe(&work, event)?.0;
            attempt
        }
        _ => return Err("inspect conflicting working check receipt".into()),
    };
    if work
        .assessment()?
        .evidence
        .iter()
        .any(|e| e.verification.attempt == attempt)
    {
        return Ok(work);
    }
    store.record(
        &work,
        Record::Verify(Verification {
            attempt,
            report: report.clone(),
            source: report,
            coverage,
            dependencies: vec![],
            findings,
        }),
    )
}
