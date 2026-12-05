//! The machine-local instruction file, `CLAUDE.local.md`, under the `claude` harness: the check
//! requires git's ignore rules to cover it at the project's root, per `design@check@agents-table`,
//! asked with the per-user excludes file pinned away, per `design@git@per-user-ignore-file-pinned`.
//!
//! Each test runs `klarch` in a copy of `minimal`, served for `claude` and its set installed, as
//! `support::harnessed` makes it, whose `.gitignore` holds the line; or in a copy of `minimal` as it
//! is, which declares `harness = []`.

mod support;

use support::{harnessed, project, Sandbox};

/// The start of the finding's message.
const FINDING: &str = "git's ignore rules do not cover CLAUDE.local.md";

/// The harnessed copy with its `.gitignore` emptied and staged: no rule covers the file.
fn unignored(tag: &str) -> Sandbox {
    let sandbox = harnessed(tag);
    sandbox.write(".gitignore", "");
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

    sandbox.write(".gitignore", "CLAUDE.local.md\n");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: under `harness = []` the check asks nothing of the file, so a project whose ignore
/// rules do not cover it passes. A regression guard: the gathering asks nothing under that list
/// and the check returns before the finding, in `path@model@src/phases.rs` and
/// `path@check@src/check/agents.rs`, so the wrong implementation spans both files.
#[test]
fn no_harness_asks_nothing_of_the_local_instruction_file() {
    let sandbox = project("minimal");
    assert!(!sandbox.path(".gitignore").exists());
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a line in the per-user excludes file does not pass a project whose own rules lack
/// it, so the verdict is the same on every machine. The precondition shows the user-level file
/// works for git run without the pin. Mutation checked: `-c core.excludesFile=/dev/null` in `run`
/// of `path@git@src/git.rs` made `-c core.klarchProbe=unset`; caught.
#[test]
fn the_per_user_excludes_file_does_not_pass_the_check() {
    let sandbox = unignored("local-user-level");
    let home = sandbox.outside("home");
    std::fs::create_dir_all(&home).expect("a home directory");
    let excludes = home.join("excludes");
    std::fs::write(&excludes, "CLAUDE.local.md\n").expect("the excludes file");
    std::fs::write(
        home.join(".gitconfig"),
        format!("[core]\n\texcludesFile = {}\n", excludes.display()),
    )
    .expect("the user's configuration");
    let unpinned = sandbox
        .git_command(&["check-ignore", "-q", "CLAUDE.local.md"])
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("GIT_CONFIG_GLOBAL")
        .status()
        .expect("git runs");
    assert!(unpinned.success(), "the user-level file covers the path");
    let (out, err, code) = support::run_with_env(&sandbox.dir, &["check"], &[("HOME", &home)]);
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

/// The claim: `commits` judges each commit of its range with the working tree's ignore rules, as
/// it asks every ignore question, so a commit fails on the finding while the working tree's
/// `.gitignore` lacks the line, and passes once it holds it, with no commit changed. Mutation
/// checked: `local_document_ignored: self.local_document_ignored` in `Assembly::inputs` of
/// `path@check@src/commands/history.rs` made `local_document_ignored: None`; caught.
#[test]
fn commits_asks_the_working_tree_s_rules() {
    let sandbox = harnessed("local-commits");
    sandbox.git(&["commit", "-q", "-m", "The project is created"]);
    sandbox.write("notes/more.md", "# More\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "A note"]);
    sandbox.write(".gitignore", "");
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(FINDING), "{out}");
    sandbox.write(".gitignore", "CLAUDE.local.md\n");
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 0, "{out}{err}");
}
