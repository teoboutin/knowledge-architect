//! `klarch worklist`, run as a caller runs it, per
//! `design@query@worklist-writes-and-verifies-the-reports` and
//! `design@query@worklist-check-judges-one-report`.
//!
//! Each test runs in a copy of the worklist project, `support::worklist_project`, or of a project a
//! test builds, as the tests of `path@testing@tests/binary.rs` do.

mod links;
mod support;

use links::link_dir;
use std::path::{Path, PathBuf};
use support::{worklist_issue, worklist_project, Sandbox, WORKLIST_DESIGN, WORKLIST_TRIPWIRES};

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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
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

/// A work list written by `--out` with `args`, its stdout, and its directory; `tag` names it.
fn worklist_out(tag: &str, args: &[&str]) -> (Sandbox, PathBuf, String) {
    let (sandbox, out) = worklist_project(tag);
    let out_text = out.to_string_lossy().into_owned();
    let mut all = vec!["worklist", "--out", out_text.as_str()];
    all.extend_from_slice(args);
    let (stdout, stderr, code) = sandbox.run(&all);
    assert_eq!(code, 0, "{stdout}{stderr}");
    (sandbox, out, stdout)
}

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

/// The claim: the words of the work come out of the bound, so a bound of 400 with a work of 300
/// words packs as a bound of 100 does; `work.txt` lists the work's file and the subjects, and the
/// one subject `whole-work` where none is named; a file of the work that cannot be read is refused
/// with nothing written; and the line of the bound the work leaves is printed. Mutations checked,
/// in `path@query@src/worklist/write.rs`: in `work_load`, `(paths, words, bound.saturating_sub(words))`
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
        let (stdout, stderr, code) = sandbox.run(&all);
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
    let (stdout, _, _) = sandbox.run(&[
        "worklist",
        "--out",
        &out.join("line").to_string_lossy(),
        "--bound",
        "400",
        "--work",
        &work_text,
    ]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text, "--bound", "60"]);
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

/// The snapshot of a work list, as each reference with its own text and its inbound list, in the
/// file's order.
fn worklist_snapshot(out: &Path) -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    let mut entries = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(reference) = line.strip_prefix("=== ") else {
            continue;
        };
        let mut blocks = Vec::new();
        for _ in 0..2 {
            assert_eq!(
                lines.next(),
                Some(""),
                "{reference}: a blank line before each block"
            );
            let open = lines.next().expect("a fence");
            let fence = open.strip_suffix("text").expect("a fence opening `text`");
            let mut block = Vec::new();
            for line in lines.by_ref() {
                if line == fence {
                    break;
                }
                block.push(line);
            }
            blocks.push(block.join("\n"));
        }
        let inbound = blocks.pop().expect("an inbound list");
        let own = blocks.pop().expect("an own text");
        entries.push((reference.to_string(), own, inbound));
    }
    entries
}

