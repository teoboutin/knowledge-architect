//! `transcript`: Claude Code and Codex sessions, listed, shown and searched.
//!
//! The reader is `crate::reader`; this module picks the files a
//! verb reads, and prints. Its output, the JSON of `--json` included, is internal, per
//! `design@knowledge-architect@printed-output-internal-unless-named` and
//! `design@transcript@transcript-query-verbs`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

use crate::inventory::Inventory;
use crate::output::outln;
use crate::reader::claude::{project_files, transcript_dir, Corpus};
use crate::reader::{Entry, Label, Session, ToolEvent};
mod history;
mod review;
use crate::redact::Redaction;
use history::{History, Keep};
pub use review::{review_evidence, ReviewEvidence, ReviewSource};

/// The roles a kept line can carry, which `SearchOptions::roles` takes.
pub const ROLES: [&str; 12] = [
    "owner",
    "owner-answer",
    "owner-queued",
    "owner-command",
    "owner-interrupt",
    "owner-shell",
    "agent",
    "dispatch",
    "injected",
    "tool",
    "unattributed",
    "unlabelled",
];

/// A verb of `transcript`.
#[derive(Clone, Debug)]
pub enum TranscriptVerb {
    /// The sessions of the project, one row each, the most recently active first.
    List(ListOptions),
    /// One session's kept lines, in file order, each with its line number and its label.
    Show(ShowOptions),
    /// Every kept line whose text matches a regular expression, one line each.
    Search(SearchOptions),
}

/// What `transcript list` lists.
#[derive(Clone, Debug, Default)]
pub struct ListOptions {
    /// Keep a session one of whose lines carries this git branch.
    pub branch: Option<String>,
    /// With `branch`, every current or historical feature path supplied by the caller.
    /// A session with a `cwd` inside any of them is kept too. A session that moved there by
    /// `cd` may carry another branch, per `design@transcript@branch-sessions-by-git-branch-or-worktree`.
    pub branch_worktrees: Vec<PathBuf>,
    /// Keep a session holding a line the owner typed whose text contains this.
    pub containing: Option<String>,
    /// Keep a session whose last line is on or after this date, `YYYY-MM-DD`, in UTC; a value that
    /// is no day of the calendar is refused, per [`check_since`].
    pub since: Option<String>,
    /// Keep a session whose last line is before this date, as `since` reads one.
    pub before: Option<String>,
    /// Print at most this many of the sessions kept, and say how many there are; every one where
    /// `None`.
    pub limit: Option<usize>,
    /// Print the sessions without a message from the owner too, such as runs an agent started. They
    /// are counted otherwise. A session holding a line of unknown author is never left out.
    pub agent_runs: bool,
    /// Read the sessions of every project, not only this one's.
    pub all_projects: bool,
    /// One JSON object per line, the header first, a form that is internal, per
    /// `design@knowledge-architect@printed-output-internal-unless-named`.
    pub json: bool,
}

/// What `transcript show` shows.
#[derive(Clone, Debug, Default)]
pub struct ShowOptions {
    /// A session's handle, as `list` prints it, or a prefix of a `sessionId` that names one session.
    pub session: String,
    /// Where the session starts printing; from its first line where `None`.
    pub from: Option<ShowFrom>,
    /// Where the session's lines stop printing; at its last kept line where `None`. The attached
    /// subagent files print after the session's end, whole.
    pub to: Option<ShowTo>,
    /// Print each attached subagent file after the session.
    pub subagents: bool,
    /// Keep tool calls and tool results.
    pub tools: bool,
    /// Leave out the texts the harness or another agent inserted. After the lines printed, count
    /// them by label, and count the tool lines where `tools` is off. A line whose author the reader could not place stays.
    pub conversation: bool,
    /// Print injected and tool texts whole.
    pub full: bool,
    /// Resolve the session among the sessions of every project.
    pub all_projects: bool,
    /// One JSON object per line, the header first, a form that is internal, per
    /// `design@knowledge-architect@printed-output-internal-unless-named`.
    pub json: bool,
    /// Replace the machine's private data in every string printed, the header, the session's and
    /// the subagents' lines and a refusal's message included: the project's roots,
    /// including the main checkout and verified live linked worktrees, with `<project>`.
    /// This covers aliases under an absolute `TMPDIR`, the Windows temporary directory
    /// and Unix `/var` and `/tmp` when resolved to a known root, even with `--all-projects`.
    /// Under the opt-in
    /// `paths-outside-project` of `redact.toml`, every other path of two components or more with
    /// `<outside the project>`; the home directory with `~`; another user's home with `<home>`;
    /// the user name as a whole path segment with `<user>`; each e-mail address with `<email>`;
    /// each term of `redact.toml` with `<redacted>`; and the hostname, as a whole word, with
    /// `<host>`. The counts of the replacements, one per row, print last. `from` and `to` still
    /// match the text before the redaction, per `design@transcript@from-and-to-match-the-raw-text`.
    ///
    /// The run then reads, before it prints anything, `HOME`, or on Windows `USERPROFILE`, for the
    /// home directory; `USER`, or on Windows `USERNAME`, for the user name; the hostname; and the
    /// file `redact.toml`, under `$XDG_CONFIG_HOME/knowledge-architect`, or
    /// `~/.config/knowledge-architect` where that is unset, empty or relative, and on Windows
    /// under `%APPDATA%\knowledge-architect`. It fails, as the `# Errors` of [`transcript`] list,
    /// where the home directory or, on Windows, `APPDATA` is unset or empty, and where the file
    /// cannot be read or is refused; a missing file holds no terms and leaves the opt-in off.
    pub redact: bool,
}

