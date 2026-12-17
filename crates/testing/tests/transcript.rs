//! `klarch transcript`, run as a caller runs it, over fixtures of Claude Code's transcripts, per
//! `design@transcript@transcript-command-reads-any-project`.
//!
//! Each test runs in a copy of a mock project under `path@testing@tests/projects/`, as the tests of
//! `path@testing@tests/binary.rs` do, with the transcripts written outside it.

#[path = "transcript/bounds.rs"]
mod bounds;
mod links;
#[path = "transcript/mapping.rs"]
mod mapping;
mod support;
mod transcript_fixtures;

use links::link_dir;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{klarch, project, run_with_env, Sandbox};
use transcript_fixtures::{
    copy_rendered, harness_root, json_path, printed_lines, transcript, transcript_case,
    transcript_dir,
};

/// A path under the transcripts' directory as `transcript` prints it, which is as the system writes it.
fn in_transcripts(rel: &str) -> String {
    rel.replace('/', std::path::MAIN_SEPARATOR_STR)
}

// ---- `transcript` ------------------------------------------------------------------------------
//
// The fixtures under `path@testing@tests/transcripts/` are Claude Code transcript directories, one per
// case, whose `cwd` fields hold `{{root}}`. Each run writes its case into a directory of its own,
// with `{{root}}` replaced by the root of its copy of the mock `core`, and runs the binary in that
// copy with `CLAUDE_CONFIG_DIR` pointed at the directory, so no test reads the machine's own
// transcripts. The mock gains no file: `transcript` reads nothing of the project but its root.

