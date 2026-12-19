//! The tests of how a search selects, packs, renders and routes the scoped foundational kinds,
//! principles and assumptions.

use super::format::{actions, agents_line, parse_agents, verdicts, Listed};
use super::write::{notice, render};
use crate::graph::{self, Graph, GroupKind, Role};
use crate::selection::tests::{graph_over, selected};
use crate::selection::{restrict, uncertain_notices, ScopeReason, Selection, UNCERTAIN_PREFIX};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// Every fixture is inline: the checker reads no string literal of its own source, per
// `design@check@checker-source-literals-are-data`.

/// The shared introduction both directory homes hold in the identical-text case.
const SAME: &str = "# Home\n\nEach entry here is read beside its applicability.\n";

/// Under the manifest of `path@query@src/selection/tests.rs`, Components `outer`, `inner` and
/// `other`: a head citing a principle and an assumption both applicable to `other` alone, a
/// principle and an assumption sharing the slug `same`, an unreferenced assumption applicable to
/// `inner`, and two directory homes whose `README.md` texts are `principles` and `assumptions`.
fn record(principles: &str, assumptions: &str) -> Graph {
    graph_over(&[
        (
            "docs/design.md",
            "# Design\n\n## Chain\n\n### Head a `##head-a`\n\nIt follows `principle@of-other` \
             and rests on `assumption@slow-disk`.\n\n### Head b `##head-b`\n\nx\n"
                .to_string(),
        ),
        (
            "docs/goals.md",
            "# Goals\n\n### A goal `##a-goal`\n\nx\n".to_string(),
        ),
        ("docs/principles/README.md", principles.to_string()),
        (
            "docs/principles/rules.md",
            "# Rules\n\nThe rules file prose.\n\n\
             ### Of other `##of-other`\n\nx\n\n**Applies to:**\n\n- `other`\n\n\
             ### Same slug `##same`\n\nx\n\n**Applies to:**\n\n- `inner`\n"
                .to_string(),
        ),
        ("docs/assumptions/README.md", assumptions.to_string()),
        (
            "docs/assumptions/premises.md",
            "# Premises\n\nThe premises file prose.\n\n\
             ### Slow disk `##slow-disk`\n\nx\n\n**Applies to:**\n\n- `other`\n\n\
             ### Same slug `##same`\n\nx\n\n**Applies to:**\n\n- `inner`\n\n\
             ### Quiet `##quiet`\n\nNobody cites this premise.\n\n**Applies to:**\n\n- `inner`\n"
                .to_string(),
        ),
    ])
}

fn at(g: &Graph, reference: &str) -> usize {
    g.entries
        .iter()
        .position(|e| e.reference() == reference)
        .unwrap_or_else(|| panic!("no entry {reference}"))
}

fn graded(g: &Graph, s: &Selection) -> BTreeSet<String> {
    s.graded.keys().map(|&i| g.entries[i].reference()).collect()
}

/// The files of a search over `g` with `s`, packed under `bound`, as `--out` renders them.
fn rendered(
    g: &Graph,
    s: &Selection,
    bound: usize,
) -> (Graph, graph::Plan, Vec<(PathBuf, String)>) {
    let mut part = restrict(g, s);
    let plan = graph::plan(&mut part, bound);
    let agents: Vec<Vec<usize>> = plan.agents.iter().map(|a| a.groups.clone()).collect();
    let files = render(
        &part,
        &agents,
        &BTreeSet::new(),
        &BTreeSet::new(),
        &["whole-work"],
    );
    (part, plan, files)
}

fn file<'a>(files: &'a [(PathBuf, String)], path: &str) -> &'a str {
    &files
        .iter()
        .find(|(p, _)| p == Path::new(path))
        .unwrap_or_else(|| panic!("no {path}"))
        .1
}

/// The claim: the two kinds keep distinct roles, the same slug naming two entries, and an
/// applicable assumption no entry cites is selected by its applicability alone. Mutation checked
/// in `Role::of`: `ASSUMPTION_REGISTER => Role::Assumption,` removed, which makes every
/// assumption a unit entry; caught.
#[test]
fn principles_and_assumptions_keep_their_roles_and_applicability_selects_an_unreferenced_one() {
    let g = record(SAME, SAME);
    assert_eq!(g.entries[at(&g, "principle@same")].role, Role::Principle);
    assert_eq!(g.entries[at(&g, "assumption@same")].role, Role::Assumption);
    let s = selected(&g, &[], &[], &["inner"]);
    assert_eq!(
        s.graded[&at(&g, "assumption@quiet")].in_scope,
        Some(ScopeReason::Assumption)
    );
    assert_eq!(
        s.graded[&at(&g, "principle@same")].in_scope,
        Some(ScopeReason::Principle)
    );
    assert!(uncertain_notices(&g).is_empty());
}

