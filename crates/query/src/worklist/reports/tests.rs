//! Check the in-memory route against the existing file-based verifier.
use super::*;
use crate::worklist::format::{AGENTS_FILE, SHOWN_FILE, WORK_FILE};
use std::fs;

const WORK: &str = "subject whole-work\n";
const ASSIGNED: &str = "agent-1 unit design@a@one seed\nagent-2 unit design@a@two\n";
const QUOTE: &str = "one two three four five six seven eight";
fn shown() -> String {
    let mut text =
        "seed design@a@one\nselected design@a@one\nselected design@a@two\n\n".to_string();
    for suffix in ["one", "two"] {
        text.push_str(&format!("=== design@a@{suffix}\n\n```text\ndesign@a@{suffix}  docs/a.md:1\n\n{QUOTE}\n```\n\n```text\nno references\n```\n\n"));
    }
    text
}

fn report(which: &str, subject: &str) -> String {
    format!("- design@a@{which} | verdict: constrains | against: {subject} | action: none | owner-question: | quote: {QUOTE} | reason: check {which}\n\n## Decided\n\n## Met outside the task\n{which} outside\n")
}

/// The same checked replies yield byte-identical verifier outputs. Preserve
/// even the reason attached to a verdict outside every subject file.
/// Mutation caught by omitting rows without a subject from the typed result.
#[test]
fn keep_unprojected_verdicts() {
    let dir = tempfile::TempDir::with_prefix("klarch-report-").unwrap();
    let root = dir.path();
    let shown = shown();
    for (name, text) in [
        (AGENTS_FILE, ASSIGNED),
        (WORK_FILE, WORK),
        (SHOWN_FILE, &shown),
    ] {
        fs::write(root.join(name), text).unwrap();
    }
    let one = report("one", "-");
    let two = report("two", "whole-work");
    let replies = [("agent-2", two.as_str()), ("agent-1", one.as_str())];
    for (agent, text) in replies {
        fs::create_dir(root.join(agent)).unwrap();
        fs::write(root.join(agent).join(REPORT_FILE), text).unwrap();
    }
    let snapshot = SearchSnapshot::parse(ASSIGNED, WORK, &shown).unwrap();
    let checked = snapshot.verify(&replies).unwrap();
    assert_eq!(checked.verdicts.len(), 2);
    let first = &checked.verdicts[0];
    assert_eq!(first.agent, "agent-1");
    assert_eq!(first.reason, "check one");
    assert_eq!(first.quote, QUOTE);
    assert!(!first.act);
    assert!(first.against.is_none());
    assert_eq!(
        judge::verify(root).unwrap(),
        std::process::ExitCode::SUCCESS
    );
    assert_eq!(checked.files.len(), 3);
    for (name, content) in checked.files {
        assert_eq!(fs::read_to_string(root.join(name)).unwrap(), content);
        assert!(!content.contains("check one"));
    }
}

/// No verification for a subset, duplicate or wrong partition. A rejected
/// quotation can be repaired against the same snapshot.
/// Mutation caught by accepting a second delivery for a partition.
#[test]
fn require_exact_coverage() {
    let snapshot = SearchSnapshot::parse(ASSIGNED, WORK, &shown()).unwrap();
    let one = report("one", "-");
    let two = report("two", "whole-work");
    let a = ("agent-1", one.as_str());
    let b = ("agent-2", two.as_str());
    assert!(snapshot.verify(&[a]).is_err());
    assert!(snapshot.verify(&[a, b, b]).is_err());
    assert!(snapshot.check("unknown", &one).is_err());
    assert!(snapshot.check("agent-2", &one).is_err());
    assert!(snapshot
        .check("agent-1", &one.replace("three", "too"))
        .is_err());
    assert!(snapshot
        .check("agent-1", &one.replace("constrains", "unrelated"))
        .is_err());
    assert!(snapshot.check("agent-1", "- malformed").is_err());
    assert!(snapshot.check("agent-1", &one).is_ok());
    assert!(snapshot.verify(&[a, b]).is_ok());
}

