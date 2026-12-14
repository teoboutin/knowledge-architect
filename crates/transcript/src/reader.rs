//! The reader of Claude Code's session transcripts: the files a project's sessions wrote, cut into
//! sessions, each kept line labelled by what the harness recorded of it.
//!
//! What the reader does not know it counts, never fails on and never drops in silence, per
//! `design@transcript@transcript-format-tolerated-and-reported`: the sets of values it knows, and the
//! inventory that counts the others, are `crate::inventory`. Lines are labelled by what the
//! harness recorded of them, never by a substring of their text, per `design@transcript@transcript-labels-in-code`, and a file is
//! cut into sessions per `design@transcript@transcript-session-split`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::inventory::{Cut, Inventory, KNOWN_ORIGIN_KINDS};

/// The top-level types of a chain line: they carry `uuid`, `parentUuid`, `sessionId` and the rest.
const CHAIN_TYPES: &[&str] = &["user", "assistant", "attachment", "system"];

/// The type of the line that opens a forked subagent's file, outside the chain: it names the line
/// of the parent's file up to which the fork inherits its context, and is shown as the fork's first
/// entry.
pub(crate) const FORK_CONTEXT_TYPE: &str = "fork-context-ref";

/// The texts the harness writes for the owner's interrupt of a turn. Some interrupts carry no
/// `interruptedMessageId`, and no other field tells them apart, so the whole text places them, on a line no field places, per `design@transcript@transcript-labels-in-code`.
const INTERRUPT_TEXTS: &[&str] = &[
    "[Request interrupted by user]",
    "[Request interrupted by user for tool use]",
];

/// The tags that open the two lines a command the owner runs with the `!` prefix writes: the
/// command, then its output, whose parent is the command's line. Read on a top-level line no field
/// places, per
/// `design@transcript@transcript-labels-in-code`.
const SHELL_INPUT_TAG: &str = "<bash-input>";
const SHELL_OUTPUT_TAG: &str = "<bash-stdout>";

/// The tags that open the lines of a command the owner runs, such as `/compact`, that the harness
/// writes with no `commandRun`: the command, `<command-name>` then `<command-args>`, and its output,
/// whose parent is the command's line. A `<command-name>` line that a `commandRun` line names as its
/// parent is that command's echo, printed once by the `commandRun` line. Read on a top-level `user`
/// line no field places and on a `local_command` line with no `commandRun`, per
/// `design@transcript@transcript-labels-in-code`.
const COMMAND_NAME_TAG: &str = "<command-name>";
const COMMAND_OUTPUT_TAG: &str = "<local-command-stdout>";

/// The text that opens a skill's body, delivered as a `user` line with `isMeta`.
const SKILL_BODY_PREFIX: &str = "Base directory for this skill:";

/// Where the harness keeps its transcripts: `$CLAUDE_CONFIG_DIR/projects`, or `~/.claude/projects`.
///
/// `Err` when neither variable is set, or the directory cannot be read: the command could not run.
pub(crate) fn transcript_dir() -> Result<PathBuf, String> {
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
    projects_dir(&config)
}

/// The `projects` directory under `config`, the harness's configuration directory.
///
/// `Err` when it is no directory, or cannot be read.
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

/// One line of a file: its parsed value, or the fact that it is no JSON.
pub(crate) enum Raw {
    Json(Value),
    Malformed,
    /// A line of whitespace alone: no line at all, so neither read nor reported.
    Blank,
}

/// One `.jsonl` file, read whole.
pub(crate) struct File {
    pub(crate) path: PathBuf,
    /// Index `i` is line `i + 1`.
    pub(crate) lines: Vec<Raw>,
}

impl File {
    fn read(path: &Path) -> Result<File, String> {
        let text =
            std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let text = String::from_utf8_lossy(&text);
        let lines = text
            .lines()
            .map(|line| match serde_json::from_str::<Value>(line) {
                Ok(value) if value.is_object() => Raw::Json(value),
                _ if line.trim().is_empty() => Raw::Blank,
                _ => Raw::Malformed,
            })
            .collect();
        Ok(File {
            path: path.to_path_buf(),
            lines,
        })
    }

