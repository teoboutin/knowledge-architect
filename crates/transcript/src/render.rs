//! Print the answer of a command and choose the exit code, per `design@cli@exit-code-ladder`. The
//! commands themselves print nothing, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`.
//!
//! The output can change at any time, its JSON included, per
//! `design@knowledge-architect@printed-output-internal-unless-named`.

use std::process::ExitCode;

use serde_json::{json, Value};

use crate::answer::{
    Answer, Conversation, CutCount, Found, Lines, NoLine, NoSession, Row, Sessions,
};
use crate::command::{cut, Project};
use crate::inventory::Inventory;
use crate::output::write;
use crate::reader::{Child, Entry, Label, ToolEvent};
use crate::redact::Redaction;

/// How an answer is printed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Form {
    /// One JSON object per line, the header first. Its form can change in any release.
    pub json: bool,
    /// Print long injected and tool texts of `show` whole. JSON always has them whole.
    pub full: bool,
}

/// Without `--full`, an injected or tool text with more lines than this prints its first
/// [`HEAD_LINES`]. Nobody measured which numbers suit a reader.
const CUT_ABOVE: usize = 40;
const HEAD_LINES: usize = 5;
/// How many characters `search` keeps of a line that matches.
const SEARCH_EXCERPT: usize = 200;

/// What the count of files in the header covers.
const FILES_READ: &str = "files read";
const FILES_OF_THE_SESSION: &str = "files of the session";

/// Print an answer. Returns exit 1 if no session or line was found.
///
/// If stdout cannot be written, as when nobody reads it any more, this ends the process with exit 2.
pub fn print(answer: Answer, form: Form) -> ExitCode {
    let found = answer.found();
    write(&text(answer, form));
    ExitCode::from(u8::from(!found))
}

/// The text that [`print()`] prints.
#[must_use]
pub fn text(answer: Answer, form: Form) -> String {
    let mut page = Page {
        text: String::new(),
        json: form.json,
        redaction: answer.redaction,
    };
    match answer.found {
        Found::Sessions(list) => sessions(&mut page, &list),
        Found::Conversation(shown) => conversation(&mut page, &shown, form.full),
        Found::Lines(found) => lines(&mut page, &found),
        Found::NoSession(none) => no_session(&mut page, &none),
        Found::NoLine(none) => no_line(&mut page, &none),
    }
    page.close()
}

/// The output so far. Whatever comes from a transcript or from the machine goes through its methods,
/// which redact it if `show` was asked to. Text pushed another way would print private data.
struct Page {
    text: String,
    json: bool,
    redaction: Option<Redaction>,
}

impl Page {
    fn line(&mut self, line: &str) {
        match &mut self.redaction {
            Some(r) => self.text.push_str(&r.text(line)),
            None => self.text.push_str(line),
        }
        self.text.push('\n');
    }

    /// A JSON object. Its strings are redacted before they are serialised, since the escapes of JSON
    /// hide a path.
    fn object(&mut self, object: Value) {
        let object = match &mut self.redaction {
            Some(r) => r.value(object),
            None => object,
        };
        self.text.push_str(&format!("{object}\n"));
    }

    /// The object with `--json`, and the line without.
    fn either(&mut self, object: Value, line: &str) {
        if self.json {
            self.object(object);
        } else {
            self.line(line);
        }
    }

    /// The whole text. After a redaction it ends with what was replaced and what was not looked for.
    fn close(mut self) -> String {
        if let Some(r) = &self.redaction {
            let (object, lines) = r.closing();
            let closing = if self.json {
                object.to_string()
            } else {
                lines.join("\n")
            };
            self.text.push_str(&closing);
            self.text.push('\n');
        }
        self.text
    }
}

