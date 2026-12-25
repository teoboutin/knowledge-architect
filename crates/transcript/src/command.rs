//! The commands `list`, `show` and `search`. `history` reads the files, `query` chooses from them,
//! and this module prints. `design@transcript@transcript-query-verbs` says what an answer has to
//! tell.
//!
//! The output can change at any time, its JSON included, per
//! `design@knowledge-architect@printed-output-internal-unless-named`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

use crate::inventory::{Cut, Inventory};
use crate::output::outln;
use crate::reader::claude::{project_files, resolved, transcript_dir, Children, Corpus};
use crate::reader::{thin, Child, Entry, Label, Session, ToolEvent};
mod history;
use crate::redact::Redaction;
use history::{History, Keep};

/// Every role that a line can have, for [`SearchOptions::roles`].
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

/// The project whose sessions are read, and what makes it one.
#[derive(Clone, Debug)]
pub enum Project {
    /// A manifest at this directory declares it.
    Declared(PathBuf),
    /// The top of a Git work tree that has no manifest of its own.
    WorkTree(PathBuf),
    /// A directory with neither a manifest nor a Git work tree around it.
    Directory(PathBuf),
}

impl Project {
    /// The directory itself.
    #[must_use]
    pub fn root(&self) -> &Path {
        match self {
            Project::Declared(root) | Project::WorkTree(root) | Project::Directory(root) => root,
        }
    }
}

/// A verb of `transcript`.
#[derive(Clone, Debug)]
pub enum TranscriptVerb {
    /// The sessions of the project, one row each, the most recently active first.
    List(ListOptions),
    /// The kept lines of one session or agent, in file order, each with its number and its label.
    Show(ShowOptions),
    /// The kept lines that match a regular expression, in every session or in one.
    Search(SearchOptions),
}

/// What `transcript list` lists.
#[derive(Clone, Debug, Default)]
pub struct ListOptions {
    /// Keep the sessions with a line that names this git branch.
    pub branch: Option<String>,
    /// With `branch`, the paths that its feature worktree has or had. A session that worked below
    /// one of them is kept too, since its lines can name another branch, per
    /// `design@transcript@branch-sessions-by-git-branch-or-worktree`.
    pub branch_worktrees: Vec<PathBuf>,
    /// Keep the sessions in which the owner typed this, in the same upper and lower case. A space
    /// also matches a non-breaking space.
    pub containing: Option<String>,
    /// Keep the sessions whose last line is on or after this date, `YYYY-MM-DD` in UTC.
    /// [`check_since`] says which are refused.
    pub since: Option<String>,
    /// Keep the sessions whose last line is before this date, in the same form.
    pub before: Option<String>,
    /// Print at most this many of the sessions kept, and say how many there are. `None` prints all.
    pub limit: Option<usize>,
    /// Also print the sessions without a message from the owner, such as those that a program
    /// started. They are only counted otherwise. One with a line of unknown author is always
    /// printed.
    pub agent_runs: bool,
    /// Read the sessions of every project.
    pub all_projects: bool,
    /// Print one JSON object per line, the header first. Its form can change in any release.
    pub json: bool,
}

