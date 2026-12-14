//! The tests of `worklist`'s writer, judge and format, each over a project stated in memory.

use crate::graph::{self, Graph, Role};
use crate::model::table::{Anchors, Entities};
use crate::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::format::*;
use super::inputs::*;
use super::judge::*;
use super::scope::*;
use super::write::*;
use crate::Model;

fn group(kind: graph::GroupKind) -> graph::Group {
    graph::Group {
        name: "a-unit :: A subject".to_string(),
        key: (String::new(), String::new(), String::new()),
        unit: "a-unit".to_string(),
        kind,
        entries: Vec::new(),
        prose: String::new(),
        home_prose: String::new(),
    }
}

/// The claim: a group is named only where its own words exceed the bound, each kind by its own
/// notice. Mutation checked: `if own <= bound {` made `if false {`, which names a group at the
/// bound; caught.
#[test]
fn a_notice_names_a_group_whose_own_words_exceed_the_bound() {
    assert_eq!(notice(&group(graph::GroupKind::Cluster), 10, 10), None);
    assert_eq!(
        notice(&group(graph::GroupKind::Cluster), 11, 10).as_deref(),
        Some(
            "notice: the cluster \"a-unit :: A subject\" holds 11 words, above the 10-word \
             bound: split its subject into subjects read apart"
        )
    );
    assert!(notice(&group(graph::GroupKind::Remainder), 11, 10)
        .is_some_and(|n| n.starts_with("notice: the remainder of a-unit holds 11 words")));
    assert!(notice(&group(graph::GroupKind::Goals), 11, 10).is_some_and(
        |n| n.starts_with("notice: the goals of \"a-unit :: A subject\" hold 11 words")
    ));
}

/// The claim: a file of the work given twice is listed and counted once, the files listed in
/// the order first given, its words those of every file kept; and the bound left is the bound
/// less those words, none where the work holds more. Mutations checked, in `work_load`:
/// `if paths.contains(real) {` made `if false {`, which lists `a.md` twice and counts 8 words;
/// `paths.push(real.clone());` made `paths.insert(0, real.clone());`, which lists `b.md` first;
/// `words += text.split_whitespace().count();` made
/// `words = text.split_whitespace().count();`, which counts 2 words; and
/// `(paths, words, bound.saturating_sub(words))` made `(paths, words, bound + 0 * words)`,
/// which leaves the whole bound; each caught.
#[test]
fn the_work_counts_each_file_once_and_comes_out_of_the_bound() {
    let a = PathBuf::from("/w/a.md");
    let b = PathBuf::from("/w/b.md");
    let files = [
        (a.clone(), "one two three".to_string()),
        (b.clone(), "four five".to_string()),
        (a.clone(), "one two three".to_string()),
    ];
    assert_eq!(work_load(&files, 10), (vec![a.clone(), b.clone()], 5, 5));
    assert_eq!(work_load(&files, 4), (vec![a, b], 5, 0));
    assert_eq!(work_load(&[], 10), (Vec::new(), 0, 10));
}

/// The claim: `work.txt` lists each file of the work, then each subject once, in the order
/// given, and `whole-work` where no subject is given. Mutations checked: in `work_subjects`, the
/// filter `.filter(|s| seen.insert(s))` made `.filter(|_| true)`, which lists a subject twice;
/// and `if named.is_empty() {` made `if false {`, which lists no subject; each caught.
#[test]
fn the_work_file_lists_the_work_then_each_subject_once() {
    let work = [PathBuf::from("/a/draft.md")];
    let subjects = ["second-thread", "first-thread", "second-thread"].map(String::from);
    assert_eq!(
        work_text(&work, &subjects, None, None),
        "work /a/draft.md\nsubject second-thread\nsubject first-thread\n"
    );
    assert_eq!(work_text(&[], &[], None, None), "subject whole-work\n");
}

/// The claim: at a design audit, `work.txt` gives the plan document's citation and its path,
/// then the `--since` commit's subject, after the subjects, and `parse_work` reads them back,
/// the path and the subject holding spaces. Mutations checked: in `work_text`,
/// `if let Some((citation, path)) = plan {` made `... = plan.filter(|_| false) {`, which
/// writes no `spec` line, and `if let Some(subject) = since {` made
/// `... = since.filter(|_| false) {`, which writes no `since` line; in `parse_work`,
/// `work.spec = Some(citation.to_string());` made `work.spec = None;`, and
/// `work.since = Some(subject.to_string());` made `work.since = None;`; each caught.
#[test]
fn the_work_file_names_the_audit_s_plan_document_and_commit() {
    let text = work_text(
        &[PathBuf::from("/a/x.md")],
        &["spec-audit".to_string()],
        Some((
            "spec@plans@x",
            Path::new("/a b/docs/plans/specs/x/README.md"),
        )),
        Some("[query] A subject | with a bar"),
    );
    assert_eq!(
        text,
        "work /a/x.md\nsubject spec-audit\nspec spec@plans@x /a b/docs/plans/specs/x/README.md\n\
         since [query] A subject | with a bar\n"
    );
    assert_eq!(
        parse_work(&text),
        Ok(Work {
            subjects: vec!["spec-audit".to_string()],
            spec: Some("spec@plans@x".to_string()),
            since: Some("[query] A subject | with a bar".to_string()),
        })
    );
}

/// The claim: a commit's subject is its message's first paragraph, its lines joined by one
/// space, as git's `%s` gives it. Mutation checked: in `subject_of`,
/// `.take_while(|l| !l.is_empty())` made `.take(1)`; caught.
#[test]
fn a_commit_s_subject_is_its_first_paragraph() {
    assert_eq!(subject_of("One line\n\nA body.\n"), "One line");
    assert_eq!(subject_of("Two\nlines\n\nA body."), "Two lines");
    assert_eq!(subject_of(""), "");
}

/// A model of `docs`, by path and text, with the anchors and entities of the manifest of one
/// Component, `a-project`, which declares a heading register `rule` in a location `notes`.
fn table_of(docs: &[(&str, &str)]) -> (Model, Anchors, Entities) {
    let text =
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
         [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
         [agents]\nharness = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n";
    let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let entities = Entities::build(&model, &anchors);
    (model, anchors, entities)
}

/// The record of `table_of`'s manifest used by the tests of the seeds, the marks and the
/// rendering: two heads under two subjects, the second citing the first, a goal and a rule.
fn small_graph() -> (Graph, BTreeMap<String, usize>) {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n\n## Second\n\n\
             ### Two head `##h-two`\n\nIt cites `design@a-project@h-one`.\n",
        ),
        (
            "docs/goals.md",
            "# Goals\n\n## A goal `##a-goal`\n\nThe goal.\n",
        ),
        (
            "notes/rules.md",
            "# Rules\n\n## A rule `##a-rule`\n\nThe rule.\n",
        ),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let index = graph
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.reference(), i))
        .collect();
    (graph, index)
}

/// The claim: `render` writes a directory goals home's `README.md` once in a goal agent's
/// `entries.md`, under its first goals heading, though the agent grades two goals files, and gives
/// it to no principle agent. Mutations checked: in `render`, `if !home.is_empty() && !home_given {`
/// made `if !home.is_empty() {`; in `graph`, the goals group's `home_prose: if role == Role::Goal {`
/// made `home_prose: if true {`; each caught.
#[test]
fn a_goals_home_s_readme_is_written_once_for_a_goal_agent_and_never_for_a_principle_agent() {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/goals/README.md",
            "# Goals\n\n- [Ends](ends.md)\n- [Means](means.md)\n\nA wug counts.\n",
        ),
        (
            "docs/goals/ends.md",
            "# Ends\n\n## A top goal `##top-goal`\n\nThe top.\n",
        ),
        (
            "docs/goals/means.md",
            "# Means\n\n## A means goal `##means-goal`\n\nThe means.\n",
        ),
        (
            "docs/principles.md",
            "# Principles\n\n### A principle `##a-principle`\n\n**Constrains:**\n\n- `*`\n",
        ),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let kind_of = |kind: graph::GroupKind| -> Vec<usize> {
        (0..graph.groups.len())
            .filter(|&g| graph.groups[g].kind == kind)
            .collect()
    };
    let goals = kind_of(graph::GroupKind::Goals);
    let principles = kind_of(graph::GroupKind::Principles);
    assert_eq!((goals.len(), principles.len()), (2, 1));
    let files = render(
        &graph,
        &[goals, principles],
        &BTreeSet::new(),
        &BTreeSet::new(),
        &["whole-work"],
    );
    let entries = |agent: &str| {
        &files
            .iter()
            .find(|(p, _)| p == &Path::new(agent).join("entries.md"))
            .expect(agent)
            .1
    };
    let goal_agent = entries("agent-1");
    assert_eq!(
        goal_agent.matches("A wug counts.").count(),
        1,
        "{goal_agent}"
    );
    let heading = goal_agent.find("## Goals: ").expect("a goals heading");
    assert!(
        heading < goal_agent.find("A wug counts.").expect("the README"),
        "{goal_agent}"
    );
    assert!(
        !entries("agent-2").contains("A wug counts."),
        "{}",
        entries("agent-2")
    );
}

/// The references of `set`, sorted.
fn references_of(graph: &Graph, set: &BTreeSet<usize>) -> Vec<String> {
    let mut out: Vec<String> = set.iter().map(|&i| graph.entries[i].reference()).collect();
    out.sort();
    out
}

/// The claim: the seeds of a decided section are the design entries and the declared-register
/// entries it names, never a goal, and nothing for a reference to no entry. Mutation checked,
/// in `decided_seeds`: `.filter(|&i| graph.entries[i].role == Role::Unit)` made
/// `.filter(|_| true)`, which takes the goal; caught.
#[test]
fn a_decided_section_seeds_its_design_and_declared_entries_alone() {
    let (graph, index) = small_graph();
    let named = [
        "design@a-project@h-two",
        "goal@a-goal",
        "rule@notes@a-rule",
        "design@a-project@nowhere",
    ]
    .map(String::from);
    assert_eq!(
        references_of(&graph, &decided_seeds(&graph, &index, &named)),
        ["design@a-project@h-two", "rule@notes@a-rule"]
    );
}

