use super::*;

// Every fixture below is written as the bytes it means. The checker reads no string
// literal of its own source, per `design@check@checker-source-literals-are-data`, so a rule
// number, a marker, a slug or a path in one is data and not a claim.

fn scan_md(text: &str) -> Vec<Observation> {
    scan(&crate::source::md::parse(text))
        .into_iter()
        .map(|l| l.what)
        .collect()
}

/// The same, over a Rust file, so a test can say which conventions reach source comments.
fn scan_rs(text: &str) -> Vec<Observation> {
    scan(&crate::source::rs::parse(
        text,
        crate::source::Literals::Prose,
    ))
    .into_iter()
    .map(|l| l.what)
    .collect()
}

/// The claim: a heading's closing `#` sequence is no part of its text, so a section title
/// written with one names its section. Mutation checked: the closing group removed from
/// `HEADING`.
#[test]
fn a_closing_hash_sequence_is_no_part_of_a_heading() {
    let found = scan_md("## Arguments ##\n");
    assert!(
        found
            .iter()
            .any(|o| matches!(o, Observation::Heading { level: 2, text } if text == "Arguments")),
        "{found:?}"
    );
}

/// The claim: a slug on a line indented four spaces or more, or by a tab, defines nothing,
/// since markdown reads no heading there, per `design@model@headings-open-with-hash-marks`.
/// The first line is a lazy continuation of the paragraph above it.
#[test]
fn a_slug_on_a_line_indented_past_three_spaces_is_a_mention() {
    let lazy = "A paragraph line,\n    ## into a continuation line `##lazy`\n";
    assert_eq!(
        defs(lazy),
        vec![("lazy".to_string(), SlugSite::Inline)],
        "{:?}",
        scan_md(lazy)
    );
    assert_eq!(
        defs("A paragraph line,\n\t## a tab `##tabbed`\n"),
        vec![("tabbed".to_string(), SlugSite::Inline)]
    );
    // A no-break space after the marks opens no heading, so its slug is a mention.
    assert_eq!(
        defs("##\u{a0}Not a heading `##nbsp`\n"),
        vec![("nbsp".to_string(), SlugSite::Inline)]
    );
    // The line-head form is a definition site too, and the same rule holds for it.
    assert_eq!(
        defs("A paragraph line,\n    `##line-head` text\n"),
        vec![("line-head".to_string(), SlugSite::Inline)]
    );
}

/// The claim: every heading markdown reads and the scanner does not is listed by its line,
/// and a heading the scanner reads is not.
#[test]
fn a_heading_the_scanner_does_not_read_is_listed() {
    let unread = |text: &str| unread_headings(&crate::source::md::parse(text));
    assert_eq!(unread("Setext entry\n---\n\nText.\n"), vec![1]);
    assert_eq!(unread("Text.\n\nSetext title\n===\n"), vec![3]);
    assert_eq!(unread("> ## Quoted\n"), vec![1]);
    assert_eq!(unread("- ## In a list item\n"), vec![1]);
    // A multi-line setext heading opens at its first line.
    assert_eq!(unread("First line\nsecond line\n---\n"), vec![1]);
    // A heading with no text, which `HEADING` does not read.
    assert_eq!(unread("Text.\n\n###\n"), vec![3]);
    // A setext heading whose text opens with a `#` that opens no ATX heading.
    assert_eq!(unread("#5 is a number\n---\n"), vec![1]);
    // A no-break space after the marks opens no ATX heading, so the underline makes it a
    // setext heading.
    assert_eq!(unread("#\u{a0}An entry\n---\n"), vec![1]);
    // The headings the scanner reads, an indented one and a CRLF one included.
    assert_eq!(
        unread("# Title\n\n   ## Indented\n\n## Crlf\r\n\nText.\n"),
        Vec::<u32>::new()
    );
    // A thematic break after a blank line opens no heading, and neither does the
    // closing line of a frontmatter block.
    assert_eq!(unread("Text.\n\n---\n"), Vec::<u32>::new());
    assert_eq!(unread("---\nkind: todo\n---\n# Title\n"), Vec::<u32>::new());
    // A Rust comment holds no section, whatever its lines look like.
    let rs = crate::source::rs::parse(
        "// A section\n// ---------\nfn f() {}\n",
        crate::source::Literals::Prose,
    );
    assert_eq!(unread_headings(&rs), Vec::<u32>::new());
}

