//! Agent definitions put a role in the context of the agent a harness
//! launches. Neither harness can import the published role, so each file
//! holds the whole text. See `design@methodology@agent-definitions`.
use std::path::{Component, Path, PathBuf};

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

    /// The definitions a project's selection asks for. The manifest reports
    /// a name nobody supports.
    pub fn selected(names: &[&str]) -> Vec<Self> {
        names.iter().filter_map(|name| Self::named(name)).collect()
    }

    /// Where the definition of an agent goes, relative to the project.
    pub fn path(self, agent: &str) -> PathBuf {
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

/// Point the relative links of a handbook page at the same files from the
/// root of the project. Links the generator wrote already start there.
/// Only inline links outside fences change. The model checks the result,
/// so an unusual form is refused rather than published wrong.
pub(super) fn rebase(text: &str, page: &Path) -> String {
    let directory = page.parent().unwrap_or(Path::new(""));
    let mut output = String::new();
    let mut fence = crate::project::Fence::default();
    for line in text.lines() {
        if fence.fenced(line) {
            output.push_str(line);
        } else {
            let mut rest = line;
            while let Some((before, after)) = rest.split_once("](") {
                output.push_str(before);
                output.push_str("](");
                let end = after
                    .find(|c: char| c == ')' || c.is_whitespace())
                    .unwrap_or(after.len());
                let (target, tail) = after.split_at(end);
                output.push_str(&from_page(directory, target).unwrap_or(target.into()));
                rest = tail;
            }
            output.push_str(rest);
        }
        output.push('\n');
    }
    output
}

fn from_page(directory: &Path, target: &str) -> Option<String> {
    let (file, fragment) = match target.split_once('#') {
        Some((file, fragment)) => (file, Some(fragment)),
        None => (target, None),
    };
    if file.is_empty()
        || file.starts_with(['/', '<'])
        || file.contains([':', '\\'])
        || file.starts_with(super::ROOT)
    {
        return None;
    }
    let mut path = PathBuf::new();
    for part in directory.join(file).components() {
        match part {
            Component::Normal(name) => path.push(name),
            Component::ParentDir if path.pop() => {}
            Component::CurDir => {}
            _ => return None,
        }
    }
    let mut link = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    if let Some(fragment) = fragment {
        link.push('#');
        link.push_str(fragment);
    }
    Some(link)
}