/// The claim: a valid entry outside the touched Components is absent until it is explicitly
/// selected; a design seed citing it does not select it, and selecting it by seed, by pull-in and
/// through a citing seed at once yields one graded row and one line of `agents.txt`. Mutation
/// checked in `reach`: `.filter(|&n| !role(n).is_foundational()),` made
/// `.filter(|&n| role(n) != Role::Goal),`, which hops to the assumption; caught.
#[test]
fn an_out_of_scope_entry_is_absent_until_selected_and_then_assigned_once() {
    let g = record(SAME, SAME);
    let premise = "assumption@slow-disk";
    let rule = "principle@of-other";
    let through_citation = selected(&g, &["design@a-project@head-a"], &[], &["inner"]);
    let names = graded(&g, &through_citation);
    assert!(
        !names.contains(premise) && !names.contains(rule),
        "{names:?}"
    );

    let many = selected(
        &g,
        &["design@a-project@head-a", premise],
        &[premise, rule],
        &["inner"],
    );
    let names = graded(&g, &many);
    assert!(names.contains(premise) && names.contains(rule), "{names:?}");
    let (_, _, files) = rendered(&g, &many, 10_000);
    let list = file(&files, "agents.txt");
    for reference in [premise, rule] {
        assert_eq!(
            list.lines()
                .filter(|l| l.split(' ').nth(2) == Some(reference))
                .count(),
            1,
            "{list}"
        );
    }
    // An assumption seed is selected alone: no hop from it reaches the head citing it.
    let alone = selected(&g, &[premise], &[], &[]);
    assert!(!graded(&g, &alone).contains("design@a-project@head-a"));
}

/// The claim: a declaration the model cannot read is included whatever the touched Components,
/// with a notice naming the entry, its site and its problem; the earlier selection dropped it.
/// A component name off by one character and the retired label both count. Mutation checked in
/// `scope_reason`: `Some(Err(_)) => Some(ScopeReason::Uncertain),` made `Some(Err(_)) => None,`,
/// which drops both; caught.
#[test]
fn an_uncertain_declaration_is_included_with_a_notice_naming_entry_site_and_problem() {
    let g = graph_over(&[
        (
            "docs/principles.md",
            "# Principles\n\n### Typo `##typo`\n\nx\n\n**Applies to:**\n\n- `othr`\n\n\
             ### Old `##old`\n\nx\n\n**Constrains:**\n\n- `other`\n"
                .to_string(),
        ),
        (
            "docs/goals.md",
            "# Goals\n\n### A goal `##a-goal`\n\nx\n".to_string(),
        ),
    ]);
    let s = selected(&g, &[], &[], &["inner"]);
    for r in ["principle@typo", "principle@old"] {
        assert_eq!(
            s.graded[&at(&g, r)].in_scope,
            Some(ScopeReason::Uncertain),
            "{r}"
        );
    }
    let notices = uncertain_notices(&g);
    assert_eq!(notices.len(), 2, "{notices:?}");
    assert!(notices.iter().all(|n| n.starts_with(UNCERTAIN_PREFIX)));
    let of = |r: &str| {
        notices
            .iter()
            .find(|n| n.contains(&format!(" {r} at ")))
            .unwrap_or_else(|| panic!("no notice for {r}: {notices:?}"))
    };
    let typo = of("principle@typo");
    assert!(
        typo.contains("principle@typo at docs/principles.md:3")
            && typo.contains("`othr` names no Component"),
        "{typo}"
    );
    let old = of("principle@old");
    assert!(
        old.contains("principle@old at docs/principles.md:11") && old.contains("retired label"),
        "{old}"
    );
}

