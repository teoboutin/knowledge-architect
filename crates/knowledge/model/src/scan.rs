//! One pass over a document's prose, producing typed observations.
//!
//! Every check reads observations rather than text, so the tree is walked once and each file
//! is read once. What a check may see is exactly what this module chose to record.
//!
//! **The scanner sees prose and nothing else.** `source` decides which byte ranges of a file
//! are prose at all — the whole of a markdown document, and a Rust file's comments — so this
//! module never asks whether a line is code. The implementation it replaces answered that
//! from a prefix, and three recorded defects came out of the guesses.
//!
//! **Rule numbers are not observed here.** An extension that reads them scans the same prose
//! itself, per `design@check@an-extension-builds-its-own-model`. References are recorded
//! inside backticks, since the grammar puts them there, and a fence leaves them live.
//!
//! **The scanner tokenizes references and does not resolve them.** A backticked span holding
//! an `@` is recorded as written; whether its head is a kind or an anchor is a fact about the
//! project, which `entity::candidate` reads with the manifest in hand. What the scanner does
//! decide on its own is shape: a slug definition and where it sits, and the unanchored path
//! lint, neither of which needs the manifest.

use std::sync::LazyLock;

use regex::Regex;

use crate::manifest::ISSUE_REGISTER;
use crate::source::{Parsed, ScopeKind};

/// Something a check might care about, found at a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Observation {
    /// A markdown heading outside a fence.
    Heading {
        /// The number of `#` marks, 1 to 6.
        level: u8,
        /// The text after the marks, a slug included, without a closing sequence of `#` or a
        /// trailing carriage return.
        text: String,
    },
    /// A slug written as `` `##<id>` `` in a shape that could define an entity, with where it
    /// sits.
    ///
    /// The id alone. Which anchor and which register it belongs to is where the document
    /// sits, which is a fact about the project rather than about the line; the entity table
    /// decides that, and decides that a slug at the wrong level or at a line head defines
    /// nothing.
    SlugDef {
        /// The slug's id, without the `##`.
        id: String,
        /// Where on its line the slug sits.
        site: SlugSite,
    },
    /// A backticked span holding an `@` and no whitespace, as written: the input of the
    /// reference grammar `` `<kind>@<anchor>@<id>` ``.
    ///
    /// Recorded whatever its head is, because the scanner has no manifest to ask. An email
    /// address in backticks is one of these and is silent downstream, under the candidate
    /// rule in `entity::candidate`. A span holding an angle bracket is not one: a placeholder
    /// such as `<kind>@<anchor>@<id>` is how the grammar is illustrated.
    Span(String),
    /// A backticked span shaped like a path, with no `@`: the unanchored-path lint's input.
    ///
    /// Recorded rather than dropped, so the check can name the grammar: dropped, it would be
    /// a pointer no check resolves and no reader is told about, which is how the retired bare
    /// form dangled silently through one relocation.
    UnanchoredPath(String),
    /// A backticked span that opens on one line and closes on the next, and that is a
    /// reference candidate or a path once its two halves are joined: the joined text.
    ///
    /// Read line by line, neither half is a closed span, so without this the pointer is
    /// resolved by nothing. It is reported rather than resolved: a renderer shows the line
    /// break as a space inside the span.
    WrappedSpan(String),
    /// A backticked span that is one word in the grammar `[a-z0-9]+(-[a-z0-9]+)*`, with no
    /// `@` and no `/`, outside a quotation: the bare-id lint's input. Every defined id has that
    /// shape, so a span naming one with no kind is recorded, and the lint reports it where the
    /// entity table defines that id.
    BareName(String),
    /// A token outside every backtick span and every quotation, shaped like a reference: a word,
    /// an `@`, and the rest of the token, holding no angle bracket. Whether the word is a kind
    /// and the segments are that kind's is the resolver's question, as for a [`Observation::Span`].
    UnquotedReference {
        /// The token, its trailing punctuation removed.
        token: String,
        /// Whether its paragraph also holds a backticked reference to an issue entry: the one
        /// place a pointer no checked form expresses may be written in plain text, per
        /// `design@methodology@plain-text-exceptions`.
        beside_issue: bool,
    },
    /// A word outside every backtick span and every quotation, in the id grammar with two or more
    /// segments, `[a-z0-9]+(-[a-z0-9]+)+`: the plain-word lint's input, reported where the entity
    /// table defines that id.
    ///
    /// A word is bounded on both sides by no letter, digit, hyphen, `/`, `@`, `#` or brace, and is
    /// followed by no `.` before a letter or a digit, and sits in no URL and no HTML comment, so a file name or a path holding an id is
    /// no word and an id that ends a sentence is one.
    PlainWord(String),
    /// A markdown link's target, as written.
    ///
    /// Resolution is the consumer's: a design README's naming check resolves it against the
    /// linking document's own directory, the way a renderer would.
    Link(String),
}

