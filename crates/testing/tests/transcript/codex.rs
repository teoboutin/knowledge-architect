//! Sanitised local histories, without a running harness.
use super::*;

const CLAUDE: &str = "aaaaaaaa-old";
const CODEX: &str = "aaaaaaaa-new";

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

fn query(project: &Sandbox, home: &Path, args: &[&str], expected: i32) -> String {
    let mut argv = vec!["transcript"];
    argv.extend_from_slice(args);
    let (out, err, code) = run_with_env(
        &project.dir,
        &argv,
        &[("CLAUDE_CONFIG_DIR", home), ("CODEX_HOME", home)],
    );
    assert_eq!(code, expected, "{out}{err}");
    out
}

/// Project scope includes a descendant and excludes a sibling. A collision requires a provider,
/// even with no configured harness.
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

/// Preserve physical lines and distinct repeated owner messages. A copied parent action cannot
/// become a child's.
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

/// Dropping an output, replaying an ordinal and leaving a record half written cannot yield a clean
/// transcript. A session still running looks like this too, so none of it asks for a report.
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
        "repeated or reversed ordinal",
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

/// Only live registrations connect separate checkouts. A stale registration pointing at a reused
/// directory cannot import history.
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
            let mut args = vec!["transcript"];
            args.extend_from_slice(command);
            let (out, err, code) = run_with_env(
                dir,
                &args,
                &[("CLAUDE_CONFIG_DIR", &home), ("CODEX_HOME", &home)],
            );
            assert_eq!(code, 0, "{out}{err}");
            assert!(out.contains(CODEX), "{out}");
        }
    }
    std::fs::rename(&linked, project.outside("moved")).unwrap();
    std::fs::create_dir(&linked).unwrap();
    let rows = query(&project, &home, &["list"], 0);
    assert!(!rows.contains("same words"), "{rows}");
}

/// Neither an orphan nor a foreign task start supplies evidence of ownership.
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

/// The active and archived files cannot silently compete for a handle.
#[test]
fn duplicate_thread() {
    let (project, home) = mixed("codex-duplicate");
    let archive = home.join("archived_sessions");
    std::fs::create_dir(&archive).unwrap();
    std::fs::copy(
        home.join("sessions/2026/12/17/rollout-parent.jsonl"),
        archive.join("rollout-conflict.jsonl"),
    )
    .unwrap();
    let out = query(&project, &home, &["show", CODEX], 1);
    assert!(out.contains("duplicate thread id") && !out.contains("same words"));
}

/// Missing, empty and unreadable stores have distinct outcomes. The other available reader survives
/// failure.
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
/// single completed item that holds the request and the result, and both are kept. Private
/// reasoning is left out in both its forms, and none of these ordinary records is reported as a
/// gap.
#[test]
fn one_answer_and_the_whole_mcp_call() {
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
    let call: serde_json::Value = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .find(|v: &serde_json::Value| v["tool_id"] == "m")
        .expect("the call");
    let shown = call["text"].as_str().unwrap();
    assert!(
        shown.contains("job-7") && shown.contains("what it found"),
        "{shown}"
    );
    assert_eq!(call["label"], "tool inspect");
    assert_eq!(call["actor"], "Tool");
    assert_eq!(call["is_error"], false);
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
