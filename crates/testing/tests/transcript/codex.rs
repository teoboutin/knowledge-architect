//! Sessions of Codex, written for these tests and read beside one of Claude Code. No harness runs.
use super::*;

const CLAUDE: &str = "aaaaaaaa-old";
const CODEX: &str = "aaaaaaaa-new";

/// A project with one session of Claude Code and three Codex files. `parent` is a session whose id
/// begins like that of the first. `child` is its agent, and its file opens with records copied from
/// the parent. `sibling` ran in a directory whose name only begins like the project's.
fn mixed(tag: &str) -> (Sandbox, PathBuf) {
    let (project, home) = transcript_config(
        tag,
        &[(
            "projects/-p/a.jsonl",
            &transcript_line("a", CLAUDE, "older words"),
        )],
    );
    let dir = home.join("sessions/2026/12/17");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        std::fs::write(
            dir.join(format!("rollout-{name}.jsonl")),
            text.replace("{{root}}", &harness_root(&project)),
        )
        .unwrap()
    };
    write(
        "parent",
        r#"{"ordinal":0,"type":"session_meta","payload":{"id":"aaaaaaaa-new","source":"cli","cwd":"{{root}}/src","cli_version":"0.177.4","git":{"branch":"topic"}}}
{"ordinal":1,"type":"event_msg","payload":{"type":"task_started"}}
{"ordinal":2,"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"same words"}]}}
{"ordinal":3,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"u","content":[{"type":"text","text":"same words"}]}}}
{"ordinal":4,"type":"response_item","payload":{"type":"custom_tool_call","call_id":"job","name":"exec","input":"do work"}}
{"ordinal":5,"type":"response_item","payload":{"type":"custom_tool_call_output","call_id":"job","output":[{"type":"input_text","text":"attempt logged"}]}}
{"ordinal":6,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"ContextCompaction","id":"compact"}}}
{"ordinal":7,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"reply","content":[{"type":"Text","text":"declined"}]}}}
{"ordinal":8,"type":"response_item","payload":{"type":"agent_message","content":[{"type":"input_text","text":"same words"},{"type":"encrypted_content","encrypted_content":"private-marker"}]}}
{"ordinal":9,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"v","content":[{"type":"text","text":"same words"}]}}}
"#,
    );
    write(
        "child",
        r#"{"type":"session_meta","payload":{"id":"child","source":{"subagent":{}},"parent_thread_id":"aaaaaaaa-new","cwd":"{{root}}"}}
{"type":"session_meta","payload":{"id":"aaaaaaaa-new","source":"cli","cwd":"{{root}}"}}
{"type":"response_item","payload":{"type":"function_call","call_id":"inherited","name":"action","arguments":"copied call"}}
{"type":"event_msg","payload":{"type":"task_started"}}
{"type":"response_item","payload":{"type":"agent_message","content":[{"type":"input_text","text":"search brief"}]}}
{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"report","content":[{"type":"Text","text":"child report"}]}}}
"#,
    );
    write(
        "sibling",
        r#"{"type":"session_meta","payload":{"id":"unrelated","cwd":"{{root}}-sibling/src","source":"cli"}}"#,
    );
    (project, home)
}

/// `home` as the directory of both harnesses, and as the home directory, which `--redact` needs. On
/// Windows it asks for `APPDATA` as well.
fn both_stores(home: &Path) -> Environment {
    Environment {
        codex_home: Some(home.into()),
        home: Some(home.into()),
        appdata: Some(home.into()),
        ..stores(home)
    }
}

fn query(project: &Sandbox, home: &Path, args: &[&str], expected: i32) -> String {
    let (out, err, code) = transcript_in(&project.dir, &both_stores(home), args);
    assert_eq!(code, expected, "{out}{err}");
    out
}

