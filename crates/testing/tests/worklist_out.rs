//! `klarch worklist --out`, run as a caller runs it: the work list written, per
//! `design@query@worklist-writes-and-verifies-the-reports`.
//!
//! Each test runs in a copy of the worklist project, `support::worklist_project`, or of a project a
//! test builds, as the tests of `path@testing@tests/binary.rs` do. The tests of `--verify` and
//! `--check` are `path@testing@tests/worklist_verify.rs`.

mod links;
mod support;

use links::link_dir;
use std::path::{Path, PathBuf};
use support::{
    a_tool_citing, refused_with_an_untouched_tree, worklist_audit_project, worklist_commit,
    worklist_issue, worklist_marks, worklist_out, worklist_project, worklist_snapshot,
    worklist_whole, Sandbox, WORKLIST_DESIGN, WORKLIST_TRIPWIRES,
};

/// Every report of a work list, as group name → the references listed under it, a cluster or a
/// remainder under `## Cluster: `, a goals file under `## Goals: `.
fn worklist_clusters(out: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut clusters = std::collections::BTreeMap::new();
    let mut agents: Vec<_> = std::fs::read_dir(out)
        .expect("the work list")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();
    agents.sort_by_key(|e| e.file_name());
    for agent in agents {
        let report = std::fs::read_to_string(agent.path().join("report.md")).expect("a report");
        let mut current: Option<String> = None;
        for line in report.lines() {
            if let Some(name) = line
                .strip_prefix("## Cluster: ")
                .or_else(|| line.strip_prefix("## Goals: "))
            {
                current = Some(name.to_string());
                clusters.entry(name.to_string()).or_insert_with(Vec::new);
            } else if let (Some(name), Some(rest)) = (&current, line.strip_prefix("- ")) {
                let reference = rest.split(" | ").next().expect("a reference");
                clusters
                    .get_mut(name)
                    .expect("a cluster")
                    .push(reference.to_string());
            }
        }
    }
    clusters
}

/// The agents' lists together hold every entry of the record, in both shapes of a design home,
/// under no subject, in a declared file register's groups; a cluster holds no goal; the goals of a
/// search unit are graded in the group of their goals file; and an issue citing only a goal is in
/// its search unit's remainder. Mutation checked: in `graph` of `path@query@src/graph.rs`, the
/// test `!held.contains(&i)` of the remainder made `false`, which leaves the issue on the goal in
/// no group; caught.
#[test]
fn worklist_lists_every_entry_of_the_record_in_its_search_unit_s_groups() {
    let (sandbox, out) = worklist_project("worklist-every-entry");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let listed: std::collections::BTreeSet<String> =
        std::fs::read_to_string(out.join("agents.txt"))
            .expect("agents.txt")
            .lines()
            .map(|l| l.split(' ').nth(2).expect("a reference").to_string())
            .collect();
    let every: std::collections::BTreeSet<String> =
        WORKLIST_ENTRIES.iter().map(|s| s.to_string()).collect();
    assert_eq!(listed, every);
    let clusters = worklist_clusters(&out);
    assert_eq!(
        clusters["core-mock :: First subject"],
        [
            "design@core-mock@first-head",
            "issue@core-mock@on-both-subjects",
            "issue@core-mock@on-the-head",
            "tripwire@core-mock@first-premise",
        ]
    );
    assert_eq!(
        clusters["core-mock :: docs/design.md"],
        [
            "design@core-mock@one-decision",
            "rejected@core-mock@other-way"
        ]
    );
    assert_eq!(
        clusters["widget :: The gears"],
        ["design@widget@gears-turn"]
    );
    assert_eq!(
        clusters["notes :: notes/readings/loops"],
        ["reading@notes@loop-reading"]
    );
    assert_eq!(
        clusters["core-mock :: (remainder)"],
        ["issue@core-mock@on-the-goal"]
    );
    assert_eq!(
        clusters["core-mock :: docs/goals.md"],
        ["goal@fine-goal", "goal@middle-goal", "goal@top-goal",]
    );
}

/// Every entry of the worklist project's record.
const WORKLIST_ENTRIES: &[&str] = &[
    "design@core-mock@one-decision",
    "design@core-mock@first-head",
    "design@core-mock@long-head",
    "design@widget@gears-turn",
    "design@widget@springs-coil",
    "goal@fine-goal",
    "goal@middle-goal",
    "goal@top-goal",
    "rejected@core-mock@other-way",
    "tripwire@core-mock@first-premise",
    "issue@core-mock@on-the-goal",
    "issue@core-mock@on-the-head",
    "issue@core-mock@on-both-subjects",
    "issue@widget@on-the-root",
    "reading@notes@top-reading",
    "reading@notes@loop-reading",
    "topic@notes@alpha-topic",
    "rule@alpha-topic@alpha-rule",
];

/// `agents.txt` of a work list, as each agent with the references it grades.
fn worklist_agents(out: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut agents: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for line in std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
    {
        let mut parts = line.split(' ');
        let agent = parts.next().expect("an agent").to_string();
        let reference = parts.nth(1).expect("a reference").to_string();
        agents.entry(agent).or_default().push(reference);
    }
    agents
}

/// The search unit of a reference of the worklist project: its anchor's, `alpha-topic` being an
/// entry anchor of `notes`.
fn worklist_unit(reference: &str) -> &str {
    match reference.split('@').nth(1).expect("an anchor") {
        "alpha-topic" => "notes",
        anchor => anchor,
    }
}

/// One agent line of a work list's stdout: its agent, its own load, and its items with the load
/// each was packed by.
type AgentLine = (String, usize, Vec<(String, usize)>);

/// Each agent line of a work list's stdout.
fn worklist_lines(stdout: &str) -> Vec<AgentLine> {
    stdout
        .lines()
        .filter(|l| l.starts_with("agent-"))
        .map(|line| {
            let mut parts = line.splitn(3, "  ");
            let agent = parts.next().expect("an agent").to_string();
            let load = parts
                .next()
                .and_then(|w| w.strip_suffix(" words"))
                .and_then(|w| w.parse().ok())
                .unwrap_or_else(|| panic!("an agent's load: {line}"));
            let items = parts
                .next()
                .expect("the items")
                .split("; ")
                .map(|item| {
                    let (name, words) = item
                        .rsplit_once(" (")
                        .unwrap_or_else(|| panic!("an item with no load: {line}"));
                    let words = words
                        .strip_suffix(" words)")
                        .and_then(|w| w.parse().ok())
                        .unwrap_or_else(|| panic!("an item with no load: {line}"));
                    (name.to_string(), words)
                })
                .collect();
            (agent, load, items)
        })
        .collect()
}

/// The claim: every entry is graded in exactly one agent, a split search unit's entry that cites
/// heads of two of its clusters included. At a bound of 120 the root's search unit is split, and
/// `on-both-subjects` cites a head of each of its subjects. Mutation checked: in `assign` of
/// `path@query@src/graph.rs`, `holders.into_iter().filter(|(_, h)| h.len() > 1)` made
/// `holders.into_iter().filter(|(_, h)| h.len() > 1 && false)`, which leaves the issue in both
/// clusters, so two agents list it; caught.
#[test]
fn worklist_grades_every_entry_in_exactly_one_agent() {
    let (_sandbox, out, stdout) = worklist_out("worklist-one-agent", &["--bound", "120"]);
    assert!(
        stdout.contains("core-mock :: First subject (")
            && stdout.contains("core-mock :: Second subject ("),
        "the root's search unit is not split: {stdout}"
    );
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for references in worklist_agents(&out).values() {
        for reference in references {
            *count.entry(reference.clone()).or_default() += 1;
        }
    }
    for reference in WORKLIST_ENTRIES {
        assert_eq!(count.get(*reference), Some(&1), "{reference}: {count:?}");
    }
    assert_eq!(count.len(), WORKLIST_ENTRIES.len(), "{count:?}");
}

