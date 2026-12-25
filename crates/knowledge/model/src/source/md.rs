//! Reads Markdown for its sections, its links, its code and its HTML comments.
//!
//! [`parse`] takes a Markdown file. [`analyse`] also runs over each region of prose in a Rust file,
//! so a fence means the same in a comment.

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

use super::{Frontmatter, Parsed, Prose, Scope, ScopeKind};

fn metadata_options() -> Options {
    Options::ENABLE_YAML_STYLE_METADATA_BLOCKS | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
}

// The extensions would also read a pair of delimiters farther down as metadata and swallow the
// headings between them, per `design@model@headings-open-with-hash-marks`. So ask them about the
// first block only, and parse the body without them.
fn initial_metadata(text: &str) -> Option<(u32, u32)> {
    if !text.starts_with("---") && !text.starts_with("+++") {
        return None;
    }
    let (Event::Start(Tag::MetadataBlock(_)), range) = Parser::new_ext(text, metadata_options())
        .into_offset_iter()
        .next()?
    else {
        return None;
    };
    (range.start == 0).then(|| (1, text[range].lines().count() as u32))
}

/// The last line of the metadata block opening `text`, or 0 where none does.
pub(crate) fn metadata_end(text: &str) -> u32 {
    let block = frontmatter(text).1.or_else(|| initial_metadata(text));
    block.map_or(0, |(_, last)| last)
}

/// A markdown file: one prose region covering all of it, and a scope per heading.
pub fn parse(text: &str) -> Parsed {
    let (frontmatter, block_lines) = frontmatter(text);
    // The block is blanked before the sections are read. Its closing `---` would otherwise turn the
    // lines above it into a heading. The prose region gets the original text back afterwards, so
    // that a reference in a value is read.
    let structure_mask = block_lines.or_else(|| initial_metadata(text));
    let analysed = match &structure_mask {
        Some((first, last)) => blank_lines(text, *first, *last),
        None => text.to_string(),
    };
    let mut prose = Prose {
        text: analysed.clone(),
        lines: (1..=text.lines().count().max(1) as u32).collect(),
        structural: true,
        code: Vec::new(),
        links: Vec::new(),
        line_starts: Default::default(),
    };
    let a = analyse(&analysed, &prose);
    prose.text = text.to_string();
    let (scopes, mut fenced, inert) = (a.scopes, a.fenced, a.inert);
    // The block that `frontmatter` found counts as a fence, so no value can define a slug.
    // References in it are still read, per `design@model@frontmatter-subset`. A block that only
    // `initial_metadata` found, such as one between `+++`, is no fence, so a slug in it is reported.
    if let Some((first, last)) = block_lines {
        fenced.extend(first..=last);
        fenced.sort_unstable();
        fenced.dedup();
    }
    let trouble = a
        .unterminated
        .map(|line| super::Trouble::UnclosedComment { line });
    prose.code = a.code;
    prose.links = a.links;
    Parsed {
        prose: vec![prose],
        list_items: a.list_items,
        scopes,
        fenced,
        // Names are read from code only.
        names: Vec::new(),
        inert,
        frontmatter,
        trouble,
    }
}

/// `text` with every byte of lines `first..=last` replaced by a space, which the Markdown parser
/// reads as blank lines.
///
/// Line breaks stay, and a character of several bytes becomes as many spaces, so every offset and
/// every line start stays the same.
fn blank_lines(text: &str, first: u32, last: u32) -> String {
    let mut out = Vec::with_capacity(text.len());
    let mut line = 1u32;
    for byte in text.bytes() {
        if byte == b'\n' {
            out.push(byte);
            line += 1;
            continue;
        }
        out.push(if line >= first && line <= last {
            b' '
        } else {
            byte
        });
    }
    String::from_utf8(out).expect("only ASCII spaces were substituted")
}

