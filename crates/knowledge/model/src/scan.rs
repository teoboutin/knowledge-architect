//! Reads the prose of a parsed document into [`Observation`]s, which the checks judge.
//!
//! `source` has already decided which text is prose: a Markdown file, the comments of a Rust file
//! and some of its strings. The scanner has no manifest. It records a span holding an `@` as
//! written, and `entity::candidate` decides whether that is a reference, per
//! `design@model@at-span-candidate-rule`. An extension looks for its own markers in the same prose,
//! per `design@check@an-extension-builds-its-own-model`.
//!
//! Three patterns have a copy that matches a whole text, for a span joined across a line break.
//! Change both.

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
    /// A slug written as `` `##<id>` ``, with where it sits.
    ///
    /// The entity table decides whether it defines an entry, from the document's register and the
    /// level of the heading.
    SlugDef {
        /// The slug's id, without the `##`.
        id: String,
        /// Where on its line the slug sits.
        site: SlugSite,
    },
    /// A backticked span holding an `@`, with no whitespace and no angle bracket, as written.
    ///
    /// It may be no reference, such as an email address, which `entity::candidate` tells. An angle
    /// bracket marks a placeholder that illustrates a form, so such a span is not recorded.
    Span(String),
    /// A backticked span shaped like a path, with no `@`.
    ///
    /// It is recorded so that a check can ask for its anchor. Dropped, it would be a pointer that
    /// goes stale unnoticed.
    UnanchoredPath(String),
    /// The joined text of a backticked span that opens on one line and closes on the next, where
    /// the text makes a reference candidate or a path.
    ///
    /// It is reported rather than resolved, since a renderer shows the line break as a space inside
    /// the span.
    WrappedSpan(String),
    /// A backticked span that is one word of the grammar `[a-z0-9]+(-[a-z0-9]+)*`, outside a
    /// quotation. A name broken after one of its hyphens is recorded joined. The lint reports the
    /// word where the entity table defines it as an id.
    BareName(String),
    /// A token shaped like a reference, outside backticks and quotations: a word, an `@` and what
    /// follows, with no angle bracket. As for a [`Observation::Span`], the scanner does not know
    /// whether the word is a kind.
    UnquotedReference {
        /// The token, its trailing punctuation removed.
        token: String,
        /// Whether its paragraph also holds a backticked reference to an issue entry. A pointer
        /// that no checked form can express may then stand in plain text, per
        /// `design@methodology@plain-text-exceptions`.
        beside_issue: bool,
    },
    /// A word of the grammar `[a-z0-9]+(-[a-z0-9]+)+`, outside backticks and quotations. The lint
    /// reports it where the entity table defines it as an id, per `design@check@plain-word-lint`.
    ///
    /// A part of a file name, a path, a longer word, a URL or an HTML comment on the line is not
    /// recorded.
    PlainWord(String),
    /// The target of a Markdown link or of a link definition, as written. The caller resolves it.
    Link(String),
}

/// Where a `` `##<id>` `` was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlugSite {
    /// At the end of a heading of this level.
    Heading(u8),
    /// In a table row, which defines nothing.
    Cell,
    /// At the start of a line that is no heading, which defines nothing.
    LineHead,
    /// Anywhere else on a line, such as after the first slug of a heading. It defines nothing.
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