fn sessions(page: &mut Page, list: &Sessions) {
    name_project(page, list.project.as_ref());
    header(page, &list.inventory, FILES_READ);
    count_cuts(page, &list.cuts);
    nothing_found(page, "no session matches", &list.hints);
    let (shown, found, agent_runs) = (list.rows.len(), list.found, list.agent_runs);
    if page.json {
        page.object(
            json!({ "header": "sessions", "shown": shown, "found": found, "agent_runs_left_out": agent_runs }),
        );
    } else {
        if agent_runs > 0 {
            page.line(&format!(
                "# left out: {agent_runs} sessions without a message from the owner; --agent-runs \
                 shows them"
            ));
        }
        if shown < found {
            page.line(&format!(
                "# the {shown} most recent of {found} sessions; --limit N or --limit all shows \
                 more, --before DATE older ones, and --containing TEXT finds one by the owner's \
                 words"
            ));
        }
    }
    for s in &list.rows {
        page.either(row_json(s), &row_text(s));
    }
}

fn row_json(s: &Row) -> Value {
    let mut row = json!({
        "session": s.handle,
        "session_id": s.session_id,
        "file": s.file,
        "started": s.started,
        "ended": s.ended,
        "branches": s.branches,
        "owner_lines": s.owner_lines,
        "compactions": s.compactions,
        "subagents": s.subagents,
        "first_owner_message": s.first_owner_message,
    });
    if let Some(parent) = &s.forked_from {
        row["forked_from"] = json!(parent);
    }
    if let Some(child) = &s.continued_by {
        row["continued_by"] = json!(child);
    }
    row
}

fn row_text(s: &Row) -> String {
    let mut links = String::new();
    if let Some(parent) = &s.forked_from {
        links.push_str(&format!("  forked from {parent}"));
    }
    if let Some(child) = &s.continued_by {
        links.push_str(&format!("  continued by {child}"));
    }
    format!(
        "{}  {}  {}  {}  owner {}  compactions {}  subagents {}{links}  {}",
        s.handle,
        clock(&s.started),
        clock(&s.ended),
        s.branches.join(", "),
        s.owner_lines,
        s.compactions,
        s.subagents,
        s.first_owner_message
    )
}

fn conversation(page: &mut Page, shown: &Conversation, full: bool) {
    header(page, &shown.inventory, FILES_OF_THE_SESSION);
    show_cuts(page, shown);
    if !page.json {
        page.line(&match &shown.agent {
            Some(agent) => agent_title(&shown.handle, agent),
            None => format!("# session {}: {}", shown.handle, shown.file),
        });
    }
    let mut imitations = 0;
    for e in &shown.entries {
        imitations += entry(page, &shown.handle, e, full);
    }
    for agent in &shown.agents {
        let tag = format!("{}/{}", shown.handle, agent.agent_id);
        page.either(
            json!({
                "subagent": tag,
                "agent_type": agent.agent_type,
                "description": agent.description,
                "file": agent.file,
            }),
            &agent_title(&tag, agent),
        );
        for e in &agent.entries {
            imitations += entry(page, &tag, e, full);
        }
    }
    let left_out = &shown.left_out;
    if !left_out.is_empty() {
        let rows: Vec<String> = left_out.iter().map(|(k, n)| format!("{k} {n}")).collect();
        page.either(
            json!({ "left_out": left_out }),
            &format!("# left out by --conversation: {}", rows.join(", ")),
        );
    }
    if imitations > 0 {
        page.line(&format!(
            "# lines of a text that look like the heading of an entry: {imitations}, each printed \
             after `> `, which the original does not have"
        ));
    }
}

fn lines(page: &mut Page, found: &Lines) {
    name_project(page, found.project.as_ref());
    let scope = if found.in_one_session {
        FILES_OF_THE_SESSION
    } else {
        FILES_READ
    };
    header(page, &found.inventory, scope);
    count_cuts(page, &found.cuts);
    for hit in &found.hits {
        let e = &hit.entry;
        if page.json {
            page.object(event_json(&hit.handle, e));
        } else {
            page.line(&format!(
                "{} L{} {}  {}",
                hit.handle,
                e.line,
                e.label_and_note(),
                cut(&e.text, SEARCH_EXCERPT)
            ));
        }
    }
    nothing_found(page, "no line matches", &found.hints);
}

fn no_session(page: &mut Page, none: &NoSession) {
    name_project(page, none.project.as_ref());
    header(page, &none.inventory, FILES_READ);
    page.either(
        json!({ "result": "no-session", "message": none.message }),
        &none.message,
    );
}

