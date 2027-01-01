//! `cargo x gates`: this repository's own list of gates. The library runs them. Why these gates is
//! in `design@xtask@gates-list-primary-home`.

use crate::MANIFEST_NAME;
use knowledge_architect_gates::GatesArgs;
use knowledge_architect_gates::{
    cross_clippy, process::complain, project_root, rust_project, Checker, Gate,
};
use std::process::ExitCode;

/// The target of the gate that finds code which does not compile on Windows. Keep a `-gnu` one,
/// since the gate fails for `-msvc`, per `design@gates@cross-clippy-gate`.
const WINDOWS: &str = "x86_64-pc-windows-gnu";

/// The recommended list, with Clippy for Windows on every other system.
fn gates() -> Vec<Gate> {
    let mut gates = rust_project(
        Checker {
            package: "knowledge-architect",
            prefix: &[],
        },
        "origin/main",
    );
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
    let Some(root) = project_root(&cwd, MANIFEST_NAME) else {
        return abort(&format!(
            "not inside the project: no ancestor holds {MANIFEST_NAME}"
        ));
    };
    knowledge_architect_gates::run(&root, &gates(), args)
}

/// Exits 2, as the library does if no gate ran.
fn abort(message: &str) -> ExitCode {
    complain(&format!("xtask: {message}"));
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use knowledge_architect_gates::Check;

    #[test]
    fn checks_the_contribution_and_its_commits_against_our_base() {
        let gates = gates();
        let names: Vec<&str> = gates.iter().map(|gate| gate.name.as_str()).collect();
        let mut expected = vec!["rebased", "clean", "fmt", "check", "commits", "clippy"];
        // Ask the machine and not `cross_clippy`, which is what this test judges.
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
        let Check::Command { args, .. } = &gates[4].check else {
            panic!("the commits gate runs a command");
        };
        assert_eq!(
            args[args.len() - 4..],
            ["commits", "origin/main..HEAD", "--base", "origin/main"]
        );
    }

    /// Without the target that gate fails on every machine where nobody installed it by hand.
    #[test]
    fn the_toolchain_file_declares_the_cross_gate_s_target() {
        let toolchain = include_str!("../../../rust-toolchain.toml");
        let line = format!("targets = [\"{WINDOWS}\"]");
        assert!(toolchain.lines().any(|l| l == line), "no `{line}`");
    }

    /// In the dev profile a gate could replace the program that runs the gates, which Windows
    /// refuses. See .cargo/config.toml.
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
