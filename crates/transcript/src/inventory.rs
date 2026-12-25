//! What the reader met and did not know, for the header, per
//! `design@transcript@transcript-format-tolerated-and-reported`.
//!
//! A value in one of the `KNOWN_` sets is no longer reported as new. Before you add one, measure
//! its lines with `cargo x transcript-kinds` and find out whether they hold a message. If they do
//! and no other line has it, the reader has to print it, which `Labelling::label` does for the
//! types in `CHAIN_TYPES` alone. Otherwise the message is lost, and nothing says so.
//!
//! The notes on single values come from one machine in November and December 2026, with harness
//! 2.1.306 to 2.1.354, unless they say otherwise. They tell what the lines held, since a release
//! can put more into them.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::reader::claude::{
    is_copied_message, origin_kind, parent_last_uuid, str_field, File, Raw, FORK_CONTEXT_TYPE,
};

/// The types of the lines beside the chain. None is printed. `last-prompt`, `queue-operation` and
/// `api-request-blob` hold copies of messages. In 60 sessions of December 2026, everything that a
/// person had typed in the first two was in the chain too. A notification that only the
/// `queue-operation` of a main file seems to hold went to an agent, whose own file has it.
const KNOWN_METADATA_TYPES: &[&str] = &[
    "api-request",
    "api-request-blob",
    "api-request-shape",
    "last-prompt",
    "atis-latch",
    "mode",
    "permission-mode",
    "ai-title",
    "queue-operation",
    // It repeats the id, name and input of an agent's `tool_use` and adds no result, as all 47
    // lines of five sessions did.
    "call-started",
    "pr-link",
    "file-history-delta",
    "file-history-snapshot",
    "cost-state",
    "artifact-autoreact-ledger",
    "artifact-comment-monitor",
    "frame-link",
    "bridge-session",
    "tools-used",
    // The account and the organization that own the session.
    "session-owner",
    // The name given to the agent of the session.
    "agent-name",
    // The title of the session.
    "custom-title",
    // `records` lists ids of events and names of tools.
    "data-flow-records",
    // Names the session this one came from, with `via` such as `fork`. `fork_boundaries` reads it.
    "derived-from",
    // The `provider` of the API requests and the kind of `credential`.
    "api-request-route",
    // `codes`, a list of numbers. Two lines seen.
    "data-flow-incomplete",
    // `relocatedCwd`, a path, written when a session enters a worktree.
    "relocated",
    // The paths, name and branch of the worktree that a session entered, or null.
    "worktree-state",
];

/// The subtypes of `system` lines. `Labelling::label` prints `local_command`, `compact_boundary`
/// and the two of a model's refusal.
const KNOWN_SYSTEM_SUBTYPES: &[&str] = &[
    "turn_duration",
    "compact_boundary",
    "scheduled_task_fire",
    "informational",
    "local_command",
    "model_refusal_no_fallback",
    "bridge_status",
    // Known from a part of one line alone, which an issue quoted from a cloud session of harness
    // 2.1.312. It held the commands of hooks with their duration, and errors.
    "stop_hook_summary",
    // A call of the API that the harness tried again, with the error. Six lines seen, of harness
    // 2.1.321.
    "api_error",
    // The harness gave the turn to another model after a refusal. One line seen, of harness
    // 2.1.347.
    "model_refusal_fallback",
];

