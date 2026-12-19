//! `klarch worklist --out` over a selection of the record, and `--titles`, run as a caller runs
//! them: what the selection holds, what its agents are given beside it, what the run prints of it,
//! and the title listing the seed review reads, per `design@query@seeded-selection` and
//! `design@methodology@seed-review`.
//!
//! Each test runs in a copy of the worklist project, `support::worklist_project`. The tests of the
//! grouping and the packing over the whole record are `path@testing@tests/worklist_out.rs`, and
//! those of `--verify` and `--left-out` are `path@testing@tests/worklist_verify.rs`.

mod support;

use std::path::Path;
use support::{worklist_audit_project, worklist_marks, worklist_project, WORKLIST_DESIGN};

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
    ### Everywhere `##every-component`\n\nx\n\n**Applies to:**\n\n- `*`\n\n\
    ### Of the widget `##of-the-widget`\n\nx\n\n**Applies to:**\n\n- `widget`\n\n\
    ### Of the root `##of-the-root`\n\nx\n\n**Applies to:**\n\n- `core-mock`\n";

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

/// The references of the lines of `section`, a level-two section of a title listing.
fn listed(listing: &str, section: &str) -> std::collections::BTreeSet<String> {
    listing
        .split("\n## ")
        .find_map(|s| s.strip_prefix(section))
        .unwrap_or_else(|| panic!("no section {section}: {listing}"))
        .lines()
        .filter(|l| l.contains('@') && !l.starts_with("  "))
        .filter_map(|l| l.split(' ').nth(1))
        .map(String::from)
        .collect()
}

