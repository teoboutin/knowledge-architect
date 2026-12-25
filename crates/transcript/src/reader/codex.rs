//! Reads the session files of Codex. Completed items give the conversation and the outcome of
//! commands. `response_item` records give the calls with their results, and what other agents sent.
//! See `design@transcript@codex-history-source`.
#[path = "codex/store.rs"]
pub(crate) mod store;

use super::{Entry, Label, Session, ToolEvent};
use crate::inventory::{Cut, CutEvidence, Inventory, Weight};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

pub(crate) struct Thread {
    pub(crate) session: Session,
    pub(crate) parent: Option<String>,
    pub(crate) inventory: Inventory,
}

fn field<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v[k].as_str().filter(|s| !s.is_empty())
}

/// The text of a message or a result. Where a piece holds none, such as an image, an `Err` with the
/// text of the others. An encrypted piece is passed over.
fn content(value: &Value) -> Result<String, String> {
    if let Some(text) = value.as_str() {
        return Ok(text.to_owned());
    }
    let Some(pieces) = value.as_array() else {
        return Err(String::new());
    };
    let mut result = String::new();
    let mut whole = true;
    for piece in pieces {
        match piece["text"].as_str() {
            Some(text) => result.push_str(text),
            None => whole &= field(piece, "type") == Some("encrypted_content"),
        }
    }
    if whole {
        Ok(result)
    } else {
        Err(result)
    }
}

/// The warning with which Codex opens a piece of a result that it shortened, per
/// `grounding@harnesses@texts-cut-from-a-session`.
static CUT_WARNING: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"Warning: truncated output \(original token count: (\d+)\)")
        .expect("the pattern parses")
});

/// Where Codex shortened a tool's result. Look at each piece by itself, since the piece before the
/// shortened one gives the running time. Further inside a piece, the warning can come from a script
/// that printed a shortened result as JSON, or from a file that quotes one.
fn cuts(output: &Value) -> Vec<CutEvidence> {
    let whole = output.as_str().into_iter();
    let pieces = output.as_array().into_iter().flatten();
    whole
        .chain(pieces.filter_map(|piece| piece["text"].as_str()))
        .filter_map(|text| {
            let found = CUT_WARNING.captures(text)?;
            Some(if text.starts_with(&found[0]) {
                CutEvidence::Middle {
                    tokens: found[1].to_owned(),
                }
            } else {
                CutEvidence::Uncertain
            })
        })
        .collect()
}