/// Where a `` `##<id>` `` was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlugSite {
    /// At the end of a heading of this level.
    Heading(u8),
    /// In a table cell, which defines nothing.
    Cell,
    /// At the head of a plain line: the form that predates the heading rule.
    LineHead,
    /// In the middle of a line, where a pointer belongs and a definition cannot be.
    Inline,
}

/// An observation with the line it sits on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located {
    /// One-based, as an editor counts.
    pub line: u32,
    /// What was observed there.
    pub what: Observation,
}

/// A heading of any level markdown has, so that a register may declare its entries at any
/// of them and a heading there is seen. Up to three spaces of indentation, as markdown reads
/// one: the slug pattern below takes an indented heading too, and a heading the two patterns
/// disagreed on defined an entry that the unslugged-heading check could not see. A closing
/// sequence of `#` after a space is no part of the text, as markdown reads it: a section title
/// written `## Arguments ##` is the section "Arguments". The marks are followed by a space or
/// a tab, as markdown asks: `\s` would take a no-break space too, where markdown reads no
/// heading. A trailing carriage return is no part of the text, so a CRLF file reads the same.
static HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}(#{1,6})[ \t]+(.+?)(?:[ \t]+#+)?[ \t\r]*$").unwrap());
/// The first slug in a heading of ANY level, or a slug at the head of a plain line. The id is
/// `[a-z0-9]+(-[a-z0-9]+)*`, one segment or more, so that a slug of one segment is reported where
/// it is defined, per `design@model@two-segment-ids`, rather than read as no slug.
///
/// The heading form takes the slug anywhere in the heading, so the statement may precede it:
/// a heading reads as an outline entry, which a slug alone does not. Requiring text AFTER the
/// slug is what made a heading carrying nothing else invisible. Every level is matched so
/// that the entity table can report a level-one or level-five slug as misplaced rather than
/// see nothing; which levels define is its decision, not this pattern's.
static SLUG_SITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(#{1,6})[ \t]+.*?(`##([a-z0-9]+(?:-[a-z0-9]+)*)`)|(`##([a-z0-9]+(?:-[a-z0-9]+)*)`))",
    )
    .unwrap()
});
/// Every slug-shaped span in a line. In a table row each is recorded as a cell; elsewhere,
/// one the pattern above did not take is a mention where a reference belongs. Both are
/// recorded so the table can report them rather than see nothing.
static SLUG_ANY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`##([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap());
/// A backticked span holding an `@`, no whitespace, no backtick and no angle bracket: the
/// reference grammar's input, recorded as written.
///
/// Permissive on purpose. A `..`, a `.` segment, a leading `/` or a wrong segment count
/// still parses as a span, so the check reports the cause rather than the span falling to
/// the unanchored lint with nothing naming what is wrong. An angle bracket excludes the span
/// because that is how a placeholder illustrates the grammar.
static AT_SPAN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([^\s`<>@]*@[^\s`<>]*)`").unwrap());
/// A backticked span of path characters holding a slash and no `@`: the unanchored-path
/// lint's input. The path is the second group and a suffix, when there is one, the third.
///
/// A span holding a space, an angle bracket, or a colon anywhere but in a line suffix is not
/// path-shaped, which is what lets meta-notation like a bracketed placeholder document the
/// syntax without a carve-out. Requiring two segments is what keeps prose livable: a single
/// segment with a trailing slash names a nearby directory, the way a bare filename names a
/// file, and neither is a pointer. The suffix is read by [`path_shaped`].
static PATH_SHAPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"`(([\w.*+-]*/[\w.*/+-]*?)(:\d+(?:-\d+)?|#[A-Za-z][\w-]*)?)`").unwrap()
});
/// The same, over the whole of a span's text joined across a line break.
static PATH_WHOLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(([\w.*+-]*/[\w.*/+-]*?)(:\d+(?:-\d+)?|#[A-Za-z][\w-]*)?)$").unwrap()
});
/// A backticked span that is one word in the id grammar: a bare name, as [`Observation::BareName`]
/// records it.
static BARE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap());
/// The same, over the whole of a span's text joined across a line break.
static NAME_WHOLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());
/// A word in the id grammar of two or more segments, [`Observation::PlainWord`]'s candidate. Its
/// bounds are checked by [`bounded`], since the pattern engine has no look-around.
static PLAIN_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z0-9]+(?:-[a-z0-9]+)+").unwrap());
/// A token that opens with a word and an `@`, [`Observation::UnquotedReference`]'s candidate.
static AT_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z0-9][a-z0-9-]*@[^\s`]*").unwrap());
/// An HTML comment inside a line, or a URL, which no lint on ids reads.
static HIDDEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--.*?-->|[A-Za-z][A-Za-z0-9+.-]*://[^\s)>\]]*").unwrap());
/// A list item's marker or a table row's pipe at the head of a line: each opens a block of its own,
/// which ends a paragraph for a quotation and for the issue reference beside a token.
static BLOCK_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]\s|\d+[.)]\s|\|)").unwrap());
/// A backtick pair on one line, which is how a fenced line is read for code spans.
static BACKTICKED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
/// A reference candidate as [`AT_SPAN`] reads one, over the whole of a span's text joined
/// across a line break.
static AT_WHOLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^\s`<>@]*@[^\s`<>]*$").unwrap());
/// A markdown inline link: `[text](target)`, `[text](<target>)`, either with a title after
/// it in double quotes, single quotes or parentheses. A bare target holds no space; an angle-bracketed one may,
/// as CommonMark reads it. The target is the first or the second group.
static MD_LINK: LazyLock<Regex> = LazyLock::new(|| {
    // A bare target holds balanced parentheses, as CommonMark's link destination does, so
    // `[a](a(b).rs)` links to `a(b).rs`. The `regex` crate has no recursion, so the pattern nests
    // three levels of parentheses, the least CommonMark says an implementation should support, per
    // `path@model@docs/grounding/commonmark-link-destinations.md`. A target nested deeper, or with
    // an unbalanced `(`, falls to the last branch, which reads it up to its first `)`, so the link
    // check reports it rather than skipping it in silence, per `design@model@a-failed-parse-is-loud`;
    // written in angle brackets, which the first branch reads whole, it resolves.
    Regex::new(concat!(
        r#"\[[^\]]*\]\((?:<([^>]*)>|((?:[^()\s<]|\((?:[^()\s<]|\((?:[^()\s<]|\([^()\s<]*\))*\))*\))+)|([^)\s<]+))"#,
        r#"(?:\s+(?:"[^"]*"|'[^']*'|\([^)]*\)))?\s*\)"#
    ))
    .unwrap()
});
/// A markdown link definition, `[label]: target`, at the head of a line: what a
/// reference-style link `[text][label]` resolves through. A label opening with `^` is a
/// footnote, whose definition holds text rather than a target.
static LINK_DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}\[[^\]^][^\]]*\]:\s*(?:<([^>]*)>|(\S+))").unwrap());

/// Whether a captured path and its suffix make a path: two segments or more, and a suffix only
/// after a file with an extension.
///
/// A line suffix, `:12` or `:12-14`, and a heading fragment after a `#` point into a file, so
/// they keep a span a path: the first is what an editor prints for a location. The extension
/// is what tells that apart from an image tag, `postgres:16`, and an issue number, `rust#12`,
/// which name no file here.
fn path_shaped(path: &str, suffix: Option<&str>) -> bool {
    let segments = path.split('/').filter(|s| !s.is_empty()).count();
    let file = path.rsplit('/').next().unwrap_or("");
    segments >= 2
        && (suffix.is_none()
            || file
                .rsplit_once('.')
                .is_some_and(|(_, ext)| !ext.is_empty()))
}

/// Whether a span's text, joined across a line break, is a pointer.
fn pointer_shaped(text: &str) -> bool {
    AT_WHOLE.is_match(text)
        || PATH_WHOLE
            .captures(text)
            .is_some_and(|c| path_shaped(&c[2], c.get(3).map(|m| m.as_str())))
}

/// A code span still open at the end of a line.
struct OpenSpan {
    /// The length of the backtick run that opened it, which only a run as long closes.
    run: usize,
    /// The line it opened on.
    line: u32,
    /// Its text on that line, after the opening run.
    head: String,
    /// Whether it has already crossed a line holding no closing run: a span over three lines
    /// or more is no wrapped pointer.
    crossed: bool,
    /// Whether it opened inside a quotation, where no lint on ids reads it.
    quoted: bool,
}

/// Read a line's backtick runs as CommonMark does: a code span opens with a run of backticks
/// and closes with a run of the same length, and outside a span a backslash escapes the
/// character after it.
///
/// `open` is the run length of a span the previous line left open. The result is where this
/// line closes that span, as the byte offset of the closing run, and the span this line leaves
/// open: its run length, and the byte offset its text starts at when it opened on this line.
fn ticks(line: &str, mut open: Option<usize>) -> (Option<usize>, Option<(usize, Option<usize>)>) {
    let b = line.as_bytes();
    let handed = open.is_some();
    let mut close = None;
    let mut from = None;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if open.is_none() => i += 2,
            b'`' => {
                let start = i;
                while i < b.len() && b[i] == b'`' {
                    i += 1;
                }
                match open {
                    None => {
                        open = Some(i - start);
                        from = Some(i);
                    }
                    Some(run) if run == i - start => {
                        if handed && close.is_none() {
                            close = Some(start);
                        }
                        open = None;
                        from = None;
                    }
                    Some(_) => {}
                }
            }
            _ => i += 1,
        }
    }
    (close, open.map(|run| (run, from)))
}