/// The claim: `--titles` and `--out`, given the same seeds, plan document, planned files and
/// Components, agree on what the search reads: the seeds and the entries the listing calls read
/// are those an agent grades, goals apart, and the entries it calls not read are the left-out list.
/// It prints the selection's size, the Components and the plan document's seeds as `--out` does.
/// Mutations checked, each caught: in `worklist` of `path@query@src/worklist.rs`, in the arm of
/// `Titles`, `seeds_from: seeds_from.as_deref(),` made `seeds_from: None,`; and in `titles` of
/// `path@query@src/worklist/titles.rs`, the loop over `scope.summary(&record.graph)` removed.
#[test]
fn worklist_titles_calls_read_what_out_gives_the_agents() {
    let (sandbox, out) = worklist_audit_project("worklist-titles-agree");
    let titles = sandbox.outside("titles");
    let asked = [
        "--seed",
        "design@widget@gears-turn",
        "--seeds-from",
        "docs/plans/an-audit",
        "--planned",
        "widget/src/new.rs",
        "--component",
        "core-mock",
    ];
    let run = |mode: &str, dir: &Path| -> String {
        let dir = dir.to_string_lossy().into_owned();
        let mut all = vec!["worklist", mode, dir.as_str()];
        all.extend_from_slice(&asked);
        let (stdout, stderr, code) = sandbox.run(&all);
        assert_eq!(code, 0, "{mode}: {stdout}{stderr}");
        stdout
    };
    let printed = run("--titles", &titles);
    let written = run("--out", &out);
    let listing = std::fs::read_to_string(titles.join("titles.md")).expect("titles.md");
    let mut read = listed(&listing, "The entries the search reads");
    read.extend(listed(&listing, "The seeds"));
    let graded: std::collections::BTreeSet<String> = worklist_marks(&out)
        .into_keys()
        .filter(|r| !r.starts_with("goal@"))
        .collect();
    assert_eq!(read, graded);
    let (left, stderr, code) = sandbox.run(&["worklist", "--left-out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{left}{stderr}");
    let left: std::collections::BTreeSet<String> = left
        .lines()
        .filter(|l| !l.contains(' '))
        .map(String::from)
        .collect();
    assert!(!left.is_empty());
    assert_eq!(
        listed(&listing, "The entries the search does not read"),
        left
    );
    for line in [
        "the selection holds ",
        "the work touches the Components core-mock, widget",
        "plan@plans@an-audit: 4 seeds from the references of docs/plans/an-audit/README.md",
    ] {
        let of = |text: &str| -> String {
            text.lines()
                .find(|l| l.starts_with(line))
                .unwrap_or_else(|| panic!("no line {line}: {text}"))
                .to_string()
        };
        assert_eq!(of(&printed), of(&written));
    }
}

/// The claim: `--titles` writes one file, `titles.md`, under the planned files and the Components
/// they touch, an unread tripwire with its firing clause and no goal in it; and it refuses, with
/// exit 2 and nothing written, a directory inside the project, a seed that names no entry, and, at
/// the parse, each option `--out` alone takes.
/// Mutations checked, each caught: in `titles` of `path@query@src/worklist/titles.rs`,
/// `let (dir, root) = output_dir(manifest, dir)?;` made to skip the refusal,
/// `let (dir, root) = (dir.to_path_buf(), manifest.root().to_path_buf());`; and in `worklist` of
/// `path@query@src/worklist.rs`, in the arm of `Titles`, `seeds,` made `seeds: &[],`; and in
/// `WorklistArgs` of `path@cli@src/cli/mod.rs`, `"titles"` removed from the conflicts of `work`.
#[test]
fn worklist_titles_writes_one_listing_and_refuses_as_out_does() {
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
    let names: Vec<String> = std::fs::read_dir(&out)
        .expect("the listing")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["titles.md"]);
    let listing = std::fs::read_to_string(out.join("titles.md")).expect("titles.md");
    assert!(
        listing.starts_with(
            "# The titles of the record\n\nThe planned files:\n\n- widget/src/new.rs\n\n\
             The Components the work touches: core-mock, widget.\n\n"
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
    assert!(!listing.contains("- goal@"), "{listing}");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--titles", "inside"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("inside the project"), "{stderr}");
    assert!(!sandbox.path("inside").exists());
    let refused = sandbox.outside("refused");
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--titles",
        &refused.to_string_lossy(),
        "--seed",
        "design@core-mock@no-such-head",
    ]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("names no entry of the record"), "{stderr}");
    assert!(!refused.exists());
    for (option, value) in [
        ("--bound", "7"),
        ("--work", "README.md"),
        ("--pull-in", "design@core-mock@first-head"),
        ("--subject", "a-subject"),
        ("--since", "HEAD"),
    ] {
        let (stdout, stderr, code) = sandbox.run(&[
            "worklist",
            "--titles",
            &refused.to_string_lossy(),
            option,
            value,
        ]);
        assert_eq!(code, 2, "{option}: {stdout}{stderr}");
        assert!(stderr.contains("cannot be used with"), "{option}: {stderr}");
        assert!(!refused.exists());
    }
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

/// The claim: a seed and a pull-in are taken with the whitespace around them trimmed. Mutation checked: in `named_entries` of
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

/// The scoped foundations of the selection tests: a principle and an assumption sharing the slug
/// `shared-slug`, one applying to the root and the other to every Component and cited by no entry;
/// a principle and an assumption applying to `widget` alone; and a principle whose list misspells
/// `widget` by one character, so its applicability cannot be read.
const SCOPED_PRINCIPLES: &str = "# Principles — core-mock\n\nThe principles' prose.\n\n\
    ### Of the root `##shared-slug`\n\nx\n\n**Applies to:**\n\n- `core-mock`\n\n\
    ### Of the widget `##of-the-widget`\n\nx\n\n**Applies to:**\n\n- `widget`\n\n\
    ### Misnamed `##misnamed-scope`\n\nx\n\n**Applies to:**\n\n- `widgte`\n";

const SCOPED_ASSUMPTIONS: &str = "# Assumptions — core-mock\n\nThe assumptions' prose.\n\n\
    ### Everywhere premise `##shared-slug`\n\nx\n\n**Applies to:**\n\n- `*`\n\n\
    ### Widget premise `##widget-premise`\n\nx\n\n**Applies to:**\n\n- `widget`\n";

/// The worklist project with [`SCOPED_PRINCIPLES`] and [`SCOPED_ASSUMPTIONS`], the first head
/// citing both entries that apply to `widget` alone, an ordinary citation that selects neither.
fn scoped_project(tag: &str) -> (support::Sandbox, std::path::PathBuf) {
    let (sandbox, out) = worklist_project(tag);
    sandbox.write("docs/principles.md", SCOPED_PRINCIPLES);
    sandbox.write("docs/assumptions.md", SCOPED_ASSUMPTIONS);
    sandbox.write(
        "docs/design.md",
        &WORKLIST_DESIGN.replace(
            "It serves `goal@fine-goal`.",
            "It serves `goal@fine-goal`, follows `principle@of-the-widget` and assumes \
             `assumption@widget-premise`.",
        ),
    );
    sandbox.stage();
    (sandbox, out)
}

/// The lines of `agents.txt` of a work list, each split into its role word and its reference.
fn roles(out: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
        .map(|l| {
            let mut parts = l.split(' ').skip(1);
            let role = parts.next().expect("a role").to_string();
            (role, parts.next().expect("a reference").to_string())
        })
        .collect()
}

/// The claim: work at the root selects the principle and the assumption whose applicability covers
/// it, an unreferenced universal assumption among them, each under its own role though both share a
/// slug; it leaves out an entry applying to `widget` alone, though the seed cites it; and it
/// selects a principle whose list names no Component, with a notice on stdout naming the entry, its
/// site and the misspelt name. The expected set is written out here, apart from the selection's own
/// account. Then the out-of-scope assumption, given as a seed, a pull-in and by a planned file in
/// `widget` at once, is graded on exactly one line. Plausible wrong implementations this targets,
/// no mutation recorded yet: an uncertain list read as naming nothing, which drops
/// `misnamed-scope`; a hop or a reliance list selecting `widget-premise`; one role read for both
/// kinds, which merges the two `shared-slug` entries; and a selection by several routes listed once
/// per route.
#[test]
fn worklist_out_selects_each_scoped_kind_by_applicability_and_names_the_uncertain() {
    let (sandbox, out) = scoped_project("worklist-scoped-selection");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@first-head",
        "--planned",
        "README.md",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let scoped: Vec<(String, String)> = roles(&out)
        .into_iter()
        .filter(|(_, r)| r.starts_with("principle@") || r.starts_with("assumption@"))
        .collect();
    let mut scoped_sorted = scoped.clone();
    scoped_sorted.sort();
    let expected: Vec<(String, String)> = [
        ("assumption", "assumption@shared-slug"),
        ("principle", "principle@misnamed-scope"),
        ("principle", "principle@shared-slug"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    assert_eq!(scoped_sorted, expected, "{stdout}");
    let notice = stdout
        .lines()
        .find(|l| l.starts_with("uncertain applicability:"))
        .unwrap_or_else(|| panic!("no uncertainty notice: {stdout}{stderr}"));
    assert!(
        notice.contains("principle@misnamed-scope")
            && notice.contains("docs/principles.md")
            && notice.contains("widgte"),
        "{notice}"
    );
    assert_eq!(
        stdout
            .lines()
            .filter(|l| l.starts_with("uncertain applicability:"))
            .count(),
        1,
        "only the misnamed principle is uncertain: {stdout}"
    );
    let entries = agent_files(&out, "entries.md").join("\n");
    assert!(
        entries.contains("- assumption@widget-premise  Widget premise\n"),
        "the cited out-of-scope assumption is given by its title line: {entries}"
    );

    let routes = sandbox.outside("by-every-route");
    let routes_text = routes.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &routes_text,
        "--seed",
        "assumption@widget-premise",
        "--pull-in",
        "assumption@widget-premise",
        "--planned",
        "widget/src/new.rs",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let lines = roles(&routes);
    assert_eq!(
        lines
            .iter()
            .filter(|(_, r)| r == "assumption@widget-premise")
            .collect::<Vec<_>>(),
        [&(
            "assumption".to_string(),
            "assumption@widget-premise".to_string()
        )],
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|(_, r)| r == "principle@misnamed-scope"),
        "the uncertain principle is selected under any scope: {lines:?}"
    );
}
