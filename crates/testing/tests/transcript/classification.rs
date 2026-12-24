use super::*;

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

/// The claim: `show --subagents` prints a subagent's tool calls and results under `--tools` alone,
/// as it does the session's own.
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

/// Only one of two identical messages is attributable owner input.
#[test]
fn summary_is_not_owner_input() {
    let owner = transcript_line("a", "aaaaaaaa", "the chosen direction");
    let summary = transcript_line("b", "aaaaaaaa", "the chosen direction")
        .replace(r#""parentUuid":null"#, r#""parentUuid":"a""#)
        .replace(r#""origin":{"kind":"human"}"#, r#""isCompactSummary":true"#);
    let (sandbox, config) = transcript_config(
        "summary-owner",
        &[("projects/-p/s.jsonl", &(owner + &summary))],
    );
    let (out, err, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "search", "chosen", "--role", "owner"],
        &[("CLAUDE_CONFIG_DIR", &config)],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.matches("the chosen direction").count(), 1, "{out}");
    assert!(out.contains("L1 owner"), "{out}");
}

/// The claim: `--conversation` leaves out the texts the harness or another agent inserted, in the
/// session and in its subagents, and counts them. It keeps the owner's answers and queued words, a
/// subagent's assignment, and every line whose author the reader could not place.
#[test]
fn transcript_show_conversation_leaves_out_what_was_inserted_and_counts_it() {
    let args = ["show", "eeeeeeee", "--subagents", "--conversation"];
    let (stdout, _, code) = transcript("labels", "conversation", &args);
    assert_eq!(code, 0, "{stdout}");
    for kept in [
        "[L1 owner ",
        "[L2 agent ",
        "[L4 owner-answer ",
        "[L9 injected unknown ",
        "[L10 unlabelled ",
        "[L12 owner-queued ",
        "[f00dcafe L1 dispatch ",
        "[f00dcafe L2 agent ",
    ] {
        assert!(stdout.contains(kept), "{kept} is missing:\n{stdout}");
    }
    for inserted in ["skill", "meta", "peer", "task-notification"] {
        assert!(
            !stdout.contains(&format!(" injected {inserted} 2026")),
            "{inserted} was printed:\n{stdout}"
        );
    }
    let counts = "# left out by --conversation: injected meta 2, injected peer 3, \
                  injected skill 1, injected task-notification 1, tool 3";
    assert!(stdout.lines().any(|l| l == counts), "{stdout}");

    let (stdout, _, _) = transcript(
        "labels",
        "conversation-json",
        &[&args[..], &["--json"]].concat(),
    );
    let last: serde_json::Value =
        serde_json::from_str(stdout.lines().last().expect("a line")).expect("JSON");
    assert_eq!(last["left_out"]["injected peer"], 3, "{stdout}");

    // The count follows what was asked for: tools shown, or a range of lines.
    let own = &["show", "eeeeeeee", "--conversation"][..];
    for (tag, more, counts) in [
        (
            "tools",
            &["--tools"][..],
            "injected meta 1, injected peer 2, injected skill 1, injected task-notification 1",
        ),
        (
            "range",
            &["--from-line", "6", "--to-line", "7"][..],
            "injected meta 1, injected peer 1",
        ),
    ] {
        let (stdout, _, _) = transcript(
            "labels",
            &format!("conversation-{tag}"),
            &[own, more].concat(),
        );
        let line = format!("# left out by --conversation: {counts}");
        assert!(stdout.lines().any(|l| l == line), "{tag}: {stdout}");
    }

    // Without the option nothing is left out unsaid.
    let (stdout, _, _) = transcript("labels", "conversation-off", &args[..3]);
    assert!(!stdout.contains("# left out"), "{stdout}");
    assert!(stdout.contains("[L7 injected peer "), "{stdout}");
}

/// An agent opens by the name `search` prints. Its lines are numbered in its own file, and the
/// bounds follow them. Before, a reader had to print every agent of the session.
#[test]
fn an_agent_opens_by_the_name_search_prints() {
    let (stdout, _, code) = transcript("labels", "agent-one", &["show", "eeeeeeee/f00dcafe0001"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.contains("# subagent eeeeeeee/f00dcafe: "),
        "{stdout}"
    );
    assert!(stdout.contains("[f00dcafe L2 agent "), "{stdout}");
    assert!(
        !stdout.contains("[L1 owner") && !stdout.contains("[Workflow harness"),
        "{stdout}"
    );
    let range = ["show", "eeeeeeee/f00dcafe0001", "--from-line", "2"];
    let (stdout, _, _) = transcript("labels", "agent-range", &range);
    assert_eq!(
        printed_lines(&stdout).first().map(String::as_str),
        Some("[f00dcafe")
    );
    assert!(!stdout.contains(" L1 "), "{stdout}");

    // Two agents of the fixture share the short form, so the answer gives their whole ids.
    let (stdout, _, code) = transcript("labels", "agent-two", &["show", "eeeeeeee/f00dcafe"]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("names 2 agents: f00dcafe0001, f00dcafe0002"),
        "{stdout}"
    );
    let (stdout, _, code) = transcript("labels", "agent-none", &["show", "eeeeeeee/zz"]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("in session eeeeeeee, no agent is named \"zz\""),
        "{stdout}"
    );
    let both = ["show", "eeeeeeee/f00dcafe0001", "--subagents"];
    let (stdout, stderr, code) = transcript("labels", "agent-both", &both);
    assert_eq!((code, stdout.as_str()), (2, ""), "{stderr}");
}