/// The first eight words of `text`, its whitespace collapsed, or all of them where it has fewer.
fn first_words(text: &str) -> String {
    text.split_whitespace()
        .take(8)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A quotation `--verify` accepts for each entry of a work list: the first eight words of its own
/// body, below the `<reference>  <site>` line of its own text, or the whole of a shorter body.
fn worklist_quotes(out: &Path) -> std::collections::BTreeMap<String, String> {
    worklist_snapshot(out)
        .into_iter()
        .map(|(reference, own, _)| {
            let body = own.split_once('\n').map(|(_, b)| b).unwrap_or("");
            (reference, first_words(body))
        })
        .collect()
}

/// Fill every verdict line of every report of a work list as `fields(reference, quotation)`
/// says, the reference and its seed field kept.
fn fill_reports(out: &Path, fields: impl Fn(&str, &str) -> String) {
    let quotes = worklist_quotes(out);
    for entry in std::fs::read_dir(out).expect("the work list").flatten() {
        let report = entry.path().join("report.md");
        let Ok(text) = std::fs::read_to_string(&report) else {
            continue;
        };
        let mut filled = String::new();
        for line in text.lines() {
            match line.split_once(" | verdict: ") {
                Some((head, _)) if line.starts_with("- ") => {
                    let reference = head[2..].split(" | ").next().expect("a reference");
                    filled.push_str(&format!(
                        "{head} | {}\n",
                        fields(reference, &quotes[reference])
                    ));
                }
                _ => filled.push_str(&format!("{line}\n")),
            }
        }
        std::fs::write(&report, filled).expect("a filled report");
    }
}

/// Fill every report of a work list with `unrelated`, `-`, `none`, a quotation of each entry's own
/// body and a reason.
fn fill_unrelated(out: &Path) {
    fill_reports(out, |_, quote| {
        format!(
            "verdict: unrelated | against: - | action: none | owner-question: | quote: {quote} | \
             reason: none"
        )
    });
}

/// The report holding `reference`, and its text.
fn report_with(out: &Path, reference: &str) -> (PathBuf, String) {
    for entry in std::fs::read_dir(out).expect("the work list").flatten() {
        let report = entry.path().join("report.md");
        if let Ok(text) = std::fs::read_to_string(&report) {
            if text.contains(&format!("- {reference} |")) {
                return (report, text);
            }
        }
    }
    panic!("no report lists {reference}");
}

/// The line of `reference` in `text`, a report.
fn report_line(text: &str, reference: &str) -> String {
    text.lines()
        .find(|l| l.starts_with(&format!("- {reference} |")))
        .expect("its line")
        .to_string()
}

/// `worklist --verify` exits 0 on complete reports; 1 naming the entry for an entry with no
/// verdict, one given two, a verdict outside its register's set and an entry not in the agent's
/// list, and 1 for a report missing `## Decided` or `## Met outside the task`; and 2 on a line it
/// cannot parse, its fields out of order among them. The skeleton closes each report with both
/// sections, in that order, and lists on each line the verdicts its register admits. Mutations
/// checked, in `path@query@src/worklist/`: in `judge_report`,
/// `for section in [DECIDED, MET_OUTSIDE] {`
/// made `for section in [MET_OUTSIDE] {`, which passes a report missing `## Decided`; the line
/// `let Some(parsed) = parse_fields(fields) else {` made
/// `let Some(parsed) = parse_fields(fields) else { continue; }; let Some(()) = Some(()) else {`,
/// which skips a line out of order and reads it as no verdict, exit 1; in `render`,
/// `verdicts(entry.role).join(", ")` made `verdicts(Role::Issue).join(", ")`, and the closing
/// `"\n{DECIDED}\n\n{MET_OUTSIDE}\n\n"` made `"\n{MET_OUTSIDE}\n\n"`; each caught.
#[test]
fn worklist_verify_names_each_gap_of_a_report() {
    let (sandbox, out) = worklist_project("worklist-verify");
    let out_text = out.to_string_lossy().into_owned();
    let (_, _, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0);
    let target = "design@core-mock@first-head";
    let (_, skeleton) = report_with(&out, target);
    assert!(
        skeleton.contains(&format!(
            "- {target} | verdict: constrains, conflicts, unrelated | against: | action: | \
             owner-question: | quote: | reason:\n"
        )) && skeleton.ends_with("\n## Decided\n\n## Met outside the task\n\n"),
        "{skeleton}"
    );
    fill_unrelated(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");

    let (path, text) = report_with(&out, target);
    let line = report_line(&text, target);
    let fields = line.split_once(" | ").expect("fields").1;
    let cases: Vec<(String, &str, i32)> = vec![
        (text.replace(&format!("{line}\n"), ""), "has no verdict", 1),
        (
            text.replace(&line, &format!("{line}\n{line}")),
            "is given 2 verdicts",
            1,
        ),
        (
            text.replace(&line, &line.replace("verdict: unrelated", "verdict: maybe")),
            "is no verdict",
            1,
        ),
        (
            text.replace(
                &line,
                &format!("{line}\n- design@core-mock@not-given | {fields}"),
            ),
            "is not an entry of",
            1,
        ),
        (
            text.replace("## Met outside the task", "## Something else"),
            "no section `## Met outside the task`",
            1,
        ),
        (
            text.replace("## Decided", "## Something else"),
            "no section `## Decided`",
            1,
        ),
        (
            text.replace(&line, &format!("- {target} | nonsense")),
            "not a line",
            2,
        ),
        (
            text.replace(
                &line,
                &line.replace(
                    " | against: - | action: none",
                    " | action: none | against: -",
                ),
            ),
            "not a line",
            2,
        ),
    ];
    for (edited, expected, want) in cases {
        std::fs::write(&path, &edited).expect("an edited report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, want, "{expected}: {stdout}{stderr}");
        assert!(
            stdout.contains(expected) || stderr.contains(expected),
            "{expected}: {stdout}{stderr}"
        );
        // A finding names the entry it is about, so the reader of the verdict finds its line.
        if want == 1 && !expected.starts_with("no section") && expected != "is not an entry of" {
            assert!(
                stdout
                    .lines()
                    .any(|l| l.contains(expected) && l.contains(target)),
                "{expected} does not name {target}: {stdout}"
            );
        }
    }
}

/// Every case of a verdict line `--verify` judges over a work list `--out` wrote with two
/// subjects: a quotation running from the entry's first line into its body, or from its body into
/// its inbound list, one absent from its body, or none; a verdict outside its register's set; an
/// action outside its verdict's; an `against` that `work.txt` does not list; and a missing
/// reason, each refused, and a line that meets every rule passed. Then the refusals of a
/// `work.txt` listing a subject twice and of a list it cannot read. Mutations checked, in
/// `path@query@src/worklist/`: `own_body` made to return the whole own text, `own` for
/// `own.split_once('\n').map(|(_, body)| body).unwrap_or("")`, which finds the quotation of the
/// first line; in `parse_snapshot`, the own text read with the inbound list after it,
/// `Shown { own, inbound }` made `Shown { own: format!("{own}\n\n{inbound}"), inbound }`, which
/// finds the quotation of the inbound list; in `judge`,
/// `} else if !body.windows(words).any(|run| run == quote.as_slice()) {` made
/// `} else if false {`; `.filter(|s| !subjects.contains(s))` made `.filter(|_| false)`; and
/// `if fields.reason.is_empty() {` made `if false {`; in `render`, the subjects of the
/// skeleton's header, `named.join(", ")`, made `String::new()`; and in `parse_work`,
/// `Some(s) if work.subjects.iter().any(|t| t == s) => {` made `Some(s) if false => {`; each
/// caught.
#[test]
fn worklist_verify_judges_every_case_of_a_verdict_line() {
    let (sandbox, out) = worklist_project("worklist-cases");
    let out_text = out.to_string_lossy().into_owned();
    let (_, _, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--subject",
        "one-thread",
        "--subject",
        "two-thread",
    ]);
    assert_eq!(code, 0);
    let target = "design@core-mock@first-head";
    let (_, skeleton) = report_with(&out, target);
    assert!(
        skeleton.contains("The subjects of the work: `one-thread`, `two-thread`."),
        "{skeleton}"
    );
    fill_unrelated(&out);
    let (_, own, inbound) = worklist_snapshot(&out)
        .into_iter()
        .find(|(r, _, _)| r == target)
        .expect("the target's snapshot");
    let quote = worklist_quotes(&out)[target].clone();
    // Eight words that begin on the first line, `<reference>  <site>`, and run into the body.
    let from_first_line = first_words(&own);
    // Eight words that end the body and run into the inbound list, as `show` prints both.
    let body_words: Vec<&str> = own.split_whitespace().collect();
    let from_inbound = first_words(&format!(
        "{} {inbound}",
        body_words[body_words.len() - 2..].join(" ")
    ));
    assert_eq!(from_inbound.split(' ').count(), 8, "{inbound}");
    let (path, text) = report_with(&out, target);
    let line = report_line(&text, target);
    let with = |verdict: &str, against: &str, action: &str, quote: &str, reason: &str| {
        text.replace(
            &line,
            &format!(
                "- {target} | verdict: {verdict} | against: {against} | action: {action} | \
                 owner-question: | quote: {quote} | reason: {reason}"
            ),
        )
    };
    let not_in = "the quotation is not in the entry's own text";
    let cases: Vec<(String, Option<&str>)> = vec![
        (
            with(
                "constrains",
                "one-thread, two-thread",
                "respect",
                &quote,
                "r",
            ),
            None,
        ),
        (
            with("unrelated", "-", "none", &from_first_line, "r"),
            Some(not_in),
        ),
        (
            with("unrelated", "-", "none", &from_inbound, "r"),
            Some(not_in),
        ),
        (
            with(
                "unrelated",
                "-",
                "none",
                "these eight words are in no entry at all",
                "r",
            ),
            Some(not_in),
        ),
        (
            with("unrelated", "-", "none", "", "r"),
            Some("has no quotation"),
        ),
        (
            with("fires", "one-thread", "rule-before-work", &quote, "r"),
            Some("`fires` is no verdict for the role `unit`"),
        ),
        (
            with("constrains", "one-thread", "check-reversal", &quote, "r"),
            Some("`check-reversal` is no action for the verdict `constrains`"),
        ),
        (
            with("constrains", "three-thread", "respect", &quote, "r"),
            Some("`three-thread` is no subject of the work"),
        ),
        (
            with("unrelated", "-", "none", &quote, ""),
            Some("has no reason"),
        ),
    ];
    for (edited, expected) in cases {
        std::fs::write(&path, &edited).expect("an edited report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        match expected {
            None => assert_eq!(code, 0, "{stdout}{stderr}"),
            Some(expected) => {
                assert_eq!(code, 1, "{expected}: {stdout}{stderr}");
                assert!(
                    stdout
                        .lines()
                        .any(|l| l.contains(expected) && l.contains(target)),
                    "{expected}: {stdout}"
                );
            }
        }
    }
    std::fs::write(&path, &text).expect("the report restored");
    // A `work.txt` listing a subject twice, which would write that subject's file twice.
    let work = out.join("work.txt");
    let listed_work = std::fs::read_to_string(&work).expect("work.txt");
    std::fs::write(&work, format!("{listed_work}subject one-thread\n"))
        .expect("a repeated subject");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.contains("work.txt:3: the subject one-thread is listed twice"),
        "{stderr}"
    );
    std::fs::write(&work, &listed_work).expect("work.txt restored");
    let list = out.join("agents.txt");
    let listed = std::fs::read_to_string(&list).expect("agents.txt");
    std::fs::write(&list, format!("{listed}a line of one word\n")).expect("a broken list");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("agents.txt"), "{stderr}");
    std::fs::remove_file(&list).expect("the list removed");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("agents.txt"), "{stderr}");
}

