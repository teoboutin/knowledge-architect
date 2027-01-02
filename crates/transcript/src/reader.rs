//! What a reader hands to the commands, the same for both harnesses. `claude` and `codex` each have
//! their own rules for finding files, sessions and authors.

#[path = "reader/event.rs"]
pub(crate) mod event;
use event::Evidence;

#[path = "reader/claude.rs"]
pub(crate) mod claude;

/// A call has no outcome. Its result can say whether it failed, and `None` means that it does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolEvent {
    Call,
    Result { is_error: Option<bool> },
}

/// What a kept line is, per `design@transcript@each-printed-line-is-labelled-by-author`.
///
/// For a new label, look at `never_cut`, `in_conversation` and `owner_typed` below. The compiler
/// does not ask for it there. `list` takes every role that begins with `owner` as a sign that the
/// owner took part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Label {
    Owner,
    OwnerAnswer,
    OwnerQueued,
    OwnerCommand,
    /// The owner stopped the turn. The harness writes the line.
    OwnerInterrupt,
    /// A command that the owner ran with `!`. Its output is `Injected("shell-output")`.
    OwnerShell,
    Agent,
    Dispatch,
    /// Text from the harness or another agent, with its kind. `unknown` is an origin that the
    /// reader does not know. `show --conversation` leaves a new kind out unless
    /// [`Label::in_conversation`] names it, and [`Evidence::from_label`] takes it for the harness's
    /// words.
    Injected(String),
    /// A tool call or its result, with the tool's name. The name is empty for a result whose call
    /// was not found.
    Tool(String, ToolEvent),
    /// A prompt through a channel that a person and a program can both use.
    Unattributed,
    /// No rule says who wrote the line.
    Unlabelled,
}

impl Label {
    /// The label as printed. Its first word is the role, which `--role` takes.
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

    /// The first word of [`Label::display`].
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

    /// Whether `show` prints the text whole without `--full`, as it does for what a person or an
    /// agent said and for a line of unknown author.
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

    /// Whether `show --conversation` prints the line, per `design@transcript@conversation-view`.
    pub(crate) fn in_conversation(&self) -> bool {
        match self {
            Label::Injected(kind) => matches!(
                kind.as_str(),
                // An unknown author can be the owner. The others mark a break, without which the
                // agent's last words read as something it went on to do.
                "unknown" | "compact-boundary" | "turn-aborted" | "api-error"
            ),
            _ => true,
        }
    }

    /// What the owner typed as a message. `--containing`, `--from` and `--to` read these lines
    /// alone.
    pub(crate) fn owner_typed(&self) -> bool {
        matches!(self, Label::Owner | Label::OwnerQueued)
    }
}

/// One kept line, or one content item of it, so several entries can have the same line number.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) evidence: Evidence,
    /// The line's number in its file, from 1.
    pub(crate) line: usize,
    pub(crate) event_id: Option<String>,
    pub(crate) cuts: Vec<crate::inventory::Cut>,
    pub(crate) label: Label,
    /// Why an `owner` line may not hold the owner's own or final words. It stands beside the label,
    /// since a label of its own would hide the line from `--role owner`.
    pub(crate) owner_note: Option<String>,
    /// The file that `line` counts in, where it is not the one that the title of the agent names.
    /// Only an agent stored twice has such entries.
    pub(crate) other_file: Option<String>,
    pub(crate) timestamp: String,
    pub(crate) text: String,
    /// For a tool call, its id; for a tool result, the id of the call it answers.
    pub(crate) tool_use_id: Option<String>,
}

impl Entry {
    /// The label with its note, for a reader who may quote the line, and with the other file that
    /// holds it.
    pub(crate) fn label_and_note(&self) -> String {
        let mut label = self.label.display();
        if let Some(note) = &self.owner_note {
            label += &format!(" ({note})");
        }
        if let Some(file) = &self.other_file {
            label += &format!(" (in {file})");
        }
        label
    }
}

/// Keep the entries that `keep` accepts. The cuts of all of them move to `cuts`, since they are
/// counted either way.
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

/// A session as the commands see it, whichever harness stored it. The reader of Codex leaves some
/// fields at their default, so the compiler does not ask for a new one there.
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