/// The pointer two halves of a span make, joined across the line break, if they make one.
///
/// The half before the break must hold an `@` or a `/`: a pointer broken by a wrap starts on
/// the first line, and a span whose first half is a plain word before a path is
/// rendered with a space between the two and is no pointer.
fn joined(head: &str, tail: &str) -> Option<String> {
    let (head, tail) = (head.trim(), tail.trim());
    if tail.is_empty() || !head.contains(['@', '/']) {
        return None;
    }
    let text = format!("{head}{tail}");
    pointer_shaped(&text).then_some(text)
}

/// The name two halves of a span make when the break falls after one of its hyphens, if the
/// joined text is one word in the id grammar.
fn joined_name(head: &str, tail: &str) -> Option<String> {
    let (head, tail) = (head.trim(), tail.trim());
    if tail.is_empty() || !head.ends_with('-') {
        return None;
    }
    let text = format!("{head}{tail}");
    NAME_WHOLE.is_match(&text).then_some(text)
}

/// Whether a [`PLAIN_WORD`] match at `start..end` of `line` is a word: no letter, digit,
/// hyphen, `/`, `@`, `#` or brace on either side, and no `.` followed by a letter or a digit after
/// it.
///
/// A file name, a path, a reference, a slug written with its hashes, a template's placeholder
/// such as the `{{slug:<id>}}` that defines a section in a shipped text's source, and a longer
/// word holding the id are then no word, and an id that ends a sentence is one. A match the pattern began
/// inside a longer word is refused by its left side, so refusing it loses no word after it.
fn bounded(line: &str, start: usize, end: usize) -> bool {
    let joins = |c: char| c.is_alphanumeric() || matches!(c, '-' | '/' | '@' | '#' | '{' | '}');
    let before = line[..start].chars().next_back();
    let mut after = line[end..].chars();
    let next = after.next();
    !before.is_some_and(joins)
        && !next.is_some_and(joins)
        && !(next == Some('.') && after.next().is_some_and(|c| c.is_alphanumeric()))
}

