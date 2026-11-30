//! `klarch transcript`, run as a caller runs it, over fixtures of Claude Code's transcripts, per
//! `design@transcript@transcript-command-reads-any-project`.
//!
//! Each test runs in a copy of a mock project under `path@testing@tests/projects/`, as the tests of
//! `path@testing@tests/binary.rs` do, with the transcripts written outside it.

mod links;
mod support;

use links::link_dir;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{klarch, Sandbox};

/// The directory that holds the transcripts' fixtures: this crate's.
fn transcript_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Stdout, stderr and the exit code of one run in a directory, with environment variables replaced.
fn run_with_env(dir: &Path, args: &[&str], env: &[(&str, &Path)]) -> (String, String, i32) {
    let mut command = Command::new(klarch());
    command.args(args).current_dir(dir);
    for (name, value) in env {
        command.env(name, value);
    }
    let out = command.output().expect("the binary runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// A copy of a mock project, a [`Sandbox`] its caller owns, for a test that needs nothing of its own
/// in it: each call makes a copy, so no two tests share one.
fn project(name: &str) -> Sandbox {
    Sandbox::new(name, name)
}

// ---- `transcript` ------------------------------------------------------------------------------
//
// The fixtures under `path@testing@tests/transcripts/` are Claude Code transcript directories, one per
// case, whose `cwd` fields hold `{{root}}`. Each run writes its case into a directory of its own,
// with `{{root}}` replaced by the root of its copy of the mock `core`, and runs the binary in that
// copy with `CLAUDE_CONFIG_DIR` pointed at the directory, so no test reads the machine's own
// transcripts. The mock gains no file: `transcript` reads nothing of the project but its root.

/// A copy of the mock `core` for the test `tag`, with the case `case` written outside it, its
/// `{{root}}` replaced by the copy's root; the copy, and the directory to hand as
/// `CLAUDE_CONFIG_DIR`, which goes with it.
fn transcript_case(case: &str, tag: &str) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
    let config = sandbox.outside("config");
    let from = transcript_dir().join("tests/transcripts").join(case);
    copy_rendered(&from, &config, &harness_root(&sandbox));
    // On Windows the `cwd` of a session whose directory is gone matches no root, per
    // `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`, so the worktree that a case
    // names is there.
    #[cfg(windows)]
    std::fs::create_dir_all(sandbox.path(".claude/worktrees/w1")).expect("a worktree's directory");
    (sandbox, config)
}

/// The root of a sandbox's project as the harness writes a `cwd`, in the text of a JSON string: with no
/// symbolic link in it, and on Windows with none of the verbatim prefix a canonical path holds there.
fn harness_root(sandbox: &Sandbox) -> String {
    let root = sandbox.dir.canonicalize().expect("the copy exists");
    let text = root.display().to_string();
    json_path(Path::new(text.strip_prefix(r"\\?\").unwrap_or(&text)))
}

/// A path as the text of a JSON string, where each `\` of Windows is an escape.
fn json_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\")
}

/// A path under the transcripts' directory as `transcript` prints it, which is as the system writes it.
fn in_transcripts(rel: &str) -> String {
    rel.replace('/', std::path::MAIN_SEPARATOR_STR)
}

fn copy_rendered(from: &Path, to: &Path, root: &str) {
    std::fs::create_dir_all(to).expect("a fixture directory");
    for entry in std::fs::read_dir(from).expect("a fixture directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_rendered(&entry.path(), &target, root);
        } else {
            // Bytes, not text: a fixture may hold a line that is no UTF-8 on purpose.
            let bytes = std::fs::read(entry.path()).expect("a fixture file");
            let mut out = Vec::with_capacity(bytes.len());
            let mut rest = bytes.as_slice();
            while let Some(at) = rest.windows(8).position(|w| w == b"{{root}}") {
                out.extend_from_slice(&rest[..at]);
                out.extend_from_slice(root.as_bytes());
                rest = &rest[at + 8..];
            }
            out.extend_from_slice(rest);
            std::fs::write(&target, out).expect("a fixture copy");
        }
    }
}

/// One `transcript` run over a case, in a copy of the mock `core`.
fn transcript(case: &str, tag: &str, args: &[&str]) -> (String, String, i32) {
    let (sandbox, config) = transcript_case(case, tag);
    let mut all = vec!["transcript"];
    all.extend_from_slice(args);
    run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
}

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

/// The rows of the mapping table "Line to label", AC1 (every unknown value is named in the header,
/// and its line kept) and AC3 (an owner's message that opens with a harness tag stays the owner's).
#[test]
fn transcript_each_line_takes_the_label_of_its_fields_and_the_unknown_is_reported() {
    let (stdout, stderr, code) = transcript(
        "labels",
        "labels-show",
        &["show", "eeeeeeee", "--tools", "--subagents"],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    // AC3.
    has("[L1 owner 2026-01-03 10:00]\n<system-reminder>pasted by the owner</system-reminder>");
    // AC1: the header names each unknown value, with its count.
    has("# unrecognised type \"mystery\": 1");
    has("# unrecognised attachment.type \"new_thing\": 1");
    has("# unrecognised system subtype \"new_sub\": 1");
    has("# unrecognised assistant content item \"new_item\": 1");
    has("# unrecognised origin.kind \"robot\": 1");
    has("# unrecognised attachment.origin.kind \"robot\": 1");
    has("injected unknown 2026-01-03 10:00]\nfrom a robot");
    has("injected unknown 2026-01-03 10:00]\nfrom a queued robot");
    // The other rows.
    has("agent 2026-01-03 10:00]\nthe agent speaks");
    has("tool Bash 2026-01-03 10:00]\nBash {\"command\":\"ls\"}");
    has("tool Bash 2026-01-03 10:00]\nfile listing");
    has("owner-answer");
    has("answer: B");
    has("injected skill");
    has("lines omitted; --full prints them");
    has("injected meta 2026-01-03 10:00]\na meta notice");
    has("injected peer 2026-01-03 10:00]\na peer report");
    has("injected task-notification");
    // An interrupt's text placed only whole: a line that holds more stays unplaced.
    has("unlabelled 2026-01-03 10:00]\n[Request interrupted by user] and words after it");
    // A shell output's tag places a line only as the child of a shell command's line.
    has("unlabelled 2026-01-03 10:00]\n<bash-stdout>pasted with no command before it");
    has("owner-queued 2026-01-03 10:00]\ntyped while busy");
    has("injected peer 2026-01-03 10:00]\na queued report");
    has("# unlabelled lines: 2");
    has("# lines skipped for a repeated uuid: 1");
    has(&format!(
        "# not JSON: {}:",
        in_transcripts("-proj/eeeeeeee-0000-0000-0000-000000000005.jsonl")
    ));
    has("is a gap of this command");
    // The subagents: a field-less line of a subagent file is its dispatcher's.
    has("# subagent eeeeeeee/f00dcafe: general-purpose");
    has("dispatch 2026-01-03 10:00]\nthe brief of the reviewer");
    has("the reviewer reports");
    has("dispatch 2026-01-03 10:00]\n[Workflow harness - computed task] the task");
    assert!(
        !stdout.contains("hidden"),
        "a thinking item is dropped:\n{stdout}"
    );
    assert_eq!(stdout.matches("the last owner word").count(), 1, "{stdout}");

    let (stdout, _, _) = transcript("labels", "labels-no-tools", &["show", "eeeeeeee"]);
    assert!(!stdout.contains("tool Bash"), "{stdout}");

    // AC3, its second half: the owner's words are found.
    let (stdout, _, code) = transcript(
        "labels",
        "labels-containing",
        &["list", "--containing", "and my words"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("eeeeeeee "), "{stdout}");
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
/// refused while parsing, per `design@cli@command-parsing-home`: exit 2 with clap's refusal of the
/// value, before the transcript directory is looked for, which would refuse with its own reason.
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

/// The cuts: a line no row placed, the agent's text and `--full` print whole; an injected or a tool
/// text is cut beyond 40 lines and not at 40.
#[test]
fn transcript_an_injected_or_tool_text_is_cut_beyond_forty_lines_and_nothing_else_is() {
    let (stdout, _, code) = transcript("extras", "extras-cuts", &["show", "12345678"]);
    assert_eq!(code, 0, "{stdout}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    has("unplaced 40\n");
    has("agentline 44\n");
    has("metalong 4\n(36 lines omitted; --full prints them)");
    has("metaforty 39\n");
    assert!(!stdout.contains("metalong 40"), "{stdout}");
    let (stdout, _, _) = transcript("extras", "extras-toolcut", &["show", "12345678", "--tools"]);
    assert!(stdout.contains("toolline 4\n(36 lines omitted"), "{stdout}");

    let (stdout, _, _) = transcript("labels", "labels-full", &["show", "eeeeeeee", "--full"]);
    assert!(stdout.contains("body line 59"), "{stdout}");
    let (stdout, _, _) = transcript("labels", "labels-cut", &["show", "eeeeeeee"]);
    assert!(!stdout.contains("body line 59"), "{stdout}");
}

/// The rows the first fixtures left untested.
#[test]
fn transcript_the_remaining_rows_of_the_mapping_hold() {
    let (stdout, _, code) = transcript("extras", "extras-rows", &["show", "12345678", "--tools"]);
    assert_eq!(code, 0, "{stdout}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    // A line holding a tool result keeps its own text.
    has("owner 2026-02-01 10:00]\nwords beside a result");
    // Questions with no answers are a tool result, not the owner's answer.
    assert_eq!(stdout.matches("owner-answer").count(), 2, "{stdout}");
    has("options: A (the first) | B (the second)");
    has("answer: B");
    has("annotations:");
    has("my note");
    has("injected meta 2026-02-01 10:00]\na queued meta text");
    has("injected unknown 2026-02-01 10:00]\nan origin with no kind");
    has("# unrecognised attachment.origin.kind \"(none)\": 1");
    // A `local_command` line with no `commandRun` consumes nothing, and is reported where no tag
    // names a command: the `user` line before it is a command the harness wrote with no run.
    has("owner-command 2026-02-01 10:00]\n/foo\n");
    has("# unrecognised system local_command shape \"no commandRun\": 1");
    // A `local_command` whose parent is the agent's line drops no line.
    has("agent 2026-02-01 10:00]\nthe agent before a model switch");
    has("owner-command 2026-02-01 10:00]\n/model opus");
    has("# unrecognised user content item \"image2\": 1");
    has("injected meta 2026-02-01 10:00]\nnotes: Base directory for this skill: inside");
    has(&format!(
        "# unrecognised attachment.type \"dup_thing\": 2, first at {}:17",
        in_transcripts("-proj/12345678-0000-0000-0000-000000000009.jsonl")
    ));
    has("# files read: 1; harness versions: 2.1.310");
    assert_eq!(
        stdout.matches("# not JSON").count(),
        1,
        "a blank line is no line, and `[1, 2]` is no JSON object:\n{stdout}"
    );

    // A line no field places in a file whose one field is `isCompactSummary` is unlabelled; a line
    // with no parent key opens a session.
    let (stdout, _, _) = transcript("extras", "extras-nofallback", &["show", "23456789"]);
    assert!(
        stdout.contains("unlabelled 2026-02-02 10:00]\nplain words"),
        "{stdout}"
    );
    assert!(!stdout.contains("no parent key"), "{stdout}");
    let (stdout, _, _) = transcript("extras", "extras-list", &["list"]);
    assert!(stdout.contains("23456789#2 "), "{stdout}");

    // A message to a subagent from its dispatcher, through the harness, is injected.
    let (stdout, _, _) = transcript(
        "labels",
        "labels-followup",
        &["show", "eeeeeeee", "--subagents"],
    );
    assert!(
        stdout.contains("injected peer 2026-01-03 10:00]\na follow-up from the dispatcher"),
        "{stdout}"
    );

    // A line no row places is a gap, alone.
    let (stdout, _, _) = transcript("split", "split-gap", &["show", "bbbbbbbb"]);
    assert!(stdout.contains("# unlabelled lines: 1"), "{stdout}");
    assert!(stdout.contains("is a gap of this command"), "{stdout}");

    // A line of bytes that are no UTF-8 is a line that is no JSON, in either mode.
    let (stdout, _, code) = transcript("places", "places-utf8", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains(&format!("# not JSON: {}", in_transcripts("-wt/ffffffff"))),
        "{stdout}"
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

/// The kinds of line harness versions 2.1.310 to 2.1.316 added, each classed: an interrupt placed by
/// its `interruptedMessageId`, a refusal shown, the `/remote-control` echo and the metadata, status
/// and reminder lines ignored, so the header names none of them and asks for no report. The
/// fixture's last line is of the metadata type `session-owner`. Mutation checked: that type
/// removed from `KNOWN_METADATA_TYPES` names it in the header.
#[test]
fn transcript_the_kinds_of_later_harness_versions_are_classed() {
    let (stdout, stderr, code) =
        transcript("kinds", "kinds-show", &["show", "abcdef01", "--tools"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    has("owner-interrupt 2026-04-01 10:00]\n[Request interrupted by user]");
    has("injected model-refusal 2026-04-01 10:00]\nmodel refusal, category some_category");
    has("owner-command 2026-04-01 10:00]\n/remote-control\n");
    // The field places an interrupt only on a line no other field places.
    has("injected meta 2026-04-01 10:00]\na meta line that names an interrupt");
    has("injected model-refusal 2026-04-01 10:00]\nmodel refusal, category unknown");
    assert_eq!(stdout.matches("remote-control").count(), 1, "{stdout}");
    assert!(!stdout.contains("# unrecognised"), "{stdout}");
    assert!(!stdout.contains("# unlabelled"), "{stdout}");
    assert!(!stdout.contains("gap"), "{stdout}");

    // An interrupt with no id, from harness 2.1.316, is placed by its whole text, on a line no
    // field places.
    has("[L16 owner-interrupt 2026-04-01 10:00]\n[Request interrupted by user for tool use]");
    // A command the owner ran with `!`, and its output; a typed message that opens with the tag
    // stays the owner's message, since its field places it first.
    has("[L17 owner-shell 2026-04-01 10:00]\n<bash-input>git status</bash-input>");
    has("[L18 injected shell-output 2026-04-01 10:00]\n<bash-stdout>nothing to commit");
    has("[L19 owner 2026-04-01 10:00]\n<bash-input>pasted by the owner");
    // A shell command is the owner's act, so it is never cut, however long.
    has("shell line 45</bash-input>");

    // `--role` takes the shell command's role.
    let (stdout, _, code) = transcript(
        "kinds",
        "kinds-shell",
        &["search", "--role", "owner-shell", "."],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("abcdef01 L17 owner-shell"), "{stdout}");
    assert!(!stdout.contains("shell-output"), "{stdout}");

    // An interrupt and a shell command are the owner's acts, not lines the owner typed: the count
    // holds four messages.
    let (stdout, _, _) = transcript("kinds", "kinds-list", &["list"]);
    assert!(stdout.contains("owner 4 "), "{stdout}");
    let (stdout, _, code) = transcript(
        "kinds",
        "kinds-role",
        &["search", "--role", "owner-interrupt", "."],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("abcdef01 L5 owner-interrupt"), "{stdout}");

    // In a subagent file, the field places an interrupt before the row of the dispatcher's text.
    let (stdout, _, _) = transcript("kinds", "kinds-sub", &["show", "abcdef01", "--subagents"]);
    assert!(stdout.contains("[0000000k L1 dispatch"), "{stdout}");
    assert!(
        stdout.contains("[0000000k L2 owner-interrupt 2026-04-01 10:01]"),
        "{stdout}"
    );
    // A null id is no id: the line stays the dispatcher's.
    assert!(stdout.contains("[0000000k L3 dispatch"), "{stdout}");
    // An interrupt with no id is placed by its whole text before the dispatcher's row; a shell tag
    // in a subagent file places nothing.
    assert!(stdout.contains("[0000000k L4 owner-interrupt"), "{stdout}");
    assert!(stdout.contains("[0000000k L5 dispatch"), "{stdout}");
    // A fork's first line names the parent's line up to which it inherits its context, and is no
    // unrecognised type.
    // It is the fork's first entry, timed by the fork's first chain line, and the fork's copy of the
    // parent's call that dispatched it, with that call's result, is not shown again.
    let fork = stdout
        .split("# subagent abcdef01/0000000f")
        .nth(1)
        .and_then(|rest| rest.split_once('\n'))
        .map(|(_, body)| body)
        .expect("the fork's section");
    assert!(
        fork.starts_with(
            "[0000000f L1 injected fork-context 2026-04-01 10:02]\na fork: it inherits its \
             parent's context up to L12 (contextLength 12)\n"
        ),
        "{stdout}"
    );
    let (calls, _, _) = transcript(
        "kinds",
        "kinds-fork-calls",
        &["search", "--subagents", "--tool", "Agent", "."],
    );
    assert!(!calls.contains("0000000f"), "{calls}");
    assert!(
        stdout.contains("[0000000f L3 dispatch 2026-04-01 10:02]\nthe brief of fork f"),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "[0000000g L1 injected fork-context 2026-04-01 10:03]\na fork: it inherits its \
             parent's context up to the line \"no-such-uuid\", which the parent's file does not \
             hold (contextLength 12)"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("# lines skipped"), "{stdout}");
    assert!(!stdout.contains("# unrecognised"), "{stdout}");
    assert!(!stdout.contains("# unlabelled"), "{stdout}");

    // A `local_command` line with no `commandRun` is an echo only where a line that carries one
    // names it as its parent: two in a row are both commands, named by their tags.
    let (stdout, _, _) = transcript("kinds", "kinds-echoes", &["show", "abcdef02"]);
    assert!(stdout.contains("[L2 owner-command "), "{stdout}");
    assert!(stdout.contains("]\n/a\n"), "{stdout}");
    assert!(stdout.contains("]\n/b\n"), "{stdout}");
    assert!(!stdout.contains("no commandRun"), "{stdout}");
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

/// The claim: `--from-line` starts at the first kept line at that number or after it, the agent's
/// included; past the last kept line it prints the header and exits 1; with `--from` it is refused.
#[test]
fn transcript_show_starts_at_a_line_number() {
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-fromline",
        &["show", GAPS_SESSION, "--from-line", "4"],
    );
    assert_eq!(code, 0, "{stdout}");
    let body = &stdout[stdout.find("# session").expect("the session's title")..];
    assert!(
        body.lines()
            .nth(1)
            .is_some_and(|l| l.starts_with("[L4 agent ")),
        "{stdout}"
    );
    assert!(!body.contains("[L3 "), "{stdout}");
    assert!(body.contains("[L8 owner "), "{stdout}");
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-fromline-gap",
        &["show", GAPS_SESSION, "--from-line", "5"],
    );
    assert_eq!(code, 0, "{stdout}");
    let body = &stdout[stdout.find("# session").expect("the session's title")..];
    assert!(
        body.lines()
            .nth(1)
            .is_some_and(|l| l.starts_with("[L7 agent ")),
        "a tool line is not kept without --tools, so L7 is the first:\n{stdout}"
    );
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-fromline-past",
        &["show", GAPS_SESSION, "--from-line", "9"],
    );
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.starts_with("# files read"), "{stdout}");
    assert!(stdout.contains("is at L9 or after it"), "{stdout}");
    let (_, stderr, code) = transcript(
        "gaps",
        "gaps-fromline-both",
        &["show", GAPS_SESSION, "--from-line", "4", "--from", "start"],
    );
    assert_eq!(code, 2, "{stderr}");
}

/// The claim: `--from` matches only a line the owner typed, so words the agent wrote start nothing.
#[test]
fn transcript_from_matches_no_line_the_agent_wrote() {
    let (stdout, _, code) = transcript(
        "gaps",
        "gaps-from-agent",
        &[
            "show",
            GAPS_SESSION,
            "--from",
            "the work of the second branch",
        ],
    );
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.contains("no line the owner typed in"), "{stdout}");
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
/// `design@cli@exit-code-ladder`. Mutation checked: exit 0 in that copy.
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

/// The claim: the six values of the format classed on the measurement of 2026-11-30, the metadata
/// types `agent-name`, `custom-title`, `data-flow-records` and `derived-from` and the attachment
/// types `plan_mode_exit` and `pdf_reference`, are each known: a run of `show` over the session
/// that holds one, and of `list` over every session, names none of them in its header and asks for
/// no gap to be reported, per `design@transcript@transcript-format-tolerated-and-reported`.
/// Mutations checked in `path@transcript@src/inventory.rs`: each of the six removed from its known
/// set; each caught.
#[test]
fn transcript_the_six_values_classed_are_named_in_no_header() {
    let six = [
        "agent-name",
        "custom-title",
        "data-flow-records",
        "derived-from",
        "plan_mode_exit",
        "pdf_reference",
    ];
    let unnamed = |stdout: &str| {
        let header: Vec<&str> = stdout.lines().filter(|l| l.starts_with("# ")).collect();
        for value in six {
            assert!(
                !header.iter().any(|l| l.contains(value)),
                "{value} in the header: {stdout}"
            );
        }
        assert!(!stdout.contains("is a gap of this command"), "{stdout}");
    };
    let (stdout, stderr, code) = transcript("classed", "classed-list", &["list"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(
        stdout.lines().filter(|l| !l.starts_with('#')).count(),
        6,
        "{stdout}"
    );
    unnamed(&stdout);
    for (n, value) in (1..).zip(six) {
        let handle = format!("c{n}c{n}c{n}c{n}");
        let (stdout, stderr, code) =
            transcript("classed", &format!("classed-show-{n}"), &["show", &handle]);
        assert_eq!(code, 0, "{value}: {stdout}{stderr}");
        assert!(
            stdout.contains(&format!("the owner beside {value}")),
            "{stdout}"
        );
        unnamed(&stdout);
    }
}

/// The session of the tests of `--to` and `--to-line`, with one subagent file, written under
/// `projects/-p/` of a configuration directory: line 1 the owner's start, 2 the agent quoting the
/// end's words, 3 a tool call, 4 the owner's end, 5 the agent, 6 the owner's end again, 7 the agent.
fn to_session(tag: &str) -> (Sandbox, PathBuf) {
    let id = "e0e0e0e0-0000-0000-0000-000000000070";
    let line = |uuid: &str, parent: &str, kind: &str, rest: &str| {
        format!(
            r#"{{"type":"{kind}","uuid":"{uuid}","parentUuid":{parent},"sessionId":"{id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316",{rest}}}"#
        ) + "\n"
    };
    let owner = |uuid: &str, parent: &str, text: &str| {
        line(
            uuid,
            parent,
            "user",
            &format!(
                r#""origin":{{"kind":"human"}},"message":{{"role":"user","content":"{text}"}}"#
            ),
        )
    };
    let agent = |uuid: &str, parent: &str, text: &str| {
        line(
            uuid,
            parent,
            "assistant",
            &format!(
                r#""message":{{"role":"assistant","content":[{{"type":"text","text":"{text}"}}]}}"#
            ),
        )
    };
    let session = [
        owner("t1", "null", "the start words"),
        agent("t2", r#""t1""#, "the agent quotes the end words"),
        line(
            "t3",
            r#""t2""#,
            "assistant",
            r#""message":{"role":"assistant","content":[{"type":"tool_use","id":"u1","name":"Bash","input":{}}]}"#,
        ),
        owner("t4", r#""t3""#, "here are the end words"),
        agent("t5", r#""t4""#, "after the first end"),
        owner("t6", r#""t5""#, "the end words again"),
        agent("t7", r#""t6""#, "after the second end"),
    ]
    .concat();
    let subagent = format!(
        r#"{{"type":"user","uuid":"s1","parentUuid":null,"sessionId":"{id}","isSidechain":true,"timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"the subagent's brief"}}}}"#
    ) + "\n";
    transcript_config(
        tag,
        &[
            (&format!("projects/-p/{id}.jsonl"), &session),
            (
                &format!("projects/-p/{id}/subagents/agent-0000000b.jsonl"),
                &subagent,
            ),
        ],
    )
}

/// One `transcript show` of the session of `to_session`, its arguments after the handle.
fn show_to(tag: &str, args: &[&str]) -> (String, String, i32) {
    let (sandbox, config) = to_session(tag);
    let mut all = vec!["transcript", "show", "e0e0e0e0"];
    all.extend_from_slice(args);
    run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
}

/// The line numbers of the entries a text output of `show` prints, the subagents' included.
fn printed_lines(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with('['))
        .map(|l| l.split(' ').next().unwrap_or("").to_string())
        .collect()
}

/// The claim: `--to TEXT` ends after the first line the owner typed after the first line printed
/// that holds TEXT, and a line of another label holding TEXT, the agent's, does not end it; with
/// `--from` and the same words it ends at the next such line, not at the start. Mutations checked
/// in `end` of `path@transcript@src/command.rs`: `.skip(1)` removed, `e.label.owner_typed() &&`
/// removed, and `i + 2` made `i + 1` and `i + 3`; each caught.
#[test]
fn transcript_show_ends_after_the_owner_s_words() {
    let (stdout, stderr, code) = show_to("to-text", &["--to", "end words"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2", "[L4"], "{stdout}");
    let (stdout, stderr, code) = show_to("to-same", &["--from", "end words", "--to", "end words"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L4", "[L5", "[L6"], "{stdout}");
}

/// The claim: `--to-line N` ends after the last kept line numbered N or below, a line not kept
/// counting for nothing. Mutations checked in `end` of `path@transcript@src/command.rs`:
/// `e.line <= *line` made `e.line < *line`; caught.
#[test]
fn transcript_show_ends_at_a_line_number() {
    let (stdout, stderr, code) = show_to("to-line", &["--to-line", "4"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2", "[L4"], "{stdout}");
    let (stdout, stderr, code) = show_to("to-line-tool", &["--to-line", "3"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2"], "{stdout}");
    let (stdout, stderr, code) = show_to("to-line-tools", &["--to-line", "3", "--tools"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2", "[L3"], "{stdout}");
}

/// The claim: `--to` and `--to-line` together are refused with exit 2 while parsing. Mutation
/// checked in `TranscriptShowArgs` of `path@cli@src/cli/transcript.rs`: `conflicts_with =
/// "to_line"` removed; caught.
#[test]
fn transcript_show_refuses_both_ends() {
    let (stdout, stderr, code) = show_to("to-both", &["--to", "end words", "--to-line", "4"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    // Clap's own message, so the refusal is the parse's and not `cli::run`'s.
    assert!(
        stderr.contains("cannot be used with") && stderr.contains("--to-line"),
        "{stderr}"
    );
}

/// The claim: an end that reaches no line prints the header and the `no-line` message naming
/// `--to` or `--to-line`, in text and in `--json`, and exits 1. Mutation checked in `show` of
/// `path@transcript@src/command.rs`: the arm `None =>` of the end returning `ExitCode::SUCCESS`
/// after its message; caught.
#[test]
fn transcript_show_an_end_that_reaches_no_line_exits_1() {
    let (stdout, stderr, code) = show_to("to-none", &["--to", "nowhere"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.starts_with("# files read"), "{stdout}");
    assert!(
        stdout.contains("--to reaches no line: no line the owner typed in e0e0e0e0 after the first line printed contains \"nowhere\""),
        "{stdout}"
    );
    assert!(printed_lines(&stdout).is_empty(), "{stdout}");
    let (stdout, stderr, code) = show_to("to-line-none", &["--from-line", "4", "--to-line", "3"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.starts_with("# files read"), "{stdout}");
    assert!(stdout.contains("--to-line reaches no line"), "{stdout}");
    // The start itself holds the words, and is no end.
    let (stdout, _, code) = show_to(
        "to-start-only",
        &["--from", "end words again", "--to", "end words again"],
    );
    assert_eq!(code, 1, "{stdout}");
    let (stdout, stderr, code) = show_to("to-none-json", &["--to", "nowhere", "--json"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.lines().last().expect("a line");
    assert!(
        last.contains(r#""result":"no-line""#) && last.contains("--to reaches no line"),
        "{stdout}"
    );
}

/// The claim: under `--subagents`, each attached subagent's lines print after the session's end,
/// as they print after its last line without an end. A regression guard: the end is applied to
/// the session's entries before the subagents are read, so no one-site mutation of `end` reaches
/// them.
#[test]
fn transcript_show_prints_the_subagents_after_the_end() {
    let (stdout, stderr, code) = show_to("to-subagents", &["--to", "end words", "--subagents"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(
        printed_lines(&stdout),
        ["[L1", "[L2", "[L4", "[0000000b"],
        "{stdout}"
    );
    assert!(stdout.contains("the subagent's brief"), "{stdout}");
}

// ---- `show --redact` -------------------------------------------------------------------------
//
// Every run sets `HOME`, `XDG_CONFIG_HOME` and `APPDATA` to directories of its own, under its
// sandbox, a `klarch-` guard, so no test reads the machine's `redact.toml` or home; and `USER` and
// `USERNAME` to a name of its own.

/// The user name every run of `--redact` gives.
const REDACT_USER: &str = "klarchuser";

/// The session every fixture of `--redact` writes.
const REDACT_ID: &str = "d0d0d0d0-0000-0000-0000-000000000080";

/// A text as it sits inside a JSON string.
fn json_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// A path spelled as the transcript writes it, with no verbatim prefix.
fn spelled(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}

/// The harness's encoded form of a path: each character that is no ASCII letter or digit as `-`.
fn encoded(path: &str) -> String {
    path.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// The machine's hostname, as the `hostname` command prints it.
fn machine_hostname() -> String {
    let out = Command::new("hostname").output().expect("hostname runs");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A copy of the mock `core` with a transcript directory, a home and a configuration directory of
/// its own, outside the copy.
struct Redacting {
    sandbox: Sandbox,
    config: PathBuf,
    home: PathBuf,
    xdg: PathBuf,
    appdata: PathBuf,
}

impl Redacting {
    fn new(tag: &str) -> Redacting {
        let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
        let config = sandbox.outside("config");
        let home = sandbox.outside("home");
        let xdg = sandbox.outside("xdg");
        let appdata = sandbox.outside("appdata");
        for dir in [&config, &home, &xdg, &appdata] {
            std::fs::create_dir_all(dir).expect("a directory");
        }
        Redacting {
            sandbox,
            config,
            home,
            xdg,
            appdata,
        }
    }

    /// The home, as `HOME` names it.
    fn home(&self) -> String {
        spelled(&self.home)
    }

    /// Write `text` at `rel` under the transcript directory, `{{root}}` and `{{home}}` replaced by
    /// the copy's root and the home, each in the text of a JSON string.
    fn write(&self, rel: &str, text: &str) {
        let path = self.config.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        let text = text
            .replace("{{root}}", &harness_root(&self.sandbox))
            .replace("{{home}}", &json_text(&self.home()));
        std::fs::write(path, text).expect("a file");
    }

    /// The session `REDACT_ID` under `projects/<dir>/`, one owner's line per text, the texts in
    /// JSON's escapes already, `{{root}}` and `{{home}}` replaced.
    fn session(&self, dir: &str, texts: &[&str]) {
        let mut lines = String::new();
        let mut parent = "null".to_string();
        for (n, text) in (1..).zip(texts) {
            lines += &format!(
                r#"{{"type":"user","uuid":"r{n}","parentUuid":{parent},"sessionId":"{REDACT_ID}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","origin":{{"kind":"human"}},"message":{{"role":"user","content":"{text}"}}}}"#
            );
            lines.push('\n');
            parent = format!("\"r{n}\"");
        }
        self.write(&format!("projects/{dir}/{REDACT_ID}.jsonl"), &lines);
    }

    /// `redact.toml`, where `XDG_CONFIG_HOME` and `APPDATA` each name it.
    fn redact_toml(&self, text: &str) {
        for base in [&self.xdg, &self.appdata] {
            let dir = base.join("knowledge-architect");
            std::fs::create_dir_all(&dir).expect("a directory");
            std::fs::write(dir.join("redact.toml"), text).expect("the file");
        }
    }

    /// One `transcript show d0d0d0d0` with `args`, from `dir`.
    fn show_in(&self, dir: &Path, args: &[&str]) -> (String, String, i32) {
        let mut all = vec!["transcript", "show", "d0d0d0d0"];
        all.extend_from_slice(args);
        run_with_env(
            dir,
            &all,
            &[
                ("CLAUDE_CONFIG_DIR", &self.config),
                ("HOME", &self.home),
                ("USERPROFILE", &self.home),
                ("XDG_CONFIG_HOME", &self.xdg),
                ("APPDATA", &self.appdata),
                ("USER", Path::new(REDACT_USER)),
                ("USERNAME", Path::new(REDACT_USER)),
            ],
        )
    }

    fn show(&self, args: &[&str]) -> (String, String, i32) {
        self.show_in(&self.sandbox.dir, args)
    }
}

/// The counts line of `--redact` with these counts, in the order of the rows.
fn counts_line(counts: [usize; 8]) -> String {
    let rows = [
        "project",
        "outside the project",
        "home",
        "other homes",
        "user",
        "host",
        "email",
        "terms",
    ];
    let named: Vec<String> = rows
        .iter()
        .zip(counts)
        .map(|(row, n)| format!("{row} {n}"))
        .collect();
    format!("# redacted: {}", named.join(", "))
}

/// The claim: each row of the mapping, over a line holding its input, prints its placeholder and
/// counts it, and the counts line is the last line; the hostname is the one the binary reads, a
/// system path is kept without the opt-in, the user name in prose is kept, and the checker's
/// references are no addresses. Mutations checked in `path@transcript@src/redact.rs`, with
/// `--build "cargo build -p knowledge-architect --bin klarch"`: in `Redaction::text`, the call of
/// `prefix` over the plain roots removed, and over the plain homes, and the hosts' loop made to run
/// over none; in `Redaction::from_env`, the user read from `USER` made `None`; and in `show` of
/// `path@transcript@src/command.rs`, the last `counts(r, args.json);` removed; each caught.
#[test]
fn transcript_redact_prints_each_row_s_placeholder_and_counts_it() {
    let host = machine_hostname();
    let r = Redacting::new("redact-rows");
    let host_line = format!("host {host} here");
    r.session(
        "-p",
        &[
            "root {{root}}/src/a.rs",
            "home {{home}}/notes.txt",
            "other /home/someone/x",
            "tmp /tmp/klarchuser/y and klarchuser in prose",
            &host_line,
            "mail a.person@example.org",
            "secret Klarch-Term",
            "system /usr/bin/grep",
            "refs `path@agent-skills@CLAUDE.md` and `skill@knowledge-architect-design`",
        ],
    );
    r.redact_toml("terms = [\"klarch-term\"]\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "root <project>/src/a.rs",
        "home ~/notes.txt",
        "other <home>/x",
        "tmp /tmp/<user>/y and klarchuser in prose",
        "host <host> here",
        "mail <email>",
        "secret <redacted>",
        "system /usr/bin/grep",
        "refs `path@agent-skills@CLAUDE.md` and `skill@knowledge-architect-design`",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
    assert!(!stdout.contains(&host), "{host}:\n{stdout}");
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([1, 0, 1, 1, 1, 1, 1, 1]).as_str()),
        "{stdout}"
    );
}

/// The claim: under the opt-in, a system path, a path under the home directory and another user's
/// home each print `<outside the project>`, counted under that row alone, while `/clear` and a lone
/// `/` print unchanged and a path under the project prints `<project>`. The rule's logic carries
/// its mutations in the unit test `the_opt_in_writes_every_path_outside_the_project` of
/// `path@transcript@src/redact.rs`; this test is a regression guard of the file's key reaching it.
#[test]
fn transcript_redact_the_opt_in_writes_the_paths_outside_the_project() {
    let r = Redacting::new("redact-outside");
    r.session(
        "-p",
        &[
            "a /usr/bin/grep",
            "b {{home}}/x/y",
            "c /home/someone/x",
            "d /clear",
            "e a lone / here",
            "f {{root}}/src/a.rs",
        ],
    );
    r.redact_toml("paths-outside-project = true\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "a <outside the project>",
        "b <outside the project>",
        "c <outside the project>",
        "d /clear",
        "e a lone / here",
        "f <project>/src/a.rs",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([1, 3, 0, 0, 0, 0, 0, 0]).as_str()),
        "{stdout}"
    );
}

/// The claim: a home reached by a symbolic link, made by `link_dir`, is matched as written and as
/// the directory it reaches, and in its encoded form, the `-` after it kept; the root is matched in
/// its encoded form. Mutation checked in `spellings` of `path@transcript@src/redact.rs`:
/// `path.canonicalize().ok()` made `None`; caught. The binary is handed the project's root as the
/// working directory's physical path, so a root reached by a link is tested in the unit test
/// `a_link_s_target_is_matched_too`.
#[test]
fn transcript_redact_a_home_through_a_link_and_the_encoded_forms() {
    let r = Redacting::new("redact-link");
    let real = r.sandbox.outside("realhome");
    std::fs::create_dir_all(&real).expect("a directory");
    std::fs::remove_dir(&r.home).expect("the home's place is empty");
    link_dir(&real, &r.home);
    let reached = spelled(&real.canonicalize().expect("it exists"));
    let root = spelled(&r.sandbox.dir.canonicalize().expect("it exists"));
    let reached_line = format!("reached {}/a", json_text(&reached));
    let encoded_home = format!("enc projects/{}-dev-other/x", encoded(&reached));
    let encoded_root = format!("encroot projects/{}/x", encoded(&root));
    r.session(
        "-p",
        &[
            "written {{home}}/b",
            &reached_line,
            &encoded_home,
            &encoded_root,
        ],
    );
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "written ~/b",
        "reached ~/a",
        "enc projects/~-dev-other/x",
        "encroot projects/<project>/x",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
}

/// The claim: from a linked worktree, the main checkout's root prints `<project>`, with and
/// without `--all-projects`. Mutation checked in `show` of `path@transcript@src/command.rs`:
/// `roots.extend(knowledge_architect_git::main_worktree_path(root));` removed; caught.
#[test]
fn transcript_redact_the_main_checkout_s_root_is_the_project() {
    let r = Redacting::new("redact-worktree");
    r.sandbox.git(&["commit", "-q", "-m", "the mock"]);
    r.sandbox
        .git(&["worktree", "add", "-q", "--detach", "linked"]);
    r.session("-p", &["main {{root}}/src"]);
    let worktree = r.sandbox.path("linked");
    for args in [&["--redact"][..], &["--redact", "--all-projects"][..]] {
        let (stdout, stderr, code) = r.show_in(&worktree, args);
        assert_eq!(code, 0, "{args:?}: {stdout}{stderr}");
        assert!(
            stdout.lines().any(|l| l == "main <project>/src"),
            "{args:?}: {stdout}"
        );
    }
}

/// The claim: `--from TEXT` and `--to TEXT` find a line by words the redaction replaces. A
/// regression guard: `start` and `end` read the entries, which the redaction never changes, so no
/// one-site mutation makes them read the redacted text.
#[test]
fn transcript_redact_from_and_to_match_the_raw_text() {
    let r = Redacting::new("redact-from-to");
    r.session(
        "-p",
        &[
            "before",
            "start at {{home}}/begin",
            "middle",
            "end at {{home}}/stop",
            "after",
        ],
    );
    let home = r.home();
    let from = format!("{home}/begin");
    let to = format!("{home}/stop");
    let (stdout, stderr, code) = r.show(&["--redact", "--from", &from, "--to", &to]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L2", "[L3", "[L4"], "{stdout}");
    assert!(
        stdout.contains("start at ~/begin") && stdout.contains("end at ~/stop"),
        "{stdout}"
    );
}

/// The claim: a missing `redact.toml` reads as no terms and no opt-in, a regression guard; a key
/// the binary does not know prints a header line naming it, before the request to report what the
/// header does not recognise, and the run goes on. Mutation checked in `header` of
/// `path@transcript@src/command.rs`: `- usize::from(inventory.has_gap())` removed, the line then
/// after the request; caught.
#[test]
fn transcript_redact_a_missing_file_and_an_unknown_key() {
    let r = Redacting::new("redact-missing");
    r.session("-p", &["secret Klarch-Term at /usr/bin/grep"]);
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("secret Klarch-Term at /usr/bin/grep"),
        "{stdout}"
    );
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([0; 8]).as_str()),
        "{stdout}"
    );

    let r = Redacting::new("redact-unknown-key");
    r.session("-p", &["words"]);
    let session = r.config.join(format!("projects/-p/{REDACT_ID}.jsonl"));
    let mut text = std::fs::read_to_string(&session).expect("the session");
    text += r#"{"type":"mystery"}"#;
    text.push('\n');
    std::fs::write(&session, text).expect("the session");
    r.redact_toml("later-key = 1\nterms = [\"words\"]\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let header: Vec<&str> = stdout.lines().take_while(|l| l.starts_with("# ")).collect();
    let n = header.len();
    assert!(n >= 3, "{stdout}");
    assert_eq!(
        header[n - 3],
        "# redact.toml: the key \"later-key\" is ignored by this version of the binary",
        "{stdout}"
    );
    assert!(
        header[n - 2].contains("is a gap of this command"),
        "{stdout}"
    );
    assert!(header[n - 1].starts_with("# session "), "{stdout}");
    assert!(stdout.contains("\n<redacted>\n"), "{stdout}");
}

/// The claim: a `redact.toml` that is no TOML, a key of the wrong type, an empty term and a term of
/// whitespace alone each exit 2 naming the problem, with nothing on stdout; so do `HOME` unset and
/// empty, naming it. The refusals' logic carries its mutations in the unit test
/// `the_file_takes_its_keys_and_refuses_what_it_cannot_read`; this test is a regression guard of
/// the refusal coming before any output, the redaction being built first in `show`.
#[test]
fn transcript_redact_refuses_what_it_cannot_read_before_any_output() {
    let r = Redacting::new("redact-refused");
    r.session("-p", &["words"]);
    for (text, says) in [
        ("terms = [", "no valid TOML"),
        ("terms = 1", "`terms` is a list of strings"),
        ("terms = [\"\"]", "empty or whitespace alone"),
        ("terms = [\"  \"]", "empty or whitespace alone"),
    ] {
        r.redact_toml(text);
        let (stdout, stderr, code) = r.show(&["--redact"]);
        assert_eq!(code, 2, "{text}: {stdout}{stderr}");
        assert!(stdout.is_empty(), "{text}: {stdout}");
        assert!(stderr.contains(says), "{text}: {stderr}");
    }
    std::fs::remove_dir_all(r.xdg.join("knowledge-architect")).expect("the file's directory");
    std::fs::remove_dir_all(r.appdata.join("knowledge-architect")).expect("the file's directory");
    let run = |home: Option<&Path>| {
        let mut command = Command::new(klarch());
        command
            .args(["transcript", "show", "d0d0d0d0", "--redact"])
            .current_dir(&r.sandbox.dir)
            .env("CLAUDE_CONFIG_DIR", &r.config)
            .env("XDG_CONFIG_HOME", &r.xdg)
            .env("APPDATA", &r.appdata)
            .env_remove("USERPROFILE");
        match home {
            Some(home) => command.env("HOME", home),
            None => command.env_remove("HOME"),
        };
        let out = command.output().expect("the binary runs");
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap_or(-1),
        )
    };
    for home in [None, Some(Path::new(""))] {
        let (stdout, stderr, code) = run(home);
        assert_eq!(code, 2, "{home:?}: {stdout}{stderr}");
        assert!(stdout.is_empty(), "{home:?}: {stdout}");
        assert!(
            stderr.contains("HOME")
                && stderr.contains(" set, so the home directory cannot be redacted"),
            "{home:?}: {stderr}"
        );
    }
}

/// The golden outputs of `show` over the case `labels`, taken with the binary before `--redact`
/// existed, with the paths of the transcript directory spelled with the system's separator.
fn golden(name: &str, json: bool) -> String {
    let text = std::fs::read_to_string(transcript_dir().join("tests/golden").join(name))
        .expect("a golden output");
    let separator = if json {
        std::path::MAIN_SEPARATOR_STR.replace('\\', "\\\\")
    } else {
        std::path::MAIN_SEPARATOR_STR.to_string()
    };
    [
        "-proj/eeeeeeee-0000-0000-0000-000000000005/subagents/workflows/wf_1/agent-f00dcafe0002.jsonl",
        "-proj/eeeeeeee-0000-0000-0000-000000000005/subagents/agent-f00dcafe0001.jsonl",
        "-proj/eeeeeeee-0000-0000-0000-000000000005.jsonl",
    ]
    .iter()
    .fold(text, |text, path| {
        text.replace(path, &path.replace('/', &separator))
    })
}

/// The claim: without `--redact`, the output of `show` over a fixture is byte for byte what it was
/// before `--redact` existed, in text, with the subagents and the tools, in `--json` and with
/// `--full`. Mutation checked in `emit` of `path@transcript@src/command.rs`: the arm `None =>`
/// printing a space after the line; caught.
#[test]
fn transcript_without_redact_show_prints_what_it_printed() {
    for (n, (args, name, json)) in [
        (&[][..], "show-labels.txt", false),
        (
            &["--subagents", "--tools"][..],
            "show-labels-subagents-tools.txt",
            false,
        ),
        (
            &["--subagents", "--tools", "--json"][..],
            "show-labels-subagents-tools-json.txt",
            true,
        ),
        (&["--full"][..], "show-labels-full.txt", false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut all = vec!["show", "eeeeeeee"];
        all.extend_from_slice(args);
        let (stdout, stderr, _) = transcript("labels", &format!("golden-{n}"), &all);
        assert_eq!(stdout, golden(name, json), "{args:?}: {stderr}");
    }
}

/// The claim: the whole output of `show --redact --subagents`, over a fixture whose header, lines,
/// subagent's name and session's file name all hold the home directory, holds it nowhere, in text
/// and in `--json`, plain and encoded; in `--json`, a Windows home with escaped backslashes is
/// replaced; the counts line is the last line in text, and the last object, one key per row, in
/// `--json`. Mutations checked in `path@transcript@src/command.rs`: in `header`, `emit(r, &text)`
/// made `outln!("{text}")`; in `print_entry`, `emit(r, &e.text)` made `outln!("{}", e.text)`; in
/// `show`, the subagent's title `emit(r, &title)` made `outln!("{title}")`, and the session's
/// title the same; in `emit_value`, the redaction removed; each caught.
#[test]
fn transcript_redact_holds_the_home_nowhere_in_the_whole_output() {
    let r = Redacting::new("redact-whole");
    let dir = format!("{}-proj", encoded(&r.home()));
    let id = REDACT_ID;
    let chain = |uuid: &str, parent: &str, rest: &str| {
        format!(
            r#"{{"uuid":"{uuid}","parentUuid":{parent},"sessionId":"{id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316",{rest}}}"#
        ) + "\n"
    };
    let session = [
        chain(
            "w1",
            "null",
            r#""type":"user","origin":{"kind":"human"},"message":{"role":"user","content":"see {{home}}/a and C:\\Users\\someone\\notes"}"#,
        ),
        chain(
            "w2",
            r#""w1""#,
            r#""type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"wrote {{home}}/b"},{"type":"tool_use","id":"u1","name":"Agent","input":{}}]}"#,
        ),
        chain(
            "w3",
            r#""w2""#,
            r#""type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u1","content":"head\n... (truncated 10 chars, full result in {{home}}/t.output)"}]},"toolUseResult":{}"#,
        ),
    ]
    .concat();
    r.write(&format!("projects/{dir}/{id}.jsonl"), &session);
    r.write(
        &format!("projects/{dir}/{id}/subagents/agent-0000000c.jsonl"),
        &(format!(
            r#"{{"type":"user","uuid":"s1","parentUuid":null,"sessionId":"{id}","isSidechain":true,"timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"the brief at {{{{home}}}}/c"}}}}"#
        ) + "\n"),
    );
    r.write(
        &format!("projects/{dir}/{id}/subagents/agent-0000000c.meta.json"),
        r#"{"agentType": "general-purpose", "description": "reads {{home}}/d", "toolUseId": "u1"}"#,
    );
    let home = r.home();
    let canonical = spelled(&r.home.canonicalize().expect("it exists"));
    let forbidden = [
        home.clone(),
        canonical.clone(),
        encoded(&home),
        encoded(&canonical),
        json_text(&home),
        json_text(&canonical),
        "someone".to_string(),
    ];
    let (raw, _, _) = r.show(&["--subagents", "--tools"]);
    assert!(
        raw.contains(&home) && raw.contains(&encoded(&home)),
        "the fixture holds the home:\n{raw}"
    );
    assert!(raw.contains("# cut by the harness"), "{raw}");
    assert!(raw.contains("# subagent "), "{raw}");
    let (stdout, stderr, code) = r.show(&["--redact", "--subagents", "--tools"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for f in &forbidden {
        assert!(!stdout.contains(f.as_str()), "{f}:\n{stdout}");
    }
    assert!(
        stdout.contains("the whole in ~/t.output") && stdout.contains("reads ~/d"),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("# redacted: project 0, outside the project 0, home ")),
        "{stdout}"
    );
    let (stdout, stderr, code) = r.show(&["--redact", "--subagents", "--tools", "--json"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for f in &forbidden {
        assert!(!stdout.contains(f.as_str()), "{f}:\n{stdout}");
    }
    assert!(stdout.contains(r#"<home>\\notes"#), "{stdout}");
    let last = stdout.lines().last().expect("a line");
    assert!(last.starts_with(r#"{"redacted":{"#), "{stdout}");
    assert_eq!(last.matches(':').count(), 9, "one key per row: {last}");
}

/// The claim: the counts line is the last line after a `no-line` message, and after a
/// `no-session` one, the message just before it. Mutations checked in
/// `path@transcript@src/command.rs`: `counts(r, json);` removed from `no_line`, and
/// `counts(r, args.json);` removed after the `no-session` message in `show`; each caught.
#[test]
fn transcript_redact_counts_after_a_refusal_message() {
    let r = Redacting::new("redact-no-line");
    r.session("-p", &["words"]);
    let (stdout, stderr, code) = r.show(&["--redact", "--from", "nowhere"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines.last(),
        Some(&counts_line([0; 8]).as_str()),
        "{stdout}"
    );
    assert!(
        lines[lines.len() - 2].starts_with("no line the owner typed"),
        "{stdout}"
    );
    let all = ["transcript", "show", "ffffffff", "--redact"];
    let (stdout, stderr, code) = run_with_env(
        &r.sandbox.dir,
        &all,
        &[
            ("CLAUDE_CONFIG_DIR", &r.config),
            ("HOME", &r.home),
            ("XDG_CONFIG_HOME", &r.xdg),
            ("APPDATA", &r.appdata),
        ],
    );
    assert_eq!(code, 1, "{stdout}{stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines.last(),
        Some(&counts_line([0; 8]).as_str()),
        "{stdout}"
    );
    assert!(
        lines[lines.len() - 2].starts_with("no session is named"),
        "{stdout}"
    );
}