/// The types of attachments. `Labelling::label` prints `queued_command` alone.
const KNOWN_ATTACHMENT_TYPES: &[&str] = &[
    "total_tokens_reminder",
    "deferred_tools_record",
    "prompt_snapshot",
    "environment",
    "queued_command",
    "date",
    "instructions",
    "model",
    "session_context",
    "credential_org",
    "mcp_instructions_delta",
    "remote_session_change",
    "skill_listing",
    "auto_mode",
    "silent_turn_reminder",
    "deferred_tools_delta",
    "agent_listing_delta",
    "edited_text_file",
    "nested_memory",
    "command_permissions",
    "read_truncation_notice",
    "structured_output",
    "hook_success",
    "hook_additional_context",
    "file",
    "task_status",
    "compact_file_reference",
    "invoked_skills",
    "hook_system_message",
    "thinking_drop",
    // A reminder of the harness. Known from one line alone, which an issue quoted from a cloud
    // session of harness 2.1.312.
    "task_reminder",
    // The harness says that plan mode was left, and names the plan's file. One line seen.
    "plan_mode_exit",
    // The name, size and number of pages of a PDF that the owner attached. One line seen.
    "pdf_reference",
    // The harness names the skills it found in a directory.
    "dynamic_skill",
    // The harness says that the guideline for the size of workflows changed.
    "workflow_size_guideline_change",
    // The prompt of a wakeup that an earlier session scheduled, which that session's file holds in
    // its call of `ScheduleWakeup`. `tasks` was empty on all 10 lines seen, so we do not know what
    // it can hold.
    "session_cron_carry",
    // The harness says that a scheduled task fired. The text of the task is on the next line, which
    // is labelled.
    "routine_fire",
    // The harness says which agents wait for a permission. Two lines seen.
    "agent_ask_notice",
    // A notice of the harness, such as the time that a tool took.
    "critical_system_reminder",
    // Three numbers, `used`, `total` and `remaining`.
    "budget_usd",
    // This one holds three flags, and `auto_mode_rules` the text of a notice about the automatic
    // check of tool calls.
    "auto_mode_exit",
    "auto_mode_rules",
];

/// The values of `origin.kind`. `human` is the owner, and the labels call every other one injected.
/// A new one that can hold the owner's words needs a branch in `Labelling`. For any other, see
/// `Label::Injected`.
pub(crate) const KNOWN_ORIGIN_KINDS: &[&str] =
    &["human", "peer", "task-notification", "coordinator"];

/// The types of the items in an `assistant` line. `thinking` is not printed.
const KNOWN_ASSISTANT_ITEMS: &[&str] = &["text", "tool_use", "thinking"];

/// The types of the items in a `user` line. An `image` is not printed. On the one line seen, a
/// `text` beside it named it `[Image #1]`.
const KNOWN_USER_ITEMS: &[&str] = &["text", "tool_result", "image"];

/// What the header does with something that the reader met. The order counts. If one kind is met
/// with two weights, the greater one stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Weight {
    /// Counted in one line with the others: a new kind that holds no text.
    Counted,
    /// Named with its place: a hole that a file has now and then, such as a call without a result.
    Named,
    /// Named, with the request to report it: it could hide a message or its author.
    Reported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Met {
    pub(crate) count: usize,
    /// The first location, `file:line`.
    pub(crate) first: String,
    pub(crate) weight: Weight,
}

/// What a run read, and what it did not recognise.
#[derive(Default)]
pub(crate) struct Inventory {
    pub(crate) files: usize,
    pub(crate) versions: BTreeSet<String>,
    /// Keyed by category and value.
    pub(crate) unknown: BTreeMap<(String, String), Met>,
    pub(crate) unlabelled: usize,
    pub(crate) malformed: Vec<String>,
    /// Each file, directory or store that could not be read, with the reason.
    pub(crate) unreadable: Vec<(String, String)>,
    pub(crate) repeated_uuids: usize,
}

/// Whether a value the reader does not know could hold a message: a text of several words, or
/// anything under a name the harness gives to messages. It errs towards yes.
pub(crate) fn could_hold_a_message(value: &Value) -> bool {
    let empty = |v: &Value| match v {
        Value::String(s) => s.trim().is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => true,
    };
    match value {
        Value::String(s) => s.split_whitespace().nth(1).is_some(),
        Value::Array(items) => items.iter().any(could_hold_a_message),
        Value::Object(fields) => fields.iter().any(|(k, v)| match k.as_str() {
            "message" | "content" | "text" | "prompt" => !empty(v),
            // A directory can have a space in its name.
            "cwd" => false,
            _ => could_hold_a_message(v),
        }),
        _ => false,
    }
}

/// A text that the harness cut. It stays with its entry, so that choosing sessions chooses the
/// notices too.
#[derive(Clone, Debug)]
pub(crate) struct Cut {
    pub(crate) at: String,
    pub(crate) evidence: CutEvidence,
}