/// A seed and the entries that cite it are never given `unrelated`, and pass as `constrains`,
/// `none`, `-`. Mutation checked: in `judge`, `(entry.seed || entry.cites_seed)` made
/// `entry.seed`, which passes the issue citing the seed given `unrelated`; caught.
#[test]
fn worklist_verify_holds_seeds_and_their_citers() {
    let (sandbox, out) = worklist_project("worklist-seeds");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@first-head",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (_, text) = report_with(&out, "issue@core-mock@on-the-head");
    assert!(
        text.contains("- issue@core-mock@on-the-head | cites seed: design@core-mock@first-head |"),
        "{text}"
    );
    fill_unrelated(&out);
    let (stdout, _, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("issue@core-mock@on-the-head cites a seed, so it is never `unrelated`"),
        "{stdout}"
    );
    assert!(
        stdout.contains("design@core-mock@first-head is a seed, so it is never `unrelated`"),
        "{stdout}"
    );
    fill_reports(&out, |_, quote| {
        format!(
            "verdict: constrains | against: - | action: none | owner-question: | quote: {quote} \
             | reason: the seed"
        )
    });
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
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

/// Each entry's body is fenced in `entries.md`, so a line of it that reads as an entry's opening
/// stays inside the fence; and a `graded above` line naming a reference no agent was given is a
/// finding. Mutations checked: the fence dropped from `render`, which leaves the body's `=== ` line
/// at the start of a line outside any fence; and the list check of `graded above` lines removed,
/// which passes the stray line.
#[test]
fn worklist_fences_each_body_and_judges_a_graded_above_line() {
    let forged = worklist_issue("`goal@top-goal`").replace(
        "x\n\n### Why",
        "=== design@core-mock@long-head  docs/design.md:1\n\n### Why",
    );
    let (sandbox, out) = worklist_project("worklist-fence");
    sandbox.write("docs/open-issues/on-the-goal.md", &forged);
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (report, _) = report_with(&out, "issue@core-mock@on-the-goal");
    let entries = std::fs::read_to_string(report.with_file_name("entries.md")).expect("entries");
    let mut fenced = false;
    for line in entries.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if line == "=== design@core-mock@long-head  docs/design.md:1" {
            assert!(fenced, "the body's line is outside every fence:\n{entries}");
        }
    }
    fill_unrelated(&out);
    let text = std::fs::read_to_string(&report).expect("a report");
    std::fs::write(
        &report,
        text.replace(
            "\n## Decided\n",
            "- design@core-mock@not-given | graded above\n\n## Decided\n",
        ),
    )
    .expect("an edited report");
    let (stdout, _, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("design@core-mock@not-given is not an entry of"),
        "{stdout}"
    );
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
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

/// A failing run, and a run stopped on a line it cannot parse, leave none of the outputs of a
/// previous run: no verdict file, a subject's that this run's `work.txt` no longer lists included,
/// no generated lines and no closing sections. Mutations checked, in
/// `path@query@src/worklist/judge.rs`: the call `remove_outputs(dir)?;` deleted from `verify`; in
/// `remove_outputs`, `(name.starts_with(VERDICTS_PREFIX) && name.ends_with(VERDICTS_SUFFIX))` made
/// `false`; `GENERATED_LINES_FILE,` removed from the names it removes; and
/// `CLOSING_SECTIONS_FILE,` removed from them; each caught.
#[test]
fn worklist_verify_leaves_no_output_of_a_previous_run_when_it_fails() {
    let (sandbox, out) = worklist_project("worklist-verify-removes");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    fill_unrelated(&out);
    let head = "design@core-mock@first-head";
    let (report, passing) = report_with(&out, head);
    let line = report_line(&passing, head);
    let outputs = || {
        let mut names: Vec<String> = std::fs::read_dir(&out)
            .expect("the work list")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                n.starts_with("verdicts-")
                    || n == "generated-lines.md"
                    || n == "closing-sections.md"
            })
            .collect();
        names.sort();
        names
    };
    for (failing, want) in [
        (passing.replace(&format!("{line}\n"), ""), 1),
        (passing.replace(&line, &format!("- {head} | nonsense")), 2),
    ] {
        std::fs::write(&report, &passing).expect("a passing report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        assert_eq!(
            outputs(),
            [
                "closing-sections.md",
                "generated-lines.md",
                "verdicts-whole-work.md"
            ]
        );
        std::fs::write(out.join("verdicts-old-thread.md"), "# an earlier subject\n")
            .expect("an earlier subject's file");
        std::fs::write(&report, &failing).expect("a failing report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, want, "{stdout}{stderr}");
        assert!(outputs().is_empty(), "{:?}", outputs());
    }
}