fn no_line(page: &mut Page, none: &NoLine) {
    header(page, &none.inventory, FILES_OF_THE_SESSION);
    if none.by_text {
        let hint = "--from and --to read what the owner typed, with its upper and lower case. \
                    `search` finds the number of any other line, for --from-line and --to-line";
        nothing_found(page, "no line to start or end at", &[hint.to_string()]);
    }
    page.either(
        json!({ "result": "no-line", "message": none.message }),
        &none.message,
    );
}

/// Say what an empty answer leaves open. Readers took one to mean that nobody had said it. Without a
/// hint the answer is not empty.
fn nothing_found(page: &mut Page, what: &str, hints: &[String]) {
    if hints.is_empty() {
        return;
    }
    if page.json {
        page.object(json!({ "header": "nothing-found", "text": what, "hints": hints }));
        return;
    }
    page.line(&format!("# {what}"));
    for hint in hints {
        page.line(&format!("# - {hint}"));
    }
}

/// Say which directory was taken for the project where no manifest declares one. In the wrong
/// directory an empty answer would otherwise read as if the project had no such session.
fn name_project(page: &mut Page, project: Option<&Project>) {
    let (found_by, explained) = match project {
        None | Some(Project::Declared(_)) => return,
        Some(Project::WorkTree(_)) => ("git", "a Git repository, with its worktrees"),
        Some(Project::Directory(_)) => ("directory", "the current directory, in no Git work tree"),
    };
    let root = project.map(|p| p.root().display().to_string());
    let root = root.unwrap_or_default();
    page.either(
        json!({ "header": "project", "root": root, "found_by": found_by }),
        &format!("# project: {root} ({explained})"),
    );
}

/// What was read, and what was not recognised.
fn header(page: &mut Page, inventory: &Inventory, scope: &str) {
    for (object, text) in inventory.header_lines(scope) {
        page.either(object, &text);
    }
}

/// The cuts of many sessions as one count, since a line for each would bury the rows.
fn count_cuts(page: &mut Page, cuts: &CutCount) {
    let CutCount { texts, sessions } = cuts;
    if *texts > 0 {
        page.either(
            json!({ "header": "cuts", "texts": texts, "sessions": sessions }),
            &format!(
                "# cut by the harness, or possibly: {texts} texts in {sessions} sessions; `show` marks each"
            ),
        );
    }
}

/// How many texts the harness cut. Each one printed has a note of its own. Naming the others here
/// would bury a short range.
fn show_cuts(page: &mut Page, shown: &Conversation) {
    let agents = shown.agents.iter().flat_map(|a| &a.entries);
    let below = || {
        shown
            .entries
            .iter()
            .chain(agents.clone())
            .flat_map(|e| &e.cuts)
    };
    let elsewhere = shown.cuts_elsewhere;
    if page.json {
        for cut in below() {
            page.object(cut.object());
        }
        if elsewhere > 0 {
            page.object(json!({ "header": "cuts-not-shown", "count": elsewhere }));
        }
        return;
    }
    let below = below().count();
    if elsewhere + below > 0 {
        page.line(&format!(
            "# cut by the harness, or possibly: {below} of the texts below, each marked, and {elsewhere} \
             not shown here, such as results that --tools prints"
        ));
    }
}

fn agent_title(tag: &str, agent: &Child) -> String {
    format!(
        "# subagent {tag}: {} — {} ({})",
        agent.agent_type, agent.description, agent.file
    )
}

fn event_json(tag: &str, e: &Entry) -> Value {
    let mut row = json!({
        "session":tag, "line":e.line, "label":e.label.display(),
        "actor":e.evidence.actor,"recorded_role":e.evidence.role,
        "timestamp":e.timestamp, "text":e.text,
    });
    if let Some(id) = &e.event_id {
        row["event_id"] = json!(id);
    }
    if let Some(note) = &e.owner_note {
        row["owner_note"] = json!(note);
    }
    if let Some(file) = &e.other_file {
        row["file"] = json!(file);
    }
    if let Label::Tool(_, event) = e.label {
        row["tool_id"] = json!(e.tool_use_id);
        match event {
            ToolEvent::Call => row["direction"] = json!("call"),
            ToolEvent::Result { is_error } => {
                row["direction"] = json!("result");
                row["is_error"] = json!(is_error);
            }
        }
    }
    row
}

