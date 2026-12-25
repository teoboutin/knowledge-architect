//! The parse of a crate's changelog. It never fails and reports no finding. What it could not read
//! is in [`Changelog::unread`].
//!
//! `design@model@changelog-entry-categories` explains the format. In detail:
//!
//! - The preamble is every line above the first version heading. If that heading is misspelt, the
//!   entries down to the next one are taken for preamble.
//! - A version heading is a level-two heading whose text is `Next release` or a version. Markdown
//!   decides what is a heading, so a line inside a fenced block is none.
//! - An entry starts with `- ` and continues on indented lines, with the blank lines between them.
//! - Every other line below the preamble is unread unless it is blank. That includes a heading of
//!   another level.
//!
//! A version the manifest lists as `unclassed` has entries without a tag. The parse does not know
//! the manifest, so it records a tag wherever it finds one and leaves the judgement to its caller.

use std::sync::LazyLock;

use regex::Regex;

use super::{Version, NEXT_RELEASE};
use crate::scan::Observation;

/// A crate's changelog, parsed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changelog {
    /// The lines above the first version heading, joined by `\n`, without the blank lines that end
    /// them. The whole text where there is no version heading.
    pub preamble: String,
    /// The sections, in the order of the file.
    pub sections: Vec<Section>,
    /// The lines below the first version heading that are neither a section's heading nor part of
    /// an entry. Blank ones are left out.
    pub unread: Vec<Unread>,
}

/// One section: a version heading and the entries under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// What the heading names.
    pub heading: Heading,
    /// The heading's line, one-based.
    pub line: u32,
    /// Its entries, in the order of the file.
    pub entries: Vec<Entry>,
}

/// What a version heading names. Its `Display` is the heading's text, after its `## `.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Heading {
    /// `## Next release`, the entries not yet released.
    NextRelease,
    /// `## <version>`, a released version.
    Version(Version),
}

impl std::fmt::Display for Heading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Heading::NextRelease => f.write_str(NEXT_RELEASE),
            Heading::Version(v) => v.fmt(f),
        }
    }
}

/// One entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its first line, one-based.
    pub line: u32,
    /// Everything after its `- `, with the lines of its continuation as written, joined by `\n`,
    /// without the blank lines that end it.
    pub raw: String,
    /// Its category and its class, where its first line opens `<category>, <class>: `.
    pub tag: Option<Tag>,
}

/// The label that opens an entry, `<category>, <word>: `.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The category, as written.
    pub category: String,
    /// The word in the class's place, as written. It may be no class, which
    /// [`Class::parse`](super::Class::parse) tells.
    pub class: String,
    /// The entry's text after its tag, continuation included.
    pub text: String,
}

/// A line the parse could not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// One-based.
    pub line: u32,
    /// The line as written.
    pub text: String,
}

impl Unread {
    /// How to repair an unread line, as the `changelog` check and the writers print it. `generate`
    /// runs no check it could refer to.
    pub const REPAIR: &str = "write it as an entry, `- <category>, <class>: <text>`, indent it \
         under the entry it continues, write it as a version heading, `## Next release` or \
         `## <major>.<minor>.<patch>` with no leading zero, no pre-release and no build metadata, \
         or remove it; an entry's category is its first tag, so a crate's changelog holds no \
         subsection heading";
}

static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^,:\n]+), ([A-Za-z]+): ").expect("the tag pattern compiles"));

/// Parse a crate's changelog. A line ends at a line feed, and a carriage return before it is
/// dropped. A lone carriage return ends no line, so the entries of a file that uses them disappear
/// into its preamble. Refuse such a file first if you must not lose any.
pub fn parse(text: &str) -> Changelog {
    // Take the headings from the Markdown reader. A line in a fenced block, or one indented four
    // spaces, only looks like a heading.
    let parsed = crate::source::md::parse(text);
    let headings: Vec<(u32, u8, String)> = crate::scan::scan(&parsed)
        .into_iter()
        .filter_map(|l| match l.what {
            Observation::Heading { level, text } => Some((l.line, level, text)),
            _ => None,
        })
        .collect();
    let heading_at = |n: u32| headings.iter().find(|(line, _, _)| *line == n);

    let mut out = Changelog::default();
    let mut preamble: Vec<&str> = Vec::new();
    let mut in_preamble = true;
    // Whether an entry is open, and the blank lines since its last line. They join it only once an
    // indented line follows them.
    let mut open = false;
    let mut blanks: Vec<&str> = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let n = i as u32 + 1;
        if let Some((_, level, heading)) = heading_at(n) {
            let section = (*level == 2)
                .then(|| section_heading(heading.trim()))
                .flatten();
            if let Some(heading) = section {
                in_preamble = false;
                open = false;
                blanks.clear();
                out.sections.push(Section {
                    heading,
                    line: n,
                    entries: Vec::new(),
                });
                continue;
            }
        }
        if in_preamble {
            preamble.push(line);
            continue;
        }
        let is_heading = heading_at(n).is_some();
        if line.trim().is_empty() {
            if open {
                blanks.push(line);
            }
            continue;
        }
        // Below the preamble, a section is always open.
        let section = out.sections.last_mut();
        if let (false, Some(rest), Some(section)) = (is_heading, line.strip_prefix("- "), section) {
            section.entries.push(Entry {
                line: n,
                raw: rest.to_string(),
                tag: None,
            });
            open = true;
            blanks.clear();
            continue;
        }
        let entry = out.sections.last_mut().and_then(|s| s.entries.last_mut());
        if let (false, true, true, Some(entry)) =
            (is_heading, open, line.starts_with([' ', '\t']), entry)
        {
            for blank in blanks.drain(..) {
                entry.raw.push('\n');
                entry.raw.push_str(blank);
            }
            entry.raw.push('\n');
            entry.raw.push_str(line);
            continue;
        }
        open = false;
        blanks.clear();
        out.unread.push(Unread {
            line: n,
            text: line.to_string(),
        });
    }
    while preamble.last().is_some_and(|l| l.trim().is_empty()) {
        preamble.pop();
    }
    out.preamble = preamble.join("\n");
    for entry in out.sections.iter_mut().flat_map(|s| s.entries.iter_mut()) {
        entry.tag = TAG.captures(&entry.raw).and_then(|c| {
            Some(Tag {
                category: c.get(1)?.as_str().to_string(),
                class: c.get(2)?.as_str().to_string(),
                text: entry.raw[c.get(0)?.end()..].to_string(),
            })
        });
    }
    out
}

