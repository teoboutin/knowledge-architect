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

/// The start of the message of the finding on a commit that holds the file.
const COMMITTED: &str = "this commit holds CLAUDE.local.md";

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

/// The claims: `commits` reports a judged commit whose tree holds the local instruction file, on
/// that commit alone, though the `.gitignore` files cover the file and the next commit untracks
/// it. And while the index tracks the file under rules that cover it, `commits` does not report
/// those rules as not covering it. Mutations checked: the condition
/// `matches!(source, Source::Commit(_))` of `local_document_committed` in `commit_tree` of
/// `path@check@src/commands/history/tree.rs` made `false`, caught; `--no-index` dropped from
/// `gitignore_files_cover` of `path@git@src/listing.rs`, caught.
#[test]
fn commits_reports_a_commit_that_holds_the_local_instruction_file() {
    let sandbox = harnessed("local-held");
    sandbox.git(&["commit", "-q", "-m", "The project is created"]);
    sandbox.write("CLAUDE.local.md", "# This machine\n");
    sandbox.git(&["add", "-f", "CLAUDE.local.md"]);
    sandbox.git(&["commit", "-q", "-m", "The local file forced in"]);
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(COMMITTED).count(), 1, "{out}");
    assert!(!out.contains(FINDING), "{out}");
    sandbox.git(&["rm", "-q", "--cached", "CLAUDE.local.md"]);
    sandbox.git(&["commit", "-q", "-m", "The local file untracked"]);
    let (out, err, code) = sandbox.run(&["commits", "HEAD~2..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(COMMITTED).count(), 1, "{out}");
    assert!(out.contains("CLAUDE.local.md"), "{out}");
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `commits` judges each commit of its range with the working tree's ignore rules, as
/// it asks every ignore question, so a commit fails on the finding while the working tree's
/// `.gitignore` lacks the line, and passes once it holds it, with no commit changed. Mutation
/// checked: `local_document_ignored: self.local_document_ignored` in `Assembly::inputs` of
/// `path@check@src/commands/history/tree.rs` made `local_document_ignored: None`; caught.
#[test]
fn commits_asks_the_working_tree_s_rules() {
    let sandbox = harnessed("local-commits");
    sandbox.git(&["commit", "-q", "-m", "The project is created"]);
    sandbox.write("notes/more.md", "# More\n");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "A note"]);
    sandbox.write(".gitignore", "/.knowledge-architect/worktrees/\n");
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(FINDING), "{out}");
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    let (out, err, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 0, "{out}{err}");
}