/// The claim: no agent's summed load, the sum of the loads of the items it was packed as, exceeds
/// the bound left unless it holds one item alone; and an agent's own load, which counts an entry or
/// a title line two of its groups share once, is at most that sum. Mutation checked: in `pack` of
/// `path@query@src/graph.rs`, the first-fit test `load + loads[g].0 <= bound` made `true`, which
/// puts the root's split groups together at 120; caught.
#[test]
fn worklist_keeps_every_agent_s_summed_load_under_the_bound() {
    for bound in [60, 120, 300, 400] {
        let bound_text = bound.to_string();
        let (_sandbox, _out, stdout) = worklist_out(
            &format!("worklist-summed-{bound}"),
            &["--bound", &bound_text],
        );
        for (agent, load, items) in worklist_lines(&stdout) {
            let summed: usize = items.iter().map(|(_, w)| w).sum();
            assert!(load <= summed, "{agent} at {bound}: {stdout}");
            if items.len() > 1 {
                assert!(summed <= bound, "{agent} at {bound}: {stdout}");
            }
        }
    }
}

/// The claim: a search unit whose load exceeds half the bound left shares no agent. At a bound of
/// 400 the root's search unit, of a load above 200 and under 400, fits one agent with `widget` and
/// `notes`. Mutation checked: in `plan` of `path@query@src/graph.rs`, `load * 2 > bound` made
/// `load > bound`, which packs the root with the small units; caught.
#[test]
fn worklist_gives_a_search_unit_above_half_the_bound_agents_of_its_own() {
    let (_sandbox, out, stdout) = worklist_out("worklist-half", &["--bound", "400"]);
    let root = worklist_lines(&stdout)
        .into_iter()
        .find(|(_, _, items)| items.iter().any(|(n, _)| n == "unit core-mock"))
        .unwrap_or_else(|| panic!("no agent holds the root's search unit: {stdout}"));
    assert!(
        root.2[0].1 * 2 > 400 && root.2[0].1 <= 400,
        "the root's load is not between half the bound and the bound: {stdout}"
    );
    let mut shared = 0;
    for (agent, references) in worklist_agents(&out) {
        let units: std::collections::BTreeSet<&str> = references
            .iter()
            .filter(|r| !r.starts_with("goal@"))
            .map(|r| worklist_unit(r))
            .collect();
        if units.contains("core-mock") {
            assert_eq!(units.len(), 1, "{agent} shares the root's agent: {units:?}");
        }
        shared += usize::from(units.len() > 1);
    }
    assert!(shared > 0, "no agent holds two search units: {stdout}");
}

/// The claim: an entry of an anchor the tool constructs, the rule of the topic `alpha-topic`, is
/// packed with the search unit that holds its home, `notes`, and no search unit of its own is
/// packed. Mutation checked: `search_unit` in `path@query@src/graph.rs` returning the anchor's own
/// name, which packs `unit alpha-topic` beside `unit notes`; caught.
#[test]
fn worklist_packs_a_constructed_anchor_s_entry_with_its_home_s_search_unit() {
    let (_sandbox, out, stdout) = worklist_out("worklist-constructed", &["--bound", "60"]);
    assert!(!stdout.contains("unit alpha-topic"), "{stdout}");
    let agents = worklist_agents(&out);
    let (agent, references) = agents
        .iter()
        .find(|(_, r)| r.iter().any(|r| r == "rule@alpha-topic@alpha-rule"))
        .expect("the agent of the rule");
    assert!(
        references.iter().any(|r| r == "reading@notes@top-reading"),
        "{agent}: {references:?}"
    );
    let line = stdout
        .lines()
        .find(|l| l.starts_with(&format!("{agent}  ")))
        .expect("its line");
    assert!(line.contains("unit notes ("), "{line}");
}

/// The entries file of the agent that grades `reference`, and that agent's references.
fn worklist_entries_of(out: &Path, reference: &str) -> (String, Vec<String>) {
    let (agent, references) = worklist_agents(out)
        .into_iter()
        .find(|(_, r)| r.iter().any(|r| r == reference))
        .unwrap_or_else(|| panic!("no agent grades {reference}"));
    let entries = std::fs::read_to_string(out.join(&agent).join("entries.md")).expect("entries");
    (entries, references)
}

/// The text of `entries.md` from the line `heading` to the next level-two heading.
fn worklist_section<'a>(entries: &'a str, heading: &str) -> &'a str {
    let Some(start) = entries.find(&format!("\n{heading}\n")) else {
        return "";
    };
    let rest = &entries[start + 1..];
    let end = rest[1..].find("\n## ").map_or(rest.len(), |i| i + 1);
    &rest[..end]
}

/// The claim, per `design@query@searcher-given-an-issue-up-to-its-supplement`: `worklist --out`
/// gives a searcher an issue up to its `## Supplement`, then the line that names the words below the
/// heading, every reference they hold and the project's declared command, and the snapshot keeps
/// the issue whole. Mutation checked with `cargo x mutate`: in `Record::of` of
/// `path@query@src/worklist/scope.rs`, `manifest.command()` made `"cargo klarch"`; caught.
#[test]
fn worklist_gives_an_issue_up_to_its_supplement_naming_the_declared_command() {
    let (sandbox, out) = worklist_project("worklist-supplement");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("manifest");
    assert!(manifest.contains("name = \"core-mock\"\n"), "{manifest}");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "name = \"core-mock\"\n",
            "name = \"core-mock\"\ncommand = \"klarch\"\n",
        ),
    );
    sandbox.write(
        "docs/open-issues/with-a-supplement.md",
        &format!(
            "{}\n## Supplement\n\nThe runs, see `design@core-mock@first-head` and `goal@top-goal`.\n",
            worklist_issue("nothing")
        ),
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--pull-in",
        "issue@core-mock@with-a-supplement",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (entries, _) = worklist_entries_of(&out, "issue@core-mock@with-a-supplement");
    assert!(
        entries.contains(
            "x\n\n(`## Supplement` omitted: 6 words, citing `design@core-mock@first-head`, \
             `goal@top-goal`; `klarch show issue@core-mock@with-a-supplement` prints the entry whole)"
        ),
        "{entries}"
    );
    assert!(!entries.contains("The runs, see"), "{entries}");
    let shown = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    assert!(
        shown.contains("The runs, see"),
        "the snapshot keeps the issue whole"
    );
}

/// The claim: an issue citing a head another agent grades is given that head whole as a context
/// entry, which its agent's report and its list do not name. At a bound of 120 `widget`'s issue on
/// the root's first head is graded apart from the root's split search unit. Mutation checked: in
/// `context` of `path@query@src/graph.rs`, the filter made to keep nothing, which leaves the agent
/// no context entry; caught.
#[test]
fn worklist_gives_a_head_another_agent_grades_as_a_context_entry() {
    let (_sandbox, out, _) = worklist_out("worklist-context", &["--bound", "120"]);
    let (entries, references) = worklist_entries_of(&out, "issue@widget@on-the-root");
    assert!(
        !references
            .iter()
            .any(|r| r == "design@core-mock@first-head"),
        "the head is graded beside the issue: {references:?}"
    );
    let context = worklist_section(&entries, "## Context entries");
    assert!(
        context.contains("=== design@core-mock@first-head  docs/design.md:")
            && context.contains("It serves `goal@fine-goal`."),
        "{entries}"
    );
    // The split root's own context: the first subject's issue cites the long head, graded apart.
    let (entries, _) = worklist_entries_of(&out, "issue@core-mock@on-both-subjects");
    assert!(
        worklist_section(&entries, "## Context entries")
            .contains("=== design@core-mock@long-head  "),
        "{entries}"
    );
}

/// The claim: every cluster agent holds the title lines of the root's goals, the root alone
/// carrying the register `goal`; a goal agent grades every goal, and no entry of another register.
/// Mutation checked: in `graph` of `path@query@src/graph.rs`, the root's goals filtered by a unit
/// no anchor names, which leaves `widget`'s agent with no title line; caught.
#[test]
fn worklist_gives_cluster_agents_title_lines_and_goal_agents_the_goals() {
    let (_sandbox, out, _) = worklist_out("worklist-titles", &["--bound", "120"]);
    let root_titles = [
        "- goal@fine-goal  A fine goal",
        "- goal@middle-goal  A middle goal",
        "- goal@top-goal  A top goal",
    ];
    let (widget, _) = worklist_entries_of(&out, "design@widget@gears-turn");
    let titles = worklist_section(&widget, "## Goal titles");
    for line in root_titles {
        assert!(titles.contains(line), "{line}: {widget}");
    }
    let (root, references) = worklist_entries_of(&out, "design@core-mock@long-head");
    assert!(
        references.iter().all(|r| worklist_unit(r) == "core-mock"),
        "{references:?}"
    );
    let titles = worklist_section(&root, "## Goal titles");
    for line in root_titles {
        assert!(titles.contains(line), "{line}: {root}");
    }
    let mut goals: Vec<String> = Vec::new();
    for (agent, references) in worklist_agents(&out) {
        if references.iter().any(|r| r.starts_with("goal@")) {
            assert!(
                references.iter().all(|r| r.starts_with("goal@")),
                "{agent} grades goals and other entries: {references:?}"
            );
            goals.extend(references);
        }
    }
    goals.sort();
    assert_eq!(
        goals,
        ["goal@fine-goal", "goal@middle-goal", "goal@top-goal",]
    );
}