#[test]
fn a_heading_inside_a_fence_is_an_illustration() {
    // The generated index labels each citation by the last heading seen, so a
    // heading-shaped line in a fenced example relabelled every entry after it. Two live
    // sites in thaum's tree showed one.
    let fenced = "```sh\n# not a heading, a shell comment\n```\n";
    assert!(
        !scan_md(fenced)
            .iter()
            .any(|o| matches!(o, Observation::Heading { .. })),
        "{:?}",
        scan_md(fenced)
    );
    assert!(scan_md("# A heading\n")
        .iter()
        .any(|o| matches!(o, Observation::Heading { .. })));
}

#[test]
fn a_slug_inside_an_html_comment_defines_nothing() {
    // Parking a section by commenting it out left its anchor defined and pointing at
    // text no reader sees.
    let parked = "<!--\n### Parked `##a-slug`\n-->\n";
    assert!(
        !scan_md(parked)
            .iter()
            .any(|o| matches!(o, Observation::SlugDef { .. })),
        "{:?}",
        scan_md(parked)
    );
}

fn defs(text: &str) -> Vec<(String, SlugSite)> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::SlugDef { id, site } => Some((id, site)),
            _ => None,
        })
        .collect()
}

/// The `@` spans a text yields, as written.
fn spans(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::Span(s) => Some(s),
            _ => None,
        })
        .collect()
}

/// The unanchored path-shaped spans a text yields.
fn unanchored(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::UnanchoredPath(s) => Some(s),
            _ => None,
        })
        .collect()
}

#[test]
fn a_slug_is_recorded_with_its_site_at_every_heading_level_a_cell_and_a_line_head() {
    // The scanner records WHERE the slug sits and decides nothing about whether it
    // defines: that is the entity table's, which reports a level-one or level-four slug
    // as misplaced rather than seeing nothing.
    for level in 1..=6u8 {
        let head = format!("{} The statement `##a-slug`", "#".repeat(level as usize));
        assert_eq!(
            defs(&head),
            vec![("a-slug".to_string(), SlugSite::Heading(level))],
            "{head}"
        );
    }
    // A heading carrying nothing but the slug is recorded too. Requiring text after it
    // is what made every such heading invisible.
    assert_eq!(
        defs("### `##a-slug`"),
        vec![("a-slug".to_string(), SlugSite::Heading(3))]
    );
    // Any cell of a row, and every slug the row holds.
    assert_eq!(
        defs("| `##in-a-cell` | holds | `##last-cell` |"),
        vec![
            ("in-a-cell".to_string(), SlugSite::Cell),
            ("last-cell".to_string(), SlugSite::Cell),
        ]
    );
    // A second slug on a heading or line-head line is a mention, recorded as inline.
    assert_eq!(
        defs("### One `##first` and `##second`"),
        vec![
            ("first".to_string(), SlugSite::Heading(3)),
            ("second".to_string(), SlugSite::Inline),
        ]
    );
    // Indentation does not move the site.
    assert_eq!(
        defs("   ### Head `##indented-head`"),
        vec![("indented-head".to_string(), SlugSite::Heading(3))]
    );
    // The form that predates the heading rule, recorded so the table can report it.
    assert_eq!(
        defs("`##a-slug` — **The statement.**"),
        vec![("a-slug".to_string(), SlugSite::LineHead)]
    );
    // Mid-sentence it is a pointer written in the definition form, recorded so the
    // table can report it; a placeholder is not slug-shaped and is silent.
    assert_eq!(
        defs("write it as `##a-slug` at the end, or `##b` and `##c-d`"),
        vec![
            ("a-slug".to_string(), SlugSite::Inline),
            ("b".to_string(), SlugSite::Inline),
            ("c-d".to_string(), SlugSite::Inline),
        ]
    );
    assert_eq!(defs("write it as `##<slug>` at the end"), Vec::new());
}

#[test]
fn an_id_is_lowercase_words_joined_by_single_hyphens() {
    // The grammar of the specification: one or more `[a-z0-9]` runs joined by single
    // hyphens, so a one-letter id is an id and a doubled or trailing hyphen is not.
    assert_eq!(
        defs("### One `##a`"),
        vec![("a".to_string(), SlugSite::Heading(3))]
    );
    for bad in [
        "### One `##a--b`",
        "### One `##a-`",
        "### One `##-a`",
        "### One `##A`",
    ] {
        assert_eq!(defs(bad), Vec::new(), "{bad}");
    }
}

#[test]
fn a_fence_suppresses_a_definition_and_leaves_every_reference_live() {
    // A fenced heading is an illustration, so a fenced slug defines nothing and is not
    // misplaced either. A fenced REFERENCE is live for every kind: a sketch names what it
    // names on purpose, and an illustration writes a placeholder in angle brackets. Mutation checked: dropping the `illustration` test
    // from the definition arm records the fenced heading as a definition.
    let fenced = "before\n```\n### A head `##a-slug`\n`design@a-component@a-slug` and \
                      `a-component#a-slug` and R15 and `docs/a.md`\n```\nafter\n";
    assert_eq!(defs(fenced), Vec::new(), "{:#?}", scan_md(fenced));
    assert_eq!(spans(fenced), vec!["design@a-component@a-slug".to_string()]);
    assert_eq!(unanchored(fenced), vec!["docs/a.md".to_string()]);
    // The same heading outside the fence is a definition.
    assert_eq!(defs("### A head `##a-slug`\n").len(), 1);
}