/// Where `transcript show` starts: one value, so a start by text and a start by line number cannot
/// both be asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShowFrom {
    /// The first line the owner typed whose text contains this.
    Text(String),
    /// The first kept line of the session's file whose number, as `show` and `search` print it, is
    /// this or above: a start at a line the owner did not type, such as the agent's.
    Line(usize),
}

/// Where `transcript show` ends: one value, so an end by text and an end by line number cannot both
/// be asked for. It bounds the session's own lines, from the first line printed: a subagent's lines
/// are numbered in their own file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShowTo {
    /// After the first line the owner typed whose text contains this, the first line printed
    /// excluded, so a start and an end by the same words end at the next line that holds them.
    Text(String),
    /// After the last kept line of the session's file whose number, as `show` and `search` print
    /// it, is this or below.
    Line(usize),
}

/// What `transcript search` searches.
#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    /// A regular expression, in the syntax of the `regex` crate.
    pub pattern: String,
    /// Keep lines of these roles, each one of [`ROLES`]; another is refused, since it would keep
    /// nothing and read as an answer about the project. The role `tool` keeps the tool lines, as
    /// `tools` does.
    pub roles: Vec<String>,
    /// Keep the calls of this tool and their results.
    pub tool: Option<String>,
    /// Search tool calls and tool results too.
    pub tools: bool,
    /// Search only the sessions one of whose lines carries this git branch.
    pub branch: Option<String>,
    /// With `branch`, the branch's current and historical feature paths, as in [`ListOptions`].
    pub branch_worktrees: Vec<PathBuf>,
    /// Search only the sessions whose last line is on or after this date, `YYYY-MM-DD`, in UTC; a
    /// value that is no day of the calendar is refused, per [`check_since`].
    pub since: Option<String>,
    /// Search the sessions of every project, not only this one's.
    pub all_projects: bool,
    /// Search the attached subagent files too.
    pub subagents: bool,
    /// One JSON object per line, the header first, a form that is internal, per
    /// `design@knowledge-architect@printed-output-internal-unless-named`.
    pub json: bool,
}

/// An injected or tool text above this many lines prints its first [`HEAD_LINES`] unless `--full`:
/// a choice of display, not a measurement.
const CUT_ABOVE: usize = 40;
const HEAD_LINES: usize = 5;
/// The characters `list` keeps of the first owner message, and `search` of a matching line.
const LIST_EXCERPT: usize = 80;
const SEARCH_EXCERPT: usize = 200;

/// Run one verb. A negative query returns exit 1. An incomplete
/// inventory reports gaps alongside the available results.
///
/// # Errors
///
/// The command returns an error when
///
/// - no history store can be read or the project scope cannot be verified,
/// - under [`TranscriptVerb::Search`], a role is not one of [`ROLES`], or the pattern is refused,
///   as [`check_pattern`] refuses it;
/// - under [`TranscriptVerb::List`] or [`TranscriptVerb::Search`], `since` is refused, as
///   [`check_since`] refuses it;
/// - under [`TranscriptVerb::Show`] with `redact`, before anything is printed: the home directory
///   is unset, `HOME` and on Windows `USERPROFILE` unset or empty; on Windows, `APPDATA` is unset
///   or empty; or `redact.toml` cannot be read, is no valid TOML, holds `terms` that is no list of
///   strings or a term empty or of whitespace alone, or `paths-outside-project` that is no boolean.
///
/// Under [`TranscriptVerb::Show`], a `session` that resolves to no one session, a `from` that no
/// kept line meets, and a `to` that reaches no line from the first line printed, are no `Err`: the
/// run prints why and returns exit 1.
pub fn transcript(root: &Path, verb: &TranscriptVerb) -> Result<ExitCode, String> {
    match verb {
        TranscriptVerb::List(a) => list(root, a),
        TranscriptVerb::Show(a) => show(root, a),
        TranscriptVerb::Search(a) => search(root, a),
    }
}

mod query;
use query::*;

/// Refuse a value of `since` that is no day of the calendar written `YYYY-MM-DD`, as
/// [`ListOptions`] and [`SearchOptions`] take it; `Err` names the value. A binary's declaration of
/// `--since` calls it while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`, and
/// [`transcript`] calls it again, since an options value can be built without the declaration.
///
/// # Errors
///
/// An `Err` naming the value where `date` is not ten characters, four digits, `-`, two digits,
/// `-` and two digits, or names no day of the Gregorian calendar, as a month 13 or a February 29
/// of a year that is not a leap year.
pub fn check_since(date: &str) -> Result<(), String> {
    let bytes = date.as_bytes();
    let shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    // The shape holds digits alone at these positions, so each parse succeeds.
    let number = |range: std::ops::Range<usize>| date[range].parse::<u32>().unwrap_or(0);
    let on_the_calendar = shaped && {
        let (year, month, day) = (number(0..4), number(5..7), number(8..10));
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        (1..=days).contains(&day)
    };
    if on_the_calendar {
        Ok(())
    } else {
        Err(format!(
            "a date is a day of the calendar written YYYY-MM-DD, not {date:?}"
        ))
    }
}

