//! The inventory of what a run read and did not recognise, for the header: the sets of values of the
//! transcripts' format the reader knows, each used or ignored on purpose, and the survey that counts
//! every value outside them, per `design@transcript@transcript-format-tolerated-and-reported`.
//!
//! A module apart from the reader's labelling for two reasons: the reader's file had grown past
//! what a session reads whole in one pass, and the known sets change apart from the labelling,
//! since each value of the format classed on the inventory adds to a known set alone, as the
//! classing of `session-owner` and of `api_error` did.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::reader::claude::{
    origin_kind, parent_last_uuid, str_field, File, Raw, FORK_CONTEXT_TYPE,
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
    // `derived-from`, 9 lines, holds `v`, `sessionId` and `sessions`, a list naming the session a
    // `/clear` derived this one from, with `type`, `id` and `via`.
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

/// The `system` subtypes: `local_command`, `compact_boundary` and `model_refusal_no_fallback` are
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
    // `session_cron_carry`, 1 line, holds `tasks`, an empty list on it, and `wakeup`, the `prompt`,
    // `scheduledFor` and `reason` of a wakeup an earlier session scheduled, with no `rendered`:
    // the prompt is a copy of the input of that session's call of `ScheduleWakeup`, which its own
    // file holds, so the line delivers no message. What a non-empty `tasks` holds is not measured.
    "session_cron_carry",
    // The two below, measured with `cargo x transcript-kinds` over every project's files of one
    // machine, 2026-12-14, 5312 files read, harness 2.1.337, each read whole with a `python3 -I`
    // script. `agent_ask_notice`, 2 lines, none in a subagent's file, holds `lines`, a list of
    // texts, the harness's notice that a subagent waits for a permission or that none waits, and
    // `open`, a list of tool-use ids: a notice the harness adds, with no message of the owner or of
    // an agent.
    "agent_ask_notice",
    // `critical_system_reminder`, 1 line, in a subagent's file, holds `content`, the harness's
    // notice of the time that passed between a tool call and its result, and
    // `onlyAsSystemMessage`, `true`: a reminder the harness adds, with no message of the owner.
    "critical_system_reminder",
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

/// What a run read and did not recognise, for the header.
#[derive(Default)]
pub(crate) struct Inventory {
    pub(crate) files: usize,
    pub(crate) versions: BTreeSet<String>,
    /// `(category, value)` to its count and its first location, `file:line`.
    pub(crate) unknown: BTreeMap<(String, String), (usize, String)>,
    pub(crate) unlabelled: usize,
    pub(crate) malformed: Vec<String>,
    /// Individual locations retained for incremental reads of a single source.
    pub(crate) unknown_lines: Vec<(String, String, usize)>,
    pub(crate) repeated_uuids: usize,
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
    fn notice(&self) -> (Value, String) {
        let at = &self.at;
        match &self.evidence {
            CutEvidence::Marker { chars, whole_in } => {
                let location = whole_in.as_ref().map_or_else(
                    || "and no file named".to_string(),
                    |path| format!("the whole in {path}"),
                );
                (json!({"header":"cut","at":at,"chars":chars,"whole_in":whole_in}),
                format!("# cut by the harness: {at}, {chars} chars not in the transcript, {location}"))
            }
            CutEvidence::Persisted { size, path } => (
                json!({"header":"cut","at":at,"size":size,"whole_in":path}),
                format!("# cut by the harness: {at}, preview of {size}, saved to {path}"),
            ),
            CutEvidence::Uncertain => (
                json!({"header":"possible-cut","at":at}),
                format!("# possible cut: {at}, output may quote a marker"),
            ),
        }
    }
}

impl Inventory {
    /// Count a top-level file that a run over one project leaves out, since its first chain line,
    /// at `line`, holds no `cwd`: a value the reader does not know, so a gap.
    pub(crate) fn note_no_cwd(&mut self, name: &str, line: usize) {
        self.note_unknown("first chain line", "no cwd", format!("{name}:{line}"));
    }

    pub(crate) fn note_unknown(&mut self, category: &str, value: &str, at: String) {
        if let Some(line) = at.rsplit_once(':').and_then(|(_, n)| n.parse().ok()) {
            self.unknown_lines
                .push((category.into(), value.into(), line));
        }
        let slot = self
            .unknown
            .entry((category.to_string(), value.to_string()))
            .or_insert((0, at));
        slot.0 += 1;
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
    /// read, each value not recognised, each text the harness cut, and, where any gap is named,
    /// the request to report it.
    pub(crate) fn header_lines<'a>(
        &self,
        cuts: impl Iterator<Item = &'a Cut>,
    ) -> Vec<(Value, String)> {
        let versions: Vec<&str> = self.versions.iter().map(String::as_str).collect();
        let mut lines: Vec<(serde_json::Value, String)> = vec![(
            json!({"header": "read", "files": self.files, "versions": versions}),
            format!(
                "# files read: {}; harness versions: {}",
                self.files,
                if versions.is_empty() {
                    "none".to_string()
                } else {
                    versions.join(", ")
                }
            ),
        )];
        for ((category, value), (count, at)) in &self.unknown {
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
        if self.repeated_uuids > 0 {
            lines.push((
                json!({"header": "repeated-uuid", "count": self.repeated_uuids}),
                format!(
                    "# lines skipped for a repeated uuid: {}",
                    self.repeated_uuids
                ),
            ));
        }
        lines.extend(cuts.map(Cut::notice));
        if self.has_gap() {
            // The repeated uuids above are no gap, so the request names what it covers.
            let gap =
                "each unrecognised value, unlabelled line and line that is no JSON above is a gap \
                   of this command: report it as a finding on the checker in the retrospective";
            lines.push((json!({"header": "gap", "text": gap}), format!("# {gap}")));
        }
        lines
    }

    /// Whether the header ends with the line asking for the gap to be reported.
    pub(crate) fn has_gap(&self) -> bool {
        !self.unknown.is_empty() || self.unlabelled > 0 || !self.malformed.is_empty()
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
                        self.note_unknown("attachment.type", attachment_type, at.clone());
                    }
                    if attachment_type == "queued_command" {
                        self.note_origin(
                            "attachment.origin",
                            attachment.and_then(|a| a.get("origin")),
                            &at,
                        );
                        if attachment.and_then(|a| a.get("prompt")).is_none() {
                            self.note_unknown("queued_command shape", "no prompt", at.clone());
                        }
                    }
                }
                "system" => {
                    let subtype = str_field(value, "subtype").unwrap_or("(none)");
                    if !KNOWN_SYSTEM_SUBTYPES.contains(&subtype) {
                        self.note_unknown("system subtype", subtype, at.clone());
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
                other => self.note_unknown("type", other, at),
            }
        }
    }
}
