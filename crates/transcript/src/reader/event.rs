//! Who supplied an entry, apart from the label that the commands print.
use super::{Label, ToolEvent};
use serde::Serialize;

/// Who supplied an entry, as far as its source tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) enum Actor {
    /// The person, in an interactive session.
    Owner,
    /// The agent of this file, its tool calls included.
    Agent,
    /// The agent or the script that assigned the work.
    Dispatcher,
    /// Another session.
    Peer,
    /// The client itself, which also writes the notice that the owner interrupted.
    Harness,
    /// The result of a tool call.
    Tool,
    /// Nobody we can name.
    Unknown,
}

/// The attributed author of an entry, beside the role that the source recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Evidence {
    /// The role or the message type in the source.
    pub(crate) role: Option<String>,
    pub(crate) actor: Actor,
}

impl Evidence {
    pub(crate) fn from_label(role: Option<&str>, label: &Label) -> Self {
        let actor = match label {
            Label::Agent | Label::Tool(_, ToolEvent::Call) => Actor::Agent,
            Label::Tool(_, ToolEvent::Result { .. }) => Actor::Tool,
            Label::OwnerInterrupt => Actor::Harness,
            Label::Injected(kind) => match kind.as_str() {
                "unknown" => Actor::Unknown,
                "peer" => Actor::Peer,
                "coordinator" => Actor::Dispatcher,
                // A new kind of injected text lands here. Name it above if somebody else wrote it.
                _ => Actor::Harness,
            },
            Label::Owner
            | Label::OwnerAnswer
            | Label::OwnerCommand
            | Label::OwnerShell
            | Label::OwnerQueued => Actor::Owner,
            Label::Dispatch => Actor::Dispatcher,
            Label::Unattributed | Label::Unlabelled => Actor::Unknown,
        };
        Self {
            role: role.map(str::to_owned),
            actor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The harness records the role `user` for many lines that the owner did not write, such as a
    /// tool's result. The role alone would put them in the owner's mouth.
    #[test]
    fn a_recorded_user_role_is_no_attribution() {
        let result = Label::Tool(String::new(), ToolEvent::Result { is_error: None });
        for (label, actor) in [
            (Label::Owner, Actor::Owner),
            (Label::OwnerInterrupt, Actor::Harness),
            (Label::Unattributed, Actor::Unknown),
            (Label::Dispatch, Actor::Dispatcher),
            (result, Actor::Tool),
        ] {
            let evidence = Evidence::from_label(Some("user"), &label);
            assert_eq!(evidence.role.as_deref(), Some("user"));
            assert_eq!(evidence.actor, actor, "{label:?}");
        }
    }
}
