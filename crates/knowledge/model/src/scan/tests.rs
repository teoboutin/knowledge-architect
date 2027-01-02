use super::*;

// The checker reads no string of its own source, per
// `design@check@checker-source-literals-are-data`, so a fixture can hold a citation or a slug as it
// means it.

fn scan_md(text: &str) -> Vec<Observation> {
    scan(&crate::source::md::parse(text))
        .into_iter()
        .map(|l| l.what)
        .collect()
}

/// The same over a Rust file.
fn scan_rs(text: &str) -> Vec<Observation> {
    scan(&crate::source::rs::parse(
        text,
        crate::source::Literals::Prose,
    ))
    .into_iter()
    .map(|l| l.what)
    .collect()
}

/// A closing sequence of `#` left in the text would give the section another name.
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

/// Markdown reads no heading on such a line, per `design@model@headings-open-with-hash-marks`. The
/// first one continues the paragraph above it.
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
    // A no-break space after the marks opens no heading.
    assert_eq!(
        defs("##\u{a0}Not a heading `##nbsp`\n"),
        vec![("nbsp".to_string(), SlugSite::Inline)]
    );
    assert_eq!(
        defs("A paragraph line,\n    `##line-head` text\n"),
        vec![("line-head".to_string(), SlugSite::Inline)]
    );
}

/// A heading that Markdown reads and we do not would change the sections unseen, so each has to be
/// listed.
#[test]
fn a_heading_the_scanner_does_not_read_is_listed() {
    let unread = |text: &str| unread_headings(&crate::source::md::parse(text));
    assert_eq!(unread("Setext entry\n---\n\nText.\n"), vec![1]);
    assert_eq!(unread("Text.\n\nSetext title\n===\n"), vec![3]);
    assert_eq!(unread("> ## Quoted\n"), vec![1]);
    assert_eq!(unread("- ## In a list item\n"), vec![1]);
    // Reported at its first line.
    assert_eq!(unread("First line\nsecond line\n---\n"), vec![1]);
    assert_eq!(unread("Text.\n\n###\n"), vec![3]);
    // The `#` opens no heading here, so the underline does.
    assert_eq!(unread("#5 is a number\n---\n"), vec![1]);
    // A no-break space after the marks opens none either.
    assert_eq!(unread("#\u{a0}An entry\n---\n"), vec![1]);
    // The spelling we accept, indented and with a carriage return.
    assert_eq!(
        unread("# Title\n\n   ## Indented\n\n## Crlf\r\n\nText.\n"),
        Vec::<u32>::new()
    );
    // A thematic break and the closing line of a metadata block open no heading.
    assert_eq!(unread("Text.\n\n---\n"), Vec::<u32>::new());
    assert_eq!(unread("---\nkind: todo\n---\n# Title\n"), Vec::<u32>::new());
    // A Rust comment holds no section.
    let rs = crate::source::rs::parse(
        "// A section\n// ---------\nfn f() {}\n",
        crate::source::Literals::Prose,
    );
    assert_eq!(unread_headings(&rs), Vec::<u32>::new());
}

#[test]
fn a_heading_inside_a_fence_is_an_illustration() {
    // A shell comment in a fence looks like a heading, and would end the section that shows it.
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
    // A citation of a section somebody commented out would lead to text no reader sees.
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

fn spans(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::Span(s) => Some(s),
            _ => None,
        })
        .collect()
}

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
    // The entity table can report a misplaced slug only if the scanner records it, at every level
    // and place.
    for level in 1..=6u8 {
        let head = format!("{} The statement `##a-slug`", "#".repeat(level as usize));
        assert_eq!(
            defs(&head),
            vec![("a-slug".to_string(), SlugSite::Heading(level))],
            "{head}"
        );
    }
    // A heading with no text before its slug.
    assert_eq!(
        defs("### `##a-slug`"),
        vec![("a-slug".to_string(), SlugSite::Heading(3))]
    );
    assert_eq!(
        defs("| `##in-a-cell` | holds | `##last-cell` |"),
        vec![
            ("in-a-cell".to_string(), SlugSite::Cell),
            ("last-cell".to_string(), SlugSite::Cell),
        ]
    );
    // A second slug on the line is a mention.
    assert_eq!(
        defs("### One `##first` and `##second`"),
        vec![
            ("first".to_string(), SlugSite::Heading(3)),
            ("second".to_string(), SlugSite::Inline),
        ]
    );
    assert_eq!(
        defs("   ### Head `##indented-head`"),
        vec![("indented-head".to_string(), SlugSite::Heading(3))]
    );
    assert_eq!(
        defs("`##a-slug` — **The statement.**"),
        vec![("a-slug".to_string(), SlugSite::LineHead)]
    );
    // Within a sentence it is a pointer written in the form of a definition. A placeholder does
    // not have the shape of a slug.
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