/// The claim: where the goals home is a directory, its `README.md`, which holds what the goals
/// share and no goal, is given to the agent that grades the goals, once, above its first goals
/// file, though the goals are split over two files. Mutation checked: in `graph` of
/// `path@query@src/graph.rs`, the goals group's `home_prose` made `String::new()`, which gives the
/// agent no README; caught.
#[test]
fn worklist_gives_a_goal_agent_the_goals_home_s_readme_once() {
    let (sandbox, out) = worklist_project("worklist-goals-home");
    std::fs::remove_file(sandbox.path("docs/goals.md")).expect("the single-file home removed");
    sandbox.write(
        "docs/goals/README.md",
        "# Goals — core-mock\n\n- [Ends](ends.md)\n- [Means](means.md)\n\n\
         A wug is the unit every goal counts.\n",
    );
    sandbox.write(
        "docs/goals/ends.md",
        "# Ends\n\n## A top goal `##top-goal`\n\nThe top.\n",
    );
    sandbox.write(
        "docs/goals/means.md",
        "# Means\n\n## A fine goal `##fine-goal`\n\nIt refines `goal@middle-goal`.\n\n\
         ## A middle goal `##middle-goal`\n\nIt refines `goal@top-goal`.\n",
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (entries, references) = worklist_entries_of(&out, "goal@top-goal");
    assert!(
        references.contains(&"goal@fine-goal".to_string()),
        "one agent grades both files: {references:?}"
    );
    assert_eq!(
        entries
            .matches("A wug is the unit every goal counts.")
            .count(),
        1,
        "{entries}"
    );
    let readme = entries.find("A wug is the unit").expect("the README given");
    let first_goals = entries.find("## Goals: ").expect("a goals group");
    assert!(first_goals < readme, "{entries}");
}

/// The claim: the words of the work come out of the bound, so a bound of 400 with a work of 300
/// words packs as a bound of 100 does; `work.txt` lists the work's file and the subjects, and the
/// one subject `whole-work` where none is named; a file of the work that cannot be read is refused
/// with nothing written; and the line of the bound the work leaves is printed. Mutations checked,
/// in `path@query@src/worklist/inputs.rs`: in `work_load`, `(paths, words, bound.saturating_sub(words))`
/// made `(paths, words, bound + 0 * words)`, which packs as 400; in `write`, the read of a file of
/// the work made to yield an empty text on an error, `std::fs::read_to_string(path)` followed by
/// `.or_else(|_| Ok::<String, std::io::Error>(String::new()))`, which writes a work list over a
/// file that does not exist; and `if !work_paths.is_empty() {` made `if false {`, which prints no
/// line of the bound; each caught.
#[test]
fn worklist_takes_the_work_s_words_out_of_the_bound() {
    let (sandbox, out) = worklist_project("worklist-work");
    let work = out.with_extension("work.md");
    std::fs::write(&work, "word ".repeat(300)).expect("the work");
    let work_text = work.to_string_lossy().into_owned();
    let lines = |dir: &Path, args: &[&str]| -> Vec<String> {
        let dir_text = dir.to_string_lossy().into_owned();
        let mut all = vec!["worklist", "--out", dir_text.as_str()];
        all.extend_from_slice(args);
        let (stdout, stderr, code) = worklist_whole(&sandbox, &all);
        assert_eq!(code, 0, "{stdout}{stderr}");
        stdout
            .lines()
            .filter(|l| l.starts_with("agent-") || l.starts_with("notice:"))
            .map(String::from)
            .collect()
    };
    let with_work = lines(
        &out.join("with"),
        &[
            "--bound",
            "400",
            "--work",
            &work_text,
            "--subject",
            "first-thread",
            "--subject",
            "second-thread",
        ],
    );
    let at_100 = lines(&out.join("at-100"), &["--bound", "100"]);
    let at_400 = lines(&out.join("at-400"), &["--bound", "400"]);
    assert_ne!(at_100, at_400, "the two bounds pack alike");
    assert_eq!(with_work, at_100);
    let (stdout, _, _) = worklist_whole(
        &sandbox,
        &[
            "worklist",
            "--out",
            &out.join("line").to_string_lossy(),
            "--bound",
            "400",
            "--work",
            &work_text,
        ],
    );
    assert!(
        stdout.contains("the work holds 300 words, which leaves 100 of the 400-word bound"),
        "{stdout}"
    );
    let listed = std::fs::read_to_string(out.join("with").join("work.txt")).expect("work.txt");
    let real = work.canonicalize().expect("the work's path");
    assert_eq!(
        listed,
        format!(
            "work {}\nsubject first-thread\nsubject second-thread\n",
            real.display()
        )
    );
    let listed = std::fs::read_to_string(out.join("at-100").join("work.txt")).expect("work.txt");
    assert_eq!(listed, "subject whole-work\n");

    let missing = out.with_extension("no-such-work.md");
    let missing_text = missing.to_string_lossy().into_owned();
    let refused = out.join("refused");
    let refused_text = refused.to_string_lossy().into_owned();
    let (stdout, stderr, code) =
        sandbox.run(&["worklist", "--out", &refused_text, "--work", &missing_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("Nothing was written"), "{stderr}");
    assert!(!refused.exists());
    // A subject that is no id is refused while parsing.
    let (stdout, stderr, code) =
        sandbox.run(&["worklist", "--out", &refused_text, "--subject", "Not An Id"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(!refused.exists());
}

/// The claim: the default bound is 40,000 words: a cluster whose own entries hold more is named by
/// the notice of a 40000-word bound. Mutation checked: `DEFAULT_WORKLIST_BOUND` in
/// `path@cli@src/cli/mod.rs` made 40001, and made 26000; each caught.
#[test]
fn worklist_s_default_bound_is_40000_words() {
    let (sandbox, out) = worklist_project("worklist-default-bound");
    sandbox.write(
        "docs/design.md",
        &format!(
            "{WORKLIST_DESIGN}\n## Third subject\n\n### A huge head `##huge-head`\n\n{}\n",
            "word ".repeat(40_000)
        ),
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(
            "notice: the cluster \"core-mock :: Third subject\" holds 40005 words, above the \
             40000-word bound"
        ),
        "{stdout}"
    );
}

/// AC3: a cluster above the bound goes to an agent alone, and the output names it with its
/// notice. Mutation checked: the partition of groups above the bound removed from `pack`, which
/// packs the long head's cluster with the others.
#[test]
fn worklist_sends_a_cluster_above_the_bound_alone_with_a_notice() {
    let (sandbox, out) = worklist_project("worklist-above");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) =
        worklist_whole(&sandbox, &["worklist", "--out", &out_text, "--bound", "60"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("notice: the cluster \"core-mock :: Second subject\" holds"),
        "{stdout}"
    );
    let line = stdout
        .lines()
        .find(|l| l.contains("Second subject") && l.starts_with("agent-"))
        .expect("the agent of the long cluster");
    assert!(!line.contains(';'), "it shares its agent: {line}");
}

/// The claim: each agent's line names every item it was packed as with that item's load, a search
/// unit packed whole as `unit <name>` and a group of a split one by its name; a group alone on its
/// agent carries the agent's load. Mutation checked: in `plan` of `path@query@src/graph.rs`,
/// `.map(|&u| (format!("unit {}", small[u].0), small[u].2))` made
/// `.map(|&u| (small[u].0.clone(), small[u].2))`, which drops the word `unit`; caught.
#[test]
fn worklist_prints_each_item_with_its_load() {
    let (_sandbox, _out, stdout) = worklist_out("worklist-loads", &["--bound", "60"]);
    let lines = worklist_lines(&stdout);
    let (_, load, items) = lines
        .iter()
        .find(|(_, _, items)| {
            items
                .iter()
                .any(|(n, _)| n == "core-mock :: Second subject")
        })
        .unwrap_or_else(|| panic!("no agent of the long cluster: {stdout}"));
    assert_eq!(items, &[("core-mock :: Second subject".to_string(), *load)]);
    assert!(
        lines
            .iter()
            .any(|(_, _, items)| items.iter().any(|(n, _)| n == "unit notes")),
        "{stdout}"
    );
}

/// AC4: `worklist --out` over a tree that stops before the last phase exits 2 and writes
/// nothing; the test plants a phase-2 finding, a missing home. Mutation checked: the call of
/// `complete_working_tree` removed from `write`, which writes the work list.
#[test]
fn worklist_refuses_an_incomplete_model_and_writes_nothing() {
    let (sandbox, out) = worklist_project("worklist-incomplete");
    std::fs::remove_file(sandbox.path("widget/docs/tripwires.md")).expect("a home to remove");
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("the model is incomplete"), "{stderr}");
    assert!(!out.exists());
}

/// The refusals before the first write: a directory inside the project, a directory that holds
/// a file, and a seed that names no entry. Mutation checked: the inside-the-project test removed
/// from `write`, which writes into the project.
#[test]
fn worklist_refuses_a_directory_it_must_not_write_and_an_unknown_seed() {
    let (sandbox, out) = worklist_project("worklist-refusals");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", "inside"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("inside the project"), "{stderr}");
    assert!(!sandbox.path("inside").exists());

    std::fs::create_dir_all(&out).expect("the directory");
    std::fs::write(out.join("left.txt"), "x").expect("a file in it");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("not empty"), "{stderr}");
    std::fs::remove_dir_all(&out).expect("cleared");

    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@no-such-head",
    ]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("names no entry"), "{stderr}");
    assert!(!out.exists());
}

