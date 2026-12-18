//! Rebuild inspection from the journal, including concerns absent from a
//! subject file. A source lookup never treats a digest as a file name.
use crate::review::{Pass, Subject, PASS};
use knowledge_architect_methodology::Document;
use knowledge_architect_work::{Artifact, Assessment, Observation, Record, Status, Store, Work};
use serde::Serialize;
use std::collections::BTreeSet;

fn json(value: impl Serialize) -> Result<String, String> {
    serde_json::to_string(&value).map_err(|e| e.to_string())
}

/// List all candidates without inferring identity from checkout or session.
///
/// # Errors
///
/// A candidate or its context could not be encoded.
pub fn candidates(works: &[Work]) -> Result<Document, String> {
    let mut units = vec![];
    for work in works {
        units.push(format!(
            "Work {} revision {}\n{}\nContexts {}",
            json(work.id())?,
            work.revision(),
            work.purpose(),
            json(work.contexts())?
        ));
    }
    if units.is_empty() {
        units.push("No recorded Work.".into());
    }
    Ok(Document {
        revision: "candidates/v1".into(),
        summary: format!("{} candidates. Inspect by explicit Work id.", works.len()),
        units,
    })
}

/// Inspect activity and obligations. Select a subject projection or a
/// complete source by digest. Neither narrows the outstanding questions.
///
/// # Errors
///
/// Invalid ledger, conflicting selectors, unknown subject, missing or
/// corrupt source, or selected bytes that cannot be delivered as text.
pub fn inspect(
    store: &Store,
    work: &Work,
    subject: Option<&str>,
    source: Option<&str>,
) -> Result<Document, String> {
    if subject.is_some() && source.is_some() {
        return Err("select either a subject or a source".into());
    }
    let assessment = work.assessment()?;
    let mut units = Vec::new();
    for concern in assessment.obligations.iter().filter(|c| c.open()) {
        units.push(format!(
            "Open {}\n{}\nSource {}",
            json(&concern.id)?,
            concern.reason,
            (match concern.source {
                Record::Verify(v) => &v.report,
                r => origin(r),
            })
            .digest()
        ));
    }
    let open = units.len();
    let mut pending = 0;
    for op in work.operations() {
        for (event, q) in op.questions() {
            pending += 1;
            units.push(format!(
                "Question {} operation {} requires {:?}\n{}\nAlternatives {}\nSource {}",
                event.id,
                json(op.id())?,
                q.required,
                q.text,
                json(&q.alternatives)?,
                q.source.digest()
            ));
        }
    }
    let mut projections = BTreeSet::new();
    for op in work
        .operations()
        .iter()
        .filter(|op| op.scope() == "ground/partitions/v1" && !op.cancelled())
    {
        // All partitions share the same selection. Surface uncertainty even before
        // the first report arrives, once per search and only on the ordinary view.
        if subject.is_none() && source.is_none() {
            let input = &op
                .actions()
                .next()
                .ok_or("missing search partitions")?
                .0
                .input;
            let search = crate::SearchState::load(store, input)?;
            for notice in search.scope_notices() {
                units.push(format!("Search {}\n{notice}", json(op.id())?));
            }
        }
        // Publication can have stopped between two verification records.
        // Never expose the shared files as current through just one of them.
        let mut common = None;
        let complete = op.actions().all(|(_, ticket, status)| {
            let (Some(ticket), Status::Reported(report)) = (ticket, status) else {
                return false;
            };
            let Some(e) = assessment.evidence.iter().find(|e| {
                e.invalidated_by.is_none()
                    && &e.verification.attempt == ticket
                    && &e.verification.report == report
            }) else {
                return false;
            };
            *common.get_or_insert(&e.verification.source) == &e.verification.source
        });
        if let (true, Some(artifact)) = (complete, common) {
            projections.insert(artifact);
        } else {
            units.push(format!(
                "Incomplete or stale partition verification for operation {}",
                json(op.id())?
            ));
        }
    }
    let pass = Pass::applies(work);
    let verification = if pass {
        Some(verification_status(
            store,
            work,
            &assessment,
            &mut units,
            open,
            pending,
        )?)
    } else {
        None
    };
    for evidence in assessment.evidence {
        let v = evidence.verification;
        let status = if let Some(change) = evidence.invalidated_by {
            format!("Stale after {}", json(change)?)
        } else if pass {
            "Historical scoped coverage".into()
        } else {
            "Checked".into()
        };
        units.push(format!(
            "{status} {}\nReport {}\nSource {}",
            v.coverage,
            v.report.digest(),
            v.source.digest()
        ));
    }
    let grounding = work
        .operations()
        .iter()
        .any(|op| op.scope() == "ground/selection/v1");
    let status = if let Some(summary) = verification.as_deref() {
        summary
    } else if !projections.is_empty() {
        "Partition checks complete for saved inputs. Read closing sections via the verification source and judge implications."
    } else if grounding {
        "Grounding incomplete. Inspect questions and launch evidence before resuming."
    } else {
        "Inspect each claim and its source. Use record for additional obligations, verify for a committed working check and resolve for dispositions. Historical evidence applies only at its recorded inputs."
    };
    let mut reachable = BTreeSet::new();
    let mut history = Vec::new();
    let mut outstanding = 0;
    for op in work.operations() {
        for (index, (action, _, status)) in op.actions().enumerate() {
            reachable.insert(&action.input);
            let unit = format!(
                "Operation {} {} action {index} {}{}\nInput {}",
                json(op.id())?,
                op.scope(),
                json(status)?,
                if op.cancelled() { " (cancelled)" } else { "" },
                action.input.digest()
            );
            let continuation = matches!(status, Status::Answered(_))
                && !work.operations().iter().any(|next| {
                    if op.scope() == "ground/selection/v1"
                        && crate::Selection::ruling(work).is_some()
                    {
                        return next.scope() == "ground/partitions/v1";
                    }
                    op.scope()
                        .rsplit_once('/')
                        .and_then(|(base, n)| {
                            n.parse::<usize>()
                                .ok()
                                .and_then(|n| n.checked_add(1))
                                .map(|n| format!("{base}/{n}"))
                        })
                        .is_some_and(|scope| scope == next.scope())
                });
            if !continuation
                && matches!(
                    status,
                    Status::Reported(_) | Status::Stopped | Status::Answered(_)
                )
            {
                history.push(unit);
            } else {
                outstanding += 1;
                units.push(unit);
            }
        }
        for event in op.events() {
            reachable.extend(match &event.observation {
                Observation::Question(q) => Some(&q.source),
                Observation::Answer(a) => Some(&a.source),
                Observation::Failure(a)
                | Observation::Stopped(a)
                | Observation::NotStarted(a)
                | Observation::Report(a) => Some(a),
                Observation::Started(_) => None,
            });
            history.push(format!("Event {}", json(event)?));
        }
    }
    for (revision, r) in work.records() {
        reachable.insert(origin(r));
        match r {
            Record::Verify(v) => {
                reachable.insert(&v.report);
                reachable.extend(&v.dependencies);
            }
            Record::Change { input, .. } => {
                reachable.insert(input);
            }
            _ => {}
        }
        history.push(format!("Record {revision} {}", json(r)?));
    }
    if let Some(digest) = source {
        let artifact = reachable
            .into_iter()
            .find(|a| a.digest() == digest)
            .ok_or("source is outside this Work")?;
        let text = String::from_utf8(store.read(artifact)?).map_err(|e| e.to_string())?;
        units.push(format!("Source {digest}\n{text}"));
    } else if let Some(name) = subject {
        let target = format!("verdicts-{name}.md");
        let mut found = false;
        for artifact in projections {
            let files: Vec<(String, String)> =
                serde_json::from_slice(&store.read(artifact)?).map_err(|e| e.to_string())?;
            for (file, text) in files {
                if file == target {
                    found = true;
                    units.push(format!("{} {file}\n{text}", artifact.digest()));
                }
            }
        }
        if !found {
            return Err("subject absent from current verified projections".into());
        }
    }
    units.push(format!(
        "Purpose {}\nContexts {}",
        work.purpose(),
        json(work.contexts())?
    ));
    if source.is_none() && subject.is_none() {
        units.extend(history);
    }
    let revision = format!("Work {} revision {}", json(work.id())?, work.revision());
    Ok(Document {
        summary: format!(
            "{revision}. {open} open concerns, {pending} unanswered questions, \
             {outstanding} outstanding actions. {status}"
        ),
        revision,
        units,
    })
}

