//! End-to-end runs of the built `xtask` binary against a fake project whose `cargo` is the program
//! fake-cargo. It is what keeps these tests off the real gates: no test here may
//! invoke the real `cargo x gates`, per `path@xtask@CLAUDE.md`, or the suite would run itself.

// This target links no library of its package, so it reads the variable itself, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use std::path::Path;
use std::process::{Command, Stdio};

/// A directory holding the checker's manifest (so the tool accepts it as a project root) and,
/// in its `bin`, the program fake-cargo under the name `cargo`, which `path@xtask@src/bin/fake_cargo.rs`
/// says what it does.
fn fake_project(name: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-gates-bin-{name}-"))
        .expect("a scratch directory");
    let dir = scratch.path();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).expect("the fake project can be created");
    std::fs::write(dir.join("knowledge-architect.toml"), "")
        .expect("the root marker can be written");
    let cargo = bin.join(format!("cargo{}", std::env::consts::EXE_SUFFIX));
    // A link where a test may make one: a program this process wrote cannot run while another thread's
    // child still holds it open for writing, per
    // `issue@xtask@gates-binary-tests-fail-when-a-fake-program-they-wrote-is-busy`. Windows has no such
    // refusal.
    #[cfg(unix)]
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_fake-cargo"), cargo).expect("the fake cargo");
    #[cfg(not(unix))]
    std::fs::copy(env!("CARGO_BIN_EXE_fake-cargo"), cargo).expect("the fake cargo");
    scratch
}

fn xtask_in(project: &Path, fail_on: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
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
        // Hostile on purpose: every test asserts the tool scrubs it from its children.
        .env("RUSTC_BOOTSTRAP", "1")
        // CI runs this suite under Actions, and the variable turns the pipe refusal off and
        // the annotations on; a test that wants either sets it back explicitly.
        .env_remove("GITHUB_ACTIONS")
        // Set only by `--ci`, which a test asserts reaches every gate.
        .env_remove("KNOWLEDGE_ARCHITECT_CI")
        // A suite run from a commit hook inherits them, and the run would read another repository.
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .stdin(Stdio::null());
    command
}

/// Make the fake project a git repository with a base commit and one branch commit on it at
/// HEAD, and a remote-tracking origin/main at `origin_at`: `"base"` for the base, which HEAD
/// contains and which does not contain HEAD, anything else for a commit on a side line from the
/// base, which HEAD does not contain. The base commits the manifest and an ignore file that covers
/// what a run writes and the fake cargo, so the tree is clean after it.
fn with_history(project: &Path, origin_at: &str) {
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .current_dir(project)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q"]);
    // The repository's own configuration sets each setting of the machine's that would reach the
    // run, per `issue@check@the-tests-read-the-machine-s-git-configuration`: `core.ignoreStat`
    // among them, under which each entry git writes into the index reads as hidden to the clean gate.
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
        // A commit on a side line from the base: main moved, and the branch was not rebased.
        let tree = git(&["rev-parse", "HEAD^{tree}"]);
        git(&["commit-tree", &tree, "-p", &base, "-m", "main moved"])
    };
    git(&["update-ref", "refs/remotes/origin/main", &target]);
}

// The claim, per `design@gates@a-refusal-exits-two`: outside a project the gates never start,
// and the run exits 2, not the 1 of a failed gate. Mutation check: `ExitCode::from(2)` in xtask's
// `abort` made `ExitCode::FAILURE` fails it.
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

