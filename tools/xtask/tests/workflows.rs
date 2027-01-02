//! What the workflows under `path@knowledge-architect@.github/workflows/` have to agree on with
//! one another, with the ruleset on main and with the workspace. A mistake in one of these shows
//! only once a merge is stuck or a release has half gone out. Everything else in a workflow can be
//! read in the workflow.

use std::path::{Path, PathBuf};
use std::process::Command;

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

const CI: &str = include_str!("../../../.github/workflows/ci.yml");
const GATES: &str = include_str!("../../../.github/workflows/gates.yml");
const RELEASE: &str = include_str!("../../../.github/workflows/release.yml");

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The lines of a workflow, without blank lines and comment lines.
fn lines(workflow: &str) -> impl Iterator<Item = &str> {
    workflow
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty() && !l.trim_start().starts_with('#'))
}

/// The jobs of a workflow, each with its lines.
fn jobs(workflow: &str) -> Vec<(String, Vec<&str>)> {
    let mut jobs: Vec<(String, Vec<&str>)> = Vec::new();
    for line in lines(workflow).skip_while(|l| *l != "jobs:").skip(1) {
        match line.strip_prefix("  ") {
            Some(key) if !key.starts_with(' ') => {
                let name = key.split(':').next().unwrap_or(key);
                jobs.push((name.trim_matches(['"', '\'']).to_string(), Vec::new()));
            }
            Some(_) => jobs.last_mut().expect("a job").1.push(line.trim_start()),
            None => break,
        }
    }
    jobs
}

fn job<'a>(workflow: &'a str, name: &str) -> Vec<&'a str> {
    let found = jobs(workflow).into_iter().find(|(n, _)| n == name);
    found.unwrap_or_else(|| panic!("a job `{name}`")).1
}

/// The ruleset on main requires a check named `check`, and GitHub matches it by that name alone.
/// A second job of the name could satisfy it. A job that calls a reusable workflow is reported
/// under a composed name, and every pull request would wait for ever. See
/// `design@knowledge-architect@when-ci-runs-and-which-result-counts`.
#[test]
fn ci_yml_alone_reports_the_check_a_merge_waits_for() {
    let mut reporting = Vec::new();
    let directory = workspace_root().join(".github/workflows");
    for entry in std::fs::read_dir(directory).expect("the workflows are readable") {
        let path = entry.expect("the workflows are readable").path();
        let text = std::fs::read_to_string(&path).expect("a workflow is readable");
        let jobs = jobs(&text);
        assert!(!jobs.is_empty(), "no job read in {}", path.display());
        // GitHub shows a job under its `name`, or else under its key.
        let named =
            |(key, lines): &(String, Vec<&str>)| key == "check" || lines.contains(&"name: check");
        if jobs.iter().any(named) {
            reporting.push(path.file_name().expect("a file").to_owned());
        }
    }
    assert_eq!(reporting, ["ci.yml"]);
    let renamed = lines(CI).any(|l| l.starts_with("    name:"));
    assert!(!renamed, "GitHub reports the job under the name `check`");
    // A job that calls a workflow has no machine of its own.
    let own_steps = job(CI, "check").contains(&"runs-on: ubuntu-latest");
    assert!(own_steps, "the job `check` runs its steps itself, on Linux");
}

/// The command that runs the gates in a workflow.
fn gates_command(workflow: &str) -> &str {
    let mut commands = lines(workflow)
        .filter_map(|l| l.trim_start().strip_prefix("run: "))
        .filter(|r| r.contains(" x gates"));
    let command = commands.next().expect("a step runs the gates");
    assert_eq!(commands.next(), None, "one step runs the gates");
    command
}

/// The step that restores and saves the build cache.
fn cache_step(workflow: &str) -> Vec<&str> {
    let mut rest = lines(workflow).skip_while(|l| !l.contains("- uses: Swatinem/rust-cache@"));
    let mut step = vec![rest.next().expect("a step uses rust-cache")];
    step.extend(rest.take_while(|l| !l.trim_start().starts_with("- ")));
    step
}

