//! The tests of the selection, each over a project stated in memory.

use super::*;
use crate::graph::graph;
use crate::model::table::{Anchors, Entities};
use crate::model::{Manifest, Model};
use std::path::{Path, PathBuf};

// Every fixture is inline: the checker reads no string literal of its own source, per
// `design@check@checker-source-literals-are-data`.

/// The root `a-project`, a Component `outer` holding a Component `inner`, a Component `other`,
/// and a location `notes` carrying a declared heading register `rule`, whose rule selects it whole
/// where the work touches `inner`. It keeps the legacy records, so the root's `rejected` and
/// `tripwire` homes are registers where the documents' paths hold them.
const MANIFEST: &str =
    "[project]\nlegacy-records = true\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
    components = [\"parts/outer\", \"parts/outer/inner\", \"other\"]\n\n\
    [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
    [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\
    search-whole-for = [\"inner\"]\n\n\
    [agents]\nharness = []\n\n\
    [walk]\nskip-dirs = []\nskip-files = []\n\n";

/// A chain of three heads, `head-a` citing `head-b` citing `head-c`, `head-c` serving the goal; a
/// head apart, `head-d`; three principles, of which `head-b` cites the one constraining `other`.
const DESIGN: &str = "# Design\n\n## Chain\n\n\
    ### Head a `##head-a`\n\nIt stands on `design@a-project@head-b`.\n\n\
    ### Head b `##head-b`\n\nIt stands on `design@a-project@head-c`, covers \
    `rejected@a-project@lost-shape` and follows `principle@of-other` and \
    `principle@every-component`.\n\n\
    ### Head c `##head-c`\n\nIt serves `goal@a-goal`.\n\n\
    ## Apart\n\n### Head d `##head-d`\n\nAlone.\n";

const PRINCIPLES: &str = "# Principles\n\nThe prose.\n\n\
    ### Everywhere `##every-component`\n\nx\n\n**Applies to:**\n\n- `*`\n\n\
    ### Of inner `##of-inner`\n\nx\n\n**Applies to:**\n\n- `inner`\n\n\
    ### Of other `##of-other`\n\nx\n\n**Applies to:**\n\n- `other`\n";

fn issue(cites: &str) -> String {
    format!("---\nkind: todo\n---\n# An issue\n\n## Summary\n\nIt names {cites}.\n")
}

pub(crate) fn project() -> Graph {
    let on_b = issue("`design@a-project@head-b` and `design@a-project@head-d`");
    let on_d = issue("`design@a-project@head-d`");
    let docs: Vec<(&str, String)> = vec![
        ("docs/design.md", DESIGN.to_string()),
        (
            "docs/goals.md",
            "# Goals\n\n### A goal `##a-goal`\n\nx\n".to_string(),
        ),
        (
            "docs/rejected.md",
            "# Rejected\n\n### A lost shape `##lost-shape`\n\n`live`. x\n".to_string(),
        ),
        ("docs/principles.md", PRINCIPLES.to_string()),
        (
            "docs/tripwires.md",
            "# Tripwires\n\n## Guarding `design@a-project@head-a` `##on-a`\n\n\
             **Fires when:** x.\n"
                .to_string(),
        ),
        ("docs/open-issues/on-d.md", on_d),
        ("parts/outer/docs/open-issues/on-b.md", on_b),
        (
            "notes/rules.md",
            "# Rules\n\n## A rule `##a-rule`\n\nIt reads `design@a-project@head-d`.\n\n\
             ## Another rule `##another-rule`\n\nx\n"
                .to_string(),
        ),
    ];
    graph_over(&docs)
}

/// The graph of `docs`, each a path and its text, under `MANIFEST`.
pub(crate) fn graph_over(docs: &[(&str, String)]) -> Graph {
    let manifest = Manifest::parse(Path::new("/nowhere"), MANIFEST).expect("a declaration");
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.clone()))
            .collect(),
    );
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let entities = Entities::build(&model, &anchors);
    graph(&model, &anchors, &entities, "cargo klarch")
}

fn at(g: &Graph, reference: &str) -> usize {
    g.entries
        .iter()
        .position(|e| e.reference() == reference)
        .unwrap_or_else(|| panic!("no entry {reference}"))
}

fn set(g: &Graph, references: &[&str]) -> BTreeSet<usize> {
    references.iter().map(|r| at(g, r)).collect()
}

fn names(g: &Graph, set: impl Iterator<Item = usize>) -> Vec<String> {
    let mut out: Vec<String> = set.map(|i| g.entries[i].reference()).collect();
    out.sort();
    out
}

