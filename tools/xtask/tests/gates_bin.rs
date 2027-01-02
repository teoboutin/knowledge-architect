//! Runs the built `xtask` over a fake project, whose `cargo` is the program fake-cargo. Never start
//! the real gates here, neither through the alias nor directly. They would run this suite again.

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use std::path::Path;
use std::process::{Command, Stdio};

use support::apart_from_the_callers_git;

mod support;

/// A directory with the checker's manifest, by which the tool recognises a project. Its `bin` holds
/// `path@xtask@src/bin/fake_cargo.rs` under the name `cargo`.
fn fake_project(name: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-gates-bin-{name}-"))
        .expect("a scratch directory");
    let dir = scratch.path();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).expect("the fake project can be created");
    std::fs::write(dir.join("knowledge-architect.toml"), "")
        .expect("the root marker can be written");
    let cargo = bin.join(format!("cargo{}", std::env::consts::EXE_SUFFIX));
    // Link the program, and never write it. Linux refuses to run a file that a process holds open
    // for writing, and a child that another thread started can still hold it. Tests failed at
    // random on that. Windows has no such refusal, and a link there needs a right.
    #[cfg(unix)]
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_fake-cargo"), cargo).expect("the fake cargo");
    #[cfg(not(unix))]
    std::fs::copy(env!("CARGO_BIN_EXE_fake-cargo"), cargo).expect("the fake cargo");
    scratch
}

fn xtask_in(project: &Path, fail_on: &str) -> Command {
    let mut command = apart_from_the_callers_git(env!("CARGO_BIN_EXE_xtask"));
    let inherited = std::env::var_os("PATH").expect("PATH is set");
    let path = std::env::join_paths(
        std::iter::once(project.join("bin")).chain(std::env::split_paths(&inherited)),
    )
    .expect("a path");
    command
        .arg("gates")
        .current_dir(project)
        .env("PATH", path)
        .env("FAIL_ON", fail_on)
        // What a test looks for in the log. No gate may inherit it.
        .env("RUSTC_BOOTSTRAP", "1")
        // CI runs this suite in GitHub Actions, where the gates print more.
        .env_remove("GITHUB_ACTIONS")
        .env_remove("CARGO_TERM_COLOR")
        .stdin(Stdio::null());
    command
}