/// A line of a text that has the shape of the title that [`entry`] writes. Change the two
/// together.
static HEADING: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?m)^\[(?:\S+ )?L\d+ .+ \d{4}-\d\d-\d\d \d\d:\d\d\]\r?$")
        .expect("the pattern parses")
});

/// Add one entry. Returns how many lines of its text look like the title of another entry. Each
/// of them is printed after `> `, or a reader would take what follows for the words of somebody
/// else, per `design@transcript@conversation-view`.
fn entry(page: &mut Page, tag: &str, e: &Entry, full: bool) -> usize {
    if page.json {
        page.object(event_json(tag, e));
        return 0;
    }
    // The line of an agent carries its id, so that a quotation is not taken for the session's own.
    let agent = tag
        .split_once('/')
        .map(|(_, id)| format!("{id} "))
        .unwrap_or_default();
    let title = format!(
        "[{agent}L{} {} {}]",
        e.line,
        e.label_and_note(),
        clock(&e.timestamp)
    );
    page.line(&title);
    let text = HEADING.replace_all(&e.text, "> $0");
    let lines: Vec<&str> = text.lines().collect();
    let shorten = !full && !e.label.never_cut() && lines.len() > CUT_ABOVE;
    let shown = &lines[..if shorten { HEAD_LINES } else { lines.len() }];
    for note in e.cuts.iter().filter_map(|cut| cut.note(shown)) {
        page.line(&note);
    }
    if shorten {
        // One by one, so that the closing count leaves out what was not printed.
        for line in shown {
            page.line(line);
        }
        page.text.push_str(&format!(
            "({} lines omitted; --full prints them)\n",
            lines.len() - HEAD_LINES
        ));
    } else {
        page.line(&text);
    }
    page.text.push('\n');
    let printed = e.text.lines().take(shown.len());
    printed.filter(|line| HEADING.is_match(line)).count()
}

/// `2026-10-25T15:36:05.195Z` as `2026-10-25 15:36`.
fn clock(timestamp: &str) -> String {
    match (timestamp.get(..10), timestamp.get(11..16)) {
        (Some(date), Some(time)) => format!("{date} {time}"),
        _ => timestamp.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::claude::{Children, Corpus};

    /// A call without a result must not look successful. Neither must a result that does not say
    /// whether it failed.
    #[test]
    fn action_evidence() {
        let dir = tempfile::TempDir::with_prefix("klarch-transcript-").unwrap();
        let path = dir.path().join("test.jsonl");
        std::fs::write(&path,concat!(
            r#"{"type":"assistant","uuid":"a","sessionId":"s","message":{"content":[{"type":"tool_use","id":"1","name":"Read"},{"type":"tool_use","id":"2","name":"Read"},{"type":"tool_use","id":"3","name":"Read"}]}}"#, "\n",
            r#"{"type":"user","uuid":"b","parentUuid":"a","sessionId":"s","message":{"content":[{"type":"tool_result","tool_use_id":"2","is_error":true,"content":"failed"},{"type":"tool_result","tool_use_id":"1","content":"partial"}]}}"#
        )).unwrap();
        let corpus = Corpus::read(dir.path(), &[path], Children::Skip);
        let rows: Vec<_> = corpus.sessions[0]
            .entries
            .iter()
            .map(|e| event_json("s", e))
            .collect();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[2]["tool_id"], "3");
        assert_eq!(rows[2]["direction"], "call");
        assert!(rows[2].get("is_error").is_none());
        assert_eq!(rows[3]["tool_id"], "2");
        assert_eq!(rows[3]["direction"], "result");
        assert_eq!(rows[3]["is_error"], true);
        assert_eq!(rows[4]["tool_id"], "1");
        assert_eq!(rows[4].get("is_error"), Some(&Value::Null));
    }
}