/// The claim: a passing `--verify` writes `closing-sections.md`, every agent of `agents.txt` once,
/// in its order, with the closing sections of its report, both sections and their items, and an
/// agent whose sections are empty listed with them empty; and prints the count of the reports it
/// holds. Mutations checked, in `path@query@src/worklist/judge.rs`: in `judge_reports`, the closing text
/// inserted as `closing_text("")`, which writes every agent's sections empty; and in `verify`, the
/// printed count `reports` made `0`, and the push of `closing-sections.md` into the files written
/// deleted; each caught.
#[test]
fn worklist_verify_writes_the_closing_sections_of_every_report() {
    let (sandbox, out, _) = worklist_out("worklist-closing-sections", &["--bound", "120"]);
    let out_text = out.to_string_lossy().into_owned();
    fill_unrelated(&out);
    let mut agents: Vec<String> = Vec::new();
    for line in std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
    {
        let agent = line.split(' ').next().expect("an agent").to_string();
        if !agents.contains(&agent) {
            agents.push(agent);
        }
    }
    assert!(agents.len() > 2, "{agents:?}");
    let skeleton = "## Decided\n\n## Met outside the task\n";
    // The first agent keeps its sections empty; every other fills both.
    for agent in &agents[1..] {
        let report = out.join(agent).join("report.md");
        let text = std::fs::read_to_string(&report).expect("a report");
        assert!(text.contains(skeleton), "{text}");
        let filled = text.replace(
            skeleton,
            &format!(
                "## Decided\n\n- decided by {agent}\n\n## Met outside the task\n\n- met by {agent}\n"
            ),
        );
        std::fs::write(&report, filled).expect("a filled report");
    }
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let path = out.join("closing-sections.md");
    assert!(
        stdout.contains(&format!("{} reports in {}", agents.len(), path.display())),
        "{stdout}"
    );
    let sections = std::fs::read_to_string(&path).expect("closing-sections.md");
    let headed: Vec<&str> = sections
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(headed, agents, "{sections}");
    assert!(
        sections.contains(&format!("=== {}\n\n```text\n{skeleton}```\n", agents[0])),
        "{sections}"
    );
    for agent in &agents[1..] {
        assert!(
            sections.contains(&format!(
                "=== {agent}\n\n```text\n## Decided\n\n- decided by {agent}\n\n\
                 ## Met outside the task\n\n- met by {agent}\n```\n"
            )),
            "{agent}: {sections}"
        );
    }
}