/// What a Git command in `project` prints.
fn git(project: &Path, args: &[&str]) -> String {
    let out = apart_from_the_callers_git("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Makes the project a Git repository with a base commit and one commit of a branch on it. With
/// `origin_at` = `"base"`, `origin/main` is the base, and the branch is rebased. With anything else
/// it is another commit on the base, so main has moved.
///
/// A run leaves the tree clean, since the base ignores what a run writes and the fake cargo.
fn with_history(project: &Path, origin_at: &str) {
    let git = |args: &[&str]| git(project, args);
    git(&["init", "-q"]);
    // A contributor's own settings could change the outcome. With `core.ignoreStat` the gate
    // `clean` would take every entry for a hidden one.
    let hooks = project.join(".git").join("no-hooks");
    for (key, value) in [
        ("user.name", "fixture"),
        ("user.email", "fixture@example.invalid"),
        ("commit.gpgsign", "false"),
        ("core.hooksPath", hooks.to_str().expect("a UTF-8 path")),
        ("core.autocrlf", "false"),
        ("core.ignoreStat", "false"),
    ] {
        git(&["config", key, value]);
    }
    std::fs::write(project.join(".gitignore"), "bin/\ntarget/\nstdout.txt\n")
        .expect("the ignore file");
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    git(&["commit", "-q", "--allow-empty", "-m", "the branch"]);
    let target = if origin_at == "base" {
        base
    } else {
        let tree = git(&["rev-parse", "HEAD^{tree}"]);
        git(&["commit-tree", &tree, "-p", &base, "-m", "main moved"])
    };
    git(&["update-ref", "refs/remotes/origin/main", &target]);
}

/// A caller has to tell a run that never started from a gate that failed.
#[test]
fn outside_a_project_the_gates_exit_two() {
    let scratch = fake_project("outside");
    let project = scratch.path();
    std::fs::remove_file(project.join("knowledge-architect.toml")).expect("the marker removed");
    let output = xtask_in(project, "")
        .output()
        .expect("the built xtask binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("not inside the project"), "{stderr}");
}

/// Codex and GitHub Actions give every command a pipe. Whoever filters the report still reads the
/// verdict at its end. See `design@gates@a-pipe-on-the-report`.
#[test]
fn a_piped_report_ends_with_the_verdict() {
    let scratch = fake_project("pipe");
    let project = scratch.path();
    for (fail_on, code, end) in [("", 0, "gates ok: "), ("doc", 1, "gates FAILED: doc")] {
        let output = xtask_in(project, fail_on)
            .stdout(Stdio::piped())
            .output()
            .expect("the built xtask binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(code), "{stdout}");
        let last = stdout.lines().last().unwrap_or_default();
        assert!(last.starts_with(end), "{stdout}");
    }
}

#[test]
fn a_failing_gate_fails_the_run_and_the_rest_still_log() {
    let scratch = fake_project("redgate");
    let project = scratch.path();
    let (status, stdout, _) = gates_output(project, "doc");
    assert!(!status.success());
    assert!(stdout.contains("doc        FAILED"));
    assert!(stdout.contains("induced failure"), "the extract is shown");
    assert!(project.join("target/gates/test.log").is_file());
    assert!(
        stdout.ends_with("\ngates FAILED: doc\n"),
        "agents read the end of a saved report: {stdout}"
    );
}

/// A test fails at random. Whoever sees it runs the gates again, which removes the log, and then other
/// failures follow. The output of the first has to be there still, under the name that the report
/// gave. The name of the Clippy gate for Windows begins with `clippy-` too. It fails with the other here, and each keeps
/// files of its own.
#[test]
fn the_output_of_a_failed_gate_outlives_the_next_runs() {
    let scratch = fake_project("kept");
    let project = scratch.path();
    let failed = project.join("target/gates/failed");
    let names = || {
        let mut names: Vec<String> = std::fs::read_dir(&failed)
            .expect("the kept logs")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .into_string()
                    .expect("UTF-8")
            })
            .collect();
        names.sort();
        names
    };
    let (_, stdout, _) = gates_output(project, "clippy");
    assert!(
        stdout.contains("target/gates/failed/clippy-1.log"),
        "{stdout}"
    );
    let (status, stdout, _) = gates_output(project, "");
    assert!(status.success(), "{stdout}");
    assert!(!stdout.contains("failed/"), "{stdout}");
    let first = std::fs::read_to_string(failed.join("clippy-1.log")).expect("the first");
    assert!(first.contains("induced failure"), "{first}");
    for n in 2..=6 {
        let (_, stdout, _) = gates_output(project, "clippy");
        // Once as the gate ends and once above what it printed.
        let named = format!("full log: target/gates/failed/clippy-{n}.log");
        assert_eq!(stdout.matches(&named).count(), 2, "{stdout}");
    }
    // On Windows the ordinary Clippy gate covers that platform, so the second does not exist.
    let mut gates = vec!["clippy"];
    if !cfg!(windows) {
        gates.push("clippy-x86_64-pc-windows-gnu");
    }
    let expected: Vec<String> = gates
        .iter()
        .flat_map(|gate| (2..=6).map(move |n| format!("{gate}-{n}.log")))
        .collect();
    assert_eq!(names(), expected);
}

/// The next run replaces `test.log`, so a report that names it beside a failure would come to lead to
/// the output of another run.
#[test]
fn the_line_on_slow_tests_names_the_kept_log_of_a_failed_gate() {
    let scratch = fake_project("slow");
    let (_, stdout, _) = gates_output_with(scratch.path(), "test", &[], &[("SLOW", "1")]);
    let line = stdout
        .lines()
        .find(|line| line.starts_with("slow tests"))
        .expect("the line on slow tests");
    assert!(line.contains("soak::long"), "{line}");
    assert!(line.contains("target/gates/failed/test-1.log"), "{line}");
}

/// Without its program a gate has no exit code to fail with, and the run must not pass for that.
#[test]
fn a_gate_whose_program_is_missing_fails_the_run() {
    let scratch = fake_project("no-cargo");
    let project = scratch.path();
    let empty = project.join("empty");
    std::fs::create_dir(&empty).expect("an empty directory");
    let empty = empty.to_str().expect("a UTF-8 path");
    let (status, stdout, _) = gates_output_with(project, "", &[], &[("PATH", empty)]);
    assert_eq!(status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("fmt        could not run"), "{stdout}");
    let end = stdout.lines().last().unwrap_or_default();
    assert!(
        end.starts_with("gates FAILED: fmt (could not run), check (could not run)"),
        "{stdout}"
    );
}

/// Cargo names a test binary on stderr and libtest reports its failures on stdout. If the order is
/// lost, the report names the wrong binary. See `design@gates@distill-over-full-logs`.
#[test]
fn a_log_keeps_the_order_in_which_the_two_streams_were_written() {
    let scratch = fake_project("order");
    let project = scratch.path();
    let (status, stdout, _) = gates_output_with(project, "", &[], &[("ALTERNATE", "500")]);
    assert!(status.success(), "{stdout}");
    let log = std::fs::read_to_string(project.join("target/gates/test.log")).expect("the log");
    let written: Vec<&str> = log.lines().filter(|l| l.starts_with("line ")).collect();
    let expected: Vec<String> = (0..500)
        .flat_map(|i| [format!("line {i} out"), format!("line {i} err")])
        .collect();
    assert!(written == expected, "{log}");
}

/// After `--fail-fast` the log of an earlier run would look like the result of a gate that this run
/// never reached.
#[test]
fn a_gate_that_did_not_run_has_no_log() {
    let scratch = fake_project("stale");
    let project = scratch.path();
    let (status, stdout, _) = gates_output(project, "");
    assert!(status.success(), "{stdout}");
    assert!(project.join("target/gates/test.log").is_file());
    let (_, stdout, _) = gates_output_with(project, "clippy", &["--fail-fast"], &[]);
    assert!(project.join("target/gates/clippy.log").is_file());
    assert!(!project.join("target/gates/test.log").exists());
    let end = stdout.lines().last().unwrap_or_default();
    assert!(end.starts_with("gates FAILED: clippy; not run: "), "{end}");
    assert!(end.ends_with("doc, test"), "{end}");
}

/// CI passes `--full`, so that the log of a job shows what a gate said before it hung.
#[test]
fn full_streams_a_gate_s_output_beside_the_extract() {
    let scratch = fake_project("full");
    let (_, stdout, _) = gates_output_with(scratch.path(), "doc", &["--full"], &[]);
    let streamed = stdout.find("induced failure").expect("the output");
    let verdict = stdout.find("doc        FAILED").expect("a verdict");
    assert!(streamed < verdict, "{stdout}");
    assert_eq!(stdout.matches("induced failure").count(), 2, "{stdout}");
}

/// Colours would sit inside the words by which the report recognises a line. The log keeps them.
#[test]
fn the_report_of_a_coloured_failure_is_plain() {
    let scratch = fake_project("coloured");
    let project = scratch.path();
    let envs = [("CARGO_TERM_COLOR", "always")];
    let (_, stdout, _) = gates_output_with(project, "doc", &[], &envs);
    assert!(stdout.contains("induced failure"), "{stdout}");
    let log = std::fs::read_to_string(project.join("target/gates/doc.log")).expect("the log");
    assert!(log.contains("\u{1b}[31minduced\u{1b}[0m failure"), "{log}");
}

/// The reader of a pipe can go away, as `head` does. A panic there would end the run before the
/// later gates and replace the exit code. With `--full` the output of a gate meets the same closed
/// pipe.
#[test]
fn a_reader_that_goes_away_changes_nothing_but_the_report() {
    let scratch = fake_project("closed");
    let project = scratch.path();
    for (fail_on, code) in [("", 0), ("fmt", 1)] {
        let mut run = xtask_in(project, fail_on)
            .arg("--full")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the built xtask binary runs");
        drop(run.stdout.take());
        let output = run.wait_with_output().expect("the run ends");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(code), "{stderr}");
        let log = std::fs::read_to_string(project.join("target/gates/test.log"));
        assert!(log.expect("the last log").contains("fake cargo: test"));
        std::fs::remove_dir_all(project.join("target")).expect("the logs removed");
    }
}

/// `xtask_in` exports the variable for every run. See `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap`.
#[test]
fn gate_children_never_inherit_a_caller_exported_bootstrap() {
    let scratch = fake_project("scrubbed");
    let project = scratch.path();
    let (status, stdout, stderr) = gates_output(project, "");
    assert!(
        status.success(),
        "{status:?}\nstdout:\n{stdout}\nstderr:\n{stderr}\nlogs:\n{}",
        gate_logs(project)
    );
    let log = std::fs::read_to_string(project.join("target/gates/test.log"))
        .expect("the test gate log was written");
    assert!(
        log.contains("bootstrap=[]"),
        "the export was scrubbed: {log}"
    );
}

/// The variables that name a repository or its index. If the Git library's list grows, add the name
/// here.
const NAMES_A_REPOSITORY: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_INDEX_FILE",
];