/// A heading in the spelling we accept, per `design@model@headings-open-with-hash-marks`. In a
/// Markdown file [`scan`] asks it only about a line where the parser opens a section.
///
/// The marks take a space or a tab after them. `\s` would also take a no-break space, where
/// Markdown reads no heading. A closing sequence of `#` and a trailing carriage return are no part
/// of the text.
static HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}(#{1,6})[ \t]+(.+?)(?:[ \t]+#+)?[ \t\r]*$").unwrap());
/// The first slug of a heading, wherever it stands in the text, or a slug that opens a line.
///
/// Every level is matched, so that the entity table can report a slug at a wrong one. A slug of one
/// segment is matched too, so that it is reported where it is written, per
/// `design@model@two-segment-ids`.
static SLUG_SITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(#{1,6})[ \t]+.*?(`##([a-z0-9]+(?:-[a-z0-9]+)*)`)|(`##([a-z0-9]+(?:-[a-z0-9]+)*)`))",
    )
    .unwrap()
});
/// Every slug-shaped span of a line. One that [`SLUG_SITE`] did not take defines nothing, and is
/// recorded so that it can be reported.
static SLUG_ANY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`##([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap());
/// A backticked span for [`Observation::Span`]. [`AT_WHOLE`] is its copy for a joined text.
///
/// It takes a `..`, a leading slash or a wrong number of segments on purpose, so that the check can
/// say what is wrong with them.
static AT_SPAN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([^\s`<>@]*@[^\s`<>]*)`").unwrap());
/// A backticked span of path characters holding a slash and no `@`. The second group is the path
/// and the third its suffix, which [`path_shaped`] judges. [`PATH_WHOLE`] is its copy for a joined
/// text.
///
/// A space, an angle bracket or a colon outside a line suffix puts a span outside the pattern, so
/// documentation can show a form with a placeholder.
static PATH_SHAPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"`(([\w.*+-]*/[\w.*/+-]*?)(:\d+(?:-\d+)?|#[A-Za-z][\w-]*)?)`").unwrap()
});
/// [`PATH_SHAPED`] over the whole of a joined text.
static PATH_WHOLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(([\w.*+-]*/[\w.*/+-]*?)(:\d+(?:-\d+)?|#[A-Za-z][\w-]*)?)$").unwrap()
});
/// A backticked word for [`Observation::BareName`]. [`NAME_WHOLE`] is its copy for a joined text.
static BARE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap());
/// [`BARE_NAME`] over the whole of a joined text.
static NAME_WHOLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());
/// A candidate for [`Observation::PlainWord`]. [`bounded`] checks what stands beside it, since the
/// `regex` crate has no look-around.
static PLAIN_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z0-9]+(?:-[a-z0-9]+)+").unwrap());
/// A candidate for [`Observation::UnquotedReference`], which [`token_end`] cuts to its end.
static AT_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z0-9][a-z0-9-]*@[^\s`]*").unwrap());
/// An HTML comment inside a line, or a URL. The lints on ids read neither.
static HIDDEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--.*?-->|[A-Za-z][A-Za-z0-9+.-]*://[^\s)>\]]*").unwrap());
/// A list item's marker or a table row's pipe at the head of a line. Each ends a [`Paragraph`].
static BLOCK_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]\s|\d+[.)]\s|\|)").unwrap());
/// A pair of backticks inside a fence, where the parser marks no code span.
static BACKTICKED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
/// [`AT_SPAN`] over the whole of a joined text.
static AT_WHOLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^\s`<>@]*@[^\s`<>]*$").unwrap());
/// An inline link, `[text](target)` or `[text](<target>)`, with or without a title. The target is
/// in whichever of the three groups matched. Differences from CommonMark are recorded in
/// `issue@model@a-link-target-s-escapes-and-a-title-s-parentheses-are-read-unlike-commonmark`.
static MD_LINK: LazyLock<Regex> = LazyLock::new(|| {
    // The `regex` crate has no recursion, so the pattern nests three levels of parentheses, the
    // least that CommonMark asks for, per `grounding@model@bare-links`. The last branch reads a
    // target nested deeper, or with an unbalanced `(`, up to its first `)`. The link check then
    // reports it. Without that branch the link would be skipped in silence. In angle brackets such
    // a target is read whole.
    Regex::new(concat!(
        r#"\[[^\]]*\]\((?:<([^>]*)>|((?:[^()\s<]|\((?:[^()\s<]|\((?:[^()\s<]|\([^()\s<]*\))*\))*\))+)|([^)\s<]+))"#,
        r#"(?:\s+(?:"[^"]*"|'[^']*'|\([^)]*\)))?\s*\)"#
    ))
    .unwrap()
});
/// A link definition, `[label]: target`, through which `[text][label]` resolves. A label opening
/// with `^` is a footnote, whose definition holds text.
static LINK_DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}\[[^\]^][^\]]*\]:\s*(?:<([^>]*)>|(\S+))").unwrap());

/// Whether a captured path and its suffix make a pointer: two segments or more, and a suffix only
/// after a file with an extension.
///
/// In prose a single segment names a thing, such as `Cargo.toml` or a directory beside its slash.
/// The extension tells an editor's `<file>.md:12` from an image tag, `library/postgres:16`, and an
/// issue number, `rust-lang/rust#12`.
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
    /// Whether it has crossed a whole line without closing. It is then no wrapped pointer.
    crossed: bool,
    /// Whether it opened inside a quotation, where no lint on ids reads it.
    quoted: bool,
}

/// Reads a line's backtick runs as CommonMark does. A span closes with a run as long as the one
/// that opened it, and outside a span a backslash escapes the character after it.
///
/// `open` is the run length of a span the previous line left open. The result is the byte offset of
/// the run that closes that span, and the span this line leaves open: its run length, and the byte
/// offset of its text where it opened on this line.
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