/// The claim: the changed entries are exactly those whose own file is a changed path. Mutation
/// checked, in `changed_entries`: `paths.contains(&e.record.site.file)` made
/// `!paths.contains(&e.record.site.file)`; caught.
#[test]
fn the_changed_entries_are_those_of_the_changed_files() {
    let (graph, _) = small_graph();
    let changed = |paths: &[&str]| {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        references_of(&graph, &changed_entries(&graph, &paths))
    };
    assert_eq!(
        changed(&["docs/design.md", "src/lib.rs"]),
        ["design@a-project@h-one", "design@a-project@h-two"]
    );
    assert_eq!(changed(&["notes/rules.md"]), ["rule@notes@a-rule"]);
    assert!(changed(&[]).is_empty());
}

/// The claim: a changed entry is marked `changed-since` after its seed mark in `agents.txt`,
/// on its `===` line where its agent grades it, and on its `===` line where another agent is
/// given it as a context entry; an entry that did not change is marked nowhere. Mutations
/// checked: in `render`, the push of the mark in `agents.txt` made `let _ = &mut mark;`, and
/// the context entries' `changed.contains(&i)` made `false`; in `entry_block`, `if changed {`
/// made `if false {`; each caught.
#[test]
fn a_changed_entry_is_marked_wherever_an_entries_file_gives_it() {
    let (graph, index) = small_graph();
    let holding = |reference: &str| {
        graph
            .groups
            .iter()
            .position(|g| g.entries.contains(&index[reference]))
            .expect("a group")
    };
    let agents = vec![
        vec![holding("design@a-project@h-one")],
        vec![holding("design@a-project@h-two")],
    ];
    let seeds: BTreeSet<usize> = [index["design@a-project@h-one"]].into();
    let changed: BTreeSet<usize> = [index["design@a-project@h-one"]].into();
    let files = render(&graph, &agents, &seeds, &changed, &["whole-work"]);
    let file = |name: &str| {
        &files
            .iter()
            .find(|(p, _)| p == Path::new(name))
            .expect(name)
            .1
    };
    let list = file("agents.txt");
    assert!(
        list.contains("agent-1 unit design@a-project@h-one seed changed-since\n"),
        "{list}"
    );
    assert!(
        list.contains("agent-2 unit design@a-project@h-two cites-seed\n"),
        "{list}"
    );
    let marked = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| l.starts_with("=== ") && l.ends_with("  changed-since"))
            .map(|l| l.split("  ").next().expect("a reference").to_string())
            .collect()
    };
    assert_eq!(
        marked(file("agent-1/entries.md")),
        ["=== design@a-project@h-one"]
    );
    let second = file("agent-2/entries.md");
    assert!(second.contains("## Context entries"), "{second}");
    assert_eq!(marked(second), ["=== design@a-project@h-one"], "{second}");
}

/// The claim: a plan document is found by its file, a spec of the plans directory, a slice's
/// spec and a milestone's `README.md`, each cited by its kind, and no other file is one.
/// Mutation checked: in `plan_citation`, `[SPEC_REGISTER, MILESTONE_REGISTER]` made
/// `[SPEC_REGISTER]`; caught.
#[test]
fn a_plan_document_is_cited_by_its_kind_from_its_file() {
    let (_, _, entities) = table_of(&[
        ("docs/plans/README.md", "# Plans\n"),
        ("docs/plans/specs/README.md", "# Specs\n"),
        ("docs/plans/specs/a-spec/README.md", "# A spec\n"),
        ("docs/plans/milestones/README.md", "# Milestones\n"),
        ("docs/plans/milestones/a-mile/README.md", "# A milestone\n"),
        (
            "docs/plans/milestones/a-mile/a-slice/README.md",
            "# A slice\n",
        ),
        ("docs/design.md", "# Design\n"),
    ]);
    let cited = |rel: &str| plan_citation(&entities, Path::new(rel));
    assert_eq!(
        cited("docs/plans/specs/a-spec/README.md").as_deref(),
        Some("spec@plans@a-spec")
    );
    assert_eq!(
        cited("docs/plans/milestones/a-mile/README.md").as_deref(),
        Some("milestone@plans@a-mile")
    );
    assert_eq!(
        cited("docs/plans/milestones/a-mile/a-slice/README.md").as_deref(),
        Some("spec@a-mile@a-slice")
    );
    assert_eq!(cited("docs/design.md"), None);
    assert_eq!(cited("docs/plans/specs/README.md"), None);
}

/// The claim: the references of the section "What is already decided" are those between its
/// level-two heading and the next heading of level two or one, its subsections included, and
/// none where no such section is at level two. Mutations checked, in `decided_references`:
/// `level <= 2` made `level <= 3`, which stops at the subsection; `l.line < end` made
/// `l.line <= u32::MAX + 0 * end`, which runs past the next section; and `Some((2, DECIDED_SECTION))`
/// made `Some((3, DECIDED_SECTION))`; each caught.
#[test]
fn the_decided_section_runs_to_the_next_section_of_its_level() {
    let spec = "# A spec\n\n## Names\n\n`design@a-project@before`.\n\n\
                ## What is already decided\n\n`design@a-project@first` and \
                `goal@a-goal`.\n\n### A subsection\n\n`rule@notes@a-rule`.\n\n\
                ## Criteria\n\n`design@a-project@after`.\n";
    let (model, anchors, _) = table_of(&[("docs/plans/specs/a-spec/README.md", spec)]);
    assert_eq!(
        decided_references(&model.documents()[0], &anchors),
        Some(
            ["design@a-project@first", "goal@a-goal", "rule@notes@a-rule"]
                .map(String::from)
                .to_vec()
        )
    );
    let deeper = "# A spec\n\n### What is already decided\n\n`design@a-project@first`.\n";
    let (model, anchors, _) = table_of(&[("docs/plans/specs/a-spec/README.md", deeper)]);
    assert_eq!(decided_references(&model.documents()[0], &anchors), None);
}
/// An entry of `role` that is no seed, cites none, and did not change.
fn plain(role: Role) -> Listed {
    Listed {
        role,
        seed: false,
        cites_seed: false,
        changed: false,
    }
}

/// A body of eleven words, and a quotation of its second to ninth.
const BODY: &str = "### A head `##a-head`\n\nIt serves the work\nof the project.";
const QUOTE: &str = "A head `##a-head` It serves the work of";

fn line(verdict: &str, against: &str, action: &str, quote: &str, reason: &str) -> Verdict {
    parse_fields(&format!(
        "verdict: {verdict} | against: {against} | action: {action} | owner-question: | \
         quote: {quote} | reason: {reason}"
    ))
    .expect("a verdict line")
}

fn findings(role: Role, fields: &Verdict) -> Vec<String> {
    judge(
        "r:1",
        "x@a@b",
        &plain(role),
        fields,
        &["one-thread".to_string()],
        BODY,
    )
}

/// The claim: a verdict line parses its six fields in their order, after an optional seed
/// field, with a quotation and a reason that hold ` | `, and `-` as no subject; a line with a
/// field missing or out of order, ` | quote:` or ` | reason:` twice, or a reason holding
/// ` | quote:`, does not parse. Mutations checked: in `parse_fields`, the test of the
/// owner-question and the quotation, `owner_question.contains(" | quote:")
/// || quote.contains(" | reason:")`, made `false`; `rest.rsplit_once(" | reason:")?` made `rest.split_once(" | reason:")?`;
/// `"-" => None,` made `"-!" => None,`; the clause `|| reason.contains(" | quote:")` removed;
/// each caught.
#[test]
fn a_verdict_line_parses_its_fields_in_order_and_refuses_an_ambiguous_one() {
    let full = "is a seed | verdict: constrains | against: one-thread, two-thread | action: \
                respect | owner-question: which one? | quote: | a | b | table row | reason: it \
                limits a | b";
    assert_eq!(
        parse_fields(full),
        Some(Verdict {
            verdict: "constrains".into(),
            against: Some(vec!["one-thread".into(), "two-thread".into()]),
            action: "respect".into(),
            owner_question: "which one?".into(),
            quote: "| a | b | table row".into(),
            reason: "it limits a | b".into(),
        })
    );
    let empty = parse_fields(
        "verdict: unrelated | against: - | action: none | owner-question: | quote: q | reason:",
    )
    .expect("a line with empty fields");
    assert_eq!((empty.against, empty.owner_question.as_str()), (None, ""));
    for refused in [
        // The reason missing.
        "verdict: unrelated | against: - | action: none | owner-question: | quote: q",
        // The quotation before the owner-question.
        "verdict: unrelated | against: - | action: none | quote: q | owner-question: | reason: r",
        // The action before `against`.
        "verdict: unrelated | action: none | against: - | owner-question: | quote: q | reason: r",
        "verdict: unrelated | against: - | action: none | owner-question: a | quote: b | \
         quote: c | reason: r",
        "verdict: unrelated | against: - | action: none | owner-question: | quote: a | \
         reason: b | reason: r",
        // A reason holding the quotation's mark.
        "verdict: unrelated | against: - | action: none | owner-question: | quote: a | \
         reason: r | quote: b",
    ] {
        assert_eq!(parse_fields(refused), None, "{refused}");
    }
}