// Inspection replays only the saved scope. A worker can have reported just
// before publication stopped, so count checks against the parent graph.
fn verification_status(
    store: &Store,
    work: &Work,
    assessment: &Assessment<'_>,
    units: &mut Vec<String>,
    open: usize,
    pending: usize,
) -> Result<String, String> {
    let Some(op) = work
        .operations()
        .iter()
        .find(|op| op.scope() == PASS && !op.cancelled())
    else {
        return Ok(
            "Cancelled verification. Inspect historical evidence before starting a new pass."
                .into(),
        );
    };
    let input = &op
        .actions()
        .next()
        .ok_or("missing verification actions")?
        .0
        .input;
    let stale = work
        .records()
        .any(|(_, r)| matches!(r, Record::Change { input: changed, .. } if changed == input))
        || assessment
            .evidence
            .iter()
            .any(|e| e.request == input && e.invalidated_by.is_some());
    let mut summary = if stale {
        "Stale verification scope. Inspect prior evidence and repeat against new inputs."
    } else {
        "Historical scope only. Current validity has not been checked."
    }
    .to_owned();
    if open > 0 {
        summary.push_str(" Inspect findings and resolve open concerns with evidence.");
    }
    let pass = match Pass::load(store, work) {
        Ok(pass) => pass,
        Err(reason) => {
            units.push(format!(
                "Unavailable verification graph {}\n{reason}",
                input.digest()
            ));
            summary.push_str(
                " Incomplete verification. Inspect the saved scope before starting a new pass.",
            );
            return Ok(summary);
        }
    };
    let scope = pass.scope();
    let subject = match &scope.subject {
        Subject::Application {
            axis,
            changed,
            deleted,
            ..
        } => format!(
            "{axis:?} application check of {} changes and {} removals",
            changed.len(),
            deleted.len()
        ),
        Subject::Audit {
            axis,
            inventory,
            exclusions,
            ..
        } => format!(
            "{axis:?} audit of {} entries, exclusions {}",
            inventory.len(),
            json(exclusions)?
        ),
        Subject::Review { .. } => format!(
            "Change review from {}",
            scope
                .snapshot
                .range
                .as_ref()
                .ok_or("missing baseline")?
                .base
        ),
    };
    units.push(format!(
        "{subject} at {}\nScope {}",
        scope.snapshot.head,
        input.digest()
    ));
    let mut missing = 0;
    for ((_, ticket, status), (id, worker)) in op.actions().zip(pass.steps()) {
        let recorded = matches!(status, Status::Reported(_))
            && (!worker
                || assessment.evidence.iter().any(|e| {
                    Some(&e.verification.attempt) == ticket
                        && e.verification.coverage == format!("{} {id}", input.digest())
                }));
        if !recorded {
            missing += 1;
            let role = if worker { "check" } else { "judgement" };
            units.push(format!("Incomplete {role} {id} ({})", json(status)?));
        }
    }
    if missing > 0 {
        summary.push_str(&format!(
            " Incomplete verification ({missing} missing checks or judgements)."
        ));
    } else {
        summary.push_str(" All required checks and judgements recorded for the saved scope.");
    }
    if !stale {
        if pending > 0 {
            summary.push_str(" Inspect unanswered questions and resume with the required rulings.");
        } else if missing > 0 {
            summary.push_str(" Inspect launch receipts before using resume.");
        } else {
            summary.push_str(
                " Inspect coverage and use resume to recheck inputs before relying on it.",
            );
        }
    }
    Ok(summary)
}