/// Refuse a value of [`SearchOptions::pattern`] that is no regular expression in the syntax of the
/// `regex` crate; `Err` gives the parser's reason. A binary's declaration of the pattern calls it
/// while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`, and [`transcript`]
/// parses the pattern again, since an options value can be built without the declaration.
///
/// # Errors
///
/// An `Err` carrying the `regex` crate's reason where `regex::Regex::new` refuses `pattern`:
/// it does not parse, or it compiles past the crate's size limit.
pub fn check_pattern(pattern: &str) -> Result<(), String> {
    parse_pattern(pattern).map(|_| ())
}

fn parse_pattern(pattern: &str) -> Result<regex::Regex, String> {
    regex::Regex::new(pattern).map_err(|e| format!("the regular expression does not parse: {e}"))
}

fn check_date(date: &Option<String>) -> Result<(), String> {
    match date {
        Some(date) => check_since(date).map_err(|e| format!("--since: {e}")),
        None => Ok(()),
    }
}

/// Whether the owner took part by this line, or may have: an answer in a dialog, a command or an
/// interrupt counts beside what they typed, and a format the reader does not know yet must not hide
/// their sessions. The words `--containing` reads are [`Label::owner_typed`]'s alone.
fn may_be_owner(e: &Entry) -> bool {
    match &e.label {
        Label::Unlabelled => true,
        Label::Injected(kind) => kind == "unknown",
        label => label.role().starts_with("owner"),
    }
}