// The claim behind `design@gates@gates-refuse-a-pipe`: a pipe on stdout is
// refused before any gate runs, because the pipe's reader would replace the exit code the run
// exists to deliver. A harness capturing through a pipe is exactly that shape, so this is the
// one test that captures through one. Mutation check: dropping the refusal makes every fake
// gate run and pass, and both assertions name it.
// Left out on Windows, per `design@knowledge-architect@platform-skips`:
// `issue@gates@no-pipe-is-refused-outside-unix`.
#[test]
#[cfg_attr(
    windows,
    ignore = "no pipe is refused on Windows, where the refusal protects development alone"
)]
fn a_piped_stdout_is_refused_before_any_gate_runs() {
    let scratch = fake_project("pipe");
    let project = scratch.path();
    let output = xtask_in(project, "")
        .stdout(Stdio::piped())
        .output()
        .expect("the built xtask binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.code() == Some(2) && stderr.contains("does not write its report into a pipe"),
        "the pipe must be refused as a run that could not start, exit 2, with the reason: \
         {status:?} {stderr}",
        status = output.status
    );
    assert!(
        !project.join("target/gates/fmt.log").is_file(),
        "no gate may run before the refusal"
    );
}

// The claim: a failing gate fails the run while the gates after it still run and log —
// the run-all default, end to end. Mutation check: inverting the verdict or skipping
// later gates is caught by the exit assertion and the test.log presence.
#[test]
fn a_failing_gate_fails_the_run_and_the_rest_still_log() {
    let scratch = fake_project("redgate");
    let project = scratch.path();
    let (status, stdout, _) = gates_output(project, "clippy");
    assert!(!status.success());
    assert!(stdout.contains("clippy     FAILED"));
    assert!(stdout.contains("induced failure"), "the extract is shown");
    assert!(project.join("target/gates/test.log").is_file());
}

// The claim: a gate's child never inherits a caller-exported RUSTC_BOOTSTRAP either — a
// local `cargo x gates` under that export would otherwise pass nightly-gated code that CI
// rejects, the false-green class the verdict run exists to exclude. Mutation check:
// dropping the `env_remove` in the gates library's spawn helper is caught by the bootstrap=[] assertion, since
// `xtask_in` exports the hostile value.
#[test]
fn gate_children_never_inherit_a_caller_exported_bootstrap() {
    let scratch = fake_project("scrubbed");
    let project = scratch.path();
    let (status, stdout, stderr) = gates_output(project, "");
    // The run failed once in a full gates run and never on demand, per
    // `issue@xtask@gates-binary-tests-fail-when-a-fake-program-they-wrote-is-busy`: a failure prints
    // what the run said and every gate log it left, so the next one can be read.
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

// The claim, per the doc comment of `Check::Command`'s `envs`: a gate's own variable replaces one of the same
// name the caller exported, so an exported `CARGO_ENCODED_RUSTDOCFLAGS` cannot drop the doc gate's
// deny, per `design@gates@doc-gate-denial`; a gate that sets no such variable inherits the export.
// Mutation check: in `run_captured` of `path@gates@src/process.rs`,
// `.envs(spec.envs.iter().copied())` filtered to the keys the caller did not export fails the
// assertion on the doc gate's log.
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
    // The export reached the run: the test gate, which sets no such variable, inherits it.
    assert!(
        log("test").contains("rustdocflags=[--cfg\u{1f}x]"),
        "{}",
        log("test")
    );
}

// The claim: `--locked` reaches every gate that resolves dependencies, before any `--`, and
// no other. The fake cargo prints its arguments into each gate's log. Mutation check:
// appending the flag after `--` puts it in the child's own arguments and fails the
// check and clippy assertions; dropping it from one gate fails that gate's assertion.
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
        log("commits").contains("--locked -- commits"),
        "{}",
        log("commits")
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
    // `--locked` sets no other flag's variable.
    assert!(log("test").contains("ci=[]"), "{}", log("test"));
    // Without the flag, no gate receives it.
    let (_, _, _) = gates_output_with(project, "", &[], &[]);
    assert!(!log("test").contains("--locked"), "{}", log("test"));
}