/// A session opens where the `sessionId` changes and at a root that is no compaction; a compaction
/// and a resumed process stay inside their session.
#[test]
fn transcript_sessions_are_cut_at_a_new_id_and_a_root_that_is_no_compaction() {
    let (stdout, stderr, code) = transcript("split", "split-list", &["list"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 3, "{stdout}");
    assert!(
        rows[0].starts_with("aaaaaaaa ") && rows[0].contains("compactions 1"),
        "{stdout}"
    );
    assert!(rows[1].starts_with("bbbbbbbb "), "{stdout}");
    assert!(
        rows[2].starts_with("bbbbbbbb#2 ") && rows[2].contains("feature"),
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

/// The claim: `list --branch` and `search --branch` keep a session that moved into the branch's
/// feature worktree by `cd`, whose lines carry `gitBranch` `main`, then `HEAD`, as the harness
/// can write them, and a `cwd` there; and not one whose `cwd` lies in the worktree of another branch
/// whose directory name extends this one's, per
/// `design@transcript@branch-sessions-by-git-branch-or-worktree`.
/// A removed path from either layout still identifies a candidate. Failed discovery
/// returns an error before a partial list or search result can reach the caller.
/// Mutation caught by requiring both a branch label and a matching worktree.
#[test]
fn transcript_branch_keeps_a_session_that_moved_into_the_branch_s_feature_worktree() {
    let (sandbox, config) = transcript_case("worktree", "worktree-branch");
    let run = |args: &[&str]| {
        let mut all = vec!["transcript"];
        all.extend_from_slice(args);
        run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
    };

    let assert_matches = || {
        let (stdout, stderr, code) = run(&["list", "--branch", "feat/x"]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(rows.len(), 1, "{stdout}");
        assert!(rows[0].starts_with("aaaaaaaa "), "{stdout}");

        let (stdout, stderr, code) = run(&["search", "--branch", "feat/x", "the work of"]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        assert!(stdout.contains("the work of feat/x"), "{stdout}");
        assert!(!stdout.contains("the work of feat/xy"), "{stdout}");
    };
    assert_matches();

    // Replay the same sessions after the path switch, without creating either directory.
    let project = config.join("projects/-proj");
    for file in std::fs::read_dir(project).unwrap() {
        let path = file.unwrap().path();
        let body = std::fs::read_to_string(&path).unwrap();
        assert!(body.contains("/.git/klarch/features/"));
        std::fs::write(
            path,
            body.replace(
                "/.git/klarch/features/",
                "/.knowledge-architect/worktrees/features/",
            ),
        )
        .unwrap();
    }
    assert_matches();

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

/// A cleared session is listed apart, found by its first owner message, and its `/clear` is the
/// owner's command, per `design@transcript@transcript-session-split`.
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

/// A project's sessions are its by the `cwd` of their first line, a worktree under the root
/// included; a log with no field is placed by no text, so its lines are unlabelled and reported.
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

/// The exit codes: a negative answer is 1, an input that cannot be used is 2.
#[test]
fn transcript_exit_codes_follow_the_ladder() {
    let code = |case: &str, tag: &str, args: &[&str]| transcript(case, tag, args).2;
    assert_eq!(
        code(
            "cleared",
            "exit-from",
            &["show", "dddddddd", "--from", "nowhere"]
        ),
        1
    );
    assert_eq!(code("cleared", "exit-handle", &["show", "zzzzzzzz"]), 1);
    assert_eq!(code("split", "exit-ambiguous", &["show", "bbbb"]), 1);
    assert_eq!(code("split", "exit-handle-2", &["show", "bbbbbbbb#2"]), 0);
    assert_eq!(code("labels", "exit-regex", &["search", "("]), 2);
    assert_eq!(
        code(
            "labels",
            "exit-nomatch",
            &["search", "nothing matches this"]
        ),
        1
    );
    assert_eq!(
        code("labels", "exit-since", &["list", "--since", "yesterday"]),
        2
    );
    assert_eq!(
        code(
            "split",
            "exit-since-none",
            &["list", "--since", "2027-01-01"]
        ),
        1
    );
    let sandbox = project("core");
    let (_, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", Path::new("/nonexistent/klarch-config"))],
    );
    assert_eq!(code, 2, "{stderr}");
}

/// The claim: a `--since` date that is no day of the calendar and a pattern that does not parse are
/// refused while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`:
/// exit 2 with clap's refusal of the value, before the transcript directory is looked for, which
/// would refuse with its own reason.
/// Mutation checked: each `value_parser` removed from the declaration in `path@cli@src/cli/transcript.rs`;
/// each caught.
#[test]
fn transcript_refuses_a_date_or_a_pattern_while_parsing() {
    let sandbox = project("core");
    for args in [
        &["transcript", "list", "--since", "2026-13-45"][..],
        &["transcript", "search", "x", "--since", "2026-02-30"],
        &["transcript", "search", "("],
    ] {
        let (stdout, stderr, code) = run_with_env(
            &sandbox.dir,
            args,
            &[("CLAUDE_CONFIG_DIR", Path::new("/nonexistent/klarch-config"))],
        );
        assert_eq!(code, 2, "{args:?}: {stdout}{stderr}");
        assert!(
            stderr.starts_with("error: invalid value"),
            "{args:?}: {stderr}"
        );
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
    }
}

/// `search` keeps lines by role and by tool, and a tool's results with its calls.
#[test]
fn transcript_search_selects_by_role_and_by_tool() {
    let (stdout, _, code) =
        transcript("labels", "search-role", &["search", "--role", "owner", "."]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("eeeeeeee L1 owner"), "{stdout}");
    assert!(!stdout.contains(" agent "), "{stdout}");

    let (stdout, _, code) = transcript("labels", "search-tool", &["search", "--tool", "Bash", "."]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("tool Bash"), "{stdout}");
    assert!(
        stdout.contains("file listing"),
        "the call's result:\n{stdout}"
    );
    assert!(!stdout.contains("Agent"), "{stdout}");

    let (stdout, _, _) = transcript("labels", "search-plain", &["search", "file listing"]);
    assert!(
        !stdout.contains("file listing"),
        "tool lines are searched under --tools:\n{stdout}"
    );
}

/// One `sessionId` in two files gives two handles; `list` is oldest first; `--since` keeps a session
/// that ends on the date; subagents go to the session whose call dispatched them, or to the last.
#[test]
fn transcript_handles_order_and_placement_hold_across_files() {
    let (stdout, _, code) = transcript("twofiles", "two-list", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    let handles: Vec<&str> = rows.iter().map(|r| r.split(' ').next().unwrap()).collect();
    assert_eq!(
        handles,
        [
            "b2000000#2",
            "a1000000",
            "a1000000#2",
            "b2000000",
            "c3000000"
        ],
        "{stdout}"
    );
    assert!(
        rows[0].ends_with(
            "b in its own file, with a first message long enough to be cut at eighty characte…"
        ),
        "{stdout}"
    );
    // Agent x by its call, and agent z by the call agent x made.
    assert!(rows[1].contains("subagents 2"), "{stdout}");
    assert!(rows[2].contains("subagents 1"), "{stdout}");
    assert!(rows[3].contains("zeta, alpha"), "{stdout}");
    assert!(rows[3].contains("owner 1"), "{stdout}");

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

    let (stdout, _, code) = transcript("twofiles", "two-since", &["list", "--since", "2026-03-04"]);
    assert_eq!(code, 0, "{stdout}");
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(rows.len(), 2, "{stdout}");
    assert!(rows[0].starts_with("b2000000 "), "{stdout}");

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

/// `--from` starts at the owner's line it names, that line included; the owner count holds the
/// lines typed mid-turn; `search` reads subagents under `--subagents`, and `--tool` keeps tool lines
/// alone.
#[test]
fn transcript_from_counts_and_search_scopes_hold() {
    let (stdout, _, code) = transcript(
        "labels",
        "from-incl",
        &["show", "eeeeeeee", "--from", "and my words"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("[L1 owner"), "{stdout}");
    let (stdout, _, _) = transcript(
        "labels",
        "from-late",
        &["show", "eeeeeeee", "--from", "the last owner word"],
    );
    assert!(!stdout.contains("[L1 owner"), "{stdout}");
    assert!(stdout.contains("the last owner word"), "{stdout}");

    let (stdout, _, _) = transcript("labels", "count", &["list"]);
    assert!(
        stdout.contains("owner 3"),
        "two owner lines and one queued:\n{stdout}"
    );

    let (stdout, _, code) = transcript(
        "labels",
        "search-sub",
        &["search", "--subagents", "reviewer reports"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("eeeeeeee/f00dcafe L2 agent"), "{stdout}");
    assert_eq!(
        transcript("labels", "search-nosub", &["search", "reviewer reports"]).2,
        1
    );

    // A pattern reads a line's whole text, across a line break, and prints the line it starts on.
    let (stdout, _, code) = transcript(
        "labels",
        "search-span",
        &["search", "skill: /x\\nbody line 0"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("eeeeeeee L5 injected skill  Base directory for this skill: /x"),
        "{stdout}"
    );

    // A subagent's line carries its agent's id in `show`.
    let (stdout, _, _) = transcript(
        "labels",
        "show-agent-id",
        &["show", "eeeeeeee", "--subagents"],
    );
    assert!(stdout.contains("[f00dcafe L1 dispatch"), "{stdout}");

    let (stdout, _, _) = transcript(
        "labels",
        "search-tool-only",
        &["search", "--tool", "Bash", "."],
    );
    assert!(
        !stdout.contains(" owner ") && !stdout.contains(" agent "),
        "{stdout}"
    );
}

/// What the second adversarial review found untested: the shapes counted, the rows it mutated, the
/// cuts and excerpts, the header's gap and scope, `search`'s scopes and `--json`.
#[test]
fn transcript_shapes_rows_and_output_forms_hold() {
    let (stdout, _, code) = transcript("extras", "adv-show", &["show", "12345678", "--tools"]);
    assert_eq!(code, 0, "{stdout}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    // A command's parent that carries a field is no command line, and prints.
    has("owner 2026-02-01 10:00]\nthe owner speaks before a command");
    has("injected meta 2026-02-01 10:00]\na meta line before a command");
    has("injected unknown 2026-02-01 10:00]\na meta line from a robot");
    has("long question line 44");
    // A tool result is never a command's own line, whatever its parent link says.
    has("a result before a command");
    // The shapes the labels cannot read are counted.
    has("# unrecognised assistant content shape \"neither a list nor a string the line takes\": 1");
    has("# unrecognised assistant content item shape \"text with no text\": 1");
    has("# unrecognised queued_command shape \"no prompt\": 1");
    has("# unrecognised origin \"not an object: \\\"human\\\"\": 1");
    has("# unrecognised type \"(none)\": 1");
    has(&format!(
        "# not JSON: {}:",
        in_transcripts("-proj/12345678-0000-0000-0000-000000000009.jsonl")
    ));

    let (stdout, _, _) = transcript("extras", "adv-list", &["list"]);
    assert!(
        stdout.contains("first owner word"),
        "the first non-empty line:\n{stdout}"
    );

    let (stdout, _, code) = transcript("extras", "adv-search-cut", &["search", "owner w+"]);
    assert_eq!(code, 0, "{stdout}");
    let hit = stdout
        .lines()
        .find(|l| l.contains("owner www"))
        .expect("a hit");
    assert!(hit.ends_with('…') && hit.chars().count() < 250, "{hit}");

    // A long brief is never cut, and agent x's own subagent is placed by its call.
    let (stdout, _, _) = transcript(
        "twofiles",
        "adv-brief",
        &["show", "a1000000", "--subagents"],
    );
    assert!(stdout.contains("briefline 44"), "{stdout}");
    assert!(stdout.contains("brief of nested agent z"), "{stdout}");

    // A subagent's `isMeta` line is injected, not its dispatcher's.
    let (stdout, _, _) = transcript(
        "labels",
        "adv-submeta",
        &["show", "eeeeeeee", "--subagents"],
    );
    assert!(
        stdout.contains("injected meta 2026-01-03 10:00]\na skill loaded in the subagent"),
        "{stdout}"
    );
    // A compaction's line names its trigger.
    let (stdout, _, _) = transcript("split", "adv-trigger", &["show", "aaaaaaaa"]);
    assert!(stdout.contains("compaction, trigger auto"), "{stdout}");

    // The header: the gap on an unknown value alone and on a line that is no JSON alone; `show`
    // reads no subagent file without `--subagents`; a `--from` miss prints the header.
    let (stdout, _, _) = transcript("twofiles", "adv-gap-type", &["list"]);
    assert!(
        stdout.contains("# unrecognised type \"brand-new-type\"")
            && stdout.contains("is a gap of this command"),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("places", "adv-gap-json", &["show", "ffffffff"]);
    assert!(
        stdout.contains("# not JSON") && stdout.contains("is a gap of this command"),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("labels", "adv-files", &["show", "eeeeeeee"]);
    assert!(stdout.contains("# files read: 1;"), "{stdout}");
    let (stdout, _, _) = transcript(
        "labels",
        "adv-from-miss",
        &["show", "eeeeeeee", "--from", "nowhere"],
    );
    assert!(stdout.contains("# files read:"), "{stdout}");

    // A project's file is the one whose first chain line ran in its root.
    let (stdout, _, _) = transcript("places", "adv-mixed", &["list"]);
    assert!(!stdout.contains("77777777 "), "{stdout}");

    // `search`: a later line of a text, `--tools`, `--branch`, and an unknown role refused.
    let (stdout, _, code) = transcript("labels", "adv-s2", &["search", "(?m)body line 3$"]);
    assert_eq!(code, 0, "{stdout}");
    let (stdout, _, code) = transcript("labels", "adv-s3", &["search", "--tools", "file listing"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("tool Bash"), "{stdout}");
    let (stdout, _, _) = transcript("split", "adv-s4", &["search", "--branch", "feature", "."]);
    assert!(
        stdout.contains("bbbbbbbb#2 ") && !stdout.contains("aaaaaaaa "),
        "{stdout}"
    );
    assert_eq!(
        transcript(
            "labels",
            "adv-role",
            &["search", "--role", "owner-anwser", "."]
        )
        .2,
        2
    );

    // `--json`: the header first, then one object per row or line.
    let (stdout, _, code) = transcript("split", "adv-json-list", &["list", "--json"]);
    assert_eq!(code, 0, "{stdout}");
    let first = stdout.lines().next().expect("a line");
    assert!(
        first.starts_with("{\"files\"") || first.contains("\"header\":\"read\""),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.contains("\"session\":\"aaaaaaaa\"")),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("split", "adv-json-show", &["show", "aaaaaaaa", "--json"]);
    assert!(stdout.contains("\"text\":\"first question\""), "{stdout}");
    assert!(!stdout.lines().any(|l| l.starts_with('[')), "{stdout}");
}

/// From a linked worktree of the project, as every reviewer runs, the project's sessions are those
/// that ran in the main checkout, at the same path.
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

/// The claim: from a subdirectory, the sessions are those of the project, not of the working directory:
/// `cli::run` hands `transcript` the project's root, per `design@transcript@transcript-directory-resolution`.
/// Mutation checked: `Path::new(".")` handed in for `manifest.root()`.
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

/// `list` previews the words inside a pasted-content tag, never the tag.
#[test]
fn transcript_the_list_previews_the_words_inside_a_pasted_content_tag() {
    let (stdout, _, code) = transcript("kinds", "kinds-preview", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    let row = stdout
        .lines()
        .find(|l| l.starts_with("abcdef01 "))
        .expect("the session's row");
    assert!(
        row.ends_with("please run\u{a0}the pasted plan now"),
        "{row}"
    );
    assert!(!row.contains("pasted_content"), "{row}");
}

/// `--containing` and `--from` match a non-breaking space in the owner's words with a typed space,
/// and the other way round.
#[test]
fn transcript_the_owner_s_words_match_across_a_non_breaking_space() {
    let (stdout, _, code) = transcript(
        "kinds",
        "kinds-nbsp-list",
        &["list", "--containing", "please run the pasted"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("abcdef01 "), "{stdout}");
    let (stdout, _, code) = transcript(
        "kinds",
        "kinds-nbsp-from",
        &["show", "abcdef01", "--from", "a second message"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(!stdout.contains("[L1 owner"), "{stdout}");
    let code = transcript(
        "labels",
        "labels-nbsp-typed",
        &["list", "--containing", "and\u{a0}my words"],
    )
    .2;
    assert_eq!(code, 0);
    // A line break is no space.
    let code = transcript(
        "kinds",
        "kinds-nbsp-break",
        &["list", "--containing", "one line"],
    )
    .2;
    assert_eq!(code, 1);
}

/// The request to report a gap names what it covers, and a log with no field, whose lines no row
/// places, asks for it.
#[test]
fn transcript_the_gap_request_names_what_it_covers() {
    let (stdout, _, _) = transcript("labels", "gap-words", &["show", "eeeeeeee"]);
    assert!(
        stdout.contains(
            "# each unrecognised value, unlabelled line and line that is no JSON above is a gap"
        ),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("places", "gap-nofield", &["show", "88888888"]);
    assert!(stdout.contains("is a gap of this command"), "{stdout}");
}

/// The session of the case `gaps` that holds the cut texts, named by a prefix of its `sessionId`:
/// its handle is one the case's other session carries too.
const GAPS_SESSION: &str = "9a9a9a9a-0000-0000-0000-000000000020";

/// The claim: each text the harness cut, in a line its fields label injected or tool, is named in
/// the header with its line, its count and its pointer, or with no file named where the marker
/// names none; a marker in the agent's text, and a quotation of one, are no cut; and a cut is no
/// gap of the command.
#[test]
fn transcript_a_text_the_harness_cut_is_named_in_the_header() {
    let (stdout, _, code) = transcript("gaps", "gaps-cuts", &["show", GAPS_SESSION]);
    assert_eq!(code, 0, "{stdout}");
    let file = in_transcripts("-proj/9a9a9a9a-0000-0000-0000-000000000020.jsonl");
    assert!(
        stdout.contains(&format!(
            "# cut by the harness: {file}:3, 31934 chars not in the transcript, the whole in \
             /cache/tasks/w1.output\n"
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!(
            "# cut by the harness: {file}:6, 742 chars not in the transcript, and no file named\n"
        )),
        "{stdout}"
    );
    assert!(!stdout.contains(&format!("{file}:7,")), "{stdout}");
    assert_eq!(
        stdout.matches("# cut by the harness").count(),
        2,
        "{stdout}"
    );
    let (stdout, _, _) = transcript(
        "gaps",
        "gaps-cuts-sub",
        &["show", GAPS_SESSION, "--subagents", "--json"],
    );
    let subagent = in_transcripts(
        "-proj/9a9a9a9a-0000-0000-0000-000000000020/subagents/agent-c0ffee000001.jsonl",
    );
    assert!(
        stdout.contains(&format!(r#""at":"{}:3""#, json_path(Path::new(&subagent)))),
        "{stdout}"
    );
    assert!(
        stdout.contains(r#""whole_in":"/cache/tasks/w2.output""#),
        "{stdout}"
    );
}

/// The claim: a file whose first chain line holds no `cwd` is left out of a run over one project,
/// and the header names it as a gap; a run over every project reads it.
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

/// The claim: two `sessionId`s sharing their first 8 characters give two handles, each of which
/// `show` resolves; a session it cannot name is refused after the header.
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

/// The claim: `--role tool` keeps the tool lines, as `--tools` does, rather than keep nothing.
#[test]
fn transcript_search_role_tool_keeps_the_tool_lines() {
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-roletool",
        &["search", "--role", "tool", "subagent's report"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("L6 tool Agent  the subagent's report"),
        "{stdout}"
    );
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-roleowner",
        &["search", "--role", "owner", "subagent's report"],
    );
    assert_eq!(code, 1, "{stdout}");
}

/// The claim: a file whose `cwd` reaches the project's root through a symbolic link is the
/// project's, since both sides are canonicalised before they are compared.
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

/// The claim: a matching line prints from the start of the text's line where the match starts,
/// never from an earlier line break, in either form. Mutations checked in `search` of
/// `path@transcript@src/command.rs`: `.map_or(0, |i| i + 1)` made `.map_or(0, |i| i)`, and
/// `.rfind('\n')` made `.find('\n')`; each caught.
#[test]
fn transcript_search_prints_the_line_a_match_starts_on() {
    let (stdout, _, code) = transcript("labels", "bounds-text", &["search", "(?m)^body line 3$"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout
            .lines()
            .any(|l| l == "eeeeeeee L5 injected skill  body line 3"),
        "{stdout}"
    );
    let (stdout, _, code) = transcript(
        "labels",
        "bounds-json",
        &["search", "--json", "(?m)^body line 3$"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("\"text\":\"body line 3\""), "{stdout}");
}

/// The claim: `show --subagents` prints a subagent's tool calls and results under `--tools`
/// alone, as it does the session's own. Mutations checked in `show` of
/// `path@transcript@src/command.rs`, on the filter of a subagent's entries: made `|_| true`, and
/// its `args.tools ||` removed; each caught.
#[test]
fn transcript_a_subagent_s_tool_lines_show_under_tools_alone() {
    let call = "[c0ffee00 L2 tool Bash ";
    let (stdout, _, code) = transcript(
        "gaps",
        "sub-tools-off",
        &["show", GAPS_SESSION, "--subagents"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("# subagent "), "{stdout}");
    assert!(!stdout.contains(call), "{stdout}");
    let (stdout, _, code) = transcript(
        "gaps",
        "sub-tools-on",
        &["show", GAPS_SESSION, "--subagents", "--tools"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains(call), "{stdout}");
}

/// A copy of the mock `core` for the test `tag`, with a transcript directory outside it holding each
/// `(path, text)` of `files`, `{{root}}` replaced by the copy's root; the copy, and the directory to
/// hand as `CLAUDE_CONFIG_DIR`, which goes with it.
fn transcript_config(tag: &str, files: &[(&str, &str)]) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
    let root = harness_root(&sandbox);
    let config = sandbox.outside("config");
    for (rel, text) in files {
        let path = config.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text.replace("{{root}}", &root)).expect("a file");
    }
    (sandbox, config)
}

/// One chain line of a session the owner opens with `text`, in the copy whose root replaces
/// `{{root}}`.
fn transcript_line(uuid: &str, session_id: &str, text: &str) -> String {
    format!(
        r#"{{"type":"user","uuid":"{uuid}","parentUuid":null,"sessionId":"{session_id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"{text}"}},"origin":{{"kind":"human"}}}}"#
    ) + "\n"
}

/// The claim: the walk reads a `.jsonl` file of a project's directory and passes over what is none:
/// a file beside the project directories, a file of another extension, a directory named like a
/// transcript, and a file under `subagents/` whose name does not open with `agent-`. Mutations
/// checked in `path@transcript@src/reader.rs`: in `top_level_files`, the `continue` over a
/// non-directory removed, `path.is_file() &&` removed, and the test of the `jsonl` extension
/// removed; in `collect_agent_files`, `.is_some_and(|n| n.starts_with("agent-"))` made
/// `.is_some()`; each caught.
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

/// The claim: a subagent file whose `sessionId` no session of its parent file carries is attached
/// to that file's last session, per `design@transcript@subagent-file-attached-to-its-dispatcher`.
/// Mutation checked in `attach_subagents` of `path@transcript@src/reader.rs`: the fallback to the
/// file's last session, `last.or_else(..)`, removed; caught.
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

/// The claim: an empty `CLAUDE_CONFIG_DIR` reads as unset, so the transcripts are those under
/// `.claude` of `HOME`, and an empty `HOME` as unset too, so with both empty no directory is
/// looked for and the refusal names both. Mutations checked in `transcript_dir` of
/// `path@transcript@src/reader.rs`: `Some(dir) if !dir.is_empty() =>` made `Some(dir) =>`, and
/// `Some(home) if !home.is_empty() =>` made `Some(home) =>`; each caught.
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

/// The claim: `transcript`, whose crate holds a copy of the writer, ends the same way, per
/// `principle@exit-code-ladder`. Mutation checked: exit 0 in that copy.
#[test]
fn a_closed_stdout_ends_transcript_with_exit_2() {
    let (project, config) = transcript_case("kinds", "closed-stdout");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["transcript", "list", "--all-projects"])
        .current_dir(&project.dir)
        .env("CLAUDE_CONFIG_DIR", &config)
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