    fn json(&self, index: usize) -> Option<&Value> {
        match &self.lines[index] {
            Raw::Json(value) => Some(value),
            Raw::Malformed | Raw::Blank => None,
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

/// Whether a line's content holds a `tool_result` item.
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

/// The kind of an `origin` object: its `kind`, or `(none)` for an `origin` that holds none, which no
/// known set holds, so it is reported rather than read as no `origin` at all.
pub(crate) fn origin_kind(origin: Option<&Value>) -> Option<&str> {
    origin.map(|o| str_field(o, "kind").unwrap_or("(none)"))
}

pub(crate) fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// What the first chain line of a file says of the directory its session ran in.
enum FirstCwd {
    /// The file holds no chain line, so no session: leaving it out drops nothing.
    NoChain,
    /// The `cwd` of the first chain line.
    Cwd(String),
    /// The first chain line, at this line number from 1, holds no `cwd`.
    Missing(usize),
}

/// The `cwd` of the first chain line of a file, read without parsing the rest.
fn first_cwd(path: &Path) -> Result<FirstCwd, String> {
    use std::io::BufRead;
    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    // Read as bytes and decoded lossily, as `File::read` does, so a line of bytes that are no
    // UTF-8 is a line that is no JSON in this mode too, not a file that cannot be read.
    for (i, line) in std::io::BufReader::new(file).split(b'\n').enumerate() {
        let line = line.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let line = String::from_utf8_lossy(&line);
        if let Ok(value) = serde_json::from_str::<Value>(&line) {
            if is_chain(&value) {
                return Ok(match str_field(&value, "cwd") {
                    Some(cwd) => FirstCwd::Cwd(cwd.to_string()),
                    None => FirstCwd::Missing(i + 1),
                });
            }
        }
    }
    Ok(FirstCwd::NoChain)
}

/// The top-level `.jsonl` files of every project directory under `dir`, sorted.
fn top_level_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let projects =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for project in projects {
        let project = project.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        if !project.path().is_dir() {
            continue;
        }
        let entries = std::fs::read_dir(project.path())
            .map_err(|e| format!("cannot read {}: {e}", project.path().display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|e| format!("cannot read {}: {e}", project.path().display()))?;
            let path = entry.path();
            if path.is_file() && path.extension().is_some_and(|e| e == "jsonl") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The top-level files a verb reads, and those it left out for want of a `cwd`.
pub(crate) struct ProjectFiles {
    pub(crate) files: Vec<PathBuf>,
    /// Each top-level file whose first chain line holds no `cwd`, with that line's number: no
    /// project can be told for it, so a run over one project leaves it out, and its header says so.
    pub(crate) no_cwd: Vec<(PathBuf, usize)>,
}

/// The top-level files whose first chain line's `cwd` is one of `roots` or a path under one, or
/// every top-level file when `roots` is `None`.
///
/// Both sides are canonicalised where they exist, so a symlinked checkout matches; a `cwd` that no
/// longer exists is compared as written. Only the first chain line is read: a session that later
/// works in a worktree changes its `cwd` mid-file, and the directory it started in is what names its
/// project.
pub(crate) fn project_files(dir: &Path, roots: Option<&[PathBuf]>) -> Result<ProjectFiles, String> {
    let files = top_level_files(dir)?;
    let Some(roots) = roots else {
        return Ok(ProjectFiles {
            files,
            no_cwd: Vec::new(),
        });
    };
    let roots: Vec<PathBuf> = roots
        .iter()
        .map(|r| r.canonicalize().unwrap_or_else(|_| r.clone()))
        .collect();
    let mut kept = ProjectFiles {
        files: Vec::new(),
        no_cwd: Vec::new(),
    };
    for path in files {
        let cwd = match first_cwd(&path)? {
            FirstCwd::NoChain => continue,
            FirstCwd::Missing(line) => {
                kept.no_cwd.push((path, line));
                continue;
            }
            FirstCwd::Cwd(cwd) => PathBuf::from(cwd),
        };
        let cwd = cwd.canonicalize().unwrap_or(cwd);
        if roots.iter().any(|root| cwd.starts_with(root)) {
            kept.files.push(path);
        }
    }
    Ok(kept)
}

/// The role the command gives a kept line, per `design@transcript@transcript-labels-in-code`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Label {
    Owner,
    OwnerAnswer,
    OwnerQueued,
    OwnerCommand,
    /// The owner interrupted the session's turn: a `user` line that carries none of `isMeta`,
    /// `isCompactSummary` and `origin`, with a string `interruptedMessageId` or a whole text that is
    /// one of [`INTERRUPT_TEXTS`].
    OwnerInterrupt,
    /// A command the owner ran with the `!` prefix: a top-level line no field places that opens
    /// with [`SHELL_INPUT_TAG`]. Its output is `Injected("shell-output")`.
    OwnerShell,
    Agent,
    Dispatch,
    /// Injected text, with its kind: a known `origin.kind`, `unknown`, `skill`, `meta`,
    /// `compact-summary`, `compact-boundary`, `model-refusal`, `shell-output`, `command-output` or
    /// `fork-context`.
    Injected(String),
    /// A tool call or its result, with the tool's name where it is known.
    Tool(String),
    Unlabelled,
}

impl Label {
    /// The label as it is printed and as `--role` names it: the first word is the role.
    pub(crate) fn display(&self) -> String {
        match self {
            Label::Owner => "owner".to_string(),
            Label::OwnerAnswer => "owner-answer".to_string(),
            Label::OwnerQueued => "owner-queued".to_string(),
            Label::OwnerCommand => "owner-command".to_string(),
            Label::OwnerInterrupt => "owner-interrupt".to_string(),
            Label::OwnerShell => "owner-shell".to_string(),
            Label::Agent => "agent".to_string(),
            Label::Dispatch => "dispatch".to_string(),
            Label::Injected(kind) => format!("injected {kind}"),
            Label::Tool(name) if name.is_empty() => "tool".to_string(),
            Label::Tool(name) => format!("tool {name}"),
            Label::Unlabelled => "unlabelled".to_string(),
        }
    }

    /// The role alone, the first word of [`Label::display`].
    pub(crate) fn role(&self) -> &'static str {
        match self {
            Label::Owner => "owner",
            Label::OwnerAnswer => "owner-answer",
            Label::OwnerQueued => "owner-queued",
            Label::OwnerCommand => "owner-command",
            Label::OwnerInterrupt => "owner-interrupt",
            Label::OwnerShell => "owner-shell",
            Label::Agent => "agent",
            Label::Dispatch => "dispatch",
            Label::Injected(_) => "injected",
            Label::Tool(_) => "tool",
            Label::Unlabelled => "unlabelled",
        }
    }

    /// An owner's or the agent's text, a dispatch, or a line no row placed is never cut.
    pub(crate) fn never_cut(&self) -> bool {
        matches!(
            self,
            Label::Owner
                | Label::OwnerAnswer
                | Label::OwnerQueued
                | Label::OwnerCommand
                | Label::OwnerInterrupt
                | Label::OwnerShell
                | Label::Agent
                | Label::Dispatch
                | Label::Unlabelled
        )
    }

    /// The lines `list --containing` and `show --from` read: what the owner typed.
    pub(crate) fn owner_typed(&self) -> bool {
        matches!(self, Label::Owner | Label::OwnerQueued)
    }
}

/// One kept line, or one kept content item of a line.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    /// The line's number in its file, from 1.
    pub(crate) line: usize,
    pub(crate) label: Label,
    pub(crate) timestamp: String,
    pub(crate) text: String,
    /// For a tool call, its id; for a tool result, the id of the call it answers.
    pub(crate) tool_use_id: Option<String>,
}

/// The marker the harness writes where it cuts a long result of a subagent or a workflow, on a line
/// of its own: `... (truncated <N> chars)`, or with `, full result in <path>` before the parenthesis
/// closes, per `design@transcript@cut-text-reported`. It is read only in a text whose fields already
/// label it `injected` or `tool`, and it chooses no label, per
/// `design@transcript@transcript-labels-in-code`; the line break and the three dots before it keep
/// out a quotation of the marker, which an agent writes inside a sentence.
static CUT_MARKER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\n\.\.\. \(truncated (\d+) chars(?:, full result in ([^)\n]+))?\)")
        .expect("the pattern parses")
});

