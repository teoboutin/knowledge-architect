//! Reads the session files of Claude Code. It finds those of a project, cuts each into sessions and
//! labels every line it keeps.
//!
//! A label comes from the fields that the harness wrote. Text decides only where a line has no such
//! field, per `design@transcript@transcript-labels-in-code`. `crate::inventory` counts the kinds
//! that the reader does not know, per `design@transcript@transcript-format-tolerated-and-reported`.
//! Nothing notices a new field on a line of a known kind.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::inventory::{Cut, CutEvidence, Inventory, KNOWN_ORIGIN_KINDS};

/// The types of the lines that form the chain. Each has a `uuid`, a `parentUuid` and a `sessionId`.
const CHAIN_TYPES: &[&str] = &["user", "assistant", "attachment", "system"];

/// The type of the first line in a forked agent's file. It names the line of the parent's file up
/// to which the fork inherits the conversation, and stands outside the chain.
pub(crate) const FORK_CONTEXT_TYPE: &str = "fork-context-ref";

/// What the harness writes when the owner stops a turn. Many such lines have no
/// `interruptedMessageId`, per `grounding@harnesses@recorded-authorship`, so the whole text has to
/// decide.
const INTERRUPT_TEXTS: &[&str] = &[
    "[Request interrupted by user]",
    "[Request interrupted by user for tool use]",
];

/// The tags that open the two lines of a command run with `!`, first the command and then its
/// output, whose parent is the command's line. Neither line has a field that says so.
const SHELL_INPUT_TAG: &str = "<bash-input>";
const SHELL_OUTPUT_TAG: &str = "<bash-stdout>";

/// The tags that open the command and the output of one such as `/compact`, which can come without
/// `commandRun`. The output's parent is the command's line.
///
/// A line with `commandRun` can also name a `<command-name>` line as its parent. That parent is its
/// echo, and the command is printed once.
const COMMAND_NAME_TAG: &str = "<command-name>";
const COMMAND_OUTPUT_TAG: &str = "<local-command-stdout>";

/// What opens the text of a skill, which comes as a `user` line with `isMeta`.
const SKILL_BODY_PREFIX: &str = "Base directory for this skill:";

/// The directory that holds the sessions of every project. `Err` when it cannot be found or read.
pub(crate) fn transcript_dir() -> Result<PathBuf, String> {
    projects_dir(&config_dir()?)
}

/// The configuration directory of Claude Code. Windows sets `USERPROFILE` and often no `HOME`, see
/// `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`.
pub(crate) fn config_dir() -> Result<PathBuf, String> {
    let config =
        match std::env::var_os("CLAUDE_CONFIG_DIR") {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => match std::env::var_os("HOME") {
                Some(home) if !home.is_empty() => PathBuf::from(home).join(".claude"),
                _ => return Err(
                    "neither CLAUDE_CONFIG_DIR nor HOME is set, so no transcript directory can be \
                     found"
                        .to_string(),
                ),
            },
        };
    Ok(config)
}

/// The `projects` directory in the configuration directory.
fn projects_dir(config: &Path) -> Result<PathBuf, String> {
    let dir = config.join("projects");
    match std::fs::metadata(&dir) {
        Ok(meta) if meta.is_dir() => Ok(dir),
        Ok(_) => Err(format!("{} is not a directory", dir.display())),
        Err(e) => Err(format!(
            "cannot read the transcript directory {}: {e}",
            dir.display()
        )),
    }
}

/// One line of a file.
#[derive(Clone)]
pub(crate) enum Raw {
    Json(Value),
    /// Anything but a JSON object.
    Malformed,
    /// The last line, neither JSON nor ended by a line break: the harness may still be writing it.
    Unfinished,
    /// White space alone, passed over without a word.
    Blank,
}

/// One `.jsonl` file, whole.
pub(crate) struct File {
    pub(crate) path: PathBuf,
    /// Index `i` is line `i + 1`.
    pub(crate) lines: Vec<Raw>,
}

impl File {
    fn read(path: &Path) -> std::io::Result<File> {
        let text = std::fs::read(path)?;
        let text = String::from_utf8_lossy(&text);
        let mut lines: Vec<Raw> = text
            .lines()
            .map(|line| match serde_json::from_str::<Value>(line) {
                Ok(value) if value.is_object() => Raw::Json(value),
                _ if line.trim().is_empty() => Raw::Blank,
                _ => Raw::Malformed,
            })
            .collect();
        if let (Some(last @ Raw::Malformed), false) = (lines.last_mut(), text.ends_with('\n')) {
            *last = Raw::Unfinished;
        }
        Ok(File {
            path: path.to_path_buf(),
            lines,
        })
    }