/// Where a reference-shaped token that starts at `start` of `line` ends, or `None` when the
/// token is no candidate: it must start after a character that is no letter, digit, `@`, `/`, `.`
/// or backtick, and hold no angle bracket, which marks a placeholder.
///
/// The token runs to the next whitespace, less the punctuation that ends a sentence or a clause,
/// `.`, `,`, `;`, `:`, `)`, `!` and `?`, and the markdown that closes an emphasis, a link's text or
/// a quotation around it, `*`, `_`, `]`, `"` and `'`: a pointer written in prose is followed by
/// either, and neither is part of a reference.
fn token_end(line: &str, start: usize, end: usize) -> Option<usize> {
    let opens = |c: char| c.is_alphanumeric() || matches!(c, '@' | '/' | '.' | '`');
    if line[..start].chars().next_back().is_some_and(opens) {
        return None;
    }
    // A reference holds no `]` and no apostrophe, so one ends the token where it closes a link's
    // text, as in `[<reference>](<url>)`, or opens a possessive, whatever follows it.
    let end = line[start..end]
        .find([']', '\'', '’'])
        .map_or(end, |i| start + i);
    let token = line[start..end]
        .trim_end_matches(['.', ',', ';', ':', ')', '!', '?', '*', '_', ']', '"', '\'']);
    (!token.contains(['<', '>'])).then_some(start + token.len())
}

