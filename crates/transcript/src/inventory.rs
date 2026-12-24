//! What a run read and did not recognise, for the header. The sets hold the values of the format
//! that the reader knows, each used or ignored on purpose. The survey counts every value outside
//! them, per `design@transcript@transcript-format-tolerated-and-reported`.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::reader::claude::{
    is_copied_message, origin_kind, parent_last_uuid, str_field, File, Raw, FORK_CONTEXT_TYPE,
};

/// The metadata types the harness writes beside the chain, ignored on purpose: none carries a
/// message.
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
    // In five December 2026 review sessions all 47 call-started rows repeated
    // the id, name and input of an assistant tool_use. They add no result.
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
    // Measured over the 930 lines of this type in the transcripts of one machine, 2026-11-11: each
    // holds `type`, `accountUuid`, `organizationUuid` and `sessionId` alone, the account that owns
    // the session and no message.
    "session-owner",
    // The four below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-11-30, harness 2.1.314 to 2.1.332; none carries a `version`, which the
    // inventory prints as "versions none". `agent-name`, 867 lines, holds `agentName` and
    // `sessionId`, the name the session's agent was given.
    "agent-name",
    // `custom-title`, 867 lines, holds `customTitle` and `sessionId`, the session's title.
    "custom-title",
    // `data-flow-records`, 17072 lines, 621 of them in subagent files, holds `v`, `sessionId`, a
    // `snapshot` on 10, and `records`, a list of objects each with an `event_id` and a `tool_name`:
    // no message text.
    "data-flow-records",
    // `derived-from` holds `v`, `sessionId` and `sessions`, a list naming the session this one came
    // from, with `type`, `id` and `via`: `clear`, `compact`, `fork`, `resume`, `subprocess` or
    // `launch`. A fork is read by `fork_boundaries`.
    "derived-from",
    // The two below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-12-05, 4964 files read, harness 2.1.316 to 2.1.337; neither carries a
    // `version`. `api-request-route`, 1052 lines in 20 files, none a subagent file, holds
    // `provider` and `credential` beside `type` and `sessionId`, on every line `provider`
    // "anthropic" and `credential` "login": the route of the session's API requests, no message.
    "api-request-route",
    // `data-flow-incomplete`, 2 lines in one file, holds `v`, `sessionId` and `codes`, on both
    // lines `codes` [9]: no message text.
    "data-flow-incomplete",
    // The two below, written where a session enters a worktree, measured with
    // `cargo x transcript-kinds` over every project's files of one machine, 2026-12-07, 5546 files
    // read, harness 2.1.316 to 2.1.337; neither carries a `version`. `relocated`, 124 lines, holds
    // `relocatedCwd`, on every line a path, and `sessionId`: no message text.
    "relocated",
    // `worktree-state`, 125 lines, holds `worktreeSession` and `sessionId`; `worktreeSession` is
    // null on 100 lines, and on the others an object of paths, the worktree's name and branch, the
    // session's id and flags: no message text.
    "worktree-state",
];

/// The `system` subtypes: `local_command`, `compact_boundary` and the two of a model's refusal are
/// used, the others ignored.
const KNOWN_SYSTEM_SUBTYPES: &[&str] = &[
    "turn_duration",
    "compact_boundary",
    "scheduled_task_fire",
    "informational",
    "local_command",
    "model_refusal_no_fallback",
    "bridge_status",
    // Classed on the one line its issue quoted, of the 3 it counted in a cloud session of harness
    // 2.1.312, which shows `hookCount`, `hookInfos` (a hook's command and its duration) and
    // `hookErrors`, and elides the rest: a hook's report, with no message of the owner or of the
    // session, which is an assumption over that line alone. On 2026-11-14, no transcript of the
    // owner's machine, harness 2.1.306 to 2.1.322, held one: the only such line under its
    // `~/.claude/projects` is a copy of the quoted line, in a tool result an earlier session saved.
    "stop_hook_summary",
    // Classed on the 6 lines of this type in the transcripts of one machine, 2026-11-14, harness
    // 2.1.321: each a report of an API call the harness retried, `level` `error`, with `error`,
    // `retryAttempt`, `maxRetries` and `retryInMs`, and no message of the owner or of the session.
    "api_error",
    // One line, harness 2.1.347: the harness gave the turn to another model after a refusal.
    "model_refusal_fallback",
];

