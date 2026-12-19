use super::*;
use std::path::Path;
use std::time::Instant;
pub(super) fn list(root: &Path, all: bool) -> Result<String, String> {
    let Some(db) = Store::existing(root)? else {
        return Ok("No operations".into());
    };
    let mut text = String::new();
    let session = session();
    for row in db.discover((!all).then_some(session.as_str()), 30)? {
        let target = row
            .latest
            .map(|r| format!("{} {}", r.target.harness, r.subject))
            .unwrap_or_default();
        text.push_str(&format!(
            "{} {} {target} {}\n",
            row.operation.0, row.created, row.description
        ));
    }
    if text.is_empty() {
        text.push_str("No matching operations")
    }
    Ok(text)
}

pub(super) fn wait(
    root: &Path,
    id: &OperationId,
    budget: Duration,
    after: Option<i64>,
) -> Result<String, String> {
    let db = Store::existing(root)?.ok_or("no saved operations")?;
    let start = Instant::now();
    loop {
        let batch = match db.checkpoint::<Batch>(id) {
            Ok(batch) => batch,
            Err(error) => {
                let mut text =
                    format!("Operation {}. Cannot interpret checkpoint: {error}\n", id.0);
                for a in db.attempts(id)? {
                    text.push_str(&render(&db, &a, db.cancelled(id)?)?);
                }
                return Ok(text);
            }
        };
        let cancelled = db.cancelled(id)?;
        let complete = batch.state.members.iter().all(|m| m.outcome.is_some());
        let attention = batch.state.members.iter().any(|m| {
            m.outcome
                .as_ref()
                .is_some_and(investigations::Outcome::needs_attention)
        });
        let stalled =
            !complete && start.elapsed() >= Duration::from_secs(1) && !db.coordinating(id)?;
        if stalled
            || cancelled
            || complete
            || after.map_or(attention, |revision| batch.revision() > revision)
            || start.elapsed() >= budget
        {
            publish::offer(root, &db, id, None);
            let status = if cancelled {
                "cancellation requested"
            } else if stalled {
                "no active coordinator. Inspect the diagnostics before requesting recovery"
            } else if attention {
                "needs attention"
            } else if complete {
                "reports received"
            } else {
                "pending"
            };
            let mut text = format!(
                "Operation {} revision {} {status}\nDiagnostics {}\n",
                id.0,
                batch.revision(),
                db.diagnostics(id)?.display()
            );
            for a in db.attempts(id)? {
                text.push_str(&render(&db, &a, cancelled)?);
                if let Some(outcome) = batch
                    .state
                    .members
                    .iter()
                    .filter_map(|m| m.outcome.as_ref())
                    .find(|o| o.attempt == a.id)
                {
                    for gap in &outcome.gaps {
                        if !a
                            .observations
                            .iter()
                            .any(|o| matches!(&o.fact,Fact::Gap(g) if g==gap))
                        {
                            text.push_str(&format!("Collection: {gap}\n"));
                        }
                    }
                }
            }
            if let Some(file) = &batch.state.combined {
                text.push_str(&format!(
                    "Combined classification (section coverage checked) {}\n",
                    db.inspection_path(file).display()
                ));
            }
            return Ok(text);
        }
        std::thread::sleep(Duration::from_millis(200).min(budget.saturating_sub(start.elapsed())));
    }
}

