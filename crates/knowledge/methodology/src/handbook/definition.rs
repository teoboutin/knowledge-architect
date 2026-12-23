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
/// Inline links and link definitions outside fences change. The model checks
/// the result, so a form missed here is refused rather than published wrong.
pub(super) fn rebase(text: &str, page: &Path) -> String {
    let directory = page.parent().unwrap_or(Path::new(""));
    let mut output = String::new();
    let mut fence = crate::project::Fence::default();
    for line in text.lines() {
        if fence.fenced(line) {
            output.push_str(line);
        } else {
            let mut rest = line;
            while let Some(at) = target_start(rest, rest.len() == line.len()) {
                let (before, after) = rest.split_at(at);
                output.push_str(before);
                let end = after
                    .find(|c: char| matches!(c, ')' | '>') || c.is_whitespace())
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

/// Where the next link target begins. `whole` says that `text` is a full
/// line, which can open a definition such as `[goals]: path "Title"`. Other
/// words after the target mean that it is prose, as in a footnote.
fn target_start(text: &str, whole: bool) -> Option<usize> {
    let inline = text.find("](").map(|at| at + 2);
    let defined = || {
        let label = text.trim_start().strip_prefix('[')?;
        let (name, _) = label.split_once("]:")?;
        let start = text.len() - label.len() + name.len() + 2;
        let blank = text[start..].len() - text[start..].trim_start().len();
        let rest = text[start + blank..].trim_end();
        let title = rest
            .split_once(char::is_whitespace)
            .map_or("", |(_, title)| title.trim_start());
        let definition = !rest.is_empty()
            && !name.contains(']')
            && !name.starts_with('^')
            && (title.is_empty() || title.starts_with(['"', '\'', '(']));
        definition.then_some(start + blank)
    };
    let start = whole.then(defined).flatten().or(inline)?;
    Some(start + usize::from(text[start..].starts_with('<')))
}

fn from_page(directory: &Path, target: &str) -> Option<String> {
    let (file, fragment) = match target.split_once('#') {
        Some((file, fragment)) => (file, Some(fragment)),
        None => (target, None),
    };
    if file.is_empty()
        || file.starts_with('/')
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
    // An empty target would point nowhere.
    if link.is_empty() {
        link.push('.');
    }
    if let Some(fragment) = fragment {
        link.push('#');
        link.push_str(fragment);
    }
    Some(link)
}
