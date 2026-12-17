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