/// A hook sets some of these, and a project's test that makes a repository would write into the
/// caller's. What people set for Git on purpose stays, such as the key with which Cargo fetches a
/// private dependency.
#[test]
fn a_gate_loses_the_callers_repository_and_keeps_their_other_settings_for_git() {
    let scratch = fake_project("callers-repository");
    let project = scratch.path();
    let mut exported = NAMES_A_REPOSITORY.map(|name| (name, "/nowhere")).to_vec();
    exported.push(("GIT_SSH_COMMAND", "ssh -i key"));
    let (status, stdout, _) = gates_output_with(project, "", &[], &exported);
    assert!(status.success(), "{stdout}");
    let log = std::fs::read_to_string(project.join("target/gates/test.log")).expect("the log");
    assert!(!log.contains("/nowhere"), "{log}");
    assert!(log.contains("GIT_SSH_COMMAND=ssh -i key"), "{log}");
}

/// A gate that runs `check --staged` in a pre-commit hook does this with `GIT_INDEX_FILE`.
#[test]
fn a_command_can_set_for_itself_what_it_does_not_inherit() {
    let envs = NAMES_A_REPOSITORY.map(|name| (name, "its-own"));
    let spec = knowledge_architect_gates::process::Spec {
        program: env!("CARGO_BIN_EXE_fake-cargo"),
        args: &[],
        envs: &envs,
        cwd: Path::new("."),
    };
    let done = knowledge_architect_gates::process::run_captured(&spec, false).expect("it starts");
    let output = String::from_utf8_lossy(&done.output);
    for name in NAMES_A_REPOSITORY {
        assert!(output.contains(&format!("{name}=its-own")), "{output}");
    }
}