/// Every file under `dir` with its bytes, by its path relative to `dir`.
fn tree_of(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).expect("a directory").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path.strip_prefix(dir).expect("under dir").to_path_buf();
                files.insert(rel, std::fs::read(&path).expect("a file"));
            }
        }
    }
    files
}

/// `worklist --check <agent-dir>` judges one agent's report by `--verify`'s rules: on a passing
/// report it exits 0 with its `PASSED` line, and on a failing one 1, printing exactly the findings
/// `--verify` prints for that report and none of another agent's, though that one fails too. In
/// both cases it writes and removes no file of the work list, the outputs of an earlier `--verify`
/// included. An agent `agents.txt` does not name is refused, exit 2. Mutations checked, in
/// `path@query@src/worklist/judge.rs`: in `judge_reports`, `if only.is_some_and(|o| o != agent) {` made
/// `if false {`, which prints the other agent's findings; and in `check`,
/// `if !list.agents.contains_key(&agent) {` made `if false {`, which passes an unknown agent; each
/// caught.
#[test]
fn worklist_check_judges_one_report_and_writes_nothing() {
    let (sandbox, out, _) = worklist_out("worklist-check", &["--bound", "120"]);
    let out_text = out.to_string_lossy().into_owned();
    fill_unrelated(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");

    let target = "design@core-mock@first-head";
    let (report, passing) = report_with(&out, target);
    let agent_dir = report.parent().expect("its agent directory").to_path_buf();
    let agent = agent_dir
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let agent_text = agent_dir.to_string_lossy().into_owned();
    let before = tree_of(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--check", &agent_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("PASSED: the report of {agent}")),
        "{stdout}"
    );
    assert_eq!(
        tree_of(&out),
        before,
        "a passing check changed the work list"
    );

    // The target's line removed, and a line of another agent's report removed too.
    let line = report_line(&passing, target);
    std::fs::write(&report, passing.replace(&format!("{line}\n"), "")).expect("a failing report");
    let other = std::fs::read_dir(&out)
        .expect("the work list")
        .flatten()
        .map(|e| e.path().join("report.md"))
        .find(|r| r.exists() && r != &report)
        .expect("a second agent");
    let other_text = std::fs::read_to_string(&other).expect("its report");
    let other_line = other_text
        .lines()
        .find(|l| l.starts_with("- ") && l.contains(" | verdict: "))
        .expect("a verdict line")
        .to_string();
    std::fs::write(&other, other_text.replace(&format!("{other_line}\n"), ""))
        .expect("a second failing report");
    let before = tree_of(&out);
    let (checked, stderr, code) = sandbox.run(&["worklist", "--check", &agent_text]);
    assert_eq!(code, 1, "{checked}{stderr}");
    assert_eq!(
        tree_of(&out),
        before,
        "a failing check changed the work list"
    );
    let (verified, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{verified}{stderr}");
    let findings = |text: &str, prefix: &str| -> Vec<String> {
        text.lines()
            .filter(|l| l.starts_with(prefix))
            .map(str::to_string)
            .collect()
    };
    // The report is named as the system writes its path under the work list's directory.
    let own = format!("{agent}{}", std::path::MAIN_SEPARATOR);
    assert!(!findings(&verified, &own).is_empty(), "{verified}");
    assert_eq!(findings(&checked, &own), findings(&verified, &own));
    assert_eq!(
        findings(&checked, "agent-").len(),
        findings(&checked, &own).len(),
        "the check printed another agent's findings: {checked}"
    );
    assert!(
        findings(&verified, "agent-").len() > findings(&verified, &own).len(),
        "the second agent's report does not fail: {verified}"
    );

    let unknown = out.join("agent-999").to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--check", &unknown]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("names no agent `agent-999`"), "{stderr}");
}

/// The outputs are the snapshot's text, not the tree's: an entry edited after `--out`, given an
/// act verdict so that its verdict file holds its text, beside a light verdict, is written as `--out` saw it, since
/// `--verify` reads no model; and a passing run prints the count of each subject's verdicts and
/// of its act verdicts, and of the generated lines. A snapshot that lacks an entry `agents.txt`
/// lists, as one an older `--out` wrote, stops the run before any report is judged, with exit 2,
/// no `PASSED` line, and none of the outputs of the passing run before it; one cut short, or one
/// whose entry lacks its second block, as an older `--out` wrote it, is refused the same way.
/// Mutations checked, in `verify` of `path@query@src/worklist/judge.rs`: `if !missing.is_empty() {` made
/// `if false {`, which reaches the lookup of the missing entry; and, in the count line of each
/// subject, `{count}` made `0`, `{acts}` made `0`, `{acts}` made `{count}`, and `{count}` made
/// `{acts}`; each caught.
#[test]
fn worklist_verify_writes_from_the_snapshot_and_refuses_one_that_lacks_an_entry() {
    let (sandbox, out) = worklist_project("worklist-snapshot-gap");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    fill_unrelated(&out);
    let head = "design@core-mock@first-head";
    let (report, text) = report_with(&out, head);
    let quote = worklist_quotes(&out)[head].clone();
    std::fs::write(
        &report,
        text.replace(
            &report_line(&text, head),
            &format!(
                "- {head} | verdict: conflicts | against: whole-work | action: check-reversal | \
                 owner-question: | quote: {quote} | reason: it bears"
            ),
        ),
    )
    .expect("a report on the head");
    // A light verdict beside it, so the count of verdicts and that of act verdicts differ.
    let issue = "issue@core-mock@on-the-head";
    let (report, text) = report_with(&out, issue);
    let quote = worklist_quotes(&out)[issue].clone();
    std::fs::write(
        &report,
        text.replace(
            &report_line(&text, issue),
            &format!(
                "- {issue} | verdict: touches | against: whole-work | action: respect | \
                 owner-question: | quote: {quote} | reason: it bears too"
            ),
        ),
    )
    .expect("a report on the issue");
    sandbox.write(
        "docs/design.md",
        &WORKLIST_DESIGN.replace("It serves", "EDITED AFTER THE WORK LIST. It serves"),
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "2 verdicts against whole-work, 1 of them act verdicts, in {}",
            out.join("verdicts-whole-work.md").display()
        )) && stdout.contains(&format!(
            "2 lines in {}",
            out.join("generated-lines.md").display()
        )),
        "{stdout}"
    );
    let verdicts = std::fs::read_to_string(out.join("verdicts-whole-work.md")).expect("verdicts");
    assert!(
        verdicts.contains("It serves `goal@fine-goal`"),
        "{verdicts}"
    );
    assert!(
        !verdicts.contains("EDITED AFTER THE WORK LIST"),
        "{verdicts}"
    );

    let shown = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    let start = shown
        .find(&format!("=== {head}\n"))
        .expect("the head's entry");
    let end = shown[start + 4..]
        .find("\n=== ")
        .map(|i| start + 4 + i + 1)
        .unwrap_or(shown.len());
    let lacking = format!("{}{}", &shown[..start], &shown[end..]);
    // Cut short: its last fence never closed.
    let cut = shown[..shown.trim_end().rfind('\n').expect("a last line")].to_string();
    // One block per entry, as an older `--out` wrote it.
    let one_block: String = worklist_snapshot(&out)
        .iter()
        .map(|(r, own, inbound)| format!("=== {r}\n\n````text\n{own}\n\n{inbound}\n````\n\n"))
        .collect();
    for (snapshot, expected) in [
        (lacking, format!("lacks {head}")),
        (cut, "cut short".to_string()),
        (one_block, "does not open its two fenced blocks".to_string()),
    ] {
        // Each refusal follows a passing run, whose outputs it must not leave.
        std::fs::write(out.join("shown.md"), &shown).expect("the snapshot restored");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        std::fs::write(out.join("shown.md"), &snapshot).expect("a refused snapshot");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 2, "{expected}: {stdout}{stderr}");
        assert!(!stdout.contains("PASSED"), "{stdout}");
        assert!(
            stderr.contains(&expected) && stderr.contains("--out"),
            "{expected}: {stderr}"
        );
        assert!(
            !out.join("verdicts-whole-work.md").exists()
                && !out.join("generated-lines.md").exists(),
            "{expected}"
        );
    }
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
/// and listed once. Mutation checked: in `work_load` of `path@query@src/worklist/write.rs`,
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
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist", "--out", &out_text, "--bound", "400", "--work", &absolute, "--work", &relative,
    ]);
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