/// The `attachment.type` values: `queued_command` is used, the others ignored on purpose.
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
    // Classed on the one line its issue quoted, of a cloud session of harness 2.1.312, with no file
    // of the machine the reader was measured on holding one: a reminder the harness injects, with
    // no message of the owner or of the session, which is an assumption over that line alone.
    "task_reminder",
    // The two below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-11-30, one line each, `renderedRole` `system`: a system reminder the harness
    // adds, with no message of the owner, whose words sit on the owner's own line. `plan_mode_exit`,
    // harness 2.1.332, holds `planExists` and `planFilePath`, rendered as the reminder that plan
    // mode was left.
    "plan_mode_exit",
    // `pdf_reference`, harness 2.1.328, holds `filename`, `displayPath`, `fileSize` and
    // `pageCount`, naming a PDF the owner attached.
    "pdf_reference",
    // The three below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-12-07, 5546 files read, harness 2.1.337 alone. `dynamic_skill`, 6 lines, each
    // in a subagent's file, holds `skillDir`, `displayPath` and `skillNames`, a skills directory
    // under a worktree of the project and its skills, `renderedRole` `system`: the system reminder
    // that names those skills as discovered, with no message of the owner or of the session.
    "dynamic_skill",
    // `workflow_size_guideline_change`, 8 lines, none in a subagent's file, holds `size`, on every
    // line "large", `renderedRole` `system`: the system reminder that the session's workflow size
    // guideline changed, with no message of the owner or of the session.
    "workflow_size_guideline_change",
    // `session_cron_carry` holds `tasks`, an empty list, and `wakeup`, the `prompt`,
    // `scheduledFor` and `reason` of a wakeup an earlier session scheduled, with no `rendered`:
    // the prompt is a copy of the input of that session's call of `ScheduleWakeup`, which its own
    // file holds, so the line delivers no message. `tasks` was empty on all 10 lines of the machine
    // on 2026-12-24. What a non-empty one holds is not known.
    "session_cron_carry",
    // `routine_fire`, one line, 2026-12-24, harness 2.1.354, holds `firedAt` and `triggerId`: the
    // notice that a scheduled task fired. The text it sends is on the next line, which is labelled.
    "routine_fire",
    // The two below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-12-14, 5312 files read, harness 2.1.337, each read whole with a `python3 -I`
    // script. `agent_ask_notice`, 2 lines, none in a subagent's file, holds `lines`, a list of
    // texts, the harness's notice that a subagent waits for a permission or that none waits, and
    // `open`, a list of tool-use ids: a notice the harness adds, with no message of the owner or of
    // an agent.
    "agent_ask_notice",
    // `critical_system_reminder` holds `content` and `onlyAsSystemMessage`: a notice the harness
    // adds, such as the time a tool took or that a background event is no word of the user.
    "critical_system_reminder",
    // The three below, seen on 2026-12-24. `budget_usd`, 137 lines, harness 2.1.354, holds the
    // numbers `used`, `total` and `remaining`.
    "budget_usd",
    // `auto_mode_exit`, harness 2.1.346, holds three flags, and `auto_mode_rules` the `text` of a
    // notice of the harness about its automatic check of tool calls.
    "auto_mode_exit",
    "auto_mode_rules",
];

/// The `origin.kind` values: `human` is the owner, the others are injected.
pub(crate) const KNOWN_ORIGIN_KINDS: &[&str] =
    &["human", "peer", "task-notification", "coordinator"];