/// The metadata block at the top of a Markdown file, and the file lines it occupies, per
/// `design@model@frontmatter-subset`.
///
/// A first line holding only `---` opens a block and another closes it. Where a blank line or the
/// end of the file comes first, the opening line was a thematic break. A line outside the accepted
/// form refuses the whole block and says why, so that a mistyped key cannot look like an omitted
/// one.
fn frontmatter(text: &str) -> (Option<Frontmatter>, Option<(u32, u32)>) {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return (None, None);
    }
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut refusal: Option<String> = None;
    for (i, line) in lines.enumerate() {
        let n = i as u32 + 2;
        let line = line.trim_end();
        if line == "---" {
            let parsed = match refusal {
                Some(why) => Err(why),
                None => Ok(keys),
            };
            return (Some(parsed), Some((1, n)));
        }
        if line.trim().is_empty() {
            return (None, None);
        }
        if refusal.is_some() {
            continue;
        }
        match scalar(line) {
            // Two readers could take different values, so neither is taken.
            Some((key, _)) if keys.iter().any(|(k, _): &(String, String)| *k == key) => {
                refusal = Some(format!("line {n} declares `{key}` a second time"))
            }
            Some(pair) => keys.push(pair),
            None => {
                refusal = Some(format!(
                    "line {n} is not `key: value` with a scalar value, which is the whole of \
                     the frontmatter subset"
                ))
            }
        }
    }
    // Never closed, so the first line was a thematic break.
    (None, None)
}

/// The key and the value of a `key: value` line, or `None` for any other line.
///
/// A key is ASCII letters, digits, `-` and `_`. The value is the rest of the line, trimmed, and may
/// not be empty.
fn scalar(line: &str) -> Option<(String, String)> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    let (key, value) = line.split_once(':')?;
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    let value = value.trim();
    // A flow collection and a block sequence are nested values.
    if value.is_empty() || value.starts_with(['-', '{', '[']) {
        return None;
    }
    Some((key.to_string(), value.to_string()))
}