/// The section a level-two heading's text names, or `None`.
fn section_heading(text: &str) -> Option<Heading> {
    if text == NEXT_RELEASE {
        return Some(Heading::NextRelease);
    }
    Version::parse(text).map(Heading::Version)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Changelog of a\n\nIts preamble.\n\n## Next release\n\n\
        - Migration, minor: a change\n  that goes on\n\n  past a blank line\n- New features, patch: one more\n\n\
        ## 0.2.0\n\n- an entry with no tag\n";

    /// Blank lines inside an entry are kept as written. Those that end the preamble or an entry are
    /// dropped.
    #[test]
    fn the_preamble_the_sections_and_the_entries_are_read() {
        let log = parse(LOG);
        assert_eq!(log.preamble, "# Changelog of a\n\nIts preamble.");
        assert_eq!(log.sections.len(), 2);
        assert_eq!(log.sections[0].heading, Heading::NextRelease);
        assert_eq!(log.sections[0].line, 5);
        let first = &log.sections[0].entries[0];
        assert_eq!(first.line, 7);
        let tag = first.tag.as_ref().expect("a tag");
        assert_eq!(tag.category, "Migration");
        assert_eq!(tag.class, "minor");
        assert_eq!(tag.text, "a change\n  that goes on\n\n  past a blank line");
        assert_eq!(
            log.sections[0].entries[1].raw,
            "New features, patch: one more"
        );
        assert_eq!(
            log.sections[1].heading,
            Heading::Version(Version::parse("0.2.0").unwrap())
        );
        assert_eq!(log.sections[1].entries[0].tag, None);
        assert!(log.unread.is_empty(), "{:?}", log.unread);
    }

    /// `### 0.1.9` names a version at the wrong level and must not open a section. The heading
    /// inside the fenced block is text of its entry.
    #[test]
    fn a_line_of_no_grammar_is_unread() {
        let log = parse(
            "# P\n\n## 0.2.0\n\n### Migration\n\n- Migration, minor: a\n\n  ```text\n  ## 9.9.9\n  ```\n\
             A paragraph line\n## Not a version\n### 0.1.9\n",
        );
        assert_eq!(log.sections.len(), 1, "{:?}", log.sections);
        let unread: Vec<u32> = log.unread.iter().map(|u| u.line).collect();
        assert_eq!(unread, [5, 12, 13, 14]);
        assert!(log.sections[0].entries[0].raw.contains("## 9.9.9"));
    }

    /// A changelog with CRLF line endings reads like the same text with LF.
    #[test]
    fn a_crlf_changelog_reads_as_its_lf_text() {
        assert_eq!(parse(&LOG.replace('\n', "\r\n")), parse(LOG));
    }

    /// Markdown reads an indented heading under an entry as a heading in the list item. It is
    /// unread, and does not continue the entry.
    #[test]
    fn an_indented_heading_under_an_entry_is_unread() {
        let log = parse("# P\n\n## 0.2.0\n\n- A, patch: x\n  ### Details\n");
        assert_eq!(log.sections[0].entries[0].raw, "A, patch: x");
        let unread: Vec<u32> = log.unread.iter().map(|u| u.line).collect();
        assert_eq!(unread, [6]);
    }

    /// An unread line ends the entry above it, or the indented line after it would join an entry it
    /// was not written for.
    #[test]
    fn an_unread_line_ends_the_entry_above_it() {
        let log = parse("# P\n\n## 0.2.0\n\n- A, patch: x\nstray\n  tail\n");
        assert_eq!(log.sections[0].entries[0].raw, "A, patch: x");
        let unread: Vec<&str> = log.unread.iter().map(|u| u.text.as_str()).collect();
        assert_eq!(unread, ["stray", "  tail"]);
    }

    /// A class written with a capital is a tag with a wrong class. `check` can then name the class,
    /// where it would otherwise report an entry without a tag.
    #[test]
    fn a_class_word_is_read_whatever_its_case() {
        let log = parse("# P\n\n## 0.2.0\n\n- Migration, Minor: x\n");
        let tag = log.sections[0].entries[0].tag.as_ref().expect("a tag");
        assert_eq!(
            (tag.category.as_str(), tag.class.as_str()),
            ("Migration", "Minor")
        );
    }
}
