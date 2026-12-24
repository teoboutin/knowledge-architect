//! Tests of this workspace start apart from the Git repository and settings of whoever runs them, per
//! `design@knowledge-architect@tests-apart-from-the-callers-git`.
#![cfg(unix)]

use std::path::Path;
use std::process::Command;

// This target links no library of its package, so it reads the variable itself, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// Without the runner of the Cargo configuration, `git rebase -x 'cargo test'` in a linked worktree
/// writes fixtures into the index and the configuration of the repository being rebased.
#[test]
fn cargo_starts_a_test_through_the_script() {
    let global = std::env::var("GIT_CONFIG_GLOBAL").unwrap_or_default();
    assert_eq!(
        global, "/dev/null",
        "this program was not started by `cargo test` with the runner of .cargo/config.toml"
    );
    assert!(std::env::var_os("GIT_DIR").is_none());
}

/// A test loses the variables with which a hook names its repository. A program loses none, since
/// `cargo klarch check --staged` in a hook reads the index of the commit being made.
#[test]
fn a_test_loses_the_callers_repository_and_a_program_keeps_it() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cargo/run-apart-from-git.sh");
    let scratch = tempfile::TempDir::with_prefix("klarch-runner-").expect("a directory");
    let seen = |place: &str| {
        let dir = scratch.path().join(place);
        std::fs::create_dir_all(&dir).expect("a directory");
        let program = dir.join("env");
        std::os::unix::fs::symlink("/usr/bin/env", &program).expect("a link");
        let out = Command::new(&script)
            .arg(&program)
            .env("GIT_DIR", "/nowhere/.git")
            .env("GIT_INDEX_FILE", "/nowhere/index")
            .env("GIT_SEQUENCE_EDITOR", "/nowhere/editor")
            .env_remove("GIT_CONFIG_GLOBAL")
            .output()
            .expect("the script runs");
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).expect("text")
    };
    let test = seen("target/debug/deps");
    assert!(!test.contains("/nowhere"), "{test}");
    assert!(test.contains("GIT_CONFIG_GLOBAL=/dev/null"), "{test}");
    let program = seen("target/debug");
    assert!(program.contains("GIT_DIR=/nowhere/.git"), "{program}");
    assert!(
        program.contains("GIT_INDEX_FILE=/nowhere/index"),
        "{program}"
    );
    assert!(!program.contains("GIT_CONFIG_GLOBAL"), "{program}");
}