/// The claim: `judge` refuses an empty verdict, a verdict outside its register's set and an
/// action outside its verdict's, `conflicts` taking `goal-setting` on a goal and
/// `check-reversal` elsewhere. Mutations checked: in `verdicts`, `Role::Rejected => &["brings-back", ...`
/// made to admit `conflicts` too; in `actions`, `"conflicts" if role == Role::Goal` made
/// `"conflicts" if false`; in `judge`, `if !admitted.contains(&fields.action.as_str()) {` made
/// `if false {`, and `if verdict.is_empty() {` made `if false {`, which names the empty verdict
/// as no verdict of the role; each caught.
#[test]
fn judge_refuses_a_verdict_outside_its_register_and_an_action_outside_its_verdict() {
    let ok = |role, verdict, action| {
        findings(role, &line(verdict, "one-thread", action, QUOTE, "r")).is_empty()
    };
    assert!(ok(Role::Unit, "conflicts", "check-reversal"));
    assert!(ok(Role::Goal, "conflicts", "goal-setting"));
    assert!(!ok(Role::Goal, "conflicts", "check-reversal"));
    assert!(!ok(Role::Unit, "conflicts", "goal-setting"));
    assert!(ok(Role::Rejected, "brings-back", "new-argument-needed"));
    assert!(!ok(Role::Rejected, "conflicts", "check-reversal"));
    assert!(!ok(Role::Unit, "fires", "rule-before-work"));
    assert!(ok(Role::Tripwire, "fires", "rule-before-work"));
    assert!(!ok(Role::Tripwire, "fires", "respect"));
    assert!(ok(Role::Issue, "trigger-met", "rule-before-work"));
    assert!(ok(Role::Issue, "touches", "none"));
    assert!(!ok(Role::Issue, "closes", "respect"));
    let refused = findings(Role::Unit, &line("fires", "one-thread", "none", QUOTE, "r"));
    assert!(
        refused[0].contains("`fires` is no verdict for the role `unit`"),
        "{refused:?}"
    );
    let refused = findings(
        Role::Issue,
        &line("closes", "one-thread", "none", QUOTE, "r"),
    );
    assert!(
        refused[0].contains("`none` is no action for the verdict `closes`"),
        "{refused:?}"
    );
    let refused = findings(Role::Unit, &line("", "one-thread", "none", QUOTE, "r"));
    assert_eq!(
        refused,
        ["r:1  x@a@b has no verdict: give one of constrains, conflicts, unrelated"]
    );
}

/// The claim: `against` names subjects of the work, or is `-` on `unrelated` and on
/// `constrains` with `none` alone. Mutations checked: in `judge`, the subject test
/// `.filter(|s| !subjects.contains(s))` made `.filter(|_| false)`; in the test of `-`,
/// `(verdict == "constrains" && fields.action == "none")` made `(verdict == "constrains")`,
/// which admits `-` on `constrains` with `respect`; and the guard of the empty arm,
/// `Some(named) if named.is_empty()`, made `Some(named) if false`; each caught.
#[test]
fn judge_holds_against_to_the_subjects_of_the_work() {
    let at = |verdict, against, action| {
        findings(Role::Unit, &line(verdict, against, action, QUOTE, "r"))
    };
    assert!(at("constrains", "one-thread", "respect").is_empty());
    assert!(at("constrains", "-", "none").is_empty());
    assert!(at("unrelated", "-", "none").is_empty());
    assert!(at("constrains", "-", "respect")[0].contains("`against: -` goes with"));
    assert!(at("conflicts", "-", "check-reversal")[0].contains("`against: -` goes with"));
    assert!(at("constrains", "two-thread", "respect")[0]
        .contains("`two-thread` is no subject of the work: give one of one-thread"));
    assert!(at("constrains", "", "respect")[0].contains("names no subject"));
}

/// The claim: the quotation is owed on every line, `unrelated` included; its words are a run
/// of the body's whole words, whatever whitespace separates them, so a quotation that starts or
/// ends inside a word is not found; it holds at least eight words, or all of a shorter body's;
/// and the reason is owed on every line. Mutations checked: in `judge`,
/// `} else if !body.windows(words).any(|run| run == quote.as_slice()) {` made
/// `} else if false {`; `if words == 0 {` made `if false {`, which names the empty quotation
/// by the count of its words instead; `words < owed` made `words < 1`; `QUOTE_WORDS.min(` made
/// `QUOTE_WORDS.max(`, which refuses all of a short body; the whole-word match made the
/// substring match of before, `body.join(" ").contains(&quote.join(" "))`, which finds the
/// fragments; and `if fields.reason.is_empty() {` made `if false {`; each caught. In
/// `quotation_miss`: `!body.contains(w)` made `body.contains(w)`, and the arm naming the body
/// word holding a cut word made the arm of a word not in the text, and the search for the
/// missing word made to start from the end, each caught.
#[test]
fn judge_owes_a_quotation_of_the_body_and_a_reason_on_every_line() {
    let with = |quote, reason| findings(Role::Unit, &line("unrelated", "-", "none", quote, reason));
    assert!(with(QUOTE, "r").is_empty());
    // Across the body's line break, whatever whitespace the quotation puts between words.
    assert!(with("`##a-head` It serves the work of the   project.", "r").is_empty());
    assert!(with("", "r")[0].contains("has no quotation"));
    let not_in = "the quotation is not in the entry's own text";
    assert!(with("A head `##a-head` It serves the work of the world", "r")[0].contains(not_in));
    // Eight words that start inside `head` and end inside `project.`.
    assert!(with("ead `##a-head` It serves the work of the proj", "r")[0].contains(not_in));
    assert!(with("A head `##a-head` It serves the work", "r")[0]
        .contains("the quotation holds 7 words"));
    assert!(with(QUOTE, "")[0].contains("has no reason"));
    // The refusal says what keeps the words from being found, and from which line not to copy.
    let cut = &with("A head `##a-head` It serves the work of the project", "r")[0];
    assert!(
        cut.contains("its word `project` is part of the word `project.` there"),
        "{cut}"
    );
    assert!(cut.contains("its heading included, never from the line naming the entry"));
    assert!(
        with("A head `##a-head` It serves the work of the world", "r")[0]
            .contains("its word `world` is not in the text")
    );
    // Two words missing: the first is named.
    assert!(
        with("A head `##a-head` It serves the earth of the world", "r")[0]
            .contains("its word `earth` is not in the text")
    );
    assert!(with("head A `##a-head` It serves the work of the", "r")[0]
        .contains("each of its words is in the text, but not in this order"));
    let short = |quote| {
        judge(
            "r:1",
            "x@a@b",
            &plain(Role::Unit),
            &line("unrelated", "-", "none", quote, "r"),
            &["one-thread".to_string()],
            "### A head `##a-head`\n",
        )
    };
    assert!(short("### A head `##a-head`").is_empty());
    // As many words as the short body, the first a fragment of its first word.
    assert!(short("# A head `##a-head`")[0].contains(not_in));
    assert!(short("A head `##a-head`")[0].contains("the quotation holds 3 words"));
}

/// The claim: a seed, and an entry citing one, are never `unrelated`. Mutation checked: in
/// `judge`, `if verdict == "unrelated" && (entry.seed || entry.cites_seed) {` made
/// `if verdict == "unrelated" && entry.seed {`, which passes the citer; caught.
#[test]
fn judge_refuses_a_seed_or_its_citer_given_unrelated() {
    for (seed, cites_seed, what) in [(true, false, "is a seed"), (false, true, "cites a seed")] {
        let entry = Listed {
            role: Role::Issue,
            seed,
            cites_seed,
            changed: false,
        };
        let at = |verdict, action| {
            judge(
                "r:1",
                "x@a@b",
                &entry,
                &line(verdict, "-", action, QUOTE, "r"),
                &["one-thread".to_string()],
                BODY,
            )
        };
        assert!(at("unrelated", "none")[0].contains(&format!("x@a@b {what}, so it is never")));
        assert!(at("constrains", "none").is_empty());
    }
}

/// The claim: a line of `agents.txt` takes a seed mark, then a changed-since mark, each where it
/// applies, and no other word. Mutation checked: in `listed`, the arm
/// `[mark, CHANGED_MARK] => (Some(*mark), true),` removed, which refuses a seed that changed;
/// caught.
#[test]
fn a_listed_entry_takes_a_seed_mark_then_a_changed_since_mark() {
    let marked = |seed, cites_seed, changed| {
        Some(Listed {
            role: Role::Unit,
            seed,
            cites_seed,
            changed,
        })
    };
    assert_eq!(listed(Role::Unit, &[]), marked(false, false, false));
    assert_eq!(listed(Role::Unit, &["seed"]), marked(true, false, false));
    assert_eq!(
        listed(Role::Unit, &["cites-seed", "changed-since"]),
        marked(false, true, true)
    );
    assert_eq!(
        listed(Role::Unit, &["changed-since"]),
        marked(false, false, true)
    );
    assert_eq!(listed(Role::Unit, &["changed-since", "seed"]), None);
    assert_eq!(listed(Role::Unit, &["seed", "cites-seed"]), None);
    assert_eq!(listed(Role::Unit, &["other"]), None);
}

/// The claim: `work.txt` gives its subjects in its order, its `work` lines skipped, and refuses
/// any other line, a subject that is no id, a subject listed twice, a second `spec` line, a
/// second `since` line, and a `spec` line that is not a citation of three non-empty parts then
/// a path. Mutations checked, in `parse_work`: `if work.spec.is_some() {` made `if false {`;
/// `if work.since.is_some() {` made `if false {`; `c.split('@').count() == 3` made `true`;
/// `c.split('@').all(|part| !part.is_empty())` made `true`; `!path.is_empty()` made `true`;
/// each caught. Mutations checked earlier, in
/// `parse_work`: the arm `Some(s) if work.subjects.iter().any(|t| t == s) => {` made
/// `Some(s) if false => {`, which lists the subject twice; `Some(s) if
/// crate::model::table::is_entry_id(s) =>` made `Some(s) if true =>`; and
/// `if line.starts_with("work ") {` made `if line.starts_with("work") {`, which skips a line
/// `workers`; each caught.
#[test]
fn the_work_file_gives_each_subject_once_and_refuses_any_other_line() {
    assert_eq!(
        parse_work("work /a/draft.md\nsubject one-thread\nsubject two-thread\n")
            .map(|w| w.subjects),
        Ok(vec!["one-thread".to_string(), "two-thread".to_string()])
    );
    assert_eq!(
        parse_work("spec spec@plans@x /a.md\nspec spec@plans@y /b.md\n").err(),
        Some(":2: a second `spec` line".to_string())
    );
    assert_eq!(
        parse_work("since one\nsince two\n").err(),
        Some(":2: a second `since` line".to_string())
    );
    for malformed in [
        "spec x.md\n",
        "spec \n",
        "spec a@b /p.md\n",
        "spec a@@c /p.md\n",
        "spec a@b@c \n",
    ] {
        assert_eq!(
            parse_work(malformed).err(),
            Some(":1: not a line `spec <citation> <path>`".to_string()),
            "{malformed}"
        );
    }
    assert_eq!(
        parse_work("subject one-thread\nsubject one-thread\n").err(),
        Some(":2: the subject one-thread is listed twice".to_string())
    );
    for refused in [
        "subject Not_an_id\n",
        "subject one\n",
        "workers\n",
        "specs x.md\n",
    ] {
        assert_eq!(
            parse_work(refused).err(),
            Some(
                ":1: not a line `work <path>`, `subject <id>`, `spec <citation> <path>` or \
                 `since <subject>`"
                    .to_string()
            ),
            "{refused}"
        );
    }
}