/// The finding on a misplaced slug asks to move or delete it, and either would alter a quotation.
#[test]
fn a_slug_in_a_quotation_is_not_recorded_unless_it_defines_a_heading() {
    assert_eq!(
        defs("They wrote: \"rename `##some-goal` please\".\n\n> keep `##other-goal` as it is\n"),
        vec![]
    );
    // A wrapped quotation can bring the slug to the head of its line.
    assert_eq!(
        defs("They wrote: \"rename\n`##some-goal` please\".\n"),
        vec![]
    );
    assert_eq!(
        defs("They wrote \"rename it\", so `##some-goal` goes.\n"),
        vec![("some-goal".to_string(), SlugSite::Inline)]
    );
    assert_eq!(
        defs("### A screen of 5\" width `##wide-screen`\n"),
        vec![("wide-screen".to_string(), SlugSite::Heading(3))]
    );
}

#[test]
fn an_id_is_lowercase_words_joined_by_single_hyphens() {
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
    // A sketch in a fence shows an entry without defining it. The references in it are meant, and
    // are checked.
    let fenced = "before\n```\n### A head `##a-slug`\n`design@a-component@a-slug` and \
                      `a-component#a-slug` and R15 and `docs/a.md`\n```\nafter\n";
    assert_eq!(defs(fenced), Vec::new(), "{:#?}", scan_md(fenced));
    assert_eq!(spans(fenced), vec!["design@a-component@a-slug".to_string()]);
    assert_eq!(unanchored(fenced), vec!["docs/a.md".to_string()]);
    assert_eq!(defs("### A head `##a-slug`\n").len(), 1);
}

#[test]
fn a_source_comment_carries_references_and_its_slugs_are_recorded_for_the_table() {
    // A doc comment cites the design of the code under it. It can define no entry, so its slug is
    // recorded only to be reported.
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
    // Bound to a name it is data. In a call it is a message somebody reads.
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
    // The scanner cannot tell a kind from the name of an email address. The trailing slash claims
    // that the target is a directory, which the check asserts, so it has to stay.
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
    // Angle brackets show a form, and a sentence in backticks is no pointer.
    let text = "write `<kind>@<anchor>@<id>` or `path@<component>@docs/a.md`, \
                    not `see the a@b form`";
    assert_eq!(spans(text), Vec::<String>::new());
    assert_eq!(unanchored(text), Vec::<String>::new());
}

#[test]
fn a_bare_two_segment_span_is_an_unanchored_path_shape() {
    // A path without an anchor and an upward path are both recorded, or nothing would report them.
    for span in ["docs/design/a.md", "../../docs/design/a.md", "a/b.json"] {
        let text = format!("see `{span}`");
        assert_eq!(unanchored(&text), vec![span.to_string()], "{span}");
        assert_eq!(spans(&text), Vec::<String>::new(), "{span}");
    }
}

#[test]
fn a_single_segment_span_is_a_name_rather_than_a_pointer() {
    // In prose a file name or a directory beside its slash names a thing. Reporting them would bury
    // the stale pointers.
    let text = "see `past/` and `citations.py` and `a/`";
    assert_eq!(unanchored(text), Vec::<String>::new());
    assert_eq!(spans(text), Vec::<String>::new());
}