/// What `transcript show` shows.
#[derive(Clone, Debug, Default)]
pub struct ShowOptions {
    /// The session, by its handle or by a prefix of its `sessionId` that fits no other. With `/`
    /// and the id of an agent, as `search` prints them, that agent alone. `from` and `to` then
    /// count in the agent's file.
    pub session: String,
    /// Where to start. `None` starts at the first line.
    pub from: Option<ShowFrom>,
    /// Where to end. `None` ends at the last line. The agents that `subagents` adds come after
    /// that, whole.
    pub to: Option<ShowTo>,
    /// Print each agent of the session after it. Refused where `session` names one agent.
    pub subagents: bool,
    /// Print tool calls and their results too.
    pub tools: bool,
    /// Leave out what the harness or another agent inserted. Count it by label at the end, with the
    /// tool lines if `tools` is off. A line of unknown author stays.
    pub conversation: bool,
    /// Print long injected and tool texts whole.
    pub full: bool,
    /// Look for the session in every project.
    pub all_projects: bool,
    /// Print one JSON object per line, the header first. Its form can change in any release.
    pub json: bool,
    /// Replace private data of this machine in all that is printed, refusals and errors included.
    ///
    /// - `<project>` for a path of the project, in its main checkout or a worktree that Git
    ///   confirms. Other names that `TMPDIR`, `/var`, `/tmp` or the temporary directory of Windows
    ///   give to them count too.
    /// - `<outside the project>` for any other path of two components or more, if `redact.toml`
    ///   sets `paths-outside-project`
    /// - `~` for the home directory, `<home>` for that of another user, and `<user>` for the user
    ///   name as a part of a path
    /// - `<email>` for an e-mail address, `<host>` for the hostname as a whole word, and
    ///   `<redacted>` for a term of `redact.toml`
    ///
    /// Names of people, the user name elsewhere, tokens and keys stay. The output ends with the
    /// number of replacements and a reminder of what was not looked for. `from` and `to` match the
    /// original text.
    ///
    /// The run first reads `HOME`, `USER`, the hostname and `redact.toml`. On Windows `USERPROFILE`
    /// and `USERNAME` stand in where the first two are unset or empty. The file is in
    /// `$XDG_CONFIG_HOME/knowledge-architect`, or in `~/.config/knowledge-architect` where that is
    /// unset, empty or relative, and in `%APPDATA%\knowledge-architect` on Windows. Without a file
    /// there are no terms. [`transcript`] says what makes the run fail.
    pub redact: bool,
}

/// Where `show` starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShowFrom {
    /// At the first line the owner typed that contains this, in the same upper and lower case. A
    /// space also matches a non-breaking space.
    Text(String),
    /// At the first kept line with this number or a higher one. `show` and `search` print the
    /// numbers.
    Line(usize),
}

/// Where `show` ends. The agents printed after the session are not bounded, since the numbers of
/// their lines count in other files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShowTo {
    /// After the first line the owner typed that contains this. The first line printed does not
    /// count, so the same words can start and end a range.
    Text(String),
    /// After the last kept line with this number or a lower one.
    Line(usize),
}

/// What `transcript search` searches.
#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    /// A regular expression, in the syntax of the `regex` crate.
    pub pattern: String,
    /// Search the lines of these roles alone, each one of [`ROLES`]. Any other is refused, since an
    /// empty answer would look as if nobody had said it. The role `tool` includes the tool lines
    /// without `tools`.
    pub roles: Vec<String>,
    /// Search the calls of this tool and their results alone.
    pub tool: Option<String>,
    /// Search tool calls and their results too.
    pub tools: bool,
    /// Search only the sessions with a line that names this git branch.
    pub branch: Option<String>,
    /// With `branch`, as in [`ListOptions::branch_worktrees`].
    pub branch_worktrees: Vec<PathBuf>,
    /// Search only the sessions whose last line is on or after this date, as in
    /// [`ListOptions::since`].
    pub since: Option<String>,
    /// Search the sessions of every project.
    pub all_projects: bool,
    /// Search the agents that a session started too. Refused where `session` names one agent.
    pub subagents: bool,
    /// Search this session or agent alone, named as in [`ShowOptions::session`]. Refused with
    /// `branch` and `since`, which choose sessions too.
    pub session: Option<String>,
    /// Print one JSON object per line, the header first. Its form can change in any release.
    pub json: bool,
}

/// Without `--full`, an injected or tool text with more lines than this prints its first
/// [`HEAD_LINES`]. Nobody measured which numbers suit a reader.
const CUT_ABOVE: usize = 40;
const HEAD_LINES: usize = 5;
/// How many characters `list` keeps of the owner's first message, and `search` of a line that
/// matches.
const LIST_EXCERPT: usize = 80;
const SEARCH_EXCERPT: usize = 200;