fn list(root: &Path, args: &ListOptions) -> Result<ExitCode, String> {
    check_date(&args.since)?;
    if let Some(date) = &args.before {
        check_since(date).map_err(|e| format!("--before: {e}"))?;
    }
    let mut corpus = History::read(root, args.all_projects, true, &Keep::Entries(&may_be_owner))?;
    corpus.note_branch_gaps(&args.branch);
    let mut sessions: Vec<&Session> = corpus
        .sessions
        .iter()
        .filter(|s| session_kept(s, &args.branch, &args.branch_worktrees, &args.since))
        .filter(|s| {
            args.containing.as_ref().is_none_or(|text| {
                s.entries
                    .iter()
                    .any(|e| e.label.owner_typed() && contains_words(&e.text, text))
            })
        })
        .collect();
    if let Some(date) = &args.before {
        sessions.retain(|s| s.last_timestamp.get(..10).unwrap_or("") < date.as_str());
    }
    let kept = sessions.len();
    if !args.agent_runs {
        sessions.retain(|s| s.entries.iter().any(may_be_owner));
    }
    sessions.sort_by(|a, b| b.last_timestamp.cmp(&a.last_timestamp));
    let found = sessions.len();
    let agent_runs = kept - found;
    if let Some(limit) = args.limit {
        sessions.truncate(limit);
    }
    survey_header(&corpus.inventory, &sessions, args.json);
    let shown = sessions.len();
    if args.json {
        outln!(
            "{}",
            json!({ "header": "sessions", "shown": shown, "found": found, "agent_runs_left_out": agent_runs })
        );
    } else {
        if agent_runs > 0 {
            outln!(
                "# left out: {agent_runs} sessions without a message from the owner; --agent-runs \
                 shows them"
            );
        }
        if shown < found {
            outln!(
                "# the {shown} most recent of {found} sessions; --limit N or --limit all shows \
                 more, --before DATE older ones, and --containing TEXT finds one by the owner's \
                 words"
            );
        }
    }
    for s in &sessions {
        let owner = s.entries.iter().filter(|e| e.label.owner_typed()).count();
        let first = s
            .entries
            .iter()
            .find(|e| e.label.owner_typed())
            .map(|e| one_line(&without_paste_tags(&e.text), LIST_EXCERPT))
            .unwrap_or_default();
        if args.json {
            let mut row = json!({
                "session": s.handle,
                "session_id": s.session_id,
                "file": s.file,
                "started": s.first_timestamp,
                "ended": s.last_timestamp,
                "branches": s.branches,
                "owner_lines": owner,
                "compactions": s.compactions,
                "subagents": s.subagents.len(),
                "first_owner_message": first,
            });
            if let Some(parent) = &s.forked_from {
                row["forked_from"] = json!(parent);
            }
            if let Some(child) = &s.continued_by {
                row["continued_by"] = json!(child);
            }
            outln!("{}", row);
        } else {
            let mut links = String::new();
            if let Some(parent) = &s.forked_from {
                links.push_str(&format!("  forked from {parent}"));
            }
            if let Some(child) = &s.continued_by {
                links.push_str(&format!("  continued by {child}"));
            }
            outln!(
                "{}  {}  {}  {}  owner {}  compactions {}  subagents {}{links}  {}",
                s.handle,
                clock(&s.first_timestamp, true),
                clock(&s.last_timestamp, true),
                s.branches.join(", "),
                owner,
                s.compactions,
                s.subagents.len(),
                first
            );
        }
    }
    Ok(if sessions.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn show(root: &Path, args: &ShowOptions) -> Result<ExitCode, String> {
    // Read before anything is printed, so a refusal of `--redact` follows no output, per
    // `design@transcript@redaction-refuses-before-printing`. Include verified checkouts
    // whatever `--all-projects` says, per
    // `design@transcript@home-paths-from-tilde`.
    let mut redaction = if args.redact {
        let roots = project_roots(root)?;
        Some(Redaction::from_env(&roots)?)
    } else {
        None
    };
    let result = show_in(root, args, &mut redaction);
    result.map_err(|message| match redaction.as_mut() {
        Some(r) => r.text(&message),
        None => message,
    })
}

fn show_in(root: &Path, args: &ShowOptions, r: &mut Option<Redaction>) -> Result<ExitCode, String> {
    // Resolution reads the files the handle may name, and a refusal of it prints their header; the
    // header of a session shown counts only the session's own file, and its subagent files under
    // `--subagents`, beside the files left out of the project.
    let index = History::read(
        root,
        args.all_projects,
        args.subagents,
        &Keep::Sessions(&[&args.session]),
    )?;
    let chosen = match resolve(&index.sessions, &args.session) {
        Ok(s) => s,
        Err(message) => {
            // The header first, as every run prints it, so what the reading did not know is
            // reported beside the refusal.
            header(&index.inventory, &[], args.json, r);
            if args.json {
                emit_value(r, json!({ "result": "no-session", "message": message }));
            } else {
                emit(r, &message);
            }
            counts(r, args.json);
            return Ok(ExitCode::from(1));
        }
    };
    let handle = index.sessions[chosen].handle.clone();
    let (selected, inventory) = index.focus(chosen, args.subagents)?;
    let session = &selected;
    let kept = |e: &&Entry| args.tools || !matches!(e.label, Label::Tool(..));
    let mut entries: Vec<&Entry> = session.entries.iter().filter(kept).collect();
    if let Some(from) = &args.from {
        match start(&entries, from) {
            Some(start) => entries.drain(..start).for_each(drop),
            None => {
                let message = match from {
                    ShowFrom::Text(text) => {
                        format!("no line the owner typed in {handle} contains \"{text}\"")
                    }
                    ShowFrom::Line(line) => {
                        format!("no line {handle} keeps is at L{line} or after it")
                    }
                };
                no_line(&inventory, session, &message, args.json, r);
                return Ok(ExitCode::from(1));
            }
        }
    }
    if let Some(to) = &args.to {
        match end(&entries, to) {
            Some(end) => entries.truncate(end),
            None => {
                let message = match to {
                    ShowTo::Text(text) => format!(
                        "--to reaches no line: no line the owner typed in {handle} after the \
                         first line printed contains \"{text}\""
                    ),
                    ShowTo::Line(line) => format!(
                        "--to-line reaches no line: no line {handle} keeps from the first line \
                         printed is at L{line} or before it"
                    ),
                };
                no_line(&inventory, session, &message, args.json, r);
                return Ok(ExitCode::from(1));
            }
        }
    }
    header(&inventory, &[session], args.json, r);
    let mut printed = 0;
    let mut left_out: BTreeMap<String, usize> = BTreeMap::new();
    if args.conversation && !args.tools {
        // A plan put to the owner or their refusal can be among these.
        let first = args
            .from
            .as_ref()
            .and(entries.first())
            .map_or(0, |e| e.line);
        let last = args
            .to
            .as_ref()
            .and(entries.last())
            .map_or(usize::MAX, |e| e.line);
        let own = session
            .entries
            .iter()
            .filter(|e| (first..=last).contains(&e.line));
        let attached = session.subagents.iter().flat_map(|a| &a.entries);
        let tools = own
            .chain(attached.filter(|_| args.subagents))
            .filter(|e| matches!(e.label, Label::Tool(..)))
            .count();
        if tools > 0 {
            left_out.insert("tool".to_string(), tools);
        }
    }
    let mut print = |tag: &str, e: &Entry, r: &mut Option<Redaction>| {
        if args.conversation && !e.label.in_conversation() {
            *left_out.entry(e.label.display()).or_default() += 1;
        } else {
            print_entry(tag, e, args.full, args.json, r);
            printed += 1;
        }
    };
    if !args.json {
        let title = format!("# session {handle}: {}", session.file);
        emit(r, &title);
    }
    for e in &entries {
        print(&handle, e, r);
    }
    if args.subagents {
        for agent in &session.subagents {
            let tag = format!("{handle}/{}", agent.agent_id);
            if args.json {
                emit_value(
                    r,
                    json!({
                        "subagent": tag,
                        "agent_type": agent.agent_type,
                        "description": agent.description,
                        "file": agent.file,
                    }),
                );
            } else {
                let title = format!(
                    "# subagent {tag}: {} — {} ({})",
                    agent.agent_type, agent.description, agent.file
                );
                emit(r, &title);
            }
            for e in agent.entries.iter().filter(kept) {
                print(&tag, e, r);
            }
        }
    }
    if !left_out.is_empty() {
        if args.json {
            emit_value(r, json!({ "left_out": left_out }));
        } else {
            let rows: Vec<String> = left_out.iter().map(|(k, n)| format!("{k} {n}")).collect();
            emit(
                r,
                &format!("# left out by --conversation: {}", rows.join(", ")),
            );
        }
    }
    counts(r, args.json);
    Ok(if printed == 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn search(root: &Path, args: &SearchOptions) -> Result<ExitCode, String> {
    if let Some(role) = args.roles.iter().find(|r| !ROLES.contains(&r.as_str())) {
        return Err(format!(
            "no line carries the role {role}: one of {}",
            ROLES.join(", ")
        ));
    }
    check_date(&args.since)?;
    let pattern = parse_pattern(&args.pattern)?;
    let asked = |e: &Entry| {
        let kind = match (&e.label, &args.tool) {
            // A tool result carries the name of the call it answers, per `crate::reader`'s
            // labelling, so one test keeps both.
            (Label::Tool(name, _), Some(tool)) => name == tool,
            // `--role tool` names exactly these lines, so it keeps them, rather than keep nothing
            // and read as an answer about the project.
            (Label::Tool(..), None) => args.tools || args.roles.iter().any(|r| r == "tool"),
            (_, tool) => tool.is_none(),
        };
        kind && (args.roles.is_empty() || args.roles.iter().any(|r| r == e.label.role()))
    };
    let mut corpus = History::read(
        root,
        args.all_projects,
        args.subagents,
        &Keep::Entries(&|e| asked(e) && pattern.is_match(&e.text)),
    )?;
    corpus.note_branch_gaps(&args.branch);
    let sessions: Vec<_> = corpus
        .sessions
        .iter()
        .filter(|s| session_kept(s, &args.branch, &args.branch_worktrees, &args.since))
        .collect();
    survey_header(&corpus.inventory, &sessions, args.json);
    let mut hits = 0;
    for s in sessions {
        let mut units: Vec<(String, &Vec<Entry>)> = vec![(s.handle.clone(), &s.entries)];
        if args.subagents {
            for agent in &s.subagents {
                units.push((format!("{}/{}", s.handle, agent.agent_id), &agent.entries));
            }
        }
        for (tag, entries) in units {
            for e in entries {
                // The pattern reads the line's whole text, so it may span a line break; what prints
                // is the text's line where the match starts.
                let found = pattern.find(&e.text).expect("only matches are kept");
                let start = e.text[..found.start()].rfind('\n').map_or(0, |i| i + 1);
                let end = e.text[found.start()..]
                    .find('\n')
                    .map_or(e.text.len(), |i| found.start() + i);
                let matched = &e.text[start..end];
                hits += 1;
                if args.json {
                    outln!("{}", event_json(&tag, e, matched));
                } else {
                    outln!(
                        "{tag} L{} {}  {}",
                        e.line,
                        e.label.display(),
                        cut(matched, SEARCH_EXCERPT)
                    );
                }
            }
        }
    }
    Ok(if hits == 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// The refusal of a start or an end that reaches no line: the header, as every run prints it,
/// so what the reading did not know is reported beside it, then the message. A message quotes the
/// text it looked for between plain quotes, never with `{:?}`, which writes each backslash of a
/// Windows path `\\` before the redaction of the print site reads it, so that no row would match
/// it, per `design@transcript@redaction-at-the-print-sites`.
fn no_line(
    inventory: &Inventory,
    session: &Session,
    message: &str,
    json: bool,
    r: &mut Option<Redaction>,
) {
    header(inventory, &[session], json, r);
    if json {
        emit_value(r, json!({ "result": "no-line", "message": message }));
    } else {
        emit(r, message);
    }
    counts(r, json);
}

/// One line of text, redacted under `--redact`.
fn emit(r: &mut Option<Redaction>, line: &str) {
    match r {
        Some(r) => outln!("{}", r.text(line)),
        None => outln!("{line}"),
    }
}

/// One JSON object, each of its strings redacted under `--redact` at this print site, per
/// `design@transcript@redaction-at-the-print-sites`, and before it is serialised: serialisation
/// writes each backslash of a Windows path `\\`, which no row of the redaction would match.
fn emit_value(r: &mut Option<Redaction>, value: Value) {
    let value = match r {
        Some(r) => r.value(value),
        None => value,
    };
    outln!("{value}");
}

/// The counts of the replacements, the last line `show --redact` prints, after every entry and
/// every refusal message, per `design@transcript@redaction-counted-last`; nothing without
/// `--redact`.
fn counts(r: &mut Option<Redaction>, json: bool) {
    if let Some(r) = r {
        let (object, text) = r.counts_line();
        if json {
            outln!("{object}");
        } else {
            outln!("{text}");
        }
    }
}

/// The header of a verb over many sessions. In text it counts the cuts of the sessions kept, since
/// naming each would bury the rows, per `design@transcript@cut-text-reported`.
fn survey_header(inventory: &Inventory, sessions: &[&Session], json: bool) {
    if json {
        return header(inventory, sessions, json, &mut None);
    }
    header(inventory, &[], json, &mut None);
    let cut: Vec<usize> = sessions
        .iter()
        .map(|s| s.all_cuts().count())
        .filter(|n| *n > 0)
        .collect();
    if !cut.is_empty() {
        outln!(
            "# cut by the harness, or possibly: {} texts in {} sessions; `show` names each",
            cut.iter().sum::<usize>(),
            cut.len()
        );
    }
}

/// The header: what was read, and what was not recognised.
///
/// Under `--redact`, the line naming each key of `redact.toml` this version skips stands before the
/// request to report what the header does not recognise, which stays its last line, per
/// `design@transcript@unknown-redaction-key-skipped-and-named` and
/// `design@methodology@unrecognised-entries-reach-upstream`.
fn header(inventory: &Inventory, sessions: &[&Session], json: bool, r: &mut Option<Redaction>) {
    let cuts = sessions.iter().flat_map(|s| s.all_cuts());
    let mut lines = inventory.header_lines(cuts);
    if let Some(redaction) = r {
        let at = lines.len() - usize::from(inventory.has_gap());
        lines.splice(at..at, redaction.notes());
    }
    for (object, text) in lines {
        if json {
            emit_value(r, object);
        } else {
            emit(r, &text);
        }
    }
}

fn event_json(tag: &str, e: &Entry, text: &str) -> Value {
    let mut row = json!({
        "session":tag, "line":e.line, "label":e.label.display(),
        "actor":e.evidence.actor,"recorded_role":e.evidence.role,
        "timestamp":e.timestamp, "text":text,
    });
    if let Some(id) = &e.event_id {
        row["event_id"] = json!(id);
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

fn print_entry(tag: &str, e: &Entry, full: bool, json: bool, r: &mut Option<Redaction>) {
    if json {
        emit_value(r, event_json(tag, e, &e.text));
        return;
    }
    // A subagent's line carries its agent's id, so a quotation of it is told from the session's own.
    let agent = tag
        .split_once('/')
        .map(|(_, id)| format!("{id} "))
        .unwrap_or_default();
    let title = format!(
        "[{agent}L{} {} {}]",
        e.line,
        e.label.display(),
        clock(&e.timestamp, true)
    );
    emit(r, &title);
    let lines: Vec<&str> = e.text.lines().collect();
    if !full && !e.label.never_cut() && lines.len() > CUT_ABOVE {
        // Each line printed is redacted alone, so a replacement in a line left out is not counted.
        for line in &lines[..HEAD_LINES] {
            emit(r, line);
        }
        outln!(
            "({} lines omitted; --full prints them)",
            lines.len() - HEAD_LINES
        );
    } else {
        emit(r, &e.text);
    }
    outln!();
}

/// `2026-10-25T15:36:05.195Z` as `2026-10-25 15:36`, or the time alone.
fn clock(timestamp: &str, with_date: bool) -> String {
    match (timestamp.get(..10), timestamp.get(11..16)) {
        (Some(date), Some(time)) if with_date => format!("{date} {time}"),
        (Some(_), Some(time)) => time.to_string(),
        _ => timestamp.to_string(),
    }
}

fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

/// The text with the harness's pasted-content tags removed, `<pasted_content id="…">` and its
/// closing tag, which carries the id too: the owner's words of a pasted message are inside them.
/// A tag with no `id`, as the owner may type when writing about the tag, is the owner's text and
/// stays.
fn without_paste_tags(text: &str) -> String {
    static TAG: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"</?pasted_content\s+id="[^"]*">"#).expect("the pattern parses")
    });
    TAG.replace_all(text, "").into_owned()
}

/// The first non-empty line of a text, cut to `max` characters.
fn one_line(text: &str, max: usize) -> String {
    cut(
        text.lines().find(|l| !l.trim().is_empty()).unwrap_or(""),
        max,
    )
}

fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max).collect();
        s.push('…');
        s
    }
}

/// Only the result may report failure. Missing outcome evidence stays
/// unknown and a call without a result has no outcome at all.
/// Mutation probe replaces a missing error flag with false.
#[test]
fn action_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.jsonl");
    std::fs::write(&path,concat!(
        r#"{"type":"assistant","uuid":"a","sessionId":"s","message":{"content":[{"type":"tool_use","id":"1","name":"Read"},{"type":"tool_use","id":"2","name":"Read"},{"type":"tool_use","id":"3","name":"Read"}]}}"#, "\n",
        r#"{"type":"user","uuid":"b","parentUuid":"a","sessionId":"s","message":{"content":[{"type":"tool_result","tool_use_id":"2","is_error":true,"content":"failed"},{"type":"tool_result","tool_use_id":"1","content":"partial"}]}}"#
    )).unwrap();
    let corpus = Corpus::read(dir.path(), &[path], false).unwrap();
    let rows: Vec<_> = corpus.sessions[0]
        .entries
        .iter()
        .map(|e| event_json("s", e, &e.text))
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

#[cfg(test)]
mod tests {
    /// The claim: a role no line can carry is refused, not read as no line matching.
    #[test]
    fn search_refuses_a_role_no_line_carries() {
        let options = super::SearchOptions {
            roles: vec!["owmer".to_string()],
            ..Default::default()
        };
        let err = super::search(std::path::Path::new("/nowhere"), &options).expect_err("refused");
        assert!(err.contains("owmer"), "{err}");
    }

    use super::*;

    /// The claim: a `cwd` is inside a worktree when it is the worktree or a path below it, compared
    /// by component, so a sibling whose name extends the worktree's is outside. The paths name no
    /// directory, so they are compared as written. Mutation checked: in `cwd_inside`,
    /// `cwd.starts_with(worktree)` made `worktree.starts_with(cwd)`; caught.
    #[test]
    fn a_cwd_is_inside_a_worktree_at_it_or_below_it_by_component() {
        let worktree = Path::new("/nowhere/.git/klarch/features/feat+x");
        assert!(cwd_inside("/nowhere/.git/klarch/features/feat+x", worktree));
        assert!(cwd_inside(
            "/nowhere/.git/klarch/features/feat+x/crates",
            worktree
        ));
        assert!(!cwd_inside(
            "/nowhere/.git/klarch/features/feat+xy",
            worktree
        ));
        assert!(!cwd_inside("/nowhere", worktree));
    }

    /// The claim: a `cwd` is inside a worktree whose spelling differs from it, when their canonical
    /// forms are; here the worktree is spelled through `..`, so no comparison as written settles it.
    /// Mutation checked: in `cwd_inside`, `(Some(c), Some(w)) => c.starts_with(w),` made
    /// `(Some(_), Some(_)) => false,`; caught.
    #[test]
    fn a_cwd_is_inside_a_worktree_spelled_otherwise_by_their_canonical_forms() {
        let dir = tempfile::Builder::new()
            .prefix("klarch-")
            .tempdir()
            .expect("a scratch directory");
        let root = dir.path();
        for d in ["feat+x/crates", "a", "feat+xy"] {
            std::fs::create_dir_all(root.join(d)).expect("a directory");
        }
        let worktree = root.join("a").join("..").join("feat+x");
        let inside = root.join("feat+x").join("crates");
        let sibling = root.join("feat+xy");
        assert!(cwd_inside(inside.to_str().expect("UTF-8"), &worktree));
        assert!(!cwd_inside(sibling.to_str().expect("UTF-8"), &worktree));
    }

    /// The claim: a `cwd` written through a symbolic link to the clone is inside the worktree git
    /// spells resolved, after the worktree is removed, by their longest existing ancestors. Mutation
    /// checked: in `resolved`, `found.extend(missing.iter().rev());` made `let _ = &missing;`;
    /// caught.
    #[cfg(unix)]
    #[test]
    fn a_cwd_through_a_link_is_inside_a_removed_worktree_by_its_existing_ancestors() {
        let dir = tempfile::Builder::new()
            .prefix("klarch-")
            .tempdir()
            .expect("a scratch directory");
        let real = dir.path().join("real");
        std::fs::create_dir_all(&real).expect("the clone");
        std::os::unix::fs::symlink(&real, dir.path().join("link")).expect("a link");
        let worktree = real
            .canonicalize()
            .expect("canonical")
            .join(".git/klarch/features/feat+x");
        let cwd = dir.path().join("link/.git/klarch/features/feat+x/crates");
        let sibling = dir.path().join("link/.git/klarch/features/feat+xy");
        assert!(cwd_inside(cwd.to_str().expect("UTF-8"), &worktree));
        assert!(!cwd_inside(sibling.to_str().expect("UTF-8"), &worktree));
    }

    /// The claim: `list` and `search` refuse a `since` that is no date before reading anything,
    /// since an options value can be built without the declaration that refuses it while parsing.
    /// Mutation checked: each call of `check_date` removed, in `list` and in `search`; each caught.
    #[test]
    fn list_and_search_refuse_a_since_that_is_no_date() {
        let nowhere = std::path::Path::new("/nowhere");
        let since = Some("2026-02-30".to_string());
        let err = list(
            nowhere,
            &ListOptions {
                since: since.clone(),
                ..Default::default()
            },
        )
        .expect_err("refused");
        assert!(err.starts_with("--since: "), "{err}");
        let err = search(
            nowhere,
            &SearchOptions {
                pattern: ".".to_string(),
                since,
                ..Default::default()
            },
        )
        .expect_err("refused");
        assert!(err.starts_with("--since: "), "{err}");
    }

    /// The claim: a date is refused unless it is a day of the calendar written `YYYY-MM-DD`: its
    /// shape, its month, its day within the month, and February's 29th in a leap year alone.
    /// Mutations checked in `check_since`: the length test `== 10` as `>= 10`, the hyphen test as
    /// `true`, `shaped && {` as `shaped || {`, the leap rule cut to `year % 4 == 0` and to
    /// `year % 4 == 0 && year % 100 != 0`, `2 if leap => 29` as `2 => 29`, April's 30 days as 31,
    /// and the day range `1..=days` as `0..=days`; each caught. Every month is tested on its last
    /// day and on the day after it, so a month moved between the arms of the table fails.
    #[test]
    fn since_takes_a_day_of_the_calendar() {
        let last = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, days) in (1..).zip(last) {
            let date = format!("2026-{month:02}-{days:02}");
            assert_eq!(check_since(&date), Ok(()), "{date}");
            let past = format!("2026-{month:02}-{:02}", days + 1);
            assert!(check_since(&past).is_err(), "{past}");
        }
        for date in ["2026-12-01", "2024-02-29", "2000-02-29"] {
            assert_eq!(check_since(date), Ok(()), "{date}");
        }
        for date in [
            "yesterday",
            "2026-1-01",
            "2026/01/01",
            "2026-01-011",
            "2026-13-01",
            "2026-00-10",
            "2026-01-00",
            "1900-02-29",
            "2026-+1-01",
        ] {
            assert!(check_since(date).is_err(), "{date}");
        }
    }

    /// The claim: the conversation view leaves out exactly the inserted kinds named here. Written
    /// apart from `Label::in_conversation`, so a kind moved there by mistake fails.
    #[test]
    fn the_conversation_leaves_out_these_kinds_alone() {
        let inserted = |kind: &str| Label::Injected(kind.to_string());
        for kept in [
            Label::Owner,
            Label::OwnerAnswer,
            Label::OwnerQueued,
            Label::OwnerCommand,
            Label::OwnerInterrupt,
            Label::OwnerShell,
            Label::Agent,
            Label::Dispatch,
            Label::Tool(String::new(), ToolEvent::Call),
            Label::Unattributed,
            Label::Unlabelled,
            inserted("unknown"),
            inserted("compact-boundary"),
            inserted("turn-aborted"),
        ] {
            assert!(kept.in_conversation(), "{}", kept.display());
        }
        for left_out in [
            "peer",
            "task-notification",
            "coordinator",
            "skill",
            "meta",
            "compact-summary",
            "model-refusal",
            "shell-output",
            "command-output",
            "fork-context",
            "child-activity",
        ] {
            assert!(!inserted(left_out).in_conversation(), "{left_out}");
        }
    }

    /// The claim: [`ROLES`] holds exactly the roles [`Label::role`] gives, so `--role` refuses no
    /// role a line carries and takes none that no line carries. The `match` names every variant,
    /// so a label added to the reader fails to compile here until the `match` names it, beside the
    /// list `every` it must join: nothing checks that `every` holds it.
    /// Mutation checked:
    /// `"dispatch",` in `ROLES` made `"dispatchx",`; caught.
    #[test]
    fn the_roles_are_those_the_labels_carry() {
        let every = [
            Label::Owner,
            Label::OwnerAnswer,
            Label::OwnerQueued,
            Label::OwnerCommand,
            Label::OwnerInterrupt,
            Label::OwnerShell,
            Label::Agent,
            Label::Dispatch,
            Label::Injected(String::new()),
            Label::Tool(String::new(), ToolEvent::Call),
            Label::Unattributed,
            Label::Unlabelled,
        ];
        for label in &every {
            match label {
                Label::Owner
                | Label::OwnerAnswer
                | Label::OwnerQueued
                | Label::OwnerCommand
                | Label::OwnerInterrupt
                | Label::OwnerShell
                | Label::Agent
                | Label::Dispatch
                | Label::Injected(_)
                | Label::Tool(..)
                | Label::Unattributed
                | Label::Unlabelled => {}
            }
        }
        let mut carried: Vec<&str> = every.iter().map(Label::role).collect();
        carried.sort_unstable();
        let mut listed = ROLES.to_vec();
        listed.sort_unstable();
        assert_eq!(carried, listed);
    }

    fn kept(line: usize, label: Label, text: &str) -> Entry {
        Entry {
            evidence: crate::reader::Evidence::from_label(None, &label),
            line,
            event_id: None,
            cuts: Vec::new(),
            label,
            timestamp: String::new(),
            text: text.to_string(),
            tool_use_id: None,
        }
    }

    /// The claim: a start by text takes the first line the owner typed holding it, never the
    /// agent's; a start by line number takes the first kept line at that number or after it.
    #[test]
    fn show_starts_at_the_owner_s_words_or_at_a_line_number() {
        let lines = [
            kept(2, Label::Agent, "the words"),
            kept(5, Label::Owner, "the words again"),
            kept(9, Label::Agent, "after"),
        ];
        let entries: Vec<&Entry> = lines.iter().collect();
        let text = |t: &str| start(&entries, &ShowFrom::Text(t.to_string()));
        assert_eq!(text("the words"), Some(1));
        assert_eq!(text("after"), None);
        let line = |n| start(&entries, &ShowFrom::Line(n));
        assert_eq!(
            (line(5), line(6), line(9), line(10)),
            (Some(1), Some(2), Some(2), None)
        );
    }

    /// The claim: an end by text takes the first line the owner typed holding it after the first
    /// line printed, never the agent's nor the first line itself; an end by line number takes the
    /// last kept line at that number or below it, and none where the first line printed is above
    /// it. Mutations checked in `end`: `.skip(1)` removed, and `0 => None` made `0 => Some(0)`;
    /// each caught.
    #[test]
    fn show_ends_after_the_owner_s_words_or_at_a_line_number() {
        let lines = [
            kept(2, Label::Owner, "the words"),
            kept(4, Label::Agent, "the words"),
            kept(5, Label::Owner, "the words again"),
            kept(9, Label::Owner, "the words once more"),
        ];
        let entries: Vec<&Entry> = lines.iter().collect();
        let text = |t: &str| end(&entries, &ShowTo::Text(t.to_string()));
        assert_eq!(text("the words"), Some(3));
        assert_eq!(text("once more"), Some(4));
        assert_eq!(text("nowhere"), None);
        let line = |n| end(&entries, &ShowTo::Line(n));
        assert_eq!(
            (line(1), line(2), line(4), line(8), line(9), line(10)),
            (None, Some(1), Some(2), Some(3), Some(4), Some(4))
        );
    }

    #[test]
    fn a_paste_on_one_line_previews_its_words_alone() {
        let text = "<pasted_content id=\"ab12\">short words</pasted_content id=\"ab12\">";
        assert_eq!(one_line(&without_paste_tags(text), 80), "short words");
    }

    #[test]
    fn a_paste_tag_with_no_id_is_the_owner_s_text() {
        let text = "strip the <pasted_content> tag and </pasted_content> from it";
        assert_eq!(without_paste_tags(text), text);
    }
}
