use super::*;

// --- citations in a goals home, per `design@check@goals-home-cites-only-goals-and-root-homes` ----------

/// The goals and the design head every reference below names, so each resolves, and the
/// only findings left are the goals-home citation findings under test.
fn defined() -> Vec<(&'static str, String)> {
    vec![
        (
            "docs/goals.md",
            "# Goals\n\n## The root goal `##root-goal`\n\nIt.\n\n\
                 ## The other goal `##other-goal`\n\nIt.\n"
                .to_string(),
        ),
        ("docs/design.md", format!("# Design\n\n{}\nIt.\n", head())),
    ]
}

/// The goals-home citation findings over `docs` added to [`defined`], a document given at a
/// path [`defined`] uses replacing it.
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

/// A goal, and a register's home of the root in either spelling, pass in the goals home.
/// Mutations checked: the goal arm of `admitted_in_goals_home` dropped, `kind == GOAL_REGISTER
/// ||` removed, which refuses the goal; and the register arm's anchor test dropped,
/// `anchor == owner.name` replaced by `true`, which the next test catches.
#[test]
fn the_goals_home_cites_a_goal_or_a_register_s_home_of_the_root() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `goal@other-goal`, its \
             decisions are in `register@a-project@design`, and it sits in `register@goal`.\n\n\
             ## The other goal `##other-goal`\n\nIt.\n",
    )]);
    assert!(found.is_empty(), "{found:#?}");
}

/// A register's home of another Component, and every other kind, is refused in the goals
/// home. Mutations checked: the kind test of `admitted_in_goals_home` made `true`, caught on
/// the design and path spans; and `anchor == owner.name` made `true`, caught on the
/// Component's register.
#[test]
fn the_goals_home_refuses_another_component_s_register_and_every_other_kind() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `register@a-part@design`, \
             `design@a-project@a-decision` and `path@a-project@docs/design.md`.\n\n\
             ## The other goal `##other-goal`\n\nIt.\n",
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

/// The same references outside the goals home raise no such finding. Mutation checked:
/// `goals_home_owner` answering the owning anchor for every file, its last line replaced by
/// `Some(owner)`, caught.
#[test]
fn a_reference_outside_a_goals_home_is_not_judged_by_its_direction() {
    let found = goals_home_findings(vec![(
        "docs/design.md",
        "# Design\n\n### The decision `##a-decision`\n\nIt serves `goal@root-goal` \
             beside `register@a-part@design`.\n",
    )]);
    assert!(found.is_empty(), "{found:#?}");
}

/// C4 of the spec: the finding names the span and the repair, and its repair never says to
/// write the span without its backticks. Mutation checked: the last clause of
/// `GOALS_HOME_REPAIR`, "Never keep the span with its backticks removed", cut to "Keep the
/// span", caught.
#[test]
fn the_goals_home_finding_names_the_repair_and_never_the_bare_span() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on \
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

/// A goals home in the directory shape is judged like a file home, its `README.md` head
/// included. Mutation checked: the directory arm dropped from `goals_home_owner`,
/// `rel == home.file || rel.starts_with(&home.dir)` replaced by `rel == home.file`, caught.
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
            "# One\n\n## The root goal `##root-goal`\n\nIt leans on \
                 `register@a-part@design`.\n\n## The other goal `##other-goal`\n\nIt.\n",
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

/// C7 of the spec: an id lint's finding in a goals home names the citation check's repair,
/// and never the reference form that check refuses there. Mutation checked: the goals-home
/// arm of `id_lint`, `if admitted.is_empty() && defined {` replaced by `if false {`, caught,
/// the bare id then raising no finding at all.
#[test]
fn an_id_lint_in_a_goals_home_names_the_goals_home_repair() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `a-decision`.\n".to_string(),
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

