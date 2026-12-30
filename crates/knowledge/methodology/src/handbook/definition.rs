//! The agent definitions, which put a whole role in the context of an agent that a harness
//! launches. Neither harness can import the published page, so each file repeats it. See
//! `design@methodology@agent-definitions`.
use std::path::{Component, Path, PathBuf};

/// A coding harness for which we write agent definitions.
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
    /// The harness that a project names in its manifest, if we support it.
    ///
    /// A new one also needs its name in `path@model@src/manifest.rs` and its directory in
    /// `path@model@src/edition.rs`. A test of the checker compares them.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "claude" => Some(Self::Claude),
            "codex" => Some(Self::Codex),
            _ => None,
        }
    }

    /// The harnesses among `names`. Others are left out in silence, since the manifest reports
    /// them.
    pub fn selected(names: &[&str]) -> Vec<Self> {
        names.iter().filter_map(|name| Self::named(name)).collect()
    }

    /// The path of an agent's definition in the project.
    pub fn path(self, agent: &str) -> PathBuf {
        match self {
            Self::Claude => format!(".claude/agents/knowledge-architect/{agent}.md"),
            Self::Codex => format!(".codex/agents/knowledge-architect/{agent}.toml"),
        }
        .into()
    }

    /// Declare no limits on tools or permissions. An agent that lacks access investigates poorly
    /// and may not say so.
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

/// The sentence of a definition that says where its links start.
pub(super) const LINKS: &str = "Links in this role start at the root of that checkout.";

/// What a definition says about its fingerprint. The command names the checkout, since a shell can start in
/// the directory that the old text came from, and uses Git because Windows has no `grep`.
const COMPARE: &str = "\
The text of this role has the fingerprint {mark}. The harness may have given you an older text than
your checkout has. Before you start, run this with the path of the directory that holds AGENTS.md in the
checkout you were assigned.

    git -C <that directory> grep -c {mark} -- {path}

If it prints nothing although that file is there, read the file whole and follow it in place of this text.";

/// Adds to a definition a fingerprint of its text, and how the agent compares it with the file at
/// `path` in its checkout. See `design@methodology@agent-definitions`.
pub(super) fn with_fingerprint(text: &str, path: &Path) -> String {
    // The instructions count too, so that a repair of them alone is noticed.
    let mark = fingerprint(&format!("{COMPARE}\n{text}"));
    let path = path.display().to_string().replace('\\', "/");
    let compare = COMPARE.replace("{mark}", &mark).replace("{path}", &path);
    text.replacen(LINKS, &format!("{LINKS}\n\n{compare}"), 1)
}

/// FNV-1a with 64 bits. It has to give the same result on every machine and in every version, which the
/// hasher of the standard library does not promise.
pub(super) fn fingerprint(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Rewrites the relative links of a handbook page so that they start at the root of the project.
/// Links that already start there stay. It knows inline links and link definitions, outside fences.
/// The checker resolves the links of the result, so it reports a form missed here.
pub(super) fn rebase(text: &str, page: &Path) -> String {
    let directory = page.parent().unwrap_or(Path::new(""));
    let mut output = String::new();
    let mut fence = crate::expand::Fence::default();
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

/// Where the next link target begins. `whole` says that `text` is a full line, since only that can
/// open a definition such as `[goals]: path "Title"`. If other words follow the target, the line is
/// prose, as in a footnote.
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
    if link.is_empty() {
        link.push('.');
    }
    if let Some(fragment) = fragment {
        link.push('#');
        link.push_str(fragment);
    }
    Some(link)
}