/// A directory reached through a link to the project, one that does not exist yet, is still
/// inside the project, and is refused. Mutation checked: the walk up to the deepest existing
/// ancestor removed from `absolute`, which compares the new path by its spelling and writes into
/// the project.
#[test]
fn worklist_refuses_a_new_directory_under_a_link_into_the_project() {
    let (sandbox, out) = worklist_project("worklist-link");
    let link = out.with_extension("link");
    link_dir(sandbox.path(""), &link);
    let target = link.join("new-list");
    let target_text = target.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &target_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("inside the project"), "{stderr}");
    assert!(!sandbox.path("new-list").exists());
}

/// The snapshot holds, for every entry of the record, the text `show` prints for it, its own text
/// and its inbound list as two fenced blocks, over the same tree. Mutation checked: in `snapshot`
/// of `path@query@src/worklist/format.rs`, the inbound list written as the own text,
/// `fenced("text", &inbound)` made `fenced("text", &own)`; caught.
#[test]
fn worklist_snapshot_holds_the_show_text_of_every_entry() {
    let (sandbox, out) = worklist_project("worklist-snapshot");
    // An entry holding a fence of three backticks, so the snapshot's own fence must be longer.
    sandbox.write(
        "docs/open-issues/with-a-fence.md",
        &worklist_issue("`goal@top-goal`, run as\n\n```sh\nklarch check\n```\n"),
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let snapshot = worklist_snapshot(&out);
    let listed: std::collections::BTreeSet<String> =
        std::fs::read_to_string(out.join("agents.txt"))
            .expect("agents.txt")
            .lines()
            .map(|l| l.split(' ').nth(2).expect("a reference").to_string())
            .collect();
    let held: std::collections::BTreeSet<String> =
        snapshot.iter().map(|(r, _, _)| r.clone()).collect();
    assert_eq!(
        held, listed,
        "the snapshot holds every entry the work list lists, once"
    );
    assert_eq!(held.len(), snapshot.len(), "no entry twice");
    for (reference, own, inbound) in &snapshot {
        let (shown, stderr, code) = sandbox.run(&["show", reference]);
        assert_eq!(code, 0, "{reference}: {shown}{stderr}");
        assert_eq!(&format!("{own}\n\n{inbound}\n"), &shown, "{reference}");
        assert!(inbound.starts_with("referenced "), "{reference}: {inbound}");
    }
    assert!(
        snapshot
            .iter()
            .any(|(r, own, _)| r.ends_with("with-a-fence") && own.contains("```sh")),
        "the entry holding a fence is whole"
    );
    // The inbound lists are compared, not only the bodies: one entry here is cited.
    assert!(
        snapshot
            .iter()
            .any(|(_, _, inbound)| inbound.contains("referenced at:")),
        "no entry of the snapshot is cited"
    );
}

/// Every `entries.md` of a work list, each under a line naming its agent, in agent order.
fn worklist_entries_files(out: &Path) -> String {
    let mut agents: Vec<PathBuf> = std::fs::read_dir(out)
        .expect("the work list")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("entries.md").exists())
        .collect();
    agents.sort_by_key(|p| {
        let name = p
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        name.trim_start_matches("agent-")
            .parse::<usize>()
            .expect("agent-<n>")
    });
    let mut all = String::new();
    for agent in agents {
        let name = agent
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        all.push_str(&format!("==== {name}/entries.md\n"));
        all.push_str(&std::fs::read_to_string(agent.join("entries.md")).expect("entries"));
    }
    all
}

/// The claim, a regression guard: the files the searchers read hold no part of the snapshot, the
/// inbound lists `show` prints, so the snapshot adds nothing to an agent's load. Mutation checked:
/// in `entry_block` of `path@query@src/worklist/write.rs`, the line `referenced by nothing` appended
/// after each entry's closing fence; caught.
#[test]
fn worklist_entries_files_hold_no_inbound_list() {
    let (_sandbox, out, _) = worklist_out(
        "worklist-entries-no-inbound",
        &["--seed", "design@core-mock@first-head", "--bound", "60"],
    );
    let entries = worklist_entries_files(&out);
    assert!(entries.contains("==== agent-1/entries.md"), "{entries}");
    assert!(
        !entries.contains("referenced at:") && !entries.contains("referenced by nothing"),
        "{entries}"
    );
    let shown = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    assert!(shown.contains("referenced at:"), "{shown}");
}

/// The claim: a file of the work given twice, by a relative and by an absolute path, is counted
/// and listed once. Mutation checked: in `work_load` of `path@query@src/worklist/inputs.rs`,
/// `if paths.contains(real) {` made `if false {`, which counts 600 words and lists two lines;
/// caught.
#[test]
fn worklist_counts_and_lists_a_file_of_the_work_once() {
    let (sandbox, out) = worklist_project("worklist-work-once");
    let work = out.with_extension("work.md");
    std::fs::write(&work, "word ".repeat(300)).expect("the work");
    let absolute = work.to_string_lossy().into_owned();
    // The sandbox and the work sit in one temporary directory, the sandbox's root the working
    // directory of the run.
    let relative = format!("../{}", work.file_name().expect("a name").to_string_lossy());
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &[
            "worklist", "--out", &out_text, "--bound", "400", "--work", &absolute, "--work",
            &relative,
        ],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("the work holds 300 words, which leaves 100 of the 400-word bound"),
        "{stdout}"
    );
    let listed = std::fs::read_to_string(out.join("work.txt")).expect("work.txt");
    let real = work.canonicalize().expect("the work's path");
    assert_eq!(
        listed,
        format!("work {}\nsubject whole-work\n", real.display())
    );
}

/// The claim: a group alone above the bound is named by a notice only where its own entries
/// exceed the bound, a cluster, a remainder and a goals file each by its own notice. At 120 the
/// root's first subject is above the bound by its context entry and title lines alone, and gets
/// no notice; at 20 the root's remainder and its goals file hold more words of their own than the
/// bound. Mutation checked: in `notice` of `path@query@src/worklist/write.rs`, `if own <= bound {` made
/// `if false {`, which names the first subject at 120; caught.
#[test]
fn worklist_names_a_group_above_the_bound_only_by_its_own_entries() {
    let (_sandbox, _out, stdout) = worklist_out("worklist-notices-120", &["--bound", "120"]);
    let first = worklist_lines(&stdout)
        .into_iter()
        .find(|(_, _, items)| items.iter().any(|(n, _)| n == "core-mock :: First subject"))
        .unwrap_or_else(|| panic!("no agent of the first subject: {stdout}"));
    assert!(
        first.1 > 120,
        "the first subject is within the bound: {stdout}"
    );
    assert!(!stdout.contains("First subject\" holds"), "{stdout}");
    let (_sandbox, _out, stdout) = worklist_out("worklist-notices-20", &["--bound", "20"]);
    assert!(
        stdout.contains("notice: the remainder of core-mock holds ")
            && stdout.contains("notice: the goals of \"core-mock :: docs/goals.md\" hold "),
        "{stdout}"
    );
}