#[test]
fn a_source_comment_carries_references_and_its_slugs_are_recorded_for_the_table() {
    // A slug's home is a register home under an anchor, and a Rust file is never one,
    // so a slug in a comment is recorded with its site for the table to report as
    // misplaced. The reference still has to be found, because that is how a doc comment
    // cites the argument for the code under it.
    let src = "/// argued at `design@a-component@a-slug`\n/// ### stated `##a-slug`\nfn f() {}\n";
    let seen = scan_rs(src);
    assert!(seen.contains(&Observation::Span("design@a-component@a-slug".to_string())));
    assert!(seen.contains(&Observation::SlugDef {
        id: "a-slug".to_string(),
        site: SlugSite::Heading(3),
    }));
}

#[test]
fn a_reference_in_a_bound_string_literal_is_not_one_and_a_message_is() {
    // Bound to a name it is a fixture; in a call it is a message a human reads.
    let bound = "fn f() {\n    let n = \"design@a-component@a-slug\";\n}\n";
    assert!(scan_rs(bound).is_empty(), "{:?}", scan_rs(bound));
    let message = "fn f() {\n    g(\"see `design@a-component@a-slug`\");\n}\n";
    assert!(
        scan_rs(message).contains(&Observation::Span("design@a-component@a-slug".to_string())),
        "{:?}",
        scan_rs(message)
    );
}

#[test]
fn a_backticked_span_holding_an_at_sign_is_recorded_as_written_whatever_its_head() {
    // The scanner has no manifest, so it cannot tell a kind from an email address; the
    // candidate rule downstream does. The trailing slash on the second is kept: it is
    // the writer's claim that the target is a directory, and the check asserts it.
    let text = "see `design@a-component@a-slug` and `path@a-component@docs/design/` and \
                    `path@*@docs/design/a.md` and `path@elsewhere@x/y` and \
                    `a-component@docs/a.md` and `user@example.test` and `@docs/a.md`";
    assert_eq!(
        spans(text),
        vec![
            "design@a-component@a-slug".to_string(),
            "path@a-component@docs/design/".to_string(),
            "path@*@docs/design/a.md".to_string(),
            "path@elsewhere@x/y".to_string(),
            "a-component@docs/a.md".to_string(),
            "user@example.test".to_string(),
            "@docs/a.md".to_string(),
        ]
    );
    assert_eq!(
        unanchored(text),
        Vec::<String>::new(),
        "a span is one or the other"
    );
}

#[test]
fn a_span_with_whitespace_or_an_angle_bracket_is_not_recorded() {
    // A placeholder is how the grammar is illustrated, and a sentence in backticks is
    // not a pointer.
    let text = "write `<kind>@<anchor>@<id>` or `path@<component>@docs/a.md`, \
                    not `see the a@b form`";
    assert_eq!(spans(text), Vec::<String>::new());
    assert_eq!(unanchored(text), Vec::<String>::new());
}

#[test]
fn a_bare_two_segment_span_is_an_unanchored_path_shape() {
    // The retired bare form and a dotted upward path: each is recorded so the check can
    // name the grammar, never dropped.
    for span in ["docs/design/a.md", "../../docs/design/a.md", "a/b.json"] {
        let text = format!("see `{span}`");
        assert_eq!(unanchored(&text), vec![span.to_string()], "{span}");
        assert_eq!(spans(&text), Vec::<String>::new(), "{span}");
    }
}

#[test]
fn a_single_segment_span_is_a_name_rather_than_a_pointer() {
    // A directory named beside its slash and a bare filename are prose naming a thing.
    // Flagging them would bury the real dangling references under noise.
    let text = "see `past/` and `citations.py` and `a/`";
    assert_eq!(unanchored(text), Vec::<String>::new());
    assert_eq!(spans(text), Vec::<String>::new());
}