/// Finds the sections, the links, the code and the HTML comments in one prose region.
///
/// `prose` gives the file line of an offset in `text`, so the two must have their line breaks at
/// the same places. In a Rust file the lines of a region need not follow one another. The results
/// are in file lines, except the code spans, which are byte ranges in `text`.
pub(crate) fn analyse(text: &str, prose: &Prose) -> Analysis {
    let mut list_items = Vec::new();
    let mut heads: Vec<(u8, String, u32)> = Vec::new();
    let mut fenced: Vec<u32> = Vec::new();
    let mut code: Vec<(usize, usize)> = Vec::new();
    let mut inert: Vec<u32> = Vec::new();
    let mut unterminated: Option<u32> = None;
    let mut in_comment = false;

    let mut level: Option<u8> = None;
    let mut title = String::new();
    let mut start_line = 0u32;

    // Metadata is read above. We read no wikilink. On one that it gives up on, the extension of
    // pulldown-cmark 0.13.4 hands text events over out of order and a code span twice. The tests
    // hold such a heading.
    let options = Options::all().difference(Options::ENABLE_WIKILINKS | metadata_options());
    let parser = Parser::new_ext(text, options);
    // A definition is read even where no link uses it. If two have the same label, the parser keeps
    // only the first, the one that links follow. The events of a link that uses a definition are
    // passed over below, or its target would be reported twice.
    let mut links: Vec<(u32, String)> = parser
        .reference_definitions()
        .iter()
        .map(|(_, d)| (prose.file_line_at(d.span.start), d.dest.to_string()))
        .collect();
    for (event, range) in parser.into_offset_iter() {
        match event {
            // An empty target is the page itself, as `#` is.
            Event::Start(
                Tag::Link {
                    link_type: LinkType::Inline,
                    dest_url,
                    ..
                }
                | Tag::Image {
                    link_type: LinkType::Inline,
                    dest_url,
                    ..
                },
            ) if !dest_url.is_empty() => {
                links.push((prose.file_line_at(range.start), dest_url.to_string()))
            }
            Event::Start(Tag::Item) => list_items.push(prose.file_line_at(range.start)),
            Event::Start(Tag::Heading { level: l, .. }) => {
                level = Some(l as u8);
                title.clear();
                start_line = prose.file_line_at(range.start);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(l) = level.take() {
                    heads.push((l, title.trim().to_string(), start_line));
                }
            }
            // A heading's text comes in several events where it holds a code span or emphasis.
            Event::Text(t) if level.is_some() => title.push_str(&t),
            Event::Code(t) => {
                code.push((range.start, range.end));
                if level.is_some() {
                    title.push_str(&t);
                }
            }
            // Only an HTML comment hides its text from a reader. Other HTML, such as an inline tag,
            // `Vec<Player>` or `<br>`, leaves its line readable, so the references there count. The
            // parser hands a comment over line by line, so its opening and its end come in
            // different events.
            Event::Html(h) if in_comment || h.trim_start().starts_with("<!--") => {
                let first = prose.file_line_at(range.start);
                let last = prose.file_line_at(range.end.saturating_sub(1));
                inert.extend(first..=last);
                if h.contains("-->") {
                    in_comment = false;
                    unterminated = None;
                } else {
                    // An unclosed comment hides the rest of the file. Its author hardly meant that,
                    // so it is reported.
                    in_comment = true;
                    unterminated.get_or_insert(first);
                }
            }
            Event::Start(Tag::CodeBlock(_)) => {
                let first = prose.file_line_at(range.start);
                let last = prose.file_line_at(range.end.saturating_sub(1));
                // An indented block is code too. The range of a fenced one includes its fence
                // lines.
                fenced.extend(first..=last);
            }
            _ => {}
        }
    }

    // `Prose::in_code_span` needs the spans sorted by start and disjoint. The parser gives them so
    // today and promises nothing. With wikilinks enabled it handed one over twice.
    code.sort_unstable();
    code.dedup();

    let last_line = prose.lines.last().copied().unwrap_or(1);
    let mut scopes = Vec::new();
    if heads.first().map(|h| h.2) != Some(1) {
        let end = heads
            .first()
            .map(|h| h.2.saturating_sub(1))
            .unwrap_or(last_line);
        if end >= 1 {
            scopes.push(Scope {
                kind: ScopeKind::Preamble,
                name: String::new(),
                first: 1,
                last: end,
            });
        }
    }
    for (i, (level, name, line)) in heads.iter().enumerate() {
        // A section runs to the next heading at its level or shallower.
        let end = heads[i + 1..]
            .iter()
            .find(|(l, _, _)| l <= level)
            .map(|(_, _, l)| l.saturating_sub(1))
            .unwrap_or(last_line);
        scopes.push(Scope {
            kind: ScopeKind::Section(*level),
            name: name.clone(),
            first: *line,
            last: end.max(*line),
        });
    }
    fenced.sort_unstable();
    fenced.dedup();
    inert.sort_unstable();
    inert.dedup();
    list_items.dedup();
    // The parser keeps the definitions in a hash map. The sort is stable, so the links of a line
    // stay in the order they are written.
    links.sort_by_key(|(line, _)| *line);
    Analysis {
        list_items,
        scopes,
        fenced,
        code,
        links,
        inert,
        unterminated,
    }
}

/// What [`analyse`] finds in one prose region.
#[derive(Debug, Default)]
pub(crate) struct Analysis {
    /// Opening lines of Markdown list items.
    pub list_items: Vec<u32>,
    /// Sections, in file lines.
    pub scopes: Vec<Scope>,
    /// File lines inside a code block, its fence lines included.
    pub fenced: Vec<u32>,
    /// Byte ranges in the region's text that are inline code spans.
    pub code: Vec<(usize, usize)>,
    /// What [`Prose::links`] holds.
    pub links: Vec<(u32, String)>,
    /// File lines inside an HTML comment.
    pub inert: Vec<u32>,
    /// Where an HTML comment opens and never closes, which hides the rest of the file.
    pub unterminated: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scopes(text: &str) -> Vec<(u8, String, u32, u32)> {
        parse(text)
            .scopes
            .into_iter()
            .filter_map(|s| match s.kind {
                ScopeKind::Section(l) => Some((l, s.name, s.first, s.last)),
                _ => None,
            })
            .collect()
    }