/// The claim: a goal agent's entries file gives each goals file's prose above its first goal,
/// before the goals. Mutation checked: in `render` of `path@query@src/worklist/write.rs`,
/// `if !prose.is_empty() {` made `if false {`, which leaves the prose out; caught.
#[test]
fn worklist_gives_a_goal_agent_the_goals_file_s_prose() {
    let (_sandbox, out, _) = worklist_out("worklist-goals-prose", &[]);
    let (entries, _) = worklist_entries_of(&out, "goal@fine-goal");
    let section = worklist_section(&entries, "## Goals: core-mock :: docs/goals.md");
    let prose = section
        .find("The goals file above its first goal:")
        .unwrap_or_else(|| panic!("no prose: {entries}"));
    let heading = section
        .find("# Goals — core-mock")
        .expect("the file's heading");
    let goal = section.find("=== goal@fine-goal  ").expect("the goal");
    assert!(prose < heading && heading < goal, "{section}");
}

/// The references `agents.txt` marks `changed-since`.
fn worklist_changed(out: &Path) -> Vec<String> {
    worklist_marks(out)
        .into_iter()
        .filter(|(_, marks)| marks.iter().any(|m| m == "changed-since"))
        .map(|(reference, _)| reference)
        .collect()
}

/// The claim: `--since` marks exactly the entries whose file differs between the commit it names
/// and the work tree: a file a later commit changed, one changed and not staged, an untracked one
/// and the new path of a rename; no other entry. The mark is in `agents.txt`, after the seed mark,
/// and on the entry's `===` line in its entries file, and the run names the commit by its subject.
/// Over `HEAD`, only the changes of the work tree are marked. A branch named `docs`, like a
/// directory at the project's root, gives the marks and the subject of the commit it names.
/// Mutation checked for the last: in `write` of `path@query@src/worklist/write.rs`,
/// `commit_message(manifest.root(), &sha)` made `commit_message(manifest.root(), commit)`, which
/// git refuses as ambiguous; caught. Mutations checked earlier: in
/// `paths_changed_since` of `path@git@src/history.rs`, the `ls-files --others` extension removed,
/// which misses the untracked file; `.args([sha.as_str(), "--"])` made `.args(["HEAD", "--"])`,
/// which misses the later commit's change; in `write` of `path@query@src/worklist/write.rs`,
/// `paths.contains(&e.record.site.file)` made `!paths.contains(&e.record.site.file)`; and in
/// `render`, the push of the changed-since mark in `agents.txt` removed; each caught. The count of
/// changed entries takes the singular for one and the plural for zero and five; mutations checked,
/// in `write`: the condition of the singular, `changed.len() == 1`, made `changed.len() == 0`, and
/// made `changed.len() <= 1`; each caught.
#[test]
fn worklist_since_marks_exactly_the_entries_of_the_files_changed_since_the_commit() {
    let (sandbox, out) = worklist_project("worklist-since");
    worklist_commit(&sandbox, "The base of the audit");
    // A later commit changes the tripwires home.
    sandbox.write(
        "docs/tripwires.md",
        &format!("{WORKLIST_TRIPWIRES}\nA later line.\n"),
    );
    worklist_commit(&sandbox, "A later change");
    // In the work tree: a design file changed and not staged, a rename staged, and an untracked
    // issue, with the issue index regenerated.
    sandbox.write(
        "widget/docs/design/parts.md",
        "# Parts\n\n## The gears\n\n### Gears turn `##gears-turn`\n\nThey do, now.\n\n\
         ## The springs\n\n### Springs coil `##springs-coil`\n\nThey do.\n",
    );
    sandbox.git(&[
        "mv",
        "widget/docs/open-issues/on-the-root.md",
        "widget/docs/open-issues/on-the-root-moved.md",
    ]);
    sandbox.write(
        "docs/open-issues/an-untracked-one.md",
        &worklist_issue("`goal@top-goal`"),
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let base = String::from_utf8(
        sandbox
            .git_command(&["rev-parse", "HEAD~1"])
            .output()
            .expect("git runs")
            .stdout,
    )
    .expect("a sha")
    .trim()
    .to_string();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &[
            "worklist",
            "--out",
            &out_text,
            "--since",
            &base,
            "--seed",
            "design@widget@gears-turn",
        ],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(
        worklist_changed(&out),
        [
            "design@widget@gears-turn",
            "design@widget@springs-coil",
            "issue@core-mock@an-untracked-one",
            "issue@widget@on-the-root-moved",
            "tripwire@core-mock@first-premise",
        ]
    );
    assert_eq!(
        worklist_marks(&out)["design@widget@gears-turn"],
        ["seed", "changed-since"]
    );
    assert!(
        stdout.contains("5 entries changed since the commit \"The base of the audit\""),
        "{stdout}"
    );
    let (entries, _) = worklist_entries_of(&out, "design@widget@gears-turn");
    assert!(
        entries
            .lines()
            .any(|l| l.starts_with("=== design@widget@gears-turn  ")
                && l.ends_with("  changed-since")),
        "{entries}"
    );
    assert!(
        entries
            .lines()
            .filter(|l| l.starts_with("=== design@core-mock@"))
            .all(|l| !l.ends_with("changed-since")),
        "{entries}"
    );
    let head = sandbox.outside("head");
    let head_text = head.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &["worklist", "--out", &head_text, "--since", "HEAD"],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(
        worklist_changed(&head),
        [
            "design@widget@gears-turn",
            "design@widget@springs-coil",
            "issue@core-mock@an-untracked-one",
            "issue@widget@on-the-root-moved",
        ]
    );
    std::fs::remove_dir_all(&head).expect("cleared");
    // A branch named like a directory at the project's root: the revision is resolved once, and
    // every later question names the commit by its full object name, which git never reads as a
    // path.
    sandbox.git(&["branch", "docs", &base]);
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &["worklist", "--out", &head_text, "--since", "docs"],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(worklist_changed(&head), worklist_changed(&out));
    assert!(
        stdout.contains("5 entries changed since the commit \"The base of the audit\""),
        "{stdout}"
    );
    std::fs::remove_dir_all(&head).expect("cleared");
    // One entry changed: the count takes the singular.
    worklist_commit(&sandbox, "The later base");
    sandbox.write(
        "docs/tripwires.md",
        &format!("{WORKLIST_TRIPWIRES}\nA later line.\nAnother line.\n"),
    );
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &["worklist", "--out", &head_text, "--since", "HEAD"],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(
        worklist_changed(&head),
        ["tripwire@core-mock@first-premise"]
    );
    assert!(
        stdout.contains("1 entry changed since the commit \"The later base\""),
        "{stdout}"
    );
    std::fs::remove_dir_all(&head).expect("cleared");
    // No entry changed: the count takes the plural.
    worklist_commit(&sandbox, "The last base");
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &["worklist", "--out", &head_text, "--since", "HEAD"],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(worklist_changed(&head).is_empty(), "{stdout}");
    assert!(
        stdout.contains("0 entries changed since the commit \"The last base\""),
        "{stdout}"
    );
}

/// The claim: a `--since` git cannot resolve to one commit, a name of none or a range, stops the
/// run with exit 2, naming the git command that failed and git's own reason, and writes nothing.
/// Mutation checked, in `commit_of` of `path@git@src/repository.rs`: `let object = ask(revision)?;` made
/// `let object = ask(revision).unwrap_or_else(|_| "HEAD".to_string());`, which resolves every
/// revision; caught.
#[test]
fn worklist_since_a_revision_git_cannot_resolve_stops_with_git_s_reason() {
    let (sandbox, out) = worklist_project("worklist-since-refused");
    worklist_commit(&sandbox, "The base");
    let out_text = out.to_string_lossy().into_owned();
    for revision in ["nowhere-at-all", "HEAD..HEAD"] {
        let (stdout, stderr, code) =
            sandbox.run(&["worklist", "--out", &out_text, "--since", revision]);
        assert_eq!(code, 2, "{stdout}{stderr}");
        assert!(
            stderr.contains(&format!(
                "--since {revision}: `git rev-parse --verify --end-of-options {revision}` failed"
            )),
            "{stderr}"
        );
        assert!(stderr.contains("Needed a single revision"), "{stderr}");
        assert!(!out.exists(), "nothing written");
    }
}

/// The claim: `--seeds-from` adds as seeds exactly the design entries and the declared-register
/// entries the section "What is already decided" of the plan document cites, its subsection
/// included, beside a `--seed`: no goal, issue or `rejected` entry it cites there, and nothing it
/// cites in another section; `work.txt` names the plan document by its citation and its path; and
/// a path that is no plan document is refused with exit 2, nothing written. The count of seeds
/// from the section counts one a `--seed` also names, `design@core-mock@first-head`, as a
/// regression guard: it counted only the seeds `--seed` had not named before `decided_seeds` took
/// the selection out of `write`, which no mutation of the present code brings back. A plan
/// document with no such section gives no seed, and the run says so. A plan document is named by
/// its directory or by its README.md, a slice's included. Mutations checked, in
/// `scope` of `path@query@src/worklist/scope.rs`: `seeds.extend(&taken);` made `let _ = &taken;`, which
/// takes no seed; the refusal `let Some((citation, rel)) = found else {` given the citation
/// `spec@plans@x` for any path; and, in `summary`, `if *has_section {` made `if true {`; each caught. A harvested
/// slice is refused, given by its directory or its README.md; mutation checked: the refusal's
/// condition `frozen_file(manifest, rel)` made `false`, caught. The count takes the singular for
/// one seed, the slice's, and the plural for two, the spec's, and for none, a spec whose section
/// cites only a goal; mutations checked, in `summary`: `if *taken == 1 { "seed" }` made
/// `if *taken == 0 { "seed" }`, and made `if *taken <= 1 { "seed" }`; each caught.
#[test]
fn worklist_seeds_from_takes_the_decided_section_s_design_and_declared_entries() {
    let (sandbox, out) = worklist_audit_project("worklist-seeds-from");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seeds-from",
        "docs/plans/specs/an-audit",
        "--seed",
        "design@widget@gears-turn",
        "--seed",
        "design@core-mock@first-head",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let seeds: Vec<String> = worklist_marks(&out)
        .into_iter()
        .filter(|(_, marks)| marks.first().is_some_and(|m| m == "seed"))
        .map(|(reference, _)| reference)
        .collect();
    assert_eq!(
        seeds,
        [
            "design@core-mock@first-head",
            "design@widget@gears-turn",
            "rule@alpha-topic@alpha-rule",
        ]
    );
    assert!(
        stdout
            .contains("spec@plans@an-audit: 2 seeds from its section \"What is already decided\""),
        "{stdout}"
    );
    let work = std::fs::read_to_string(out.join("work.txt")).expect("work.txt");
    let spec_line = work
        .lines()
        .find(|l| l.starts_with("spec "))
        .unwrap_or_else(|| panic!("no spec line: {work}"));
    let named = spec_line
        .strip_prefix("spec spec@plans@an-audit ")
        .map(Path::new)
        .unwrap_or_else(|| panic!("no path: {spec_line}"));
    assert!(
        named.is_absolute() && named.ends_with("docs/plans/specs/an-audit/README.md"),
        "{spec_line}"
    );
    // A slice is a plan document too, its own README.md holding its section, given by its
    // directory or by its README.md.
    for (list, slice) in [
        ("slice", "docs/plans/milestones/a-milestone/a-slice"),
        (
            "slice-readme",
            "docs/plans/milestones/a-milestone/a-slice/README.md",
        ),
    ] {
        let at = sandbox.outside(list);
        let at_text = at.to_string_lossy().into_owned();
        let (stdout, stderr, code) =
            sandbox.run(&["worklist", "--out", &at_text, "--seeds-from", slice]);
        assert_eq!(code, 0, "{slice}: {stdout}{stderr}");
        assert!(
            stdout.contains(
                "spec@a-milestone@a-slice: 1 seed from its section \"What is already decided\""
            ),
            "{slice}: {stdout}"
        );
        let seeds: Vec<String> = worklist_marks(&at)
            .into_iter()
            .filter(|(_, marks)| marks.first().is_some_and(|m| m == "seed"))
            .map(|(reference, _)| reference)
            .collect();
        assert_eq!(seeds, ["design@widget@springs-coil"], "{slice}");
    }
    let refused = sandbox.outside("refused");
    let refused_text = refused.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &refused_text,
        "--seeds-from",
        "docs/plans/specs/no-section/README.md",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(
            "spec@plans@no-section: no section \"What is already decided\", so no seed from it"
        ),
        "{stdout}"
    );
    assert!(
        !worklist_marks(&refused)
            .values()
            .any(|marks| marks.first().is_some_and(|m| m == "seed")),
        "no seed"
    );
    std::fs::remove_dir_all(&refused).expect("cleared");
    // A section that cites nothing a seed can be gives no seed, and the count takes the plural.
    sandbox.write(
        "docs/plans/specs/no-seed/README.md",
        "# A spec whose decided section cites a goal alone\n\n## Status and audience\n\nNone.\n\n\
         ## What is already decided\n\n- `goal@top-goal`\n",
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &refused_text,
        "--seeds-from",
        "docs/plans/specs/no-seed",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("spec@plans@no-seed: 0 seeds from its section \"What is already decided\""),
        "{stdout}"
    );
    std::fs::remove_dir_all(&refused).expect("cleared");
    for path in ["docs/design.md", "docs/plans/specs/missing/README.md"] {
        let (stdout, stderr, code) =
            sandbox.run(&["worklist", "--out", &refused_text, "--seeds-from", path]);
        assert_eq!(code, 2, "{stdout}{stderr}");
        assert!(
            stderr.contains("no plan document of the project"),
            "{stderr}"
        );
        assert!(!refused.exists(), "nothing written");
    }
    // A harvested slice landed, and its audit was done while it was live: it is refused, by its
    // directory as by its README.md, though its README.md holds the section.
    sandbox.write(
        "docs/plans/milestones/a-milestone/harvested/a-landed-slice/README.md",
        "# A landed slice\n\n## Builds\n\nNone.\n\n## What is already decided\n\n\
         - `design@widget@springs-coil`\n",
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    for path in [
        "docs/plans/milestones/a-milestone/harvested/a-landed-slice",
        "docs/plans/milestones/a-milestone/harvested/a-landed-slice/README.md",
    ] {
        let (stdout, stderr, code) =
            sandbox.run(&["worklist", "--out", &refused_text, "--seeds-from", path]);
        assert_eq!(code, 2, "{path}: {stdout}{stderr}");
        assert!(
            stderr.contains("a harvested slice, under its milestone's harvested/, is landed"),
            "{stderr}"
        );
        assert!(!refused.exists(), "nothing written");
    }
}

/// The claim: `--out` refuses, with exit 2 and nothing written, a file of the work and a plan
/// document whose path holds a line break, which `work.txt`, one item per line, cannot list; and
/// `--titles` refuses the same plan document, naming the file as `--out`'s, since it writes none.
/// The project is a copy whose own directory's name holds one. Mutations checked, in
/// `path@query@src/worklist/inputs.rs` and `path@query@src/worklist/scope.rs`: in `read_work`,
/// `refuse_a_line_break("the file of the work", &real, WORK_FILE)?;` removed; in `scope`, the
/// call of `refuse_a_line_break` for `--seeds-from` removed, and its `&format!("{WORK_FILE}` of
/// `--out")` made `WORK_FILE`; in `refuse_a_line_break`, `.contains(['\n', '\r'])` made
/// `.contains(['\r'])`; each caught.
///
/// Windows refuses the name, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn worklist_refuses_a_path_of_the_work_holding_a_line_break() {
    let (sandbox, out) = worklist_audit_project("worklist-line\nbreak");
    let out_text = out.to_string_lossy().into_owned();
    for option in ["--work", "--seeds-from"] {
        let (stdout, stderr, code) = sandbox.run(&[
            "worklist",
            "--out",
            &out_text,
            option,
            "docs/plans/specs/an-audit/README.md",
        ]);
        assert_eq!(code, 2, "{option}: {stdout}{stderr}");
        assert!(stderr.contains("its path holds a line break"), "{stderr}");
        assert!(!out.exists(), "nothing written");
    }
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--titles",
        &out_text,
        "--seeds-from",
        "docs/plans/specs/an-audit/README.md",
    ]);
    assert_eq!(code, 2, "--titles: {stdout}{stderr}");
    assert!(
        stderr.contains("its path holds a line break, which `work.txt` of `--out` cannot list"),
        "{stderr}"
    );
    assert!(!out.exists(), "nothing written");
}