/// The text a command's tags are read in: a `local_command` line's `content`, or a `user` line's
/// message text.
fn line_text(value: &Value) -> String {
    match str_field(value, "type") {
        Some("system") => str_field(value, "content").unwrap_or("").to_string(),
        Some("user") => message_text(value),
        _ => String::new(),
    }
}

/// A command as `/name args`, from its `<command-name>` and `<command-args>` tags; the text whole
/// where it holds no name.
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

/// An attached subagent file.
pub(crate) struct Subagent {
    pub(crate) file: File,
    pub(crate) agent_id: String,
    pub(crate) agent_type: String,
    pub(crate) description: String,
    tool_use_id: Option<String>,
    pub(crate) entries: Vec<Entry>,
}

/// One session: a run of chain lines of one top-level file, with its subagent files.
pub(crate) struct Session {
    pub(crate) session_id: String,
    pub(crate) handle: String,
    /// The top-level file, shared by every session cut from it.
    pub(crate) file: usize,
    /// The session's place among the sessions of its file, from 0.
    pub(crate) ordinal: usize,
    pub(crate) entries: Vec<Entry>,
    pub(crate) subagents: Vec<Subagent>,
    pub(crate) branches: Vec<String>,
    /// Each distinct `cwd` of the session's lines, in the order first met: a session that moves into
    /// a feature worktree by `cd` can write a `gitBranch` that does not name its branch, and `cwd` follows it.
    pub(crate) cwds: Vec<String>,
    pub(crate) first_timestamp: String,
    pub(crate) last_timestamp: String,
    pub(crate) compactions: usize,
}

