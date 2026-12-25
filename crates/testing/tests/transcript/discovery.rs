//! Which sessions `transcript` finds, how it names them, and what an answer says about those it
//! left out.
use super::*;

/// Inside a file a session begins where the `sessionId` changes, and at a line without a parent
/// that is no compaction. A compaction and a resumed process stay in their session. See
/// `design@transcript@transcript-session-split`.
#[test]
fn transcript_sessions_are_cut_at_a_new_id_and_a_root_that_is_no_compaction() {
    let (stdout, stderr, code) = transcript("split", "split-list", &["list"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 3, "{stdout}");
    assert!(
        rows[2].starts_with("aaaaaaaa ") && rows[2].contains("compactions 1"),
        "{stdout}"
    );
    assert!(rows[1].starts_with("bbbbbbbb "), "{stdout}");
    assert!(
        rows[0].starts_with("bbbbbbbb#2 ") && rows[0].contains("feature"),
        "{stdout}"
    );

    let (stdout, _, code) = transcript("split", "split-show", &["show", "aaaaaaaa"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("first question"), "{stdout}");
    assert!(stdout.contains("injected compact-boundary"), "{stdout}");
    assert!(stdout.contains("injected compact-summary"), "{stdout}");
    assert!(stdout.contains("after the resume"), "{stdout}");
    assert!(!stdout.contains("another id"), "{stdout}");

    let (stdout, _, code) = transcript("split", "split-branch", &["list", "--branch", "feature"]);
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 1, "{stdout}");
    assert!(rows[0].starts_with("bbbbbbbb#2 "), "{stdout}");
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

/// A session after `/clear` is listed apart and found by its own first message. The `/clear` is
/// shown as the owner's command.
#[test]
fn transcript_a_cleared_session_is_listed_apart_and_found_by_its_first_owner_message() {
    let (stdout, _, code) = transcript("cleared", "cleared-list", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(
        stdout.lines().filter(|l| !l.starts_with('#')).count(),
        2,
        "{stdout}"
    );

    let (stdout, _, code) = transcript(
        "cleared",
        "cleared-containing",
        &["list", "--containing", "where is my transcript, after"],
    );
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 1, "{stdout}");
    assert!(rows[0].starts_with("dddddddd "), "{stdout}");

    let (stdout, _, code) = transcript("cleared", "cleared-show", &["show", "dddddddd"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("owner-command"), "{stdout}");
    assert!(stdout.contains("\n/clear\n"), "{stdout}");
    assert!(!stdout.contains("<command-name>"), "{stdout}");
    assert!(stdout.contains("injected meta"), "{stdout}");
}

/// A project's sessions are those whose first line ran in it, a worktree below its root included. A
/// log without any field that tells the author is listed too, and its lines are reported as
/// unlabelled.
#[test]
fn transcript_a_project_s_sessions_are_found_by_their_cwd() {
    let (stdout, _, code) = transcript("places", "places-list", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("ffffffff "),
        "a worktree under the root:\n{stdout}"
    );
    assert!(stdout.contains("88888888 "), "{stdout}");
    assert!(!stdout.contains("99999999 "), "another project:\n{stdout}");

    let (stdout, _, _) = transcript("places", "places-all", &["list", "--all-projects"]);
    assert!(stdout.contains("99999999 "), "{stdout}");

    let (stdout, _, code) = transcript("places", "places-show", &["show", "88888888"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("unlabelled 2026-01-04 12:00]\nan owner's words"),
        "{stdout}"
    );
    assert!(
        stdout.contains("unlabelled 2026-01-04 12:00]\n<task-notification>"),
        "{stdout}"
    );
    assert!(stdout.contains("# unlabelled lines: 2"), "{stdout}");
    assert!(!stdout.contains("no line carries a field"), "{stdout}");
}

/// Two files with one `sessionId` give two handles. `list` puts the session last in use first, and
/// `--since` keeps one that ended on that day. An agent goes to the session whose call started it,
/// or else to the last.
#[test]
fn transcript_handles_order_and_placement_hold_across_files() {
    let (stdout, _, code) = transcript("twofiles", "two-list", &["list", "--agent-runs"]);
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    let handles: Vec<&str> = rows.iter().map(|r| r.split(' ').next().unwrap()).collect();
    assert_eq!(
        handles,
        [
            "c3000000",
            "b2000000",
            "a1000000#2",
            "a1000000",
            "b2000000#2"
        ],
        "{stdout}"
    );
    assert!(
        rows[4].ends_with(
            "b in its own file, with a first message long enough to be cut at eighty characte…"
        ),
        "{stdout}"
    );
    // Agent x by its call, and agent z by the call agent x made.
    assert!(rows[3].contains("subagents 2"), "{stdout}");
    assert!(rows[2].contains("subagents 1"), "{stdout}");
    assert!(rows[1].contains("zeta, alpha"), "{stdout}");
    assert!(rows[1].contains("owner 1"), "{stdout}");

    let (stdout, _, code) = transcript("twofiles", "two-show2", &["show", "b2000000#2"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("b in its own file"), "{stdout}");

    let (stdout, _, _) = transcript("twofiles", "two-sub", &["show", "a1000000", "--subagents"]);
    assert!(stdout.contains("brief of agent x"), "{stdout}");
    assert!(!stdout.contains("brief of agent y"), "{stdout}");
    let (stdout, _, _) = transcript(
        "twofiles",
        "two-sub2",
        &["show", "a1000000#2", "--subagents"],
    );
    assert!(stdout.contains("brief of agent y"), "{stdout}");

    let (stdout, _, code) = transcript(
        "twofiles",
        "two-since",
        &["list", "--agent-runs", "--since", "2026-03-04"],
    );
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 2, "{stdout}");
    assert!(rows[1].starts_with("b2000000 "), "{stdout}");

    // `--containing` reads what the owner typed, not the agent's lines.
    let code = transcript(
        "twofiles",
        "two-cont",
        &["list", "--containing", "an agent line only"],
    )
    .2;
    assert_eq!(code, 1);
    // A session with no kept line prints nothing, a negative answer.
    assert_eq!(
        transcript("twofiles", "two-empty", &["show", "c3000000"]).2,
        1
    );
}

/// A reviewer works in a linked worktree and has to find the sessions of the main checkout.
#[test]
fn transcript_a_linked_worktree_reads_the_sessions_of_its_main_checkout() {
    let sandbox = Sandbox::new("transcript-worktree", "core");
    sandbox.git(&["commit", "-q", "-m", "the mock"]);
    let worktree = sandbox.path("linked");
    sandbox.git(&["worktree", "add", "-q", "--detach", "linked"]);
    let config = sandbox.outside("config");
    copy_rendered(
        &transcript_dir().join("tests/transcripts/places"),
        &config,
        &harness_root(&sandbox),
    );
    let (stdout, stderr, code) = run_with_env(
        &worktree,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("88888888 "),
        "a session of the main checkout:\n{stdout}"
    );
    assert!(!stdout.contains("99999999 "), "another project:\n{stdout}");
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

/// A file whose first chain line has no `cwd` could belong to any project. A run over one project
/// leaves it out and names it, and a run over all of them reads it.
#[test]
fn transcript_a_file_with_no_cwd_is_reported_where_it_is_left_out() {
    let (stdout, _, code) = transcript("gaps", "gaps-nocwd", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains(&format!(
            "# unrecognised first chain line \"no cwd\": 1, first at {}:2\n",
            in_transcripts("-proj/7b7b7b7b-0000-0000-0000-000000000022.jsonl")
        )),
        "{stdout}"
    );
    assert!(stdout.contains("is a gap of this command"), "{stdout}");
    assert!(!stdout.contains("7b7b7b7b "), "{stdout}");
    let (stdout, _, _) = transcript("gaps", "gaps-nocwd-all", &["list", "--all-projects"]);
    assert!(stdout.contains("7b7b7b7b "), "{stdout}");
    assert!(!stdout.contains("no cwd"), "{stdout}");
}

/// Two `sessionId`s sharing their first 8 characters give two handles, each of which `show`
/// resolves; a session it cannot name is refused after the header.
#[test]
fn transcript_two_session_ids_sharing_a_prefix_give_two_handles() {
    let (stdout, _, code) = transcript("gaps", "gaps-twohandles", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("\n9a9a9a9a  "), "{stdout}");
    assert!(stdout.contains("\n9a9a9a9a#2  "), "{stdout}");
    let (stdout, _, code) = transcript("gaps", "gaps-secondhandle", &["show", "9a9a9a9a#2"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("a second id with the same first characters"),
        "{stdout}"
    );
    let (stdout, _, code) = transcript("gaps", "gaps-unknown", &["show", "zzzzzzzz"]);
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.starts_with("# files read: 2;"), "{stdout}");
    assert!(
        stdout.contains("no session is named \"zzzzzzzz\""),
        "{stdout}"
    );
}

/// A session can record the project's root through a symbolic link, so both paths are made
/// canonical before they are compared.
#[test]
fn transcript_a_cwd_through_a_symlink_is_the_project_s() {
    let sandbox = project("core");
    let root = sandbox.dir.canonicalize().expect("the copy exists");
    let config = sandbox.outside("config");
    let projects = config.join("projects/-linked");
    std::fs::create_dir_all(&projects).expect("a transcript directory");
    let link = config.join("link");
    link_dir(&root, &link);
    let line = format!(
        r#"{{"type":"user","uuid":"l1","parentUuid":null,"sessionId":"5e5e5e5e-0000-0000-0000-000000000030","timestamp":"2026-02-01T10:00:00.000Z","cwd":"{}","version":"2.1.316","message":{{"role":"user","content":"through the link"}},"origin":{{"kind":"human"}}}}"#,
        json_path(&link)
    );
    std::fs::write(
        projects.join("5e5e5e5e-0000-0000-0000-000000000030.jsonl"),
        line + "\n",
    )
    .expect("a transcript");
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("5e5e5e5e "), "{stdout}");
}

/// The walk reads a `.jsonl` file of a project's directory and passes over what is none: a file
/// beside the project directories, a file of another extension, a directory named like a
/// transcript, and a file under `subagents/` whose name does not open with `agent-`.
#[test]
fn transcript_the_walk_passes_over_what_is_no_transcript() {
    let id = "a7a7a7a7-0000-0000-0000-000000000041";
    let session = transcript_line("w1", id, "the walked session");
    let (sandbox, config) = transcript_config(
        "walk",
        &[
            (&format!("projects/-p/{id}.jsonl"), &session),
            (
                &format!("projects/-p/{id}/subagents/journal.jsonl"),
                &transcript_line("w2", id, "no agent's file"),
            ),
            ("projects/stray", "a file beside the project directories\n"),
            ("projects/-p/notes.txt", "not a transcript\n"),
            ("projects/-p/dir.jsonl/inside.jsonl", &session),
        ],
    );
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list", "--all-projects"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.starts_with("# files read: 1;"), "{stdout}");
    assert!(!stdout.contains("not JSON"), "{stdout}");
    let row = stdout
        .lines()
        .find(|l| l.starts_with("a7a7a7a7 "))
        .expect("the session's row");
    assert!(row.contains("subagents 0"), "{row}");
}

/// A subagent whose `sessionId` is that of no session in its parent's file goes to the last session
/// of that file.
#[test]
fn transcript_a_subagent_no_session_carries_goes_to_its_file_s_last_session() {
    let id = "f1f1f1f1-0000-0000-0000-000000000040";
    let (sandbox, config) = transcript_config(
        "stray-agent",
        &[
            (
                &format!("projects/-p/{id}.jsonl"),
                &transcript_line("t1", id, "the dispatching session"),
            ),
            (
                &format!("projects/-p/{id}/subagents/agent-0000000a.jsonl"),
                &transcript_line(
                    "a1",
                    "e0e0e0e0-0000-0000-0000-000000000042",
                    "the brief of the stray agent",
                ),
            ),
        ],
    );
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "show", "f1f1f1f1", "--subagents"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("# subagent f1f1f1f1/0000000a"), "{stdout}");
    assert!(stdout.contains("the brief of the stray agent"), "{stdout}");
}

/// An empty `CLAUDE_CONFIG_DIR` or `HOME` counts as unset. If both are empty, the refusal names
/// both.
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
    let (stdout, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", Path::new("")), ("HOME", &home)],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("b8b8b8b8 "), "{stdout}");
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

/// `list` links the two parts of a fork only if the file declares a fork and the first new line
/// continues the last copied one. The ids alone would also link the older session `earlier root`.
#[test]
fn fork_continuation() {
    let meta = r#"{"type":"derived-from","v":1,"sessionId":"bbbbbbbb","sessions":[{"type":"claude_code_session","via":"fork","id":"aaaaaaaa"}]}"#;
    let chain = transcript_line("one", "bbbbbbbb", "earlier root")
        + &transcript_line("two", "aaaaaaaa", "copied words")
        + meta
        + "\n"
        + &transcript_line("three", "bbbbbbbb", "later words")
            .replace(r#""parentUuid":null"#, r#""parentUuid":"two""#);
    for (tag, history, linked) in [
        ("fork-ok", chain.clone(), true),
        ("fork-clear", chain.replace("fork", "clear"), false),
        (
            "fork-edge",
            chain.replace(r#""parentUuid":"two""#, r#""parentUuid":"one""#),
            false,
        ),
    ] {
        let (sandbox, config) = transcript_config(tag, &[("projects/-p/fork.jsonl", &history)]);
        let list = |words: &str, json: bool| {
            let mut args = vec!["transcript", "list", "--containing", words];
            if json {
                args.push("--json");
            }
            let (out, err, code) =
                run_with_env(&sandbox.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]);
            assert_eq!(code, 0, "{out}{err}");
            out
        };
        let copied = list("copied words", false);
        assert_eq!(
            copied.contains("continued by bbbbbbbb#2"),
            linked,
            "{copied}"
        );
        assert!(!copied.contains("later words"));
        let later = list("later words", true);
        assert_eq!(
            later.contains(r#""forked_from":"aaaaaaaa""#),
            linked,
            "{later}"
        );
        assert!(!later.contains("copied words"));
        assert!(!list("earlier root", false).contains("forked from"));
    }
}

/// `list` prints the sessions last in use, at most `--limit` of them, and says how many there are.
/// `--limit all` prints every one. `--before` leaves out a session active on that day or later.
#[test]
fn a_list_shows_the_most_recent_and_says_how_many_there_are() {
    let rows = |out: &str| -> Vec<String> {
        out.lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split("  ").next().unwrap_or("").to_string())
            .collect()
    };
    let (all, _, _) = transcript("twofiles", "limit-all", &["list", "--limit", "all"]);
    let every = rows(&all);
    assert!(every.len() > 1 && !all.contains("most recent of"), "{all}");
    let (one, _, code) = transcript("twofiles", "limit-one", &["list", "--limit", "1"]);
    assert_eq!(code, 0, "{one}");
    assert_eq!(rows(&one), every[..1], "{one}");
    let said = format!("# the 1 most recent of {} sessions", every.len());
    assert!(one.contains(&said), "{one}");

    let (json, _, _) = transcript(
        "twofiles",
        "limit-json",
        &["list", "--json", "--limit", "all"],
    );
    let ends: Vec<String> = json
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v["ended"].as_str().map(str::to_string))
        .collect();
    assert!(ends.windows(2).all(|p| p[0] >= p[1]), "{ends:?}");
    let newest = &ends[0][..10];
    let (older, _, _) = transcript("twofiles", "limit-before", &["list", "--before", newest]);
    let left = ends.iter().filter(|e| &e[..10] < newest).count();
    assert_eq!(rows(&older).len(), left, "{older}");
    let (_, stderr, code) = transcript("twofiles", "limit-zero", &["list", "--limit", "0"]);
    assert_eq!(code, 2, "{stderr}");
}

/// `list` leaves out and counts the sessions without a message from the owner, and `--agent-runs`
/// prints them. A session with a line of unknown author stays, since the owner may have typed it.
#[test]
fn a_list_leaves_out_what_the_owner_took_no_part_in() {
    let line = |id: &str, extra: &str| {
        format!(
            r#"{{"type":"user","uuid":"{id}","sessionId":"{id}","parentUuid":null,"cwd":"{{{{root}}}}","timestamp":"2026-05-01T10:00:00.000Z",{extra}"message":{{"content":"words"}}}}"#
        )
    };
    let owner = line("aaaaaaaa-1", r#""origin":{"kind":"human"},"#);
    let run = line("bbbbbbbb-1", r#""turnOrigin":"sdk","promptSource":"sdk","#);
    let unknown = line("cccccccc-1", "");
    // Nothing typed: a command alone, and an answer in a dialog alone.
    let command = line("dddddddd-1", "").replace("words", "<command-name>/plan</command-name>");
    let answer = line(
        "ffffffff-1",
        r#""toolUseResult":{"questions":[{"question":"Which?"}],"answers":{"Which?":"B"}},"#,
    )
    .replace(
        r#""words""#,
        r#"[{"type":"tool_result","tool_use_id":"t","content":"B"}]"#,
    );
    let new_origin = line("eeeeeeee-1", r#""origin":{"kind":"brand-new"},"#);
    let (project, config) = transcript_config(
        "agent-runs",
        &[
            ("projects/-p/d.jsonl", command.as_str()),
            ("projects/-p/f.jsonl", answer.as_str()),
            ("projects/-p/e.jsonl", new_origin.as_str()),
            ("projects/-p/a.jsonl", owner.as_str()),
            ("projects/-p/b.jsonl", run.as_str()),
            ("projects/-p/c.jsonl", unknown.as_str()),
        ],
    );
    let list = |more: &[&str]| {
        let args = [&["transcript", "list"], more].concat();
        run_with_env(&project.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]).0
    };
    let out = list(&[]);
    assert!(
        out.contains("aaaaaaaa  ") && out.contains("cccccccc  "),
        "{out}"
    );
    assert!(!out.contains("bbbbbbbb  "), "{out}");
    assert!(
        out.contains("# left out: 1 sessions without a message from the owner"),
        "{out}"
    );
    assert!(
        out.contains("dddddddd  ") && out.contains("eeeeeeee  "),
        "{out}"
    );
    let json = list(&["--json"]);
    assert!(json.contains(r#""agent_runs_left_out":1"#), "{json}");
    // The count follows the filters, so a date that leaves the run out leaves none to count.
    let json = list(&["--json", "--since", "2026-05-02"]);
    assert!(json.contains(r#""agent_runs_left_out":0"#), "{json}");
    let out = list(&["--agent-runs"]);
    assert!(
        out.contains("bbbbbbbb  ") && !out.contains("# left out"),
        "{out}"
    );
}

/// Without a limit named, `list` prints 20 sessions of 21, ordered by their last line, so the
/// session opened first and still in use leads. `--json` gives both counts.
#[test]
fn a_list_leads_with_the_session_last_in_use() {
    let line = |id: &str, n: usize, parent: &str, at: &str| {
        format!(
            r#"{{"type":"user","uuid":"{id}-{n}","sessionId":"{id}","parentUuid":{parent},"cwd":"{{{{root}}}}","timestamp":"{at}","origin":{{"kind":"human"}},"message":{{"content":"words"}}}}"#
        )
    };
    let mut files = vec![(
        "projects/-p/long.jsonl".to_string(),
        [
            line("oldest00", 1, "null", "2026-05-01T10:00:00.000Z"),
            line("oldest00", 2, r#""oldest00-1""#, "2026-05-30T10:00:00.000Z"),
        ]
        .join("\n"),
    )];
    for day in 2..22 {
        let at = format!("2026-05-{day:02}T10:00:00.000Z");
        let id = format!("daily{day:03}");
        files.push((format!("projects/-p/{id}.jsonl"), line(&id, 1, "null", &at)));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let (project, config) = transcript_config("last-in-use", &files);
    let list = |more: &[&str]| {
        let args = [&["transcript", "list"], more].concat();
        run_with_env(&project.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]).0
    };
    let out = list(&[]);
    let rows: Vec<&str> = out.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 20, "{out}");
    assert!(rows[0].starts_with("oldest00  "), "{out}");
    assert!(!out.contains("daily002"), "{out}");
    let json = list(&["--json"]);
    assert!(
        json.contains(r#""found":21"#) && json.contains(r#""shown":20"#),
        "{json}"
    );
}

/// Readers took an empty answer to mean that nobody had said it. It says what was not searched and
/// drops what the caller did search.
#[test]
fn an_empty_answer_says_what_was_not_searched() {
    let empty = |tag: &str, args: &[&str]| {
        let (stdout, _, code) = transcript("labels", tag, args);
        assert_eq!(code, 1, "{stdout}");
        stdout
    };
    let out = empty("empty-search", &["search", "nowhere at all"]);
    for option in ["--tools", "--subagents", "--all-projects", "(?i)"] {
        assert!(out.contains(option), "{option}: {out}");
    }
    let wide = ["--tools", "--subagents", "--all-projects"];
    let out = empty(
        "empty-wide",
        &[&["search", "nowhere at all"], &wide[..]].concat(),
    );
    for option in wide {
        assert!(!out.contains(option), "{option}: {out}");
    }
    // Someone who asks for `owner` can take it for all that the owner said.
    let out = empty(
        "empty-role",
        &["search", "nowhere at all", "--role", "owner"],
    );
    for other in [
        "only lines labelled owner were",
        "owner-queued",
        "owner-answer",
        "unlabelled",
        "--role tool",
    ] {
        assert!(out.contains(other), "{other}: {out}");
    }
    let out = empty("empty-agent", &["search", "nowhere", "--role", "agent"]);
    assert!(
        out.contains("labelled agent") && !out.contains("owner-queued"),
        "{out}"
    );
    let out = empty("empty-tool", &["search", "nowhere", "--tool", "Bash"]);
    assert!(out.contains("only calls of Bash"), "{out}");
    let narrow = ["--branch", "main", "--since", "2026-01-02"];
    for (tag, command) in [
        ("empty-narrow", &["search", "nowhere at all"][..]),
        ("empty-few", &["list", "--containing", "nowhere at all"][..]),
    ] {
        let out = empty(tag, &[command, &narrow[..]].concat());
        assert!(
            out.contains("--branch main can miss") && out.contains("before 2026-01-02 were left"),
            "{out}"
        );
        assert!(out.contains("Claude Code keeps 30 days"), "{out}");
    }
    let out = empty("empty-list", &["list", "--containing", "nowhere at all"]);
    assert!(
        out.contains("--role owner-answer") && out.contains("--all-projects"),
        "{out}"
    );
    let out = empty(
        "empty-show",
        &["show", "eeeeeeee", "--from", "nowhere at all"],
    );
    assert!(out.contains("`search` finds the number"), "{out}");
}

/// An agent's file that cannot be opened is named. The sessions around it are still searched.
#[test]
fn an_unreadable_agent_file_hides_nothing_else() {
    let line = |id: &str| transcript_line(id, id, "the words looked for");
    let (project, config) = transcript_config(
        "unreadable",
        &[
            ("projects/-p/one.jsonl", &line("aaaaaaaa-1")),
            ("projects/-p/two.jsonl", &line("bbbbbbbb-1")),
            ("projects/-p/one/subagents/agent-ok.jsonl", ""),
        ],
    );
    let broken = config.join("projects/-p/one/subagents/agent-broken.jsonl");
    link_dir("nowhere", &broken);
    let args = ["transcript", "search", "looked for", "--subagents"];
    let (out, err, code) = run_with_env(&project.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("aaaaaaaa L1 ") && out.contains("bbbbbbbb L1 "),
        "{out}"
    );
    assert!(
        out.contains("could not be read") && out.contains("agent-broken.jsonl"),
        "{out}"
    );
}

/// Claude Code can store an agent in two files. Under the name that `search` prints both are read,
/// each message once. Read alone, one file would answer "no line matches" about words in the other.
/// The plain file also repeats a text under a new `uuid`, and has another text under a `uuid` of the
/// described file. Neither is a copy, so both are shown.
#[test]
fn an_agent_stored_twice_is_one_agent() {
    let id = "abababab-1";
    let said = |uuid: &str, text: &str| transcript_line(uuid, id, text);
    let dir = format!("projects/-p/{id}/subagents");
    let plain = format!("{dir}/agent-cafe0001ffff.jsonl");
    let described = format!("{dir}/workflows/wf/agent-cafe0001ffff");
    let (project, config) = transcript_config(
        "stored-twice",
        &[
            (&format!("projects/-p/{id}.jsonl"), &said("m", "hello")),
            (
                &plain,
                &[
                    said("a", "word both"),
                    said("b", "word plain"),
                    said("d", "word both"),
                    said("c", "word changed"),
                ]
                .concat(),
            ),
            (
                &format!("{described}.jsonl"),
                &(said("c", "word described") + &said("a", "word both")),
            ),
            (
                &format!("{described}.meta.json"),
                r#"{"agentType":"reader","description":"reads"}"#,
            ),
        ],
    );
    let run = |args: &[&str]| {
        let args = [&["transcript"], args].concat();
        let (out, err, code) = run_with_env(&project.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]);
        assert_eq!(code, 0, "{out}{err}");
        // Windows separates the parts of a path by `\`.
        out.replace('\\', "/")
    };
    let name = "abababab/cafe0001";
    let of_the_other = plain.trim_start_matches("projects/");
    let expected = [
        format!("{name} L1 owner  word described"),
        format!("{name} L2 owner  word both"),
        format!("{name} L2 owner (in {of_the_other})  word plain"),
        format!("{name} L3 owner (in {of_the_other})  word both"),
        format!("{name} L4 owner (in {of_the_other})  word changed"),
    ];
    for args in [["--session", name], ["--session", "abababab/cafe0001ffff"]] {
        let out = run(&[&["search", "word"], &args[..]].concat());
        let hits: Vec<&str> = out.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(hits, expected, "{out}");
    }
    let out = run(&["search", "word", "--subagents"]);
    let hits: Vec<&str> = out.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(hits, expected, "{out}");
    let out = run(&["search", "word", "--subagents", "--json"]);
    assert_eq!(out.matches("\"file\":").count(), 3, "{out}");
    let out = run(&["show", name]);
    assert!(out.contains(": reader — reads ("), "{out}");
    let out = run(&["list"]);
    assert!(out.contains("subagents 1"), "{out}");
}

/// `show` opens the files that could hold a session and still answers as if it had read them all.
/// A fork's file has another name and comes first, so its copy takes the plain handle. A session
/// with the same first characters moves the numbers too, even when the name given is longer.
#[test]
fn a_session_opens_under_the_handle_that_the_list_gives_it() {
    let original = "cccccccc-0000-0000-0000-000000000001";
    let copy = transcript_line("one", original, "copied words")
        + &transcript_line(
            "two",
            "bbbbbbbb-0000-0000-0000-000000000002",
            "forked words",
        );
    let (sandbox, config) = transcript_config(
        "open-one",
        &[
            ("projects/-p/bbbbbbbb.jsonl", &copy),
            (
                "projects/-p/cccccccc-0.jsonl",
                &transcript_line("one", original, "original words"),
            ),
            (
                "projects/-p/cccccccc-1.jsonl",
                &transcript_line("one", "cccccccc-1111", "words of a third"),
            ),
        ],
    );
    let run = |args: &[&str], expected| {
        let args = [&["transcript"], args].concat();
        let (out, err, code) = run_with_env(&sandbox.dir, &args, &[("CLAUDE_CONFIG_DIR", &config)]);
        assert_eq!(code, expected, "{out}{err}");
        out
    };
    for (name, handle, words) in [
        ("cccccccc", "cccccccc", "copied words"),
        ("cccccccc#2", "cccccccc#2", "original words"),
        ("claude:cccccccc-1", "cccccccc#3", "words of a third"),
        ("bb", "bbbbbbbb", "forked words"),
    ] {
        let out = run(&["show", name], 0);
        assert!(
            out.contains(&format!("# session {handle}: ")) && out.contains(words),
            "{name}: {out}"
        );
        let out = run(&["search", "words", "--session", name], 0);
        let hits: Vec<&str> = out.lines().filter(|l| l.contains(" L")).collect();
        assert!(
            matches!(hits[..], [hit] if hit.starts_with(&format!("{handle} L")) && hit.contains(words)),
            "{name}: {out}"
        );
    }
    // A refusal covers every file, since the session could be in one that failed.
    let out = run(&["search", "words", "--session", original], 1);
    assert!(
        out.contains("names 2 sessions") && out.contains("files read: 3"),
        "{out}"
    );
}

/// A search in one session takes the names that `show` takes. Empty, it says that the rest was not
/// searched, and a name it does not know is no empty search.
#[test]
fn a_search_stays_in_the_session_or_the_agent_it_names() {
    let search = |tag: &str, args: &[&str], expected| {
        let args = [&["search"], args].concat();
        let (out, err, code) = transcript("labels", tag, &args);
        assert_eq!(code, expected, "{out}{err}");
        (out, err)
    };
    let (out, _) = search("one-agent", &[".", "--session", "eeeeeeee/f00dcafe0001"], 0);
    let hits: Vec<&str> = out.lines().filter(|l| !l.starts_with('#')).collect();
    assert!(
        !hits.is_empty() && hits.iter().all(|l| l.starts_with("eeeeeeee/f00dcafe L")),
        "{out}"
    );
    let session = ["--session", "eeeeeeee"];
    let (out, _) = search("one-alone", &[&["."], &session[..]].concat(), 0);
    assert!(!out.contains("eeeeeeee/"), "{out}");
    let (out, _) = search(
        "one-with-agents",
        &[&[".", "--subagents"], &session[..]].concat(),
        0,
    );
    assert!(
        out.contains("\neeeeeeee L") && out.contains("\neeeeeeee/f00dcafe L"),
        "{out}"
    );

    let (out, _) = search("one-empty", &[&["nowhere"], &session[..]].concat(), 1);
    for left_out in ["only the session eeeeeeee was", "--tools", "--subagents"] {
        assert!(out.contains(left_out), "{left_out}: {out}");
    }
    let agent = ["nowhere", "--session", "eeeeeeee/f00dcafe0001"];
    let (out, _) = search("one-agent-empty", &agent, 1);
    assert!(
        out.contains("only the agent eeeeeeee/f00dcafe was") && !out.contains("--subagents"),
        "{out}"
    );
    let (out, _) = search("one-unknown", &[".", "--session", "zzzz"], 1);
    assert!(
        out.contains("no session is named \"zzzz\"") && !out.contains("no line matches"),
        "{out}"
    );
    // The two others choose sessions, and a session they rejected would look searched.
    for (tag, other) in [
        ("one-branch", ["--branch", "main"]),
        ("one-since", ["--since", "2026-01-01"]),
    ] {
        let (out, err) = search(tag, &[&["."], &session[..], &other[..]].concat(), 2);
        assert!(out.is_empty() && err.contains(other[0]), "{out}{err}");
    }
}