/// The claim: under a sufficient bound one reader grades both scoped kinds, each file under its
/// own heading with its prose, goals apart; under a smaller bound the files go to separate
/// readers, and the identity set graded is the same, each once. Mutation checked in `plan`:
/// `|k| matches!(k, GroupKind::Principles | GroupKind::Assumptions),` made
/// `|k| k == GroupKind::Principles,`, which leaves the assumptions to no reader; caught.
#[test]
fn both_scoped_kinds_share_one_family_of_readers_and_split_under_a_small_bound() {
    let g = record(SAME, SAME);
    let s = selected(&g, &[], &[], &["inner"]);
    let kinds = |part: &Graph, groups: &[usize]| -> BTreeSet<GroupKind> {
        groups.iter().map(|&i| part.groups[i].kind).collect()
    };
    let (part, plan, files) = rendered(&g, &s, 10_000);
    let shared: Vec<_> = plan
        .agents
        .iter()
        .filter(|a| kinds(&part, &a.groups).contains(&GroupKind::Assumptions))
        .collect();
    assert_eq!(shared.len(), 1);
    assert_eq!(
        kinds(&part, &shared[0].groups),
        [GroupKind::Principles, GroupKind::Assumptions].into()
    );
    let n = plan.agents.iter().position(|a| a == shared[0]).unwrap() + 1;
    let report = file(&files, &format!("agent-{n}/report.md"));
    assert!(report.contains("except for seeds and entries citing a seed"));
    assert!(report.contains("`constrains`, action `none` and `against: -`"));
    let entries = file(&files, &format!("agent-{n}/entries.md"));
    for text in [
        "## Principles: a-project :: docs/principles/rules.md",
        "## Assumptions: a-project :: docs/assumptions/premises.md",
        "The principles file introduction",
        "The rules file prose.",
        "The assumptions file introduction",
        "The premises file prose.",
    ] {
        assert!(entries.contains(text), "{text}\n{entries}");
    }
    assert!(!entries.contains("## Goals"), "{entries}");

    let both = part.load(&shared[0].groups);
    let (small, small_plan, small_files) = rendered(&g, &s, both - 1);
    let apart: Vec<_> = small_plan
        .agents
        .iter()
        .filter(|a| {
            !kinds(&small, &a.groups)
                .is_disjoint(&[GroupKind::Principles, GroupKind::Assumptions].into())
        })
        .collect();
    assert_eq!(apart.len(), 2);
    assert!(apart.iter().all(|a| a.groups.len() == 1));
    let ids = |files: &[(PathBuf, String)]| -> Vec<String> {
        let mut out: Vec<String> = file(files, "agents.txt")
            .lines()
            .map(|l| l.split(' ').nth(2).unwrap().to_string())
            .collect();
        out.sort();
        out
    };
    assert_eq!(ids(&files), ids(&small_files));
    assert_eq!(ids(&files).len(), s.graded.len());
}

/// The claim: each directory home's introduction is delivered once per reader, labelled by its
/// register, and charged once each by source, even where both homes hold the same text.
/// Mutations checked: in `Graph::load`, `.map(|&g| (self.groups[g].kind, ...))` made
/// `.map(|&g| (GroupKind::Goals, ...))`, which charges the identical text once; and in `render`,
/// `homes_given.insert(group.kind)` made `homes_given.insert(graph::GroupKind::Goals)`, which
/// drops the second home; each caught.
#[test]
fn each_home_introduction_is_delivered_and_charged_once_by_source() {
    let distinct = "# Home\n\nPremises are revisited when evidence fails them.\n";
    for (principles, assumptions) in [(SAME, SAME), (SAME, distinct)] {
        let g = record(principles, assumptions);
        let s = selected(&g, &[], &[], &["inner"]);
        let (part, plan, files) = rendered(&g, &s, 10_000);
        let (n, agent) = plan
            .agents
            .iter()
            .enumerate()
            .find(|(_, a)| {
                a.groups
                    .iter()
                    .any(|&i| part.groups[i].kind == GroupKind::Assumptions)
            })
            .unwrap();
        let entries = file(&files, &format!("agent-{}/entries.md", n + 1));
        for label in [
            "The principles home's README.md, which every principles file shares:",
            "The assumptions home's README.md, which every assumptions file shares:",
        ] {
            assert_eq!(entries.matches(label).count(), 1, "{label}\n{entries}");
        }
        let words = |t: &str| t.split_whitespace().count();
        let own: usize = agent
            .groups
            .iter()
            .map(|&i| {
                let group = &part.groups[i];
                part.own_words(i) + words(&group.prose)
            })
            .sum::<usize>();
        let cited: usize = part
            .cited_titles(&agent.groups)
            .iter()
            .map(|&i| part.entries[i].title_words())
            .sum();
        assert_eq!(
            part.load(&agent.groups),
            own + cited + words(principles) + words(assumptions)
        );
    }
}