/// The claim: a directory given inside the project is refused where the project's manifest was
/// found through a link to it, since the directory is compared by its real path with the
/// project's real root. Mutation checked: in `output_dir` of `path@query@src/worklist/inputs.rs`,
/// `if dir.starts_with(&root) || dir.starts_with(manifest.root()) {` made
/// `if false || dir.starts_with(manifest.root()) {`, which writes into the project; caught.
#[test]
fn worklist_refuses_a_directory_inside_a_project_found_through_a_link() {
    let (sandbox, out) = worklist_project("worklist-linked-root");
    let link = out.with_extension("root-link");
    link_dir(&sandbox.dir, &link);
    let manifest = knowledge_architect::Manifest::find(&link).expect("the manifest");
    let command = knowledge_architect::cli::Command::Worklist(Box::new(
        knowledge_architect::cli::WorklistArgs {
            out: Some(link.join("new-list")),
            verify: None,
            check: None,
            titles: None,
            left_out: None,
            bound: 40000,
            seeds: Vec::new(),
            pull_ins: Vec::new(),
            planned: Vec::new(),
            components: Vec::new(),
            work: Vec::new(),
            subjects: Vec::new(),
            since: None,
            seeds_from: None,
        },
    ));
    let refused = knowledge_architect::cli::run(command, &manifest, &[], &mut []);
    let refusal = refused.expect_err("a directory inside the project");
    assert!(refusal.contains("inside the project"), "{refusal}");
    assert!(!sandbox.path("new-list").exists());
}