/// Every session of a set of top-level files, with the inventory of what was read.
pub(crate) struct Corpus {
    pub(crate) dir: PathBuf,
    pub(crate) files: Vec<File>,
    pub(crate) sessions: Vec<Session>,
    pub(crate) inventory: Inventory,
    /// The subagent files read whose top-level file holds no session to attach them to: surveyed
    /// and labelled, and held here so the line-kind inventory counts them.
    pub(crate) unattached: Vec<Subagent>,
    /// How many sessions of each handle's 8 characters were cut so far, over every file read: a
    /// handle's `#n` counts across files and across `sessionId`s, so every handle names one
    /// session.
    ids: HashMap<String, usize>,
    /// Every handle given so far, over every file read.
    handles: HashSet<String>,
}

impl Corpus {
    /// Read `paths`, top-level files under `dir`, and their subagent files when `subagents`.
    pub(crate) fn read(dir: &Path, paths: &[PathBuf], subagents: bool) -> Result<Corpus, String> {
        let files = paths
            .iter()
            .map(|p| File::read(p))
            .collect::<Result<Vec<_>, _>>()?;
        let mut corpus = Corpus::of_files(dir, files);
        if subagents {
            corpus.attach_subagents()?;
        }
        Ok(corpus)
    }

    /// The corpus of top-level files already read, under `dir`, each surveyed and cut into
    /// sessions in order, and no subagent file attached.
    pub(crate) fn of_files(dir: &Path, files: Vec<File>) -> Corpus {
        let mut corpus = Corpus {
            dir: dir.to_path_buf(),
            files: Vec::new(),
            sessions: Vec::new(),
            inventory: Inventory::default(),
            unattached: Vec::new(),
            ids: HashMap::new(),
            handles: HashSet::new(),
        };
        for file in files {
            let name = corpus.name(&file.path);
            corpus.inventory.survey(&file, &name, false);
            let index = corpus.files.len();
            corpus.files.push(file);
            corpus.cut(index);
        }
        corpus
    }