// The claim: `run` prints a verdict padded to cover the announce line it replaces on a terminal, so one
// of a short name ends with spaces. Mutation check: the line printed from `verdict_line` itself in
// `run` of `path@gates@src/gates.rs`.
#[test]
fn a_verdict_is_padded_over_its_announce_line() {
    let scratch = fake_project("padded");
    let (status, stdout, _) = gates_output_with(scratch.path(), "", &[], &[]);
    assert!(status.success(), "{stdout}");
    let verdict = |name: &str| {
        stdout
            .lines()
            .find(|l| l.split_whitespace().eq([name, "ok"]))
            .unwrap_or_else(|| panic!("no verdict of {name} in {stdout}"))
            .len()
    };
    assert!(verdict("doc") > "doc        ok".len(), "{stdout:?}");
}

// The claim: `--ci` sets `KNOWLEDGE_ARCHITECT_CI` in every gate's environment, the test gate's
// among them, which the parse test of the saved workflows reads, and without the flag no gate has
// it. Mutation check: in `run` of `path@gates@src/gates.rs`, `if args.ci {` made `if false {`
// fails the assertion on `ci=[1]` in the loop over the gates.
#[test]
fn ci_reaches_every_gate() {
    let scratch = fake_project("ci");
    let project = scratch.path();
    let log = |gate: &str| {
        std::fs::read_to_string(project.join(format!("target/gates/{gate}.log")))
            .unwrap_or_else(|_| panic!("the {gate} log was written"))
    };
    let (status, stdout, _) = gates_output_with(project, "", &["--ci"], &[]);
    assert!(status.success(), "{stdout}");
    for gate in ["fmt", "check", "commits", "clippy", "doc", "test"] {
        assert!(log(gate).contains("ci=[1]"), "{}", log(gate));
    }
    let (status, stdout, _) = gates_output_with(project, "", &[], &[]);
    assert!(status.success(), "{stdout}");
    for gate in ["fmt", "check", "commits", "clippy", "doc", "test"] {
        assert!(log(gate).contains("ci=[]"), "{}", log(gate));
    }
}

// The claim: under `--merge-ready`, a HEAD that does not contain origin/main fails the
// `rebased` gate, and one that does passes it, and a fresh history with nothing uncommitted passes
// `clean`. Mutation check: inverting the ancestry arguments
// passes the unrebased case and fails the rebased one.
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

// The claim: without `--merge-ready` neither merge check runs, on a branch that fails both.
// Mutation check: `|| true` added to the filter of `selected` in `path@gates@src/gates.rs`;
// caught.
#[test]
fn without_merge_ready_no_merge_check_runs() {
    let scratch = fake_project("nomerge");
    let project = scratch.path();
    with_history(project, "side");
    std::fs::write(project.join("untracked.rs"), "").expect("an untracked file");
    let (status, stdout, _) = gates_output_with(project, "", &[], &[]);
    assert!(status.success(), "{stdout}");
    assert!(!stdout.contains("rebased"), "{stdout}");
    assert!(!stdout.contains("clean"), "{stdout}");
    assert!(!project.join("target/gates/rebased.log").exists());
    assert!(!project.join("target/gates/clean.log").exists());
}

// The claim: under `--merge-ready`, an untracked file no ignore rule covers, a modified tracked
// file, and an edit hidden by an assume-unchanged mark each fail the `clean` gate, whose extract
// names the path; the gates after it still run. Mutation check: in `clean_tree` of
// `path@gates@src/clean.rs`, the hidden entries replaced by an empty list passes the hidden case.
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
            let out = Command::new("git")
                .args(["update-index", "--assume-unchanged", prepare])
                .env_remove("GIT_DIR")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_WORK_TREE")
                .current_dir(project)
                .output()
                .expect("git runs");
            assert!(out.status.success());
        }
        let (status, stdout, _) = gates_output_with(project, "", &["--merge-ready"], &[]);
        assert!(!status.success(), "{case}: {stdout}");
        assert!(stdout.contains("clean      FAILED"), "{case}: {stdout}");
        assert!(stdout.contains(&format!("  {prepare}")), "{case}: {stdout}");
        assert!(stdout.contains("test       ok"), "{case}: {stdout}");
    }
}