/// The pointer that the two halves of a wrapped span make, if they make one.
///
/// The first half must hold an `@` or a `/`. A plain word before a path makes a phrase, since the
/// line break renders as a space.
fn joined(head: &str, tail: &str) -> Option<String> {
    let (head, tail) = (head.trim(), tail.trim());
    if tail.is_empty() || !head.contains(['@', '/']) {
        return None;
    }
    let text = format!("{head}{tail}");
    pointer_shaped(&text).then_some(text)
}

/// The name that the two halves of a span make where the break falls after one of its hyphens, if
/// they make one.
fn joined_name(head: &str, tail: &str) -> Option<String> {
    let (head, tail) = (head.trim(), tail.trim());
    if tail.is_empty() || !head.ends_with('-') {
        return None;
    }
    let text = format!("{head}{tail}");
    NAME_WHOLE.is_match(&text).then_some(text)
}

/// Whether a [`PLAIN_WORD`] match stands alone in `line`.
///
/// Part of a path, a file name, a reference, a slug or a longer word is no word, and neither is a
/// placeholder between braces. A `.` counts only after the word and before a letter or a digit, so
/// that an id can end a sentence.
fn bounded(line: &str, start: usize, end: usize) -> bool {
    let joins = |c: char| c.is_alphanumeric() || matches!(c, '-' | '/' | '@' | '#' | '{' | '}');
    let before = line[..start].chars().next_back();
    let mut after = line[end..].chars();
    let next = after.next();
    !before.is_some_and(joins)
        && !next.is_some_and(joins)
        && !(next == Some('.') && after.next().is_some_and(|c| c.is_alphanumeric()))
}

/// Where a reference-shaped token at `start..end` of `line` ends, or `None` where it is no
/// candidate.
///
/// A letter, a digit, `@`, `/`, `.` or a backtick before the token means that it is part of
/// something longer, such as a URL. An angle bracket marks a placeholder. The punctuation of a
/// sentence and the Markdown that closes an emphasis, a link's text or a quotation are cut off.
fn token_end(line: &str, start: usize, end: usize) -> Option<usize> {
    let opens = |c: char| c.is_alphanumeric() || matches!(c, '@' | '/' | '.' | '`');
    if line[..start].chars().next_back().is_some_and(opens) {
        return None;
    }
    // A reference holds neither. A `]` closes a link's text and an apostrophe opens a possessive.
    let end = line[start..end]
        .find([']', '\'', '’'])
        .map_or(end, |i| start + i);
    let token = line[start..end]
        .trim_end_matches(['.', ',', ';', ':', ')', '!', '?', '*', '_', ']', '"', '\'']);
    (!token.contains(['<', '>'])).then_some(start + token.len())
}

