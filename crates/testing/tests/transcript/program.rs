//! The tests that start `klarch transcript`: the project it finds, the variables it reads, its output
//! and its exit codes, per `design@testing@nested-cargo-builds-the-binary`. What an answer holds is
//! tested without the program, through `transcript_in`.
use super::*;
use std::process::Command;
use support::{klarch, run_with_env};

/// The program prints to the caller what `transcript_in` gives, and exits with its code. The other
/// tests rely on that.
#[test]
fn the_program_prints_the_answer_and_exits_with_its_code() {
    let (sandbox, config) = transcript_case("labels", "program");
    for (args, expected) in [
        (&["list"][..], 0),
        (&["list", "--json"], 0),
        (&["show", "eeeeeeee", "--tools", "--subagents"], 0),
        (&["show", "eeeeeeee", "--full"], 0),
        (&["show", "eeeeeeee", "--json"], 0),
        (&["search", "words", "--tools"], 0),
        (&["search", "words", "--json"], 0),
        (&["search", "nothing matches this"], 1),
        (&["show", "zzzzzzzz"], 1),
        (&["show", "eeeeeeee", "--from", "nowhere"], 1),
        (&["show", "eeeeeeee/f00dcafe0001", "--subagents"], 2),
        (&["search", "("], 2),
    ] {
        let answer = transcript_in(&sandbox.dir, &stores(&config), args);
        assert_eq!(answer.2, expected, "{args:?}");
        let args = [&["transcript"], args].concat();
        let printed = run_with_env(&sandbox.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]);
        assert_eq!(printed, answer, "{args:?}");
    }
}