/// The claim: the snapshot gives each entry its own text and its inbound list, read up to a
/// closing fence of the length that opened it, three backticks included, and refuses an entry
/// with one block or one cut short. Mutations checked, in `parse_snapshot`: `f.len() >= 3` made
/// `f.len() >= 4`, which refuses a fence of three; and `for _ in 0..2 {` made `for _ in 0..1 {`;
/// each caught.
#[test]
fn the_snapshot_gives_each_entry_its_two_blocks() {
    let text = "=== x@a@b\n\n```text\nx@a@b  docs/x.md:1\n\n````\nbody\n```\n\n```text\n\
                referenced by nothing\n```\n\n";
    let shown = parse_snapshot(text).expect("a snapshot");
    assert_eq!(
        (shown["x@a@b"].own.as_str(), shown["x@a@b"].inbound.as_str()),
        ("x@a@b  docs/x.md:1\n\n````\nbody", "referenced by nothing")
    );
    let one_block = "=== x@a@b\n\n```text\nown\n```\n\n=== y@a@b\n\n```text\nown\n```\n";
    assert!(parse_snapshot(one_block)
        .is_err_and(|e| e.contains("x@a@b does not open its two fenced blocks")));
    assert!(parse_snapshot("=== x@a@b\n\n```text\nown\n")
        .is_err_and(|e| e.contains("x@a@b is cut short")));
}

/// A report of `lines`, closed by `closing`.
fn report(lines: &str, closing: &str) -> String {
    format!("# The report of agent-1\n\nIntro.\n\n{lines}\n{closing}")
}

/// The snapshot of the entries `a@x@one` and `a@x@two`, each with `BODY`.
fn shown_ab() -> BTreeMap<String, Shown> {
    ["a@x@one", "a@x@two"]
        .map(|r| {
            (
                r.to_string(),
                Shown {
                    own: format!("{r}  docs/x.md:1\n\n{BODY}"),
                    inbound: "referenced by nothing".to_string(),
                },
            )
        })
        .into_iter()
        .collect()
}

/// A verdict line of `reference` that passes `judge`.
fn passing(reference: &str) -> String {
    format!(
        "- {reference} | verdict: unrelated | against: - | action: none | owner-question: | \
         quote: {QUOTE} | reason: r\n"
    )
}

/// The claim: a report's verdict lines end at the first of its two closing sections, in either
/// order, a list item under `## Met outside the task` ahead of `## Decided` read as no verdict;
/// both sections are owed; each entry given owes one verdict; a `graded above` line names an
/// entry given; and the first line that cannot be parsed is the `Err`, by its line. Mutations
/// checked: in `closing_heading`, which `judge_report` asks, `[DECIDED, MET_OUTSIDE]` made
/// `[DECIDED]`, which parses the list item and stops; in `judge_report`,
/// `for section in [DECIDED, MET_OUTSIDE] {` made `for section in [MET_OUTSIDE] {`, and
/// `closing_heading(l) == Some(section)` made `closing_heading(l).is_some()`, which takes either
/// section for the one owed; each caught.
#[test]
fn a_report_s_verdict_lines_end_at_either_closing_section_and_owe_both() {
    let listed: BTreeMap<String, Listed> = ["a@x@one", "a@x@two"]
        .map(|r| (r.to_string(), plain(Role::Unit)))
        .into_iter()
        .collect();
    let subjects = ["one-thread".to_string()];
    let judged = |text: &str| {
        judge_report(
            "agent-1/report.md",
            "agent-1",
            text,
            &listed,
            &subjects,
            &shown_ab(),
        )
    };
    let both = format!("{}{}", passing("a@x@one"), passing("a@x@two"));
    for closing in [
        "## Decided\n\n- a decision\n\n## Met outside the task\n\n- a thing met\n",
        "## Met outside the task\n\n- a thing met\n\n## Decided\n\n- a decision\n",
    ] {
        let (found, verdicts) = judged(&report(&both, closing)).expect("a report");
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(verdicts.len(), 2);
    }
    let (found, _) = judged(&report(&both, "## Met outside the task\n")).expect("a report");
    assert_eq!(
        found,
        [
            "agent-1/report.md  no section `## Decided`: close the report with `## Decided` then \
          `## Met outside the task`, each empty where there is nothing"
        ]
    );
    let lines = format!(
        "{}{}- a@x@two | graded above\n- a@x@three | graded above\n",
        passing("a@x@one"),
        passing("a@x@one")
    );
    let closing = "## Decided\n\n## Met outside the task\n";
    let (found, _) = judged(&report(&lines, closing)).expect("a report");
    assert_eq!(
        found,
        [
            "agent-1/report.md:8  a@x@three is not an entry of agent-1",
            "agent-1/report.md  a@x@one is given 2 verdicts",
            "agent-1/report.md  a@x@two is given to agent-1 and has no verdict",
        ]
    );
    let broken = format!("{}- a@x@two | nonsense\n", passing("a@x@one"));
    assert_eq!(
        judged(&report(&broken, closing)).err(),
        Some("agent-1/report.md:6".to_string())
    );
}

/// The claim: each subject's verdict file holds exactly the verdicts but `unrelated` whose
/// `against` names it, once where it names it twice, the act verdicts first, each with its
/// `===` line, carrying the changed-since mark, its agent's verdict line, and, for an act
/// verdict, its entry's own text and its inbound list fenced; a subject no verdict names gets
/// its heading and its two part headings alone; `generated-lines.md` holds exactly the entries
/// given a verdict other than `unrelated`, `-` included, in the order of `agents.txt`; and the
/// counts, of verdicts and of act verdicts, are those of the files. Mutations checked, in
/// `outputs`: `if verdict.verdict == "unrelated" {` made `if false {`;
/// `files.iter_mut().find(|f| &f.subject == subject)` made `files.iter_mut().find(|_| true)`;
/// `for (agent, reference) in order {` made `for (agent, reference) in given.keys() {`, which
/// sorts `agent-10` before `agent-2`; `if changed {` made `if false {`;
/// `if named.contains(&subject.as_str()) {` made `if false {`; `file.count += 1;` made
/// `file.count += 0;`; and `file.acts += 1;` made `file.acts += 0;`; each caught.
#[test]
fn the_outputs_hold_each_subject_s_verdicts_and_the_generated_lines() {
    let entries = [
        ("agent-2", "d@x@one", "constrains", "a-thread", "respect"),
        (
            "agent-2",
            "d@x@two",
            "conflicts",
            "a-thread, b-thread",
            "check-reversal",
        ),
        ("agent-2", "t@x@wire", "constrains", "-", "none"),
        ("agent-10", "d@x@three", "unrelated", "a-thread", "none"),
        (
            "agent-10",
            "i@x@issue",
            "closes",
            "b-thread, b-thread",
            "close-with-the-work",
        ),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(a, r, ..)| (a.to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (agent, reference, verdict, against, action) in entries {
        let mut entry = plain(Role::Unit);
        entry.changed = reference == "i@x@issue";
        agents
            .entry(agent.to_string())
            .or_default()
            .insert(reference.to_string(), entry);
        given.insert(
            (agent.to_string(), reference.to_string()),
            line(verdict, against, action, QUOTE, "r"),
        );
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\n## A HEADING OF {reference}"),
                inbound: format!("referenced at:\n  docs/{reference}.md:3"),
            },
        );
    }
    let work = Work {
        subjects: ["a-thread", "b-thread", "c-thread"]
            .map(String::from)
            .to_vec(),
        ..Work::default()
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let file = |name: &str| {
        out.files
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("no {name}"))
    };
    let headed = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("=== "))
            .map(String::from)
            .collect()
    };
    let a = file("verdicts-a-thread.md");
    // The act verdict `d@x@two` first, then the light `d@x@one`.
    assert_eq!(headed(a), ["d@x@two", "d@x@one"], "{a}");
    let b = file("verdicts-b-thread.md");
    assert_eq!(headed(b), ["d@x@two", "i@x@issue  changed-since"], "{b}");
    assert_eq!(
        file("verdicts-c-thread.md"),
        "# The verdicts against `c-thread`\n\n## Act verdicts\n\n## Light verdicts\n"
    );
    assert!(
        b.contains(&format!(
            "agent-2: verdict: conflicts | against: a-thread, b-thread | action: \
             check-reversal | owner-question: | quote: {QUOTE} | reason: r\n\n```text\n\
             d@x@two  docs/x.md:1\n\n## A HEADING OF d@x@two\n```\n\n```text\n\
             referenced at:\n  docs/d@x@two.md:3\n```\n"
        )),
        "{b}"
    );
    assert_eq!(
        file("generated-lines.md"),
        "- `d@x@one`: constrains, respect.\n- `d@x@two`: conflicts, check-reversal.\n\
         - `t@x@wire`: constrains, none.\n- `i@x@issue`: closes, close-with-the-work.\n"
    );
    assert_eq!(
        out.counts,
        [
            ("a-thread".to_string(), 2, 1),
            ("b-thread".to_string(), 2, 2),
            ("c-thread".to_string(), 0, 0)
        ]
    );
    assert_eq!((out.lines, out.files.len(), out.gaps), (4, 4, None));
}

/// The claim: a report's closing text starts at the first line that is a closing heading once
/// its trailing whitespace is trimmed, `## Decided  ` and a CRLF line end included, and never
/// at an indented one, which is no heading; it runs to the report's end, its trailing
/// whitespace trimmed; and a report with no closing heading has none. Mutations checked, in
/// `closing_heading`: `line.trim_end()` made `line.trim_end_matches('\n')`, which misses
/// both the trailing spaces and the CRLF, and made `line.trim()`, which takes the indented
/// line; each caught.
#[test]
fn the_closing_text_starts_at_the_first_closing_heading_its_trailing_spaces_trimmed() {
    assert_eq!(
        closing_text("- a | b\n   ## Decided\n## Decided  \n\n- d\n## Met outside the task\n\n"),
        "## Decided  \n\n- d\n## Met outside the task"
    );
    assert_eq!(
        closing_text("- a | b\r\n## Met outside the task\r\n\r\n- m\r\n## Decided\r\n"),
        "## Met outside the task\r\n\r\n- m\r\n## Decided"
    );
    assert_eq!(closing_text("- a | b\n## Decided later\n"), "");
}