/// A session in a directory below the project belongs to it, and one in a sibling does not. If
/// sessions of both harnesses begin alike, the name needs its provider. The manifest enables
/// neither harness.
#[test]
fn mixed_history() {
    let (project, home) = mixed("mixed");
    let run = |args: &[&str], code| query(&project, &home, args, code);
    let rows = run(&["list"], 0);
    assert!(
        rows.contains("claude:aaaaaaaa") && rows.contains("codex:aaaaaaaa-new"),
        "{rows}"
    );
    assert!(!rows.contains("unrelated"));
    assert!(
        rows.contains("owner 2  compactions 1  subagents 1"),
        "{rows}"
    );
    let ambiguous = run(&["show", "aaaaaaaa"], 1);
    assert!(ambiguous.contains("claude:aaaaaaaa") && ambiguous.contains("codex:aaaaaaaa-new"));
    assert!(run(&["show", "claude:aaaaaaaa"], 0).contains("older words"));
    assert!(run(&["show", CODEX], 0).contains("declined"));
    let ambiguous = run(&["search", "words", "--session", "aaaaaaaa"], 1);
    assert!(ambiguous.contains("names 2 sessions"), "{ambiguous}");
    let one = run(&["search", "words", "--session", "claude:aaaaaaaa"], 0);
    assert!(
        one.contains("\nclaude:aaaaaaaa L") && !one.contains("same words"),
        "{one}"
    );
    let one = run(&["search", "report", "--session", CODEX, "--subagents"], 0);
    assert!(one.contains("codex:aaaaaaaa-new/child L"), "{one}");
    let search = run(
        &[
            "search",
            "same words",
            "--role",
            "owner",
            "--branch",
            "topic",
        ],
        0,
    );
    assert_eq!(search.matches("same words").count(), 2);
    let listed = run(&["list", "--branch", "topic"], 0);
    assert!(!listed.contains("older words"));
    assert!(listed.contains("same words"));
}

/// The conversation view keeps where a turn was aborted, since the owner may
/// have stopped it. Text from another agent goes and is counted.
#[test]
fn conversation_keeps_an_aborted_turn() {
    let (project, home) = mixed("codex-conversation");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(r#"{"ordinal":10,"type":"event_msg","payload":{"type":"turn_aborted","reason":"interrupted"}}"#);
    std::fs::write(&path, text + "\n").unwrap();
    let out = query(&project, &home, &["show", CODEX, "--conversation"], 0);
    assert!(
        out.contains("same words") && out.contains("declined"),
        "{out}"
    );
    assert!(out.contains("[L11 injected turn-aborted"), "{out}");
    assert!(
        out.contains("left out by --conversation: injected peer 1, tool 2"),
        "{out}"
    );
}

/// Entries keep the line numbers of their file, and a message that the owner repeated is printed
/// twice. A call that the child's file copied from its parent is not the child's.
#[test]
fn child_and_evidence() {
    let (project, home) = mixed("codex-evidence");
    let out = query(
        &project,
        &home,
        &["show", "codex:aaaa", "--tools", "--subagents", "--json"],
        0,
    );
    assert!(
        !out.contains("private-marker") && !out.contains("copied call"),
        "{out}"
    );
    let rows: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let labels: Vec<_> = rows
        .iter()
        .filter_map(|v| Some((v["line"].as_u64()?, v["label"].as_str()?)))
        .collect();
    assert_eq!(
        labels,
        [
            (4, "owner"),
            (5, "tool exec"),
            (6, "tool exec"),
            (7, "injected compact-boundary"),
            (8, "agent"),
            (9, "injected peer"),
            (10, "owner"),
            (5, "dispatch"),
            (6, "agent")
        ]
    );
    assert!(rows
        .iter()
        .any(|v| v["event_id"] == "reply" && v["text"] == "declined"));
    assert!(rows
        .iter()
        .any(|v| v["direction"] == "result" && v["tool_id"] == "job"));
    let redacted = query(
        &project,
        &home,
        &["show", CODEX, "--redact", "--subagents", "--tools"],
        0,
    );
    assert!(redacted.contains("child report") && !redacted.contains("private-marker"));
}

/// A missing output, a repeated ordinal and a half-written last line are each named. A session that
/// is still running looks like this too, so no report is asked for.
#[test]
fn missing_and_repeated() {
    let (project, home) = mixed("codex-gaps");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut lines: Vec<_> = text.lines().collect();
    lines.remove(5);
    lines.push(lines[3]);
    lines.push("{broken");
    std::fs::write(&path, lines.join("\n")).unwrap();
    let out = query(&project, &home, &["show", CODEX], 0);
    for marker in [
        "missing ordinal",
        "call without recorded result",
        "line out of order or repeated",
        "repeated item, shown once",
        "# unfinished last line",
    ] {
        assert!(out.contains(marker), "{out}");
    }
    assert!(!out.contains("is a gap of this command"), "{out}");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let out = query(&project, &home, &["show", CODEX], 0);
    assert!(out.contains("# not JSON"), "{out}");
    assert_eq!(out.matches("same words").count(), 3);
}

/// A separate checkout counts while git confirms it. Its old path brings in no history once another
/// directory stands there.
#[test]
fn verified_linked_history() {
    let (project, home) = mixed("linked-codex");
    project.git(&["commit", "-q", "-m", "fixture"]);
    let linked = project.outside("separate-checkout");
    project.git(&["worktree", "add", "--detach", linked.to_str().unwrap()]);
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let records = std::fs::read_to_string(&path)
        .unwrap()
        .replace(&harness_root(&project), &json_path(&linked));
    std::fs::write(&path, records).unwrap();
    for dir in [&project.dir, &linked] {
        for command in [
            &["list", "--branch", "topic"][..],
            &["search", "same words", "--branch", "topic"][..],
        ] {
            let (out, err, code) = transcript_in(dir, &both_stores(&home), command);
            assert_eq!(code, 0, "{out}{err}");
            assert!(out.contains(CODEX), "{out}");
        }
    }
    std::fs::rename(&linked, project.outside("moved")).unwrap();
    std::fs::create_dir(&linked).unwrap();
    let rows = query(&project, &home, &["list"], 0);
    assert!(!rows.contains("same words"), "{rows}");
}

/// A child that names no parent is still listed. The start of another thread's task does not make
/// the copied calls its own.
#[test]
fn orphaned_history() {
    let (project, home) = mixed("codex-orphan");
    let path = home.join("sessions/2026/12/17/rollout-child.jsonl");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace(r#""parent_thread_id":"aaaaaaaa-new","#, "")
        .replace(
            r#"{"type":"session_meta","payload":{"id":"aaaaaaaa-new""#,
            concat!(
                r#"{"type":"event_msg","payload":{"type":"task_started","thread_id":"other"}}"#,
                "\n",
                r#"{"type":"session_meta","payload":{"id":"aaaaaaaa-new""#
            ),
        );
    std::fs::write(path, text).unwrap();
    let out = query(&project, &home, &["show", "codex:child", "--tools"], 0);
    assert!(
        out.contains("child without parent")
            && out.contains("child report")
            && !out.contains("copied call"),
        "{out}"
    );
    let out = query(&project, &home, &["list", "--branch", "unknown"], 1);
    assert!(out.contains("missing branch evidence"), "{out}");
}

/// A line whose number goes back is read all the same, and so is an item that takes the id of
/// another with different words. Both once vanished, and could be the owner's.
#[test]
fn an_owner_message_out_of_order_is_shown() {
    let (project, home) = mixed("codex-order");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        r#"{"ordinal":9,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"w","content":[{"type":"text","text":"never on friday"}]}}}
{"ordinal":3,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"u","content":[{"type":"text","text":"nor on monday"}]}}}
"#,
    );
    std::fs::write(&path, text).unwrap();
    let out = query(&project, &home, &["show", CODEX], 0);
    assert!(
        out.contains("never on friday") && out.contains("nor on monday"),
        "{out}"
    );
    assert!(out.contains("line out of order or repeated"), "{out}");
}