/// `rebased` starts Git itself. With `GIT_DIR` it could pass on the history of another repository.
#[test]
fn rebased_judges_the_project_whatever_repository_the_caller_names() {
    let scratch = fake_project("judged");
    let project = scratch.path();
    with_history(project, "side");
    let other = fake_project("named");
    with_history(other.path(), "base");
    let named = other.path().join(".git");
    let named = named.to_str().expect("a UTF-8 path");
    let (status, stdout, _) =
        gates_output_with(project, "", &["--merge-ready"], &[("GIT_DIR", named)]);
    assert!(!status.success(), "{stdout}");
    assert!(stdout.contains("rebased    FAILED"), "{stdout}");
    assert!(stdout.contains("clean      ok"), "{stdout}");
}

/// A flag the caller exported must not switch off the denial of the doc gate. See
/// `design@gates@doc-gate-denial`.
#[test]
fn a_gate_s_own_variable_replaces_a_caller_exported_one() {
    let scratch = fake_project("replaced");
    let project = scratch.path();
    let (status, stdout, _) = gates_output_with(
        project,
        "",
        &[],
        &[("CARGO_ENCODED_RUSTDOCFLAGS", "--cfg\u{1f}x")],
    );
    assert!(status.success(), "{stdout}");
    let log = |gate: &str| {
        std::fs::read_to_string(project.join(format!("target/gates/{gate}.log")))
            .unwrap_or_else(|_| panic!("the {gate} log was written"))
    };
    assert!(
        log("doc").contains("rustdocflags=[-D\u{1f}warnings]"),
        "{}",
        log("doc")
    );
    // The `test` gate sets no such variable, so it shows that the export arrived.
    assert!(
        log("test").contains("rustdocflags=[--cfg\u{1f}x]"),
        "{}",
        log("test")
    );
}

