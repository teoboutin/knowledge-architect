//! A project supplies one tracked source. Parsing never accesses a path,
//! invokes a worker or loads machine-local configuration.
use super::{Activity, Condition, Role};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const SOURCE: &str = ".knowledge-architect/methodology.toml";
const LIMIT: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    version: u32,
    #[serde(default)]
    fragments: BTreeMap<String, String>,
    #[serde(default)]
    addition: Vec<Addition>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Addition {
    pub id: String,
    pub activity: Activity,
    pub role: Role,
    #[serde(default)]
    pub when: Vec<Condition>,
    pub text: String,
    #[serde(skip)]
    pub fragments: BTreeSet<String>,
}

/// Validated additions in declaration order. Empty when a project has no source.
#[derive(Default)]
pub struct Project {
    pub(crate) additions: Vec<Addition>,
    pub(crate) revision: String,
}

impl Project {
    /// Validate every definition, including currently inactive additions.
    ///
    /// # Errors
    ///
    /// Unknown version, target or field, invalid or duplicate name,
    /// malformed, missing, recursive or unbounded fragment expansion.
    pub fn parse(source: &str) -> Result<Self, String> {
        Self::parse_inner(source).map_err(|e| format!("{SOURCE}: {e}"))
    }

    fn parse_inner(source: &str) -> Result<Self, String> {
        let Source {
            version,
            fragments,
            mut addition,
        } = toml::from_str(source).map_err(|e: toml::de::Error| e.to_string())?;
        if version != 1 {
            return Err(format!("unsupported target version {version}"));
        }
        let mut expanded = BTreeMap::new();
        let mut budget = LIMIT;
        for key in fragments.keys() {
            name(key)?;
            expand_fragment(key, &fragments, &mut expanded, &mut Vec::new(), &mut budget)?;
        }
        let mut names = BTreeSet::new();
        for entry in &mut addition {
            name(&entry.id)?;
            if entry.activity != Activity::Ground && entry.role != Role::Main {
                return Err(format!(
                    "addition {} targets a search role outside grounding",
                    entry.id
                ));
            }
            if !names.insert(&entry.id) {
                return Err(format!("duplicate addition {}", entry.id));
            }
            let Expansion { text, used, .. } = expand(
                &entry.text,
                &fragments,
                &mut expanded,
                &mut Vec::new(),
                &mut budget,
            )
            .map_err(|e| format!("addition {}: {e}", entry.id))?;
            entry.text = text;
            entry.fragments = used;
        }
        Ok(Self {
            additions: addition,
            revision: crate::delivery::digest(source.as_bytes()),
        })
    }
}

fn name(key: &str) -> Result<(), String> {
    if key.is_empty()
        || key.len() > 64
        || !key.starts_with(|c: char| c.is_ascii_lowercase())
        || key.starts_with("knowledge-architect")
        || !key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(format!("invalid or reserved name {key:?}"));
    }
    Ok(())
}

struct Expansion {
    text: String,
    used: BTreeSet<String>,
    depth: usize,
}
type Cache = BTreeMap<String, Expansion>;

fn expand_fragment(
    key: &str,
    fragments: &BTreeMap<String, String>,
    cache: &mut Cache,
    stack: &mut Vec<String>,
    budget: &mut usize,
) -> Result<(), String> {
    if let Some(cached) = cache.get(key) {
        if stack.len() + cached.depth > 64 {
            return Err(format!("fragment {key} exceeds 64 levels"));
        }
        return Ok(());
    }
    if stack.len() >= 64 || stack.iter().any(|k| k == key) {
        return Err(format!("recursive or deep fragment {key} via {stack:?}"));
    }
    let text = fragments
        .get(key)
        .ok_or_else(|| format!("missing fragment {key}"))?;
    stack.push(key.into());
    let result = expand(text, fragments, cache, stack, budget)
        .map_err(|e| format!("fragment {key}: {e}"))?;
    stack.pop();
    cache.insert(key.into(), result);
    Ok(())
}

fn expand(
    text: &str,
    fragments: &BTreeMap<String, String>,
    cache: &mut Cache,
    stack: &mut Vec<String>,
    budget: &mut usize,
) -> Result<Expansion, String> {
    let mut rendered = String::new();
    let mut used = BTreeSet::new();
    let mut depth = 1;
    let mut fence = Fence::default();
    for (index, line) in text.lines().enumerate() {
        let fenced = fence.fenced(line);
        if line.trim_start().starts_with("%%") {
            if fenced || !line.starts_with("%%") {
                return Err(format!("ambiguous comment at line {}", index + 1));
            }
            continue;
        }
        let content = if line.contains("{{fragment") {
            let key = line
                .strip_prefix("{{fragment:")
                .and_then(|s| s.strip_suffix("}}"))
                .ok_or("expected a whole fragment line")?;
            expand_fragment(key, fragments, cache, stack, budget)?;
            let child = &cache[key];
            depth = depth.max(1 + child.depth);
            used.insert(key.to_string());
            used.extend(child.used.iter().cloned());
            child.text.as_str()
        } else {
            line
        };
        *budget = budget
            .checked_sub(content.len() + 1)
            .ok_or("expanded guidance exceeds 1 MiB")?;
        rendered.push_str(content);
        rendered.push('\n');
    }
    if fence.0.is_some() {
        return Err("unclosed code fence in guidance source".into());
    }
    if rendered.trim().is_empty() {
        return Err("empty guidance".into());
    }
    rendered.pop();
    Ok(Expansion {
        text: rendered,
        used,
        depth,
    })
}

// Preserve the legacy authoring boundary while the installer remains independent.
/// Whether a line is inside a fenced block, read as CommonMark reads one.
///
/// A fence opens on a line indented by at most three spaces with a run of at least three
/// backticks or three tildes, and closes on a line indented by at most three spaces holding a run
/// of the same character at least as long, followed by spaces alone. A fence left open runs to
/// the end of the text.
#[derive(Default)]
struct Fence(Option<(char, usize)>);

impl Fence {
    /// Step over one line, its line break removed: whether the line itself is part of a fenced
    /// block, its opening and closing lines included.
    fn fenced(&mut self, bare: &str) -> bool {
        let trimmed = bare.trim_start_matches(' ');
        let indent = bare.len() - trimmed.len();
        let run = |c: char| trimmed.chars().take_while(|&x| x == c).count();
        match self.0 {
            None if indent <= 3 => {
                for c in ['`', '~'] {
                    let len = run(c);
                    // A backtick fence's info string holds no backtick.
                    if len >= 3 && !(c == '`' && trimmed[len..].contains('`')) {
                        self.0 = Some((c, len));
                        return true;
                    }
                }
                false
            }
            None => false,
            Some((c, len)) => {
                let closing = run(c);
                if indent <= 3
                    && closing >= len
                    && trimmed[closing..].trim_end_matches(' ').is_empty()
                {
                    self.0 = None;
                }
                true
            }
        }
    }
}
