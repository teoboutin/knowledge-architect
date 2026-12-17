//! Machine-local information is private for every harness selection.

mod support;

use support::Sandbox;

const FINDING: &str = "ineffective or overly broad rules";

fn unignored(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/state/\n",
    );
    sandbox.stage();
    sandbox
}

/// The claim: the rule is required even if there is no machine-local file.
/// Restoring the rule makes an untracked private file invisible to the walk.
#[test]
fn an_unignored_local_instruction_file_fails_the_check() {
    let sandbox = unignored("local-unignored");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(FINDING).count(), 1, "{out}");
    assert!(out.contains("preview `klarch setup`"), "{out}");
    sandbox.write(".knowledge-architect/local.md", "# This machine\n");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(FINDING).count(), 1, "{out}");

    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/state/\n/.knowledge-architect/local.md\n",
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a line in the per-user excludes file does not pass a project whose `.gitignore`
/// lacks it. The precondition shows the user-level file works for git run without the pin. Both
/// runs name that file's configuration as git's global one, through `GIT_CONFIG_GLOBAL`, so the
/// configuration of the machine that runs the test decides nothing.
#[test]
fn the_per_user_excludes_file_does_not_pass_the_check() {
    let sandbox = unignored("local-user-level");
    let home = sandbox.outside("home");
    std::fs::create_dir_all(&home).expect("a home directory");
    let excludes = home.join("excludes");
    std::fs::write(&excludes, ".knowledge-architect/local.md\n").expect("the excludes file");
    let config = home.join(".gitconfig");
    // A git configuration value reads a backslash as an escape, and refuses `\U` and its like, so
    // a Windows path is written with each backslash doubled.
    let excludes = excludes.display().to_string().replace('\\', "\\\\");
    std::fs::write(&config, format!("[core]\n\texcludesFile = {excludes}\n"))
        .expect("the user's configuration");
    let unpinned = sandbox
        .git_command(&["check-ignore", "-q", ".knowledge-architect/local.md"])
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
    let sandbox = Sandbox::new("local-forced", "minimal");
    sandbox.write(".knowledge-architect/local.md", "# This machine\n");
    sandbox.git(&["add", "-f", ".knowledge-architect/local.md"]);
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("phase 2:"), "{out}");
    assert!(out.contains(".knowledge-architect/local.md"), "{out}");
    assert!(!out.contains(FINDING), "{out}");
}
