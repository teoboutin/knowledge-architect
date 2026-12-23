//! The `gates` subcommand: this repository's gate list, run by the published gates library.
//!
//! The list below is the primary home of what this repository's gates are, per
//! `design@xtask@gates-list-primary-home`. How they run is the library's,
//! `register@gates@design`.

use knowledge_architect::MANIFEST_NAME;
use knowledge_architect_gates::GatesArgs;
use knowledge_architect_gates::{
    cross_clippy, process::complain, project_root, rust_project, Checker, Gate,
};
use std::process::ExitCode;

/// The target of the cross gate: the code particular to Windows is judged on the machine that writes
/// it, and not by CI alone. The `-gnu` target, since the gate's stub fails for an `-msvc` one, per
/// `design@xtask@gates-list-primary-home`.
const WINDOWS: &str = "x86_64-pc-windows-gnu";

/// We omit the range check from the recommended Rust list and build our checker locally.
/// Outside Windows we also run clippy for Windows after native clippy. CI runs the list on a
/// pull request through `cargo --locked x gates --locked --fail-fast --merge-ready --full --ci`
/// on Linux, and on Windows, weekly on main and at a release tag through the same command without
/// `--merge-ready`: `--locked` is a
/// flag because locally a legitimately updated `Cargo.lock` must not fail a gate, while in CI lock
/// drift is exactly what must fail, per `design@xtask@ci-differs-by-flags`.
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
    // The root is the nearest ancestor holding the checker's manifest, its name spelled by
    // `check`'s constant, so a rename of the manifest cannot leave xtask looking for the old one;
    // the dependency on `check` costs nothing, since the check gate builds it anyway.
    let Some(root) = project_root(&cwd, MANIFEST_NAME) else {
        return abort(&format!(
            "not inside the project: no ancestor holds {MANIFEST_NAME}"
        ));
    };
    knowledge_architect_gates::run(&root, &gates(), args)
}

/// A run that could not start exits 2, as the library's own refusals do, per
/// `design@gates@a-refusal-exits-two`.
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

    /// The claim: the toolchain file declares the cross gate's target, or the gate fails on a machine
    /// whose toolchain does not hold it, which CI's are. Mutation checked: `targets = []`; caught.
    #[test]
    fn the_toolchain_file_declares_the_cross_gate_s_target() {
        let toolchain = include_str!("../../../rust-toolchain.toml");
        let line = format!("targets = [\"{WINDOWS}\"]");
        assert!(toolchain.lines().any(|l| l == line), "no `{line}`");
    }

    /// The claim: the alias `x` runs the maintenance crate in release, here and in the configuration a
    /// project is given, so no gate replaces the binary that runs the gates where the gate's cargo
    /// reads the inputs of the cargo that built it, which a caller's `RUSTC_BOOTSTRAP` changes, since
    /// the gates library removes it from every child it starts, as .cargo/config.toml explains. The snippet is no TOML
    /// before its placeholder is filled, so the lines are read. Mutations checked: `--release` removed
    /// from either; each caught.
    #[test]
    fn the_x_alias_runs_the_maintenance_crate_in_release() {
        for (file, text) in [
            (
                "the cargo configuration",
                include_str!("../../../.cargo/config.toml"),
            ),
            (
                "the snippet",
                include_str!("../../../crates/create/src/scaffold/cargo-config.toml"),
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