    /// An unclosed comment hides the rest of the file, so the run has to say where it opens.
    #[test]
    fn an_html_comment_that_never_closes_is_told_to_close() {
        assert_eq!(parse("# T\n\n<!-- parked -->\n\ntext\n").trouble, None);
        let trouble = parse("# T\n\n<!-- parked\n\ntext\n")
            .trouble
            .expect("a trouble");
        assert_eq!(trouble, crate::source::Trouble::UnclosedComment { line: 3 });
        let (_, action) = trouble.texts();
        assert!(action.contains("close the comment with `-->`"), "{action}");
    }

    #[test]
    fn a_section_runs_to_the_next_heading_at_its_level_or_shallower() {
        let text = "# T\n\nintro\n\n## A\n\nbody\n\n### A1\n\ndeep\n\n## B\n\nlast\n";
        let s = scopes(text);
        assert_eq!(s[0], (1, "T".into(), 1, 15));
        assert_eq!(s[1], (2, "A".into(), 5, 12));
        assert_eq!(
            s[2],
            (3, "A1".into(), 9, 12),
            "nested inside A, ends with it"
        );
        assert_eq!(s[3], (2, "B".into(), 13, 15));
    }

    #[test]
    fn the_innermost_scope_is_the_deepest_one_holding_the_line() {
        let text = "# T\n\n## A\n\n### A1\n\ndeep\n";
        let p = parse(text);
        let inner = p.scope_at(7).expect("a scope holds line 7");
        assert_eq!(inner.kind, ScopeKind::Section(3));
        assert_eq!(inner.name, "A1");
    }

    #[test]
    fn a_heading_keeps_the_text_of_its_code_spans() {
        // A title may name a type in backticks.
        let s = scopes("### `Question` has three shapes\n\nbody\n");
        assert_eq!(s[0].1, "Question has three shapes");
    }

    #[test]
    fn a_fence_is_recorded_by_line_and_includes_its_delimiters() {
        let text = "prose\n\n```rust\nlet x = 1;\n```\n\nafter\n";
        assert_eq!(parse(text).fenced, vec![3, 4, 5]);
    }

    #[test]
    fn text_before_the_first_heading_is_a_preamble_scope() {
        let p = parse("intro\n\nmore\n\n## A\n\nbody\n");
        let pre = p.scope_at(1).expect("a scope holds line 1");
        assert_eq!(pre.kind, ScopeKind::Preamble);
        assert_eq!((pre.first, pre.last), (1, 4));
    }

    #[test]
    fn a_frontmatter_block_gives_up_its_keys_and_opens_no_heading() {
        let p = parse("---\nkind: defect\nstatus: open\n---\n# The title\n\nbody\n");
        assert_eq!(
            p.frontmatter,
            Some(Ok(vec![
                ("kind".to_string(), "defect".to_string()),
                ("status".to_string(), "open".to_string()),
            ]))
        );
        // Read as Markdown, the closing `---` turns the key lines above it into a heading nobody
        // wrote.
        let s = scopes("---\nkind: defect\nstatus: open\n---\n# The title\n\nbody\n");
        assert_eq!(s.len(), 1, "{s:#?}");
        assert_eq!(s[0], (1, "The title".into(), 5, 7));
        // The block's lines count as a fence and stay in the prose, so that a reference in a value
        // is read.
        assert_eq!(p.fenced, vec![1, 2, 3, 4]);
        assert!(p.prose[0].text.contains("kind: defect"));
    }