/// The words beside an image are kept, and the part that is no text is reported.
#[test]
fn an_image_does_not_hide_the_words_beside_it() {
    let (project, home) = mixed("codex-image");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        r#"{"ordinal":10,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"i","content":[{"type":"local_image","path":"a.png"},{"type":"text","text":"look at the axis"}]}}}
"#,
    );
    std::fs::write(&path, text).unwrap();
    let out = query(
        &project,
        &home,
        &["search", "the axis", "--role", "owner"],
        0,
    );
    assert!(
        out.contains("look at the axis") && out.contains("a part that is no text"),
        "{out}"
    );
}

/// Two files of one thread are both read, under names of their own. Leaving both out once made a
/// search say that nobody had said the owner's words.
#[test]
fn duplicate_thread() {
    let (project, home) = mixed("codex-duplicate");
    let archive = home.join("archived_sessions");
    std::fs::create_dir(&archive).unwrap();
    let text =
        std::fs::read_to_string(home.join("sessions/2026/12/17/rollout-parent.jsonl")).unwrap();
    std::fs::write(
        archive.join("rollout-conflict.jsonl"),
        text.replace("declined", "accepted"),
    )
    .unwrap();
    let out = query(
        &project,
        &home,
        &["search", "same words", "--role", "owner"],
        0,
    );
    let hits = |tag: &str| out.lines().filter(|l| l.starts_with(tag)).count();
    let second = format!("{CODEX}#2");
    assert_eq!(
        (
            hits(&format!("codex:{CODEX} ")),
            hits(&format!("codex:{second} "))
        ),
        (2, 2),
        "{out}"
    );
    let both: String = [CODEX, &second]
        .iter()
        .map(|name| {
            let out = query(&project, &home, &["show", &format!("codex:{name}")], 0);
            assert!(out.contains("another file of the same thread"), "{out}");
            out
        })
        .collect();
    assert!(
        both.matches("declined").count() == 1 && both.matches("accepted").count() == 1,
        "{both}"
    );
    let out = query(&project, &home, &["show", CODEX], 1);
    assert!(out.contains("names 2 sessions"), "{out}");
}