/// The byte ranges of `line` inside a quotation, which is text between `"` and `"` or between `“`
/// and `”`, or a whole blockquote line.
///
/// `open` holds the mark that closes a quotation left open, from line to line. The caller clears it
/// at the end of a paragraph, so that a mark nobody closed cannot silence the rest of the file. A
/// mark at an offset for which `code` answers true opens and closes nothing.
fn quoted(
    line: &str,
    open: &mut Option<char>,
    code: impl Fn(usize) -> bool,
    fenced: bool,
) -> Vec<(usize, usize)> {
    // In a fence, `>` is a prompt or an operator.
    if !fenced && line.trim_start().starts_with('>') {
        return vec![(0, line.len())];
    }
    // Most lines hold no quotation mark, and this runs on every line.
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

/// The lines of the headings that Markdown reads and [`HEADING`] does not: an underlined title, a
/// heading inside a list item or a quotation, and one with no text. The check of the tree refuses
/// them.
///
/// Only a Markdown parse holds sections, so a Rust file yields none.
pub(crate) fn unread_headings(parsed: &Parsed) -> Vec<u32> {
    let mut lines: std::collections::HashMap<u32, &str> = std::collections::HashMap::new();
    for region in &parsed.prose {
        // The empty piece after a final newline maps onto the last line, whose own text came first.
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

/// What the lints on text outside backticks carry from one line to the next.
///
/// A paragraph ends at a blank line, a heading, the edge of a fence, a list item, a table row and a
/// commented-out line, so that a quotation left open silences no more. The same holds in a Rust
/// comment, whose text is Markdown.
#[derive(Default)]
struct Paragraph {
    /// A quotation a line left open, by the mark that closes it.
    quote: Option<char>,
    /// Whether a line of the paragraph holds a backticked reference to an issue entry.
    beside_issue: bool,
    /// The reference-shaped tokens seen so far, with their lines. They wait for the paragraph's
    /// end, since a reference to an issue may come after them.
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

/// The line of the opening metadata that sets `name`. Its value defines a skill or an agent, so the
/// plain-word lint must not read it as a mention.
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

/// Reads one parsed document into observations, in the order of their lines.
pub(crate) fn scan(parsed: &Parsed) -> Vec<Located> {
    let fenced: std::collections::HashSet<u32> = parsed.fenced.iter().copied().collect();
    let inert: std::collections::HashSet<u32> = parsed.inert.iter().copied().collect();
    let name_line = frontmatter_name_line(parsed);
    let mut out = Vec::new();
    // Recorded at the line the span opens on.
    let mut wrapped = Vec::new();
    // Recorded at the end of their paragraph.
    let mut tokens = Vec::new();
    for region in &parsed.prose {
        let mut line_start = 0usize;
        // A code span that the previous line left open. A blank line and a commented-out line end
        // it. A fence of backticks needs no reset, since no single backtick inside it closes that
        // run. A fence of `~~~` and an indented block open no run, so a span that wraps in them is
        // recorded.
        let mut open: Option<OpenSpan> = None;
        let mut paragraph = Paragraph::default();
        let mut was_fenced = false;
        for (i, line) in region.text.split('\n').enumerate() {
            let at = line_start;
            line_start += line.len() + 1;
            let n = region.file_line(i);
            // Commented out, so a slug here defines nothing.
            if inert.contains(&n) {
                open = None;
                paragraph.end(&mut tokens);
                continue;
            }
            // The parser decides where a section opens, and `HEADING` whether we accept its
            // spelling. A Rust comment holds no section. A heading there only helps to report a
            // misplaced slug.
            let heading = if region.structural {
                parsed
                    .section_starting_at(n)
                    .and_then(|_| HEADING.captures(line))
            } else {
                HEADING.captures(line).filter(|_| !fenced.contains(&n))
            };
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
            // A link in a code span shows the form of a link and points at nothing.
            let data = |m: regex::Match| region.in_code_span(at + m.start());

            if let Some(c) = &heading {
                push(Observation::Heading {
                    level: c[1].len() as u8,
                    text: c[2].to_string(),
                });
            }
            // A fence holds illustrations, so a slug or a link in it counts for nothing. The
            // references in it are read, per `design@model@grammars-not-prefixes`.
            let illustration = fenced.contains(&n);
            if !illustration {
                // A slug in a Rust comment is recorded too, so that the entity table can report it.
                let trimmed = line.trim_start();
                // Markdown reads an indented line of four spaces, or one that opens with a tab, as
                // code or as the paragraph's text, so a slug on it is a mention.
                let indent = &line[..line.len() - trimmed.len()];
                let at_head = indent.len() <= 3 && indent.bytes().all(|b| b == b' ');
                // Held by its range, so that a second slug on the line is recorded as a mention.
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
                        _ if in_row => SlugSite::Cell,
                        // A pointer written in the form of a definition, which the entity table
                        // reports.
                        _ => SlugSite::Inline,
                    };
                    push(Observation::SlugDef {
                        id: c[1].to_string(),
                        site,
                    });
                }
            }
            // A pointer that crosses one line break is recorded joined. Neither half is a closed
            // span, so no pattern below sees it. The patterns still read the line as written, so a
            // misread run of backticks cannot hide a finding from them.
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
                        // The same for a name broken at one of its hyphens.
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
            // `PATH_SHAPED` takes no `@`, so no span is recorded here a second time.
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

/// Records what the lints on ids read on one line and returns the line's quotations. Bare names and
/// plain words go to `push`. Reference-shaped tokens go to `paragraph`.
///
/// A quotation is someone else's words, which the writer may not respell, so none of these is
/// recorded in it. Inside a fence the parser marks no code span, so each pair of backticks on the
/// line is read as one.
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
    // The parser marks an HTML comment inert only where it fills its lines, so one inside a line is
    // found here. The path and the query of a URL may hold an id.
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
    // These patterns run over every line of the walk, so a cheap test comes before each costly one.
    let issue = format!("`{ISSUE_REGISTER}@");
    if line.contains(&issue)
        && AT_SPAN
            .captures_iter(line)
            .any(|c| c[1].starts_with(&issue[1..]))
    {
        paragraph.beside_issue = true;
    }
    for c in BARE_NAME.captures_iter(line) {
        // Outside a fence the parser says which backticks pair. The pattern alone would pair the
        // closing one of a span with a stray one after it.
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
    // A defined id has two segments or more, per `design@model@two-segment-ids`, so a line with no
    // hyphen holds none.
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

#[cfg(test)]
mod tests;
