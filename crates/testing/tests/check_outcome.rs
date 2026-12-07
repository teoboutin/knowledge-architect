//! The tests of the checker's commands, `check` in its three modes, `commits`, `index` and
//! `install-agent-skills`, over the library: each runs a command as the binary's dispatch does,
//! with no extension registered, and asserts on the outcome it returns, the findings' variants and
//! sources, the files written and the fixes, per
//! `design@knowledge-architect@cause-text-by-fragment-unless-absence`. What the binary
//! prints of them, its verdict line and its exit codes, stays tested in `path@testing@tests/binary.rs`.
//!
//! A test file at the root of `tests/` is a crate root, so its modules under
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
#[path = "check_outcome/generated.rs"]
mod generated;
#[path = "check_outcome/installed.rs"]
mod installed;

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

/// The claim: no family of the checker yields `Custom`, the variant an extension raises, in
/// either of its places, `Finding::Custom` and the `Custom` of `ModelFinding`: over a copy of each
/// mock project, over a copy serving the `claude` harness whose installed file differs, and over a
/// range of `commits` whose message names nothing, every finding's `Finding::custom` is `None`. Each
/// family is asserted present where a run must carry it, so the claim is not made over empty runs:
/// `planted` holds a defect of every family of the last phase but `agents`, `unsound` stops at
/// phase 2, the served copy carries an `agents` finding, and the range a finding of its message.
/// Mutation checked: `compare` of `path@check@src/check/generated.rs` raising a missing generated
/// file as `Custom`; caught.
#[test]
fn no_family_of_the_checker_yields_custom() {
    let mut runs: Vec<(String, Vec<Finding>)> = Vec::new();
    for name in ["planted", "unsound", "dirhome", "minimal", "core"] {
        let sandbox = support::project(name);
        let outcome = runner::check(&sandbox.dir, CheckMode::Working)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        runs.push((name.to_string(), findings_of(outcome)));
    }

    let served = support::harnessed("no-custom-served");
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    served.write(rel, "an edit\n");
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