/// Some fields of an item, one to a line. A string is written as it is, since the escapes of JSON
/// would hide a path from the redaction.
fn fields(item: &Value, keys: &[&str]) -> String {
    keys.iter()
        .filter_map(|k| {
            let v = item.get(k)?;
            let text = match v {
                Value::String(s) => s.clone(),
                Value::Array(values) => values
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" "),
                Value::Bool(_) | Value::Number(_) => v.to_string(),
                _ => return None,
            };
            Some(format!("{k} {text}"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

struct Decoder {
    thread: Thread,
    interactive: bool,
    child: bool,
    /// Whether the agent's own work has begun.
    started: bool,
    completed: HashSet<String>,
    /// The calls that have no result yet, by id, with the tool's name and the line.
    pending: BTreeMap<String, (String, usize)>,
    previous: Option<u64>,
}

impl Decoder {
    fn at(&self, line: usize) -> String {
        format!("{}:{line}", self.thread.session.file)
    }

    /// Note something that could hide a message or its author.
    fn gap(&mut self, line: usize, reason: &str) {
        let at = self.at(line);
        self.thread.inventory.note_unknown("Codex", reason, at);
    }

    /// Note a hole in the record, such as a call still running.
    fn hole(&mut self, line: usize, reason: &str) {
        let at = self.at(line);
        let inventory = &mut self.thread.inventory;
        inventory.note("Codex", reason, at, Weight::Named);
    }

    fn new_kind(&mut self, line: usize, category: &str, kind: &str, content: &Value) {
        let at = self.at(line);
        let inventory = &mut self.thread.inventory;
        inventory.note_kind(category, kind, at, content);
    }

    fn observe(&mut self, line: usize, v: &Value) {
        if let Some(n) = v["ordinal"].as_u64() {
            match self.previous {
                // Read the line all the same. Leaving it out could hide the owner's words.
                Some(prev) if n <= prev => self.hole(
                    line,
                    "line out of order or repeated, shown where the file has it",
                ),
                Some(prev) if n != prev + 1 => self.hole(line, "missing ordinal"),
                _ => {}
            }
            self.previous = self.previous.max(Some(n));
        }
        let p = &v["payload"];
        let timestamp = field(v, "timestamp").unwrap_or_default();
        if !timestamp.is_empty() {
            self.thread.session.last_timestamp = timestamp.to_string();
        }
        let outer = field(v, "type").unwrap_or("");
        let kind = field(p, "type").unwrap_or("");
        if outer == "event_msg"
            && field(p, "thread_id").is_some_and(|id| id != self.thread.session.session_id)
        {
            self.gap(line, "foreign thread event");
            return;
        }
        if outer == "event_msg" && kind == "task_started" {
            self.started = true;
            return;
        }
        // The file of an agent can open with what its parent did before. The agent did none of it.
        if !self.started && self.child {
            return;
        }
        let decoded = match outer {
            "event_msg" if kind == "item_completed" => self.item(line, &p["item"]),
            "event_msg" if kind == "turn_aborted" => Some((
                Label::Injected("turn-aborted".into()),
                field(p, "reason").unwrap_or("turn aborted").into(),
                None,
            )),
            "event_msg"
                if matches!(
                    kind,
                    "task_complete" | "token_count" | "thread_settings_applied"
                ) =>
            {
                None
            }
            "response_item" => self.response(line, kind, p),
            "turn_context" => {
                if let Some(cwd) = field(p, "cwd") {
                    if !self.thread.session.cwds.iter().any(|c| c == cwd) {
                        self.thread.session.cwds.push(cwd.to_owned());
                    }
                }
                None
            }
            // These are passed over without a word.
            "world_state"
            | "token_usage_record"
            | "inter_agent_communication_metadata"
            | "compacted" => None,
            _ => {
                let name = format!("{outer} {kind}");
                self.new_kind(line, "Codex record", name.trim_end(), p);
                None
            }
        };
        if let Some((label, text, tool_use_id)) = decoded {
            let item = if outer == "event_msg" && kind == "item_completed" {
                &p["item"]
            } else {
                p
            };
            let evidence = super::Evidence::from_label(
                field(item, "role").or_else(|| field(item, "type")),
                &label,
            );
            let at = self.at(line);
            let cuts = match &label {
                // A completed item has no `output` here. We have seen none with the warning.
                Label::Tool(_, ToolEvent::Result { .. }) => cuts(&p["output"]),
                _ => Vec::new(),
            };
            self.thread.session.entries.push(Entry {
                evidence,
                line,
                event_id: field(&p["item"], "id")
                    .or_else(|| field(p, "id"))
                    .map(str::to_string),
                label,
                owner_note: None,
                other_file: None,
                text,
                tool_use_id,
                timestamp: timestamp.to_owned(),
                cuts: cuts
                    .into_iter()
                    .map(|evidence| Cut {
                        at: at.clone(),
                        evidence,
                    })
                    .collect(),
            });
        }
    }

    fn item(&mut self, line: usize, item: &Value) -> Option<(Label, String, Option<String>)> {
        let kind = field(item, "type").unwrap_or("");
        if kind == "Reasoning" {
            return None;
        }
        if let Some(id) = field(item, "id") {
            // A message with other content is no repetition, even under the same id.
            if !self.completed.insert(format!("{id} {}", item["content"])) {
                self.hole(line, "repeated item, shown once");
                return None;
            }
        }
        let label = match kind {
            "UserMessage" if self.interactive => Label::Owner,
            "UserMessage" if self.child => Label::Dispatch,
            "UserMessage" => Label::Unattributed,
            "AgentMessage" => Label::Agent,
            "ContextCompaction" => {
                self.thread.session.compactions += 1;
                return Some((
                    Label::Injected("compact-boundary".into()),
                    "context compacted".into(),
                    None,
                ));
            }
            // One tool call can run several commands. Each has its own id and outcome.
            "CommandExecution" => {
                let error = item["exit_code"].as_i64().map(|n| n != 0);
                let body = fields(
                    item,
                    &["command", "cwd", "status", "exit_code", "aggregated_output"],
                );
                return Some((
                    Label::Tool("command".into(), ToolEvent::Result { is_error: error }),
                    body,
                    field(item, "id").map(str::to_string),
                ));
            }
            "SubAgentActivity" => {
                return Some((
                    Label::Injected("child-activity".into()),
                    fields(item, &["kind", "agent_thread_id", "agent_path"]),
                    None,
                ))
            }
            "CollabAgentToolCall" | "Extension" | "FileChange" | "McpToolCall" => {
                let name = field(item, "tool")
                    .or_else(|| field(item, "kind"))
                    .unwrap_or(kind);
                let mut body = fields(
                    item,
                    &[
                        "server",
                        "tool",
                        "kind",
                        "query",
                        "status",
                        "receiver_thread_ids",
                    ],
                );
                for key in [
                    "arguments",
                    "input",
                    "result",
                    "output",
                    "error",
                    // The last three are those of a `FileChange`.
                    "changes",
                    "stdout",
                    "stderr",
                ] {
                    if let Some(value) = item.get(key) {
                        body.push_str(&format!(
                            "\n{key} {}",
                            value
                                .as_str()
                                .map_or_else(|| value.to_string(), str::to_owned)
                        ));
                    }
                }
                let error = match field(item, "status") {
                    Some("failed") => Some(true),
                    Some("completed") => Some(false),
                    _ => None,
                };
                return Some((
                    Label::Tool(name.into(), ToolEvent::Result { is_error: error }),
                    body,
                    field(item, "id").map(str::to_string),
                ));
            }
            _ => {
                self.new_kind(line, "Codex item", kind, item);
                return None;
            }
        };
        let text = content(&item["content"]).unwrap_or_else(|readable| {
            self.gap(line, "message with a part that is no text");
            readable
        });
        Some((label, text, None))
    }

    fn response(
        &mut self,
        line: usize,
        kind: &str,
        p: &Value,
    ) -> Option<(Label, String, Option<String>)> {
        match kind {
            "function_call" | "custom_tool_call" => {
                let name = field(p, "name").unwrap_or("unknown").to_string();
                let id = field(p, "call_id").map(str::to_string);
                if let Some(id) = &id {
                    if self
                        .pending
                        .insert(id.clone(), (name.clone(), line))
                        .is_some()
                    {
                        self.hole(line, "repeated call");
                    }
                } else {
                    self.hole(line, "call without id");
                }
                let args = field(p, "arguments")
                    .or_else(|| field(p, "input"))
                    .unwrap_or("");
                Some((
                    Label::Tool(name.clone(), ToolEvent::Call),
                    format!("{name} {args}"),
                    id,
                ))
            }
            "function_call_output" | "custom_tool_call_output" => {
                let id = field(p, "call_id").map(str::to_string);
                let name = match id.as_ref().and_then(|k| self.pending.remove(k)) {
                    Some((name, _)) => name,
                    None => {
                        self.hole(line, "result without call");
                        String::new()
                    }
                };
                let text = content(&p["output"]).unwrap_or_else(|readable| {
                    self.gap(line, "result with a part that is no text");
                    readable
                });
                Some((
                    Label::Tool(
                        name,
                        ToolEvent::Result {
                            is_error: p["is_error"].as_bool(),
                        },
                    ),
                    text,
                    id,
                ))
            }
            "agent_message" => {
                let label = if self.child {
                    Label::Dispatch
                } else {
                    Label::Injected("peer".into())
                };
                let text = content(&p["content"]).unwrap_or_else(|readable| {
                    self.gap(line, "agent message with a part that is no text");
                    readable
                });
                Some((label, text, None))
            }
            // Completed items give the conversation. These also hold the environment and what an
            // agent inherited.
            "message" | "reasoning" | "configuration_update" | "additional_tools" => None,
            _ => {
                self.new_kind(line, "Codex response", kind, p);
                None
            }
        }
    }
}

/// Read the thread in a file. `None` if `keep` refuses the directory where it started.
pub(crate) fn read(
    path: &Path,
    home: &Path,
    keep: impl FnOnce(&str) -> bool,
) -> Result<Option<Thread>, String> {
    let mut records = store::records(path)?;
    let first = records
        .next()
        .transpose()?
        .flatten()
        .ok_or("missing Codex metadata")?;
    if field(&first, "type") != Some("session_meta") {
        return Err("missing Codex metadata".into());
    }
    let meta = &first["payload"];
    let cwd = field(meta, "cwd").ok_or("missing Codex directory")?;
    if !keep(cwd) {
        return Ok(None);
    }
    let id = field(meta, "id").ok_or("missing Codex id")?;
    let parent = field(meta, "parent_thread_id").map(str::to_string);
    // With any other source a program may have written the prompts.
    let interactive = parent.is_none() && matches!(field(meta, "source"), Some("cli" | "vscode"));
    let first_timestamp = field(meta, "timestamp")
        .or_else(|| field(&first, "timestamp"))
        .unwrap_or("")
        .to_string();
    let session = Session {
        session_id: id.to_string(),
        handle: format!("codex:{id}"),
        file: path
            .strip_prefix(home)
            .unwrap_or(path)
            .display()
            .to_string(),
        first_timestamp: first_timestamp.clone(),
        last_timestamp: first_timestamp,
        branches: field(&meta["git"], "branch")
            .map(str::to_string)
            .into_iter()
            .collect(),
        cwds: vec![cwd.to_string()],
        ..Default::default()
    };
    let mut inventory = Inventory {
        files: 1,
        ..Default::default()
    };
    if let Some(version) = field(meta, "cli_version") {
        inventory.versions.insert(version.to_owned());
    }
    if parent.is_none() && meta["source"].get("subagent").is_some() {
        inventory.note_unknown("Codex", "child without parent", session.file.clone());
    }
    let mut decoder = Decoder {
        thread: Thread {
            session,
            parent,
            inventory,
        },
        interactive,
        child: meta["parent_thread_id"].is_string() || meta["source"].get("subagent").is_some(),
        started: false,
        completed: HashSet::new(),
        pending: BTreeMap::new(),
        previous: first["ordinal"].as_u64(),
    };
    let mut count = 1;
    for (i, record) in records.enumerate() {
        count = i + 2;
        match record? {
            Some(v) => decoder.observe(i + 2, &v),
            None => decoder.thread.inventory.malformed.push(format!(
                "{}:{}",
                decoder.thread.session.file,
                i + 2
            )),
        }
    }
    for (_, (_, line)) in std::mem::take(&mut decoder.pending) {
        decoder.hole(line, "call without recorded result");
    }
    let last = decoder.at(count);
    let malformed = &decoder.thread.inventory.malformed;
    if malformed.last() == Some(&last) && !store::ends_with_a_line_break(path) {
        decoder.thread.inventory.malformed.pop();
        decoder.thread.inventory.note_unfinished(last);
    }
    if decoder.child && !decoder.started {
        decoder.gap(1, "child without task boundary");
    }
    Ok(Some(decoder.thread))
}