/// The content item types of an `assistant` line.
const KNOWN_ASSISTANT_ITEMS: &[&str] = &["text", "tool_use", "thinking"];

/// The content item types of a `user` line. `image`, measured with `cargo x transcript-kinds` on
/// 2026-12-14, 1 line, harness 2.1.337, an image the owner pasted, its `source` the base64 of a
/// PNG, beside a `text` item that names it `[Image #1]`: ignored on purpose, its bytes being no
/// text a session reads.
const KNOWN_USER_ITEMS: &[&str] = &["text", "tool_result", "image"];

/// What the header does with something the reader met, per
/// `design@transcript@transcript-format-tolerated-and-reported`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Weight {
    /// Counted in one line with the others: a new kind that holds no text.
    Counted,
    /// Named with its place: the file has a hole or an end the reader expects now and then.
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

/// What a run read and did not recognise, for the header.
#[derive(Default)]
pub(crate) struct Inventory {
    pub(crate) files: usize,
    pub(crate) versions: BTreeSet<String>,
    /// Keyed by category and value.
    pub(crate) unknown: BTreeMap<(String, String), Met>,
    pub(crate) unlabelled: usize,
    pub(crate) malformed: Vec<String>,
    /// Each file or store that could not be read, with the reason.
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

/// Evidence retained on the entry so a session filter also selects notices.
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
    Uncertain,
}

impl Cut {
    /// The object `--json` prints in the header.
    pub(crate) fn object(&self) -> Value {
        let at = &self.at;
        match &self.evidence {
            CutEvidence::Marker { chars, whole_in } => {
                json!({"header":"cut","at":at,"chars":chars,"whole_in":whole_in})
            }
            CutEvidence::Persisted { size, path } => {
                json!({"header":"cut","at":at,"size":size,"whole_in":path})
            }
            CutEvidence::Uncertain => json!({"header":"possible-cut","at":at}),
        }
    }

    /// The note `show` prints with the text that was cut.
    pub(crate) fn note(&self) -> String {
        match &self.evidence {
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
            CutEvidence::Uncertain => {
                "(possibly cut by the harness, or it quotes the mark of a cut)".to_string()
            }
        }
    }
}

impl Inventory {
    /// Count a top-level file that a run over one project leaves out, since its first chain line,
    /// at `line`, holds no `cwd`: a value the reader does not know, so a gap.
    pub(crate) fn note_no_cwd(&mut self, name: &str, line: usize) {
        self.note_unknown("first chain line", "no cwd", format!("{name}:{line}"));
    }

    /// Note something that could hide a message or its author.
    pub(crate) fn note_unknown(&mut self, category: &str, value: &str, at: String) {
        self.note(category, value, at, Weight::Reported);
    }

    /// Note a kind of line the reader does not know, by what its `content` could hold.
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

    /// Count an `origin` the labels cannot read: a `kind` outside the known set, an object with no
    /// `kind`, or a value that is no object, named by its JSON so the value a release wrote shows.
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

    /// The header's lines, each as the JSON object `--json` prints and the text otherwise: what was
    /// read, what was not recognised with the request to report it, then what else the reader met.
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

    /// Whether the header asks for a gap to be reported.
    fn has_gap(&self) -> bool {
        self.unknown.values().any(|m| m.weight == Weight::Reported)
            || self.unlabelled > 0
            || !self.malformed.is_empty()
    }

    /// Count one file's lines against the known sets. Every line is counted, chain or not, so a
    /// value outside a set is reported whatever session it sits in.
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
                    // The shapes the labels read: a `user` line's content a string or a list, an
                    // `assistant` line's a list, each `text` item with its `text`. Another shape
                    // would print as nothing, so it is counted.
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
                    // Only a subagent file's first such line is shown, by `fork_context`; one
                    // elsewhere would be read by nothing, so it is reported, and so is a shape the
                    // entry cannot print.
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