/// Stage everything the worklist project's copy holds and commit it as `subject`, with the
/// sandbox's identity.
fn worklist_commit(sandbox: &Sandbox, subject: &str) {
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", subject]);
}

/// The marks of each line of `agents.txt`, by reference: the words after the reference.
fn worklist_marks(out: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
        .map(|line| {
            let mut parts = line.split(' ').skip(2);
            let reference = parts.next().expect("a reference").to_string();
            (reference, parts.map(String::from).collect())
        })
        .collect()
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
/// `paths_changed_since` of `path@git@src/git.rs`, the `ls-files --others` extension removed,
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
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--since",
        &base,
        "--seed",
        "design@widget@gears-turn",
    ]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &head_text, "--since", "HEAD"]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &head_text, "--since", "docs"]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &head_text, "--since", "HEAD"]);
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
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &head_text, "--since", "HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(worklist_changed(&head).is_empty(), "{stdout}");
    assert!(
        stdout.contains("0 entries changed since the commit \"The last base\""),
        "{stdout}"
    );
}

/// The claim: a `--since` git cannot resolve to one commit, a name of none or a range, stops the
/// run with exit 2, naming the git command that failed and git's own reason, and writes nothing.
/// Mutation checked, in `commit_of` of `path@git@src/git.rs`: `let object = ask(revision)?;` made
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

