use super::*;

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

/// The claim: `--to TEXT` matches its words as `--from` does, whitespace folded, so a tab between
/// the words of the owner's line ends it; and a line the owner queued is a line the owner typed,
/// which ends it too. Mutations checked in `end` of `path@transcript@src/command.rs`:
/// `contains_words(&e.text, text)` made `e.text.contains(text.as_str())`, and
/// `e.label.owner_typed()` made `matches!(e.label, Label::Owner)`; each caught.
#[test]
fn transcript_show_ends_at_folded_words_and_at_a_queued_line() {
    let id = "e1e1e1e1-0000-0000-0000-000000000071";
    let line = |uuid: &str, parent: &str, rest: &str| {
        format!(
            r#"{{"uuid":"{uuid}","parentUuid":{parent},"sessionId":"{id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316",{rest}}}"#
        ) + "\n"
    };
    let owner = |text: &str| {
        format!(
            r#""type":"user","origin":{{"kind":"human"}},"message":{{"role":"user","content":"{text}"}}"#
        )
    };
    let session = [
        line("q1", "null", &owner("the start")),
        line("q2", r#""q1""#, &owner("end\\twords here")),
        line(
            "q3",
            r#""q2""#,
            r#""type":"attachment","attachment":{"type":"queued_command","prompt":"queued stop words","origin":{"kind":"human"}}"#,
        ),
        line("q4", r#""q3""#, &owner("after")),
    ]
    .concat();
    let (sandbox, config) = transcript_config(
        "to-folded",
        &[(&format!("projects/-p/{id}.jsonl"), &session)],
    );
    let show = |args: &[&str]| {
        let mut all = vec!["transcript", "show", "e1e1e1e1"];
        all.extend_from_slice(args);
        run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
    };
    let (stdout, stderr, code) = show(&["--to", "end words"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2"], "{stdout}");
    let (stdout, stderr, code) = show(&["--to", "queued stop"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L1", "[L2", "[L3"], "{stdout}");
    assert!(stdout.contains("owner-queued"), "{stdout}");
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
/// `--to` or `--to-line` and what it looked for, in text and in `--json`, and exits 1. Mutations
/// checked in `show` of `path@transcript@src/command.rs`: the arm `None =>` of the end returning
/// `ExitCode::SUCCESS` after its message, and the `--to-line` message's `or before it` made
/// `or after it`; each caught.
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
    assert!(
        stdout.contains(
            "--to-line reaches no line: no line e0e0e0e0 keeps from the first line printed is at L3 or before it"
        ),
        "{stdout}"
    );
    let (stdout, stderr, code) = show_to(
        "to-line-none-json",
        &["--from-line", "4", "--to-line", "3", "--json"],
    );
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.lines().last().expect("a line");
    assert!(
        last.contains(r#""result":"no-line""#)
            && last.contains("--to-line reaches no line: no line e0e0e0e0 keeps from the first line printed is at L3 or before it"),
        "{stdout}"
    );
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
