//! The `gates` subcommand: this repository's gate list, run by the published gates library.
//!
//! Which gates run here and why is `design@xtask@gates-list-primary-home`. How they run is the
//! library's, `register@gates@design`.

use crate::MANIFEST_NAME;
use knowledge_architect_gates::GatesArgs;
use knowledge_architect_gates::{
    cross_clippy, process::complain, project_root, rust_project, Checker, Gate,
};
use std::process::ExitCode;

/// The target of the cross gate: the code particular to Windows is judged on the machine that writes
/// it, and not by CI alone. The `-gnu` target, since the gate's stub fails for an `-msvc` one, per
/// `design@xtask@gates-list-primary-home`.
const WINDOWS: &str = "x86_64-pc-windows-gnu";

/// The recommended list without the check of a branch's commits, and with clippy for Windows on every
/// other system. See `design@xtask@gates-list-primary-home`.
fn gates() -> Vec<Gate> {
    let mut gates = rust_project(
        Checker {
            package: "knowledge-architect",
            prefix: &[],
        },
        "origin/main",
    );
    // This project changes the checker itself. See `design@xtask@checking-contribution-history`.
    gates.retain(|gate| gate.name != "commits");
    let after_clippy = gates
        .iter()
        .position(|gate| gate.name == "clippy")
        .map_or(gates.len(), |clippy| clippy + 1);
    gates.splice(after_clippy..after_clippy, cross_clippy(WINDOWS));
    gates
}

pub fn run(args: &GatesArgs) -> ExitCode {
    let cwd = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(error) => return abort(&format!("no working directory: {error}")),
    };
    // The root is the nearest ancestor holding the checker's manifest.
    let Some(root) = project_root(&cwd, MANIFEST_NAME) else {
        return abort(&format!(
            "not inside the project: no ancestor holds {MANIFEST_NAME}"
        ));
    };
    knowledge_architect_gates::run(&root, &gates(), args)
}

/// A run that could not start exits 2, as the library's own refusals do, per
/// `design@gates@verdict-from-each-gate-s-own-result`.
fn abort(message: &str) -> ExitCode {
    complain(&format!("xtask: {message}"));
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use knowledge_architect_gates::Check;

    #[test]
    fn checks_the_contribution_tree_against_our_base_without_rechecking_history() {
        let gates = gates();
        let names: Vec<&str> = gates.iter().map(|gate| gate.name.as_str()).collect();
        let mut expected = vec!["rebased", "clean", "fmt", "check", "clippy"];
        // The machine, never the library's answer, which is what the test judges.
        if !cfg!(windows) {
            expected.push("clippy-x86_64-pc-windows-gnu");
        }
        expected.extend(["doc", "test"]);
        assert_eq!(names, expected);
        let Check::Command { args, .. } = &gates[0].check else {
            panic!("the rebased gate runs a command");
        };
        assert_eq!(
            *args,
            ["merge-base", "--is-ancestor", "origin/main", "HEAD"]
        );
        let Check::Command { args, .. } = &gates[3].check else {
            panic!("the check gate runs a command");
        };
        assert_eq!(
            *args,
            [
                "run",
                "-q",
                "--release",
                "-p",
                "knowledge-architect",
                "--",
                "check"
            ]
        );
    }

    /// Otherwise that gate fails on every machine that has not installed the target by hand.
    #[test]
    fn the_toolchain_file_declares_the_cross_gate_s_target() {
        let toolchain = include_str!("../../../rust-toolchain.toml");
        let line = format!("targets = [\"{WINDOWS}\"]");
        assert!(toolchain.lines().any(|l| l == line), "no `{line}`");
    }

    /// In the dev profile a gate could replace the program that runs the gates, which Windows refuses.
    /// .cargo/config.toml explains it.
    #[test]
    fn the_x_alias_runs_the_maintenance_crate_in_release() {
        for (file, text) in [
            (
                "the cargo configuration",
                include_str!("../../../.cargo/config.toml"),
            ),
            (
                "the snippet",
                include_str!("../../../crates/cli/src/create/scaffold/cargo-config.toml"),
            ),
        ] {
            let aliases: Vec<&str> = text.lines().filter(|l| l.starts_with("x = ")).collect();
            assert_eq!(
                aliases,
                ["x = \"run -q --release -p xtask --\""],
                "in {file}"
            );
        }
    }
}