/// C2 of the spec, its harness half: a skill, an agent or a section of the primer cited in a
/// goals home is refused. Mutation checked: the harness arm of `judge_part` made to skip,
/// `if let Some(home_owner) = goals_of {` replaced by
/// `if let Some(home_owner) = goals_of.filter(|_| false) {`, caught.
#[test]
fn a_goals_home_refuses_a_harness_reference() {
    let found = goals_home_findings(vec![(
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `skill@a-skill`.\n",
    )]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`skill@a-skill`"), "{found:#?}");
}

/// An id two entries define, one a goal the goals home may cite and one an entry it may not,
/// is offered in the admitted form alone. Mutation checked: `id_lint` offering every form,
/// `id_finding(rel, line, id, &render_forms(id, admitted), how)` replaced by
/// `id_finding(rel, line, id, &render_forms(id, defined_pairs(id, tables, rel)), how)`, caught.
#[test]
fn an_id_both_admitted_and_refused_is_offered_in_its_admitted_form() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md" && *p != "docs/design.md")
        .collect();
    all.push((
        "docs/design.md",
        "# Design\n\n### The shared decision `##shared-id`\n\nIt.\n".to_string(),
    ));
    all.push((
        "docs/goals.md",
        "# Goals\n\n## The root goal `##shared-id`\n\nIt.\n\n## Another `##other-goal`\n\n\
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

/// In a goals home, every finding of the reference check that would name a reference form
/// names the citation check's repair instead: an unanchored path, a
/// reference written without backticks, an anchor in the kind position, a markdown link from
/// a file that is no navigation home, a malformed span, a register whose home is a plan's
/// own documents, and the resolution finding of a refused reference, an undefined entry, an
/// unknown skill, a plan's item cited from outside it and a skill that resolves once its line
/// suffix is dropped; and a `path` reference gets the citation finding alone. That no finding
/// names a form refused there is a claim that a text holds nothing of a kind, per
/// `design@check@goals-home-cites-only-goals-and-root-homes`, so each repair is compared
/// whole, as `design@knowledge-architect@cause-text-by-fragment-unless-absence` says of such a claim. Mutations checked,
/// each caught: the goals-home arm of each made
/// false, the unanchored path's `if goals_of.is_some() {`, the unquoted reference's
/// `let repair = if refused {`, the anchor in
/// the kind position's `Some(_) => GOALS_HOME_REPAIR.to_string(),` given the old repair, the
/// non-navigation link's `if in_goals_home {`, the malformed span's
/// `if goals_of.is_some() && !names_a_goal_form(span, anchors) {`, `names_a_goal_form`
/// reading the last segment, `rest.split_once('@').is_some_and(|(_, id)| root_register(id))`
/// replaced by `rest.rsplit('@').next().is_some_and(root_register)`, `reported_in`'s test
/// `if !in_goals_home || (...)` made `if true`, its `!refused_here &&` dropped, and
/// the skip of a `path` reference's resolution, `if goals_of.is_some() && (kind.is_path() ||
/// kind.is_planned()) {`, and the harness arm's `in_home, in_home` given `in_home, false`,
/// which gives the suffixed skill the repair that drops its suffix.
#[test]
fn no_finding_in_a_goals_home_names_a_form_the_citation_check_refuses() {
    let found = {
        let mut all: Vec<(&str, String)> = defined()
            .into_iter()
            .filter(|(p, _)| *p != "docs/goals.md")
            .collect();
        all.push((
            "docs/goals.md",
            "# Goals\n\n## The root goal `##root-goal`\n\nA path: `docs/design.md`.\n\n\
                 Unquoted: design@a-project@a-decision in prose.\n\n\
                 Anchor first: `a-project@docs/design.md`.\n\n\
                 A path reference: `path@a-project@docs/goals.md`.\n\n\
                 A link: [the design](design.md).\n\n\
                 Malformed: `design@a-project`.\n\n\
                 Malformed, a goal's register last: `register@a-project@x@goal`.\n\n\
                 An item register: `register@a-project@thread`.\n\n\
                 Undefined: `design@a-project@no-such-decision`.\n\n\
                 A skill: `skill@no-such-skill`.\n\n\
                 An item: `thread@m-one@in-readme`.\n\n\
                 A suffixed skill: `skill@a-skill:3`.\n"
                .to_string(),
        ));
        all.push((
            "docs/plans/milestones/m-one/README.md",
            "# A milestone\n\n## Threads\n\n### In the README `##in-readme`\n".to_string(),
        ));
        all.push((".claude/skills/a-skill/SKILL.md", "# A\n".to_string()));
        let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let present = vec![
            "docs".to_string(),
            "docs/design.md".to_string(),
            "docs/goals.md".to_string(),
            "docs/plans/milestones/m-one/README.md".to_string(),
        ];
        let tree: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
        let anchors = Anchors::of(&root_and_part_manifest(), &tree);
        checked_under(borrowed, &present, &anchors).0
    };
    let in_home: Vec<&String> = found
        .iter()
        .filter(|f| f.starts_with("docs/goals.md"))
        .collect();
    // One finding per line, and two, the citation's and the resolution's, on each of the last
    // four lines.
    assert_eq!(in_home.len(), 16, "{in_home:#?}");
    // The unanchored path's finding in a goals home, a form of its own, told by the text its
    // variant renders from its bricks, the span it names.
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

/// In a goals home, a finding whose repair names no form refused there keeps it: an undefined
/// goal, a register name the project does not know, and a malformed goal or goals home
/// reference, each repaired with the form that names no anchor. Mutations checked, each
/// caught: the first arm of `names_an_admitted_form` answering `false`, which gives the undefined
/// goal and the unknown register the goals home's repair; and `names_a_goal_form` answering `false`, which
/// gives it to the two malformed spans.
#[test]
fn a_goals_home_finding_keeps_a_repair_the_citation_check_admits() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `goal@no-such-goal`, \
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
    assert!(action("goal@no-such-goal").contains("define it in the"));
    assert!(action("register@a-project@no-such-register").contains("name one of"));
    assert!(action("goal@a-project@root-goal").contains("with no anchor"));
    assert!(action("register@a-project@goal").contains("with no anchor"));
}

/// The claim: in a goals home, a malformed `principle` span, whose own repair is
/// `principle@<id>`, a form the goals home refuses, gets the goals home's repair; a malformed
/// span of the principles home, whose repair is `register@principle`, a register's home of
/// the root, keeps its own. Mutations checked, each caught: in `names_a_goal_form`,
/// `head == GOAL_REGISTER` made `root_register(head)`, which keeps the principle span's repair;
/// and `.is_some_and(|(_, id)| root_register(id)))` made
/// `.is_some_and(|(_, id)| id == GOAL_REGISTER))`, which gives the home's span the goals home's
/// repair.
#[test]
fn a_malformed_principle_span_in_a_goals_home_gets_the_goals_home_s_repair() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt follows `principle@a-project@a-rule`, \
             in `register@a-project@principle`.\n"
            .to_string(),
    ));
    let borrowed: Vec<(&str, &str)> = all.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (found, _) = checked_docs(&root_and_part_manifest(), borrowed, &[]);
    let action = |span: &str| {
        found
            .iter()
            .find(|f| {
                f.starts_with("docs/goals.md") && f.contains(&format!("`{span}` is malformed"))
            })
            .unwrap_or_else(|| panic!("{span}: {found:#?}"))
            .to_string()
    };
    assert!(
        action("principle@a-project@a-rule").ends_with(GOALS_HOME_REPAIR),
        "{found:#?}"
    );
    assert!(
        action("register@a-project@principle")
            .contains("write `register@<register>` with no anchor"),
        "{found:#?}"
    );
}

/// The claim: a `rejected` entry that a principle alone cites is no orphan, as one a design
/// entry cites is not, and one cited from neither is reported with the finding that names
/// both. Mutation checked: in `orphans`, `&Kind::new(PRINCIPLE_REGISTER),` made
/// `&Kind::new("design"),`, which reports the entry the principle cites; caught.
#[test]
fn a_rejected_entry_a_principle_cites_is_no_orphan() {
    let (found, _) = checked_docs(
        &manifest(),
        vec![
            (
                "docs/rejected.md",
                "# Rejected\n\n### A design not kept `##not-kept`\n\n`live`. The reason.\n\n\
                     ### Another not kept `##also-not-kept`\n\n`live`. The reason.\n",
            ),
            (
                "docs/principles.md",
                "# Principles\n\n### A rule `##a-rule`\n\nIt did not keep \
                     `rejected@a-project@not-kept`.\n\n**Applies to:**\n\n- `*`\n",
            ),
        ],
        &[],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with(
            "docs/rejected.md:7  the `rejected` entry `also-not-kept` of `a-project` is cited by \
                 no design entry, no principle and no assumption"
        ),
        "{found:#?}"
    );
}

/// The claim: in a goals home, a suffixed reference the citation check admits keeps the
/// resolver's repair, as it does anywhere else: where the form without the suffix resolves,
/// the repair drops the suffix; where that form is an undefined goal or an unknown register,
/// the repair is that cause's with the suffix's removal added. A suffixed reference whose
/// form without the suffix meets a cause the goals home refuses, a plan's item register,
/// keeps the goals home's repair. Mutations checked, each caught: the `Located` arm of
/// `names_an_admitted_form` dropped, which gives the goal and the register's home the goals
/// home's repair; and its `Suffixed` arm answering `false`, which gives it to the undefined
/// goal and the unknown register.
#[test]
fn a_suffixed_reference_the_goals_home_admits_is_told_to_drop_its_suffix() {
    let mut all: Vec<(&str, String)> = defined()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    all.push((
        "docs/goals.md",
        "# Goals\n\n## The root goal `##root-goal`\n\nIt leans on `goal@root-goal:12`, \
             `register@a-project@design#x`, `goal@no-such-goal:3`, \
             `register@a-project@no-such-register:2` and `register@a-project@thread:4`.\n"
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
    assert_eq!(action("register@a-project@thread:4"), GOALS_HOME_REPAIR);
}

/// The claim: a planned path in a goals home gets the citation finding alone, as a `path`
/// reference does, and is not resolved, which would add a finding whose repair names a form
/// the goals home refuses. Mutation checked: in `judge_part`, `|| kind.is_planned()` dropped
/// from the goals-home skip.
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

/// The claim: a goal may cite the root's assumptions home, as it cites any register's home of the
/// root, and may not cite an individual assumption, an entry of a register other than `goal`.
#[test]
fn the_goals_home_cites_the_assumptions_home_and_no_assumption() {
    let found = goals_home_findings(vec![
        (
            "docs/goals.md",
            "# Goals\n\n## The root goal `##root-goal`\n\nIt rests on what \
                 `register@assumption` records, not on `assumption@a-premise`.\n\n\
                 ## The other goal `##other-goal`\n\nIt.\n",
        ),
        (
            "docs/assumptions.md",
            "# Assumptions\n\n### A premise `##a-premise`\n\nIt.\n\n**Applies to:**\n\n- `*`\n",
        ),
    ]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("`assumption@a-premise`"), "{found:#?}");
}