/// Run one command and print its answer.
///
/// Exit 1 means that no session or line was printed. Where no single session or line fits
/// `session`, `from` or `to`, the output says why. If a part of the history cannot be read, the
/// header names it and the answer comes from the rest.
///
/// # Errors
///
/// - No history can be read.
/// - The project is in a Git repository whose worktrees we cannot confirm, such as a submodule.
///   `all_projects` needs them only with `redact`.
/// - A role is not one of [`ROLES`], [`check_pattern`] refuses the pattern, or [`check_since`]
///   refuses a date.
/// - `session` names one agent while `subagents` asks for all of them, or stands beside `branch` or
///   `since` in a search.
/// - With `redact`, the home directory is not known, or `APPDATA` is not set on Windows.
/// - With `redact`, `redact.toml` cannot be read or holds anything but a list of non-empty strings
///   under `terms` and a boolean under `paths-outside-project`. Nothing has been printed then.
pub fn transcript(project: &Project, verb: &TranscriptVerb) -> Result<ExitCode, String> {
    match verb {
        TranscriptVerb::List(a) => list(project, a),
        TranscriptVerb::Show(a) => show(project, a),
        TranscriptVerb::Search(a) => search(project, a),
    }
}

mod query;
use query::*;

/// Check a date for [`ListOptions::since`], [`ListOptions::before`] or [`SearchOptions::since`]. A
/// program can call it while it parses its arguments, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`. [`transcript`] checks
/// again, since options can be built without that.
///
/// # Errors
///
/// The date does not have the form `YYYY-MM-DD`, or the calendar has no such day. The message
/// quotes it.
pub fn check_since(date: &str) -> Result<(), String> {
    let bytes = date.as_bytes();
    let shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    // Only digits are left at these positions, so no parse fails.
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

/// Check a pattern for [`SearchOptions::pattern`], as [`check_since`] checks a date.
///
/// # Errors
///
/// The `regex` crate refuses the pattern, because it does not parse or compiles to more than the
/// crate's size limit. The message gives its reason.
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

/// Whether the owner took part by this line, or may have. An answer in a dialog, a command and an
/// interrupt count beside what they typed. So does an unknown author, since a new format must not
/// hide their sessions.
fn may_be_owner(e: &Entry) -> bool {
    match &e.label {
        Label::Unlabelled => true,
        Label::Injected(kind) => kind == "unknown",
        label => label.role().starts_with("owner"),
    }
}

fn list(project: &Project, args: &ListOptions) -> Result<ExitCode, String> {
    check_date(&args.since)?;
    if let Some(date) = &args.before {
        check_since(date).map_err(|e| format!("--before: {e}"))?;
    }
    let keep = Keep::Entries(&may_be_owner);
    let mut corpus = History::read(project.root(), args.all_projects, Children::Count, &keep)?;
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
    name_project(project, args.all_projects, args.json, &mut None);
    survey_header(&corpus.inventory, FILES_READ, &sessions, args.json);
    let shown = sessions.len();
    if found == 0 && agent_runs == 0 {
        let mut hints = Vec::new();
        if args.containing.is_some() {
            hints.push(
                "--containing reads what the owner typed, with its upper and lower case. An answer \
                 in a dialog is found by `search --role owner-answer`",
            );
        }
        hints.extend((!args.all_projects).then_some(OTHER_PROJECTS));
        let narrowed = narrowed(&args.branch, &args.since);
        hints.extend(narrowed.iter().map(String::as_str));
        let before = args.before.as_ref().map(|date| {
            format!("sessions still in use on {date} or later were left out (--before)")
        });
        hints.extend(before.as_deref());
        hints.push(DELETED);
        nothing_found("no session matches", &hints, args.json, &mut None);
    }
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
        let agents = s.subagents.len() + s.counted_subagents;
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
                "subagents": agents,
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
                agents,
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

fn show(project: &Project, args: &ShowOptions) -> Result<ExitCode, String> {
    // Read this first, so that a refusal follows no output. The project's paths are replaced with
    // `--all-projects` too.
    let mut redaction = if args.redact {
        let roots = project_roots(project.root())?;
        Some(Redaction::from_env(&roots)?)
    } else {
        None
    };
    let result = show_in(project, args, &mut redaction);
    result.map_err(|message| match redaction.as_mut() {
        Some(r) => r.text(&message),
        None => message,
    })
}

/// One session or one of its agents, found by name.
struct Opened {
    /// With an agent, its handle and its entries are the agent's.
    session: Session,
    inventory: Inventory,
    title: String,
    agent: bool,
}

/// Find what `name` means, a session or `SESSION/AGENT`. `None` where it means nothing or several,
/// once the reason is printed.
fn open(
    project: &Project,
    named: &str,
    (all_projects, subagents, json): (bool, bool, bool),
    r: &mut Option<Redaction>,
) -> Result<Option<Opened>, String> {
    let (name, agent) = match named.split_once('/') {
        Some((name, agent)) if !name.is_empty() => (name, Some(agent)),
        _ => (named, None),
    };
    if agent.is_some() && subagents {
        return Err(format!(
            "{named} names one agent, and --subagents takes all agents of a session: drop one of \
             the two"
        ));
    }
    let children = match agent {
        Some(agent) => Children::One(agent),
        None if subagents => Children::All,
        None => Children::Skip,
    };
    let refuse = |inventory: &Inventory, message: String, r: &mut Option<Redaction>| {
        name_project(project, all_projects, json, r);
        header(inventory, FILES_READ, json, r);
        if json {
            emit_value(r, json!({ "result": "no-session", "message": message }));
        } else {
            emit(r, &message);
        }
        counts(r, json);
        Ok(None)
    };
    let (index, chosen) = History::find(project.root(), all_projects, children, name)?;
    let chosen = match chosen {
        Ok(s) => s,
        Err(message) => return refuse(&index.inventory, message, r),
    };
    let (mut session, inventory) = index.focus(chosen, children)?;
    let mut title = format!("# session {}: {}", session.handle, session.file);
    if let Some(agent) = agent {
        match resolve_agent(&session.subagents, agent) {
            Ok(i) => {
                let child = session.subagents.swap_remove(i);
                session.handle = format!("{}/{}", session.handle, child.agent_id);
                title = agent_title(&session.handle, &child);
                session.entries = child.entries;
                session.subagents.clear();
            }
            Err(message) => {
                let message = format!("in session {}, {message}", session.handle);
                return refuse(&inventory, message, r);
            }
        }
    }
    Ok(Some(Opened {
        session,
        inventory,
        title,
        agent: agent.is_some(),
    }))
}

fn show_in(
    project: &Project,
    args: &ShowOptions,
    r: &mut Option<Redaction>,
) -> Result<ExitCode, String> {
    let how = (args.all_projects, args.subagents, args.json);
    let Some(opened) = open(project, &args.session, how, r)? else {
        return Ok(ExitCode::from(1));
    };
    let (session, inventory, title) = (&opened.session, opened.inventory, opened.title);
    let handle = &session.handle;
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
                let typed = matches!(from, ShowFrom::Text(_));
                no_line(&inventory, typed, &message, args.json, r);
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
                let typed = matches!(to, ShowTo::Text(_));
                no_line(&inventory, typed, &message, args.json, r);
                return Ok(ExitCode::from(1));
            }
        }
    }
    header(&inventory, FILES_OF_THE_SESSION, args.json, r);
    let printed_here = |e: &&Entry| !args.conversation || e.label.in_conversation();
    let children = session.subagents.iter().flat_map(|a| &a.entries);
    let below: Vec<&Cut> = entries
        .iter()
        .copied()
        .chain(children.filter(kept))
        .filter(printed_here)
        .flat_map(|e| &e.cuts)
        .collect();
    let elsewhere = session.all_cuts().count() - below.len();
    show_cuts(&below, elsewhere, args.json, r);
    let mut printed = 0;
    let mut imitations = 0;
    let mut left_out: BTreeMap<String, usize> = BTreeMap::new();
    if args.conversation && !args.tools {
        // A plan put to the owner or their refusal can be among these, see
        // `issue@transcript@owner-words-in-a-refused-tool-call`.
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
        if !printed_here(&e) {
            *left_out.entry(e.label.display()).or_default() += 1;
        } else {
            imitations += print_entry(tag, e, args.full, args.json, r);
            printed += 1;
        }
    };
    if !args.json {
        emit(r, &title);
    }
    for e in &entries {
        print(handle, e, r);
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
                emit(r, &agent_title(&tag, agent));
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
    if imitations > 0 {
        let line = format!(
            "# lines of a text that look like the heading of an entry: {imitations}, each printed \
             after `> `, which the original does not have"
        );
        emit(r, &line);
    }
    counts(r, args.json);
    Ok(if printed == 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn search(project: &Project, args: &SearchOptions) -> Result<ExitCode, String> {
    if let Some(role) = args.roles.iter().find(|r| !ROLES.contains(&r.as_str())) {
        return Err(format!(
            "no line carries the role {role}: one of {}",
            ROLES.join(", ")
        ));
    }
    check_date(&args.since)?;
    if args.session.is_some() && (args.branch.is_some() || args.since.is_some()) {
        return Err(
            "--session names the session to search, and --branch and --since choose \
                    sessions: drop one of the two"
                .to_string(),
        );
    }
    let pattern = parse_pattern(&args.pattern)?;
    let asked = |e: &Entry| {
        let kind = match (&e.label, &args.tool) {
            // A result has the name of its call, so this keeps both. A result whose call was not
            // found has no name and is missed.
            (Label::Tool(name, _), Some(tool)) => name == tool,
            // Someone who asks for this role wants these lines. Without them the answer would be
            // empty.
            (Label::Tool(..), None) => args.tools || args.roles.iter().any(|r| r == "tool"),
            (_, tool) => tool.is_none(),
        };
        kind && (args.roles.is_empty() || args.roles.iter().any(|r| r == e.label.role()))
    };
    let keep = |e: &Entry| asked(e) && pattern.is_match(&e.text);
    // What an empty answer says about the one session searched.
    let mut only_one = None;
    let mut one_agent = false;
    let (all, inventory) = if let Some(name) = &args.session {
        let how = (args.all_projects, args.subagents, args.json);
        let Some(opened) = open(project, name, how, &mut None)? else {
            return Ok(ExitCode::from(1));
        };
        let mut s = opened.session;
        one_agent = opened.agent;
        only_one = Some(match s.handle.rsplit_once('/') {
            Some((session, _)) if one_agent => format!(
                "only the agent {} was searched, not the rest of its session (--session {session})",
                s.handle
            ),
            _ => format!(
                "only the session {} was searched. Others were not, including its forks and the one \
                 it was forked from (leave out --session)",
                s.handle
            ),
        });
        thin(&mut s.entries, &mut s.cuts, &keep);
        for agent in &mut s.subagents {
            thin(&mut agent.entries, &mut s.cuts, &keep);
        }
        (vec![s], opened.inventory)
    } else {
        let children = if args.subagents {
            Children::All
        } else {
            Children::Skip
        };
        let mut corpus = History::read(
            project.root(),
            args.all_projects,
            children,
            &Keep::Entries(&keep),
        )?;
        corpus.note_branch_gaps(&args.branch);
        (corpus.sessions, corpus.inventory)
    };
    let sessions: Vec<_> = all
        .iter()
        .filter(|s| session_kept(s, &args.branch, &args.branch_worktrees, &args.since))
        .collect();
    let scope = if only_one.is_some() {
        FILES_OF_THE_SESSION
    } else {
        name_project(project, args.all_projects, args.json, &mut None);
        FILES_READ
    };
    survey_header(&inventory, scope, &sessions, args.json);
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
                // The pattern sees the whole text, so it can span lines. Print the line where the
                // match starts.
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
                        e.label_and_note(),
                        cut(matched, SEARCH_EXCERPT)
                    );
                }
            }
        }
    }
    if hits == 0 {
        let mut hints = Vec::new();
        hints.extend(only_one.as_deref());
        let only = only_searched(args);
        hints.extend(only.iter().map(String::as_str));
        let tools = args.tools || !only.is_empty();
        hints
            .extend((!tools).then_some("tool calls and their results were not searched (--tools)"));
        hints.extend(
            (!args.subagents && !one_agent)
                .then_some("the agents a session started were not searched (--subagents)"),
        );
        let narrowed = narrowed(&args.branch, &args.since);
        if only_one.is_none() {
            hints.extend((!args.all_projects).then_some(OTHER_PROJECTS));
            hints.extend(narrowed.iter().map(String::as_str));
            hints.push(DELETED);
        }
        hints.push("upper and lower case count, unless the pattern opens with (?i)");
        nothing_found("no line matches", &hints, args.json, &mut None);
    }
    Ok(if hits == 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Refuse a start or an end that reaches no line. In the message, put a quoted text between plain
/// quotes. `{:?}` doubles the backslashes of a Windows path, and the redaction then misses it, per
/// `design@transcript@what-makes-a-replacement-miss`.
fn no_line(
    inventory: &Inventory,
    by_text: bool,
    message: &str,
    json: bool,
    r: &mut Option<Redaction>,
) {
    header(inventory, FILES_OF_THE_SESSION, json, r);
    if by_text {
        let hint = "--from and --to read what the owner typed, with its upper and lower case. \
                    `search` finds the number of any other line, for --from-line and --to-line";
        nothing_found("no line to start or end at", &[hint], json, r);
    }
    if json {
        emit_value(r, json!({ "result": "no-line", "message": message }));
    } else {
        emit(r, message);
    }
    counts(r, json);
}

/// Print a line of `show`, redacted if that was asked. A bare `outln!` there would print private
/// data.
fn emit(r: &mut Option<Redaction>, line: &str) {
    match r {
        Some(r) => outln!("{}", r.text(line)),
        None => outln!("{line}"),
    }
}

/// Print a JSON object of `show`. Its strings are redacted before they are serialised, since the
/// escapes of JSON hide a path.
fn emit_value(r: &mut Option<Redaction>, value: Value) {
    let value = match r {
        Some(r) => r.value(value),
        None => value,
    };
    outln!("{value}");
}

/// What `show --redact` replaced and did not look for. Call it at each end of `show` that has
/// printed something.
fn counts(r: &mut Option<Redaction>, json: bool) {
    if let Some(r) = r {
        let (object, text) = r.closing();
        if json {
            outln!("{object}");
        } else {
            outln!("{}", text.join("\n"));
        }
    }
}

/// What the count of files in the header covers.
const FILES_READ: &str = "files read";
const FILES_OF_THE_SESSION: &str = "files of the session";

/// Transcripts are kept by directory, so a project that moved left its older sessions behind.
const OTHER_PROJECTS: &str = "sessions of other projects, or of this one while it was in another \
                              directory, were not read (--all-projects)";

/// The oldest sessions are usually gone, and nothing in the store says so.
const DELETED: &str = "sessions that the harness has deleted cannot be found. Claude Code keeps \
                       30 days unless told otherwise";

/// What `--branch` and `--since` left out of an empty answer.
fn narrowed(branch: &Option<String>, since: &Option<String>) -> Vec<String> {
    let branch = branch.as_ref().map(|b| {
        format!("--branch {b} can miss a session that worked on the branch from another checkout")
    });
    let since = since
        .as_ref()
        .map(|d| format!("sessions last used before {d} were left out (--since)"));
    branch.into_iter().chain(since).collect()
}

/// What `--role` and `--tool` left out of an empty answer. Someone who asks for `owner` can take
/// that for all the owner said, so name the other labels of their words.
fn only_searched(args: &SearchOptions) -> Vec<String> {
    let mut hints = Vec::new();
    if let Some(tool) = &args.tool {
        hints.push(format!(
            "only calls of {tool} and their results were searched (--tool)"
        ));
    }
    if !args.roles.is_empty() {
        hints.push(format!(
            "only lines labelled {} were searched (--role)",
            args.roles.join(", ")
        ));
    }
    let asked = |role: &str| args.roles.iter().any(|r| r == role);
    if args.roles.iter().any(|r| r.starts_with("owner")) {
        let others: Vec<&str> = ROLES
            .into_iter()
            .filter(|r| r.starts_with("owner") || ["unattributed", "unlabelled"].contains(r))
            .filter(|r| !asked(r))
            .collect();
        if !others.is_empty() {
            hints.push(format!(
                "the owner's words can also be labelled {}. Repeat --role to add one, or leave it out",
                others.join(", ")
            ));
        }
        if !asked("tool") {
            hints.push(
                "what they wrote when refusing a call is in a tool's result (--role tool)".into(),
            );
        }
    }
    hints
}

/// Say what an empty answer leaves open. Readers took one to mean that nobody had said it.
fn nothing_found(what: &str, hints: &[&str], json: bool, r: &mut Option<Redaction>) {
    if json {
        emit_value(
            r,
            json!({ "header": "nothing-found", "text": what, "hints": hints }),
        );
        return;
    }
    emit(r, &format!("# {what}"));
    for hint in hints {
        emit(r, &format!("# - {hint}"));
    }
}

/// Say which directory was taken for the project where no manifest declares one. In the wrong
/// directory an empty answer would otherwise read as if the project had no such session.
fn name_project(project: &Project, all_projects: bool, json: bool, r: &mut Option<Redaction>) {
    let (found_by, explained) = match project {
        _ if all_projects => return,
        Project::Declared(_) => return,
        Project::WorkTree(_) => ("git", "a Git repository, with its worktrees"),
        Project::Directory(_) => ("directory", "the current directory, in no Git work tree"),
    };
    let root = project.root().display().to_string();
    if json {
        emit_value(
            r,
            json!({ "header": "project", "root": root, "found_by": found_by }),
        );
    } else {
        emit(r, &format!("# project: {root} ({explained})"));
    }
}

/// The header for many sessions. In text it counts their cuts, since a line for each would bury the
/// rows.
fn survey_header(inventory: &Inventory, scope: &str, sessions: &[&Session], json: bool) {
    header(inventory, scope, json, &mut None);
    let cut: Vec<usize> = sessions
        .iter()
        .map(|s| s.all_cuts().count())
        .filter(|n| *n > 0)
        .collect();
    let (texts, sessions) = (cut.iter().sum::<usize>(), cut.len());
    if texts == 0 {
        return;
    }
    if json {
        let count = json!({ "header": "cuts", "texts": texts, "sessions": sessions });
        outln!("{count}");
    } else {
        outln!(
            "# cut by the harness, or possibly: {texts} texts in {sessions} sessions; `show` marks each"
        );
    }
}

/// How many texts the harness cut. Each one printed has a note of its own. Naming the others here
/// would bury a short range.
fn show_cuts(below: &[&Cut], elsewhere: usize, json: bool, r: &mut Option<Redaction>) {
    if json {
        for cut in below {
            emit_value(r, cut.object());
        }
        if elsewhere > 0 {
            emit_value(r, json!({ "header": "cuts-not-shown", "count": elsewhere }));
        }
    } else if elsewhere + below.len() > 0 {
        let line = format!(
            "# cut by the harness, or possibly: {} of the texts below, each marked, and {elsewhere} \
             not shown here, such as results that --tools prints",
            below.len()
        );
        emit(r, &line);
    }
}

/// The header: what was read, and what was not recognised.
fn header(inventory: &Inventory, scope: &str, json: bool, r: &mut Option<Redaction>) {
    for (object, text) in inventory.header_lines(scope) {
        if json {
            emit_value(r, object);
        } else {
            emit(r, &text);
        }
    }
}

fn agent_title(tag: &str, agent: &Child) -> String {
    format!(
        "# subagent {tag}: {} — {} ({})",
        agent.agent_type, agent.description, agent.file
    )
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

/// A line of a text that has the shape of the title that [`print_entry`] writes. Change the two
/// together.
static HEADING: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?m)^\[(?:\S+ )?L\d+ .+ \d{4}-\d\d-\d\d \d\d:\d\d\]\r?$")
        .expect("the pattern parses")
});