/// The selection of the project for these seeds, pull-ins and touched Components, with the rule
/// of the register `rule`.
pub(crate) fn selected(
    g: &Graph,
    seeds: &[&str],
    pull_ins: &[&str],
    touched: &[&str],
) -> Selection {
    let whole_for: BTreeMap<String, Vec<String>> =
        [("rule".to_string(), vec!["inner".to_string()])].into();
    select(
        g,
        &Asked {
            seeds: &set(g, seeds),
            pull_ins: &set(g, pull_ins),
            touched: &touched.iter().map(|s| s.to_string()).collect(),
            whole_for: &whole_for,
        },
    )
}

/// The entries selected beside the goals and the principle `everywhere`, which every selection
/// holds.
fn beyond_the_constant(g: &Graph, selection: &Selection) -> Vec<String> {
    names(g, selection.graded.keys().copied())
        .into_iter()
        .filter(|r| r != "goal@a-goal" && r != "principle@every-component")
        .collect()
}

/// The claim: V1 selects the seeds, the entries that cite them and the entries they cite, one
/// hop, with the standing entries attached to its heads, and nothing through a goal seed.
/// Mutations checked, each caught: in `select`, a two-hop walk, `for &seed in asked.seeds {` made
/// to iterate over each seed and its neighbours, which selects `head-c` from `head-a`; and in
/// `reach`, `if !matches!(role(seed), Role::Goal | Role::Principle) {` made `if true {`, which
/// expands the goal seed to `head-c`.
#[test]
fn v1_takes_one_hop_both_ways_with_the_attached_entries_and_no_goal_neighbour() {
    let g = project();
    let from_a = selected(&g, &["design@a-project@head-a"], &[], &[]);
    assert_eq!(
        beyond_the_constant(&g, &from_a),
        [
            "design@a-project@head-a",
            "design@a-project@head-b",
            "issue@outer@on-b",
            "rejected@a-project@lost-shape",
            "tripwire@a-project@on-a",
        ]
    );
    let from_goal = selected(&g, &["goal@a-goal"], &[], &[]);
    assert_eq!(beyond_the_constant(&g, &from_goal), Vec::<String>::new());
}

/// The claim: a pull-in is selected alone: neither what it cites nor what cites it, and no entry
/// attached through it. Mutation checked: in `select`, the pull-ins expanded as the seeds are,
/// `for &seed in asked.seeds {` made `for &seed in asked.seeds.union(asked.pull_ins) {`; caught.
#[test]
fn a_pull_in_is_selected_without_its_neighbours() {
    let g = project();
    let pulled = selected(&g, &[], &["design@a-project@head-a"], &[]);
    assert_eq!(
        beyond_the_constant(&g, &pulled),
        ["design@a-project@head-a"]
    );
}

/// The claim: a principle is graded where its list names `*` or a Component the work touches, or
/// where it is a seed; one out of scope is not, even where a seed cites it, and reaches the agent
/// of its citer by its title line, as one a principle agent grades does. Mutations checked, each
/// caught: in `reach`, the hop's filter `.filter(|&n| !matches!(role(n), Role::Goal |
/// Role::Principle)),` made `.filter(|_| true),`, which grades `of-other` through `head-b`; and in `cited_titles` of
/// `path@query@src/graph.rs`, `Role::Principle => true,` made
/// `Role::Principle => !self.held.contains(&c),`, which drops the title of the graded one.
#[test]
fn a_principle_is_graded_in_scope_or_as_a_seed_and_given_by_its_title_otherwise() {
    let g = project();
    let principles = |s: &Selection| -> Vec<String> {
        names(&g, s.graded.keys().copied())
            .into_iter()
            .filter(|r| r.starts_with("principle@"))
            .collect()
    };
    let in_inner = selected(&g, &["design@a-project@head-b"], &[], &["inner"]);
    assert_eq!(
        principles(&in_inner),
        ["principle@every-component", "principle@of-inner"]
    );
    let seeded = selected(&g, &["principle@of-other"], &[], &[]);
    assert_eq!(
        principles(&seeded),
        ["principle@every-component", "principle@of-other"]
    );
    let restricted = restrict(&g, &in_inner);
    let cluster = restricted
        .groups
        .iter()
        .position(|grp| grp.entries.contains(&at(&g, "design@a-project@head-b")))
        .expect("the chain's cluster");
    let titles: Vec<String> = restricted
        .cited_titles(&[cluster])
        .iter()
        .map(|&i| g.entries[i].reference())
        .collect();
    assert_eq!(
        titles,
        ["principle@every-component", "principle@of-other"],
        "{titles:?}"
    );
}