    fn json(&self, index: usize) -> Option<&Value> {
        match &self.lines[index] {
            Raw::Json(value) => Some(value),
            Raw::Malformed | Raw::Unfinished | Raw::Blank => None,
        }
    }

    /// The indices of the chain lines, in file order.
    fn chain(&self) -> Vec<usize> {
        (0..self.lines.len())
            .filter(|&i| self.json(i).is_some_and(is_chain))
            .collect()
    }
}

fn is_chain(value: &Value) -> bool {
    value
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| CHAIN_TYPES.contains(&t))
}

fn holds_tool_results(value: &Value) -> bool {
    value
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|i| str_field(i, "type") == Some("tool_result"))
        })
}

/// The `kind` of an `origin`, or `(none)` if it has none. No known set holds `(none)`, so such an
/// `origin` is reported and not taken for a missing one.
pub(crate) fn origin_kind(origin: Option<&Value>) -> Option<&str> {
    origin.map(|o| str_field(o, "kind").unwrap_or("(none)"))
}

pub(crate) fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// Where a session started, as the first chain line of its file tells.
enum FirstCwd {
    /// The file holds no session, so leaving it out loses nothing.
    NoChain,
    Cwd(String),
    /// That line, by its number from 1, has no `cwd`.
    Missing(usize),
}

fn first_cwd(path: &Path) -> std::io::Result<FirstCwd> {
    Ok(match first_chain_line(path)? {
        None => FirstCwd::NoChain,
        Some((line, value)) => match str_field(&value, "cwd") {
            Some(cwd) => FirstCwd::Cwd(cwd.to_string()),
            None => FirstCwd::Missing(line),
        },
    })
}

/// The first chain line of a file and its number from 1. The rest is not read.
fn first_chain_line(path: &Path) -> std::io::Result<Option<(usize, Value)>> {
    use std::io::BufRead;
    let file = std::fs::File::open(path)?;
    // Bytes that are no UTF-8 must not make the file unreadable, as in `File::read`.
    for (i, line) in std::io::BufReader::new(file).split(b'\n').enumerate() {
        let line = line?;
        let line = String::from_utf8_lossy(&line);
        if let Ok(value) = serde_json::from_str::<Value>(&line) {
            if is_chain(&value) {
                return Ok(Some((i + 1, value)));
            }
        }
    }
    Ok(None)
}

/// The files and directories that could not be read, with the reason. One of them must not hide the
/// sessions of the others.
pub(crate) type Unreadable = Vec<(PathBuf, String)>;

