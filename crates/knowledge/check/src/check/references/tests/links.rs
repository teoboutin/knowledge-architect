use super::*;

#[test]
fn an_absolute_link_target_is_refused_rather_than_passed_over() {
    let m = manifest();
    let present = vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/notes/README.md";
    let (found, _) = checked_in(&m, at, "[x](/no/such/place.md)\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("is refused"), "{found:#?}");
}

#[test]
fn a_relative_link_is_legal_in_a_navigation_file_and_reported_elsewhere() {
    let m = manifest();
    let text = "[a](real/a.md)\n";
    let present = vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part/notes/real".to_string(),
        "parts/a-part/notes".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/notes/README.md";
    let (found, counts) = checked_in(&m, at, text, &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.links, 1);
    let index = "parts/a-part/notes/index.md";
    let (found, _) = checked_in(&m, index, text, &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let prose = "parts/a-part/notes/prose.md";
    let (found, _) = checked_in(&m, prose, text, &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("not a navigation home"), "{found:#?}");
}

#[test]
fn a_navigation_link_resolves_beside_its_file_and_a_dangling_one_is_reported() {
    let m = manifest();
    let present = vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part/notes/real".to_string(),
        "parts/a-part/notes".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/notes/README.md";
    let (found, _) = checked_in(&m, at, "[gone](real/gone.md)\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("does not exist"), "{found:#?}");
    let ok = "[a](real/a.md#top) [site](https://a.test/x) [up](#head)\n";
    let (found, counts) = checked_in(&m, at, ok, &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.links, 1, "only the relative link is this check's");
}

#[test]
fn an_angle_bracketed_a_titled_and_a_defined_target_resolve_like_a_plain_one() {
    // These are three more ways Markdown writes a target. The angle brackets are no part of the
    // path, and a title or a separate definition must not hide the link.
    let m = manifest();
    let present = vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part/notes/real".to_string(),
        "parts/a-part/notes".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/notes/README.md";
    let ok = "[a](<real/a.md>) [b](real/a.md \"T\") [c][d]\n\n[d]: real/a.md\n";
    let (found, counts) = checked_in(&m, at, ok, &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.links, 3);
    let gone = "[a](<real/gone.md>) [b](real/gone.md \"T\") [c][d]\n\n[d]: real/gone.md\n";
    let (found, _) = checked_in(&m, at, gone, &present);
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(
        found.iter().all(|f| f.contains("does not exist")),
        "{found:#?}"
    );
}

/// A visitor of a component's README.md has to be able to click through to a sibling or to the
/// project's introduction. The root is in no listing, so a link to it could be reported as missing.
#[test]
fn a_navigation_link_climbs_as_far_as_the_root() {
    let m = manifest();
    let present = vec![
        "README.md".to_string(),
        "parts/a-part/notes".to_string(),
        "parts/a-part/notes/a.md".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/real/README.md";
    let ok = "[a](../notes/a.md#top) [b](../../../README.md) [c](../) [d](../../../)\n";
    let (found, counts) = checked_in(&m, at, ok, &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.links, 4);
    let bad = "[a](../nope.md)\n\n[b](../notes)\n\n[c](../../..)\n\n[d](../../../../x.md)\n";
    let (found, _) = checked_in(&m, at, bad, &present);
    let says = [
        "`../nope.md` does not exist, at `parts/a-part/nope.md`",
        "`../notes` claims a file and names a directory",
        "`../../..` claims a file and names a directory",
        "the link `../../../../x.md` is refused: it climbs above the root of the project",
    ];
    assert_eq!(found.len(), says.len(), "{found:#?}");
    for (found, says) in found.iter().zip(says) {
        assert!(found.contains(says), "{found}");
    }
}

/// The repair keeps the fragment. A target that ends in `/`, `.` or `..` names a directory, so the
/// new link gets a slash. Without it the next run would report a directory claimed as a file.
///
/// `./` in `notes/README.md` is the file's own directory, and an empty link would be no repair. If
/// the climb above the root had no effect there, the repair would offer `x.md`, which is another
/// file. In the goals a link to a design is refused in every spelling, and so is a `path` citation.
#[test]
fn a_refused_link_is_repaired_as_where_its_target_lands() {
    let m = manifest();
    let present = vec![
        "notes".to_string(),
        "notes/a.md".to_string(),
        "notes/sub".to_string(),
        "docs".to_string(),
        "docs/design.md".to_string(),
    ];
    let relative =
        |link: &str| format!("link as `{link}`, the same target written relative to this file");
    let cite = "cite it as `path@<anchor>@<path>` in \
                backticks, or as `path@elsewhere@<project>/<path>` if it belongs to another project";
    for (target, repair) in [
        ("/notes/a.md#top", relative("a.md#top")),
        ("/docs/design.md", relative("../docs/design.md")),
        ("/", relative("../")),
        ("./sub/", relative("sub/")),
        ("./sub/.", relative("sub/")),
        ("./sub/x/..#top", relative("sub/#top")),
        ("./", cite.to_string()),
        ("../../x.md", cite.to_string()),
    ] {
        let text = format!("[a]({target})\n");
        let (found, _) = checked_in(&m, "notes/README.md", &text, &present);
        assert_eq!(found.len(), 1, "{target}: {found:#?}");
        assert!(
            found[0].contains(&format!("the link `{target}` is refused"))
                && found[0].ends_with(&format!("→ {repair}")),
            "{found:#?}"
        );
    }
    for target in ["../design.md", "/docs/design.md"] {
        let goals = format!("# Goals\n\n[d]({target})\n");
        let (found, _) = checked_docs(
            &m,
            vec![
                ("docs/goals.md", ""),
                ("docs/goals/README.md", &goals),
                ("docs/design.md", "# Design\n"),
            ],
            &present,
        );
        let refused: Vec<&String> = found.iter().filter(|f| f.contains("is refused")).collect();
        assert_eq!(refused.len(), 1, "{found:#?}");
        assert!(refused[0].ends_with(GOALS_HOME_REPAIR), "{refused:#?}");
    }
}

/// The files of a working document move together, so a link that leaves it would break. Another
/// working document has a citation of its own.
#[test]
fn a_link_that_leaves_a_working_document_is_repaired_with_a_citation() {
    let m = manifest();
    let present = tree();
    for (target, repair) in [
        ("../b-plan/README.md", "cite it as `work@b-plan`"),
        (
            "../../../notes/real/a.md",
            "cite it as `path@<anchor>@<path>`",
        ),
        ("../a-plan/notes.md", "link as `notes.md`"),
    ] {
        let text = format!("[a]({target})\n");
        let (found, _) = checked_in(&m, "docs/work/a-plan/README.md", &text, &present);
        let refused: Vec<&String> = found.iter().filter(|f| f.contains("is refused")).collect();
        assert_eq!(refused.len(), 1, "{target}: {found:#?}");
        assert!(
            refused[0].contains("it leaves the working document it is written in")
                && refused[0].contains(repair),
            "{refused:#?}"
        );
    }
}

/// The finding shows the link as written, so that its author can search for it.
#[test]
fn a_link_s_finding_shows_the_link_with_its_fragment() {
    let m = manifest();
    let (found, _) = checked_in(
        &m,
        "parts/a-part/notes/prose.md",
        "[a](real/a.md#top)\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`real/a.md#top` is linked from"),
        "{found:#?}"
    );
    let at = "parts/a-part/notes/README.md";
    let (found, _) = checked_in(&m, at, "[gone](real/gone.md#top)\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`real/gone.md#top` does not exist"),
        "{found:#?}"
    );
}
