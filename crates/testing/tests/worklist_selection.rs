//! `klarch worklist --out` over a selection of the record, and `--titles`, run as a caller runs
//! them: what the selection holds, what its agents are given beside it, what the run prints of it,
//! and the title listing the seed review reads, per `design@query@seeded-selection` and
//! `design@agent-skills@seed-review`.
//!
//! Each test runs in a copy of the worklist project, `support::worklist_project`. The tests of the
//! grouping and the packing over the whole record are `path@testing@tests/worklist_out.rs`, and
//! those of `--verify` and `--left-out` are `path@testing@tests/worklist_verify.rs`.

mod support;

use std::path::Path;
use support::{worklist_marks, worklist_project, WORKLIST_DESIGN};

/// The text of each agent's entries file and report, by agent directory.
fn agent_files(out: &Path, name: &str) -> Vec<String> {
    let mut agents: Vec<_> = std::fs::read_dir(out)
        .expect("the work list")
        .flatten()
        .filter(|e| e.path().is_dir())
        .collect();
    agents.sort_by_key(|e| e.file_name());
    agents
        .iter()
        .map(|a| std::fs::read_to_string(a.path().join(name)).expect("the file"))
        .collect()
}

/// The claim: `--out` selects a seed with the entries that cite it, every goal and nothing else,
/// an issue of another search unit included; it prints the selection's size against the whole
/// record's; and a head no agent grades that an attached issue cites is given whole beside it.
/// Mutations checked, each caught: in `write` of `path@query@src/worklist/write.rs`, the
/// restricted graph replaced by the whole one, `let mut graph = selection::restrict(whole,
/// selected);` made `let mut graph = whole.clone();`; and in `summary` of
/// `path@query@src/worklist/scope.rs`, `self.selected.graded.len(),` made `graph.entries.len(),`.
#[test]
fn worklist_out_reads_the_seed_s_selection_and_prints_its_size() {
    let (sandbox, out) = worklist_project("worklist-selection");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@first-head",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let graded: Vec<String> = worklist_marks(&out).into_keys().collect();
    assert_eq!(
        graded,
        [
            "design@core-mock@first-head",
            "goal@fine-goal",
            "goal@middle-goal",
            "goal@top-goal",
            "issue@core-mock@on-both-subjects",
            "issue@core-mock@on-the-head",
            "issue@widget@on-the-root",
            "tripwire@core-mock@first-premise",
        ]
    );
    let shown = std::fs::read_to_string(out.join("shown.md")).expect("the snapshot");
    let record = shown.lines().filter(|l| l.starts_with("=== ")).count();
    assert!(
        stdout.contains(&format!(
            "the selection holds 8 of the record's {record} entries, "
        )),
        "{stdout}"
    );
    assert!(
        shown.starts_with("seed design@core-mock@first-head\nselected "),
        "{shown}"
    );
    let reports = agent_files(&out, "report.md").join("\n");
    assert!(
        reports.contains("## Cluster: widget :: (remainder)\n\n- issue@widget@on-the-root |"),
        "{reports}"
    );
    let entries = agent_files(&out, "entries.md").join("\n");
    let context = entries
        .split("\n## Context entries\n")
        .nth(1)
        .expect("a context section");
    assert!(
        context.contains("=== design@core-mock@long-head  "),
        "{entries}"
    );
}

/// The claim: the notice of a subject above the bound weighs the whole subject wherever the
/// selection holds one of its heads, though the selection holds the subject in part. Mutation
/// checked: in `notices` of `path@query@src/worklist/write.rs`, the loop over the whole record's
/// clusters made to skip every cluster, `if reached {` made `if false {`, which leaves the notice
/// to the restricted groups; caught.
#[test]
fn worklist_out_weighs_a_subject_s_notice_over_the_whole_subject() {
    let (sandbox, out) = worklist_project("worklist-subject-notice");
    sandbox.write(
        "docs/design.md",
        &format!("{WORKLIST_DESIGN}\n### A short head `##short-head`\n\nShort.\n"),
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--bound",
        "60",
        "--seed",
        "design@core-mock@short-head",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        !worklist_marks(&out).contains_key("design@core-mock@long-head"),
        "the long head is selected"
    );
    assert!(
        stdout.contains("notice: the cluster \"core-mock :: Second subject\" holds"),
        "{stdout}"
    );
}

/// The principles home of the worklist project: one principle for every Component, one for
/// `widget`, and one for `notes`' owner, the root, which the first head cites.
const PRINCIPLES: &str = "# Principles — core-mock\n\nThe prose.\n\n\
    ### Everywhere `##every-component`\n\nx\n\n**Constrains:**\n\n- `*`\n\n\
    ### Of the widget `##of-the-widget`\n\nx\n\n**Constrains:**\n\n- `widget`\n\n\
    ### Of the root `##of-the-root`\n\nx\n\n**Constrains:**\n\n- `core-mock`\n";