/// The `.jsonl` files directly in the directory of each project, sorted. The files of agents are
/// deeper.
fn top_level_files(dir: &Path, unreadable: &mut Unreadable) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let projects =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for project in projects {
        let project = project.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        if !project.path().is_dir() {
            continue;
        }
        for path in entries_of(&project.path(), unreadable) {
            if path.is_file() && path.extension().is_some_and(|e| e == "jsonl") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The paths in a directory. What fails goes to `unreadable`.
fn entries_of(dir: &Path, unreadable: &mut Unreadable) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    match std::fs::read_dir(dir) {
        Err(e) => unreadable.push((dir.to_path_buf(), e.to_string())),
        Ok(entries) => {
            for entry in entries {
                match entry {
                    Ok(entry) => paths.push(entry.path()),
                    Err(e) => unreadable.push((dir.to_path_buf(), e.to_string())),
                }
            }
        }
    }
    paths
}

/// The main files that a command reads, and those it had to leave out.
pub(crate) struct ProjectFiles {
    pub(crate) files: Vec<PathBuf>,
    /// Each file whose first chain line has no `cwd`, with the number of that line. We cannot tell
    /// its project, so a run over one project leaves it out and its header says so.
    pub(crate) no_cwd: Vec<(PathBuf, usize)>,
    pub(crate) unreadable: Unreadable,
}

/// The files of the sessions that started in one of `roots` or below it, or all files when `roots`
/// is `None`.
///
/// A session can change its `cwd`, for instance to work in a worktree. The directory where it
/// started decides, so only the first chain line is read.
///
/// Links are resolved on both sides, per [`resolved`].
pub(crate) fn project_files(dir: &Path, roots: Option<&[PathBuf]>) -> Result<ProjectFiles, String> {
    let mut unreadable = Vec::new();
    let files = top_level_files(dir, &mut unreadable)?;
    let Some(roots) = roots else {
        return Ok(ProjectFiles {
            files,
            no_cwd: Vec::new(),
            unreadable,
        });
    };
    let roots: Vec<PathBuf> = roots.iter().filter_map(|r| resolved(r)).collect();
    let mut kept = ProjectFiles {
        files: Vec::new(),
        no_cwd: Vec::new(),
        unreadable,
    };
    for path in files {
        let cwd = match first_cwd(&path) {
            Ok(FirstCwd::NoChain) => continue,
            Ok(FirstCwd::Missing(line)) => {
                kept.no_cwd.push((path, line));
                continue;
            }
            Ok(FirstCwd::Cwd(cwd)) => resolved(Path::new(&cwd)),
            Err(e) => {
                kept.unreadable.push((path, e.to_string()));
                continue;
            }
        };
        if cwd.is_some_and(|cwd| roots.iter().any(|root| cwd.starts_with(root))) {
            kept.files.push(path);
        }
    }
    Ok(kept)
}

/// The path with its links resolved as far as it exists and the rest as written, since a worktree is
/// removed once its branch has landed. `None` where nothing of it exists, or where a `..` follows a
/// missing part, since it could lead anywhere.
///
/// Resolve both sides of a comparison with this. On Windows a resolved path begins with `\\?\`, and
/// one compared as written would match none.
pub(crate) fn resolved(path: &Path) -> Option<PathBuf> {
    let mut missing = Vec::new();
    let mut at = path;
    loop {
        if let Ok(mut found) = at.canonicalize() {
            found.extend(missing.iter().rev());
            return Some(found);
        }
        missing.push(at.file_name()?);
        at = at.parent()?;
    }
}

use super::{Entry, Label, ToolEvent};
#[path = "corpus.rs"]
mod corpus;
pub(crate) use corpus::*;

/// The mark that the harness leaves on a line of its own where it cut the long result of an agent
/// or a workflow, per `grounding@harnesses@texts-cut-from-a-session`. Keep the line break and the
/// dots in the pattern. An agent that quotes the mark does so inside a sentence.
static CUT_MARKER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\n\.\.\. \(truncated (\d+) chars(?:, full result in ([^)\n]+))?\)")
        .expect("the pattern parses")
});

/// What stands in place of a large result: its first 2 KB and the path of the file with all of it.
/// Match it only at the start of the text, since the preview can quote marks itself. Never open the
/// path, per `design@transcript@conversation-view`.
static PREVIEW: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(concat!(
        r"^<persisted-output>\r?\nOutput too large \(([0-9]+(?:\.[0-9]+)?[KMG]?B)\)\. ",
        r"Full output saved to: ([^\r\n]+)\r?\n\r?\nPreview \(first 2KB\):\r?\n"
    ))
    .expect("the pattern parses")
});

/// Note where the harness cut the text. Where the label, the tool or the place does not fit such a
/// cut, the text may only quote the mark, so the evidence is uncertain.
fn note_cuts(e: &mut Entry, name: &str, session: Option<&str>) {
    let reliable = match &e.label {
        Label::Tool(tool, ToolEvent::Result { .. }) => {
            if e.text.starts_with("<persisted-output>") {
                let evidence = PREVIEW
                    .captures(&e.text)
                    .and_then(|m| {
                        let id = session.filter(|s| !s.is_empty())?;
                        let path = m[2].replace('\\', "/");
                        let mut parts = path.rsplit('/');
                        if parts.next()?.is_empty()
                            || parts.next()? != "tool-results"
                            || parts.next()? != id
                        {
                            return None;
                        }
                        Some(CutEvidence::Persisted {
                            size: m[1].to_owned(),
                            path: m[2].to_owned(),
                        })
                    })
                    .unwrap_or(CutEvidence::Uncertain);
                e.cuts.push(Cut {
                    at: format!("{name}:{}", e.line),
                    evidence,
                });
                return;
            }
            matches!(tool.as_str(), "Agent" | "Task" | "Workflow")
        }
        // A command of the owner can print anything.
        Label::Injected(kind) if kind == "shell-output" || kind == "command-output" => return,
        Label::Injected(kind) => kind == "task-notification",
        _ => return,
    };
    for found in CUT_MARKER.captures_iter(&e.text) {
        let tail = e.text[found.get(0).expect("a full match").end()..].trim();
        // Claude Code can add diagnostics and usage after the result.
        let ends_result = tail.is_empty()
            || (matches!(&e.label, Label::Injected(_))
                && tail.starts_with("</result>")
                && tail.ends_with("</task-notification>"));
        let evidence = if reliable && ends_result {
            CutEvidence::Marker {
                chars: found[1].to_string(),
                whole_in: found.get(2).map(|m| m.as_str().to_string()),
            }
        } else {
            CutEvidence::Uncertain
        };
        e.cuts.push(Cut {
            at: format!("{name}:{}", e.line),
            evidence,
        });
    }
}