#[derive(Clone, Debug)]
pub(crate) enum CutEvidence {
    Marker {
        chars: String,
        whole_in: Option<String>,
    },
    Persisted {
        size: String,
        path: String,
    },
    /// Codex left out the middle. `tokens` is its count for the whole.
    Middle {
        tokens: String,
    },
    Uncertain,
}

impl Cut {
    /// The object that `--json` prints in the header.
    pub(crate) fn object(&self) -> Value {
        let at = &self.at;
        match &self.evidence {
            CutEvidence::Marker { chars, whole_in } => {
                json!({"header":"cut","at":at,"chars":chars,"whole_in":whole_in})
            }
            CutEvidence::Persisted { size, path } => {
                json!({"header":"cut","at":at,"size":size,"whole_in":path})
            }
            CutEvidence::Middle { tokens } => {
                json!({"header":"cut","at":at,"original_tokens":tokens})
            }
            CutEvidence::Uncertain => json!({"header":"possible-cut","at":at}),
        }
    }

    /// The note `show` prints above the lines `shown` of the text that was cut. `None` where they
    /// hold Codex's own warning. It can stand below them, since other output can come first.
    pub(crate) fn note(&self, shown: &[&str]) -> Option<String> {
        Some(match &self.evidence {
            CutEvidence::Marker {
                chars,
                whole_in: Some(path),
            } => format!(
                "(cut by the harness: {chars} chars not in the transcript, the whole in {path})"
            ),
            CutEvidence::Marker { chars, .. } => format!(
                "(cut by the harness: {chars} chars not in the transcript, and no file named)"
            ),
            CutEvidence::Persisted { size, path } => {
                format!("(cut by the harness: a preview of {size}, saved to {path})")
            }
            CutEvidence::Middle { tokens } => {
                let warning = format!("(original token count: {tokens})");
                if shown.iter().any(|line| line.contains(&warning)) {
                    return None;
                }
                format!("(cut by the harness: the original had {tokens} tokens)")
            }
            CutEvidence::Uncertain => {
                "(possibly cut by the harness, or it quotes the mark of a cut)".to_string()
            }
        })
    }
}

impl Inventory {
    /// Note a main file whose first chain line, at `line`, has no `cwd`. A run over one project
    /// leaves it out.
    pub(crate) fn note_no_cwd(&mut self, name: &str, line: usize) {
        self.note_unknown("first chain line", "no cwd", format!("{name}:{line}"));
    }

    /// Note something that could hide a message or its author.
    pub(crate) fn note_unknown(&mut self, category: &str, value: &str, at: String) {
        self.note(category, value, at, Weight::Reported);
    }

    /// Note a kind of line that the reader does not know. It is reported if `content` could hold a
    /// message.
    pub(crate) fn note_kind(&mut self, category: &str, value: &str, at: String, content: &Value) {
        let weight = if could_hold_a_message(content) {
            Weight::Reported
        } else {
            Weight::Counted
        };
        self.note(category, value, at, weight);
    }

    pub(crate) fn note(&mut self, category: &str, value: &str, at: String, weight: Weight) {
        self.add(
            (category.to_string(), value.to_string()),
            Met {
                count: 1,
                first: at,
                weight,
            },
        );
    }

    fn add(&mut self, key: (String, String), met: Met) {
        match self.unknown.entry(key) {
            Entry::Vacant(slot) => {
                slot.insert(met);
            }
            Entry::Occupied(mut slot) => {
                let slot = slot.get_mut();
                slot.count += met.count;
                // Point at the line that asks for the report.
                if met.weight > slot.weight {
                    (slot.weight, slot.first) = (met.weight, met.first);
                }
            }
        }
    }

    /// Add what another reading found.
    pub(crate) fn merge(&mut self, other: &Inventory) {
        self.files += other.files;
        self.versions.extend(other.versions.iter().cloned());
        self.malformed.extend(other.malformed.iter().cloned());
        self.unreadable.extend(other.unreadable.iter().cloned());
        self.unlabelled += other.unlabelled;
        self.repeated_uuids += other.repeated_uuids;
        for (key, met) in &other.unknown {
            self.add(key.clone(), met.clone());
        }
    }