/// A missing, an empty and an unreadable store give different answers, and the store of the other
/// harness is still read.
#[test]
fn independent_stores() {
    let (project, home) = mixed("codex-storage");
    std::fs::rename(home.join("projects"), home.join("saved")).unwrap();
    let out = query(&project, &home, &["list"], 0);
    assert!(
        out.contains(CODEX) && !out.contains("could not be read"),
        "{out}"
    );
    std::fs::write(home.join("projects"), "").unwrap();
    let out = query(&project, &home, &["list"], 0);
    assert!(
        out.contains("the history of Claude Code: ") && out.contains("is not a directory"),
        "{out}"
    );
    std::fs::rename(home.join("sessions"), home.join("backed-up")).unwrap();
    std::fs::create_dir(home.join("sessions")).unwrap();
    query(&project, &home, &["list"], 1);
    std::fs::remove_file(home.join("projects")).unwrap();
    std::fs::rename(home.join("saved"), home.join("projects")).unwrap();
    std::fs::write(home.join("archived_sessions"), "").unwrap();
    let out = query(&project, &home, &["list"], 0);
    assert!(out.contains("cannot open Codex") && out.contains("older words"));
}

/// Codex records one answer in up to three event types. It is one entry. A call of an MCP tool is a
/// single completed item that holds the request and the result, and both are kept. So are the files
/// that a patch changed. Private
/// reasoning is left out in both its forms, and none of these ordinary records is reported as a
/// gap.
#[test]
fn one_answer_and_the_whole_of_a_call_and_a_file_change() {
    let (project, home) = mixed("codex-mcp");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        r#"{"ordinal":10,"type":"response_item","payload":{"type":"message","role":"assistant","content":"the answer"}}
{"ordinal":11,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"a","content":"the answer"}}}
{"ordinal":12,"type":"event_msg","payload":{"type":"task_complete","last_agent_message":"the answer"}}
{"ordinal":13,"type":"event_msg","payload":{"type":"item_completed","item":{"id":"m","type":"McpToolCall","server":"project","tool":"inspect","status":"completed","arguments":{"id":"job-7"},"result":{"content":[{"text":"what it found"}]}}}}
{"ordinal":14,"type":"response_item","payload":{"type":"reasoning","text":"private-thought"}}
{"ordinal":15,"type":"event_msg","payload":{"type":"item_completed","item":{"id":"r","type":"Reasoning","content":"private-thought"}}}
{"ordinal":16,"type":"event_msg","payload":{"type":"item_completed","item":{"id":"f","type":"FileChange","status":"completed","changes":{"/p/lib.rs":{"type":"update","unified_diff":"@@ -1 +1 @@\n-old\n+new\n"}},"stdout":"patch-output","stderr":"patch-warning"}}}
"#,
    );
    std::fs::write(&path, text).unwrap();
    let out = query(&project, &home, &["show", CODEX, "--tools", "--json"], 0);
    assert_eq!(out.matches("the answer").count(), 1, "{out}");
    assert!(!out.contains("private-thought"), "{out}");
    assert!(
        !out.contains("# unrecognised") && !out.contains("# new kinds"),
        "{out}"
    );
    let entry = |id: &str| -> serde_json::Value {
        out.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .find(|v: &serde_json::Value| v["tool_id"] == id)
            .expect("the entry")
    };
    let call = entry("m");
    let shown = call["text"].as_str().unwrap();
    assert!(
        shown.contains("job-7") && shown.contains("what it found"),
        "{shown}"
    );
    assert_eq!(call["label"], "tool inspect");
    assert_eq!(call["actor"], "Tool");
    assert_eq!(call["is_error"], false);
    let change = entry("f");
    let shown = change["text"].as_str().unwrap();
    for part in ["/p/lib.rs", "+new", "patch-output", "patch-warning"] {
        assert!(shown.contains(part), "{part} in {shown}");
    }
    assert_eq!(change["label"], "tool FileChange");
}