/// Note which messages of the owner they accepted from a suggestion, and which they replaced.
///
/// An edited message and its replacement have the same parent. Do not look for messages off the
/// chain of parents that leads to the last line instead. Most of those were never replaced, per
/// `design@transcript@transcript-labels-in-code`.
fn note_owner(entries: &mut [Entry], file: &File) {
    let field = |e: &Entry, key| file.json(e.line - 1).and_then(|v| str_field(v, key));
    let mut last: HashMap<&str, usize> = HashMap::new();
    for e in entries.iter().filter(|e| e.label == Label::Owner) {
        if let Some(parent) = field(e, "parentUuid") {
            last.insert(parent, e.line);
        }
    }
    for e in entries.iter_mut().filter(|e| e.label == Label::Owner) {
        let mut notes = Vec::new();
        if field(e, "promptSource") == Some("suggestion_accepted") {
            notes.push("accepted suggestion".to_string());
        }
        let latest = field(e, "parentUuid").and_then(|p| last.get(p));
        if let Some(line) = latest.filter(|line| **line > e.line) {
            notes.push(format!("replaced by L{line}"));
        }
        if !notes.is_empty() {
            e.owner_note = Some(notes.join(", "));
        }
    }
}

/// The text of a line that a command's tag can open.
fn line_text(value: &Value) -> String {
    match str_field(value, "type") {
        Some("system") => str_field(value, "content").unwrap_or("").to_string(),
        Some("user") => message_text(value),
        _ => String::new(),
    }
}

/// A command as `/name args`, from its tags, or the whole text where no tag names it.
fn command_text(text: &str) -> String {
    let inside = |tag: &str| -> Option<&str> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let start = text.find(&open)? + open.len();
        let end = start + text[start..].find(&close)?;
        Some(text[start..end].trim())
    };
    match (inside("command-name"), inside("command-args")) {
        (Some(name), Some(args)) if !args.is_empty() => format!("{name} {args}"),
        (Some(name), _) => name.to_string(),
        (None, _) => text.to_string(),
    }
}

fn collect_agent_files(dir: &Path, out: &mut Vec<PathBuf>, unreadable: &mut Unreadable) {
    for path in entries_of(dir, unreadable) {
        if path.is_dir() {
            collect_agent_files(&path, out, unreadable);
        } else if path.extension().is_some_and(|e| e == "jsonl")
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("agent-"))
        {
            out.push(path);
        }
    }
}

/// Whether a queued command is a message of the session that the harness copied to an agent. The
/// session's own file holds the original with its author.
pub(crate) fn is_copied_message(attachment: &Value) -> bool {
    attachment
        .get("forwardedIntent")
        .is_some_and(Value::is_object)
}

/// The harness reports its own errors in the shape of the model's words. A flag or the model
/// `<synthetic>` gives them away.
fn assistant_label(value: &Value) -> Label {
    let model = value.get("message").and_then(|m| str_field(m, "model"));
    if value.get("isApiErrorMessage").and_then(Value::as_bool) == Some(true) {
        Label::Injected("api-error".to_string())
    } else if model == Some("<synthetic>") {
        Label::Injected("harness-notice".to_string())
    } else {
        Label::Agent
    }
}

/// The first entry of a forked agent, which says up to which line of the parent's file it inherits
/// the conversation. `None` for an agent that is no fork.
///
/// `parent` is the main file. A fork that another agent started names a line of that agent's file,
/// which is not found here. Its `uuid` is then printed.
fn fork_context(agent: &File, parent: &File) -> Option<Entry> {
    let index = (0..agent.lines.len())
        .find(|&i| agent.json(i).and_then(|v| str_field(v, "type")) == Some(FORK_CONTEXT_TYPE))?;
    let value = agent.json(index).expect("the line is JSON");
    // The survey reports a line without `parentLastUuid`.
    let up_to = match parent_last_uuid(value) {
        None => "a line it does not name".to_string(),
        Some(uuid) => match (0..parent.lines.len())
            .find(|&i| parent.json(i).and_then(|v| str_field(v, "uuid")) == Some(uuid))
        {
            Some(i) => format!("L{}", i + 1),
            None => format!("the line {uuid:?}, which the parent's file does not hold"),
        },
    };
    // We do not know what this field counts, so print it under its own name.
    let length = match value.get("contextLength").and_then(Value::as_u64) {
        Some(n) => format!(" (contextLength {n})"),
        None => String::new(),
    };
    // The line has no timestamp, so take the one of the first chain line.
    let timestamp = agent
        .chain()
        .first()
        .and_then(|&i| agent.json(i))
        .and_then(|v| str_field(v, "timestamp"))
        .unwrap_or("")
        .to_string();
    Some(Entry {
        evidence: super::Evidence::from_label(
            Some(FORK_CONTEXT_TYPE),
            &Label::Injected("fork-context".into()),
        ),
        line: index + 1,
        event_id: None,
        cuts: Vec::new(),
        label: Label::Injected("fork-context".to_string()),
        owner_note: None,
        other_file: None,
        timestamp,
        text: format!("a fork: it inherits its parent's context up to {up_to}{length}"),
        tool_use_id: None,
    })
}