/// The claim: `closing-sections.md` holds, under its title, every agent of `agents.txt` once,
/// in its order, `agent-2` before `agent-10`, each at its first line there, its lines apart, with its report's
/// text from its first closing section, whichever comes first, to its end, fenced longer than
/// any fence it holds; and an agent whose sections are empty is listed with them empty.
/// Mutations checked, in `closing_sections`:
/// `for (agent, _) in order {` made `for (agent, _) in &order[..order.len() - 1] {`, which
/// skips the last agent; and made `for (agent, _) in closing.iter() {`, which sorts `agent-10`
/// before `agent-2`; and `if reports.contains(&agent.as_str()) {` made
/// `if reports.last() == Some(&agent.as_str()) {`, which lists an agent twice where its lines
/// are apart; each caught.
#[test]
fn the_closing_sections_hold_every_report_s_sections_in_the_order_of_the_list() {
    let names: Vec<String> = (1..=11).map(|n| format!("agent-{n}")).collect();
    // agent-2 grades two entries, so it has two lines in `agents.txt`, apart.
    let mut order: Vec<(String, String)> = names
        .iter()
        .map(|a| (a.clone(), format!("d@x@{a}")))
        .collect();
    // Its second line after agent-3's, so its two lines are not adjacent.
    order.insert(3, ("agent-2".to_string(), "d@x@second".to_string()));
    let empty = "## Decided\n\n## Met outside the task\n";
    let closing: BTreeMap<String, String> = names
        .iter()
        .map(|a| {
            let sections = match a.as_str() {
                "agent-3" => empty.to_string(),
                "agent-5" => format!(
                    "## Met outside the task\n\n- met, run as\n\n```sh\nklarch check\n```\n\n\
                     ## Decided\n\n- decided by {a}\n"
                ),
                _ => format!(
                    "## Decided\n\n- decided by {a}\n\n## Met outside the task\n\n- met by {a}\n"
                ),
            };
            let text = report(&passing(&format!("d@x@{a}")), &sections);
            (a.clone(), closing_text(&text).to_string())
        })
        .collect();
    let (text, reports) = closing_sections(&order, &closing);
    assert_eq!(reports, 11);
    let headed: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(headed, names, "{text}");
    assert!(
        text.starts_with(
            "# The closing sections of the searchers' reports\n\n=== agent-1\n\n```text\n\
             ## Decided\n\n- decided by agent-1\n\n## Met outside the task\n\n\
             - met by agent-1\n```\n\n=== agent-2\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n=== agent-3\n\n```text\n## Decided\n\n## Met outside the task\n```\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "\n=== agent-5\n\n````text\n## Met outside the task\n\n- met, run as\n\n\
             ```sh\nklarch check\n```\n\n## Decided\n\n- decided by agent-5\n````\n"
        ),
        "{text}"
    );
    assert!(text.ends_with("- met by agent-11\n```\n"), "{text}");
}

/// The claim: a verdict file holds, under `## Act verdicts`, every act verdict, in the order of
/// `agents.txt`, each with its fenced text and inbound list, then, under `## Light verdicts`,
/// every light verdict as its `===` line, its changed-since mark included, and its verdict line
/// with its quotation and its reason, with no fence; one verdict of each row of the spec's
/// mapping table, `constrains` and `touches` with `respect` and `none` light where they hold no
/// owner-question and act where they hold one. Mutations checked, in `is_act`:
/// `matches!(verdict.verdict.as_str(), "constrains" | "touches")` made
/// `matches!(verdict.verdict.as_str(), "constrains" | "touches" | "worsens")`, which classes
/// `worsens` as light; and `&& verdict.owner_question.is_empty())` made `)`, which ignores the
/// owner-question; each caught.
#[test]
fn a_verdict_file_holds_its_act_verdicts_whole_then_its_light_verdicts_as_lines() {
    // (reference, verdict, action, owner-question, act)
    let entries = [
        ("x@x@light-c", "constrains", "respect", "", false),
        ("x@x@act-w", "worsens", "none", "", true),
        ("x@x@light-t", "touches", "none", "", false),
        ("x@x@act-c", "conflicts", "check-reversal", "", true),
        ("x@x@act-q", "constrains", "none", "Which reading?", true),
        ("x@x@act-b", "brings-back", "new-argument-needed", "", true),
        ("x@x@light-n", "constrains", "none", "", false),
        ("x@x@act-x", "closes", "close-with-the-work", "", true),
        ("x@x@act-d", "depends-on", "rule-before-work", "", true),
        ("x@x@light-r", "touches", "respect", "", false),
        ("x@x@act-f", "fires", "rule-before-work", "", true),
        ("x@x@act-t", "trigger-met", "rule-before-work", "", true),
        ("x@x@act-g", "conflicts", "goal-setting", "", true),
        ("x@x@none", "unrelated", "none", "", false),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(r, ..)| ("agent-1".to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (reference, verdict, action, question, _) in entries {
        let mut entry = plain(Role::Unit);
        entry.changed = reference == "x@x@light-t";
        agents
            .entry("agent-1".to_string())
            .or_default()
            .insert(reference.to_string(), entry);
        let mut fields = line(verdict, "a-thread", action, QUOTE, "the reason");
        fields.owner_question = question.to_string();
        given.insert(("agent-1".to_string(), reference.to_string()), fields);
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\nThe text of {reference}"),
                inbound: "referenced by nothing".to_string(),
            },
        );
    }
    let work = Work {
        subjects: vec!["a-thread".to_string()],
        ..Work::default()
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let text = &out
        .files
        .iter()
        .find(|(n, _)| n == "verdicts-a-thread.md")
        .expect("the verdict file")
        .1;
    let (act, light) = text
        .split_once("\n## Light verdicts\n")
        .unwrap_or_else(|| panic!("no light part: {text}"));
    let (title, act) = act
        .split_once("\n## Act verdicts\n")
        .unwrap_or_else(|| panic!("no act part: {text}"));
    assert_eq!(title, "# The verdicts against `a-thread`\n");
    let headed = |part: &str| -> Vec<String> {
        part.lines()
            .filter_map(|l| l.strip_prefix("=== "))
            .map(String::from)
            .collect()
    };
    let want = |is_act: bool| -> Vec<String> {
        entries
            .iter()
            .filter(|e| e.4 == is_act && e.1 != "unrelated")
            .map(|e| match e.0 {
                "x@x@light-t" => format!("{}  {CHANGED_MARK}", e.0),
                r => r.to_string(),
            })
            .collect()
    };
    assert_eq!(headed(act), want(true), "{text}");
    assert_eq!(headed(light), want(false), "{text}");
    for (reference, ..) in entries.iter().filter(|e| e.4) {
        assert!(
            act.contains(&format!(
                "```text\n{reference}  docs/x.md:1\n\nThe text of {reference}\n```\n\n\
                 ```text\nreferenced by nothing\n```\n"
            )),
            "{reference}: {act}"
        );
    }
    assert!(
        !light.contains("```") && !light.contains("The text of"),
        "{light}"
    );
    assert!(
        light.contains(&format!(
            "\n=== x@x@light-t  {CHANGED_MARK}\nagent-1: verdict: touches | against: a-thread | \
             action: none | owner-question: | quote: {QUOTE} | reason: the reason\n"
        )),
        "{light}"
    );
    assert_eq!(out.counts, [("a-thread".to_string(), 13, 9)]);
}

/// The claim: at a design audit, `gaps.md` holds exactly the verdicts but `constrains` and
/// `unrelated`, whatever their `against`, `-` and a subject named twice included, each once,
/// in the order of `agents.txt`; `fit-lines.md` holds the generated lines under one line
/// citing the plan document whole and naming the commit by its subject; no
/// `generated-lines.md` is written; and the verdict files are as outside an audit. Mutations
/// checked, in `outputs`: `if verdict.verdict != "constrains" {` made `if true {`, and made
/// `if verdict.verdict == "conflicts" {`; `match &work.spec {` made to take the arm of a run
/// outside an audit; the fit lines' heading made to leave out `{since}`; and
/// `gap_count += 1;` made `gap_count += 0;`; each caught.
#[test]
fn an_audit_s_outputs_hold_its_gaps_and_its_fit_lines() {
    let entries = [
        ("agent-1", "d@x@one", "constrains", "spec-audit", "respect"),
        (
            "agent-1",
            "d@x@two",
            "conflicts",
            "spec-audit",
            "check-reversal",
        ),
        (
            "agent-1",
            "t@x@wire",
            "fires",
            "spec-audit, spec-audit",
            "rule-before-work",
        ),
        ("agent-2", "d@x@three", "unrelated", "-", "none"),
        ("agent-2", "i@x@issue", "touches", "spec-audit", "none"),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(a, r, ..)| (a.to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (agent, reference, verdict, against, action) in entries {
        agents
            .entry(agent.to_string())
            .or_default()
            .insert(reference.to_string(), plain(Role::Unit));
        given.insert(
            (agent.to_string(), reference.to_string()),
            line(verdict, against, action, QUOTE, "r"),
        );
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\nThe text of {reference}"),
                inbound: "referenced by nothing".to_string(),
            },
        );
    }
    let work = Work {
        subjects: vec!["spec-audit".to_string()],
        spec: Some("spec@plans@a-spec".to_string()),
        since: Some("[query] The last change".to_string()),
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let names: Vec<&str> = out.files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        ["verdicts-spec-audit.md", "gaps.md", "fit-lines.md"],
        "no generated-lines.md at an audit"
    );
    let file = |name: &str| &out.files.iter().find(|(n, _)| n == name).expect(name).1;
    let gaps: Vec<&str> = file("gaps.md")
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(gaps, ["d@x@two", "t@x@wire", "i@x@issue"]);
    assert!(file("gaps.md").contains("The text of t@x@wire"));
    // `i@x@issue`, `touches, none`, is a light verdict, whole in `gaps.md` all the same.
    assert!(file("gaps.md").contains("The text of i@x@issue"));
    assert_eq!(
        file("fit-lines.md"),
        "The fit of `spec@plans@a-spec` to the record, since the commit \
         \"[query] The last change\":\n\n\
         - `d@x@one`: constrains, respect.\n- `d@x@two`: conflicts, check-reversal.\n\
         - `t@x@wire`: fires, rule-before-work.\n- `i@x@issue`: touches, none.\n"
    );
    assert_eq!((out.lines, out.gaps), (4, Some(3)));
    let without_since = Work {
        since: None,
        ..work
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &without_since,
        &Searched::default(),
    );
    let fit = &out
        .files
        .iter()
        .find(|(n, _)| n == "fit-lines.md")
        .expect("fit lines")
        .1;
    assert!(
        fit.starts_with("The fit of `spec@plans@a-spec` to the record:\n\n"),
        "{fit}"
    );
}

/// The claim: `write_all` writes every file, or, where a write fails, leaves none of those it
/// wrote. The write is made to fail by a name under a directory that does not exist. Mutation
/// checked: in `write_all`, `for (written, _) in &files[..=n] {` made
/// `for (written, _) in &files[..0] {`, which leaves the first file; caught.
#[test]
fn write_all_writes_every_file_or_leaves_none() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-worklist-write-all-").expect("a scratch directory");
    let dir = scratch.path();
    let files = |second: &str| {
        vec![
            ("first.md".to_string(), "one".to_string()),
            (second.to_string(), "two".to_string()),
        ]
    };
    assert_eq!(write_all(dir, &files("second.md")), Ok(()));
    assert_eq!(
        std::fs::read_to_string(dir.join("second.md"))
            .as_deref()
            .ok(),
        Some("two")
    );
    std::fs::remove_file(dir.join("first.md")).expect("the first file removed");
    let failed = write_all(dir, &files("missing/second.md"));
    assert!(
        failed
            .as_ref()
            .is_err_and(|e| e.contains("missing/second.md")),
        "{failed:?}"
    );
    assert!(!dir.join("first.md").exists());
}