/// The byte ranges of `line` that a quotation covers, `open` carrying a quotation the previous
/// line of the paragraph left open, and left holding one this line leaves open.
///
/// A quotation is text between `"` and `"`, or `“` and `”`, and a blockquote line, opening with
/// `>`, is one entire. A mark inside a code span, as `code` answers by its offset in the line,
/// opens or closes nothing. The caller ends an open quotation at the paragraph's end, so one left
/// open cannot silence the rest of a file.
fn quoted(
    line: &str,
    open: &mut Option<char>,
    code: impl Fn(usize) -> bool,
    fenced: bool,
) -> Vec<(usize, usize)> {
    // A fenced line opening with `>` is code, a prompt or an operator, and no blockquote.
    if !fenced && line.trim_start().starts_with('>') {
        return vec![(0, line.len())];
    }
    // Most lines hold no quotation mark and inherit no quotation: nothing to walk.
    if open.is_none() && !line.contains(['"', '“']) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut from = open.map(|_| 0);
    for (i, c) in line.char_indices() {
        if code(i) {
            continue;
        }
        match (*open, c) {
            (None, '"' | '“') => {
                *open = Some(if c == '"' { '"' } else { '”' });
                from = Some(i);
            }
            (Some(close), c) if c == close => {
                out.push((from.unwrap_or(0), i + c.len_utf8()));
                *open = None;
                from = None;
            }
            _ => {}
        }
    }
    if let Some(from) = from {
        out.push((from, line.len()));
    }
    out
}

/// The lines of the headings markdown reads in a document and [`scan`] does not: each section
/// the parser opened whose first line `HEADING` does not read. That is a setext heading, a
/// line underlined with `=` or `-`; a heading that follows a list marker or a block-quote
/// marker on its line; and a heading with no text.
///
/// Only a markdown parse holds sections, so a Rust file yields none.
pub(crate) fn unread_headings(parsed: &Parsed) -> Vec<u32> {
    let mut lines: std::collections::HashMap<u32, &str> = std::collections::HashMap::new();
    for region in &parsed.prose {
        // The piece after a final newline is past the region's last line, and `file_line`
        // maps it onto that line, so the first text a line is given is its own.
        for (i, line) in region.text.split('\n').enumerate() {
            lines.entry(region.file_line(i)).or_insert(line);
        }
    }
    parsed
        .scopes
        .iter()
        .filter(|s| matches!(s.kind, ScopeKind::Section(_)))
        .map(|s| s.first)
        .filter(|n| !lines.get(n).is_some_and(|l| HEADING.is_match(l)))
        .collect()
}

/// What one paragraph carries across its lines for the lints on text outside backticks.
///
/// A paragraph is a run of lines between blank lines, a heading being one of its own, and it ends
/// too where a fence opens or closes, at a list item, at a table row and at a commented-out line.
/// In a Rust comment the same holds, since a doc comment's content is markdown, per
/// `design@model@grammars-not-prefixes`, so a blank comment line ends a paragraph too.
#[derive(Default)]
struct Paragraph {
    /// A quotation a line left open, by the mark that closes it.
    quote: Option<char>,
    /// Whether a line of the paragraph holds a backticked reference to an issue entry.
    beside_issue: bool,
    /// The reference-shaped tokens seen so far, by line, written out at the paragraph's end,
    /// once whether it holds a reference to an issue entry is known.
    tokens: Vec<(u32, String)>,
}

impl Paragraph {
    fn end(&mut self, out: &mut Vec<Located>) {
        let beside_issue = self.beside_issue;
        out.extend(self.tokens.drain(..).map(|(line, token)| Located {
            line,
            what: Observation::UnquotedReference {
                token,
                beside_issue,
            },
        }));
        *self = Paragraph::default();
    }
}

