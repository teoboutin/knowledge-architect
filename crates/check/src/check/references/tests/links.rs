use super::*;

// --- links -----------------------------------------------------------------------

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
    // An angle-bracketed target was read with its brackets and reported as dangling
    // when the file existed; a titled one and a definition were read by nothing.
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

/// The claim: a refused link target is repaired as where it lands: under its file's
/// directory, the same target written plain, its fragment kept and its trailing slash kept or
/// added where its last segment is `.` or `..`, both of which name a directory; outside
/// it, a backticked `path` reference, since a link reaches nothing there; in a goals home, the
/// goals home's repair, since a `path` reference is refused there. Mutations checked, each
/// caught: `.filter(|t| !t.as_os_str().is_empty())` in `link` dropped, which offers an empty
/// link for `./`; the `None if in_goals_home` arm dropped; the `Some(plain)` arm's format
/// given the old text, "link with a plain path relative to this file"; its trailing slash and
/// its fragment each replaced by `""`; `followed` reading a leading `/` from the base,
/// `if path.starts_with('/') {` replaced by `if false {`; and the slash kept for a trailing
/// `/` alone, `names_a_directory` given `file_part.ends_with('/')`, which offers `sub` for
/// `./sub/.` and `sub/x/..`.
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

/// The claim: a refused link whose `..` climbs past the project's root names no target a link
/// can reach, so its repair is the backticked `path` reference, never a plain link built from
/// what follows the climb. Mutation: `followed`'s `if !at.pop() { return None; }` given
/// `at.pop();`, which climbs nowhere from the root and offers `notes/a.md`, caught.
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

/// The claim: a finding on a link shows the link as written, its fragment included, in each
/// arm that reports one: a link outside a navigation home, a dangling link and a link into a
/// harvested slice from outside its milestone. Mutations checked: in `link`, the span of each
/// of the three findings made `file_part` in place of `target`.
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
    let tree: Vec<PathBuf> = [
        "docs/plans/README.md",
        "docs/plans/milestones/README.md",
        "docs/plans/milestones/m-one/README.md",
        "docs/plans/milestones/m-one/harvested/a-slice/README.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let anchors = Anchors::of(&m, &tree);
    let present: Vec<String> = tree.iter().map(|p| p.display().to_string()).collect();
    let docs = vec![(
        "docs/plans/milestones/README.md",
        "# Milestones\n\n[A landed slice](m-one/harvested/a-slice/README.md#top).\n",
    )];
    let (found, _) = checked_under(docs, &present, &anchors);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`m-one/harvested/a-slice/README.md#top` cites the harvested slice"),
        "{found:#?}"
    );
}
