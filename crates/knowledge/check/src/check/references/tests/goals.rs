use super::*;

// Citations in the goals home, per `design@check@goals-home-cites-only-goals-and-root-homes`.

/// The goals and the subject that the references below name, so that the citations resolve.
fn defined() -> Vec<(&'static str, String)> {
    vec![
        (
            "docs/goals.md",
            "# Goals\n\n### The root goal `##root-goal`\n\nIt.\n\n\
                 ### The other goal `##other-goal`\n\nIt.\n"
                .to_string(),
        ),
        ("docs/design/decisions.md", head().to_string()),
    ]
}

/// The findings about citations in the goals home, over `docs` and [`defined`]. A document at a
/// path that `defined` uses replaces it.
fn goals_home_findings(docs: Vec<(&str, &str)>) -> Vec<String> {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| docs.iter().all(|(q, _)| q != p))
        .collect();
    all.extend(docs.into_iter().map(|(p, t)| (p, t.to_string())));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    found
        .into_iter()
        .filter(|f| f.contains("is cited in the goals home"))
        .collect()
}

/// The root's registers may be cited in either spelling, with the root's name or without.
#[test]
fn the_goals_home_cites_a_goal_or_a_register_s_home_of_the_root() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `goal@other-goal`, its \
             decisions are in `register@a-project@design`, and it sits in `register@goal`.\n\n\
             ### The other goal `##other-goal`\n\nIt.\n",
    )]);
    assert!(found.is_empty(), "{found:#?}");
}

/// A register of another component is refused, although one of the root is admitted.
#[test]
fn the_goals_home_refuses_another_component_s_register_and_every_other_kind() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `register@a-part@design`, \
             `design@a-project@a-decision` and `path@a-project@docs/design.md`.\n\n\
             ### The other goal `##other-goal`\n\nIt.\n",
    )]);
    for span in [
        "`register@a-part@design`",
        "`design@a-project@a-decision`",
        "`path@a-project@docs/design.md`",
    ] {
        assert!(
            found.iter().any(|f| f.contains(span)),
            "{span} not refused: {found:#?}"
        );
    }
    assert_eq!(found.len(), 3, "{found:#?}");
}

/// A design has to be able to cite the goal it serves.
#[test]
fn a_reference_outside_a_goals_home_is_not_judged_by_its_direction() {
    let found = goals_home_findings(vec![(
        "docs/design/decisions.md",
        "# Design\n\n## The decision `subject:a-decision`\n\nIt serves `goal@root-goal` \
             beside `register@a-part@design`.\n",
    )]);
    assert!(found.is_empty(), "{found:#?}");
}

/// Removing the backticks would keep the dependency and hide it from the check, so the repair
/// forbids it.
#[test]
fn the_goals_home_finding_names_the_repair_and_never_the_bare_span() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on \
             `design@a-project@a-decision`.\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    let f = &found[0];
    assert!(f.contains("`design@a-project@a-decision`"), "{f}");
    assert!(
        f.contains("rewrite the sentence so it names no entry"),
        "{f}"
    );
    assert!(
        f.contains("Never keep the span with its backticks removed"),
        "{f}"
    );
}

/// The introduction of a split goals home belongs to the goals too, so its README.md is judged.
#[test]
fn a_goals_home_in_the_directory_shape_is_judged_with_its_head() {
    let found = goals_home_findings(vec![
        ("docs/goals.md", ""),
        (
            "docs/goals/README.md",
            "# Goals\n\nThe lifecycle is `design@a-project@a-decision`.\n",
        ),
        (
            "docs/goals/one.md",
            "# One\n\n### The root goal `##root-goal`\n\nIt leans on \
                 `register@a-part@design`.\n\n### The other goal `##other-goal`\n\nIt.\n",
        ),
    ]);
    assert!(
        found.iter().any(|f| f.contains("docs/goals/README.md")),
        "{found:#?}"
    );
    assert!(
        found.iter().any(|f| f.contains("docs/goals/one.md")),
        "{found:#?}"
    );
}

/// Offering the `design` form for the bare id would lead the author to the next refusal.
#[test]
fn an_id_lint_in_a_goals_home_names_the_goals_home_repair() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `a-decision`.\n".to_string(),
    ));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    let lint: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("`a-decision`"))
        .collect();
    assert_eq!(lint.len(), 1, "{found:#?}");
    assert!(lint[0].contains("cannot cite"), "{lint:#?}");
    assert!(
        lint[0].contains("rewrite the sentence so it names no entry"),
        "{lint:#?}"
    );
    assert!(!lint[0].contains("write `design@"), "{lint:#?}");
}