/// The line of a frontmatter block that sets `name`, where the document opens with one.
///
/// Its value is the name a skill or an agent is defined by, not a mention of it, so the
/// plain-word lint does not read it.
fn frontmatter_name_line(parsed: &Parsed) -> Option<u32> {
    parsed.frontmatter.as_ref()?;
    let region = parsed.prose.first()?;
    let mut lines = region.text.split('\n').enumerate();
    lines.next().filter(|(_, l)| l.trim_end() == "---")?;
    for (i, line) in lines {
        if line.trim_end() == "---" {
            return None;
        }
        if line.starts_with("name:") {
            return Some(region.file_line(i));
        }
    }
    None
}

/// Scan one parsed document.
pub(crate) fn scan(parsed: &Parsed) -> Vec<Located> {
    let fenced: std::collections::HashSet<u32> = parsed.fenced.iter().copied().collect();
    let inert: std::collections::HashSet<u32> = parsed.inert.iter().copied().collect();
    let name_line = frontmatter_name_line(parsed);
    let mut out = Vec::new();
    // Recorded at the line the span opens on, which the per-line `push` below cannot name.
    let mut wrapped = Vec::new();
    // Recorded at a paragraph's end, which the per-line `push` below cannot reach.
    let mut tokens = Vec::new();
    for region in &parsed.prose {
        let mut line_start = 0usize;
        // A code span the previous line left open. A blank line and a commented-out line
        // each end it: a span does not cross a paragraph. A fence needs no reset: its own
        // delimiter is a run of three backticks, which no single backtick inside it closes.
        let mut open: Option<OpenSpan> = None;
        let mut paragraph = Paragraph::default();
        let mut was_fenced = false;
        for (i, line) in region.text.split('\n').enumerate() {
            let at = line_start;
            line_start += line.len() + 1;
            let n = region.file_line(i);
            // Commented out. Parking a section by wrapping it in an HTML comment left its
            // slug defined and its anchor pointing at text no reader sees.
            if inert.contains(&n) {
                open = None;
                paragraph.end(&mut tokens);
                continue;
            }
            // Markdown owns section boundaries. The spelling check narrows
            // those headings to our supported syntax. Rust comments retain
            // heading-shaped mentions for misplaced-slug diagnostics only.
            let heading = if region.structural {
                parsed
                    .section_starting_at(n)
                    .and_then(|_| HEADING.captures(line))
            } else {
                HEADING.captures(line).filter(|_| !fenced.contains(&n))
            };
            // A paragraph also ends where a fence opens or closes, and at a list item or a table
            // row, each a block a renderer shows apart, so a quotation left open in one does not
            // silence the next.
            let fence_edge = fenced.contains(&n) != was_fenced;
            was_fenced = fenced.contains(&n);
            if line.trim().is_empty()
                || heading.is_some()
                || fence_edge
                || BLOCK_START.is_match(line)
            {
                paragraph.end(&mut tokens);
            }
            let quotes = outside_backticks(
                region,
                at,
                line,
                fenced.contains(&n),
                &mut paragraph,
                |what| out.push(Located { line: n, what }),
                |token| (n, token),
                name_line == Some(n),
            );
            if heading.is_some() {
                paragraph.end(&mut tokens);
            }
            let mut push = |what| out.push(Located { line: n, what });
            // Data, never a citation: a BARE rule number inside a code span is a value being
            // displayed — a sort key, a parser input, a line of tool output.
            //
            // **A MARKER is never data, wherever it sits.** It is explicit intent, and
            // applying this test to one made a backticked `CR:` marker erase its own claim:
            // no quote owed, no number resolved, nothing linted, and the file absent from the
            // bump work list. Backticking is reflexive here, so that shape reads as
            // typography.
            //
            // Slugs and paths are backticked BY CONVENTION and are never tested either.
            let data = |m: regex::Match| region.in_code_span(at + m.start());

            // A heading-shaped line inside a fence is an ILLUSTRATION. The generated index
            // labels each citation by the last heading seen, so one in a fenced example
            // relabelled every entry after it.
            if let Some(c) = &heading {
                push(Observation::Heading {
                    level: c[1].len() as u8,
                    text: c[2].to_string(),
                });
            }
            // A FENCE suppresses slug definitions and markdown links, and nothing else. A
            // definition site is a heading, and a fenced heading is an illustration, so a
            // fenced slug neither defines nor is misplaced. A fenced link is the same case
            // for the design README's index.
            //
            // It does NOT suppress references, in any form: a sketch names what it names on
            // purpose, and an illustration writes a placeholder in angle brackets. It does not
            // suppress rule numbers either — a fenced sketch in a design document comments
            // its rules on purpose, and reading those as data lost 34 citations in thaum's tree.
            let illustration = fenced.contains(&n);
            if !illustration {
                // A slug DEFINES an entity, and an entity's home is a register home under
                // an anchor. A source comment is not one, so a slug written there is
                // recorded with its site and the table reports it as misplaced — while a
                // REFERENCE from a source comment is ordinary and is scanned below.
                let trimmed = line.trim_start();
                // A line indented four spaces or more, or by a tab, opens no heading, as
                // markdown reads it: `HEADING` takes at most three spaces, and a slug site
                // taking more would define an entry on a line markdown shows as paragraph
                // text. So on such a line every slug is a mention, per
                // `design@model@headings-open-with-hash-marks`.
                let indent = &line[..line.len() - trimmed.len()];
                let at_head = indent.len() <= 3 && indent.bytes().all(|b| b == b' ');
                // The one span the heading or line-head form takes, by its range in the
                // trimmed line, so every other slug-shaped span on the line is recorded as
                // what it is: a second slug on a definition line is a mention, not a second
                // definition. Dropped, it was neither defined nor misplaced.
                let primary = SLUG_SITE
                    .captures(trimmed)
                    .filter(|c| at_head && (c.get(2).is_none() || heading.is_some()))
                    .map(|c| {
                        if let Some(span) = c.get(2) {
                            (span.range(), SlugSite::Heading(c[1].len() as u8))
                        } else {
                            (c.get(4).unwrap().range(), SlugSite::LineHead)
                        }
                    });
                let in_row = trimmed.starts_with('|');
                for c in SLUG_ANY.captures_iter(trimmed) {
                    let span = c.get(0).unwrap();
                    let site = match &primary {
                        Some((range, site)) if *range == span.range() => *site,
                        // A table row: any cell, so a slug in any column is reported.
                        _ if in_row => SlugSite::Cell,
                        // Mid-line, a slug-shaped span is a pointer written in the
                        // definition form. Four such pointers in thaum's tree were checked
                        // by nothing.
                        _ => SlugSite::Inline,
                    };
                    push(Observation::SlugDef {
                        id: c[1].to_string(),
                        site,
                    });
                }
            }
            // **A span that crosses one line break is recorded joined, when it is a pointer.**
            // Read line by line neither half is a closed span, so no pattern below sees it.
            // This only observes: every pattern below reads the line as written, so a wrong
            // reading of the backtick runs can add a finding and never remove one.
            if line.trim().is_empty() {
                open = None;
            } else {
                let (close, left) = ticks(line, open.as_ref().map(|o| o.run));
                if let (Some(o), Some(close)) = (&open, close) {
                    if let Some(text) = joined(&o.head, &line[..close]).filter(|_| !o.crossed) {
                        wrapped.push(Located {
                            line: o.line,
                            what: Observation::WrappedSpan(text),
                        });
                    } else if let Some(name) =
                        joined_name(&o.head, &line[..close]).filter(|_| !o.crossed && !o.quoted)
                    {
                        // A name wrapped at one of its hyphens is the name the bare-name lint
                        // reads; read line by line, neither half is a closed span.
                        wrapped.push(Located {
                            line: o.line,
                            what: Observation::BareName(name),
                        });
                    }
                }
                open = match left {
                    Some((run, Some(from))) => Some(OpenSpan {
                        run,
                        line: n,
                        head: line[from..].to_string(),
                        crossed: false,
                        quoted: quotes.iter().any(|&(a, b)| a <= from && from < b),
                    }),
                    Some((_, None)) => open.map(|o| OpenSpan { crossed: true, ..o }),
                    None => None,
                };
            }
            // A markdown link is a pointer a renderer follows, recorded as written. A fenced
            // link is an illustration, like a fenced slug, and one inside a code span is
            // typography showing the shape: the design README naming check reads links, and
            // an example must neither discharge a real obligation nor owe a real target.
            for c in MD_LINK.captures_iter(line) {
                if illustration || data(c.get(0).unwrap()) {
                    continue;
                }
                let target = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)).unwrap();
                push(Observation::Link(target.as_str().to_string()));
            }
            if let Some(c) = LINK_DEF.captures(line) {
                if !illustration && !data(c.get(0).unwrap()) {
                    let target = c.get(1).or_else(|| c.get(2)).unwrap();
                    push(Observation::Link(target.as_str().to_string()));
                }
            }
            for c in AT_SPAN.captures_iter(line) {
                push(Observation::Span(c[1].to_string()));
            }
            // The two classes are disjoint on `@`, so a span is one or the other and never
            // both.
            for c in PATH_SHAPED.captures_iter(line) {
                if !path_shaped(&c[2], c.get(3).map(|m| m.as_str())) {
                    continue;
                }
                push(Observation::UnanchoredPath(c[1].to_string()));
            }
        }
        paragraph.end(&mut tokens);
    }
    out.extend(wrapped);
    out.extend(tokens);
    out.sort_by_key(|l| l.line);
    out
}