/// The claim: the generated lines, and at an audit the fit lines, mark the line of each seed and
/// each pull-in the snapshot lists, a seed that is also a pull-in as a seed, and no other line.
/// Mutation checked: in `outputs`, `if searched.seeds.contains(reference) {` made `if false {`,
/// which marks the seed that is also pulled in as a pull-in and the other seed as nothing; caught.
#[test]
fn the_lines_mark_each_seed_and_each_pull_in() {
    let entries = ["d@x@one", "d@x@two", "d@x@three", "d@x@four"];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|r| ("agent-1".to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for reference in entries {
        agents
            .entry("agent-1".to_string())
            .or_default()
            .insert(reference.to_string(), plain(Role::Unit));
        given.insert(
            ("agent-1".to_string(), reference.to_string()),
            line("constrains", "a-thread", "respect", QUOTE, "r"),
        );
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\nx"),
                inbound: String::new(),
            },
        );
    }
    let searched = Searched {
        seeds: vec!["d@x@one".to_string(), "d@x@three".to_string()],
        pull_ins: vec!["d@x@two".to_string(), "d@x@three".to_string()],
        ..Searched::default()
    };
    let work = Work {
        subjects: vec!["a-thread".to_string()],
        ..Work::default()
    };
    let expected = "- `d@x@one` (seed): constrains, respect.\n\
                    - `d@x@two` (pull-in): constrains, respect.\n\
                    - `d@x@three` (seed): constrains, respect.\n\
                    - `d@x@four`: constrains, respect.\n";
    let out = outputs(&order, &agents, &given, &snapshot, &work, &searched);
    let generated = out
        .files
        .iter()
        .find(|(n, _)| n == GENERATED_LINES_FILE)
        .expect("the generated lines");
    assert_eq!(generated.1, expected);
    let audit = Work {
        spec: Some("spec@plans@a-spec".to_string()),
        ..work
    };
    let out = outputs(&order, &agents, &given, &snapshot, &audit, &searched);
    let fit = out
        .files
        .iter()
        .find(|(n, _)| n == FIT_LINES_FILE)
        .expect("the fit lines");
    assert!(fit.1.ends_with(expected), "{}", fit.1);
}

/// The claim: the snapshot's account of the search reads back as written, the entries after it
/// unread, and a line of another shape before the first entry is refused. Mutation checked: in
/// `parse_searched`, `if line.starts_with("=== ") { break; }` made to `continue`, which reads a
/// line of an entry's block as a line of the account and refuses it; caught.
#[test]
fn the_snapshot_s_account_of_the_search_reads_back_and_refuses_another_line() {
    let searched = Searched {
        planned: vec!["crates/a/src/lib.rs".to_string()],
        components: vec!["a".to_string()],
        seeds: vec!["design@a@one".to_string()],
        pull_ins: vec!["issue@a@two".to_string()],
        selected: vec!["design@a@one".to_string(), "issue@a@two".to_string()],
    };
    let text = format!(
        "{}=== design@a@one\n\n```text\nseed x\n```\n\n```text\n```\n",
        searched_text(&searched)
    );
    assert_eq!(parse_searched(&text), Ok(searched));
    assert_eq!(
        parse_searched("seeds design@a@one\n=== design@a@one\n"),
        Err(
            ":1: not a line `planned`, `component`, `seed`, `pull-in` or `selected` followed by \
             its item"
                .to_string()
        )
    );
}

/// The claim: a planned file touches the deepest Component holding it and every Component
/// enclosing that one, the root included; a file under no other Component touches the root
/// alone; a Component named touches itself alone. Mutation checked: in `touched_components`,
/// `.filter(|c| deepest.path.starts_with(&c.path))` made `.filter(|c| c.path == deepest.path)`,
/// which keeps the deepest alone; caught.
#[test]
fn a_planned_file_touches_its_deepest_component_and_every_one_enclosing_it() {
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
         components = [\"parts/outer\", \"parts/outer/inner\", \"other\"]\n\n\
         [agents]\nharness = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n",
    )
    .expect("a declaration");
    let components = manifest.components();
    let names = |planned: &[&str], named: &[&str]| -> Vec<String> {
        let planned: Vec<PathBuf> = planned.iter().map(PathBuf::from).collect();
        let named: Vec<String> = named.iter().map(|s| s.to_string()).collect();
        touched_components(&components, &planned, &named)
            .into_iter()
            .collect()
    };
    assert_eq!(
        names(&["parts/outer/inner/src/new.rs"], &[]),
        ["a-project", "inner", "outer"]
    );
    assert_eq!(names(&["README.md"], &[]), ["a-project"]);
    assert_eq!(names(&[], &["inner"]), ["inner"]);
}

/// An issue, a tripwire, a head, a goal and a rule, each with what the title listing reads of it,
/// in a project of `table_of`'s manifest. The tripwire's clauses are lines of one paragraph, as the
/// tripwire standard writes them; a trigger wraps onto a line opening `#<id>`, which is no heading.
fn titled_graph() -> Graph {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## A subject\n\n### A head `##a-head`\n\nIts argument.\n",
        ),
        ("docs/goals.md", "# Goals\n\n## A goal `##a-goal`\n\nx\n"),
        (
            "docs/tripwires.md",
            "# Tripwires\n\n## Guarding the head `##a-wire`\n\n**Fires when:** a first line\n\
             and a second.\n**Response:** a response.\n**Watches until:** x.\n",
        ),
        (
            "docs/open-issues/by-subsection.md",
            "---\nkind: deferred\n---\n# By subsection\n\n## Summary\n\n\
             ```text\n### Re-entry point\nfenced\n```\n\n## Details\n\n\
             ### Trigger\n\nThe trigger\n#a-thread whole.\n\n\
             ### Re-entry point\n\nThe point.\n\n### Why it matters\n\nx\n",
        ),
        (
            "docs/open-issues/by-short-subsection.md",
            "---\nkind: todo\n---\n# By short subsection\n\n## Details\n\n### Re-entry\n\n\
             The short one.\n",
        ),
        (
            "docs/open-issues/by-paragraph.md",
            "---\nkind: todo\n---\n# By paragraph\n\n## Details\n\nRe-entry point: the next\n\
             change.\n### Why it matters\nAnother paragraph.\n",
        ),
        (
            "docs/open-issues/by-the-point.md",
            "---\nkind: design\n---\n# By the point\n\n## Details\n\nx\n\n\
             The re-entry point: a discussion.\n",
        ),
        (
            "docs/open-issues/by-a-bold-point.md",
            "---\nkind: design\n---\n# By a bold point\n\n## Details\n\nx\n\n\
             **The re-entry point**: the next audit.\n",
        ),
        (
            "docs/open-issues/by-its-point.md",
            "---\nkind: design\n---\n# By its point\n\n## Details\n\nx\n\n\
             The issue waits. Its Re-entry point is the next change\nof the parser.\n",
        ),
        (
            "docs/open-issues/by-a-later-label.md",
            "---\nkind: design\n---\n# By a later label\n\n## Summary\n\n\
             A summary that names a re-entry point in passing.\n\n## Details\n\n\
             Re-entry point: the next\nrelease.\n",
        ),
        (
            "docs/open-issues/by-a-bold-label.md",
            "---\nkind: design\n---\n# By a bold label\n\n## Details\n\nx\n\n\
             **Re-entry point:** the next pass.\n",
        ),
        (
            "docs/open-issues/by-a-lower-case-label.md",
            "---\nkind: design\n---\n# By a lower-case label\n\n## Details\n\n\
             re-entry point: the next tag.\n",
        ),
        (
            "docs/open-issues/by-label-words-with-no-colon.md",
            "---\nkind: design\n---\n# By label words with no colon\n\n## Details\n\n\
             The re-entry point is met by later work.\n\nNothing else.\n",
        ),
        (
            "docs/open-issues/by-two-labels.md",
            "---\nkind: design\n---\n# By two labels\n\n## Details\n\n\
             Re-entry point: the first.\n\nRe-entry point: the second.\n",
        ),
        (
            "docs/open-issues/by-a-label-alone.md",
            "---\nkind: design\n---\n# By a label alone\n\n## Summary\n\n\
             A summary that names a re-entry point in passing.\n\n## Details\n\n\
             Re-entry point:\n\n- the next release.\n",
        ),
        (
            "docs/open-issues/by-a-label-alone-at-the-end.md",
            "---\nkind: design\n---\n# By a label alone at the end\n\n## Details\n\n\
             x\n\n**Re-entry point:**\n",
        ),
        ("notes/rules.md", "# Rules\n\n## A rule `##a-rule`\n\nx\n"),
    ]);
    graph::graph(&model, &anchors, &entities, "cargo klarch")
}