/// The claim: a backticked span that is one word in the id grammar is recorded as a bare
/// name, and a span with a capital, a dot, a slash, an `@` or a space is not. Mutation
/// checked: the pattern widened to `[^`\s]+` records `citations.py` and `Name`.
#[test]
fn a_one_word_span_in_the_id_grammar_is_a_bare_name() {
    let names = |text: &str| -> Vec<String> {
        scan_md(text)
            .into_iter()
            .filter_map(|o| match o {
                Observation::BareName(n) => Some(n),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        names("`a-skill`, `x2`, `citations.py`, `Name`, `a/b`, `skill@a`, `two words`, `-a`\n"),
        vec!["a-skill".to_string(), "x2".to_string()]
    ); // Inside a fenced block too, since a reference is live there.
    assert_eq!(
        names("```\nrun `a-skill`\n```\n"),
        vec!["a-skill".to_string()]
    );
    // A name wrapped at one of its hyphens is recorded joined, at the line it opens on.
    let wrapped = "A wrapped `knowledge-architect-\nreview` name, and `a b-\nc` prose.\n";
    assert_eq!(
        names(wrapped),
        vec!["knowledge-architect-review".to_string()]
    );
    // A Rust comment is prose; a string literal bound to a name is data.
    let rs = scan_rs("// Run `a-skill`.\nconst X: &str = \"`b-skill`\";\n");
    let rs: Vec<_> = rs
        .into_iter()
        .filter_map(|o| match o {
            Observation::BareName(n) => Some(n),
            _ => None,
        })
        .collect();
    assert_eq!(rs, vec!["a-skill".to_string()]);
}

#[test]
fn meta_notation_is_not_path_shaped() {
    // A space, a colon or an angle bracket puts a span outside the path class, which is
    // what lets documentation of the syntax show a placeholder without a carve-out.
    let text = "write `path@<component>@docs/design/a.md` or `see the docs/design/a.md form` \
                    or `https://a.test/docs/design/a.md`";
    assert_eq!(unanchored(text), Vec::<String>::new());
    assert_eq!(spans(text), Vec::<String>::new());
}

/// The links a text yields, as their targets.
fn links(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::Link(t) => Some(t),
            _ => None,
        })
        .collect()
}

/// The spans a text yields that cross a line break, joined.
fn wrapped(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::WrappedSpan(s) => Some(s),
            _ => None,
        })
        .collect()
}