/// The observations of one line that the lints on ids read: a backticked bare id, a
/// reference-shaped token and a plain word, each outside every quotation, the last two outside
/// every backtick span too.
///
/// Inside a fence the parser marks no code span, so a backtick pair on the line is read as one,
/// which is how a fenced sketch writes a reference. A quotation is someone else's words, which
/// its writer may not respell, so nothing in one is recorded.
#[allow(clippy::too_many_arguments)]
fn outside_backticks(
    region: &crate::source::Prose,
    at: usize,
    line: &str,
    fenced: bool,
    paragraph: &mut Paragraph,
    mut push: impl FnMut(Observation),
    locate: impl Fn(String) -> (u32, String),
    name_line: bool,
) -> Vec<(usize, usize)> {
    let ticked: Vec<(usize, usize)> = if fenced {
        BACKTICKED
            .find_iter(line)
            .map(|m| (m.start(), m.end()))
            .collect()
    } else {
        Vec::new()
    };
    // Text a renderer hides or shows as an address: an HTML comment inside a line, which the
    // parser marks inert only where it fills its lines, and a URL, whose path and query may hold
    // an id with no slash beside it.
    let hidden: Vec<(usize, usize)> = if line.contains("<!--") || line.contains("://") {
        HIDDEN
            .find_iter(line)
            .map(|m| (m.start(), m.end()))
            .collect()
    } else {
        Vec::new()
    };
    let code = |j: usize| {
        hidden.iter().any(|&(a, b)| a <= j && j < b)
            || if fenced {
                ticked.iter().any(|&(a, b)| a <= j && j < b)
            } else {
                region.in_code_span(at + j)
            }
    };
    let quotes = quoted(line, &mut paragraph.quote, code, fenced);
    let quoted = |j: usize| quotes.iter().any(|&(a, b)| a <= j && j < b);
    // The patterns below run over every line of the walk, so a line that cannot hold their
    // shape is passed over before any of them runs.
    let issue = format!("`{ISSUE_REGISTER}@");
    if line.contains(&issue)
        && AT_SPAN
            .captures_iter(line)
            .any(|c| c[1].starts_with(&issue[1..]))
    {
        paragraph.beside_issue = true;
    }
    for c in BARE_NAME.captures_iter(line) {
        // Outside a fence the parser decides which backticks pair: a stray one before a word
        // would otherwise pair with the closing backtick of the span before it.
        let start = c.get(1).unwrap().start();
        if !quoted(start) && (fenced || region.in_code_span(at + start)) {
            push(Observation::BareName(c[1].to_string()));
        }
    }
    let tokens = if line.contains('@') {
        AT_TOKEN.find_iter(line).collect()
    } else {
        Vec::new()
    };
    for m in tokens {
        if code(m.start()) || quoted(m.start()) {
            continue;
        }
        if let Some(end) = token_end(line, m.start(), m.end()) {
            paragraph
                .tokens
                .push(locate(line[m.start()..end].to_string()));
        }
    }
    // A defined id has two segments, per `design@model@two-segment-ids`, so a line with no hyphen
    // holds none as a word.
    if name_line || !line.contains('-') {
        return quotes;
    }
    for m in PLAIN_WORD.find_iter(line) {
        if bounded(line, m.start(), m.end()) && !code(m.start()) && !quoted(m.start()) {
            push(Observation::PlainWord(m.as_str().to_string()));
        }
    }
    quotes
}

// The tests are a file of their own, a child module, which keeps every item's reach, so that
// this module and its tests each read whole in one pass, per
// `design@methodology@module-split-guidelines`.
#[cfg(test)]
mod tests;
