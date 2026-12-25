//! Counts the kinds of lines in session files, for `cargo x transcript-kinds`. Measure a new kind
//! with it before the reader calls it known, per
//! `design@transcript@transcript-format-tolerated-and-reported`.
//!
//! The maintenance tool includes this file with `#[path]`, and the library declares it for its
//! tests alone, per `design@knowledge-architect@internals-included-not-exported`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use crate::reader::claude::{
    carries_interrupt_id, sdk_channel, str_field, Corpus, File, Raw, Session,
};
use crate::reader::{Entry, Label};

/// One row of the output, for the lines of one kind in one place.
#[derive(Default)]
pub(crate) struct KindRow {
    pub(crate) count: usize,
    pub(crate) versions: BTreeSet<String>,
    /// Each top-level key, with how many of the row's lines carry it.
    pub(crate) keys: BTreeMap<String, usize>,
}

/// The rows by place, `top` or `subagent`, and kind.
///
/// A kind is the `type`, with the subtype or the attachment's type. That of a `user` line adds the
/// label of its first entry. `(no entry)` means that nothing is printed for the line, as for an
/// echo or a repeated `uuid`. `(no field)` means that no field of the line gave the label.
pub(crate) type KindRows = BTreeMap<(&'static str, String), KindRow>;

/// Count the last file that a corpus read, with its agents. Its lines can go afterwards.
pub(crate) fn count_last_file(corpus: &Corpus, rows: &mut KindRows) {
    let mut count = |place: &'static str, file: &File, entries: &[&Entry]| {
        let mut labels: HashMap<usize, &Label> = HashMap::new();
        // Of an agent stored twice, only the file that its title names is counted. The entries of
        // the other one have line numbers of their own.
        for e in entries.iter().filter(|e| e.other_file.is_none()) {
            labels.entry(e.line).or_insert(&e.label);
        }
        for (i, raw) in file.lines.iter().enumerate() {
            let value = match raw {
                Raw::Blank => continue,
                Raw::Unfinished => {
                    rows.entry((place, "(unfinished last line)".to_string()))
                        .or_default()
                        .count += 1;
                    continue;
                }
                Raw::Malformed => {
                    rows.entry((place, "(not JSON)".to_string()))
                        .or_default()
                        .count += 1;
                    continue;
                }
                Raw::Json(value) => value,
            };
            let kind = match str_field(value, "type") {
                None => "(no type)".to_string(),
                Some("system") => {
                    format!("system {}", str_field(value, "subtype").unwrap_or("(none)"))
                }
                Some("attachment") => format!(
                    "attachment {}",
                    value
                        .get("attachment")
                        .and_then(|a| str_field(a, "type"))
                        .unwrap_or("(none)")
                ),
                Some("user") => match labels.get(&(i + 1)) {
                    None => "user (no entry)".to_string(),
                    Some(Label::Tool(..)) => "user tool".to_string(),
                    Some(label) if carries_no_field(value) => {
                        format!("user {} (no field)", label.display())
                    }
                    Some(label) => format!("user {}", label.display()),
                },
                Some(other) => other.to_string(),
            };
            let row = rows.entry((place, kind)).or_default();
            row.count += 1;
            if let Some(version) = str_field(value, "version") {
                row.versions.insert(version.to_string());
            }
            for key in value.as_object().into_iter().flat_map(|o| o.keys()) {
                *row.keys.entry(key.clone()).or_default() += 1;
            }
        }
    };
    if let Some((index, file)) = corpus.files.iter().enumerate().next_back() {
        let start = corpus.sessions.partition_point(|s| s.file < index);
        let sessions: Vec<&Session> = corpus.sessions[start..].iter().collect();
        let entries: Vec<&Entry> = sessions.iter().flat_map(|s| &s.entries).collect();
        count("top", file, &entries);
        for agent in sessions.iter().flat_map(|s| &s.subagents) {
            let entries: Vec<&Entry> = agent.entries.iter().collect();
            count("subagent", &agent.file, &entries);
        }
    }
    for agent in &corpus.unattached {
        let entries: Vec<&Entry> = agent.entries.iter().collect();
        count("subagent", &agent.file, &entries);
    }
}

