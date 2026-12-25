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

#[test]
fn a_navigation_link_with_an_upward_segment_is_refused() {
    let m = manifest();
    let present = vec![
        "parts/a-part/notes/real/a.md".to_string(),
        "parts/a-part".to_string(),
    ];
    let at = "parts/a-part/notes/real/README.md";
    let (found, _) = checked_in(&m, at, "[a](../real/a.md)\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("is refused"), "{found:#?}");
}

/// A refused target below the file's directory can be written as a plain link, which keeps the
/// fragment. A target that ends in `/`, `.` or `..` names a directory, so the plain link gets a
/// slash. Without it the next run would report a directory claimed as a file.
///
/// A target elsewhere needs a `path` citation, except in the goals home, which refuses one. `./` is
/// the directory itself, and an empty link would be no repair.
#[test]
fn a_refused_link_is_repaired_as_where_its_target_lands() {
    let m = root_and_part_manifest();
    let present = vec![
        "notes".to_string(),
        "notes/a.md".to_string(),
        "notes/sub".to_string(),
        "docs".to_string(),
        "docs/design.md".to_string(),
    ];
    let (found, _) = checked_in(
        &m,
        "notes/README.md",
        "[a](sub/../a.md)\n\n[b](/notes/a.md#top)\n\n[c](./sub/)\n\n[d](../docs/design.md)\n\n\
             [e](./)\n\n[f](./sub/.)\n\n[g](sub/x/..#top)\n",
        &present,
    );
    let action = |target: &str| {
        found
            .iter()
            .find(|f| f.contains(&format!("the link `{target}` is refused")))
            .and_then(|f| f.split_once("\n    → ").map(|(_, a)| a.to_string()))
            .unwrap_or_else(|| panic!("{target}: {found:#?}"))
    };
    assert_eq!(
        action("sub/../a.md"),
        "link as `a.md`, the same target written relative to this file"
    );
    assert_eq!(
        action("/notes/a.md#top"),
        "link as `a.md#top`, the same target written relative to this file"
    );
    assert_eq!(
        action("./sub/"),
        "link as `sub/`, the same target written relative to this file"
    );
    assert_eq!(
        action("./sub/."),
        "link as `sub/`, the same target written relative to this file"
    );
    assert_eq!(
        action("sub/x/..#top"),
        "link as `sub/#top`, the same target written relative to this file"
    );
    for outside in ["../docs/design.md", "./"] {
        assert!(
            action(outside).contains("a backticked `path@<anchor>@<path>` reference"),
            "{outside}: {found:#?}"
        );
    }
    let (found, _) = checked_docs(
        &m,
        vec![
            ("docs/goals.md", ""),
            ("docs/goals/README.md", "# Goals\n\n[d](../design.md)\n"),
            ("docs/design.md", "# Design\n"),
        ],
        &present,
    );
    let refused: Vec<&String> = found.iter().filter(|f| f.contains("is refused")).collect();
    assert_eq!(refused.len(), 1, "{found:#?}");
    assert!(refused[0].ends_with(GOALS_HOME_REPAIR), "{refused:#?}");
}

/// If the `..` had no effect at the root, the repair would offer `notes/a.md`, which is another
/// file.
#[test]
fn a_refused_link_climbing_past_the_root_names_the_path_reference() {
    let present = vec!["notes".to_string(), "notes/a.md".to_string()];
    let (found, _) = checked_in(
        &root_and_part_manifest(),
        "README.md",
        "[a](../notes/a.md)\n",
        &present,
    );
    let refused: Vec<&String> = found.iter().filter(|f| f.contains("is refused")).collect();
    assert_eq!(refused.len(), 1, "{found:#?}");
    assert!(
        refused[0].ends_with(
            "→ a link reaches only a target under this file's directory: point to this one \
                 with a backticked `path@<anchor>@<path>` reference"
        ),
        "{found:#?}"
    );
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
