//! The machine-local instruction file, `CLAUDE.local.md`, under the `claude` harness: the check
//! requires the `.gitignore` files to cover it at the project's root, and `commits` refuses a
//! commit that holds it, per `design@check@local-file-ignored`,
//! `design@check@local-file-committed-is-a-finding` and
//! `design@check@local-file-asked-of-gitignore-files`.
//!
//! Each test runs `klarch` in a copy of `minimal`, served for `claude` and its set installed, as
//! `support::harnessed` makes it, whose `.gitignore` holds the line.

mod support;

use support::{harnessed, Sandbox};

/// The start of the finding's message.
const FINDING: &str = "the .gitignore files do not cover CLAUDE.local.md";

/// The harnessed copy with only the pool rule staged in `.gitignore`.
fn unignored(tag: &str) -> Sandbox {
    let sandbox = harnessed(tag);
    sandbox.write(".gitignore", "/.knowledge-architect/worktrees/\n");
    sandbox.stage();
    sandbox
}

/// The claims: under the `claude` harness, a project whose ignore rules do not cover the local
/// instruction file fails the check with one finding on that path, whether or not the file exists,
/// naming the line in `.gitignore` as the repair; with the line, the file present, it passes.
/// Mutation checked: `local_document_ignored: self.tree.local_document_ignored()` in `inputs` of
/// `path@check@src/commands/gathered.rs` made `local_document_ignored: None`; caught.
#[test]
fn an_unignored_local_instruction_file_fails_the_check() {
    let sandbox = unignored("local-unignored");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(FINDING).count(), 1, "{out}");
    assert!(
        out.contains("add the line `CLAUDE.local.md` to the .gitignore at the project's root"),
        "{out}"
    );
    sandbox.write("CLAUDE.local.md", "# This machine\n");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(FINDING).count(), 1, "{out}");

    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a line in the per-user excludes file does not pass a project whose `.gitignore`
/// lacks it. The precondition shows the user-level file works for git run without the pin. Both
/// runs name that file's configuration as git's global one, through `GIT_CONFIG_GLOBAL`, so the
/// configuration of the machine that runs the test decides nothing. Two guards of
/// `path@git@src/` keep the file out, so the wrong implementation drops both: the pin
/// `-c core.excludesFile=/dev/null` in `run` made `-c core.klarchProbe=unset`, and
/// `name == b".gitignore"` in `covered_by_a_gitignore_file` made `!name.is_empty()`; caught, with
/// `GIT_CONFIG_GLOBAL=/dev/null` set for the test run and without it. Either mutation alone
/// survives, the other guard holding.
#[test]
fn the_per_user_excludes_file_does_not_pass_the_check() {
    let sandbox = unignored("local-user-level");
    let home = sandbox.outside("home");
    std::fs::create_dir_all(&home).expect("a home directory");
    let excludes = home.join("excludes");
    std::fs::write(&excludes, "CLAUDE.local.md\n").expect("the excludes file");
    let config = home.join(".gitconfig");
    // A git configuration value reads a backslash as an escape, and refuses `\U` and its like, so
    // a Windows path is written with each backslash doubled.
    let excludes = excludes.display().to_string().replace('\\', "\\\\");
    std::fs::write(&config, format!("[core]\n\texcludesFile = {excludes}\n"))
        .expect("the user's configuration");
    let unpinned = sandbox
        .git_command(&["check-ignore", "-q", "CLAUDE.local.md"])
        .env("HOME", &home)
        .env("GIT_CONFIG_GLOBAL", &config)
        .status()
        .expect("git runs");
    assert!(unpinned.success(), "the user-level file covers the path");
    let (out, err, code) = support::run_with_env(
        &sandbox.dir,
        &["check"],
        &[("HOME", &home), ("GIT_CONFIG_GLOBAL", &config)],
    );
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(FINDING).count(), 1, "{out}");
}

/// The claim: a local instruction file the index holds, under a rule that covers it, is the phase-2
/// finding on a tracked and ignored file, and the run stops there, so the last phase's finding is
/// not printed beside it. A regression guard over the phase gate, which no edit of this change's
/// code alone undoes: the wrong implementation, the finding raised in phase 2, spans the gathering,
/// `tree` and the check.
#[test]
fn a_forced_local_instruction_file_is_tracked_and_ignored() {
    let sandbox = harnessed("local-forced");
    sandbox.write("CLAUDE.local.md", "# This machine\n");
    sandbox.git(&["add", "-f", "CLAUDE.local.md"]);
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("phase 2:"), "{out}");
    assert!(out.contains("CLAUDE.local.md"), "{out}");
    assert!(!out.contains(FINDING), "{out}");
}