#[test]
fn locked_reaches_every_gate_that_resolves_dependencies() {
    let scratch = fake_project("locked");
    let project = scratch.path();
    let (status, stdout, _) = gates_output_with(project, "", &["--locked"], &[]);
    assert!(status.success(), "{stdout}");
    let log = |gate: &str| {
        std::fs::read_to_string(project.join(format!("target/gates/{gate}.log")))
            .unwrap_or_else(|_| panic!("the {gate} log was written"))
    };
    assert!(!log("fmt").contains("--locked"), "{}", log("fmt"));
    assert!(
        log("check").contains("--locked -- check"),
        "{}",
        log("check")
    );
    assert!(
        log("clippy").contains("--locked -- -D warnings"),
        "{}",
        log("clippy")
    );
    assert!(
        log("doc").contains("doc --workspace --no-deps --locked"),
        "{}",
        log("doc")
    );
    assert!(
        log("test").contains("test --workspace --no-fail-fast --locked"),
        "{}",
        log("test")
    );
    let (_, _, _) = gates_output_with(project, "", &[], &[]);
    assert!(!log("test").contains("--locked"), "{}", log("test"));
}

#[test]
fn merge_ready_fails_a_branch_main_has_moved_past() {
    let scratch = fake_project("unrebased");
    let project = scratch.path();
    with_history(project, "side");
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
    assert!(!status.success(), "{stdout}");
    assert!(stdout.contains("rebased    FAILED"), "{stdout}");
    assert!(
        stdout.contains("does not contain origin/main"),
        "the extract says why: {stdout}"
    );

    let scratch = fake_project("rebased");
    let project = scratch.path();
    with_history(project, "base");
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
    assert!(status.success(), "{stdout}");
    assert!(stdout.contains("rebased    ok"), "{stdout}");
    assert!(stdout.contains("clean      ok"), "{stdout}");
}

#[test]
fn without_merge_ready_no_merge_check_runs() {
    let scratch = fake_project("nomerge");
    let project = scratch.path();
    with_history(project, "side");
    std::fs::write(project.join("untracked.rs"), "").expect("an untracked file");
    let (status, stdout, _) = gates_output_with(project, "", &[], &[]);
    assert!(status.success(), "{stdout}");
    let end = stdout.lines().last().unwrap_or_default();
    assert!(
        end.ends_with("; without --merge-ready, rebased and clean did not run"),
        "{stdout}"
    );
    assert!(!project.join("target/gates/rebased.log").exists());
    assert!(!project.join("target/gates/clean.log").exists());
}

#[test]
fn merge_ready_fails_a_tree_that_holds_what_head_does_not() {
    for (case, prepare) in [
        ("untracked", "untracked.rs"),
        ("modified", "knowledge-architect.toml"),
        ("hidden", "knowledge-architect.toml"),
    ] {
        let scratch = fake_project(case);
        let project = scratch.path();
        with_history(project, "base");
        std::fs::write(project.join(prepare), "changed\n").expect("a change");
        if case == "hidden" {
            git(project, &["update-index", "--assume-unchanged", prepare]);
        }
        let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
        assert!(!status.success(), "{case}: {stdout}");
        assert!(stdout.contains("clean      FAILED"), "{case}: {stdout}");
        assert!(stdout.contains(&format!("  {prepare}")), "{case}: {stdout}");
        assert!(stdout.contains("test       ok"), "{case}: {stdout}");
    }
}

#[test]
fn full_prints_a_failing_clean_gate_s_output_and_its_extract() {
    let scratch = fake_project("full-clean");
    let project = scratch.path();
    with_history(project, "base");
    std::fs::write(project.join("untracked.rs"), "").expect("an untracked file");
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready", "--full"], &[]);
    assert!(!status.success(), "{stdout}");
    assert_eq!(stdout.matches("  untracked.rs\n").count(), 2, "{stdout}");
}