/// The claim: an attached entry of another search unit is selected, and graded in its own unit's
/// remainder, since no cluster of its unit holds a selected head; a head it cites that no agent
/// grades is given whole beside it, and another entry cited outside the selection by its title.
/// Mutations checked, each caught: in `reach`, the attached issues filtered to the seed's own
/// search unit, `.filter(|&c| matches!(role(c), Role::Issue | Role::Tripwire))` made
/// `.filter(|&c| matches!(role(c), Role::Issue | Role::Tripwire) && graph.entries[c].unit ==
/// graph.entries[i].unit)`; in `select`, `given_whole` made empty, `.filter(|&c| role(c) == Role::Unit &&
/// !graded.contains(&c))` made `.filter(|&c| false && role(c) == Role::Unit &&
/// !graded.contains(&c))`; and in `context` of `path@query@src/graph.rs`,
/// `|| self.given_whole.contains(&c)` removed.
#[test]
fn an_attached_entry_of_another_unit_is_graded_in_its_remainder_beside_the_head_it_cites() {
    let g = project();
    let selection = selected(&g, &["design@a-project@head-b"], &[], &[]);
    assert_eq!(
        names(&g, selection.given_whole.iter().copied()),
        ["design@a-project@head-d"]
    );
    let r = restrict(&g, &selection);
    let remainder = r
        .groups
        .iter()
        .position(|grp| grp.name == "outer :: (remainder)")
        .expect("outer's remainder");
    assert_eq!(r.groups[remainder].entries, [at(&g, "issue@outer@on-b")]);
    let context: Vec<String> = r
        .context(&[remainder])
        .iter()
        .map(|&i| g.entries[i].reference())
        .collect();
    assert_eq!(
        context,
        ["design@a-project@head-b", "design@a-project@head-d"]
    );
}

/// The claim: a declared register with a `search-whole-for` rule is selected whole where the work
/// touches a Component the rule names, with no hop from its entries, and not at all otherwise.
/// Mutation checked: in `select`, `named.iter().any(|c| asked.touched.contains(c))` made
/// `named.iter().any(|c| asked.touched.contains(c) || true)`; caught.
#[test]
fn a_register_s_rule_selects_it_whole_where_the_work_touches_a_named_component() {
    let g = project();
    let touched = selected(&g, &[], &[], &["inner"]);
    assert_eq!(
        beyond_the_constant(&g, &touched),
        [
            "principle@of-inner",
            "rule@notes@a-rule",
            "rule@notes@another-rule"
        ]
    );
    let untouched = selected(&g, &[], &[], &["other"]);
    assert_eq!(beyond_the_constant(&g, &untouched), ["principle@of-other"]);
}