// The claim: under `--full`, a failing `clean`, which streams nothing, prints its output once it
// completes, and its extract, so each path shows twice. Mutation check: in `run` of
// `path@gates@src/gates.rs`, the echo of the clean gate's output under `--full` guarded by
// `args.full && false`; caught.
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

// The claim: where no ignore rule covers the project's `target/`, `clean` fails on the run's own
// logs and names the rule to add, spelled for the project's `.gitignore` and for the exclude file.
// Mutation check: in `clean_tree` of `path@gates@src/clean.rs`, `prefix.into_bytes()` made
// `prefix.len().to_string().into_bytes()`; caught.
#[test]
fn clean_names_the_rule_for_the_run_s_own_logs() {
    let scratch = fake_project("clean-target");
    let project = scratch.path();
    with_history(project, "base");
    std::fs::write(project.join(".gitignore"), "bin/\nstdout.txt\n").expect("the ignore file");
    let commit = Command::new("git")
        .args(["commit", "-q", "-am", "target/ not ignored"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(project)
        .output()
        .expect("git runs");
    assert!(commit.status.success());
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

// The claim: `--merge-ready` passes `--locked` to every gate that resolves dependencies, as
// `--locked` does. Mutation check: in `locked` of `path@gates@src/gates.rs`,
// `args.locked || args.merge_ready` made `args.locked || (args.merge_ready && false)`; caught.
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

// The claim: the variable must say `true`; any other value leaves the refusal in place.
// Mutation check: reading the variable's presence alone is caught here.
// Left out on Windows, per `design@knowledge-architect@platform-skips`:
// `issue@gates@no-pipe-is-refused-outside-unix`.
#[test]
#[cfg_attr(
    windows,
    ignore = "no pipe is refused on Windows, where the refusal protects development alone"
)]
fn a_piped_stdout_is_refused_when_the_actions_variable_is_not_true() {
    let scratch = fake_project("actions-false");
    let project = scratch.path();
    let output = xtask_in(project, "")
        .env("GITHUB_ACTIONS", "false")
        .stdout(Stdio::piped())
        .output()
        .expect("the built xtask binary runs");
    assert!(!output.status.success());
    assert!(!project.join("target/gates/fmt.log").is_file());
}

// The claim: under Actions, a pipe on stdout is accepted, because the reader there is the
// runner, which takes the verdict from the exit code. Mutation check: dropping the
// `under_actions` condition from the refusal is caught by the success assertion.
#[test]
fn a_piped_stdout_is_accepted_under_actions() {
    let scratch = fake_project("actions-pipe");
    let project = scratch.path();
    let output = xtask_in(project, "")
        .env("GITHUB_ACTIONS", "true")
        .stdout(Stdio::piped())
        .output()
        .expect("the built xtask binary runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(project.join("target/gates/test.log").is_file());
}

// The claim: under Actions each gate is wrapped in a group and a failed gate prints one error
// annotation naming it; outside Actions neither appears. Mutation check: printing the
// annotations unconditionally is caught by the second half.
#[test]
fn annotations_appear_under_actions_alone() {
    let scratch = fake_project("annotations");
    let project = scratch.path();
    let (status, stdout, _) = gates_output_with(project, "doc", &[], &[("GITHUB_ACTIONS", "true")]);
    assert!(!status.success());
    assert!(stdout.contains("::group::fmt\n"), "{stdout}");
    // The verdict line follows the group's end, so it stays visible with the group folded.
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

/// Every gate log a run left in the fake project, each under its file name, for a failure's message.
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

/// One `gates` run with stdout redirected to a file, as a caller who wants the text does it:
/// the subcommand refuses a pipe on stdout, so a harness reads it back from a regular file.
/// Returns the exit status, stdout's text and stderr's text.
fn gates_output(project: &Path, fail_on: &str) -> (std::process::ExitStatus, String, String) {
    gates_output_with(project, fail_on, &[], &[])
}

/// The same, with extra `gates` flags and extra environment variables.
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
