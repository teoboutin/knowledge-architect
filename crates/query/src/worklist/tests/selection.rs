use super::*;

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

/// The documents of one plan, `worker-execution`, beside the plans home, a material survey and a
/// document outside the plans.
const PLAN_DOCS: [(&str, &str); 7] = [
    ("docs/plans/README.md", "# Plans\n"),
    ("docs/plans/index.md", "# Plans index\n"),
    (
        "docs/plans/worker-execution/README.md",
        "# Worker execution\n\n## Delivery order `##delivery-order`\n\n\
         It cites `design@a-project@first`.\n",
    ),
    (
        "docs/plans/worker-execution/delivery/README.md",
        "# Delivery\n\n`design@a-project@second`.\n",
    ),
    (
        "docs/plans/worker-execution/notes.md",
        "# Notes\n\n`rule@notes@a-rule`.\n",
    ),
    (
        "docs/plans/worker-execution/material/survey.md",
        "# Survey\n\n`design@a-project@quoted`.\n",
    ),
    ("docs/design.md", "# Design\n"),
];

/// The claim: an authored document of a plan, its `README.md` or one nested at any depth, is
/// cited by the enclosing plan, and no file outside a plan's directory, the plans home's own
/// `README.md` and index included, nor the plan's directory itself, is one.
#[test]
fn a_plan_document_is_cited_by_its_enclosing_plan() {
    let (_, _, entities) = table_of(&PLAN_DOCS);
    let cited = |rel: &str| plan_citation(&entities, Path::new(rel));
    for rel in [
        "docs/plans/worker-execution/README.md",
        "docs/plans/worker-execution/delivery/README.md",
        "docs/plans/worker-execution/notes.md",
    ] {
        assert_eq!(
            cited(rel).as_deref(),
            Some("plan@plans@worker-execution"),
            "{rel}"
        );
    }
    assert_eq!(cited("docs/plans/worker-execution"), None);
    assert_eq!(cited("docs/plans/README.md"), None);
    assert_eq!(cited("docs/plans/index.md"), None);
    assert_eq!(cited("docs/design.md"), None);
}

/// The claim: a selected plan document is an authored Markdown document of a plan; a file under
/// the plan's `material/` is refused as material, and a file in no plan, a path outside the
/// project and a file the walk does not hold are refused as no document of a plan.
#[test]
fn a_selected_plan_document_is_authored_and_outside_material() {
    let (model, _, entities) = table_of(&PLAN_DOCS);
    let manifest = table_manifest();
    let select = |rel: Option<&str>| {
        selected_plan_document(&manifest, model.documents(), &entities, rel.map(Path::new))
            .map(|(citation, doc)| (citation, crate::model::slashed(&doc.rel)))
    };
    assert_eq!(
        select(Some("docs/plans/worker-execution/notes.md")),
        Ok((
            "plan@plans@worker-execution".to_string(),
            "docs/plans/worker-execution/notes.md".to_string()
        ))
    );
    let material = select(Some("docs/plans/worker-execution/material/survey.md"))
        .expect_err("material is no authored document");
    assert!(material.contains("plan material"), "{material}");
    for rel in [
        Some("docs/plans/README.md"),
        Some("docs/design.md"),
        Some("docs/plans/worker-execution/absent.md"),
        None,
    ] {
        let refused = select(rel).expect_err("no authored document of a plan");
        assert!(
            refused.contains("no authored document of a plan"),
            "{rel:?}: {refused}"
        );
    }
}

/// The claim: a selected document gives every reference it writes, under any heading, in the
/// order written, and no span that is no reference; with `decided_seeds`, the references that
/// name no entry, and the goal, give no seed.
#[test]
fn a_selected_document_gives_every_reference_it_writes() {
    let doc = "# A plan\n\n`design@a-project@h-one` first.\n\n## Later\n\n\
               `goal@a-goal` and `not a reference`.\n\n#### Deep\n\n`rule@notes@a-rule`, \
               `design@a-project@nowhere`.\n";
    let (model, anchors, _) = table_of(&[("docs/plans/a-plan/README.md", doc)]);
    let references = document_references(&model.documents()[0], &anchors);
    assert_eq!(
        references,
        [
            "design@a-project@h-one",
            "goal@a-goal",
            "rule@notes@a-rule",
            "design@a-project@nowhere"
        ]
        .map(String::from)
    );
    let (graph, index) = small_graph();
    assert_eq!(
        references_of(&graph, &decided_seeds(&graph, &index, &references)),
        ["design@a-project@h-one", "rule@notes@a-rule"]
    );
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
        super::super::left_out::left_out_of(&snapshot),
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