/// The claim: the restriction keeps a cluster that holds a selected head, its entries filtered to
/// the selection, moves the selected entries of one that holds none into its search unit's
/// remainder, and drops the groups left with no entry. Mutation checked: in `restrict`, the
/// guard of a kept cluster made `if !entries.is_empty()`, which keeps the cluster `Apart` with
/// the pulled-in issue and no head; caught.
#[test]
fn the_restriction_keeps_a_cluster_with_a_selected_head_and_moves_the_rest_to_its_remainder() {
    let g = project();
    let selection = selected(
        &g,
        &["design@a-project@head-a"],
        &["issue@a-project@on-d"],
        &[],
    );
    let r = restrict(&g, &selection);
    let groups: Vec<(String, Vec<String>)> = r
        .groups
        .iter()
        .map(|grp| {
            (
                grp.name.clone(),
                grp.entries
                    .iter()
                    .map(|&i| g.entries[i].reference())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            (
                "a-project :: Chain".to_string(),
                vec![
                    "design@a-project@head-a".to_string(),
                    "design@a-project@head-b".to_string(),
                    "rejected@a-project@lost-shape".to_string(),
                    "tripwire@a-project@on-a".to_string(),
                ]
            ),
            (
                "a-project :: (remainder)".to_string(),
                vec!["issue@a-project@on-d".to_string()]
            ),
            (
                "outer :: (remainder)".to_string(),
                vec!["issue@outer@on-b".to_string()]
            ),
            (
                "a-project :: docs/goals.md".to_string(),
                vec!["goal@a-goal".to_string()]
            ),
            (
                "a-project :: docs/principles.md".to_string(),
                vec!["principle@every-component".to_string()]
            ),
        ]
    );
}

/// A second project, for the boundaries of the selection: under the subject `One`, `head-p` cites
/// `head-q` and an issue, `head-q` cites `shape-q`, which cites `head-t`, and `head-u` stands
/// alone, long; under `Two`, `head-s` and `head-t`. The issue `on-q-and-s` cites `head-q`, `head-s`
/// and `shape-s`; the issue `on-shape` cites `shape-q` alone; the issue `cited-issue` cites
/// nothing.
pub(crate) fn wide() -> Graph {
    let issue =
        |cites: &str| format!("---\nkind: todo\n---\n# An issue\n\n## Summary\n\n{cites}\n");
    let long = "word ".repeat(60);
    graph_over(&[
        (
            "docs/design.md",
            format!(
                "# Design\n\n## One\n\n\
                 ### Head p `##head-p`\n\nIt stands on `design@a-project@head-q` and reads \
                 `issue@a-project@cited-issue`.\n\n\
                 ### Head q `##head-q`\n\nIt covers `rejected@a-project@shape-q`.\n\n\
                 ### Head u `##head-u`\n\n{long}\n\n\
                 ## Two\n\n### Head s `##head-s`\n\nx\n\n### Head t `##head-t`\n\nx\n"
            ),
        ),
        (
            "docs/goals.md",
            "# Goals\n\n### A goal `##a-goal`\n\nx\n".to_string(),
        ),
        (
            "docs/rejected.md",
            "# Rejected\n\n### Shape q `##shape-q`\n\n`live`. It lost to \
             `design@a-project@head-t`.\n\n### Shape s `##shape-s`\n\n`live`. x\n"
                .to_string(),
        ),
        ("docs/principles.md", PRINCIPLES.to_string()),
        ("docs/tripwires.md", "# Tripwires\n".to_string()),
        (
            "docs/open-issues/on-q-and-s.md",
            issue(
                "It names `design@a-project@head-q`, `design@a-project@head-s` and \
                 `rejected@a-project@shape-s`.",
            ),
        ),
        (
            "docs/open-issues/on-shape.md",
            issue("It names `rejected@a-project@shape-q`."),
        ),
        ("docs/open-issues/cited-issue.md", issue("x")),
    ])
}

/// The claim: an entry that cites a seed is selected whatever its register, a head included, and
/// the standing entries are attached through the heads of V1 alone: neither an issue citing a
/// `rejected` entry of V1, nor an issue a head of V1 cites. Mutations checked, each caught: in
/// `reach`, `.chain(near(&graph.cited_by, seed))` removed, which drops `head-p`;
/// `for &i in v1.iter().filter(|&&i| role(i) == Role::Unit) {` made `for &i in v1.iter() {`, which
/// attaches `on-shape` through `shape-q`; and `.filter(|&c| role(c) == Role::Rejected)` made
/// `.filter(|&c| matches!(role(c), Role::Rejected | Role::Issue | Role::Tripwire))`, which
/// attaches `cited-issue` through `head-p`.
#[test]
fn v1_holds_a_citing_head_and_attaches_through_its_heads_alone() {
    let g = wide();
    let from_q = selected(&g, &["design@a-project@head-q"], &[], &[]);
    assert_eq!(
        beyond_the_constant(&g, &from_q),
        [
            "design@a-project@head-p",
            "design@a-project@head-q",
            "issue@a-project@on-q-and-s",
            "rejected@a-project@shape-q",
        ]
    );
}

/// The claim: a head an attached issue cites, outside the selection, is given whole and not by its
/// title; a head only an attached `rejected` entry cites, and a `rejected` entry an attached issue
/// cites, are given by their titles and not whole; and an entry a kept cluster holds is not also
/// moved to its unit's remainder. Mutations checked, each caught: in `select`,
/// `.filter(|&&a| matches!(role(a), Role::Issue | Role::Tripwire))` made
/// `.filter(|&&a| true || matches!(role(a), Role::Issue | Role::Tripwire))`, which gives `head-t`
/// whole; `.filter(|&c| role(c) == Role::Unit && !graded.contains(&c))` made
/// `.filter(|&c| role(c) != Role::Goal && !graded.contains(&c))`, which gives `shape-s` whole; in
/// `restrict`, `members.difference(&in_clusters).copied().collect()` made
/// `members.iter().copied().collect()`, which grades `on-q-and-s` twice; and in `cited_titles` of
/// `path@query@src/graph.rs`, `_ => !self.held.contains(&c) && !self.given_whole.contains(&c),`
/// made `_ => !self.held.contains(&c),`, which lists `head-s` among the titles too.
#[test]
fn an_attached_issue_s_head_is_given_whole_and_anything_else_cited_by_its_title() {
    let g = wide();
    let selection = selected(&g, &["design@a-project@head-q"], &[], &[]);
    assert_eq!(
        names(&g, selection.given_whole.iter().copied()),
        ["design@a-project@head-s"]
    );
    let r = restrict(&g, &selection);
    let holding: Vec<&str> = r
        .groups
        .iter()
        .filter(|grp| grp.entries.contains(&at(&g, "issue@a-project@on-q-and-s")))
        .map(|grp| grp.name.as_str())
        .collect();
    assert_eq!(holding, ["a-project :: One"]);
    let one = r
        .groups
        .iter()
        .position(|grp| grp.name == "a-project :: One")
        .expect("the subject One");
    let refs = |list: Vec<usize>| -> Vec<String> {
        list.iter().map(|&i| g.entries[i].reference()).collect()
    };
    assert_eq!(refs(r.context(&[one])), ["design@a-project@head-s"]);
    assert_eq!(
        refs(r.cited_titles(&[one])),
        [
            "design@a-project@head-t",
            "issue@a-project@cited-issue",
            "rejected@a-project@shape-s"
        ]
    );
}

/// The claim: a principle out of scope is graded where the seed review pulls it in, since a pull-in
/// is read whole and a principle agent is the one reader of a principle whole; and it is not graded
/// where it is neither pulled in nor a seed. Mutation checked: in `select`,
/// `for &i in asked.pull_ins {` made
/// `for &i in asked.pull_ins.iter().filter(|&&i| role(i) != Role::Principle) {`; caught.
#[test]
fn a_principle_pulled_in_is_graded_and_one_neither_pulled_in_nor_seeded_is_not() {
    let g = project();
    let graded = |s: &Selection| s.graded.contains_key(&at(&g, "principle@of-other"));
    assert!(graded(&selected(&g, &[], &["principle@of-other"], &[])));
    assert!(!graded(&selected(
        &g,
        &[],
        &["design@a-project@head-d"],
        &[]
    )));
}

/// A and D both select C. Dropping A removes its incoming neighbour B, keeps C
/// through D and keeps the issue attached to C. Its other head is context only.
/// The pull-in E does not bring F with it. Mutations caught in `path@query@src/selection.rs`:
/// in `select`, `graded.entry(i).or_default().through.insert(seed);` made
/// `graded.entry(i).or_default().through = [seed].into();` loses the first cause. In
/// `scope_reason`, `Some(ScopeReason::WholeRegister)` made `Some(ScopeReason::Principle)`
/// keeps the right entries with a wrong explanation.
/// In `Entry::key` of `path@query@src/graph.rs`, replacing the anchor with `""`
/// loses the scoped definitions.
#[test]
fn shared_causes_survive_dropping_one_seed() {
    const A: &str = "design@outer@head-a";
    const B: &str = "design@outer@head-b";
    const C: &str = "design@inner@head-c";
    const D: &str = "design@inner@head-d";
    const E: &str = "design@other@head-e";
    const CONTEXT: &str = "design@outer@head-c";
    const ISSUE: &str = "issue@outer@on-c";
    let g = graph_over(&[
        ("parts/outer/docs/design.md", format!(
            "# Design\n\n## Chain\n\n### A `##head-a`\n\nSee `{C}`.\n\n\
             ### B `##head-b`\n\nSee `{A}`.\n\n### Context `##head-c`\n\nx\n"
        )),
        ("parts/outer/inner/docs/design.md", format!(
            "# Design\n\n## Chain\n\n### C `##head-c`\n\nx\n\n### D `##head-d`\n\nSee `{C}`.\n"
        )),
        ("other/docs/design.md", "# Design\n\n## Apart\n\n### E `##head-e`\n\nSee `design@other@head-f`.\n\n### F `##head-f`\n\nx\n".into()),
        ("parts/outer/docs/open-issues/on-c.md", issue(&format!("`{C}` and `{CONTEXT}`"))),
        ("docs/goals.md", "# Goals\n\n### A goal `##a-goal`\n\nx\n".into()),
        ("docs/principles.md", PRINCIPLES.into()),
        ("notes/rules.md", "# Rules\n\n## A rule `##a-rule`\n\nx\n".into()),
    ]);
    let both = selected(&g, &[A, D], &[E], &["inner"]);
    let scope = [
        "goal@a-goal",
        "principle@every-component",
        "principle@of-inner",
        "rule@notes@a-rule",
    ];
    for (r, reason) in scope.iter().zip([
        ScopeReason::Goal,
        ScopeReason::Principle,
        ScopeReason::Principle,
        ScopeReason::WholeRegister,
    ]) {
        assert_eq!(both.graded[&at(&g, r)].in_scope, Some(reason));
    }
    assert!(both.graded[&at(&g, E)].pulled_in);
    for r in [C, ISSUE] {
        assert_eq!(both.graded[&at(&g, r)].through, set(&g, &[A, D]));
    }
    let remaining = selected(&g, &[D], &[E], &["inner"]);
    let expected = |heads: &[&str]| &set(&g, heads) | &set(&g, &scope);
    assert_eq!(
        both.graded.keys().copied().collect::<BTreeSet<_>>(),
        expected(&[A, B, C, D, E, ISSUE])
    );
    assert_eq!(
        remaining.graded.keys().copied().collect::<BTreeSet<_>>(),
        expected(&[C, D, E, ISSUE])
    );
    assert_eq!(remaining.given_whole, set(&g, &[CONTEXT]));
}

/// A supplement edit can preserve the entire displayed text. The identity survives
/// that edit within one project, while the source revision changes.
/// Mutation caught in `rows` of `path@query@src/selection.rs` by replacing the project
/// with an empty string.
#[test]
fn revision_includes_hidden_text_and_project_scope() {
    let path = "docs/open-issues/on-work.md";
    let build =
        |word: &str| graph_over(&[(path, format!("{}\n## Supplement\n\n{word}\n", issue("x")))]);
    let first = build("Before");
    let second = build("After");
    assert_eq!(first.entries[0].given, second.entries[0].given);
    let name = "issue@a-project@on-work";
    let a = selected(&first, &[name], &[], &[]);
    let b = selected(&second, &[name], &[], &[]);
    let (old, coverage) = a.rows("a-project", &first.entries).next().unwrap();
    let (new, _) = b.rows("a-project", &second.entries).next().unwrap();
    assert_eq!(old.identity.reference(), name);
    assert_eq!(old.record.site.file, Path::new(path));
    assert_eq!(old.identity, new.identity);
    assert_ne!(old, new);
    assert_eq!(coverage, Coverage::Graded(&a.graded[&0]));
    let (other, _) = a.rows("other-project", &first.entries).next().unwrap();
    assert_ne!(old.identity, other.identity);
}

/// Context supplied whole and entries outside grading retain distinct coverage
/// beside the graded rows, in the same order as the record.
/// Mutation caught in `coverage` of `path@query@src/selection.rs` by returning
/// `Coverage::Omitted` in place of `Coverage::WholeContext`.
#[test]
fn rows_distinguish_context_and_omissions() {
    let g = wide();
    let result = selected(&g, &["design@a-project@head-q"], &[], &[]);
    let rows: Vec<_> = result.rows("a-project", &g.entries).collect();
    assert_eq!(rows.len(), g.entries.len());
    for ((revision, _), entry) in rows.iter().zip(g.entries.iter()) {
        assert_eq!(revision.identity.reference(), entry.reference());
        assert_eq!(revision.record, &entry.record);
    }
    assert_eq!(
        rows[at(&g, "design@a-project@head-s")].1,
        Coverage::WholeContext
    );
    assert_eq!(rows[at(&g, "design@a-project@head-u")].1, Coverage::Omitted);
}

/// Restricting the groups must leave the entire immutable corpus shared.
/// Mutation caught in `restrict` of `path@query@src/selection.rs` by replacing
/// `graph.entries.clone()` with `graph.entries.to_vec().into()`.
#[test]
fn restriction_shares_the_record_and_its_indexes() {
    use std::sync::Arc;
    let full = wide();
    let scope = selected(&full, &["design@a-project@head-q"], &[], &[]);
    let part = restrict(&full, &scope);
    assert_ne!(part.held, full.held);
    assert!(Arc::ptr_eq(&full.entries, &part.entries));
    assert!(Arc::ptr_eq(&full.cites, &part.cites));
    assert!(Arc::ptr_eq(&full.cited_by, &part.cited_by));
    assert!(Arc::ptr_eq(&full.titles, &part.titles));
}