/// The claim: a principle whose list names `*` or a Component a planned file touches is graded
/// whole by a principle agent, numbered after the cluster and goal agents; one out of scope is
/// graded by no agent, and reaches a cluster agent whose entry cites it by its title line. A
/// planned file in `widget` touches the root too, which encloses it. Mutations checked, each
/// caught: in `touched_components` of `path@query@src/worklist/inputs.rs`,
/// `.filter(|c| deepest.path.starts_with(&c.path))` made `.filter(|c| c.path == deepest.path)`,
/// which leaves `of-the-root` out of scope; and in `plan` of `path@query@src/graph.rs`, the goal
/// and principle families swapped, which numbers the principle agent before the goal agents.
#[test]
fn worklist_out_grades_the_principles_in_scope_in_a_principle_agent() {
    let (sandbox, out) = worklist_project("worklist-principles");
    sandbox.write("docs/principles.md", PRINCIPLES);
    sandbox.write(
        "docs/design.md",
        &WORKLIST_DESIGN.replace(
            "It serves `goal@fine-goal`.",
            "It serves `goal@fine-goal` and follows `principle@of-the-widget`.",
        ),
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let run = |dir: &str, planned: &str| {
        sandbox.run(&[
            "worklist",
            "--out",
            dir,
            "--seed",
            "design@core-mock@first-head",
            "--planned",
            planned,
        ])
    };
    let (stdout, stderr, code) = run(&out_text, "widget/src/new.rs");
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("the work touches the Components core-mock, widget"),
        "{stdout}"
    );
    let list = std::fs::read_to_string(out.join("agents.txt")).expect("agents.txt");
    let principles: Vec<&str> = list.lines().filter(|l| l.contains(" principle ")).collect();
    let last = list
        .lines()
        .last()
        .expect("a line")
        .split(' ')
        .next()
        .expect("an agent");
    assert_eq!(
        principles,
        [
            format!("{last} principle principle@every-component"),
            format!("{last} principle principle@of-the-widget"),
            format!("{last} principle principle@of-the-root"),
        ]
    );
    let report = std::fs::read_to_string(out.join(last).join("report.md")).expect("a report");
    assert!(
        report.contains("## Principles: core-mock :: docs/principles.md"),
        "{report}"
    );
    // Planned at the root alone, the widget's principle is out of scope: no agent grades it, and
    // the first head's agent holds its title line.
    let other = sandbox.outside("at-the-root");
    let other_text = other.to_string_lossy().into_owned();
    let (stdout, stderr, code) = run(&other_text, "README.md");
    assert_eq!(code, 0, "{stdout}{stderr}");
    let marks = worklist_marks(&other);
    assert!(!marks.contains_key("principle@of-the-widget"), "{marks:?}");
    assert!(marks.contains_key("principle@of-the-root"), "{marks:?}");
    let entries = agent_files(&other, "entries.md").join("\n");
    assert!(
        entries.contains("## Cited titles\n")
            && entries.contains("- principle@of-the-widget  Of the widget\n"),
        "{entries}"
    );
}

/// The claim: `--out` refuses a pull-in that names no entry, a Component named that is none, and
/// a planned file outside the project, each before anything is written. Mutation checked: in
/// `touched` of `path@query@src/worklist/inputs.rs`, the refusal of a name that is no Component
/// made to pass, `if !components.all().iter().any(|c| &c.name == name) {` made `if false {`;
/// caught.
#[test]
fn worklist_out_refuses_an_unknown_pull_in_component_or_an_outside_planned_file() {
    let (sandbox, out) = worklist_project("worklist-selection-refusals");
    let out_text = out.to_string_lossy().into_owned();
    let outside = sandbox.outside("elsewhere.rs");
    let outside_text = outside.to_string_lossy().into_owned();
    for (args, expected) in [
        (
            ["--pull-in", "design@core-mock@no-such-head"],
            "the pull-in design@core-mock@no-such-head names no entry",
        ),
        (
            ["--component", "nowhere"],
            "--component nowhere: no Component",
        ),
        (
            ["--planned", outside_text.as_str()],
            "it is outside the project",
        ),
    ] {
        let mut all = vec!["worklist", "--out", out_text.as_str()];
        all.extend_from_slice(&args);
        let (stdout, stderr, code) = sandbox.run(&all);
        assert_eq!(code, 2, "{expected}: {stdout}{stderr}");
        assert!(stderr.contains(expected), "{expected}: {stderr}");
        assert!(stderr.contains("Nothing was written"), "{stderr}");
        assert!(!out.exists());
    }
}