/// A source that Git ignores passes here and is missing from the commit. A build in a fresh clone then
/// fails. See `design@gates@merge-checks-behind-one-flag`.
#[test]
fn merge_ready_reports_an_ignored_source() {
    let scratch = fake_project("ignored");
    let project = scratch.path();
    with_history(project, "base");
    std::fs::create_dir(project.join("src")).expect("src/");
    std::fs::create_dir_all(project.join("tests/empty")).expect("an empty directory");
    std::fs::write(project.join("src/local.rs"), "").expect("a source");
    std::fs::write(project.join(".git/info/exclude"), "local.rs\n").expect("a rule");
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
    assert!(status.success(), "{stdout}");
    assert!(stdout.contains("Git ignores these files"), "{stdout}");
    assert!(stdout.contains("  src/"), "{stdout}");
    assert!(!stdout.contains("tests/"), "{stdout}");
    assert!(!stdout.contains("bin/"), "{stdout}");
}

#[test]
fn clean_names_the_rule_for_the_run_s_own_logs() {
    let scratch = fake_project("clean-target");
    let project = scratch.path();
    with_history(project, "base");
    std::fs::write(project.join(".gitignore"), "bin/\nstdout.txt\n").expect("the ignore file");
    git(project, &["commit", "-q", "-am", "target/ not ignored"]);
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
    assert!(!status.success(), "{stdout}");
    assert!(stdout.contains("  target/gates/"), "{stdout}");
    assert!(
        stdout.contains("add the rule `/target/` to the `.gitignore` at the project's root"),
        "{stdout}"
    );
    assert!(
        stdout.contains("`/target/` to `.git/info/exclude`"),
        "{stdout}"
    );
}

#[test]
fn merge_ready_passes_locked() {
    let scratch = fake_project("merge-locked");
    let project = scratch.path();
    with_history(project, "base");
    let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
    assert!(status.success(), "{stdout}");
    let test = std::fs::read_to_string(project.join("target/gates/test.log")).expect("the log");
    assert!(
        test.contains("test --workspace --no-fail-fast --locked"),
        "{test}"
    );
    let fmt = std::fs::read_to_string(project.join("target/gates/fmt.log")).expect("the log");
    assert!(!fmt.contains("--locked"), "{fmt}");
}

#[test]
fn annotations_appear_under_actions_alone() {
    let scratch = fake_project("annotations");
    let project = scratch.path();
    let (status, stdout, _) = gates_output_with(project, "doc", &[], &[("GITHUB_ACTIONS", "true")]);
    assert!(!status.success());
    assert!(stdout.contains("::group::fmt\n"), "{stdout}");
    // After the end of the group, so that GitHub does not fold it away.
    assert!(
        stdout.contains("::endgroup::\ndoc        FAILED"),
        "{stdout}"
    );
    assert_eq!(stdout.matches("::error ").count(), 1, "{stdout}");
    assert!(stdout.contains("::error title=doc::"), "{stdout}");

    let (_, stdout, _) = gates_output_with(project, "doc", &[], &[]);
    assert!(!stdout.contains("::group::"), "{stdout}");
    assert!(!stdout.contains("::error"), "{stdout}");
}

/// Every log of a run, for the message of a failure.
fn gate_logs(project: &Path) -> String {
    let mut logs: Vec<_> = std::fs::read_dir(project.join("target/gates"))
        .map(|dir| dir.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    logs.sort();
    logs.iter()
        .map(|path| {
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| format!("unreadable: {e}"));
            format!("== {}\n{text}", path.display())
        })
        .collect()
}

/// Runs the gates with stdout in a file, as agents usually do. Returns the exit status, stdout and
/// stderr.
fn gates_output(project: &Path, fail_on: &str) -> (std::process::ExitStatus, String, String) {
    gates_output_with(project, fail_on, &[], &[])
}

fn gates_output_with(
    project: &Path,
    fail_on: &str,
    flags: &[&str],
    envs: &[(&str, &str)],
) -> (std::process::ExitStatus, String, String) {
    let stdout_path = project.join("stdout.txt");
    let file = std::fs::File::create(&stdout_path).expect("the stdout file can be created");
    let output = xtask_in(project, fail_on)
        .args(flags)
        .envs(envs.iter().copied())
        .stdout(file)
        .stderr(Stdio::piped())
        .output()
        .expect("the built xtask binary runs");
    let stdout = std::fs::read_to_string(&stdout_path).expect("stdout was written");
    (
        output.status,
        stdout,
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}
