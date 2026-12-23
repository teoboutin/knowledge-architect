//! Agent definitions put a role in the context of the agent a harness
//! launches. Neither harness can import the published role, so each file
//! holds the whole text. See `design@methodology@agent-definitions`.
use std::path::PathBuf;

/// A coding harness whose agents we define.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Harness {
    /// Claude Code reads Markdown with a YAML header.
    Claude,
    /// Codex reads TOML.
    Codex,
}

#[derive(serde::Serialize)]
struct Codex<'a> {
    name: &'a str,
    description: &'a str,
    developer_instructions: &'a str,
}

impl Harness {
    /// Recognise the name a project declares. Other harnesses have no
    /// definitions here.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "claude" => Some(Self::Claude),
            "codex" => Some(Self::Codex),
            _ => None,
        }
    }

    pub(super) fn path(self, agent: &str) -> PathBuf {
        match self {
            Self::Claude => format!(".claude/agents/knowledge-architect/{agent}.md"),
            Self::Codex => format!(".codex/agents/knowledge-architect/{agent}.toml"),
        }
        .into()
    }

    /// Declare no tool or permission limits. An agent that lacks access
    /// investigates poorly and may say nothing about it.
    pub(super) fn render(
        self,
        name: &str,
        description: &str,
        text: &str,
    ) -> Result<String, String> {
        match self {
            // A JSON string is also a quoted YAML string.
            Self::Claude => serde_json::to_string(description)
                .map(|quoted| format!("---\nname: {name}\ndescription: {quoted}\n---\n\n{text}"))
                .map_err(|e| e.to_string()),
            Self::Codex => toml::to_string_pretty(&Codex {
                name,
                description,
                developer_instructions: text,
            })
            .map_err(|e| e.to_string()),
        }
    }
}