/// The text of a spec of the worklist project, whose section "What is already decided" cites a
/// head, a rule of a declared register, a goal, an issue and a `rejected` entry, and whose other
/// sections cite a head too.
const WORKLIST_SPEC: &str = "# An audited spec\n\n## Status and audience\n\nIt names \
    `design@core-mock@long-head`.\n\n## What is already decided\n\n\
    - `design@core-mock@first-head`\n- `goal@top-goal`\n\
    - `issue@core-mock@on-the-head`\n- `rejected@core-mock@other-way`\n\n\
    ### Of the notes\n\n- `rule@alpha-topic@alpha-rule`\n\n\
    ## Criteria\n\nIt names `design@widget@springs-coil`.\n";

/// The worklist project with the specs `an-audit` and `no-section`, the second holding no section
/// "What is already decided", its plans index regenerated and staged.
fn worklist_audit_project(tag: &str) -> (Sandbox, PathBuf) {
    let (sandbox, out) = worklist_project(tag);
    sandbox.write("docs/plans/specs/an-audit/README.md", WORKLIST_SPEC);
    sandbox.write(
        "docs/plans/specs/no-section/README.md",
        "# A spec with no decided section\n\n## Status and audience\n\nIt names \
         `design@core-mock@first-head`.\n",
    );
    sandbox.write(
        "docs/plans/milestones/a-milestone/README.md",
        "# A milestone\n\nIts slice is [the slice](a-slice/README.md).\n",
    );
    sandbox.write(
        "docs/plans/milestones/a-milestone/a-slice/README.md",
        "# An audited slice\n\n## Builds\n\nIt names `design@core-mock@long-head`.\n\n\
         ## What is already decided\n\n- `design@widget@springs-coil`\n",
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    (sandbox, out)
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
/// `write` of `path@query@src/worklist/write.rs`: `seeds.extend(&taken);` made `let _ = &taken;`, which
/// takes no seed; the refusal `let Some((citation, rel)) = found else {` given the citation
/// `spec@plans@x` for any path; and `if *has_section {` made `if true {`; each caught. A harvested
/// slice is refused, given by its directory or its README.md; mutation checked: the refusal's
/// condition `frozen_file(manifest, rel)` made `false`, caught. The count takes the singular for
/// one seed, the slice's, and the plural for two, the spec's, and for none, a spec whose section
/// cites only a goal; mutations checked, in `write`: `if *taken == 1 { "seed" }` made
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
/// document whose path holds a line break, which `work.txt`, one item per line, cannot list. The
/// project is a copy whose own directory's name holds one. Mutations checked, in
/// `path@query@src/worklist/write.rs`: in `write`, `refuse_a_line_break("the file of the work", &real)?;`
/// removed, and `refuse_a_line_break("--seeds-from", &real)?;` removed; in `refuse_a_line_break`,
/// `.contains(['\n', '\r'])` made `.contains(['\r'])`; each caught.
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
}

/// The claim: at a design audit, `--verify` writes `gaps.md`, every verdict but `constrains` and
/// `unrelated` with its entry's text, and `fit-lines.md`, the line of each entry given a verdict
/// other than `unrelated` under the spec cited whole and the `--since` commit named by its
/// subject, in place of `generated-lines.md`, and prints the count of each; and a later run that
/// fails leaves neither. Mutations checked, in `path@query@src/worklist/`: in `outputs`,
/// `match &work.spec {` made to take the arm of a run outside an audit; in `parse_work`,
/// `work.spec = Some(citation.to_string());` made `work.spec = None;`; in `remove_outputs`,
/// `[GENERATED_LINES_FILE, GAPS_FILE, FIT_LINES_FILE]` made `[GENERATED_LINES_FILE]`; and in
/// `verify`, the printed count of gaps made 0; each caught.
#[test]
fn worklist_verify_at_an_audit_writes_the_gaps_and_the_fit_lines() {
    let (sandbox, out) = worklist_audit_project("worklist-audit");
    worklist_commit(&sandbox, "[plans] The spec of the audit");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--work",
        "docs/plans/specs/an-audit/README.md",
        "--subject",
        "spec-audit",
        "--seeds-from",
        "docs/plans/specs/an-audit/README.md",
        "--since",
        "HEAD",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let marks = worklist_marks(&out);
    fill_reports(&out, |reference, quote| {
        let (verdict, against, action) = match reference {
            "design@core-mock@long-head" => ("conflicts", "spec-audit", "check-reversal"),
            "issue@core-mock@on-the-goal" => ("touches", "spec-audit", "none"),
            _ if !marks[reference].is_empty() => ("constrains", "spec-audit", "respect"),
            _ => ("unrelated", "-", "none"),
        };
        format!(
            "verdict: {verdict} | against: {against} | action: {action} | owner-question: | \
             quote: {quote} | reason: r"
        )
    });
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        !out.join("generated-lines.md").exists(),
        "no generated lines at an audit"
    );
    let gaps = std::fs::read_to_string(out.join("gaps.md")).expect("gaps.md");
    let headed: Vec<&str> = gaps
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(
        headed,
        ["design@core-mock@long-head", "issue@core-mock@on-the-goal"],
        "{gaps}"
    );
    let fit = std::fs::read_to_string(out.join("fit-lines.md")).expect("fit-lines.md");
    assert!(
        fit.starts_with(
            "The fit of `spec@plans@an-audit` to the record, since the commit \
             \"[plans] The spec of the audit\":\n\n"
        ),
        "{fit}"
    );
    assert!(
        fit.contains("- `design@core-mock@first-head`: constrains, respect.\n"),
        "{fit}"
    );
    assert!(
        fit.contains("- `design@core-mock@long-head`: conflicts, check-reversal.\n"),
        "{fit}"
    );
    assert!(stdout.contains("2 gaps in "), "{stdout}");
    assert!(
        stdout.contains(" lines in ") && stdout.contains("fit-lines.md"),
        "{stdout}"
    );
    let (report, passing) = report_with(&out, "design@core-mock@long-head");
    let line = report_line(&passing, "design@core-mock@long-head");
    std::fs::write(&report, passing.replace(&format!("{line}\n"), "")).expect("a failing report");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!out.join("gaps.md").exists() && !out.join("fit-lines.md").exists());
}