fn render(db: &Store, a: &Attempt, cancelled: bool) -> Result<String, String> {
    let exchange = &a.id.exchange;
    let status = match &a.receipt {
        Some(report) => format!(
            "exit {} {}",
            report
                .code
                .map_or_else(|| "unknown".into(), |code| code.to_string()),
            report.detail.as_deref().unwrap_or("")
        ),
        None if a.claim.is_some() => "claimed, awaiting reconciliation or completion".into(),
        None if cancelled => "cancelled before launch".into(),
        None => "queued".into(),
    };
    let mut text = format!(
        "\nConversation {} position {} attempt {}\n{} at {} {status}\n",
        exchange.conversation.0,
        exchange.position,
        a.id.number,
        a.binding.harness,
        a.request.subject
    );
    if let Some(base) = &a.request.base {
        text.push_str(&format!("Comparison {base}\n"))
    }
    if let Some((_, scope)) = &a.claim {
        text.push_str(&format!("Scope {scope}\n"));
    }
    if a.receipt.is_some()
        && !a
            .observations
            .iter()
            .any(|o| matches!(o.fact, Fact::Answer(_)))
    {
        text.push_str("No answer observed\n");
    }
    if let Some(native) = &a.binding.confirmed {
        text.push_str(&format!("Native session {native}\n"))
    }
    for item in &a.observations {
        match &item.fact {
            Fact::Answer(artifact) => match db.read(artifact) {
                Ok(bytes) => {
                    let answer = String::from_utf8_lossy(&bytes);
                    let kind = match knowledge_architect_agents::interpret(&answer) {
                        knowledge_architect_agents::Reply::Text(_) => "Report",
                        knowledge_architect_agents::Reply::Question { .. } => "Question",
                        knowledge_architect_agents::Reply::Ambiguous(_) => "Ambiguous reply",
                    };
                    text.push_str(&format!("{kind}\n{answer}\n"));
                }
                Err(error) => text.push_str(&format!("Unreadable answer: {error}\n")),
            },
            Fact::Capture(name, id) if name == "preparation" => text.push_str(&format!(
                "Preparation log {}\n",
                db.inspection_path(id).display()
            )),
            Fact::Capture(name, id) if name.starts_with("draft/") => {
                text.push_str(&format!("{name} {}\n", db.inspection_path(id).display()))
            }
            Fact::Capture(name, id) if name == "prompt" => {
                text.push_str(&format!("Prompt {}\n", db.inspection_path(id).display()))
            }
            Fact::Gap(reason) => text.push_str(&format!("Gap: {reason}\n")),
            Fact::Acquired(take) => text.push_str(&format!("Leased {take}\n")),
            Fact::Released(take) => text.push_str(&format!("Released {take}\n")),
            _ => (),
        }
    }
    match knowledge_architect_execution::supervision::Attachments::load(db, a) {
        Ok(Some(attachments)) => {
            for (name, id) in attachments.files {
                text.push_str(&format!(
                    "supplements/{name} ({} bytes) {}\n",
                    id.length(),
                    db.inspection_path(&id).display()
                ));
            }
            for gap in attachments.gaps {
                text.push_str(&format!("Supplement unavailable: {gap}\n"));
            }
        }
        Ok(None) => (),
        Err(e) => text.push_str(&format!("Supplement inventory unavailable: {e}\n")),
    }
    Ok(text)
}

pub(super) fn inspect(
    root: &Path,
    id: &OperationId,
    conversation: &str,
    after: Option<&str>,
    all: bool,
) -> Result<String, String> {
    use knowledge_architect_transcript::{Native, Source, Tail};
    let attempt = Store::existing(root)?
        .ok_or("no saved operations")?
        .attempts(id)?
        .into_iter()
        .rfind(|a| a.id.exchange.conversation.0 == conversation)
        .ok_or("unknown conversation")?;
    let Some(handle) = attempt.binding.confirmed.as_deref() else {
        return Ok("Transcript unavailable. No confirmed native session yet.".into());
    };
    let native = match attempt.binding.harness.as_str() {
        "claude" => Native::Claude,
        "codex" => Native::Codex,
        _ => return Err("unknown transcript provider".into()),
    };
    let position = after
        .map(serde_json::from_str)
        .transpose()
        .map_err(|_| "invalid inspection position")?;
    let Some(source) = Source::find(native, handle)? else {
        return Ok("Transcript unavailable. No file for the confirmed session.".into());
    };
    let mut snapshot = source
        .read(position.as_ref(), attempt.receipt.is_some())
        .map_err(|e| format!("Transcript unavailable: {e}"))?;
    snapshot.as_worker();
    let mut text=format!("Conversation {conversation}, native {handle}. Latest requested exchange {}. Events span the conversation.\n",attempt.id.exchange.position);
    let skip = if all || after.is_some() {
        0
    } else {
        snapshot.events.len().saturating_sub(12)
    };
    if skip > 0 {
        text.push_str(&format!(
            "{skip} earlier events omitted. Use --all to include them.\n"
        ));
    }
    if snapshot.events.is_empty() {
        text.push_str("No new events.\n")
    }
    for event in snapshot.events.into_iter().skip(skip) {
        text.push_str(&format!(
            "L{}.{} {:?} {}\n",
            event.line, event.item, event.evidence.actor, event.text
        ));
    }
    for gap in snapshot.gaps {
        text.push_str(&format!("Source gap: {gap}\n"));
    }
    match snapshot.tail {
        Tail::Complete => (),
        Tail::Pending(line) => text.push_str(&format!("L{line} pending completion.\n")),
        Tail::Truncated(line) => text.push_str(&format!("L{line} permanently truncated.\n")),
    }
    text.push_str(&format!(
        "Next position {}\n",
        serde_json::to_string(&snapshot.next).map_err(|e| e.to_string())?
    ));
    Ok(text)
}