    /// The last line of a file, half written.
    pub(crate) fn note_unfinished(&mut self, at: String) {
        let value = "as in a session still being written";
        self.note("unfinished last line", value, at, Weight::Named);
    }

    /// Note an `origin` that the labels cannot read. One that is no object is named by its JSON, so
    /// that the report shows what a release wrote.
    fn note_origin(&mut self, field: &str, origin: Option<&Value>, at: &str) {
        match origin {
            None => {}
            Some(Value::Object(_)) => {
                let kind = origin_kind(origin).expect("an object gives a kind");
                if !KNOWN_ORIGIN_KINDS.contains(&kind) {
                    self.note_unknown(&format!("{field}.kind"), kind, at.to_string());
                }
            }
            Some(other) => {
                self.note_unknown(field, &format!("not an object: {other}"), at.to_string())
            }
        }
    }

    /// The lines of the header, each as the object for `--json` and as text. The request to report
    /// speaks of what stands above it, so it has to follow all that it covers.
    pub(crate) fn header_lines(&self, scope: &str) -> Vec<(Value, String)> {
        let versions: Vec<&str> = self.versions.iter().map(String::as_str).collect();
        let shown = if versions.is_empty() {
            "none".to_string()
        } else {
            versions.join(", ")
        };
        let mut lines = vec![(
            json!({"header": "read", "scope": scope, "files": self.files, "versions": versions}),
            format!("# {scope}: {}; harness versions: {shown}", self.files),
        )];
        for (name, reason) in &self.unreadable {
            lines.push((
                json!({"header": "unreadable", "file": name, "reason": reason}),
                format!("# could not be read, so nothing below comes from it: {name}: {reason}"),
            ));
        }
        let of = |weight: Weight| self.unknown.iter().filter(move |(_, m)| m.weight == weight);
        for ((category, value), met) in of(Weight::Reported) {
            let (count, at) = (met.count, &met.first);
            lines.push((
                json!({"header": "unrecognised", "category": category, "value": value, "count": count, "first": at}),
                format!("# unrecognised {category} {value:?}: {count}, first at {at}"),
            ));
        }
        if self.unlabelled > 0 {
            lines.push((
                json!({"header": "unlabelled", "count": self.unlabelled}),
                format!("# unlabelled lines: {}", self.unlabelled),
            ));
        }
        for at in &self.malformed {
            lines.push((
                json!({"header": "not-json", "at": at}),
                format!("# not JSON: {at}"),
            ));
        }
        if self.has_gap() {
            let gap =
                "each unrecognised value, unlabelled line and line that is no JSON above is a gap \
                 of this command, which could hide a message: report it as a finding on the checker \
                 in the retrospective";
            lines.push((json!({"header": "gap", "text": gap}), format!("# {gap}")));
        }
        for ((category, value), met) in of(Weight::Named) {
            let (count, at) = (met.count, &met.first);
            lines.push((
                json!({"header": "note", "category": category, "value": value, "count": count, "first": at}),
                format!("# {category}, {value}: {count}, first at {at}"),
            ));
        }
        if self.repeated_uuids > 0 {
            lines.push((
                json!({"header": "repeated-uuid", "count": self.repeated_uuids}),
                format!(
                    "# lines skipped for a repeated uuid: {}",
                    self.repeated_uuids
                ),
            ));
        }
        let (kinds, rows): (Vec<Value>, Vec<String>) = of(Weight::Counted)
            .map(|((category, value), met)| {
                (
                    json!({"category": category, "value": value, "count": met.count, "first": met.first}),
                    format!("{category} {value} {}", met.count),
                )
            })
            .unzip();
        if !rows.is_empty() {
            lines.push((
                json!({"header": "new-kinds", "kinds": kinds}),
                format!(
                    "# new kinds of line without a text, nothing to report: {}",
                    rows.join(", ")
                ),
            ));
        }
        lines
    }

    /// Whether the header asks for a report. Keep it in step with what [`Inventory::header_lines`]
    /// puts above the request.
    fn has_gap(&self) -> bool {
        self.unknown.values().any(|m| m.weight == Weight::Reported)
            || self.unlabelled > 0
            || !self.malformed.is_empty()
    }