    #[test]
    fn a_line_outside_the_subset_refuses_the_block_by_name() {
        // Each of these must not pass for a key the author left out.
        for (body, why) in [
            ("---\nkind:\n  nested: 1\n---\n", "line 2"),
            ("---\nkind:\n---\n", "line 2"),
            ("---\nkind: defect\ntags:\n---\n", "line 3"),
            ("---\nnot a pair\n---\n", "line 2"),
            ("---\ntags: {a: b}\n---\n", "line 2"),
            ("---\ntags: [a, b]\n---\n", "line 2"),
            ("---\nkind.sub: x\n---\n", "line 2"),
            (
                "---\nkind: a\nkind: b\n---\n",
                "declares `kind` a second time",
            ),
        ] {
            let p = parse(body);
            assert!(
                matches!(&p.frontmatter, Some(Err(e)) if e.contains(why)),
                "{body:?}: {:?}",
                p.frontmatter
            );
        }
    }

    #[test]
    fn a_delimiter_carrying_trailing_whitespace_still_opens_and_closes_the_block() {
        // An editor does not show a trailing space, so one must not lose the block.
        for body in [
            "--- \nkind: defect\n---\n# T\n",
            "---\nkind: defect\n--- \n# T\n",
        ] {
            let p = parse(body);
            assert_eq!(
                p.frontmatter,
                Some(Ok(vec![("kind".to_string(), "defect".to_string())])),
                "{body:?}"
            );
            assert_eq!(scopes(body).len(), 1, "{body:?}: {:#?}", scopes(body));
        }
    }

    #[test]
    fn every_byte_offset_after_a_block_indexes_the_file_as_written() {
        // Removing the block instead of blanking it would shift every code span after it. The
        // accented letter takes two bytes, so blanking it by character would shift them too.
        let text = "---\nkind: défaut\n---\n\nsee `path@a-project@docs/goals.md` here\n";
        let p = parse(text);
        let (a, b) = p.prose[0].code[0];
        assert_eq!(&p.prose[0].text[a..b], "`path@a-project@docs/goals.md`");
        assert!(p.prose[0].is_code(a) && !p.prose[0].is_code(a - 1));
    }

    /// `in_code_span` searches where `is_code` scans, and both have to give the same answer.
    #[test]
    fn the_search_for_a_code_span_answers_as_the_scan_does() {
        let text = "# A `head`\n\n`a` b `cc` d\n\n| `e` | f |\n| --- | --- |\n| g | `hh` |\n\n\
                    x `` ` `` y `z`\n";
        let p = &parse(text).prose[0];
        assert_eq!(p.code.len(), 7, "{:?}", p.code);
        for offset in 0..=text.len() {
            assert_eq!(p.in_code_span(offset), p.is_code(offset), "offset {offset}");
        }
    }

    /// The search relies on this. While wikilinks were enabled, the parser handed one span of each
    /// of these texts over twice.
    #[test]
    fn the_code_spans_are_sorted_and_disjoint() {
        for text in ["[[x|]] `a` ]\n", "[[x\n|]] `a`]\n", "`a` [[x|]] `b` ]\n"] {
            let code = &parse(text).prose[0].code;
            assert!(
                code.windows(2).all(|w| w[0].1 <= w[1].0),
                "{text:?}: {code:?}"
            );
        }
    }

    #[test]
    fn a_leading_thematic_break_is_not_a_frontmatter_block() {
        // Blank lines separate paragraphs, and a block holds none.
        assert_eq!(parse("---\n\nsome prose\n\n---\n").frontmatter, None);
        // A block nobody closed is none.
        assert_eq!(parse("---\nkind: defect\n").frontmatter, None);
        assert_eq!(parse("# A title\n\nbody\n").frontmatter, None);
    }

    /// The wikilink extension would put this name's text out of order.
    #[test]
    fn a_heading_holding_double_brackets_is_named_as_written() {
        assert_eq!(
            scopes("# A [[x|]] `a` ]\n"),
            vec![(1, "A [[x|]] a ]".to_string(), 1, 1)]
        );
    }

    #[test]
    fn a_document_opening_on_a_heading_has_no_preamble() {
        let p = parse("# T\n\nbody\n");
        assert!(!p.scopes.iter().any(|s| s.kind == ScopeKind::Preamble));
    }
}