/// The line `titles::line` writes for the entry of `g` whose reference is `reference`.
fn title_line(g: &Graph, reference: &str) -> String {
    let entry = g
        .entries
        .iter()
        .find(|e| e.reference() == reference)
        .expect("the entry");
    super::titles::line(entry)
}

/// The claim: the listing gives each entry's title; an issue's trigger, a wrapped line opening
/// `#<id>` kept in it, and its re-entry point from either subsection, in any case, or else from
/// a paragraph: one that opens with a label, `Re-entry point:`, `The re-entry point:` or
/// `**The re-entry point**:`, the label dropped, or else the first that names one in any case, as
/// `Its Re-entry point is` within a paragraph does, each paragraph ending
/// at a heading; a heading in a fenced block read as none; and a tripwire's firing clause up to its
/// next bold label, each its lines joined. Mutations checked, each caught: in `marked`,
/// `} else if is_atx_heading(l) {` made `} else if l.starts_with('#') {`, which cuts the trigger at
/// `#a-thread`, and `let kind = if fenced {` made `let kind = if false {`, which reads the fenced
/// heading as the re-entry point; in `line`, `.or_else(|| re_entry_paragraph(body))` removed;
/// `const RE_ENTRY: [&str; 2] = ["Re-entry", "Re-entry point"];` made
/// `const RE_ENTRY: [&str; 1] = ["Re-entry point"];`, which misses the short subsection; in
/// `re_entry_paragraph`, `p.replace("**", "").to_lowercase()` made `p.clone()`, which misses
/// the phrase in another case; in `label_dropped`, `.or_else(|| after.strip_prefix("**:"))`
/// removed, which keeps `**The re-entry point**:`; `RE_ENTRY_LABELS` made
/// `[&str; 1] = ["Re-entry point"]`, which keeps `The re-entry point:`; in `paragraphs`,
/// `if kind == Kind::Prose && !l.trim().is_empty() {` made
/// `if kind != Kind::Fenced && !l.trim().is_empty() {`, which runs a paragraph on past its
/// heading; and in `firing_clause`, `|| (n > 0 && opens_a_bold_label(l))` removed, which takes the
/// response and the horizon into the firing clause.
#[test]
fn the_title_listing_gives_each_issue_s_trigger_and_re_entry_point_and_each_firing_clause() {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-subsection"),
        "- issue@a-project@by-subsection  By subsection\n  Trigger: The trigger #a-thread whole.\n  \
         Re-entry point: The point.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-short-subsection"),
        "- issue@a-project@by-short-subsection  By short subsection\n  Re-entry point: The \
         short one.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-paragraph"),
        "- issue@a-project@by-paragraph  By paragraph\n  Re-entry point: the next change.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-the-point"),
        "- issue@a-project@by-the-point  By the point\n  Re-entry point: a discussion.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-bold-point"),
        "- issue@a-project@by-a-bold-point  By a bold point\n  Re-entry point: the next audit.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-its-point"),
        "- issue@a-project@by-its-point  By its point\n  Re-entry point: The issue waits. Its \
         Re-entry point is the next change of the parser.\n"
    );
    assert_eq!(
        listed("tripwire@a-project@a-wire"),
        "- tripwire@a-project@a-wire  Guarding the head\n  Fires when: a first line and a \
         second.\n"
    );
    assert_eq!(
        listed("design@a-project@a-head"),
        "- design@a-project@a-head  A head\n"
    );
}

/// The claim: where an issue states its re-entry point in a paragraph that opens with its label,
/// the listing gives that paragraph, though an earlier paragraph names a re-entry point in
/// passing; and it drops the label bold too, `**Re-entry point:**`. Mutations checked, each caught:
/// in `re_entry_paragraph`, `.find_map(|(n, p)| label_dropped(p).map(|rest| (n, rest.trim())));`
/// made `.find_map(|_| None::<(usize, &str)>);`, which takes the summary that names the phrase in
/// passing; and in `label_dropped`,
/// `.strip_prefix(":**")` made `.strip_prefix(":**X")`, which keeps the bold label.
#[test]
fn the_title_listing_prefers_a_labelled_re_entry_paragraph_and_drops_a_bold_label() {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-a-later-label"),
        "- issue@a-project@by-a-later-label  By a later label\n  Re-entry point: the next \
         release.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-bold-label"),
        "- issue@a-project@by-a-bold-label  By a bold label\n  Re-entry point: the next pass.\n"
    );
}

/// The claim: a label is read in any case, and only with its colon, so a paragraph that opens with
/// the label's words and no colon falls to the fallback, whole; the first labelled paragraph wins
/// over a later one; and a label that stands alone gives the paragraph after it, or no re-entry
/// point where none follows. Mutations checked, each caught: in `label_dropped`,
/// `.filter(|words| words.eq_ignore_ascii_case(label))` made
/// `.filter(|words| *words == *label)`, which misses the lower-case label, and
/// `after.strip_prefix(':')` made `Some(after.strip_prefix(':').unwrap_or(after))`, which reads
/// the label's words with no colon as a label; and in `re_entry_paragraph`, `.rev()` added after
/// `.enumerate()`, which takes the second label, and
/// `Some((n, "")) => found.get(n + 1)?.clone(),` made `Some((_, "")) => return None,`, which
/// lists no point for the label alone.
#[test]
fn the_title_listing_reads_a_label_in_any_case_with_its_colon_the_first_and_one_alone_before_its_text(
) {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-a-lower-case-label"),
        "- issue@a-project@by-a-lower-case-label  By a lower-case label\n  Re-entry point: the \
         next tag.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-label-words-with-no-colon"),
        "- issue@a-project@by-label-words-with-no-colon  By label words with no colon\n  \
         Re-entry point: The re-entry point is met by later work.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-two-labels"),
        "- issue@a-project@by-two-labels  By two labels\n  Re-entry point: the first.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-label-alone"),
        "- issue@a-project@by-a-label-alone  By a label alone\n  Re-entry point: - the next \
         release.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-label-alone-at-the-end"),
        "- issue@a-project@by-a-label-alone-at-the-end  By a label alone at the end\n"
    );
}

/// The claim: over the project of `crate::selection::tests`, the listing numbers the seeds; it
/// gives each entry the search reads its title and the numbers of the seeds that select it, two
/// where two do, and `in scope` for a principle the Components select; it lists every other entry
/// apart; a goal is listed as a seed alone; and within a search unit the heads come first, then
/// the principles, the `rejected` entries, the issues and the tripwires. Mutations checked, each
/// caught: in `listing`, `.filter(|&&seed| seed != i)` made `.filter(|_| true)`, which marks a seed
/// by its own number; `&|i| !read(i),` made `&|_| true,`, which lists a read entry twice; and the
/// push of `in scope` removed; in `section`, `graph.entries[i].role != Role::Goal && held(i)` made
/// `held(i)`, which lists the goal, and `order.sort_by_key(|&i| graph.entries[i].role);` made
/// `order.sort_by_key(|&i| i);`; and in `select` of `path@query@src/selection.rs`,
/// `through.entry(i).or_default().insert(seed);` made
/// `through.entry(i).or_insert_with(|| [seed].into());`, which names the first seed alone.
#[test]
fn the_title_listing_marks_what_each_seed_selects() {
    let g = crate::selection::tests::project();
    let seeds = [
        "goal@a-goal",
        "design@a-project@head-a",
        "design@a-project@head-b",
    ];
    let selected = crate::selection::tests::selected(&g, &seeds, &[], &[]);
    let scope = Scope {
        seeds: (0..g.entries.len())
            .filter(|&i| seeds.contains(&g.entries[i].reference().as_str()))
            .collect(),
        pull_ins: BTreeSet::new(),
        planned: vec![PathBuf::from("docs/design.md")],
        touched: ["a-project".to_string()].into(),
        audit: None,
        selected,
    };
    let text = super::titles::listing(&g, &scope);
    let (opening, lists) = text.split_once("## The seeds\n\n").expect("the seeds");
    assert!(
        opening.starts_with(
            "# The titles of the record\n\nThe planned files:\n\n- docs/design.md\n\n\
             The Components the work touches: a-project.\n\n"
        ),
        "{opening}"
    );
    assert_eq!(
        lists,
        "1. design@a-project@head-a  Head a  [2]\n\
         2. design@a-project@head-b  Head b  [1]\n\
         3. goal@a-goal  A goal  [in scope]\n\n\
         ## The entries the search reads\n\n\
         ### a-project\n\n\
         - design@a-project@head-c  Head c  [2]\n\
         - principle@every-component  Everywhere  [in scope]\n\
         - rejected@a-project@lost-shape  A lost shape  [1, 2]\n\
         - tripwire@a-project@on-a  Guarding `design@a-project@head-a`  [1, 2]\n\n\
         ### outer\n\n\
         - issue@outer@on-b  An issue  [1, 2]\n\n\
         ## The entries the search does not read\n\n\
         ### a-project\n\n\
         - design@a-project@head-d  Head d\n\
         - principle@of-inner  Of inner\n\
         - principle@of-other  Of other\n\
         - issue@a-project@on-d  An issue\n\n\
         ### notes\n\n\
         - rule@notes@a-rule  A rule\n\
         - rule@notes@another-rule  Another rule\n\n"
    );
    // A goal that is no seed is listed nowhere, though every search reads it.
    let no_goal = Scope {
        seeds: scope
            .seeds
            .iter()
            .copied()
            .filter(|&i| g.entries[i].role != Role::Goal)
            .collect(),
        selected: crate::selection::tests::selected(&g, &seeds[1..], &[], &[]),
        ..scope
    };
    let text = super::titles::listing(&g, &no_goal);
    assert!(!text.contains("goal@"), "{text}");
}

