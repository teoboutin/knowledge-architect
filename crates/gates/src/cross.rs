//! Clippy for another system than the machine's, as a gate that a project can add to its list.
//! `design@gates@cross-clippy-gate` says what it finds and why it is not in the recommended list.

use crate::distill::Distiller;
use crate::gates::{Check, Gate};

/// Named as the C compiler and archiver of the target. It succeeds and makes nothing.
const STUB: &str = "true";

/// A gate that runs Clippy on the whole workspace for `target`, a triple such as
/// `x86_64-pc-windows-gnu`, with warnings denied. Add it to your list:
///
/// ```
/// use knowledge_architect_gates::{cross_clippy, rust_project, Checker};
///
/// let checker = Checker { package: "xtask", prefix: &["klarch"] };
/// let mut gates = rust_project(checker, "origin/main");
/// gates.extend(cross_clippy("x86_64-pc-windows-gnu"));
/// ```
///
/// It returns `None` on a machine that runs the target's own system, one of Linux, macOS and
/// Windows. The processor and the C library do not count, so an `x86_64` Linux machine gets no gate
/// for `aarch64-unknown-linux-gnu`, and code particular to that target is not checked. A target of
/// any other system gets the gate on every machine.
///
/// The gate is named `clippy-<target>`. It needs the target's standard library, from
/// `rustup target add <target>` or the `targets` of your `rust-toolchain.toml`.
///
/// It needs no cross compiler, since Clippy links nothing. Its `envs` name the program `true`,
/// which must be on the path, as the target's C and C++ compiler and archiver. They also empty
/// `RUSTC_WRAPPER`, since a wrapper such as `sccache` can refuse that program. A build script that
/// compiles C then succeeds with nothing compiled. One that looks for a library or asks the
/// compiler what it supports can fail or get a wrong answer. If you have a real cross compiler,
/// remove these variables from the gate's `envs`. An `-msvc` target fails with `true`.
pub fn cross_clippy(target: &str) -> Option<Gate> {
    gate_on(target, std::env::consts::OS)
}

/// [`cross_clippy`] on a machine whose `std::env::consts::OS` is `machine`.
fn gate_on(target: &str, machine: &str) -> Option<Gate> {
    if system(target) == Some(machine) {
        return None;
    }
    let args = [
        "clippy",
        "--workspace",
        "--all-targets",
        "--target",
        target,
        "--",
        "-D",
        "warnings",
    ];
    // Set both spellings. The `cc` crate reads the one with hyphens first, so a compiler that the
    // caller exported under it would win. See
    // `grounding@knowledge-architect@clippy-for-another-system`.
    let spellings = [target.to_owned(), target.replace('-', "_")];
    let mut envs: Vec<(String, String)> = ["CC", "CXX", "AR"]
        .iter()
        .flat_map(|tool| spellings.iter().map(move |t| format!("{tool}_{t}")))
        .map(|name| (name, STUB.to_owned()))
        .collect();
    envs.push(("RUSTC_WRAPPER".to_owned(), String::new()));
    Some(Gate {
        name: format!("clippy-{target}"),
        check: Check::Command {
            program: "cargo".to_owned(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            envs,
            resolves: true,
        },
        merge_ready_only: false,
        distiller: Distiller::WithoutProgress,
    })
}

/// The system of a target as `std::env::consts::OS` spells it, for the three that a developer's
/// machine commonly runs. Any other has none, Android included although its triple names Linux.
fn system(target: &str) -> Option<&'static str> {
    let segments: Vec<&str> = target.split('-').collect();
    if segments.contains(&"windows") {
        Some("windows")
    } else if segments.contains(&"darwin") {
        Some("macos")
    } else {
        match segments[..] {
            [.., "linux", env] if !matches!(env, "android" | "androideabi") => Some("linux"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_runs_clippy_for_the_target_under_the_stub() {
        let gate = gate_on("x86_64-pc-windows-gnu", "linux").expect("a gate");
        assert_eq!(gate.name, "clippy-x86_64-pc-windows-gnu");
        let Check::Command {
            program,
            args,
            envs,
            resolves,
        } = &gate.check
        else {
            panic!("the gate runs a command");
        };
        assert_eq!(program, "cargo");
        assert_eq!(
            *args,
            [
                "clippy",
                "--workspace",
                "--all-targets",
                "--target",
                "x86_64-pc-windows-gnu",
                "--",
                "-D",
                "warnings"
            ]
        );
        let envs: Vec<(&str, &str)> = envs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(
            envs,
            [
                ("CC_x86_64-pc-windows-gnu", "true"),
                ("CC_x86_64_pc_windows_gnu", "true"),
                ("CXX_x86_64-pc-windows-gnu", "true"),
                ("CXX_x86_64_pc_windows_gnu", "true"),
                ("AR_x86_64-pc-windows-gnu", "true"),
                ("AR_x86_64_pc_windows_gnu", "true"),
                ("RUSTC_WRAPPER", ""),
            ]
        );
        assert!(*resolves && !gate.merge_ready_only);
        assert_eq!(gate.distiller, Distiller::WithoutProgress);
    }

    #[test]
    fn the_gate_is_asked_for_the_machine_that_runs() {
        for (target, own) in [
            ("x86_64-pc-windows-gnu", cfg!(target_os = "windows")),
            ("aarch64-apple-darwin", cfg!(target_os = "macos")),
            ("x86_64-unknown-linux-gnu", cfg!(target_os = "linux")),
        ] {
            assert_eq!(cross_clippy(target).is_none(), own, "{target}");
        }
    }

    #[test]
    fn the_gate_is_absent_on_a_machine_of_the_target_s_system_alone() {
        for (target, own) in [
            ("x86_64-pc-windows-gnu", Some("windows")),
            ("aarch64-pc-windows-gnullvm", Some("windows")),
            ("aarch64-apple-darwin", Some("macos")),
            ("x86_64-unknown-linux-gnu", Some("linux")),
            ("aarch64-unknown-linux-musl", Some("linux")),
            ("aarch64-linux-android", None),
            ("armv7-linux-androideabi", None),
            ("wasm32-unknown-unknown", None),
            ("aarch64-apple-ios", None),
        ] {
            for machine in ["linux", "windows", "macos", "freebsd"] {
                assert_eq!(
                    gate_on(target, machine).is_none(),
                    own == Some(machine),
                    "{target} on {machine}"
                );
            }
        }
    }
}