/// The claim: a seed is taken in backticks, as a reference is written in a document. Mutation
/// checked: in `named_entries` of `path@query@src/worklist/scope.rs`,
/// `let reference = given.trim().trim_matches('`');` made `let reference = given.trim();`, which
/// refuses the seed as naming no entry; caught.
#[test]
fn worklist_takes_a_seed_in_backticks() {
    let (sandbox, out) = worklist_project("worklist-seed-backticks");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "`design@core-mock@first-head`",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let agents = std::fs::read_to_string(out.join("agents.txt")).expect("agents.txt");
    assert!(agents.contains("design@core-mock@first-head"), "{agents}");
}

/// A sandbox, a work list `worklist --out` wrote outside it, which `--verify` would otherwise
/// answer about with exit 1, and a directory outside it that holds nothing, which `--out` would
/// otherwise write. So the refusal is the only thing that can make these runs exit 2.
fn with_a_work_list(tag: &str) -> (Sandbox, String, PathBuf) {
    let sandbox = Sandbox::new(tag, "dirhome");
    let written = sandbox.outside("written");
    let (out, stderr, code) = sandbox.run(&["worklist", "--out", written.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}{stderr}");
    let fresh = sandbox.outside("fresh");
    (sandbox, written.to_str().unwrap().to_string(), fresh)
}

#[test]
fn worklist_out_with_verify_is_refused() {
    let (sandbox, written, fresh) = with_a_work_list("refused-out-verify");
    let args = [
        "worklist",
        "--out",
        fresh.to_str().unwrap(),
        "--verify",
        &written,
    ];
    refused_with_an_untouched_tree(&sandbox, &args);
    assert!(!fresh.exists(), "the refused run wrote the work list");
}

#[test]
fn worklist_with_neither_out_nor_verify_is_refused() {
    let sandbox = Sandbox::new("refused-worklist-neither", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["worklist"]);
}

#[test]
fn worklist_verify_with_a_bound_is_refused() {
    let (sandbox, written, _) = with_a_work_list("refused-verify-bound");
    refused_with_an_untouched_tree(
        &sandbox,
        &["worklist", "--verify", &written, "--bound", "5"],
    );
}

#[test]
fn worklist_verify_with_a_seed_is_refused() {
    let (sandbox, written, _) = with_a_work_list("refused-verify-seed");
    let args = ["worklist", "--verify", &written, "--seed", "design@a-b@c-d"];
    refused_with_an_untouched_tree(&sandbox, &args);
}

/// The directory holds nothing and lies outside the project, so `--out` would write it were the
/// bound accepted.
#[test]
fn a_value_the_argument_cannot_read_is_refused() {
    let (sandbox, _, fresh) = with_a_work_list("refused-unreadable");
    let args = [
        "worklist",
        "--out",
        fresh.to_str().unwrap(),
        "--bound",
        "many",
    ];
    refused_with_an_untouched_tree(&sandbox, &args);
    assert!(!fresh.exists(), "the refused run wrote the work list");
}

/// The claim: `cli::run` hands `worklist --out` the checker directories it is given, so the
/// snapshot's inbound list of an entry holds no site in an unbound string literal under one of
/// them; with none, it does. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `query::worklist(manifest, &worklist_mode(&args)?, checker)` made
/// `query::worklist(manifest, &worklist_mode(&args)?, &[])`; caught.
#[test]
fn run_hands_worklist_the_checker_directories() {
    let (sandbox, out) = worklist_project("run-checker-worklist");
    sandbox.write(
        "tool/src/lib.rs",
        &a_tool_citing("design@core-mock@first-head"),
    );
    sandbox.stage();
    let manifest = knowledge_architect::Manifest::find(&sandbox.dir).expect("the manifest");
    let tool = sandbox.path("tool");
    let shown = |dir: &Path, checker: &[&Path]| {
        let command = knowledge_architect::cli::Command::Worklist(Box::new(
            knowledge_architect::cli::WorklistArgs {
                out: Some(dir.to_path_buf()),
                verify: None,
                check: None,
                titles: None,
                left_out: None,
                bound: 40000,
                seeds: Vec::new(),
                pull_ins: Vec::new(),
                planned: Vec::new(),
                components: Vec::new(),
                work: Vec::new(),
                subjects: Vec::new(),
                since: None,
                seeds_from: None,
            },
        ));
        let code = knowledge_architect::cli::run(command, &manifest, checker, &mut [])
            .expect("the work list is written");
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        std::fs::read_to_string(dir.join("shown.md")).expect("shown.md")
    };
    let covered = shown(&out, &[&tool]);
    assert!(
        covered.contains("=== design@core-mock@first-head"),
        "{covered}"
    );
    assert!(!covered.contains("tool/src/lib.rs"), "{covered}");
    let live_dir = out.with_extension("live");
    let live = shown(&live_dir, &[]);
    assert!(live.contains("tool/src/lib.rs:2"), "{live}");
}

/// Universal principles and assumptions of the root, two of them sharing the slug `shared-slug`,
/// so a run with no planned file selects all four.
const MIXED_PRINCIPLES: &str = "# Principles — core-mock\n\nThe principles' own prose.\n\n\
    ### A shared rule `##shared-slug`\n\nRule one two three.\n\n**Applies to:**\n\n- `*`\n\n\
    ### Another rule `##another-rule`\n\nRule four five six.\n\n**Applies to:**\n\n- `*`\n";

const MIXED_ASSUMPTIONS: &str = "# Assumptions — core-mock\n\nThe assumptions' own prose.\n\n\
    ### A shared premise `##shared-slug`\n\nPremise one two three.\n\n**Applies to:**\n\n- `*`\n\n\
    ### Another premise `##another-premise`\n\nPremise four five.\n\n**Applies to:**\n\n- `*`\n";

/// The scoped identities the mixed fixture selects, written out apart from the selection.
const MIXED_SCOPED: &[&str] = &[
    "assumption@another-premise",
    "assumption@shared-slug",
    "principle@another-rule",
    "principle@shared-slug",
];

/// Each agent of a work list with the principles and assumptions it grades, agents grading
/// neither left out.
fn scoped_agents(out: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    worklist_agents(out)
        .into_iter()
        .map(|(agent, refs)| {
            let scoped: Vec<String> = refs
                .into_iter()
                .filter(|r| r.starts_with("principle@") || r.starts_with("assumption@"))
                .collect();
            (agent, scoped)
        })
        .filter(|(_, refs)| !refs.is_empty())
        .collect()
}

/// The claim: under the default bound one foundations agent grades both scoped kinds, each file
/// under its own heading with its own prose once, its load the sum of the two files' loads; under
/// a bound each file fits alone but not both, the files go to two agents, each with its own
/// heading and prose alone and its load its file's; under a bound neither fits, each file gets a
/// notice. In every run each selected identity is graded on exactly one line, the set the fixture
/// expects, and no cluster or goal agent grades one. Plausible wrong implementations this
/// catches: assumptions packed in a family of their own, a file's heading or prose given to the
/// agent of the other file, the two `shared-slug` identities merged, and a load counting a file
/// twice or not at all.
#[test]
fn worklist_packs_principles_and_assumptions_into_one_family() {
    let (sandbox, _) = worklist_project("worklist-mixed-packing");
    sandbox.write("docs/principles.md", MIXED_PRINCIPLES);
    sandbox.write("docs/assumptions.md", MIXED_ASSUMPTIONS);
    sandbox.stage();
    let run = |name: &str, bound: Option<usize>| -> (PathBuf, String) {
        let dir = sandbox.outside(name);
        let dir_text = dir.to_string_lossy().into_owned();
        let bound_text = bound.map(|b| b.to_string());
        let mut args = vec!["worklist", "--out", dir_text.as_str()];
        if let Some(b) = &bound_text {
            args.extend(["--bound", b.as_str()]);
        }
        let (stdout, stderr, code) = sandbox.run(&args);
        assert_eq!(code, 0, "{name}: {stdout}{stderr}");
        let mut graded: Vec<String> = scoped_agents(&dir).into_values().flatten().collect();
        graded.sort();
        assert_eq!(graded, MIXED_SCOPED, "{name}: {stdout}");
        (dir, stdout)
    };
    let principles = "## Principles: core-mock :: docs/principles.md";
    let assumptions = "## Assumptions: core-mock :: docs/assumptions.md";
    let group_load = |stdout: &str, file: &str| -> usize {
        worklist_lines(stdout)
            .into_iter()
            .flat_map(|(_, _, items)| items)
            .find(|(n, _)| n == &format!("core-mock :: {file}"))
            .unwrap_or_else(|| panic!("no item of {file}: {stdout}"))
            .1
    };

    // A bound no file fits: each file alone, each with its notice, which gives the files' loads.
    let (_, tiny) = run("mixed-tiny", Some(1));
    let (lp, la) = (
        group_load(&tiny, "docs/principles.md"),
        group_load(&tiny, "docs/assumptions.md"),
    );
    for file in ["docs/principles.md", "docs/assumptions.md"] {
        assert!(
            tiny.lines()
                .any(|l| l.starts_with("notice: ") && l.contains(&format!("core-mock :: {file}"))),
            "no notice of {file}: {tiny}"
        );
    }

    // The default bound: one agent grades all four, with both headings and both proses once.
    let (whole, stdout) = run("mixed-whole", None);
    let agents = scoped_agents(&whole);
    assert_eq!(agents.len(), 1, "{agents:?}");
    let (agent, _) = agents.into_iter().next().expect("one agent");
    let entries = std::fs::read_to_string(whole.join(&agent).join("entries.md")).expect("entries");
    for text in [
        principles,
        assumptions,
        "The principles' own prose.",
        "The assumptions' own prose.",
    ] {
        assert_eq!(entries.matches(text).count(), 1, "{text}: {entries}");
    }
    let report = std::fs::read_to_string(whole.join(&agent).join("report.md")).expect("report");
    assert!(
        report.contains(principles) && report.contains(assumptions),
        "{report}"
    );
    let (_, load, _) = worklist_lines(&stdout)
        .into_iter()
        .find(|(a, _, _)| a == &agent)
        .unwrap_or_else(|| panic!("no line of {agent}: {stdout}"));
    assert_eq!(load, lp + la, "{stdout}");

    // A bound each file fits alone and both together do not: two agents, one file each.
    let bound = lp.max(la);
    assert!(lp + la > bound);
    let (split, stdout) = run("mixed-split", Some(bound));
    let agents = scoped_agents(&split);
    assert_eq!(agents.len(), 2, "{agents:?}: {stdout}");
    for (agent, refs) in agents {
        let entries =
            std::fs::read_to_string(split.join(&agent).join("entries.md")).expect("entries");
        let kind = refs[0].split('@').next().expect("a kind");
        assert!(refs.iter().all(|r| r.starts_with(kind)), "{refs:?}");
        let (own, other, prose, other_prose, file_load) = if kind == "principle" {
            (
                principles,
                assumptions,
                "The principles' own",
                "The assumptions' own",
                lp,
            )
        } else {
            (
                assumptions,
                principles,
                "The assumptions' own",
                "The principles' own",
                la,
            )
        };
        assert!(
            entries.contains(own) && entries.contains(prose),
            "{agent}: {entries}"
        );
        assert!(
            !entries.contains(other) && !entries.contains(other_prose),
            "{agent}: {entries}"
        );
        let (_, load, _) = worklist_lines(&stdout)
            .into_iter()
            .find(|(a, _, _)| a == &agent)
            .unwrap_or_else(|| panic!("no line of {agent}: {stdout}"));
        assert_eq!(load, file_load, "{agent}: {stdout}");
    }
    assert!(
        !stdout.lines().any(|l| l.starts_with("notice: ")
            && l.contains("core-mock :: docs/")
            && !l.contains("goals")),
        "a file within the bound got a notice: {stdout}"
    );
}

/// The claim: where both scoped homes are directories, the agent grading both kinds is given each
/// home's `README.md`, its words charged once per home, even where the two hold the same text: with
/// identical introductions the text is delivered twice and the agent's load equals that of a run
/// whose introductions differ in one word. A plausible wrong implementation this targets, no
/// mutation recorded yet: introductions deduplicated by their text, which delivers or charges one
/// of two sources.
#[test]
fn worklist_gives_each_scoped_home_s_readme_once_by_its_source() {
    let readme = "# Foundations\n\n- [Foundations](foundations.md)\n\n\
                  A wug is the unit every foundation counts.\n";
    let run = |tag: &str, assumptions_readme: &str| -> (String, usize) {
        let (sandbox, out) = worklist_project(tag);
        for home in ["docs/principles.md", "docs/assumptions.md"] {
            std::fs::remove_file(sandbox.path(home)).expect("the file home removed");
        }
        sandbox.write("docs/principles/README.md", readme);
        sandbox.write(
            "docs/principles/foundations.md",
            "# Foundations\n\n### A rule `##a-rule`\n\nRule.\n\n**Applies to:**\n\n- `*`\n",
        );
        sandbox.write("docs/assumptions/README.md", assumptions_readme);
        sandbox.write(
            "docs/assumptions/foundations.md",
            "# Foundations\n\n### A premise `##a-premise`\n\nPremise.\n\n\
             **Applies to:**\n\n- `*`\n",
        );
        sandbox.stage();
        let out_text = out.to_string_lossy().into_owned();
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
        assert_eq!(code, 0, "{tag}: {stdout}{stderr}");
        let (entries, references) = worklist_entries_of(&out, "principle@a-rule");
        assert!(
            references.contains(&"assumption@a-premise".to_string()),
            "{tag}: one agent grades both kinds: {references:?}"
        );
        let agent = worklist_agents(&out)
            .into_iter()
            .find(|(_, r)| r.iter().any(|r| r == "principle@a-rule"))
            .expect("its agent")
            .0;
        let (_, load, _) = worklist_lines(&stdout)
            .into_iter()
            .find(|(a, _, _)| a == &agent)
            .unwrap_or_else(|| panic!("no line of {agent}: {stdout}"));
        (entries, load)
    };
    let (same, same_load) = run("worklist-scoped-homes-same", readme);
    assert_eq!(
        same.matches("A wug is the unit every foundation counts.")
            .count(),
        2,
        "{same}"
    );
    let (distinct, distinct_load) = run(
        "worklist-scoped-homes-distinct",
        &readme.replace("wug", "zog"),
    );
    assert_eq!(
        distinct.matches("A wug is the unit").count(),
        1,
        "{distinct}"
    );
    assert_eq!(
        distinct.matches("A zog is the unit").count(),
        1,
        "{distinct}"
    );
    assert_eq!(same_load, distinct_load);
}