/// Control texts cannot lose a selected row or collapse duplicate identities.
/// Mutation caught by omitting the selection comparison.
#[test]
fn refuse_assignment_damage() {
    let shown = shown();
    assert!(SearchSnapshot::parse("", WORK, "").is_err());
    assert!(SearchSnapshot::parse(ASSIGNED, "", &shown).is_err());
    let first = ASSIGNED.lines().next().unwrap();
    assert!(SearchSnapshot::parse(first, WORK, &shown).is_err());
    assert!(SearchSnapshot::parse(&format!("{ASSIGNED}{first}"), WORK, &shown).is_err());
    let cut = shown.split("=== design@a@two").next().unwrap();
    assert!(SearchSnapshot::parse(ASSIGNED, WORK, cut).is_err());
    assert!(SearchSnapshot::parse(
        ASSIGNED,
        WORK,
        &shown.replace("=== design@a@two", "=== design@a@one")
    )
    .is_err());
}

/// The same indexed record supplies the title listing and the exact assigned
/// selection. Retain the original evidence even if the caller changes its file.
/// Mutation caught by omitting the contents of the work from the prepared result.
#[test]
fn preparation_keeps_original_sources() {
    use crate::worklist::{write::assemble, SearchRequest};
    use crate::{Manifest, Model};
    use std::path::Path;
    let dir = tempfile::TempDir::with_prefix("klarch-prepare-").unwrap();
    let root = dir.path();
    let manifest=Manifest::parse(root,"[project]\nchecker-version='fixture'\nname='a-project'\ncomponents=[]\n[agents]\nharness=[]\n[walk]\nskip-dirs=[]\nskip-files=[]\n").unwrap();
    use crate::model::foundation::{foundation, TreeInputs};
    use std::collections::HashSet;
    use std::path::PathBuf;
    let mut docs: Vec<(PathBuf, String)> = vec![
        ("docs/design.md".into(),"# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n\n### Other head `##h-two`\n\nTwo.\n".into()),
        ("docs/goals.md".into(),"# Goals\n\n### A goal `##a-goal`\n\nThe goal.\n".into()),
    ];
    docs.extend(
        [
            "README.md",
            "AGENTS.md",
            "docs/principles.md",
            "docs/assumptions.md",
            "docs/tripwires.md",
            "docs/rejected.md",
            "docs/open-issues/README.md",
            "docs/open-issues/index.md",
            "docs/plans/README.md",
            "docs/plans/index.md",
        ]
        .map(|path| (path.into(), String::new())),
    );
    let directories: HashSet<_> = docs
        .iter()
        .flat_map(|(path, _)| path.ancestors().skip(1))
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_owned)
        .collect();
    let mut present = directories.clone();
    present.extend(docs.iter().map(|(path, _)| path.clone()));
    let model = Model::from_documents(docs);
    let file = root.join("original.txt");
    fs::write(&file, "discussion evidence").unwrap();
    let checked = foundation(
        &model,
        &manifest,
        &TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        },
    )
    .unwrap();
    let prepared = assemble(
        &checked,
        root,
        &SearchRequest {
            bound: 40000,
            seeds: &["design@a-project@h-one".into()],
            pull_ins: &[],
            planned: &[],
            components: &[],
            work: std::slice::from_ref(&file),
            subjects: &[],
            since: None,
            seeds_from: None,
        },
    )
    .unwrap();
    fs::write(file, "changed").unwrap();
    assert_eq!(prepared.work[0].1, "discussion evidence");
    assert!(prepared.titles.contains("Other head"));
    let control = |name: &str| {
        prepared
            .files
            .iter()
            .find(|(p, _)| p == Path::new(name))
            .unwrap()
            .1
            .as_str()
    };
    let snapshot = SearchSnapshot::parse(
        control(AGENTS_FILE),
        control(WORK_FILE),
        control(SHOWN_FILE),
    )
    .unwrap();
    let assigned = snapshot
        .assignments()
        .iter()
        .map(|(_, r)| r.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        assigned,
        BTreeSet::from(["design@a-project@h-one", "goal@a-goal"])
    );
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}

/// The assignment cannot silently stop treating a recorded seed as one.
/// Mutation caught by trusting the assignment mark alone.
#[test]
fn seed_status_is_bound_to_selection() {
    assert!(SearchSnapshot::parse(&ASSIGNED.replace(" seed", ""), WORK, &shown()).is_err());
    assert!(SearchSnapshot::parse(
        ASSIGNED,
        WORK,
        &shown().replace("seed design@a@one", "seed design@a@two")
    )
    .is_err());
}