/// The line that a `fork-context-ref` names. An empty string names none.
pub(crate) fn parent_last_uuid(value: &Value) -> Option<&str> {
    str_field(value, "parentLastUuid").filter(|u| !u.is_empty())
}

/// The labelling of one session's lines, or of one agent's file.
struct Labelling<'a> {
    file: &'a File,
    /// The file as the header names it.
    name: &'a str,
    in_subagent: bool,
    inventory: &'a mut Inventory,
    /// The `uuid`s of the `owner-shell` lines so far. A line with [`SHELL_OUTPUT_TAG`] is the
    /// output of a command only as the child of one. Elsewhere the tag may have been pasted.
    shell_inputs: HashSet<String>,
    /// The same for the commands that [`COMMAND_NAME_TAG`] named, and [`COMMAND_OUTPUT_TAG`].
    commands: HashSet<String>,
}

impl<'a> Labelling<'a> {
    fn new(
        file: &'a File,
        name: &'a str,
        in_subagent: bool,
        inventory: &'a mut Inventory,
    ) -> Labelling<'a> {
        Labelling {
            file,
            name,
            in_subagent,
            inventory,
            shell_inputs: HashSet::new(),
            commands: HashSet::new(),
        }
    }

    /// The entries of these lines, in file order. The first branch that fits a line labels it, here
    /// and in `Labelling::user`, so the order of the branches matters. A line of a known kind that
    /// no branch takes is printed nowhere and reported nowhere.
    fn label(&mut self, lines: &[usize]) -> Vec<Entry> {
        // The echoes of commands, which are lines that a line with `commandRun` names as its
        // parent. Below, a `user` line is left out as an echo only if nothing else says what it is.
        // Otherwise a message or an interrupt that happens to be the parent would be lost.
        let consumed: HashSet<&str> = lines
            .iter()
            .filter_map(|&i| self.file.json(i))
            .filter(|v| {
                str_field(v, "subtype") == Some("local_command") && v.get("commandRun").is_some()
            })
            .filter_map(|v| str_field(v, "parentUuid"))
            .collect();
        let mut seen: HashSet<String> = HashSet::new();
        let mut entries = Vec::new();
        for &i in lines {
            let value = self.file.json(i).expect("a chain line is JSON");
            if let Some(uuid) = str_field(value, "uuid") {
                // We know of no harness that writes a line twice. If one does, the header counts
                // the second and it is not printed, even if it says something else.
                if !seen.insert(uuid.to_string()) {
                    self.inventory.repeated_uuids += 1;
                    continue;
                }
                if consumed.contains(uuid)
                    && str_field(value, "type") == Some("user")
                    && !holds_tool_results(value)
                    && names_no_author(value)
                    && matches!(
                        self.text_row(value, &message_text(value)),
                        None | Some(Label::OwnerCommand)
                    )
                {
                    continue;
                }
            }
            let line = i + 1;
            let timestamp = str_field(value, "timestamp").unwrap_or("").to_string();
            let entry = |label: Label, text: String, tool_use_id: Option<String>| Entry {
                evidence: super::Evidence::from_label(
                    value
                        .get("message")
                        .and_then(|m| str_field(m, "role"))
                        .or_else(|| str_field(value, "type")),
                    &label,
                ),
                line,
                event_id: str_field(value, "uuid").map(str::to_owned),
                cuts: Vec::new(),
                label,
                owner_note: None,
                other_file: None,
                timestamp: timestamp.clone(),
                text,
                tool_use_id,
            };
            match str_field(value, "type").unwrap_or("") {
                "user" => self.user(value, &entry, &mut entries),
                "assistant" => {
                    let items = value
                        .get("message")
                        .and_then(|m| m.get("content"))
                        .and_then(Value::as_array);
                    for item in items.into_iter().flatten() {
                        match str_field(item, "type") {
                            Some("text") => entries.push(entry(
                                assistant_label(value),
                                str_field(item, "text").unwrap_or("").to_string(),
                                None,
                            )),
                            Some("tool_use") => {
                                let name = str_field(item, "name").unwrap_or("").to_string();
                                let mut call = entry(
                                    Label::Tool(name.clone(), ToolEvent::Call),
                                    String::new(),
                                    str_field(item, "id").map(str::to_string),
                                );
                                let input =
                                    item.get("input").map(Value::to_string).unwrap_or_default();
                                call.text = format!("{name} {input}");
                                entries.push(call);
                            }
                            // Thinking is left out. The survey has reported any other kind.
                            _ => {}
                        }
                    }
                }
                "attachment" => {
                    let Some(attachment) = value.get("attachment") else {
                        continue;
                    };
                    if str_field(attachment, "type") != Some("queued_command") {
                        continue;
                    }
                    let prompt = text_of(attachment.get("prompt"));
                    let label = match origin_kind(attachment.get("origin")) {
                        _ if is_copied_message(attachment) => {
                            Label::Injected("copied-message".to_string())
                        }
                        Some("human") => Label::OwnerQueued,
                        Some(kind) if KNOWN_ORIGIN_KINDS.contains(&kind) => {
                            Label::Injected(kind.to_string())
                        }
                        Some(_) => Label::Injected("unknown".to_string()),
                        None if attachment.get("isMeta").and_then(Value::as_bool) == Some(true) => {
                            Label::Injected("meta".to_string())
                        }
                        // Few of these notifications come without an `origin`. Seen with harness
                        // 2.1.325 to 2.1.337.
                        None if str_field(attachment, "commandMode")
                            == Some("task-notification") =>
                        {
                            Label::Injected("task-notification".to_string())
                        }
                        None => self.unlabelled(),
                    };
                    entries.push(entry(label, prompt, None));
                }
                "system" => match str_field(value, "subtype") {
                    Some("local_command") if value.get("commandRun").is_none() => {
                        // `/restart` comes like this. The tag counts only in the session's own
                        // file, since the owner types nowhere else. A line that prints nothing has
                        // to be reported here, since the survey knows the subtype and stays silent.
                        let uuid = str_field(value, "uuid").unwrap_or("");
                        let text = line_text(value);
                        if consumed.contains(uuid) {
                            continue;
                        }
                        // A command that this client refuses, such as `/exit` under remote
                        // control, comes as typed, without a tag. `submitUuid` marks it.
                        let refused = value.get("submitUuid").is_some() && text.starts_with('/');
                        if !self.in_subagent && (refused || text.starts_with(COMMAND_NAME_TAG)) {
                            self.commands.insert(uuid.to_string());
                            entries.push(entry(Label::OwnerCommand, command_text(&text), None));
                        } else if !self.in_subagent
                            && text.starts_with(COMMAND_OUTPUT_TAG)
                            && str_field(value, "parentUuid")
                                .is_some_and(|p| self.commands.contains(p))
                        {
                            entries.push(entry(
                                Label::Injected("command-output".to_string()),
                                text,
                                None,
                            ));
                        } else {
                            self.inventory.note_unknown(
                                "system local_command shape",
                                "no commandRun",
                                format!("{}:{line}", self.name),
                            );
                        }
                    }
                    Some("local_command") => {
                        if let Some(run) = value.get("commandRun") {
                            let command = str_field(run, "command").unwrap_or("");
                            let args = str_field(run, "args").unwrap_or("");
                            let text = if args.is_empty() {
                                format!("/{command}")
                            } else {
                                format!("/{command} {args}")
                            };
                            entries.push(entry(Label::OwnerCommand, text, None));
                        }
                    }
                    Some("model_refusal_no_fallback" | "model_refusal_fallback") => {
                        let category = str_field(value, "apiRefusalCategory").unwrap_or("unknown");
                        let then = str_field(value, "fallbackModel")
                            .map(|m| format!(", continued with {m}"))
                            .unwrap_or_default();
                        entries.push(entry(
                            Label::Injected("model-refusal".to_string()),
                            format!("model refusal, category {category}{then}"),
                            None,
                        ));
                    }
                    Some("compact_boundary") => {
                        let trigger = value
                            .get("compactMetadata")
                            .and_then(|m| str_field(m, "trigger"))
                            .unwrap_or("unknown");
                        entries.push(entry(
                            Label::Injected("compact-boundary".to_string()),
                            format!("compaction, trigger {trigger}"),
                            None,
                        ));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        // A result does not name its tool. It takes the name from its call, if the call is among
        // these lines.
        let names: HashMap<String, String> = entries
            .iter()
            .filter_map(|e| match (&e.label, &e.tool_use_id) {
                (Label::Tool(name, ToolEvent::Call), Some(id)) if !name.is_empty() => {
                    Some((id.clone(), name.clone()))
                }
                _ => None,
            })
            .collect();
        for e in &mut entries {
            if let (Label::Tool(name, ToolEvent::Result { .. }), Some(id)) =
                (&mut e.label, &e.tool_use_id)
            {
                if name.is_empty() {
                    if let Some(called) = names.get(id) {
                        *name = called.clone();
                    }
                }
            }
        }
        for e in &mut entries {
            if matches!(
                e.label,
                Label::Tool(_, ToolEvent::Result { .. }) | Label::Injected(_)
            ) {
                let session = self
                    .file
                    .json(e.line - 1)
                    .and_then(|v| str_field(v, "sessionId"));
                note_cuts(e, self.name, session);
            }
        }
        note_owner(&mut entries, self.file);
        entries
    }

    /// Label a `user` line and add its entries.
    fn user(
        &mut self,
        value: &Value,
        entry: &dyn Fn(Label, String, Option<String>) -> Entry,
        entries: &mut Vec<Entry>,
    ) {
        let content = value.get("message").and_then(|m| m.get("content"));
        let items = content.and_then(Value::as_array);
        let results: Vec<&Value> = items
            .into_iter()
            .flatten()
            .filter(|item| str_field(item, "type") == Some("tool_result"))
            .collect();
        if !results.is_empty() {
            let answers = value
                .get("toolUseResult")
                .filter(|r| r.get("questions").is_some() && r.get("answers").is_some());
            if let Some(result) = answers {
                entries.push(entry(Label::OwnerAnswer, render_answers(result), None));
            } else {
                for item in &results {
                    let mut result = entry(
                        Label::Tool(
                            String::new(),
                            ToolEvent::Result {
                                is_error: item.get("is_error").and_then(Value::as_bool),
                            },
                        ),
                        String::new(),
                        str_field(item, "tool_use_id").map(str::to_string),
                    );
                    result.text = text_of(item.get("content"));
                    entries.push(result);
                }
            }
            // A line with results can hold a message as well.
            let texts: Vec<&Value> = items
                .into_iter()
                .flatten()
                .filter(|item| str_field(item, "type") == Some("text"))
                .collect();
            if texts.is_empty() {
                return;
            }
        }
        let text = message_text(value);
        let is_meta = value.get("isMeta").and_then(Value::as_bool) == Some(true);
        let origin = origin_kind(value.get("origin"));
        let compact = value.get("isCompactSummary").and_then(Value::as_bool) == Some(true);
        let fieldless = has_no_origin(value);
        // This has to come before the test for an agent's file. An interrupt there is the owner's
        // too, and would pass for text of the caller.
        let text_row = if fieldless {
            self.text_row(value, &text)
        } else {
            None
        };
        let label = if fieldless && !self.in_subagent && sdk_channel(value) {
            // A program can send the exact text of an interrupt.
            if str_field(value, "turnOrigin") == Some("sdk")
                && str_field(value, "promptSource") == Some("sdk")
            {
                Label::Unattributed
            } else {
                self.unlabelled()
            }
        } else if fieldless && carries_interrupt_id(value) {
            Label::OwnerInterrupt
        } else if let Some(label) = text_row {
            label
        } else if self.in_subagent && fieldless {
            // Whoever started the agent wrote it, per `grounding@harnesses@recorded-authorship`.
            Label::Dispatch
        } else if compact {
            Label::Injected("compact-summary".to_string())
        } else if let (true, Some(kind)) = (is_meta, origin) {
            if KNOWN_ORIGIN_KINDS.contains(&kind) {
                Label::Injected(kind.to_string())
            } else {
                Label::Injected("unknown".to_string())
            }
        } else if is_meta {
            // The text only tells what was inserted. `isMeta` has already said that it was.
            if text.starts_with(SKILL_BODY_PREFIX) {
                Label::Injected("skill".to_string())
            } else {
                Label::Injected("meta".to_string())
            }
        } else {
            match origin {
                Some("human") => Label::Owner,
                Some(kind) if KNOWN_ORIGIN_KINDS.contains(&kind) => {
                    Label::Injected(kind.to_string())
                }
                Some(_) => Label::Injected("unknown".to_string()),
                None => self.unlabelled(),
            }
        };
        if label == Label::OwnerShell {
            if let Some(uuid) = str_field(value, "uuid") {
                self.shell_inputs.insert(uuid.to_string());
            }
        }
        let text = if label == Label::OwnerCommand {
            if let Some(uuid) = str_field(value, "uuid") {
                self.commands.insert(uuid.to_string());
            }
            command_text(&text)
        } else {
            text
        };
        entries.push(entry(label, text, None));
    }

    /// The label that the text gives to a `user` line. The caller has to make sure first that no
    /// field of the line says who wrote it.
    ///
    /// Compare the whole text or the tag that it opens with, never a part, since anybody can quote
    /// either. In an agent's file a tag says nothing, because the owner runs no command there.
    fn text_row(&self, value: &Value, text: &str) -> Option<Label> {
        if INTERRUPT_TEXTS.contains(&text) {
            Some(Label::OwnerInterrupt)
        } else if self.in_subagent {
            None
        } else if text.starts_with(SHELL_INPUT_TAG) {
            Some(Label::OwnerShell)
        } else if text.starts_with(SHELL_OUTPUT_TAG)
            && str_field(value, "parentUuid").is_some_and(|p| self.shell_inputs.contains(p))
        {
            Some(Label::Injected("shell-output".to_string()))
        } else if text.starts_with(COMMAND_NAME_TAG) {
            Some(Label::OwnerCommand)
        } else if text.starts_with(COMMAND_OUTPUT_TAG)
            && str_field(value, "parentUuid").is_some_and(|p| self.commands.contains(p))
        {
            Some(Label::Injected("command-output".to_string()))
        } else {
            None
        }
    }

    /// Count a line that no rule places.
    fn unlabelled(&mut self) -> Label {
        self.inventory.unlabelled += 1;
        Label::Unlabelled
    }
}

/// Whether a `user` line has none of the fields that say what it is. One that
/// holds null counts as there.
fn has_no_origin(value: &Value) -> bool {
    ["isMeta", "isCompactSummary", "origin"]
        .iter()
        .all(|field| value.get(field).is_none())
}

/// Whether no field that `Labelling::user` reads says who wrote a `user` line. When the reader
/// starts to use another one, add it here or in [`has_no_origin`].
pub(crate) fn names_no_author(value: &Value) -> bool {
    has_no_origin(value) && !sdk_channel(value) && !carries_interrupt_id(value)
}

/// Whether a line names the message that was interrupted. The harness writes null where there is
/// none.
fn carries_interrupt_id(value: &Value) -> bool {
    value
        .get("interruptedMessageId")
        .and_then(Value::as_str)
        .is_some()
}

/// The text of a `user` line. Other items, such as an image, are left out.
fn message_text(value: &Value) -> String {
    match value.get("message").and_then(|m| m.get("content")) {
        Some(Value::Array(items)) => items
            .iter()
            .filter(|item| str_field(item, "type") == Some("text"))
            .filter_map(|item| str_field(item, "text"))
            .collect::<Vec<_>>()
            .join("\n"),
        other => text_of(other),
    }
}

/// The text of a value, or of the items in a list, joined by line breaks. An item without a text is
/// left out.
fn text_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(s) => Some(s.clone()),
                other => str_field(other, "text").map(str::to_string),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

/// The owner's answers in a dialog, each after its question and the options.
fn render_answers(result: &Value) -> String {
    let mut out = Vec::new();
    let answers = result.get("answers");
    for question in result
        .get("questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let text = str_field(question, "question").unwrap_or("");
        out.push(format!("Q: {text}"));
        let options: Vec<String> = question
            .get("options")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|o| {
                let label = str_field(o, "label")?;
                Some(match str_field(o, "description") {
                    Some(d) if !d.is_empty() => format!("{label} ({d})"),
                    _ => label.to_string(),
                })
            })
            .collect();
        if !options.is_empty() {
            out.push(format!("options: {}", options.join(" | ")));
        }
        let answer = answers
            .and_then(|a| a.get(text))
            .map(|a| text_of(Some(a)))
            .unwrap_or_default();
        out.push(format!("answer: {answer}"));
    }
    if let Some(annotations) = result.get("annotations").filter(|a| !a.is_null()) {
        out.push(format!("annotations: {annotations}"));
    }
    out.join("\n")
}

/// Whether a program sent the prompt. One of the two marks is enough to keep the text from
/// deciding, since a program can write anything.
fn sdk_channel(value: &Value) -> bool {
    str_field(value, "turnOrigin") == Some("sdk") || str_field(value, "promptSource") == Some("sdk")
}

#[cfg(test)]
#[path = "tests.rs"]
pub(crate) mod tests;