/// The claim: `--titles` writes `titles.md` under the planned files and the Components they touch,
/// every entry but the goals by search unit, and above the bound one listing per search unit in
/// its place; it refuses a directory inside the project. Mutation checked: in `titles` of
/// `path@query@src/worklist/titles.rs`, `let (dir, root) = output_dir(manifest, dir)?;` made to
/// skip the refusal, `let (dir, root) = (dir.to_path_buf(), manifest.root().to_path_buf());`;
/// caught.
#[test]
fn worklist_titles_writes_the_listing_and_cuts_it_by_search_unit_above_the_bound() {
    let (sandbox, out) = worklist_project("worklist-titles");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--titles",
        &out_text,
        "--planned",
        "widget/src/new.rs",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let listing = std::fs::read_to_string(out.join("titles.md")).expect("titles.md");
    assert!(
        listing.starts_with(
            "# The titles of the record\n\nThe planned files:\n\n- widget/src/new.rs\n\n\
             The Components the work touches: core-mock, widget.\n\n## core-mock\n\n"
        ),
        "{listing}"
    );
    assert!(
        listing.contains(
            "- tripwire@core-mock@first-premise  Guarding `design@core-mock@first-head`: a \
             premise\n  Fires when: x.\n"
        ),
        "{listing}"
    );
    assert!(!listing.contains("goal@"), "{listing}");
    let cut = sandbox.outside("cut");
    let cut_text = cut.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--titles", &cut_text, "--bound", "30"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let mut names: Vec<String> = std::fs::read_dir(&cut)
        .expect("the listings")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["titles-core-mock.md", "titles-notes.md", "titles-widget.md"]
    );
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--titles", "inside"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("inside the project"), "{stderr}");
    assert!(!sandbox.path("inside").exists());
}

/// The claim: the snapshot's account lists the planned files and the Components named, the
/// project's root given as a planned file spelled `.`, which touches the root Component; and
/// `--left-out` and `--verify` read that account back. Mutations checked, each caught: in `write`
/// of `path@query@src/worklist/write.rs`, `planned: planned_files.iter().map(|p| slashed(p))
/// .collect(),` made `planned: Vec::new(),`, and `components: named_components.to_vec(),` made
/// `components: Vec::new(),`; and in `touched`, the spelling of the root as `.` removed, which
/// writes a line `planned ` that both readers refuse.
#[test]
fn worklist_out_lists_the_planned_files_and_the_components_and_spells_the_root_as_a_dot() {
    let (sandbox, out) = worklist_project("worklist-planned-root");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@first-head",
        "--planned",
        ".",
        "--planned",
        "widget/src/new.rs",
        "--component",
        "widget",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("the work touches the Components core-mock, widget"),
        "{stdout}"
    );
    let shown = std::fs::read_to_string(out.join("shown.md")).expect("the snapshot");
    assert!(
        shown.starts_with(
            "planned .\nplanned widget/src/new.rs\ncomponent widget\n\
             seed design@core-mock@first-head\n"
        ),
        "{shown}"
    );
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--left-out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "the unfilled reports fail, read: {stdout}{stderr}");
}

/// The claim: a seed and a pull-in are taken with the whitespace around them trimmed, as the
/// workflow's `bare` trims them. Mutation checked: in `named_entries` of
/// `path@query@src/worklist/scope.rs`, `given.trim().trim_matches('`')` made
/// `given.trim_matches('`')`; caught.
#[test]
fn worklist_out_takes_a_seed_and_a_pull_in_with_whitespace_around_them() {
    let (sandbox, out) = worklist_project("worklist-padded-seed");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        " design@core-mock@first-head ",
        "--pull-in",
        " `design@widget@gears-turn`",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let marks = worklist_marks(&out);
    assert!(
        marks.contains_key("design@core-mock@first-head"),
        "{marks:?}"
    );
    assert!(marks.contains_key("design@widget@gears-turn"), "{marks:?}");
}

/// The claim: `--titles` takes the files of the work, whose words come out of the bound the
/// listing is cut by, since each seed reviewer reads the work beside its listing; a cut listing
/// says so on stdout. Mutations checked, each caught: in `titles` of
/// `path@query@src/worklist/titles.rs`, `listings(&graph, &planned, &touched, bound_left)` made
/// `listings(&graph, &planned, &touched, bound)`; and `if files.len() > 1 {` made
/// `if files.len() > 100 {`.
#[test]
fn worklist_titles_takes_the_work_s_words_out_of_the_bound() {
    let (sandbox, out) = worklist_project("worklist-titles-work");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--titles", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let listing = std::fs::read_to_string(out.join("titles.md")).expect("titles.md");
    let words = listing.split_whitespace().count();
    let work = sandbox.outside("work.md");
    std::fs::write(&work, "one two three four five").expect("the work");
    let work_text = work.to_string_lossy().into_owned();
    let bound = words.to_string();
    let cut = sandbox.outside("cut");
    let cut_text = cut.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist", "--titles", &cut_text, "--bound", &bound, "--work", &work_text,
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!cut.join("titles.md").exists(), "{stdout}");
    assert!(
        stdout.contains("the work holds 5 words, which leaves")
            && stdout.contains("above the")
            && stdout.contains("one listing per search unit"),
        "{stdout}"
    );
}
