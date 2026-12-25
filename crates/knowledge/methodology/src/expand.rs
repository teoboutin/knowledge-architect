//! Expands the fragments and drops the `%%` comments of a handbook source. It works on the texts it
//! is given and reads no file.
use std::collections::BTreeMap;

const LIMIT: usize = 1024 * 1024;

pub(crate) fn name(key: &str) -> Result<(), String> {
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
    depth: usize,
}

/// Expands texts against one set of fragments. All of them share one budget of 1 MiB, and each use
/// of a fragment counts.
///
/// Every line of a fenced block stays as written, even one that looks like a comment or a fragment.
pub(crate) struct Expander<'a> {
    fragments: &'a BTreeMap<String, String>,
    cache: BTreeMap<String, Expansion>,
    stack: Vec<String>,
    budget: usize,
}

impl<'a> Expander<'a> {
    /// Expands every fragment at once, so that a broken one is reported even if nothing uses it.
    ///
    /// # Errors
    ///
    /// A fragment name is invalid or reserved, or a fragment is malformed, empty, missing,
    /// recursive or too large.
    pub(crate) fn new(fragments: &'a BTreeMap<String, String>) -> Result<Self, String> {
        let mut expander = Self {
            fragments,
            cache: BTreeMap::new(),
            stack: Vec::new(),
            budget: LIMIT,
        };
        for key in fragments.keys() {
            name(key)?;
            expander.fragment(key)?;
        }
        Ok(expander)
    }

    /// Expands one document and removes its last line break. With `allow_empty` it can hold nothing
    /// but comments, as an introduction may.
    ///
    /// # Errors
    ///
    /// A comment is indented, a fragment reference is malformed or fails, a fence stays open, the
    /// budget is spent, or the text is empty without `allow_empty`.
    pub(crate) fn document(&mut self, source: &str, allow_empty: bool) -> Result<String, String> {
        self.stack.clear();
        self.expand(source, allow_empty).map(|e| e.text)
    }

    fn fragment(&mut self, key: &str) -> Result<(), String> {
        if let Some(cached) = self.cache.get(key) {
            if self.stack.len() + cached.depth > 64 {
                return Err(format!("fragment {key} exceeds 64 levels"));
            }
            return Ok(());
        }
        if self.stack.len() >= 64 || self.stack.iter().any(|k| k == key) {
            return Err(format!(
                "recursive or deep fragment {key} via {:?}",
                self.stack
            ));
        }
        let fragments = self.fragments;
        let text = fragments
            .get(key)
            .ok_or_else(|| format!("missing fragment {key}"))?;
        self.stack.push(key.into());
        let result = self
            .expand(text, false)
            .map_err(|e| format!("fragment {key}: {e}"))?;
        self.stack.pop();
        self.cache.insert(key.into(), result);
        Ok(())
    }

    fn expand(&mut self, text: &str, allow_empty: bool) -> Result<Expansion, String> {
        let mut rendered = String::new();
        let mut depth = 1;
        let mut fence = Fence::default();
        for (index, line) in text.lines().enumerate() {
            let fenced = fence.fenced(line);
            let content = if fenced {
                line
            } else if line.trim_start().starts_with("%%") {
                if !line.starts_with("%%") {
                    return Err(format!("ambiguous comment at line {}", index + 1));
                }
                continue;
            } else if line.contains("{{fragment") {
                let key = line
                    .strip_prefix("{{fragment:")
                    .and_then(|s| s.strip_suffix("}}"))
                    .ok_or("expected a whole fragment line")?;
                self.fragment(key)?;
                let child = &self.cache[key];
                depth = depth.max(1 + child.depth);
                child.text.as_str()
            } else {
                line
            };
            self.budget = self
                .budget
                .checked_sub(content.len() + 1)
                .ok_or("expanded guidance exceeds 1 MiB")?;
            rendered.push_str(content);
            rendered.push('\n');
        }
        if fence.0.is_some() {
            return Err("unclosed code fence in guidance source".into());
        }
        if !allow_empty && rendered.trim().is_empty() {
            return Err("empty guidance".into());
        }
        rendered.pop();
        Ok(Expansion {
            text: rendered,
            depth,
        })
    }
}

/// Whether a line is inside a fenced block, by the rules of CommonMark.
///
/// A fence is a run of at least three backticks or tildes, indented by at most three spaces. It
/// ends at a run of the same character that is at least as long and has only spaces after it. A
/// fence left open runs to the end of the text.
#[derive(Default)]
pub(crate) struct Fence(Option<(char, usize)>);

impl Fence {
    /// Reads the next line, given without its line break, and says whether it belongs to a fenced
    /// block. The opening and closing lines do.
    pub(crate) fn fenced(&mut self, bare: &str) -> bool {
        let trimmed = bare.trim_start_matches(' ');
        let indent = bare.len() - trimmed.len();
        let run = |c: char| trimmed.chars().take_while(|&x| x == c).count();
        match self.0 {
            None if indent <= 3 => {
                for c in ['`', '~'] {
                    let len = run(c);
                    // Three backticks with another one later in the line are inline code.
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