    /// A path relative to the transcript directory, as the header names a location.
    pub(crate) fn name(&self, path: &Path) -> String {
        path.strip_prefix(&self.dir)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// Cut a top-level file into sessions, label them, and count what the labels could not place.
    fn cut(&mut self, index: usize) {
        let name = self.name(&self.files[index].path);
        let file = &self.files[index];
        let chain = file.chain();
        let mut runs: Vec<(String, Vec<usize>)> = Vec::new();
        let mut previous: Option<String> = None;
        for &i in &chain {
            let value = file.json(i).expect("a chain line is JSON");
            let session_id = str_field(value, "sessionId").unwrap_or("").to_string();
            // The cut of `design@transcript@transcript-session-split`. Each line is judged on its own, so
            // a line written before its parent cuts nothing.
            let root = value.get("parentUuid").is_none_or(Value::is_null)
                && str_field(value, "subtype") != Some("compact_boundary");
            let opens = match &previous {
                None => true,
                Some(prev) => *prev != session_id || root,
            };
            if opens {
                runs.push((session_id.clone(), Vec::new()));
            }
            runs.last_mut().expect("a run is open").1.push(i);
            previous = Some(session_id);
        }
        for (ordinal, (session_id, lines)) in runs.into_iter().enumerate() {
            let short: String = session_id.chars().take(8).collect();
            // Counted per handle, so two `sessionId`s sharing their first 8 characters give two
            // handles, and a number already taken, as by a `sessionId` that holds `#`, is passed
            // over, so every handle names one session, per
            // `design@transcript@one-handle-per-session`.
            let n = self.ids.entry(short.clone()).or_insert(0);
            let handle = loop {
                *n += 1;
                let handle = if *n == 1 {
                    short.clone()
                } else {
                    format!("{short}#{n}")
                };
                if self.handles.insert(handle.clone()) {
                    break handle;
                }
            };
            let mut ctx = Labelling {
                file,
                name: &name,
                in_subagent: false,
                inventory: &mut self.inventory,
                shell_inputs: HashSet::new(),
                commands: HashSet::new(),
            };
            let entries = ctx.label(&lines);
            let mut branches: Vec<String> = Vec::new();
            let mut cwds: Vec<String> = Vec::new();
            let mut compactions = 0;
            for &i in &lines {
                let value = file.json(i).expect("a chain line is JSON");
                if let Some(branch) = str_field(value, "gitBranch") {
                    if !branches.iter().any(|b| b == branch) {
                        branches.push(branch.to_string());
                    }
                }
                if let Some(cwd) = str_field(value, "cwd") {
                    if !cwds.iter().any(|c| c == cwd) {
                        cwds.push(cwd.to_string());
                    }
                }
                if str_field(value, "subtype") == Some("compact_boundary") {
                    compactions += 1;
                }
            }
            let timestamp = |i: &usize| {
                file.json(*i)
                    .and_then(|v| str_field(v, "timestamp"))
                    .unwrap_or("")
                    .to_string()
            };
            let first_timestamp = lines.first().map(timestamp).unwrap_or_default();
            let last_timestamp = lines.last().map(timestamp).unwrap_or_default();
            self.sessions.push(Session {
                session_id,
                handle,
                file: index,
                ordinal,
                entries,
                subagents: Vec::new(),
                branches,
                cwds,
                first_timestamp,
                last_timestamp,
                compactions,
            });
        }
    }

    /// Attach each subagent file under `<file stem>/subagents/` of each top-level file read.
    ///
    /// A subagent file goes to a session of its parent file whose `sessionId` its lines carry:
    /// where that id holds one session, to it; where several, to the one holding the `tool_use`
    /// item its `meta.json` names, searched through the top-level file and the other subagent
    /// files; otherwise to the last such session, or to the file's last session where no session
    /// carries its `sessionId`; and where its file holds no session, to `unattached`, per
    /// `design@transcript@subagent-file-attached-to-its-dispatcher`.
    fn attach_subagents(&mut self) -> Result<(), String> {
        for index in 0..self.files.len() {
            let path = self.files[index].path.clone();
            let Some(stem) = path.file_stem() else {
                continue;
            };
            let base = path.with_file_name(stem).join("subagents");
            let mut paths = Vec::new();
            collect_agent_files(&base, &mut paths)?;
            paths.sort();
            let mut agents = Vec::new();
            for agent_path in paths {
                let file = File::read(&agent_path)?;
                let name = self.name(&agent_path);
                self.inventory.survey(&file, &name, true);
                let meta = std::fs::read(agent_path.with_extension("meta.json"))
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
                let meta_str = |key: &str| {
                    meta.as_ref()
                        .and_then(|m| str_field(m, key))
                        .map(str::to_string)
                };
                let agent_id = agent_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .trim_start_matches("agent-")
                    .to_string();
                let chain = file.chain();
                let session_id = chain
                    .first()
                    .and_then(|&i| file.json(i))
                    .and_then(|v| str_field(v, "sessionId"))
                    .unwrap_or("")
                    .to_string();
                let mut ctx = Labelling {
                    file: &file,
                    name: &name,
                    in_subagent: true,
                    inventory: &mut self.inventory,
                    shell_inputs: HashSet::new(),
                    commands: HashSet::new(),
                };
                let mut entries = ctx.label(&chain);
                if let Some(entry) = fork_context(&file, &self.files[index]) {
                    // A fork's file opens with a copy of the parent's call that dispatched it and
                    // of that call's result, which the parent's file shows: shown again here, they
                    // would read as a call the fork made.
                    if let Some(id) = meta_str("toolUseId") {
                        entries.retain(|e| {
                            !(matches!(e.label, Label::Tool(_))
                                && e.tool_use_id.as_deref() == Some(id.as_str()))
                        });
                    }
                    entries.insert(0, entry);
                }
                agents.push((
                    session_id,
                    Subagent {
                        agent_id,
                        agent_type: meta_str("agentType").unwrap_or_default(),
                        description: meta_str("description").unwrap_or_default(),
                        tool_use_id: meta_str("toolUseId"),
                        entries,
                        file,
                    },
                ));
            }
            // Which session holds each tool call, the top-level file's and every subagent's.
            let mut call_owner: HashMap<String, usize> = HashMap::new();
            for (s, session) in self.sessions.iter().enumerate() {
                if session.file != index {
                    continue;
                }
                for entry in &session.entries {
                    if let (Label::Tool(_), Some(id)) = (&entry.label, &entry.tool_use_id) {
                        call_owner.insert(id.clone(), s);
                    }
                }
            }
            let mut placed: Vec<(usize, Subagent)> = Vec::new();
            let mut pending = agents;
            // A nested agent is dispatched from another subagent's file, so placing it may wait
            // on that agent's placement; each pass places at least one, or the rest go last.
            loop {
                let mut progress = false;
                let mut rest = Vec::new();
                for (session_id, agent) in pending {
                    let candidates: Vec<usize> = (0..self.sessions.len())
                        .filter(|&s| {
                            self.sessions[s].file == index
                                && self.sessions[s].session_id == session_id
                        })
                        .collect();
                    let target = match candidates.as_slice() {
                        [] => None,
                        [one] => Some(*one),
                        _ => agent
                            .tool_use_id
                            .as_ref()
                            .and_then(|id| call_owner.get(id).copied()),
                    };
                    match target {
                        Some(s) => {
                            for entry in &agent.entries {
                                if let (Label::Tool(_), Some(id)) =
                                    (&entry.label, &entry.tool_use_id)
                                {
                                    call_owner.insert(id.clone(), s);
                                }
                            }
                            placed.push((s, agent));
                            progress = true;
                        }
                        None => rest.push((session_id, agent)),
                    }
                }
                pending = rest;
                if pending.is_empty() || !progress {
                    break;
                }
            }
            for (session_id, agent) in pending {
                let last = (0..self.sessions.len()).rev().find(|&s| {
                    self.sessions[s].file == index && self.sessions[s].session_id == session_id
                });
                let last = last.or_else(|| {
                    (0..self.sessions.len())
                        .rev()
                        .find(|&s| self.sessions[s].file == index)
                });
                match last {
                    Some(s) => placed.push((s, agent)),
                    None => self.unattached.push(agent),
                }
            }
            for (s, agent) in placed {
                self.sessions[s].subagents.push(agent);
            }
        }
        Ok(())
    }
}

fn collect_agent_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("cannot read {}: {e}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            collect_agent_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "jsonl")
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("agent-"))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// The entry of a forked subagent's `fork-context-ref` line, which names the line of the parent's
/// file up to which the fork inherits its context: the fork saw that context, and read nothing of
/// it in its own file. `None` for a file that holds no such line.
///
/// The line names the parent's line by its `uuid`, looked up in the top-level file; a `uuid` that file
/// does not hold, such as a nested fork's whose parent line sits in another subagent's file, is
/// printed as it is, with the words that the parent's file, the top-level one, does not hold it.
fn fork_context(agent: &File, parent: &File) -> Option<Entry> {
    let index = (0..agent.lines.len())
        .find(|&i| agent.json(i).and_then(|v| str_field(v, "type")) == Some(FORK_CONTEXT_TYPE))?;
    let value = agent.json(index).expect("the line is JSON");
    // A line with no `parentLastUuid` is reported by the survey, and printed as naming no line.
    let up_to = match parent_last_uuid(value) {
        None => "a line it does not name".to_string(),
        Some(uuid) => match (0..parent.lines.len())
            .find(|&i| parent.json(i).and_then(|v| str_field(v, "uuid")) == Some(uuid))
        {
            Some(i) => format!("L{}", i + 1),
            None => format!("the line {uuid:?}, which the parent's file does not hold"),
        },
    };
    // What the field counts is not established, so it is printed under its own name.
    let length = match value.get("contextLength").and_then(Value::as_u64) {
        Some(n) => format!(" (contextLength {n})"),
        None => String::new(),
    };
    // The line carries no timestamp: the fork's first chain line gives it.
    let timestamp = agent
        .chain()
        .first()
        .and_then(|&i| agent.json(i))
        .and_then(|v| str_field(v, "timestamp"))
        .unwrap_or("")
        .to_string();
    Some(Entry {
        line: index + 1,
        label: Label::Injected("fork-context".to_string()),
        timestamp,
        text: format!("a fork: it inherits its parent's context up to {up_to}{length}"),
        tool_use_id: None,
    })
}

/// The `parentLastUuid` of a `fork-context-ref` line, where it names one: an empty string names none.
pub(crate) fn parent_last_uuid(value: &Value) -> Option<&str> {
    str_field(value, "parentLastUuid").filter(|u| !u.is_empty())
}

/// The labelling of one file's chain lines.
struct Labelling<'a> {
    file: &'a File,
    /// The file's name, as the header names a location.
    name: &'a str,
    in_subagent: bool,
    inventory: &'a mut Inventory,
    /// The `uuid`s of the lines labelled `owner-shell` so far: a `<bash-stdout>` line is a shell
    /// command's output only as the child of one, so a pasted tag elsewhere places nothing.
    shell_inputs: HashSet<String>,
    /// The `uuid`s of the lines labelled `owner-command` from their [`COMMAND_NAME_TAG`] so far: a
    /// [`COMMAND_OUTPUT_TAG`] line is a command's output only as the child of one.
    commands: HashSet<String>,
}