/// The claim: an entry a seed selects that the search also reads whatever the seeds, as a rule of a
/// register read whole for a touched Component is, shows the seed's number and `in scope` both, so
/// the reviewer does not take it for an entry the search loses with that seed. Mutation checked,
/// caught: in `listing`, `if scope.selected.in_scope.contains(&i) {` made
/// `if scope.selected.in_scope.contains(&i) && by.is_empty() {`.
#[test]
fn the_title_listing_marks_in_scope_beside_a_seed_s_number() {
    let g = crate::selection::tests::project();
    let seeds = ["design@a-project@head-a", "design@a-project@head-d"];
    let selected = crate::selection::tests::selected(&g, &seeds, &[], &["inner"]);
    let scope = Scope {
        seeds: (0..g.entries.len())
            .filter(|&i| seeds.contains(&g.entries[i].reference().as_str()))
            .collect(),
        pull_ins: BTreeSet::new(),
        planned: Vec::new(),
        touched: ["inner".to_string()].into(),
        audit: None,
        selected,
    };
    let text = super::titles::listing(&g, &scope);
    assert!(
        text.contains("\n- rule@notes@a-rule  A rule  [2, in scope]\n"),
        "{text}"
    );
}

/// The claim: a listing with no seed and no entry beside the goals holds no section heading: the
/// seeds' section and each list are left out where they hold nothing. Mutations checked, each
/// caught: in `listing`, `if !numbers.is_empty() {` made `if true {`; and in `section`, the
/// `return` where `units.is_empty()` removed.
#[test]
fn the_title_listing_leaves_out_a_section_with_nothing_to_hold() {
    let g = crate::selection::tests::graph_over(&[(
        "docs/goals.md",
        "# Goals\n\n## A goal `##a-goal`\n\nx\n".to_string(),
    )]);
    let scope = Scope {
        seeds: BTreeSet::new(),
        pull_ins: BTreeSet::new(),
        planned: Vec::new(),
        touched: BTreeSet::new(),
        audit: None,
        selected: crate::selection::tests::selected(&g, &[], &[], &[]),
    };
    let text = super::titles::listing(&g, &scope);
    assert!(text.starts_with("# The titles of the record\n\n"), "{text}");
    assert!(!text.contains("\n## "), "{text}");
}

/// The claim: a subject's notice weighs the whole subject, wherever the selection holds one of its
/// heads, and only there: a subject the selection reaches through an issue alone gets none; a
/// cluster above the bound in the packing gets no second notice; and the words weighed are the
/// whole subject's, not the selection's part of it. Mutations checked, each caught: in `notices`,
/// `.any(|&i| whole.entries[i].role == Role::Unit && graph.held.contains(&i));` made
/// `.any(|&i| graph.held.contains(&i));`, which names `Two`; the `continue` of a cluster in `above`
/// removed, which names `One` twice; and `whole.own_words(g)` made the words of the subject's
/// selected entries alone, which names nothing at the bound of those words.
#[test]
fn a_subject_s_notice_weighs_the_whole_subject_where_a_head_of_it_is_selected() {
    let whole = crate::selection::tests::wide();
    let selection =
        crate::selection::tests::selected(&whole, &["design@a-project@head-q"], &[], &[]);
    let graph = crate::selection::restrict(&whole, &selection);
    let one = graph
        .groups
        .iter()
        .position(|g| g.name == "a-project :: One")
        .expect("One");
    let named = |above: &[usize], bound: usize| -> Vec<String> {
        notices(&whole, &graph, above, bound)
            .iter()
            .map(|l| l.split('"').nth(1).unwrap_or(l).to_string())
            .collect()
    };
    assert_eq!(named(&[one], 1), ["a-project :: One"]);
    let part = graph.own_words(one);
    let whole_one = whole
        .groups
        .iter()
        .position(|g| g.name == "a-project :: One")
        .expect("One");
    assert!(whole.own_words(whole_one) > part);
    assert_eq!(named(&[], part), ["a-project :: One"]);
}

/// The claim: the snapshot's account of the search refuses a line that names nothing, and a
/// snapshot that holds no account, one whose first line is an entry's, which an `--out` that wrote
/// none left; and the left-out list reads each entry as the snapshot's parse does, so a line
/// `=== <reference>` in an entry's text counts no entry. Mutations checked, each caught: in
/// `parse_searched`, `if item.is_empty() {` made `if false {`, and `if text.starts_with("=== ") {`
/// made `if false {`; and in `left_out_of`, `let entries = snapshot_entries(text)` made to read
/// each line opening `=== ` as an entry.
#[test]
fn the_left_out_list_reads_the_snapshot_s_entries_and_refuses_one_with_no_account() {
    let entry = |reference: &str, body: &str| {
        format!("=== {reference}\n\n```text\n{reference}  a.md:1\n\n{body}\n```\n\n```text\n```\n")
    };
    let snapshot = format!(
        "seed design@a@one\nselected design@a@one\n\n{}{}",
        entry("design@a@one", "````text\n=== design@a@two\n````"),
        entry("design@a@two", "x")
    );
    assert_eq!(
        super::left_out::left_out_of(&snapshot),
        Ok((vec!["design@a@two".to_string()], 2))
    );
    assert_eq!(
        parse_searched("seed \n\n=== design@a@one\n"),
        Err(":1: the line `seed` names nothing".to_string())
    );
    assert!(parse_searched(&entry("design@a@one", "x"))
        .is_err_and(|e| e.contains("holds no account of the search")));
}

/// The claim: the planned files are made relative to the project's root, by either spelling of
/// it, each once in the order first given, the root itself spelled `.`; a file outside the
/// project, and one whose path holds a line break, are refused, naming the file that cannot list
/// it. Mutations checked, in `planned_relative`: `if !files.iter().any(|p| p == rel) {` made
/// `if true {`, which keeps a file given twice twice; `Path::new(".")` made `Path::new("")`;
/// `refuse_a_line_break("the planned file", real, listing)?;` removed; each caught.
#[test]
fn the_planned_files_are_made_relative_each_once_and_a_line_break_is_refused() {
    let real = Path::new("/real/project");
    let read = Path::new("/read/project");
    let given = |paths: &[&str]| -> Vec<(PathBuf, PathBuf)> {
        paths
            .iter()
            .map(|p| (PathBuf::from(p), PathBuf::from(p)))
            .collect()
    };
    let files = planned_relative(
        &[real, read],
        &given(&[
            "/real/project/a/b.rs",
            "/read/project/c.md",
            "/real/project/a/b.rs",
            "/real/project",
        ]),
        SHOWN_FILE,
    )
    .expect("every file inside the project");
    assert_eq!(
        files,
        [
            PathBuf::from("a/b.rs"),
            PathBuf::from("c.md"),
            PathBuf::from(".")
        ]
    );
    let outside = planned_relative(&[real, read], &given(&["/elsewhere/x.rs"]), SHOWN_FILE)
        .expect_err("a file outside the project");
    assert!(outside.contains("/elsewhere/x.rs") && outside.contains("outside the project"));
    let broken = planned_relative(
        &[real, read],
        &given(&["/real/project/a\nb.rs"]),
        SHOWN_FILE,
    )
    .expect_err("a path holding a line break");
    assert!(broken.contains("line break") && broken.contains(SHOWN_FILE));
}

/// The claim: a seed or a pull-in is found by its reference, with or without its backticks and
/// the whitespace around it; one that names no entry is refused, the refusal naming what it was
/// given as. Mutations checked, in `named_entries`: `given.trim().trim_matches('`')` made
/// `given.as_str()`, which misses a padded or backticked reference; and
/// `Candidate::Reference { .. } => index.get(reference),` made `Candidate::Reference { .. } => None,`;
/// each caught.
#[test]
fn a_named_entry_is_found_by_its_reference_and_one_naming_nothing_is_refused() {
    let (model, anchors, entities) = table_of(&[(
        "docs/design.md",
        "# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n",
    )]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let index: BTreeMap<String, usize> = graph
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.reference(), i))
        .collect();
    let manifest = Manifest::parse(
        Path::new("/nowhere"),
        "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
         [agents]\nharness = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n",
    )
    .expect("a declaration");
    let one = index["design@a-project@h-one"];
    let given = [" `design@a-project@h-one` ".to_string()];
    assert_eq!(
        named_entries(&given, "pull-in", &index, &anchors, &manifest),
        Ok(BTreeSet::from([one]))
    );
    let refused = named_entries(
        &["design@a-project@nothing-here".to_string()],
        "pull-in",
        &index,
        &anchors,
        &manifest,
    )
    .expect_err("a reference naming no entry");
    assert!(refused.contains("the pull-in design@a-project@nothing-here names no entry"));
}

/// The claim, per `design@query@searcher-given-an-issue-up-to-its-supplement`: a searcher is given
/// an issue entry up to its `## Supplement`, then the line that stands for the rest, and the
/// entry's load is the words of that text; an entry with no supplement is given whole. Mutations
/// checked with `cargo x mutate`, each caught: in `entry_block`, `&entry.given` made
/// `entry.record.body.trim_end()`; in `graph`, `given.split_whitespace().count()` made
/// `record.body.split_whitespace().count()`.
#[test]
fn a_searcher_is_given_an_issue_up_to_its_supplement_and_its_load_counts_that() {
    let issue = "---\nkind: todo\n---\n# A long thing\n\n## Summary\n\nIt is long.\n\n\
                 ## Supplement\n\none two three four five six seven eight nine ten eleven twelve \
                 thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty, see \
                 `design@a-project@h-one`.\n";
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n",
        ),
        ("docs/open-issues/a-long-thing.md", issue),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let at = |reference: &str| {
        graph
            .entries
            .iter()
            .find(|e| e.reference() == reference)
            .expect("an entry")
    };
    let entry = at("issue@a-project@a-long-thing");
    let block = super::write::entry_block(entry, false);
    assert!(
        block.contains(
            "It is long.\n\n(`## Supplement` omitted: 22 words, citing `design@a-project@h-one`; \
             `cargo klarch show issue@a-project@a-long-thing` prints the entry whole)"
        ),
        "{block}"
    );
    assert!(!block.contains("twenty"), "{block}");
    assert_eq!(entry.words, entry.given.split_whitespace().count());
    assert!(entry.words < issue.split_whitespace().count());
    let head = at("design@a-project@h-one");
    assert_eq!(head.given, head.record.body.trim_end());
}
