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

/// This repository's gates: the recommended list of a Rust project that uses the checker, with
/// the checker being this repository's own package, built from the checkout, and clippy for Windows
/// after clippy, except on Windows, where clippy runs for the machine's own target. CI runs it on a
/// pull request through `cargo --locked x gates --locked --fail-fast --merge-ready --full --ci`
/// on Linux, and on Windows and macOS and at a release tag through the same command without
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

    /// The claim: this repository runs the recommended list, with its own package as the checker and
    /// origin/main as the base, and, after `clippy`, the cross gate, but on Windows. Mutation check:
    /// another package or base fails the commits gate's assertion; the insertion of the cross gate
    /// removed fails the names, and so does `cross_clippy` asked for the machine `windows` elsewhere.
    #[test]
    fn this_repository_runs_the_recommended_list_over_its_own_checker_and_the_cross_gate() {
        let gates = gates();
        let names: Vec<&str> = gates.iter().map(|gate| gate.name.as_str()).collect();
        let mut expected = vec!["rebased", "clean", "fmt", "check", "commits", "clippy"];
        // The machine, never the library's answer, which is what the test judges.
        if !cfg!(windows) {
            expected.push("clippy-x86_64-pc-windows-gnu");
        }
        expected.extend(["doc", "test"]);
        assert_eq!(names, expected);
        let Check::Command { args, .. } = &gates[4].check else {
            panic!("the commits gate runs a command");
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
                "commits",
                "origin/main..HEAD"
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
    /// the gates library removes it from every child it starts, per
    /// `design@agent-skills@release-maintenance-build`. The snippet is no TOML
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
                include_str!("../../../crates/agent-skills/snippets/cargo-config.toml"),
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

    /// The claim: the parse test of the saved workflows reads the variable the library's `--ci`
    /// sets, though it spells it by hand, since its crate depends on no other. Mutation checked:
    /// the spelling in `path@agent-skills@src/workflow_parse.rs` changed by one letter; caught.
    #[test]
    fn the_parse_test_reads_the_library_s_ci_variable() {
        let source = include_str!("../../../crates/agent-skills/src/workflow_parse.rs");
        let line = format!(
            "const CI_VAR: &str = \"{}\";",
            knowledge_architect_gates::CI_VAR
        );
        assert!(source.contains(&line), "no `{line}` in the parse test");
    }
}
