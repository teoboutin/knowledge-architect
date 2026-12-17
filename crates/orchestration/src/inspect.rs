//! Rebuild inspection from the journal, including concerns absent from a
//! subject file. A source lookup never treats a digest as a file name.
use knowledge_architect_methodology::Document;
use knowledge_architect_work::{Artifact, Observation, Record, Status, Store, Work};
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
    for evidence in assessment.evidence {
        let v = evidence.verification;
        let status = if let Some(change) = evidence.invalidated_by {
            format!("Stale after {}", json(change)?)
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
    let status = if !projections.is_empty() {
        "Partition checks complete for saved inputs. Read closing sections via the verification source and judge implications."
    } else if grounding {
        "Grounding incomplete. Inspect questions and launch evidence before resuming."
    } else {
        "Reports alone establish no verification."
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

fn origin(record: &Record) -> &Artifact {
    match record {
        Record::Verify(v) => &v.source,
        Record::Raise { source, .. } | Record::Change { source, .. } => source,
        Record::Decide(r) => &r.source,
    }
}

#[cfg(test)]
mod tests;