/// ci.yml repeats two steps of gates.yml, since it cannot call it. With another cache key the job
/// that blocks a merge would build every dependency each time, and nothing would say so. The
/// commands differ by one flag, per `design@xtask@ci-differs-by-flags`.
#[test]
fn ci_yml_runs_the_gates_and_the_cache_as_gates_yml_does() {
    assert_eq!(cache_step(CI), cache_step(GATES));
    let ci = gates_command(CI);
    assert!(ci.contains(" --merge-ready"), "{ci}");
    assert_eq!(ci.replace(" --merge-ready", ""), gates_command(GATES));
}

/// GitHub counts a skipped job as a success, and a step under `continue-on-error` hides its
/// failure. Either would let a merge or a release through with nothing checked. Our CI once skipped
/// drafts, and sessions read those runs as passed.
#[test]
fn no_condition_turns_a_missing_check_into_a_success() {
    for workflow in [CI, GATES, RELEASE] {
        for line in lines(workflow).map(|l| l.trim_start().trim_start_matches("- ")) {
            assert!(!line.starts_with("continue-on-error"), "{line}");
            assert!(
                !line.starts_with("if:") || line == "if: failure()",
                "{line}"
            );
        }
    }
}

/// A version on crates.io cannot be replaced, so the owner is asked only once the gates passed.
/// See `design@knowledge-architect@publish-after-merge`.
#[test]
fn a_release_publishes_after_the_gates_and_the_owner_s_approval() {
    let publish = job(RELEASE, "publish");
    assert!(publish.contains(&"needs: [verify, gates]"), "{publish:?}");
    assert!(publish.contains(&"environment: release"), "{publish:?}");
    let systems = r#"systems: '["ubuntu-latest", "windows-latest"]'"#;
    assert!(
        job(RELEASE, "gates").contains(&systems),
        "both systems a release waits for"
    );
}

/// GitHub may never give a macOS job a machine, and a release must not wait for one. It still runs,
/// so that the owner can read its result. See `design@knowledge-architect@blocking-jobs`.
#[test]
fn a_release_runs_macos_and_waits_for_it_nowhere() {
    let systems = r#"systems: '["macos-latest"]'"#;
    assert!(job(RELEASE, "macos").contains(&systems));
    let waits = lines(RELEASE)
        .map(str::trim_start)
        .filter(|l| l.starts_with("needs:") && l.contains("macos"));
    assert_eq!(waits.count(), 0);
}

/// The list in release.yml is written by hand. A crate missing from it stops the release after
/// the crates before it are published, and so does a crate listed before one it needs.
#[test]
fn a_release_publishes_every_crate_after_those_it_depends_on() {
    let publish = job(RELEASE, "publish");
    let mut lists = publish
        .iter()
        .filter_map(|l| l.strip_prefix("for c in ")?.strip_suffix("; do"));
    let listed: Vec<&str> = lists.next().expect("a list").split_whitespace().collect();
    assert_eq!(lists.next(), None, "one list of crates");

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(workspace_root())
        .output()
        .expect("cargo runs");
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let packages = metadata["packages"].as_array().expect("a package list");
    // `publish` is an empty list for a package never published, and null for the others.
    let published = || {
        packages
            .iter()
            .filter(|p| p["publish"].as_array().is_none_or(|r| !r.is_empty()))
    };
    let name = |v: &serde_json::Value| v["name"].as_str().expect("a name").to_owned();

    let mut expected: Vec<String> = published().map(name).collect();
    let mut sorted = listed.clone();
    expected.sort();
    sorted.sort();
    assert_eq!(sorted, expected, "release.yml lists each published crate");

    let position = |crate_name: &str| listed.iter().position(|c| *c == crate_name);
    for package in published() {
        let dependent = name(package);
        for dependency in package["dependencies"].as_array().expect("dependencies") {
            // Cargo leaves a development dependency without a version out of the package.
            if dependency["req"] == "*" {
                continue;
            }
            let needed = name(dependency);
            if let Some(needed_at) = position(&needed) {
                assert!(
                    Some(needed_at) < position(&dependent),
                    "{dependent} depends on {needed}, listed after it"
                );
            }
        }
    }
}