/// A capital, a dot, a slash, an `@` or a space puts a span outside the grammar of ids. In a
/// wrapped name, only a break after a hyphen joins the halves.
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
    let wrapped = "A wrapped `knowledge-architect-\nreview` name, and `a b-\nc` prose.\n";
    assert_eq!(
        names(wrapped),
        vec!["knowledge-architect-review".to_string()]
    );
    // A comment is read. A string bound to a name is data.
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
    // Documentation of the syntax has to be able to show a form without a finding.
    let text = "write `path@<component>@docs/design/a.md` or `see the docs/design/a.md form` \
                    or `https://a.test/docs/design/a.md`";
    assert_eq!(unanchored(text), Vec::<String>::new());
    assert_eq!(spans(text), Vec::<String>::new());
}

fn links(text: &str) -> Vec<String> {
    scan_md(text)
        .into_iter()
        .filter_map(|o| match o {
            Observation::Link(t) => Some(t),
            _ => None,
        })
        .collect()
}

/// The spans across a line break that a text yields, joined.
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
    // Neither half is a closed span, so nothing would resolve this reference if each line were read
    // alone. The closing backtick on the second line must not pair with the next one, which would
    // shift every span after it.
    let text =
        "the walk in `path@an-engine@src/\nrules/layers.rs` reads `path@a@b.md` and `c/d.md`\n";
    assert_eq!(
        wrapped(text),
        vec!["path@an-engine@src/rules/layers.rs".to_string()]
    );
    assert_eq!(spans(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(unanchored(text), vec!["c/d.md".to_string()]);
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
    // Prose in a code span wraps all the time.
    for text in [
        "a `cargo x\nsoak` run\n",
        "the `**bold\nclause.**` form\n",
        "one `word/\n` and nothing\n",
        // A page shows the inner backticks, so the author is quoting the broken form.
        "write `` `path@a@\nb.md` `` to show it\n",
    ] {
        assert_eq!(wrapped(text), Vec::<String>::new(), "{text}");
    }
    // In a fence of shell text a backtick is literal.
    assert_eq!(
        wrapped("```sh\necho `path@a@\nb.md`\n```\n"),
        Vec::<String>::new()
    );
}

#[test]
fn the_closing_half_of_a_wrapped_span_opens_nothing_on_its_line() {
    // The second line holds three backticks. If the closing one also opened a span, the third
    // line's first backtick would close that one instead of opening its own.
    let text = "in `path@a@\nb.md` and `c/d.md` here,\nthen `e/f.md` too\n";
    assert_eq!(wrapped(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(
        unanchored(text),
        vec!["c/d.md".to_string(), "e/f.md".to_string()]
    );
}

#[test]
fn a_fence_leaves_no_span_open_for_the_prose_after_it() {
    // Read as prose, the closing fence would open a span, which the next line's first backtick
    // would close, shifting every span on that line.
    let text = "```sh\necho x\n```\nSee `path@a@b.md` and `c/d.md`.\n";
    assert_eq!(spans(text), vec!["path@a@b.md".to_string()]);
    assert_eq!(unanchored(text), vec!["c/d.md".to_string()]);
    assert_eq!(wrapped(text), Vec::<String>::new());
}

#[test]
fn a_line_or_fragment_suffix_keeps_a_span_path_shaped() {
    // Editors print a location this way, so a pointer without an anchor can carry a suffix.
    for span in ["notes/a.md:12", "notes/a.md:12-14", "notes/a.md#a-heading"] {
        let text = format!("see `{span}`");
        assert_eq!(unanchored(&text), vec![span.to_string()], "{span}");
    }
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
    // A renderer follows a reference-style link through its definition.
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
    // Counting backticks would leave a span open after each of these lines and lose the reference
    // on the next.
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
    // The break renders as a space, so `foo bar/baz` is a phrase.
    assert_eq!(
        wrapped("a span `foo\nbar/baz` wrapped\n"),
        Vec::<String>::new()
    );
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
    // An issue number and an image tag.
    let text = "fixed in `rust-lang/rust#12345`; run `library/postgres:16`.";
    assert_eq!(unanchored(text), Vec::<String>::new());
    // A number after `#` reads as an issue's, not as a heading.
    assert_eq!(unanchored("see `notes/a.md#12`"), Vec::<String>::new());
}

/// The check of a link needs the file name that a renderer follows. Where a renderer shows the
/// brackets as text there is no link to check.
#[test]
fn a_bare_link_target_is_read_as_commonmark_does() {
    for (text, target) in [
        ("[t](a(b(c(d(e)))).rs)", Some("a(b(c(d(e)))).rs")),
        ("[t](a(b).rs (A title))", Some("a(b).rs")),
        ("[t](a().md)", Some("a().md")),
        (r"[t](a\).md)", Some("a).md")),
        (r"[t](a\(b.md)", Some("a(b.md")),
        ("[t](a<b.md)", Some("a<b.md")),
        ("[t](a(b).md (x(y)))", None),
        ("[t](a(b)", None),
        ("[t](a(b c).md)", None),
        ("[t]()", None),
    ] {
        let expected: Vec<String> = target.into_iter().map(String::from).collect();
        assert_eq!(links(text), expected, "{text}");
    }
}

/// A line of prose may break anywhere, so a link that spans two lines is common. Its finding names
/// the line it starts on.
#[test]
fn a_link_across_lines_is_recorded_where_it_starts() {
    let text = "see\n[a long\ntext](a.md) and [b](\nb.md)\n\n> [m]:\n> c.md\n";
    let located: Vec<_> = scan(&crate::source::md::parse(text))
        .into_iter()
        .filter_map(|l| match l.what {
            Observation::Link(t) => Some((l.line, t)),
            _ => None,
        })
        .collect();
    let expected = [(2, "a.md"), (3, "b.md"), (6, "c.md")];
    assert_eq!(located, expected.map(|(n, t)| (n, t.to_string())));
}

#[test]
fn a_badge_records_its_page_and_its_image() {
    assert_eq!(
        links("[![b](badge.svg)](page.md)"),
        ["page.md", "badge.svg"]
    );
}

#[test]
fn a_link_target_followed_by_spaces_is_recorded() {
    assert_eq!(links("[t](notes/a.md )"), vec!["notes/a.md".to_string()]);
}

#[test]
fn an_escaped_backtick_or_another_run_does_not_hide_a_wrapped_span_after_it() {
    for first in [
        "an escaped \\` then `path@a@",
        "a `` x ` y `` then `path@a@",
        "a lone `` then `path@a@",
    ] {
        let text = format!("{first}\nb.md` here\n");
        assert_eq!(wrapped(&text), vec!["path@a@b.md".to_string()], "{first}");
    }
}

#[test]
fn a_span_left_open_before_a_blank_line_does_not_shift_the_next_paragraph() {
    // Read as one span across the blank line, the second paragraph's first backtick would close it,
    // and its second would open a false one before the reference.
    let text = "one `x\n\nb` then `path@a@\nc.md` y\n";
    assert_eq!(wrapped(text), Vec::<String>::new());
}

#[test]
fn a_definition_shaped_line_inside_a_code_span_is_no_link() {
    assert_eq!(links("see `a\n[m]: notes/a.md` b\n"), Vec::<String>::new());
}

fn words(text: &str) -> Vec<(u32, String)> {
    scan(&crate::source::md::parse(text))
        .into_iter()
        .filter_map(|l| match l.what {
            Observation::PlainWord(w) => Some((l.line, w)),
            _ => None,
        })
        .collect()
}

/// The reference-shaped tokens a text yields, with their lines and whether each is beside a
/// reference to an issue.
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

/// An id inside a file name, a path, a longer word or a placeholder is no mention of the entry.
#[test]
fn a_plain_word_is_a_bounded_id_of_two_segments_outside_code() {
    let text = "The need-test applies. See need-test.md, docs/need-test, `in-code`, \
                    design@a-b@need-test, #need-test, one, A-need-test, need-test-x and \
                    {{slug:need-test}} or (pre-merge), x2-y.\n";
    assert_eq!(
        words(text),
        vec![
            (1, "need-test".to_string()),
            // A longer word is a word of its own.
            (1, "need-test-x".to_string()),
            (1, "pre-merge".to_string()),
            (1, "x2-y".to_string()),
        ]
    );
    // The parser marks no code span in a fence, so the line's own pairs of backticks count.
    assert_eq!(
        words("```\nrun need-test and `in-code`\n```\n"),
        vec![(2, "need-test".to_string())]
    );
}

/// A mark that nobody closes, as after a length in inches, must not silence the rest of the file,
/// per `design@check@quotation-read-by-no-id-lint`.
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
    // A mark inside a code span opens nothing.
    assert_eq!(
        words("“need-test” then `\"` and need-test.\n> need-test quoted\n"),
        vec![(1, "need-test".to_string())]
    );
    assert_eq!(
        words("An \"open quote\n## A heading\nneed-test here.\n"),
        vec![(3, "need-test".to_string())]
    );
    // The other two lints on ids skip a quotation too.
    assert_eq!(bare("\"`need-test`\" and `need-test`\n"), vec!["need-test"]);
    assert_eq!(tokens("\"design@a-b@c-d\"\n"), vec![]);
}

/// A token inside a URL or beside a backtick is no reference, and the punctuation after one is no
/// part of it. The issue that allows a plain pointer may stand anywhere in its paragraph, so also
/// after the token.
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

/// A renderer starts another block at each of these, so a quotation left open ends there too.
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
    // In a fence, `>` is a prompt or an operator.
    assert_eq!(
        words("```\n> need-test\n```\n"),
        vec![(2, "need-test".to_string())]
    );
}

/// A line break must not bring back a finding that the quotation silences.
#[test]
fn a_wrapped_bare_id_inside_a_quotation_is_silent() {
    assert_eq!(
        bare("The owner said \"keep `need-\ntest` as it is\".\n"),
        Vec::<String>::new()
    );
    assert_eq!(bare("Keep `need-\ntest` as it is.\n"), vec!["need-test"]);
}

/// The `]` and the apostrophe have characters after them, so trimming the end of the token is not
/// enough.
#[test]
fn a_reference_as_a_link_s_text_is_recorded() {
    assert_eq!(
        tokens("See [design@a-b@c-d](https://h.test/x) here.\n\nSee [design@a-b@e-f][r].\n"),
        vec![
            (1, "design@a-b@c-d".to_string(), false),
            (3, "design@a-b@e-f".to_string(), false),
        ]
    );
    assert_eq!(
        tokens("design@a-b@c-d's argument, and design@a-b@e-f’s.\n"),
        vec![
            (1, "design@a-b@c-d".to_string(), false),
            (1, "design@a-b@e-f".to_string(), false),
        ]
    );
}

/// An id inside an HTML comment or a URL is no mention of the entry. The stray backtick must not
/// pair with the closing one of the span before it.
#[test]
fn hidden_text_and_a_stray_backtick_hold_no_id() {
    assert_eq!(
        words("Hidden <!-- need-test --> and https://h.test/?q=need-test here.\n"),
        Vec::<(u32, String)>::new()
    );
    assert_eq!(bare("A `a b`need-test` thing.\n"), Vec::<String>::new());
}

/// The name defines the agent. The other values of the metadata are read.
#[test]
fn a_frontmatter_name_is_no_plain_word() {
    assert_eq!(
        words("---\nname: an-agent\ndescription: runs a-skill\n---\n# An agent\n"),
        vec![(3, "a-skill".to_string())]
    );
}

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
