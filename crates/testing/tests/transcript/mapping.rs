use super::*;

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

/// The claim: the values of the format classed on a measurement, the metadata types
/// `agent-name`, `custom-title`, `data-flow-records` and `derived-from` and the attachment types
/// `plan_mode_exit` and `pdf_reference`, measured on 2026-11-30, and the metadata types
/// `api-request-route` and `data-flow-incomplete`, measured on 2026-12-05, and the attachment
/// types `dynamic_skill`, `workflow_size_guideline_change` and `session_cron_carry` and the
/// metadata types `relocated` and `worktree-state`, measured on 2026-12-07, are each known: a run
/// of `show` over the session that holds one, and of `list` over every session, names none of them
/// in its header and asks for no gap to be reported, per
/// `design@transcript@transcript-format-tolerated-and-reported`. Mutations checked in
/// `path@transcript@src/inventory.rs`: each of the thirteen removed from its known set; each
/// caught.
#[test]
fn transcript_the_values_classed_are_named_in_no_header() {
    let classed = [
        ("agent-name", "c1c1c1c1"),
        ("custom-title", "c2c2c2c2"),
        ("data-flow-records", "c3c3c3c3"),
        ("derived-from", "c4c4c4c4"),
        ("plan_mode_exit", "c5c5c5c5"),
        ("pdf_reference", "c6c6c6c6"),
        ("api-request-route", "c7c7c7c7"),
        ("data-flow-incomplete", "c8c8c8c8"),
        ("dynamic_skill", "c9c9c9c9"),
        ("workflow_size_guideline_change", "cacacaca"),
        ("session_cron_carry", "cbcbcbcb"),
        ("relocated", "cccccccc"),
        ("worktree-state", "cdcdcdcd"),
    ];
    let unnamed = |stdout: &str| {
        let header: Vec<&str> = stdout.lines().filter(|l| l.starts_with("# ")).collect();
        for (value, _) in classed {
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
        classed.len(),
        "{stdout}"
    );
    unnamed(&stdout);
    for (n, (value, handle)) in (1..).zip(classed) {
        let (stdout, stderr, code) =
            transcript("classed", &format!("classed-show-{n}"), &["show", handle]);
        assert_eq!(code, 0, "{value}: {stdout}{stderr}");
        assert!(
            stdout.contains(&format!("the owner beside {value}")),
            "{stdout}"
        );
        unnamed(&stdout);
    }
}
