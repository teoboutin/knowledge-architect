//! Nonprinting review excerpts from an explicitly identified session.
//! Raw harness records never cross this boundary.
use super::{
    event_json, history::Keep, project_roots, Entry, History, Inventory, Label, Redaction, Session,
    ToolEvent,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// One session contributing to the work.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSource {
    /// Exact listed session handle including any provider prefix.
    pub handle: String,
    /// Opening words of the owner message at or immediately before the start.
    pub opening: String,
    /// Exact first kept source line, otherwise the unique opening.
    pub from_line: Option<usize>,
    /// Exact last kept source line, otherwise the current last event.
    pub through_line: Option<usize>,
}

/// Redacted public entries in source order. Redaction cannot guarantee
/// removal of all secrets. Review before sharing or committing excerpts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ReviewEvidence {
    /// Exact listed session.
    pub handle: String,
    /// Linked parent when known. Review separately if relevant.
    pub forked_from: Option<String>,
    /// Linked continuation when known.
    pub continued_by: Option<String>,
    /// First source line included.
    pub from_line: usize,
    /// Last source line included. Supply it when rechecking this range.
    pub through_line: usize,
    /// Full message events, one JSON object per line.
    pub messages: String,
    /// Tool events for scratch only, omitted from serialized evidence.
    #[serde(skip_serializing)]
    pub tools: String,
    /// Reader notices and limitations. Discovery can span the whole store.
    pub gaps: Vec<String>,
}

/// Read all requested sessions from one project history capture. Returns
/// one result per input in order. A failure is missing evidence, never a
/// successful check. An empty input provides no coverage.
pub fn review_evidence(
    root: &Path,
    sources: &[ReviewSource],
) -> Vec<Result<ReviewEvidence, String>> {
    if sources.is_empty() {
        return vec![];
    }
    let capture = || {
        let mut redact = Redaction::from_env(&project_roots(root)?)?;
        let names: Vec<&str> = sources.iter().map(|s| s.handle.as_str()).collect();
        let index = History::read(root, false, false, &Keep::Sessions(&names))
            .map_err(|e| redact.text(&e))?;
        Ok::<_, String>((index, redact))
    };
    let (mut index, mut redact) = match capture() {
        Ok(pair) => pair,
        Err(e) => return vec![Err(e); sources.len()],
    };
    let matches: Vec<_> = sources
        .iter()
        .map(|s| lookup(&index.sessions, &s.handle))
        .collect();
    let chosen: HashSet<usize> = matches.iter().flatten().copied().collect();
    let notices = index.review_inventories(&chosen);
    sources
        .iter()
        .zip(matches)
        .map(|(source, i)| {
            let i = i?;
            let session = &index.sessions[i];
            let entries = select(session, source)?;
            let inventory = notices.get(&i).ok_or("missing session diagnostics")?;
            let mut evidence = render(session, entries, inventory, |s| redact.text(s));
            evidence
                .gaps
                .extend(redact.notes().into_iter().map(|(_, text)| text));
            Ok(evidence)
        })
        .collect()
}

fn lookup(sessions: &[Session], handle: &str) -> Result<usize, String> {
    let mut matching = sessions
        .iter()
        .enumerate()
        .filter(|(_, s)| s.handle == handle);
    match (matching.next(), matching.next()) {
        (Some((i, _)), None) if !handle.trim().is_empty() => Ok(i),
        _ => Err(
            "session unavailable or ambiguous. Confirm the full listed handle and opening words"
                .into(),
        ),
    }
}

fn select<'a>(session: &'a Session, source: &ReviewSource) -> Result<&'a [Entry], String> {
    let entries = &session.entries;
    let opening = source.opening.trim();
    if opening.is_empty() {
        return Err("missing owner opening words".into());
    }
    let end = match source.through_line {
        Some(n) => entries.iter().rposition(|e| e.line == n),
        None => entries.len().checked_sub(1),
    }
    .ok_or("missing last transcript line")?;
    let entries = &entries[..=end];
    let matches = |e: &Entry| e.label.owner_typed() && e.text.trim_start().starts_with(opening);
    let first = if let Some(line) = source.from_line {
        let i = entries
            .iter()
            .position(|e| e.line == line)
            .ok_or("missing first transcript line")?;
        let owner = entries[..=i].iter().rev().find(|e| e.label.owner_typed());
        if !owner.is_some_and(matches) {
            return Err("opening does not confirm the requested line".into());
        }
        i
    } else {
        let mut markers = entries.iter().enumerate().filter(|(_, e)| matches(e));
        let (i, _) = markers.next().ok_or("owner opening unavailable")?;
        if markers.next().is_some() {
            return Err("ambiguous owner opening. Supply the exact start line".into());
        }
        i
    };
    Ok(&entries[first..])
}

fn render(
    session: &Session,
    entries: &[Entry],
    inventory: &Inventory,
    mut redact: impl FnMut(&str) -> String,
) -> ReviewEvidence {
    let mut gaps = Vec::new();
    for (header, note) in inventory.header_lines(entries.iter().flat_map(|e| &e.cuts)) {
        if !matches!(
            header["header"].as_str(),
            Some("read" | "gap" | "repeated-uuid")
        ) {
            gaps.push(redact(&note));
        }
    }
    let mut messages = String::new();
    let mut tools = String::new();
    let mut calls = BTreeMap::new();
    for entry in entries {
        let target = match &entry.label {
            Label::Tool(_, direction) => {
                match (
                    entry.tool_use_id.as_deref().filter(|s| !s.is_empty()),
                    direction,
                ) {
                    (Some(id), ToolEvent::Call) if calls.insert(id, entry.line).is_none() => (),
                    (Some(id), ToolEvent::Result { .. }) if calls.remove(id).is_some() => (),
                    _ => gaps.push(format!(
                        "missing or ambiguous tool correlation at L{}",
                        entry.line
                    )),
                }
                &mut tools
            }
            _ => &mut messages,
        };
        let row = event_json(&session.handle, entry, &redact(&entry.text));
        target.push_str(&row.to_string());
        target.push('\n');
    }
    for line in calls.into_values() {
        gaps.push(format!("missing tool result for L{line}"))
    }
    ReviewEvidence {
        handle: session.handle.clone(),
        forked_from: session.forked_from.clone(),
        continued_by: session.continued_by.clone(),
        from_line: entries[0].line,
        through_line: entries[entries.len() - 1].line,
        messages,
        tools,
        gaps,
    }
}

#[cfg(test)]
mod tests;