#[test]
fn a_codex_agent_opens_by_name() {
    let (project, home) = mixed("codex-agent");
    let out = query(&project, &home, &["show", "codex:aaaaaaaa-new/child"], 0);
    assert!(
        out.contains("child report") && !out.contains("same words"),
        "{out}"
    );
}

/// A result that Codex shortened is counted in every header, so that a search that finds nothing
/// does not pass for a complete one. The piece that opens with the warning comes after one with the
/// running time, as in the real files. A script can print a shortened result as JSON, which is only
/// possibly a cut. The owner and the agent can quote the warning, and that is none. Other output can
/// come before the warning, and then the few lines that `show` prints without `--full` lack it.
#[test]
fn a_result_that_codex_shortened_is_counted() {
    let (project, home) = mixed("codex-cuts");
    let path = home.join("sessions/2026/12/17/rollout-parent.jsonl");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        r#"{"ordinal":10,"type":"response_item","payload":{"type":"custom_tool_call","call_id":"long","name":"exec","input":"print a lot"}}
{"ordinal":11,"type":"response_item","payload":{"type":"custom_tool_call_output","call_id":"long","output":[{"type":"input_text","text":"Script completed\nWall time 0.1 seconds\nOutput:\n"},{"type":"input_text","text":"Warning: truncated output (original token count: 4822)\nTotal output lines: 285\n\nhead…4172 tokens truncated…tail"}]}}
{"ordinal":12,"type":"response_item","payload":{"type":"custom_tool_call","call_id":"json","name":"exec","input":"print the result"}}
{"ordinal":13,"type":"response_item","payload":{"type":"custom_tool_call_output","call_id":"json","output":[{"type":"input_text","text":"{\"exit_code\":0,\"output\":\"Warning: truncated output (original token count: 310)\\nTotal output lines: 15\"}"}]}}
{"ordinal":14,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"w","content":[{"type":"text","text":"Warning: truncated output (original token count: 5)\nWhat is this?"}]}}}
{"ordinal":15,"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"x","content":[{"type":"Text","text":"Warning: truncated output (original token count: 5)\nmeans a cut."}]}}}
"#,
    );
    text.push_str(&format!(
        r#"{{"ordinal":16,"type":"response_item","payload":{{"type":"custom_tool_call","call_id":"late","name":"exec","input":"print more"}}}}
{{"ordinal":17,"type":"response_item","payload":{{"type":"custom_tool_call_output","call_id":"late","output":[{{"type":"input_text","text":"{}"}},{{"type":"input_text","text":"Warning: truncated output (original token count: 977)\nhead"}}]}}}}
"#,
        r"line\n".repeat(50)
    ));
    std::fs::write(&path, text).unwrap();
    let run = |args: &[&str], code| query(&project, &home, args, code);
    let survey = "# cut by the harness, or possibly: 3 texts in 1 sessions; `show` marks each";
    for args in [&["list"][..], &["search", "words"]] {
        let out = run(args, 0);
        assert!(out.contains(survey), "{out}");
    }
    let out = run(&["show", CODEX], 0);
    assert!(
        out.contains("0 of the texts below, each marked, and 3 not shown"),
        "{out}"
    );
    let out = run(&["show", CODEX, "--tools"], 0);
    assert!(
        out.contains("3 of the texts below, each marked, and 0 not shown"),
        "{out}"
    );
    // The first shows its warning, and so does the last with `--full`.
    let late = "(cut by the harness: the original had 977 tokens)";
    assert_eq!(out.matches("(possibly cut by").count(), 1, "{out}");
    assert_eq!(out.matches("(cut by").count(), 1, "{out}");
    assert!(out.contains(late), "{out}");
    let out = run(&["show", CODEX, "--tools", "--full"], 0);
    assert!(!out.contains("(cut by"), "{out}");
    let out = run(&["show", CODEX, "--tools", "--json"], 0);
    let cut = r#""header":"cut","original_tokens":"4822"}"#;
    assert_eq!(out.matches(cut).count(), 1, "{out}");
    assert_eq!(out.matches(r#""header":"possible-cut""#).count(), 1);
}
