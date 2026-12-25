//! What a command found. `path@transcript@src/render.rs` prints it.

use std::collections::BTreeMap;

use crate::command::Project;
use crate::inventory::Inventory;
use crate::reader::{Child, Entry};
use crate::redact::Redaction;

/// What [`transcript`](crate::transcript()) found, for [`render`](crate::render). Other crates can ask
/// only whether something was [`found`](Answer::found).
///
/// With [`ShowOptions::redact`](crate::ShowOptions::redact) the private data is still in here. The
/// renderer replaces it, since it counts what it replaced in the lines that it printed.
pub struct Answer {
    pub(crate) found: Found,
    pub(crate) redaction: Option<Redaction>,
}

impl Answer {
    /// Whether a session or a line was found that `render` prints.
    #[must_use]
    pub fn found(&self) -> bool {
        match &self.found {
            Found::Sessions(list) => !list.rows.is_empty(),
            Found::Conversation(shown) => {
                !shown.entries.is_empty() || shown.agents.iter().any(|a| !a.entries.is_empty())
            }
            Found::Lines(lines) => !lines.hits.is_empty(),
            Found::NoSession(_) | Found::NoLine(_) => false,
        }
    }
}

pub(crate) enum Found {
    Sessions(Sessions),
    Conversation(Conversation),
    Lines(Lines),
    NoSession(NoSession),
    NoLine(NoLine),
}

/// The sessions that `list` found.
pub(crate) struct Sessions {
    /// `None` where the sessions of every project were read.
    pub(crate) project: Option<Project>,
    pub(crate) inventory: Inventory,
    pub(crate) cuts: CutCount,
    /// What an empty answer leaves open. Empty where a session matched.
    pub(crate) hints: Vec<String>,
    /// How many sessions there are without the limit.
    pub(crate) found: usize,
    /// How many more were left out, for want of a message from the owner.
    pub(crate) agent_runs: usize,
    pub(crate) rows: Vec<Row>,
}

/// One session in a list.
pub(crate) struct Row {
    pub(crate) handle: String,
    pub(crate) session_id: String,
    pub(crate) file: String,
    pub(crate) started: String,
    pub(crate) ended: String,
    pub(crate) branches: Vec<String>,
    /// How many messages the owner typed.
    pub(crate) owner_lines: usize,
    pub(crate) compactions: usize,
    pub(crate) subagents: usize,
    /// The start of the first one, or nothing.
    pub(crate) first_owner_message: String,
    pub(crate) forked_from: Option<String>,
    pub(crate) continued_by: Option<String>,
}

/// How many texts the harness cut in the sessions of the answer, and in how many of these.
pub(crate) struct CutCount {
    pub(crate) texts: usize,
    pub(crate) sessions: usize,
}

/// The lines that `show` found in one session, or in one of its agents.
pub(crate) struct Conversation {
    pub(crate) inventory: Inventory,
    /// The name of the session, or `SESSION/AGENT`.
    pub(crate) handle: String,
    pub(crate) file: String,
    /// The one agent that was asked for. Its lines are in `entries`.
    pub(crate) agent: Option<Child>,
    pub(crate) entries: Vec<Entry>,
    /// The agents to print after the session, each with the lines found in it.
    pub(crate) agents: Vec<Child>,
    /// How many lines `--conversation` left out, by label.
    pub(crate) left_out: BTreeMap<String, usize>,
    /// How many texts the harness cut in the lines of the session that are not in here.
    pub(crate) cuts_elsewhere: usize,
}

/// The lines that `search` found.
pub(crate) struct Lines {
    /// `None` where one session or the sessions of every project were searched.
    pub(crate) project: Option<Project>,
    /// Whether one session or agent was searched alone.
    pub(crate) in_one_session: bool,
    pub(crate) inventory: Inventory,
    pub(crate) cuts: CutCount,
    pub(crate) hits: Vec<Hit>,
    /// What an empty answer leaves open. Empty where a line matched.
    pub(crate) hints: Vec<String>,
}

pub(crate) struct Hit {
    /// The name of the session, or `SESSION/AGENT`.
    pub(crate) handle: String,
    /// Its text is only the line where the match starts.
    pub(crate) entry: Entry,
}

/// A name that fits no session or agent, or several.
pub(crate) struct NoSession {
    /// `None` where the sessions of every project were read.
    pub(crate) project: Option<Project>,
    pub(crate) inventory: Inventory,
    pub(crate) message: String,
}

/// A start or an end of `show` that reaches no line.
pub(crate) struct NoLine {
    pub(crate) inventory: Inventory,
    /// Whether it was given as a text, and not by its number.
    pub(crate) by_text: bool,
    pub(crate) message: String,
}