/// `--branch` finds a session that moved by `cd` into the feature worktree of the branch, although
/// its lines name `main` or `HEAD` as the branch. The worktree may be gone. One whose name only
/// begins alike does not count. While `GIT_INDEX_FILE` is set, our Git library refuses to look for
/// worktrees. The command then fails and prints no partial answer. See
/// `design@transcript@branch-sessions-by-git-branch-or-worktree`.
#[test]
fn transcript_branch_keeps_a_session_that_moved_into_the_branch_s_feature_worktree() {
    let (sandbox, config) = transcript_case("worktree", "worktree-branch");
    let run = |args: &[&str]| {
        let mut all = vec!["transcript"];
        all.extend_from_slice(args);
        run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
    };

    let (stdout, stderr, code) = run(&["list", "--branch", "feat/x"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 1, "{stdout}");
    assert!(rows[0].starts_with("aaaaaaaa "), "{stdout}");

    let (stdout, stderr, code) = run(&["search", "--branch", "feat/x", "the work of"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("the work of feat/x"), "{stdout}");
    assert!(!stdout.contains("the work of feat/xy"), "{stdout}");

    // The harness can write HEAD as the branch even though no feature can be named HEAD.
    let (stdout, stderr, code) = run(&["list", "--branch", "HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(stdout.lines().filter(|l| !l.starts_with('#')).count(), 2);

    let index = sandbox.path(".git/index");
    for args in [
        &["transcript", "list", "--branch", "feat/x"][..],
        &["transcript", "search", "--branch", "feat/x", "the work of"][..],
    ] {
        let (stdout, stderr, code) = run_with_env(
            &sandbox.dir,
            args,
            &[("CLAUDE_CONFIG_DIR", &config), ("GIT_INDEX_FILE", &index)],
        );
        assert_eq!(code, 2, "{stdout}{stderr}");
        assert!(stderr.contains("GIT_INDEX_FILE"), "{stderr}");
        assert!(stdout.is_empty(), "{stdout}");
    }
}

/// The command needs no manifest, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
/// In a plain repository a linked worktree finds the sessions of the main checkout. A repository inside
/// a project is a project of its own. Outside Git, the current directory is one. The header names the
/// directory, since an empty answer from the wrong place looks like an answer.
#[test]
fn transcript_without_a_manifest_reads_the_repository_or_the_directory() {
    let (sandbox, config) = transcript_case("places", "no-manifest");
    let list = |dir: &Path, more: &[&str]| {
        let args = [&["transcript", "list"], more].concat();
        run_with_env(dir, &args, &[("CLAUDE_CONFIG_DIR", &config)])
    };

    let trial = sandbox.path("trial");
    std::fs::create_dir(&trial).expect("a directory");
    sandbox.git(&["init", "-q", "trial"]);
    let (stdout, stderr, code) = list(&trial, &[]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!stdout.contains("88888888 "), "{stdout}");
    assert!(
        stdout.starts_with("# project: ") && stdout.contains("trial (a Git repository"),
        "{stdout}"
    );
    let (stdout, _, _) = list(&trial, &["--all-projects"]);
    assert!(stdout.contains("88888888 "), "{stdout}");
    assert!(!stdout.contains("# project"), "{stdout}");
    std::fs::remove_dir_all(&trial).expect("the trial goes");

    let manifest = sandbox.path("knowledge-architect.toml");
    let declared = std::fs::read(&manifest).expect("the manifest");
    std::fs::remove_file(&manifest).expect("the manifest goes");
    sandbox.git(&["add", "-A"]);
    sandbox.git(&["commit", "-q", "-m", "no project of ours"]);
    let worktree = sandbox.outside("linked");
    let linked = worktree.to_str().expect("a UTF-8 path");
    sandbox.git(&["worktree", "add", "-q", "--detach", linked]);
    for dir in [&sandbox.dir, &worktree] {
        let (stdout, stderr, code) = list(dir, &[]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        assert!(stdout.contains("88888888 "), "{stdout}");
        assert!(!stdout.contains("99999999 "), "{stdout}");
    }
    let (stdout, _, _) = list(&sandbox.dir, &["--json"]);
    let first: serde_json::Value =
        serde_json::from_str(stdout.lines().next().expect("a header")).expect("an object");
    assert_eq!(first["found_by"], "git", "{stdout}");

    std::fs::remove_dir_all(sandbox.path(".git")).expect("the repository goes");
    // The session names its branch, although no worktree can be looked up here.
    let (stdout, stderr, code) = list(&sandbox.dir, &["--branch", "main"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("in no Git work tree"), "{stdout}");
    assert!(stdout.contains("88888888 "), "{stdout}");
    assert!(!stdout.contains("99999999 "), "{stdout}");
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "show", "zzzzzzzz", "--redact"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.starts_with("# project: <project> ("), "{stdout}");
    let (stdout, _, _) = run_with_env(
        &sandbox.dir,
        &["transcript", "search", "zzzzzzzz"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert!(stdout.starts_with("# project: "), "{stdout}");

    // With a manifest and no Git, a subdirectory still belongs to the project around it.
    std::fs::write(&manifest, declared).expect("the manifest returns");
    let below = sandbox.path("below");
    std::fs::create_dir(&below).expect("a directory");
    let (stdout, stderr, code) = list(&below, &[]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("88888888 "), "{stdout}");
    assert!(!stdout.contains("# project"), "{stdout}");
}

/// A subdirectory gives the sessions of the whole project.
#[test]
fn transcript_from_a_subdirectory_reads_the_sessions_of_the_project() {
    let sandbox = Sandbox::new("transcript-subdirectory", "core");
    let sub = sandbox.path("sub");
    std::fs::create_dir(&sub).expect("a subdirectory");
    let config = sandbox.outside("config");
    copy_rendered(
        &transcript_dir().join("tests/transcripts/places"),
        &config,
        &harness_root(&sandbox),
    );
    let (stdout, stderr, code) = run_with_env(
        &sub,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("88888888 "),
        "the project's session:\n{stdout}"
    );
}

/// An empty `CLAUDE_CONFIG_DIR`, `CODEX_HOME` or `HOME` counts as unset. The sessions are then found
/// in the home directory. If the first and the last are empty, the refusal names both.
#[test]
fn transcript_an_empty_config_dir_or_home_reads_as_unset() {
    let id = "b8b8b8b8-0000-0000-0000-000000000043";
    let (sandbox, home) = transcript_config(
        "home",
        &[(
            &format!(".claude/projects/-p/{id}.jsonl"),
            &transcript_line("h1", id, "a session under HOME"),
        )],
    );
    let codex = home.join(".codex/sessions");
    std::fs::create_dir_all(&codex).expect("a directory");
    let session = r#"{"type":"session_meta","payload":{"id":"c0dec0de-1","source":"cli","cwd":"{{root}}"}}
{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"u","content":[{"type":"text","text":"a session of Codex"}]}}}
"#;
    std::fs::write(
        codex.join("rollout-home.jsonl"),
        session.replace("{{root}}", &harness_root(&sandbox)),
    )
    .expect("a session of Codex");
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[
            ("CLAUDE_CONFIG_DIR", Path::new("")),
            ("CODEX_HOME", Path::new("")),
            ("HOME", &home),
            // Where the standard library looks on Windows.
            ("USERPROFILE", &home),
        ],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("b8b8b8b8 "), "{stdout}");
    assert!(stdout.contains("a session of Codex"), "{stdout}");
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[
            ("CLAUDE_CONFIG_DIR", Path::new("")),
            ("HOME", Path::new("")),
        ],
    );
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.contains("neither CLAUDE_CONFIG_DIR nor HOME is set"),
        "{stderr}"
    );
}

/// `transcript` has a copy of its own of the function that writes to stdout. With nobody reading,
/// it ends with exit 2 and says nothing, per `design@knowledge-architect@output-nobody-reads`.
#[test]
fn a_closed_stdout_ends_transcript_with_exit_2() {
    let (project, config) = transcript_case("kinds", "closed-stdout");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["transcript", "list", "--all-projects"])
        .current_dir(&project.dir)
        .env("CLAUDE_CONFIG_DIR", &config)
        // Without it the run reads the sessions of Codex on this machine.
        .env("CODEX_HOME", project.dir.join("absent-codex-store"))
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}