fn origin(record: &Record) -> &Artifact {
    match record {
        Record::Verify(v) => &v.source,
        Record::Raise { source, .. } | Record::Change { source, .. } => source,
        Record::Decide(r) => &r.source,
    }
}

#[cfg(test)]
mod tests;

/// Interrupted publication must remain visible even after every report
/// arrived. Mutation probe counts a report without a verification record.
#[test]
fn historical_pass() {
    use crate::ground::tests::{deliver, repository};
    use crate::review::{audit::AuditAxis, snapshot::Snapshot, ReviewScope};
    use knowledge_architect_work::Verification;
    let (_dir, store, work) = repository();
    let scope = ReviewScope {
        snapshot: Snapshot {
            head: "pinned".into(),
            range: None,
            files: vec!["rules.md".into()],
        },
        standards: vec!["rules.md".into()],
        task: "inspect".into(),
        subject: Subject::Audit {
            local: vec![],
            axis: AuditAxis::Tripwire,
            inventory: vec![
                ("item".into(), "watch.md".into()),
                ("excluded".into(), "other.md".into()),
            ],
            exclusions: [("excluded".into(), "previously judged".into())].into(),
            history: vec![],
        },
    };
    let mut work = Pass::begin(&store, &work, String::new(), scope).unwrap();
    let op = work.operations()[0].id().clone();
    let pass = Pass::load(&store, &work).unwrap();
    let mut last = None;
    for (index, (id, worker)) in pass.steps().enumerate() {
        work = deliver(&store, &work, &op, index, "evidence");
        if worker {
            let (action, ticket, _) = work.operations()[0].actions().nth(index).unwrap();
            let report = store.put(b"evidence").unwrap();
            let record = Record::Verify(Verification {
                attempt: ticket.unwrap().clone(),
                source: report.clone(),
                report,
                coverage: format!("{} {id}", action.input.digest()),
                dependencies: vec![],
                findings: vec![],
            });
            if let Some(previous) = last.replace(record) {
                work = store.record(&work, previous).unwrap();
            }
        }
    }
    let view = inspect(&store, &work, None, None).unwrap();
    assert!(view.summary.contains("Incomplete verification (1 missing"));
    assert!(view
        .units
        .iter()
        .any(|u| u.contains("previously judged") && u.contains("pinned")));
    let work = store.record(&work, last.unwrap()).unwrap();
    let view = inspect(&store, &work, None, None).unwrap();
    assert!(view
        .summary
        .contains("All required checks and judgements recorded for the saved scope"));
    assert!(view
        .summary
        .contains("Current validity has not been checked"));
    assert!(view
        .units
        .iter()
        .any(|u| u.contains("Historical scoped coverage")));
    let input = work.operations()[0]
        .actions()
        .next()
        .unwrap()
        .0
        .input
        .clone();
    let changed = store
        .record(
            &work,
            Record::Change {
                input,
                reason: "moved".into(),
                source: store.put(b"moved").unwrap(),
            },
        )
        .unwrap();
    let view = inspect(&store, &changed, None, None).unwrap();
    assert!(view.summary.contains("Stale verification scope"));
    assert!(view.summary.contains("resolve open concerns"));
    assert!(!view.summary.contains("use resume"));
}