/// The claim: an assumption round-trips through `agents.txt` under its own role word, admits a
/// head's verdicts, and its conflict routes to the reversal check while a goal's routes to
/// goal-setting; the skeleton carries that distinction. Mutation checked in `role_of`:
/// `Role::Assumption,` removed, which refuses the line; caught.
#[test]
fn an_assumption_conflict_routes_apart_from_a_goal_conflict() {
    let line = agents_line(
        "agent-1",
        "assumption@slow-disk",
        &Listed {
            role: Role::Assumption,
            seed: false,
            cites_seed: false,
            changed: false,
        },
    );
    assert_eq!(line, "agent-1 assumption assumption@slow-disk\n");
    let parsed = parse_agents(&line).expect("a line `--out` writes");
    assert_eq!(
        parsed.by_agent["agent-1"]["assumption@slow-disk"].role,
        Role::Assumption
    );
    assert_eq!(verdicts(Role::Assumption), verdicts(Role::Principle));
    assert_eq!(actions(Role::Assumption, "conflicts"), ["check-reversal"]);
    assert_eq!(actions(Role::Goal, "conflicts"), ["goal-setting"]);
    let g = record(SAME, SAME);
    let (_, _, files) = rendered(&g, &selected(&g, &[], &[], &["inner"]), 10_000);
    let report = file(&files, "agent-1/report.md");
    assert!(report.contains("goal calls for goal-setting"), "{report}");
    assert!(
        report.contains("examining the choice or the premise"),
        "{report}"
    );
}

/// The claim: an assumptions file above the bound gets its own notice.
#[test]
fn an_oversize_assumptions_file_is_named_by_its_own_notice() {
    let group = graph::Group {
        name: "a-project :: docs/assumptions.md".to_string(),
        key: (String::new(), String::new(), String::new()),
        unit: "a-project".to_string(),
        kind: GroupKind::Assumptions,
        entries: Vec::new(),
        prose: String::new(),
        sections: Default::default(),
        home_prose: String::new(),
    };
    assert_eq!(notice(&group, 10, 10), None);
    assert!(notice(&group, 11, 10).is_some_and(|n| n.starts_with(
        "notice: the assumptions of \"a-project :: docs/assumptions.md\" hold 11 words"
    )));
}

/// File context and the relevant group introduction precede the entries they qualify.
#[test]
fn goal_groups_keep_their_context_in_reading_order() {
    let goals = concat!(
        "# Goals\n\nFor everyone.\n\n",
        "## Local\n\nOffline only.\n\n",
        "### Read `##read-locally`\n\n#### Detail\n\nRead locally.\n\n",
        "## Shared\n\nOnline only.\n\n",
        "### Send `##send-online`\n\n### Receive `##receive-online`\n",
    );
    let g = graph_over(&[("docs/goals.md", goals.into())]);
    let (part, plan, files) = rendered(&g, &selected(&g, &[], &[], &[]), 1000);
    let entries = file(&files, "agent-1/entries.md");
    let mut rest = entries;
    for marker in [
        "For everyone.",
        "## Local",
        "Offline only.",
        "### Read",
        "Read locally.",
        "## Shared",
        "Online only.",
        "### Send",
        "### Receive",
    ] {
        rest = rest
            .split_once(marker)
            .unwrap_or_else(|| panic!("missing {marker} in {entries}"))
            .1;
        assert!(!rest.contains(marker), "repeated {marker} in {entries}");
    }
    let groups = &plan.agents[0].groups;
    assert_eq!(groups.len(), 1);
    assert_eq!(part.load(groups), goals.split_whitespace().count());
}

#[test]
fn the_first_selected_principle_gets_its_own_section_context() {
    let rules = concat!(
        "# Rules\n\nCommon guidance.\n\n",
        "## Unrelated\n\nFor other tasks.\n\n",
        "### Elsewhere `##elsewhere`\n\n**Applies to:**\n\n- `other`\n\n",
        "## Shared\n\nFor both tasks.\n\n",
        "### Other `##other-only`\n\n**Applies to:**\n\n- `other`\n\n",
        "### Inner `##inner-only`\n\n**Applies to:**\n\n- `inner`\n",
    );
    let g = graph_over(&[("docs/principles.md", rules.into())]);
    let (_, _, files) = rendered(&g, &selected(&g, &[], &[], &["inner"]), 1000);
    let entries = file(&files, "agent-1/entries.md");
    assert!(entries.contains("Common guidance."));
    let (_, after) = entries
        .split_once("For both tasks.")
        .expect("shared context");
    assert!(after.contains("### Inner"));
    assert!(!after.contains("For both tasks."));
    assert!(!entries.contains("For other tasks."));
    assert!(!entries.contains("### Other"));
}
