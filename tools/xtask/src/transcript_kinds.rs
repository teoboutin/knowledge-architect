//! The `transcript-kinds` subcommand: the inventory of the line kinds of Claude Code's transcripts,
//! over every project's, which this repository's transcript heads take before a value of the format
//! is classed.
//!
//! The measurement serves the maintainers of the reader alone, so it is a command of this tool
//! rather than a verb of `klarch transcript`, per `design@xtask@a-local-task-is-the-maintenance-tool-s`.
//! It reads through the published reader's own files, which `main.rs` includes with `#[path]`, so
//! its rows hold what every verb reads and labels, and the reader's library exports nothing for it,
//! per `design@knowledge-architect@internals-included-not-exported`.

use crate::kinds::{count_last_file, KindRows};
use crate::reader::claude::{project_files, transcript_dir, Children, Corpus};
use crate::reader::thin;
use knowledge_architect_gates::process::{complain, say};
use std::process::ExitCode;

/// Print the header, then one row per place and kind; one JSON object per line under `json`. Exit 1
/// when no line is read, 2 when the transcripts cannot be read.
pub fn run(json: bool, codex: bool) -> ExitCode {
    if codex {
        let result = codex::home()
            .ok_or_else(|| "cannot determine Codex home".to_string())
            .and_then(|home| codex_kinds(&home));
        return match result {
            Ok(rows) => print_rows(&rows, json),
            Err(why) => {
                complain(&format!("xtask: {why}"));
                ExitCode::from(2)
            }
        };
    }
    // Count each file and let it go, per `design@transcript@one-file-in-memory`: every project's
    // files together do not fit in memory.
    let mut rows = KindRows::new();
    let mut cuts = Vec::new();
    let mut finish = |corpus: &mut Corpus| {
        count_last_file(corpus, &mut rows);
        for s in corpus.last_sessions() {
            thin(&mut s.entries, &mut cuts, &|_| false);
            for agent in &mut s.subagents {
                thin(&mut agent.entries, &mut cuts, &|_| false);
            }
        }
        for agent in &mut corpus.unattached {
            thin(&mut agent.entries, &mut cuts, &|_| false);
        }
        corpus.release_last_lines();
    };
    let read = transcript_dir().and_then(|dir| {
        let found = project_files(&dir, None)?;
        let mut corpus = Corpus::read_each(&dir, &found.files, Children::All, &mut finish);
        corpus.note_left_out(found);
        Ok(corpus)
    });
    let corpus = match read {
        Ok(corpus) => corpus,
        Err(why) => {
            complain(&format!("xtask: {why}"));
            return ExitCode::from(2);
        }
    };
    for (object, text) in corpus.inventory.header_lines("files read") {
        say(&format!(
            "{}\n",
            if json { object.to_string() } else { text }
        ));
    }
    print_rows(&rows, json)
}

fn print_rows(
    rows: &std::collections::BTreeMap<(&str, String), crate::kinds::KindRow>,
    json: bool,
) -> ExitCode {
    for ((place, kind), row) in rows {
        let versions: Vec<&str> = row.versions.iter().map(String::as_str).collect();
        let line = if json {
            serde_json::json!({
                "place": place,
                "kind": kind,
                "lines": row.count,
                "versions": versions,
                "keys": row.keys,
            })
            .to_string()
        } else {
            let keys: Vec<String> = row.keys.iter().map(|(k, n)| format!("{k} {n}")).collect();
            format!(
                "{place} {kind}: {} lines; versions {}; keys {}",
                row.count,
                if versions.is_empty() {
                    "none".to_string()
                } else {
                    versions.join(", ")
                },
                keys.join(", ")
            )
        };
        say(&format!("{line}\n"));
    }
    if rows.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

use crate::reader::codex::store as codex;

/// Count nested discriminants and key names only. Include incomplete
/// lines and child sessions, even when the parent is unavailable.
pub(crate) fn codex_kinds(
    home: &std::path::Path,
) -> Result<std::collections::BTreeMap<(&'static str, String), crate::kinds::KindRow>, String> {
    use crate::kinds::KindRow;
    use std::collections::BTreeMap;
    let mut rows: BTreeMap<_, KindRow> = BTreeMap::new();
    for path in codex::files(home)?.ok_or("no Codex history store")? {
        let mut version = None;
        let mut place = "codex-unknown";
        for (index, record) in codex::records(&path)?.enumerate() {
            let Some(v) = record? else {
                rows.entry((place, "(not JSON)".to_string()))
                    .or_default()
                    .count += 1;
                continue;
            };
            let mut kind = v["type"].as_str().unwrap_or("(unknown)").to_string();
            let payload = &v["payload"];
            if index == 0 && kind == "session_meta" {
                version = payload["cli_version"].as_str().map(str::to_string);
                place = if payload["parent_thread_id"].is_string()
                    || payload["source"].get("subagent").is_some()
                {
                    "codex-child"
                } else {
                    "codex-top"
                };
            }
            if matches!(kind.as_str(), "event_msg" | "response_item") {
                for key in ["type", "role"] {
                    if let Some(sub) = payload[key].as_str() {
                        kind.push(' ');
                        kind.push_str(sub);
                    }
                }
                if let Some(sub) = payload["item"]["type"].as_str() {
                    kind.push(' ');
                    kind.push_str(sub);
                }
            }
            let row = rows.entry((place, kind)).or_default();
            row.count += 1;
            if let Some(v) = &version {
                row.versions.insert(v.clone());
            }
            for (prefix, object) in [("", &v), ("payload.", payload), ("item.", &payload["item"])] {
                if let Some(obj) = object.as_object() {
                    for k in obj.keys() {
                        *row.keys.entry(format!("{prefix}{k}")).or_default() += 1;
                    }
                }
            }
        }
    }
    Ok(rows)
}
