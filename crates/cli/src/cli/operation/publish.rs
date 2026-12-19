//! Re-offer durable observations by source identity. The session that
//! reads a report later is not its origin. No journal error can change a
//! worker's exit status or cause the runner to launch a second time.
use super::*;
use knowledge_architect_journal::{Context, Event, Journal, WorkerEvent};
use std::path::Path;

pub(super) fn offer(root: &Path, db: &Store, op: &OperationId, only: Option<&AttemptId>) {
    let Ok(mut journal) = Journal::open(root) else {
        return;
    };
    let (Ok(family), Ok(attempts)) = (db.session(op), db.attempts(op)) else {
        return;
    };
    for a in attempts {
        if only.is_some_and(|id| *id != a.id) {
            continue;
        }
        let Some((_, scope)) = a.claim else { continue };
        let ctx = Context {
            family: family.clone(),
            operation: Some(op.0.clone()),
            worker: Some(scope.clone()),
            ..Context::default()
        };
        let mut save = |name: &str, observation: WorkerEvent| {
            let key = format!("worker/{scope}/{name}");
            if journal.observed(&key).unwrap_or(false) {
                return;
            }
            let event = Event::Worker {
                conversation: a.id.exchange.conversation.0.clone(),
                exchange: a.id.exchange.position,
                attempt: a.id.number,
                observation,
            };
            let _ = journal.append(&key, &ctx, &event);
        };
        save(
            "assignment",
            WorkerEvent::Assignment {
                harness: a.request.target.harness,
                subject: a.request.subject,
                base: a.request.base,
                brief: a.request.brief,
                evidence: a.request.evidence,
            },
        );
        for o in a.observations {
            let event = match o.fact {
                Fact::Capture(label, file) if label == "prompt" => WorkerEvent::Prompt { file },
                Fact::Answer(file) => WorkerEvent::Report { file },
                Fact::Confirmed(session, _) => WorkerEvent::Confirmed {
                    harness: a.binding.harness.clone(),
                    session,
                },
                Fact::Gap(reason) => WorkerEvent::Gap { reason },
                _ => continue,
            };
            save(&format!("observation/{}", o.identity), event);
        }
        if let Some(receipt) = a.receipt {
            save(
                "receipt",
                WorkerEvent::Receipt {
                    code: receipt.code,
                    detail: receipt.detail,
                },
            );
        }
    }
}