impl Labelling<'_> {
    /// The entries of `lines`, in file order: the first row whose condition a line meets gives its
    /// label, the rows being this function's and `Labelling::user`'s branches, in order.
    fn label(&mut self, lines: &[usize]) -> Vec<Entry> {
        // The parents of the `local_command` lines that carry `commandRun`, by `uuid` over the
        // run: each is that command's echo, printed as the `owner-command` line that follows it. A
        // `local_command` echo is skipped; a `user` echo is consumed only where no field and no text
        // row but the command tag's places it, so a parent that is a message, the owner's or the
        // agent's, or an act a row places, such as an interrupt, is never dropped.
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
                // A line whose `uuid` was already read in the run is printed once and counted, so a
                // line written twice would read as one line, and the header says so. That the
                // harness writes a line twice is an assumption no measurement of its transcripts
                // shows: the guard costs one set, and a release that did would otherwise print a
                // turn twice.
                if !seen.insert(uuid.to_string()) {
                    self.inventory.repeated_uuids += 1;
                    continue;
                }
                if consumed.contains(uuid)
                    && str_field(value, "type") == Some("user")
                    && !holds_tool_results(value)
                    && value.get("isMeta").is_none()
                    && value.get("isCompactSummary").is_none()
                    && value.get("origin").is_none()
                    && !carries_interrupt_id(value)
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
                line,
                label,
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
                                Label::Agent,
                                str_field(item, "text").unwrap_or("").to_string(),
                                None,
                            )),
                            Some("tool_use") => {
                                let name = str_field(item, "name").unwrap_or("").to_string();
                                let input =
                                    item.get("input").map(Value::to_string).unwrap_or_default();
                                entries.push(entry(
                                    Label::Tool(name.clone()),
                                    format!("{name} {input}"),
                                    str_field(item, "id").map(str::to_string),
                                ));
                            }
                            // A thinking item is dropped; any other was counted by the survey.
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
                        Some("human") => Label::OwnerQueued,
                        Some(kind) if KNOWN_ORIGIN_KINDS.contains(&kind) => {
                            Label::Injected(kind.to_string())
                        }
                        Some(_) => Label::Injected("unknown".to_string()),
                        None if attachment.get("isMeta").and_then(Value::as_bool) == Some(true) => {
                            Label::Injected("meta".to_string())
                        }
                        // A task's notification the harness queued, by its `commandMode`, where
                        // it wrote no `origin`: 3 such lines, harness 2.1.325 to 2.1.337, beside
                        // 2468 that carry both, measured on 2026-12-14 over every project's files
                        // of one machine, per `design@transcript@transcript-labels-in-code`.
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
                        // A command the harness wrote with no `commandRun`, as `/restart` does: its
                        // subtype places it, and its leading tag names which command, in a top-level
                        // file, where the owner types. An echo that a `commandRun` line names is
                        // printed by that line. Any other such line prints nothing, so it is
                        // reported here, where the decision that it prints nothing is made: a release
                        // that dropped `commandRun` would otherwise lose the command in silence.
                        let uuid = str_field(value, "uuid").unwrap_or("");
                        let text = line_text(value);
                        if consumed.contains(uuid) {
                            continue;
                        }
                        if !self.in_subagent && text.starts_with(COMMAND_NAME_TAG) {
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
                    Some("model_refusal_no_fallback") => {
                        let category = str_field(value, "apiRefusalCategory").unwrap_or("unknown");
                        entries.push(entry(
                            Label::Injected("model-refusal".to_string()),
                            format!("model refusal, category {category}"),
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
        // A tool result names its call by id: it takes the call's tool name, where the call is in
        // the same run.
        let names: HashMap<String, String> = entries
            .iter()
            .filter_map(|e| match (&e.label, &e.tool_use_id) {
                (Label::Tool(name), Some(id)) if !name.is_empty() => {
                    Some((id.clone(), name.clone()))
                }
                _ => None,
            })
            .collect();
        for e in &mut entries {
            if let (Label::Tool(name), Some(id)) = (&mut e.label, &e.tool_use_id) {
                if name.is_empty() {
                    if let Some(called) = names.get(id) {
                        *name = called.clone();
                    }
                }
            }
        }
        for e in &entries {
            // A line its fields label injected or tool, per `design@transcript@cut-text-reported`:
            // the output of a command the owner ran, a shell command's or one a command tag names,
            // holds what the owner's command printed, a cut marker among it included, and no cut of
            // the harness.
            let placed_by_fields = match &e.label {
                Label::Tool(_) => true,
                Label::Injected(kind) => kind != "shell-output" && kind != "command-output",
                _ => false,
            };
            if !placed_by_fields {
                continue;
            }
            for found in CUT_MARKER.captures_iter(&e.text) {
                self.inventory.cuts.push(Cut {
                    at: format!("{}:{}", self.name, e.line),
                    chars: found[1].to_string(),
                    whole_in: found.get(2).map(|m| m.as_str().to_string()),
                });
            }
        }
        entries
    }

    /// The rows of the mapping table for a `user` line.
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
                    entries.push(entry(
                        Label::Tool(String::new()),
                        text_of(item.get("content")),
                        str_field(item, "tool_use_id").map(str::to_string),
                    ));
                }
            }
            // The text items of a line that also holds tool results are the line's own message.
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
        // The fields are tested by presence, as the consumption above tests them.
        let fieldless = value.get("isMeta").is_none()
            && value.get("isCompactSummary").is_none()
            && value.get("origin").is_none();
        // An interrupt is placed by its `interruptedMessageId`, or, on a line no field places, by its
        // whole text, as `design@transcript@transcript-labels-in-code` measures, and this row comes
        // first so that one in a subagent file is the owner's, not read as the dispatcher's text by
        // the row after it.
        let text_row = if fieldless {
            self.text_row(value, &text)
        } else {
            None
        };
        let label = if fieldless && carries_interrupt_id(value) {
            Label::OwnerInterrupt
        } else if let Some(label) = text_row {
            label
        } else if self.in_subagent && fieldless {
            // In a subagent file, a `user` line that carries none of the three fields is its
            // dispatcher's or its workflow's text, as `design@transcript@transcript-labels-in-code`
            // measures.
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
            // The one text this row reads, for a line its fields already mark injected: it chooses a
            // kind, never a side.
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

    /// The label a text row gives a `user` line that no field places, or `None`: its whole text one
    /// of [`INTERRUPT_TEXTS`]; in a top-level file, a text that opens with [`SHELL_INPUT_TAG`], or
    /// with [`SHELL_OUTPUT_TAG`] on the child of a line labelled `owner-shell`, or that opens with
    /// [`COMMAND_NAME_TAG`], or with [`COMMAND_OUTPUT_TAG`] on the child of a line labelled
    /// `owner-command` from its tag.
    ///
    /// The rows read only a line no field places, so a line its fields give to a side keeps it: a
    /// whole text the harness writes, or a tag it writes first, never a substring, per
    /// `design@transcript@transcript-labels-in-code`. A shell line is the owner's in a top-level file
    /// alone, where the owner types; in a subagent file a field-less line that opens with the tag
    /// stays its dispatcher's.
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

    /// A line no row places: `unlabelled` and counted.
    fn unlabelled(&mut self) -> Label {
        self.inventory.unlabelled += 1;
        Label::Unlabelled
    }
}

/// Whether a line carries a string `interruptedMessageId`: a null value is no id, since the harness
/// writes null for a field it leaves empty.
pub(crate) fn carries_interrupt_id(value: &Value) -> bool {
    value
        .get("interruptedMessageId")
        .and_then(Value::as_str)
        .is_some()
}

/// The text of a `user` line's message: its content string, or its `text` items joined by line
/// breaks.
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

/// The text of a content value: a string, or the `text` items of a list joined by line breaks.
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

/// The owner's answers to a question tool: each question with its options, then the answer.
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

#[cfg(test)]
#[path = "reader/tests.rs"]
mod tests;