/// Print one entry. Returns how many lines of its text look like the title of another entry. Each
/// of them is printed after `> `, or a reader would take what follows for the words of somebody
/// else, per `design@transcript@conversation-view`.
fn print_entry(tag: &str, e: &Entry, full: bool, json: bool, r: &mut Option<Redaction>) -> usize {
    if json {
        emit_value(r, event_json(tag, e, &e.text));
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
        clock(&e.timestamp, true)
    );
    emit(r, &title);
    let text = HEADING.replace_all(&e.text, "> $0");
    let lines: Vec<&str> = text.lines().collect();
    let shorten = !full && !e.label.never_cut() && lines.len() > CUT_ABOVE;
    let shown = &lines[..if shorten { HEAD_LINES } else { lines.len() }];
    for note in e.cuts.iter().filter_map(|cut| cut.note(shown)) {
        emit(r, &note);
    }
    if shorten {
        // One by one, so that the closing count leaves out what was not printed.
        for line in shown {
            emit(r, line);
        }
        outln!(
            "({} lines omitted; --full prints them)",
            lines.len() - HEAD_LINES
        );
    } else {
        emit(r, &text);
    }
    outln!();
    let printed = e.text.lines().take(shown.len());
    printed.filter(|line| HEADING.is_match(line)).count()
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

/// The text without the harness's tags around a pasted passage. Both tags have an `id`. A tag
/// without one was typed by the owner and stays.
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
    /// Otherwise a typing mistake looks like words that nobody said.
    #[test]
    fn search_refuses_a_role_no_line_carries() {
        let options = super::SearchOptions {
            roles: vec!["owmer".to_string()],
            ..Default::default()
        };
        let err =
            super::search(&Project::Directory("/nowhere".into()), &options).expect_err("refused");
        assert!(err.contains("owmer"), "{err}");
    }

    use super::*;

    /// The name of `feat+xy` begins like that of `feat+x`. None of these paths exists, so
    /// they are compared as written.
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

    /// Git and the harness can spell one directory in two ways. Here a `..` makes the two differ.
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

    /// The worktree is usually removed after its merge. Git still spells it with links resolved,
    /// and a `cwd` need not.
    #[test]
    fn a_cwd_through_a_link_is_inside_a_removed_worktree_by_its_existing_ancestors() {
        let dir = tempfile::Builder::new()
            .prefix("klarch-")
            .tempdir()
            .expect("a scratch directory");
        let real = dir.path().join("real");
        std::fs::create_dir_all(&real).expect("the clone");
        crate::reader::claude::tests::link_dir(&real, dir.path().join("link"));
        let worktree = real
            .canonicalize()
            .expect("canonical")
            .join(".git/klarch/features/feat+x");
        let cwd = dir.path().join("link/.git/klarch/features/feat+x/crates");
        let sibling = dir.path().join("link/.git/klarch/features/feat+xy");
        assert!(cwd_inside(cwd.to_str().expect("UTF-8"), &worktree));
        assert!(!cwd_inside(sibling.to_str().expect("UTF-8"), &worktree));
    }

    /// Options can be built without the parser that refuses such a date.
    #[test]
    fn list_and_search_refuse_a_since_that_is_no_date() {
        let nowhere = &Project::Directory("/nowhere".into());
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

    /// A year of a full century is a leap year only if 400 divides it, and `+1` would parse as a
    /// number.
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

    /// This list is written apart from `Label::in_conversation`, so that a kind moved there by
    /// mistake fails. Nothing asks for a new kind here.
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
            inserted("api-error"),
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
            "harness-notice",
            "copied-message",
            "shell-output",
            "command-output",
            "fork-context",
            "child-activity",
        ] {
            assert!(!inserted(left_out).in_conversation(), "{left_out}");
        }
    }

    /// `--role` must refuse no role that a line has and take none that no line has. The `match`
    /// stops compiling when a label is added. Put the label into `every` as well, which nothing
    /// checks.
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
            evidence: crate::reader::event::Evidence::from_label(None, &label),
            line,
            event_id: None,
            cuts: Vec::new(),
            label,
            owner_note: None,
            other_file: None,
            timestamp: String::new(),
            text: text.to_string(),
            tool_use_id: None,
        }
    }

    /// The agent can repeat the owner's words. A start by text has to find the owner's line.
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

    /// The same words can start and end a range, so the first line printed does not end it.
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
