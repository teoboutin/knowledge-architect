//! The commands `check`, `commits` and `generate`, which is `index` in the library, called through
//! the library as the binary calls them, with no extension registered. The tests compare the values
//! these return, such as the findings and their sources, and the files written, per
//! `design@testing@binary-tests-in-testing`. The printed text and the exit codes are tested in
//! `path@testing@tests/binary.rs`, where some tests have a namesake of one here.
//!
//! A file at the root of tests/ is a crate root, so its modules under
//! `path@testing@tests/check_outcome/` are named by their paths.

mod links;
mod support;

#[path = "check_outcome/runner.rs"]
mod runner;

#[path = "check_outcome/check_phases.rs"]
mod check_phases;
#[path = "check_outcome/commits_messages.rs"]
mod commits_messages;
#[path = "check_outcome/commits_trees.rs"]
mod commits_trees;
#[path = "check_outcome/entry.rs"]
mod entry;
#[path = "check_outcome/generated.rs"]
mod generated;

use knowledge_architect_check::commands::{CheckMode, CheckOutcome};
use knowledge_architect_check::Finding;

/// The findings a run of `check` judged, or a panic naming how it ended.
fn findings_of(outcome: CheckOutcome) -> Vec<Finding> {
    match outcome.end {
        knowledge_architect_check::commands::CheckEnd::Judged(judgement) => {
            judgement.report.findings
        }
        other => panic!("a judged tree: {other:?}"),
    }
}

/// The author of an extension picks out its findings with `Finding::custom`. A check of ours that
/// raised `Custom`, in `Finding` or in `ModelFinding`, would appear among them.
///
/// Runs without findings would prove nothing, so for each family but two a run is asserted to hold
/// one. No run has a finding of `versions` or `commits`. A new family has to be added by hand, to
/// the runs and to those assertions.
#[test]
fn no_family_of_the_checker_yields_custom() {
    let mut runs: Vec<(String, Vec<Finding>)> = Vec::new();
    for name in ["planted", "unsound", "dirhome", "minimal", "core"] {
        let sandbox = support::project(name);
        let outcome = runner::check(&sandbox.dir, CheckMode::Working)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        runs.push((name.to_string(), findings_of(outcome)));
    }

    let served = support::Sandbox::new("no-custom-served", "minimal");
    served.write(".gitignore", "/.knowledge-architect/worktrees/\n");
    served.stage();
    let outcome = runner::check(&served.dir, CheckMode::Working).expect("the served copy runs");
    runs.push(("served".to_string(), findings_of(outcome)));

    let history = support::fixtures::History::new("no-custom-commits");
    support::fixtures::tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt names `design@tiny@no-such-decision`.\n");
    let outcome =
        runner::commits(&history.dir, &format!("{base}..HEAD")).expect("the range is judged");
    runs.push(("commits".to_string(), outcome.findings));

    let carries = |name: &str, family: fn(&Finding) -> bool, what: &str| {
        let (_, found) = runs.iter().find(|(n, _)| n == name).expect("a run");
        assert!(
            found.iter().any(family),
            "{name} carries a finding of {what}: {found:#?}"
        );
    };
    carries("planted", |f| matches!(f, Finding::Lists(_)), "lists");
    carries(
        "planted",
        |f| matches!(f, Finding::References(_)),
        "references",
    );
    carries(
        "planted",
        |f| matches!(f, Finding::Registers(_)),
        "registers",
    );
    carries(
        "planted",
        |f| matches!(f, Finding::Generated(_)),
        "generated",
    );
    carries(
        "planted",
        |f| matches!(f, Finding::Changelog(_)),
        "changelog",
    );
    carries("unsound", |f| matches!(f, Finding::Model(_)), "phase 2");
    carries("served", |f| matches!(f, Finding::Agents(_)), "agents");
    carries(
        "commits",
        |f| matches!(f, Finding::References(_)),
        "its message",
    );
    for (name, found) in &runs {
        let custom: Vec<&Finding> = found.iter().filter(|f| f.custom().is_some()).collect();
        assert!(custom.is_empty(), "{name}: {custom:#?}");
    }
}