#[test]
fn a_pointer_span_across_a_line_break_is_recorded_joined_and_nothing_else_is_misread() {
    // Each half holds no closed span, so read line by line the reference was neither a
    // span nor a path: resolved by nothing. The closing backtick on the second line
    // must not pair with the next one, or every span after it is shifted.
    let text =
        "the walk in `path@an-engine@src/\nrules/layers.rs` reads `path@a@b.md` and `c/d.md`\n";
    assert_eq!(
        wrapped(text),
        vec!["path@an-engine@src/rules/layers.rs".to_string()]
    );
    assert_eq!(spans(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(unanchored(text), vec!["c/d.md".to_string()]);
    // A path split the same way is recorded too.
    assert_eq!(
        wrapped("see `docs/design/\na.md` here\n"),
        vec!["docs/design/a.md".to_string()]
    );
}

#[test]
fn a_wrapped_span_is_located_at_the_line_it_opens_on() {
    let text = "one\ntwo `path@a@\nb.md` three\n";
    let located: Vec<u32> = scan(&crate::source::md::parse(text))
        .into_iter()
        .filter(|l| matches!(l.what, Observation::WrappedSpan(_)))
        .map(|l| l.line)
        .collect();
    assert_eq!(located, vec![2]);
}

#[test]
fn a_wrapped_span_that_is_no_pointer_is_not_recorded() {
    // Prose in a code span wraps across lines all the time; only a span that would be a
    // reference or a path once joined is a pointer nothing reads.
    for text in [
        "a `cargo x\nsoak` run\n",
        "the `**bold\nclause.**` form\n",
        "one `word/\n` and nothing\n",
    ] {
        assert_eq!(wrapped(text), Vec::<String>::new(), "{text}");
    }
    // A span a fence holds is an illustration of shell text, where a backtick is literal.
    assert_eq!(
        wrapped("```sh\necho `path@a@\nb.md`\n```\n"),
        Vec::<String>::new()
    );
}

#[test]
fn the_closing_half_of_a_wrapped_span_opens_nothing_on_its_line() {
    // The second line holds the closing backtick and one whole span: three backticks. If
    // the closing one still counted, the line would leave a span open, and the third
    // line's first backtick would close it rather than open its own span.
    let text = "in `path@a@\nb.md` and `c/d.md` here,\nthen `e/f.md` too\n";
    assert_eq!(wrapped(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(
        unanchored(text),
        vec!["c/d.md".to_string(), "e/f.md".to_string()]
    );
}

#[test]
fn a_fence_leaves_no_span_open_for_the_prose_after_it() {
    // A closing fence is three backticks, an odd count: read as prose it would open a
    // span, and the next line's first backtick would close it and shift every span on
    // that line.
    let text = "```sh\necho x\n```\nSee `path@a@b.md` and `c/d.md`.\n";
    assert_eq!(spans(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(unanchored(text), vec!["c/d.md".to_string()]);
    assert_eq!(wrapped(text), Vec::<String>::new());
}

#[test]
fn a_line_or_fragment_suffix_keeps_a_span_path_shaped() {
    // The file-and-line idiom editors print, and a heading fragment: each is a pointer
    // with no anchor, and the suffix used to put it outside the path class.
    for span in ["notes/a.md:12", "notes/a.md:12-14", "notes/a.md#a-heading"] {
        let text = format!("see `{span}`");
        assert_eq!(unanchored(&text), vec![span.to_string()], "{span}");
    }
    // One segment stays a name, whatever its suffix.
    assert_eq!(unanchored("see `a.md:12`"), Vec::<String>::new());
}

#[test]
fn an_angle_bracketed_or_titled_link_target_is_recorded_without_its_markup() {
    assert_eq!(links("[t](<notes/a.md>)"), vec!["notes/a.md".to_string()]);
    assert_eq!(
        links("[t](<notes/my file.md>)"),
        vec!["notes/my file.md".to_string()]
    );
    assert_eq!(
        links("[t](notes/a.md \"A title\")"),
        vec!["notes/a.md".to_string()]
    );
    assert_eq!(
        links("[t](notes/a.md 'A title')"),
        vec!["notes/a.md".to_string()]
    );
    assert_eq!(
        links("[t](notes/a.md (A title))"),
        vec!["notes/a.md".to_string()]
    );
    assert_eq!(links("[t](notes/a.md)"), vec!["notes/a.md".to_string()]);
}

#[test]
fn a_link_definition_is_recorded_as_a_link_and_a_footnote_is_not() {
    // A reference-style link resolves through its definition, so the definition is the
    // target a renderer follows.
    assert_eq!(
        links("[t][m]\n\n[m]: notes/a.md\n"),
        vec!["notes/a.md".to_string()]
    );
    assert_eq!(
        links("   [m]: <notes/a.md> \"T\"\n"),
        vec!["notes/a.md".to_string()]
    );
    assert_eq!(links("[^1]: a footnote\n"), Vec::<String>::new());
    assert_eq!(links("`[m]: notes/a.md`\n"), Vec::<String>::new());
}

#[test]
fn no_backtick_shape_on_one_line_loses_a_span_on_the_next() {
    // Each first line leaves a count of backticks a naive parity reads as a span left
    // open. The span on the line after must be recorded whatever the first line holds.
    for first in [
        "write `` ` `` to show a backtick.",
        "the span ``a`b`` holds one.",
        "an escaped \\` backtick.",
        "a lone backtick ` then",
        "| `\\|` pipe ` | x |",
        "an open `b",
    ] {
        let text = format!("{first}\nsee `design@a@b` here and `c/d.md` too.\n");
        assert_eq!(spans(&text), vec!["design@a@b".to_string()], "{first}");
        assert_eq!(unanchored(&text), vec!["c/d.md".to_string()], "{first}");
    }
    // A span over three lines, and the line after it.
    let text = "The type `Foo { a: A,\nb: B,\nc: C }` is long.\nsee `design@a@b` here.\n";
    assert_eq!(spans(text), vec!["design@a@b".to_string()]);
    assert_eq!(wrapped(text), Vec::<String>::new());
}

#[test]
fn a_span_over_three_lines_is_no_wrapped_pointer() {
    assert_eq!(
        wrapped("see `path@a@\nb/\nc.md` here\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_blank_line_or_a_commented_line_ends_an_open_span() {
    for between in ["", "<!-- c -->"] {
        let text = format!("an open `path@a@\n{between}\nb.md` and more\n");
        assert_eq!(wrapped(&text), Vec::<String>::new(), "{between:?}");
    }
}

#[test]
fn a_wrapped_span_whose_first_half_is_a_plain_word_is_no_pointer() {
    // Rendered, the break is a space: `foo bar/baz` is a phrase, not a path.
    assert_eq!(
        wrapped("a span `foo\nbar/baz` wrapped\n"),
        Vec::<String>::new()
    );
    // Nor is a first half whose text holds a space, `@` or not.
    assert_eq!(wrapped("a `two words@a@\nb` here\n"), Vec::<String>::new());
}

#[test]
fn a_wrapped_path_with_a_line_suffix_is_recorded() {
    assert_eq!(
        wrapped("see `docs/design/\na.md:12` here\n"),
        vec!["docs/design/a.md:12".to_string()]
    );
}

#[test]
fn a_suffix_after_no_file_extension_is_no_path() {
    // An issue number and an image tag: each names no file here.
    let text = "fixed in `rust-lang/rust#12345`; run `library/postgres:16`.";
    assert_eq!(unanchored(text), Vec::<String>::new());
    // A numeric fragment on a file is an issue-like number too, not a heading.
    assert_eq!(unanchored("see `notes/a.md#12`"), Vec::<String>::new());
}

/// The claim: a bare link target holds balanced parentheses, as CommonMark reads a link
/// destination, three levels deep, and a parenthesised title after a space is still no part of
/// it; a target nested four levels deep, or with an unbalanced `(`, is read up to its first
/// `)`, so the link check reports it; a group may be empty and holds no space. Mutations
/// checked, on the second branch of `MD_LINK`,
/// `((?:[^()\s<]|\((?:[^()\s<]|\((?:[^()\s<]|\([^()\s<]*\))*\))*\))+)`: set to `([^)\s<]+)`,
/// it records `a(b` for the first; caught. Set to its two-level form,
/// `((?:[^()\s<]|\((?:[^()\s<]|\([^()\s<]*\))*\))+)`, it records `a(b(c(d` for the third;
/// caught. And the last branch, `([^)\s<]+)`, set to `(x\A)`, which matches nothing: it records
/// nothing for the fourth; caught.
#[test]
fn a_bare_link_target_holds_balanced_parentheses() {
    assert_eq!(links("[t](a(b).rs)"), vec!["a(b).rs".to_string()]);
    assert_eq!(links("[t](a(b(c)).rs)"), vec!["a(b(c)).rs".to_string()]);
    assert_eq!(
        links("[t](a(b(c(d))).rs)"),
        vec!["a(b(c(d))).rs".to_string()]
    );
    assert_eq!(
        links("[t](a(b(c(d(e)))).rs)"),
        vec!["a(b(c(d(e".to_string()]
    );
    assert_eq!(links("[t](a(b).rs (A title))"), vec!["a(b).rs".to_string()]);
    assert_eq!(links("[t](a.md (A title))"), vec!["a.md".to_string()]);
    assert_eq!(links("[t](a(b)"), vec!["a(b".to_string()]);
    assert_eq!(links("[t](a().md)"), vec!["a().md".to_string()]);
    assert_eq!(links("[t](a(()).md)"), vec!["a(()).md".to_string()]);
    assert_eq!(links("[t](a(b c).md)"), Vec::<String>::new());
}

#[test]
fn a_link_target_followed_by_spaces_is_recorded() {
    assert_eq!(links("[t](notes/a.md )"), vec!["notes/a.md".to_string()]);
}

#[test]
fn an_escaped_backtick_or_a_longer_run_does_not_hide_a_wrapped_span_after_it() {
    for first in [
        "an escaped \\` then `path@a@",
        "a `` x ` y `` then `path@a@",
    ] {
        let text = format!("{first}\nb.md` here\n");
        assert_eq!(wrapped(&text), vec!["path@a@b.md".to_string()], "{first}");
    }
}

#[test]
fn a_span_left_open_before_a_blank_line_does_not_shift_the_next_paragraph() {
    // Read as one span across the blank line, the second paragraph's first backtick
    // would close it and its second would open a false one before the reference.
    let text = "one `x\n\nb` then `path@a@\nc.md` y\n";
    assert_eq!(wrapped(text), Vec::<String>::new());
}

#[test]
fn a_definition_shaped_line_inside_a_code_span_is_no_link() {
    // The span opens on the line before, so the anchored pattern alone would take it.
    assert_eq!(links("see `a\n[m]: notes/a.md` b\n"), Vec::<String>::new());
}

/// The plain words a text yields, with their lines.
fn words(text: &str) -> Vec<(u32, String)> {
    scan(&crate::source::md::parse(text))
        .into_iter()
        .filter_map(|l| match l.what {
            Observation::PlainWord(w) => Some((l.line, w)),
            _ => None,
        })
        .collect()
}

/// The reference-shaped tokens outside backticks a text yields, with their lines and whether
/// each sits beside a reference to an issue entry.
fn tokens(text: &str) -> Vec<(u32, String, bool)> {
    scan(&crate::source::md::parse(text))
        .into_iter()
        .filter_map(|l| match l.what {
            Observation::UnquotedReference {
                token,
                beside_issue,
            } => Some((l.line, token, beside_issue)),
            _ => None,
        })
        .collect()
}

fn bare(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::BareName(n) => Some(n),
            _ => None,
        })
        .collect()
}

/// The claim: a plain word is an id of two segments or more bounded by no letter, digit,
/// hyphen, slash, `@`, `#` or brace, and followed by no `.` before a letter or a digit, and
/// it is outside every code span. Mutations checked: dropping the `.` clause of `bounded`
/// records `need-test` out of `need-test.md`; dropping the brace from it records the slug
/// of a `{{slug:...}}` placeholder; dropping the code test records `in-code`.
#[test]
fn a_plain_word_is_a_bounded_id_of_two_segments_outside_code() {
    let text = "The need-test applies. See need-test.md, docs/need-test, `in-code`, \
                    design@a-b@need-test, #need-test, one, A-need-test, need-test-x and \
                    {{slug:need-test}} or (pre-merge), x2-y.\n";
    assert_eq!(
        words(text),
        vec![
            (1, "need-test".to_string()),
            // A longer word holding the id is its own word, not the id.
            (1, "need-test-x".to_string()),
            (1, "pre-merge".to_string()),
            (1, "x2-y".to_string()),
        ]
    );
    // A fenced line reads its own backtick pairs as code, since the parser marks no span
    // there, and its plain words are read.
    assert_eq!(
        words("```\nrun need-test and `in-code`\n```\n"),
        vec![(2, "need-test".to_string())]
    );
}

/// The claim, per `design@check@plain-word-lint`: a quotation silences its
/// own text and nothing past its paragraph. An id after an unclosed `"` in one paragraph is
/// silent there and recorded in the next; an id inside a closed quotation is silent while the
/// same id beside it on the line is recorded. Mutations checked: not ending the quotation at
/// a blank line silences line 3's id; ignoring the closing mark silences the id after it.
#[test]
fn a_quotation_silences_its_own_text_and_nothing_past_its_paragraph() {
    assert_eq!(
        words("They said \"see need-test\nand more\n\nneed-test stands plain.\n"),
        vec![(4, "need-test".to_string())]
    );
    assert_eq!(
        words("Quoted \"need-test\" and need-test plain.\n"),
        vec![(1, "need-test".to_string())]
    );
    // Typographic marks, a blockquote line, and a mark inside a code span, which opens
    // nothing.
    assert_eq!(
        words("“need-test” then `\"` and need-test.\n> need-test quoted\n"),
        vec![(1, "need-test".to_string())]
    );
    // A heading ends a paragraph, so a quotation left open above it ends there.
    assert_eq!(
        words("An \"open quote\n## A heading\nneed-test here.\n"),
        vec![(3, "need-test".to_string())]
    );
    // The same holds of a bare id and a reference-shaped token in a quotation.
    assert_eq!(bare("\"`need-test`\" and `need-test`\n"), vec!["need-test"]);
    assert_eq!(tokens("\"design@a-b@c-d\"\n"), vec![]);
}

/// The claim: a reference-shaped token outside backticks is recorded without the punctuation
/// and the emphasis that close it, after a character that is no letter, digit, `@`, `/`, `.`
/// or backtick, and holding no angle bracket; and it carries whether its paragraph holds a
/// backticked reference to an issue entry, before it or after it. Mutations checked: not
/// trimming the end records the token with its full stop; dropping the opener test records the token
/// inside the URL; recording `beside_issue` at the token's line alone misses the issue
/// reference on the next line.
#[test]
fn a_reference_shaped_token_outside_backticks_is_recorded_with_its_paragraph() {
    assert_eq!(
        tokens(
            "See design@a-b@c-d. And (**path@*@x/y.md**), not https://h.test/design@a@b, \
                 `design@a@b`, <design@a@b> or design@<anchor>@<id>.\n"
        ),
        vec![
            (1, "design@a-b@c-d".to_string(), false),
            (1, "path@*@x/y.md".to_string(), false),
        ]
    );
    assert_eq!(
        tokens("written design@a-b@c-d bare,\nbeside `issue@a-b@gap-entry`.\n\ndesign@a-b@e-f\n"),
        vec![
            (1, "design@a-b@c-d".to_string(), true),
            (4, "design@a-b@e-f".to_string(), false),
        ]
    );
}

/// The claim: a quotation ends where a renderer starts another block, a fence's edge, a list
/// item or a table row, as well as at a blank line. Mutation checked: not ending the paragraph
/// at `BLOCK_START` or at a fence's edge silences the id after the open mark.
#[test]
fn a_quotation_ends_at_a_fence_a_list_item_and_a_table_row() {
    assert_eq!(
        words("A screen of 5\" width\n```\nfence need-test\n```\nAfter need-test.\n"),
        vec![(3, "need-test".to_string()), (5, "need-test".to_string())]
    );
    assert_eq!(
        words("- item \"one\n- item need-test two\n"),
        vec![(2, "need-test".to_string())]
    );
    assert_eq!(
        words("| 5\" | x |\n| need-test | y |\n"),
        vec![(2, "need-test".to_string())]
    );
    // A fenced line opening with `>` is no blockquote.
    assert_eq!(
        words("```\n> need-test\n```\n"),
        vec![(2, "need-test".to_string())]
    );
}

/// The claim: a backticked id wrapped at a hyphen inside a quotation is silent, as one on one
/// line is. Mutation checked: dropping `quoted` from the wrapped name's filter records it.
#[test]
fn a_wrapped_bare_id_inside_a_quotation_is_silent() {
    assert_eq!(
        bare("The owner said \"keep `need-\ntest` as it is\".\n"),
        Vec::<String>::new()
    );
    assert_eq!(bare("Keep `need-\ntest` as it is.\n"), vec!["need-test"]);
}

/// The claim: a reference written as a link's text ends at the `]` that closes it, and one
/// with a possessive at its apostrophe. Mutation checked: not cutting the token at `]` or at an
/// apostrophe records nothing for those lines.
#[test]
fn a_reference_as_a_link_s_text_is_recorded() {
    assert_eq!(
        tokens("See [design@a-b@c-d](https://h.test/x) here.\n\nSee [design@a-b@e-f][r].\n"),
        vec![
            (1, "design@a-b@c-d".to_string(), false),
            (3, "design@a-b@e-f".to_string(), false),
        ]
    );
    // A possessive ends the token too.
    assert_eq!(
        tokens("design@a-b@c-d's argument, and design@a-b@e-f’s.\n"),
        vec![
            (1, "design@a-b@c-d".to_string(), false),
            (1, "design@a-b@e-f".to_string(), false),
        ]
    );
}

/// The claim: an HTML comment inside a line and a URL hold no plain word, and a backtick left
/// unpaired by the parser pairs with nothing. Mutations checked: dropping `HIDDEN` records the
/// two ids; dropping the code-span test of a bare id records `need-test` in backticks.
#[test]
fn hidden_text_and_a_stray_backtick_hold_no_id() {
    assert_eq!(
        words("Hidden <!-- need-test --> and https://h.test/?q=need-test here.\n"),
        Vec::<(u32, String)>::new()
    );
    assert_eq!(bare("A `a b`need-test` thing.\n"), Vec::<String>::new());
}

/// The claim: the value of a frontmatter `name` line is the name a skill or an agent is
/// defined by, and is no plain word; the frontmatter's other values are read. Mutation
/// checked: not skipping the name line records `an-agent` at line 2.
#[test]
fn a_frontmatter_name_is_no_plain_word() {
    assert_eq!(
        words("---\nname: an-agent\ndescription: runs a-skill\n---\n# An agent\n"),
        vec![(3, "a-skill".to_string())]
    );
}

/// The claim: a Rust comment's plain words are read, and a string literal bound to a name is
/// data.
#[test]
fn a_comment_s_plain_words_are_read_and_a_bound_literal_is_not() {
    let rs = scan_rs("// Run need-test.\nconst X: &str = \"a-skill\";\n");
    let rs: Vec<_> = rs
        .into_iter()
        .filter_map(|o| match o {
            Observation::PlainWord(w) => Some(w),
            _ => None,
        })
        .collect();
    assert_eq!(rs, vec!["need-test".to_string()]);
}

#[test]
fn heading_spelling_without_a_markdown_section_cannot_define_an_entry() {
    for block in [
        "<div>\n## Hidden `##hidden-entry`\n</div>",
        "+++\n## Hidden `##hidden-entry`\n+++",
        "---\nkind: todo\n\n## Hidden `##hidden-entry`\n---",
    ] {
        let text = format!("{block}\n\n## Visible `##visible-entry`\n");
        let observations = scan_md(&text);
        let headings: Vec<_> = observations
            .iter()
            .filter_map(|o| match o {
                Observation::Heading { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(headings, ["Visible `##visible-entry`"], "{block}");
        assert_eq!(
            defs(&text),
            [
                ("hidden-entry".into(), SlugSite::Inline),
                ("visible-entry".into(), SlugSite::Heading(2)),
            ],
            "{block}"
        );
    }
}

#[test]
fn delimiters_inside_a_document_cannot_swallow_a_section() {
    for delimiter in ["---", "+++"] {
        let text = format!(
            "# First\n\n{delimiter}\n## Supplement\n\n### Next `##next-entry`\n\n{delimiter}\n"
        );
        let doc = crate::source::md::parse(&text);
        assert!(scan(&doc).iter().any(|o| matches!(&o.what,
            Observation::Heading { level: 2, text } if text == "Supplement")));
        assert_eq!(defs(&text), [("next-entry".into(), SlugSite::Heading(3))]);
        assert_eq!(doc.scope_at(6).unwrap().first, 6);
    }
}