    /// Count the lines of a file and note each value outside the known sets, in whichever session
    /// it is.
    pub(crate) fn survey(&mut self, file: &File, name: &str, in_subagent: bool) {
        self.files += 1;
        let mut forks_seen = 0;
        for (i, raw) in file.lines.iter().enumerate() {
            let at = format!("{name}:{}", i + 1);
            let value = match raw {
                Raw::Json(value) => value,
                Raw::Malformed => {
                    self.malformed.push(at);
                    continue;
                }
                Raw::Unfinished => {
                    self.note_unfinished(at);
                    continue;
                }
                Raw::Blank => continue,
            };
            if let Some(version) = str_field(value, "version") {
                self.versions.insert(version.to_string());
            }
            let Some(kind) = str_field(value, "type") else {
                self.note_unknown("type", "(none)", at);
                continue;
            };
            match kind {
                "user" | "assistant" => {
                    let known: &[&str] = if kind == "user" {
                        KNOWN_USER_ITEMS
                    } else {
                        KNOWN_ASSISTANT_ITEMS
                    };
                    // The labels read these shapes alone. Nothing would be printed of another one.
                    match value.get("message").and_then(|m| m.get("content")) {
                        Some(Value::Array(items)) => {
                            for item in items {
                                let item_type = str_field(item, "type").unwrap_or("(none)");
                                if !known.contains(&item_type) {
                                    self.note_unknown(
                                        &format!("{kind} content item"),
                                        item_type,
                                        at.clone(),
                                    );
                                } else if item_type == "text" && str_field(item, "text").is_none() {
                                    self.note_unknown(
                                        &format!("{kind} content item shape"),
                                        "text with no text",
                                        at.clone(),
                                    );
                                }
                            }
                        }
                        Some(Value::String(_)) if kind == "user" => {}
                        _ => self.note_unknown(
                            &format!("{kind} content shape"),
                            "neither a list nor a string the line takes",
                            at.clone(),
                        ),
                    }
                    if kind == "user" {
                        self.note_origin("origin", value.get("origin"), &at);
                    }
                }
                "attachment" => {
                    let attachment = value.get("attachment");
                    let attachment_type = attachment
                        .and_then(|a| str_field(a, "type"))
                        .unwrap_or("(none)");
                    if !KNOWN_ATTACHMENT_TYPES.contains(&attachment_type) {
                        self.note_kind(
                            "attachment.type",
                            attachment_type,
                            at.clone(),
                            attachment.unwrap_or(value),
                        );
                    }
                    if attachment_type == "queued_command" {
                        if !attachment.is_some_and(is_copied_message) {
                            self.note_origin(
                                "attachment.origin",
                                attachment.and_then(|a| a.get("origin")),
                                &at,
                            );
                        }
                        if attachment.and_then(|a| a.get("prompt")).is_none() {
                            self.note_unknown("queued_command shape", "no prompt", at.clone());
                        }
                    }
                }
                "system" => {
                    let subtype = str_field(value, "subtype").unwrap_or("(none)");
                    if !KNOWN_SYSTEM_SUBTYPES.contains(&subtype) {
                        self.note_kind("system subtype", subtype, at.clone(), value);
                    }
                }
                FORK_CONTEXT_TYPE => {
                    // `fork_context` reads the first such line of an agent's file and no other.
                    if !in_subagent {
                        self.note_unknown("fork-context-ref place", "outside a subagent file", at);
                    } else if forks_seen > 0 {
                        self.note_unknown(
                            "fork-context-ref place",
                            "not the first in its file",
                            at,
                        );
                    } else if parent_last_uuid(value).is_none() {
                        self.note_unknown("fork-context-ref shape", "no parentLastUuid", at);
                    } else if value
                        .get("contextLength")
                        .is_some_and(|n| n.as_u64().is_none())
                    {
                        self.note_unknown(
                            "fork-context-ref shape",
                            "contextLength not a count",
                            at,
                        );
                    }
                    forks_seen += 1;
                }
                other if KNOWN_METADATA_TYPES.contains(&other) => {}
                other => self.note_kind("type", other, at, value),
            }
        }
    }
}