/// The harness kinds take a branch of their own in `judge_part`, which has to refuse them as well.
#[test]
fn a_goals_home_refuses_a_harness_reference() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `skill@a-skill`.\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`skill@a-skill`"), "{found:#?}");
}

/// Offering both forms would include the one that the goals home refuses.
#[test]
fn an_id_both_admitted_and_refused_is_offered_in_its_admitted_form() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md" && *p != "docs/design/decisions.md")
        .collect();
    all.push((
        "docs/design/decisions.md",
        "# Design\n\n## The shared decision `subject:shared-id`\n\nIt.\n".to_string(),
    ));
    all.push((
        "docs/goals.md",
        "# Goals\n\n### The root goal `##shared-id`\n\nIt.\n\n### Another `##other-goal`\n\n\
             It leans on `shared-id`.\n"
            .to_string(),
    ));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    let lint: Vec<&String> = found.iter().filter(|f| f.contains("`shared-id`")).collect();
    assert_eq!(lint.len(), 1, "{found:#?}");
    assert!(lint[0].contains("`goal@shared-id`"), "{lint:#?}");
    assert!(!lint[0].contains("design@a-project@shared-id"), "{lint:#?}");
}

/// Elsewhere, most of these lines would get a repair that offers a form refused here. The whole
/// repair is compared, since an absence cannot be told from a fragment, per
/// `design@knowledge-architect@cause-text-by-fragment-unless-absence`.
///
/// Three lines expose a particular mistake:
/// - The `register` citation with four segments ends in `goal`. Judged by its last segment, it
///   would be taken for one that the goals home admits.
/// - The `path` citation gets the citation finding alone. Resolving it as well would add a second
///   finding.
/// - The skill with a suffix resolves without it, and must not be told to drop it.
#[test]
fn no_finding_in_a_goals_home_names_a_form_the_citation_check_refuses() {
    let found = {
        let mut all: Vec<(&str, String)> = defined()
            .into_iter()
            .filter(|(p, _)| *p != "docs/goals.md")
            .collect();
        all.push((
            "docs/goals.md",
            "# Goals\n\n### The root goal `##root-goal`\n\nA path: `docs/design.md`.\n\n\
                 Unquoted: design@a-project@a-decision in prose.\n\n\
                 Anchor first: `a-project@docs/design.md`.\n\n\
                 A path reference: `path@a-project@docs/goals.md`.\n\n\
                 A link: [the design](design.md).\n\n\
                 Malformed: `design@a-project`.\n\n\
                 Malformed, a goal's register last: `register@a-project@x@goal`.\n\n\
                 Undefined: `design@a-project@no-such-decision`.\n\n\
                 A skill: `skill@no-such-skill`.\n\n\
                 A heading: `work@a-plan@in-readme`.\n\n\
                 A suffixed skill: `skill@a-skill:3`.\n"
                .to_string(),
        ));
        all.push((
            "docs/work/a-plan/README.md",
            "# A plan\n\n### In the README `##in-readme`\n".to_string(),
        ));
        all.push((".claude/skills/a-skill/SKILL.md", "# A\n".to_string()));
        let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let present = vec![
            "docs".to_string(),
            "docs/design.md".to_string(),
            "docs/goals.md".to_string(),
            "docs/work/a-plan/README.md".to_string(),
        ];
        let tree: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
        let anchors = Anchors::of(&root_and_part_manifest(), &tree);
        checked_under(borrowed, &present, &anchors).0
    };
    let in_home: Vec<&String> = found
        .iter()
        .filter(|f| f.starts_with("docs/goals.md"))
        .collect();
    // One finding for each line, and one more about the target on each of the last four.
    assert_eq!(in_home.len(), 15, "{in_home:#?}");
    assert!(
        in_home
            .iter()
            .any(|f| f.contains("`docs/design.md` is shaped like a path and names no anchor")),
        "{in_home:#?}"
    );
    for f in &in_home {
        assert!(f.ends_with(GOALS_HOME_REPAIR), "{f}");
        assert!(
            f.contains("rewrite the sentence so it names no entry"),
            "{f}"
        );
        assert!(!f.contains("write `path@"), "{f}");
        assert!(!f.contains("write `design@"), "{f}");
        assert!(!f.contains("write `register@"), "{f}");
        assert!(!f.contains("prefix the kind"), "{f}");
        assert!(!f.contains("write it in backticks"), "{f}");
    }
}