/// Whether a `user` line has none of the fields that `Labelling::user` reads. When the reader
/// starts to use another one, add it here too.
fn carries_no_field(value: &Value) -> bool {
    value.get("isMeta").is_none()
        && value.get("isCompactSummary").is_none()
        && value.get("origin").is_none()
        && !sdk_channel(value)
        && !carries_interrupt_id(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn file(lines: &[&str]) -> File {
        File {
            path: PathBuf::from("t.jsonl"),
            lines: lines
                .iter()
                .map(|l| Raw::Json(serde_json::from_str(l).expect("a fixture line is JSON")))
                .collect(),
        }
    }

    /// The counts help to decide whether a kind is known, so a wrong row misleads the maintainer.
    /// The second line `c` repeats a `uuid` and gets no entry.
    #[test]
    fn a_line_s_kind_names_its_label_and_its_keys_are_counted() {
        let mut lines = file(&[
            r#"{"type":"user","uuid":"a","sessionId":"s","version":"1","origin":{"kind":"human"},"message":{"content":"hi"}}"#,
            r#"{"type":"user","uuid":"a2","parentUuid":"a","sessionId":"s","origin":{"kind":"human"},"message":{"content":"again hi"}}"#,
            r#"{"type":"assistant","uuid":"a3","parentUuid":"a2","sessionId":"s","message":{"content":[{"type":"tool_use","id":"t","name":"Bash","input":{}}]}}"#,
            r#"{"type":"user","uuid":"b","parentUuid":"a3","sessionId":"s","promptId":"p","message":{"content":"stray"}}"#,
            r#"{"type":"user","uuid":"c","parentUuid":"b","sessionId":"s","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"r"}]}}"#,
            r#"{"type":"user","uuid":"c","parentUuid":"b","sessionId":"s","message":{"content":"again"}}"#,
            r#"{"type":"system","subtype":"turn_duration","uuid":"d","parentUuid":"c","sessionId":"s"}"#,
            r#"{"type":"attachment","uuid":"e","parentUuid":"d","sessionId":"s","attachment":{"type":"date"}}"#,
            r#"{"type":"last-prompt","sessionId":"s"}"#,
            r#"{"type":"user","uuid":"f","parentUuid":"e","sessionId":"s","interruptedMessageId":"m","message":{"content":"[Request interrupted by user]"}}"#,
            r#"{"type":"user","uuid":"g","parentUuid":"f","sessionId":"s","message":{"content":"[Request interrupted by user]"}}"#,
            r#"{"type":"user","uuid":"h","parentUuid":"g","sessionId":"s","isMeta":true,"message":{"content":"a reminder"}}"#,
            r#"{"type":"user","uuid":"i","parentUuid":"h","sessionId":"s","isCompactSummary":true,"message":{"content":"a summary"}}"#,
        ]);
        lines.lines.push(Raw::Malformed);
        let corpus = Corpus::of_files(&PathBuf::from("."), vec![lines]);
        let mut rows = KindRows::new();
        count_last_file(&corpus, &mut rows);
        let kinds: Vec<(&str, &str, usize)> = rows
            .iter()
            .map(|((place, kind), row)| (*place, kind.as_str(), row.count))
            .collect();
        assert_eq!(
            kinds,
            [
                ("top", "(not JSON)", 1),
                ("top", "assistant", 1),
                ("top", "attachment date", 1),
                ("top", "last-prompt", 1),
                ("top", "system turn_duration", 1),
                ("top", "user (no entry)", 1),
                ("top", "user injected compact-summary", 1),
                ("top", "user injected meta", 1),
                ("top", "user owner", 2),
                ("top", "user owner-interrupt", 1),
                ("top", "user owner-interrupt (no field)", 1),
                ("top", "user tool", 1),
                ("top", "user unlabelled (no field)", 1),
            ]
        );
        let unlabelled = &rows[&("top", "user unlabelled (no field)".to_string())];
        assert_eq!(unlabelled.keys.get("promptId"), Some(&1));
        assert!(!unlabelled.keys.contains_key("origin"));
        let owner = &rows[&("top", "user owner".to_string())];
        assert_eq!(owner.versions.iter().collect::<Vec<_>>(), ["1"]);
        assert_eq!(owner.keys.get("origin"), Some(&2));
    }
}