/// The claim: a directory given inside the project is refused where the project's manifest was
/// found through a link to it, since the directory is compared by its real path with the
/// project's real root. Mutation checked: in `write` of `path@query@src/worklist/write.rs`,
/// `if dir.starts_with(&root) || dir.starts_with(manifest.root()) {` made
/// `if false || dir.starts_with(manifest.root()) {`, which writes into the project; caught.
#[test]
fn worklist_refuses_a_directory_inside_a_project_found_through_a_link() {
    let (sandbox, out) = worklist_project("worklist-linked-root");
    let link = out.with_extension("root-link");
    link_dir(&sandbox.dir, &link);
    let manifest = knowledge_architect::Manifest::find(&link).expect("the manifest");
    let command =
        knowledge_architect::cli::Command::Worklist(knowledge_architect::cli::WorklistArgs {
            out: Some(link.join("new-list")),
            verify: None,
            check: None,
            bound: 40000,
            seeds: Vec::new(),
            work: Vec::new(),
            subjects: Vec::new(),
            since: None,
            seeds_from: None,
        });
    let refused = knowledge_architect::cli::run(command, &manifest, &[], &mut []);
    let refusal = refused.expect_err("a directory inside the project");
    assert!(refusal.contains("inside the project"), "{refusal}");
    assert!(!sandbox.path("new-list").exists());
}

/// The claim: a seed is taken in backticks, as a reference is written in a document. Mutation
/// checked: in `write` of `path@query@src/worklist/write.rs`, `let reference = seed.trim_matches('`');`
/// made `let reference = seed.as_str();`, which refuses the seed as naming no entry; caught.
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