/// These four findings already ask for a form that the goals home admits. The general repair would
/// hide what is wrong with the citation.
#[test]
fn a_goals_home_finding_keeps_a_repair_the_citation_check_admits() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `goal@no-such-goal`, \
             `register@a-project@no-such-register`, `goal@a-project@root-goal` and \
             `register@a-project@goal`.\n"
            .to_string(),
    ));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    let in_home: Vec<&String> = found
        .iter()
        .filter(|f| f.starts_with("docs/goals.md"))
        .collect();
    assert_eq!(in_home.len(), 4, "{in_home:#?}");
    for f in &in_home {
        assert!(!f.ends_with(GOALS_HOME_REPAIR), "{f}");
    }
    let action = |span: &str| {
        in_home
            .iter()
            .find(|f| f.contains(&format!("`{span}`")))
            .unwrap_or_else(|| panic!("{span}: {in_home:#?}"))
            .to_string()
    };
    let undefined = action("goal@no-such-goal");
    assert!(undefined.contains("define it in the"), "{undefined}");
    assert!(
        undefined.contains("if the entry was removed"),
        "{undefined}"
    );
    assert!(action("register@a-project@no-such-register").contains("name one of"));
    assert!(action("goal@a-project@root-goal").contains("with no anchor"));
    assert!(action("register@a-project@goal").contains("with no anchor"));
}

/// The repair for this span would be `principle@<id>`. It names no anchor, like a goal, and the
/// goals home refuses it all the same.
#[test]
fn a_malformed_principle_span_in_a_goals_home_gets_the_goals_home_s_repair() {
    let goals = "# Goals\n\n### The root goal `##root-goal`\n\n\
                 It follows `principle@a-project@a-rule`.\n";
    let (found, _) = checked_docs(
        &root_and_part_manifest(),
        vec![("docs/goals.md", goals)],
        &[],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("is malformed"), "{found:#?}");
    assert!(found[0].ends_with(GOALS_HOME_REPAIR), "{found:#?}");
}

/// The general repair would hide that only the suffix is wrong, or that the goal or the register
/// does not exist.
#[test]
fn a_suffixed_reference_the_goals_home_admits_is_told_to_drop_its_suffix() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n### The root goal `##root-goal`\n\nIt leans on `goal@root-goal:12`, \
             `register@a-project@design#x`, `goal@no-such-goal:3` \
             and `register@a-project@no-such-register:2`.\n"
            .to_string(),
    ));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    let action = |span: &str| {
        found
            .iter()
            .filter(|f| f.starts_with("docs/goals.md"))
            .find(|f| f.contains(&format!("`{span}`")))
            .and_then(|f| f.split_once("\n    → ").map(|(_, a)| a.to_string()))
            .unwrap_or_else(|| panic!("{span}: {found:#?}"))
    };
    assert!(
        action("goal@root-goal:12")
            .starts_with("drop the line number or the fragment, as `goal@root-goal`"),
        "{found:#?}"
    );
    assert!(
        action("register@a-project@design#x")
            .starts_with("drop the line number or the fragment, as `register@a-project@design`"),
        "{found:#?}"
    );
    for (span, repair) in [
        ("goal@no-such-goal:3", "define it in the"),
        ("register@a-project@no-such-register:2", "name one of"),
    ] {
        let got = action(span);
        assert!(got.contains(repair), "{span}: {got}");
        assert!(got.contains("drop the line number"), "{span}: {got}");
        assert!(!got.ends_with(GOALS_HOME_REPAIR), "{span}: {got}");
    }
}

/// Resolving the path as well would add a repair that names a form refused here.
#[test]
fn a_planned_path_in_a_goals_home_gets_the_citation_finding_alone() {
    let mut docs = defined();
    docs[0]
        .1
        .push_str("\nIt plans `planned@a-project@code/new.rs`.\n");
    let borrowed: Vec<(&str, &str)> = docs.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("is cited in the goals home"),
        "{found:#?}"
    );
}

/// An assumption belongs to the whole project, as a goal does, and a goal still may not cite it.
#[test]
fn the_goals_home_cites_no_assumption() {
    let found = goals_home_findings(vec![
        (
            "docs/goals.md",
            "# Goals\n\n### The root goal `##root-goal`\n\nIt rests on `assumption@a-premise`.\n",
        ),
        (
            "docs/design/decisions.md",
            "# Decisions\n\n## The decision `subject:a-decision`\n\n\
             ### A premise `assumption:a-premise`\n\nIt holds.\n",
        ),
    ]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`assumption@a-premise`"), "{found:#?}");
}
