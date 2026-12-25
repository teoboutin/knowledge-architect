//! Which lines `search` and `show` select by their label.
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

/// `--from` includes the line that it names. The count of the owner's messages includes those typed
/// while the agent worked. `search` reads subagents only with `--subagents`, and `--tool` keeps
/// tool lines alone.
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

/// `--role tool` finds the tool lines without `--tools`.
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

/// A subagent's tool calls and results are printed only with `--tools`, as those of the session
/// are.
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

/// A compaction can repeat the owner's words in its summary. Only the original is the owner's.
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

/// `--conversation` leaves out the texts that the harness or another agent inserted, in subagents
/// too, and counts them. It keeps the owner's answers and queued words, the assignment of a
/// subagent, and every line whose author is unknown, since that could be the owner.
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

/// An agent opens by the name that `search` prints. Its lines are numbered in its own file, and the
/// bounds go by those numbers.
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

/// Someone who quotes a ruling has to see that the owner accepted a suggestion or replaced the
/// message. The label stays `owner`, so that `--role owner` still finds these lines. The compaction
/// has no parent, so no line after it leads back to the first messages. That alone replaces none of
/// them, and neither does another agent's message with the same parent.
#[test]
fn an_accepted_suggestion_and_a_replaced_message_are_marked() {
    let id = "ababab12-0000-0000-0000-000000000071";
    let line = |uuid: &str, parent: &str, rest: &str| {
        format!(
            r#"{{"type":"user","uuid":"{uuid}","parentUuid":"{parent}","sessionId":"{id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.346",{rest}}}"#
        ) + "\n"
    };
    let from = |kind: &str, text: &str| {
        format!(r#""origin":{{"kind":"{kind}"}},"message":{{"role":"user","content":"{text}"}}"#)
    };
    let suggested = format!(
        r#""promptSource":"suggestion_accepted",{}"#,
        from("human", "said fifth")
    );
    let session = [
        transcript_line("m1", id, "said first"),
        line("m2", "m1", &from("human", "said second")),
        line("m3", "m1", &from("human", "said third")),
        line("m4", "m3", &from("human", "said fourth")),
        line("m5", "m3", &from("peer", "said by a peer")),
        line("m6", "m4", &suggested),
        line("c1", "m6", r#""subtype":"compact_boundary""#)
            .replace(r#""type":"user""#, r#""type":"system""#)
            .replace(r#""parentUuid":"m6""#, r#""parentUuid":null"#),
        line("m7", "c1", &from("human", "said last")),
    ]
    .concat();
    let path = format!("projects/-p/{id}.jsonl");
    let (sandbox, config) = transcript_config("owner-notes", &[(&path, &session)]);
    let run = |args: &[&str]| {
        let mut all = vec!["transcript"];
        all.extend_from_slice(args);
        run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)]).0
    };
    let search = ["search", "said", "--role", "owner"];
    let stdout = run(&search);
    let rows: Vec<&str> = stdout.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(
        rows,
        [
            "ababab12 L1 owner  said first",
            "ababab12 L2 owner (replaced by L3)  said second",
            "ababab12 L3 owner  said third",
            "ababab12 L4 owner  said fourth",
            "ababab12 L6 owner (accepted suggestion)  said fifth",
            "ababab12 L8 owner  said last",
        ]
    );
    let shown = run(&["show", "ababab12"]);
    assert!(
        shown.contains("[L2 owner (replaced by L3) 2026-03-01 10:00]\nsaid second"),
        "{shown}"
    );
    let json = run(&["search", "said fifth", "--json"]);
    let row = json.lines().last().expect("a row");
    let row: serde_json::Value = serde_json::from_str(row).expect("JSON");
    assert_eq!(row["label"], "owner");
    assert_eq!(row["owner_note"], "accepted suggestion");
}
