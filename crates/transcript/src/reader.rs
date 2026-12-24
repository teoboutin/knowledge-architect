//! Transcript evidence consumed by the query layer. Providers keep their
//! own discovery, chain and attribution rules behind this boundary.

#[path = "reader/event.rs"]
pub(crate) mod event;
use event::Evidence;

#[path = "reader/claude.rs"]
pub(crate) mod claude;

/// Only a result can carry evidence of the outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolEvent {
    Call,
    Result { is_error: Option<bool> },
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
    /// one of the Claude interrupt texts.
    OwnerInterrupt,
    /// A command the owner ran with the `!` prefix: a top-level line no field places that opens
    /// with the Claude shell input tag. Its output is `Injected("shell-output")`.
    OwnerShell,
    Agent,
    Dispatch,
    /// Injected text, with its kind: a known `origin.kind`, `unknown`, `skill`, `meta`,
    /// `compact-summary`, `compact-boundary`, `model-refusal`, `api-error`, `harness-notice`,
    /// `copied-message`, `shell-output`, `command-output` or `fork-context`.
    Injected(String),
    /// A tool call or its result, with the tool's name where it is known.
    Tool(String, ToolEvent),
    /// An identified input channel whose caller may be a person or automation.
    Unattributed,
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
            Label::Tool(name, _) if name.is_empty() => "tool".to_string(),
            Label::Tool(name, _) => format!("tool {name}"),
            Label::Unattributed => "unattributed".to_string(),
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
            Label::Tool(..) => "tool",
            Label::Unattributed => "unattributed",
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
                | Label::Unattributed
                | Label::Unlabelled
        )
    }

    /// Whether `show --conversation` prints the line, per
    /// `design@transcript@conversation-view`. A line whose author the reader could not
    /// place stays, since the owner may have written it.
    pub(crate) fn in_conversation(&self) -> bool {
        match self {
            Label::Injected(kind) => matches!(
                kind.as_str(),
                // Codex records that a turn stopped without saying who stopped it. An error of
                // Claude's API ended a turn in the middle too.
                "unknown" | "compact-boundary" | "turn-aborted" | "api-error"
            ),
            _ => true,
        }
    }

    /// The lines `list --containing` and `show --from` read: what the owner typed.
    pub(crate) fn owner_typed(&self) -> bool {
        matches!(self, Label::Owner | Label::OwnerQueued)
    }
}

/// One kept line, or one kept content item of a line.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) evidence: Evidence,
    /// The line's number in its file, from 1.
    pub(crate) line: usize,
    pub(crate) event_id: Option<String>,
    pub(crate) cuts: Vec<crate::inventory::Cut>,
    pub(crate) label: Label,
    pub(crate) timestamp: String,
    pub(crate) text: String,
    /// For a tool call, its id; for a tool result, the id of the call it answers.
    pub(crate) tool_use_id: Option<String>,
}

/// Keep the entries `keep` accepts and move the cuts of all of them to `cuts`.
pub(crate) fn thin(
    entries: &mut Vec<Entry>,
    cuts: &mut Vec<crate::inventory::Cut>,
    keep: &dyn Fn(&Entry) -> bool,
) {
    entries.retain_mut(|e| {
        cuts.append(&mut e.cuts);
        keep(e)
    });
    entries.shrink_to_fit();
}

#[path = "reader/codex.rs"]
pub(crate) mod codex;

/// A query session owns the evidence, independent of provider storage.
#[derive(Default)]
pub(crate) struct Session {
    pub(crate) session_id: String,
    pub(crate) handle: String,
    pub(crate) file: String,
    pub(crate) forked_from: Option<String>,
    pub(crate) continued_by: Option<String>,
    pub(crate) entries: Vec<Entry>,
    pub(crate) subagents: Vec<Child>,
    /// How many more agents the session started, whose files were only counted.
    pub(crate) counted_subagents: usize,
    pub(crate) branches: Vec<String>,
    pub(crate) cwds: Vec<String>,
    pub(crate) first_timestamp: String,
    pub(crate) last_timestamp: String,
    pub(crate) compactions: usize,
    /// The cuts of the entries let go, in the order of the lines.
    pub(crate) cuts: Vec<crate::inventory::Cut>,
}

pub(crate) struct Child {
    pub(crate) file: String,
    /// The id as printed after the session's handle, which can be shortened.
    pub(crate) agent_id: String,
    pub(crate) full_id: String,
    pub(crate) agent_type: String,
    pub(crate) description: String,
    pub(crate) entries: Vec<Entry>,
}

impl Session {
    pub(crate) fn events(&self) -> impl Iterator<Item = &Entry> {
        self.entries
            .iter()
            .chain(self.subagents.iter().flat_map(|a| &a.entries))
    }

    /// Every text the harness cut in the session, whether or not its entry was kept.
    pub(crate) fn all_cuts(&self) -> impl Iterator<Item = &crate::inventory::Cut> {
        self.cuts.iter().chain(self.events().flat_map(|e| &e.cuts))
    }
}
