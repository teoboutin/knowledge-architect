//! Runs `transcript-kinds` of the built `xtask` over transcripts that each test writes.

use std::path::Path;
use std::process::Command;

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// A configuration directory of Claude Code with `files`, each a path under `projects/` and its
/// lines.
fn config(tag: &str, files: &[(&str, &[&str])]) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-transcript-kinds-{tag}-"))
        .expect("a scratch directory");
    let dir = scratch.path();
    std::fs::create_dir_all(dir.join("projects")).expect("a transcript directory");
    for (path, lines) in files {
        let path = dir.join("projects").join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a project directory");
        std::fs::write(&path, lines.join("\n") + "\n").expect("a transcript");
    }
    scratch
}

fn run(config: &Path, args: &[&str]) -> (String, i32) {
    let mut all = vec!["transcript-kinds"];
    all.extend_from_slice(args);
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(&all)
        .env("CLAUDE_CONFIG_DIR", config)
        .output()
        .expect("the binary runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

const OWNER: &str = r#"{"type":"user","uuid":"a1","parentUuid":null,"sessionId":"s","cwd":"/p","version":"2.1.316","origin":{"kind":"human"},"message":{"content":"hi"}}"#;
const SUB: &str = r#"{"type":"user","uuid":"b1","parentUuid":null,"sessionId":"s","version":"2.1.316","message":{"content":"go"}}"#;
const OWNERLESS: &str = r#"{"type":"session-owner","sessionId":"o"}"#;

/// The last file belongs to an agent of a transcript that holds no session. Its lines count too.
#[test]
fn the_inventory_counts_each_kind_of_every_file_the_reader_reads() {
    let dir = config(
        "rows",
        &[
            ("-p/s.jsonl", &[OWNER]),
            ("-p/s/subagents/agent-a1.jsonl", &[SUB]),
            ("-q/o.jsonl", &[OWNERLESS]),
            ("-q/o/subagents/agent-a2.jsonl", &[SUB]),
        ],
    );
    let (stdout, code) = run(dir.path(), &[]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.starts_with("# files read: 4; harness versions: 2.1.316\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "\ntop user owner: 1 lines; versions 2.1.316; keys cwd 1, message 1, origin 1,"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains("\nsubagent user dispatch (no field): 2 lines;"),
        "{stdout}"
    );
    assert!(
        stdout.contains("\ntop session-owner: 1 lines; versions none; keys sessionId 1, type 1\n"),
        "{stdout}"
    );
}

#[test]
fn the_inventory_prints_json_under_its_flag() {
    let dir = config("json", &[("-p/s.jsonl", &[OWNER])]);
    let (stdout, code) = run(dir.path(), &["--json"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout.starts_with(r#"{"files":1,"header":"read","#),
        "{stdout}"
    );
    assert!(
        stdout.contains(r#""kind":"user owner","lines":1,"place":"top","versions":["2.1.316"]"#),
        "{stdout}"
    );
}

#[test]
fn the_inventory_of_no_line_exits_one() {
    let dir = config("empty", &[]);
    let (stdout, code) = run(dir.path(), &[]);
    assert_eq!(code, 1, "{stdout}");
    assert_eq!(stdout, "# files read: 0; harness versions: none\n");
}

/// 2 says that the command could not run. With 1 a caller would conclude that there is no line.
#[test]
fn the_inventory_of_no_transcript_directory_exits_two() {
    let scratch = tempfile::TempDir::with_prefix("klarch-transcript-kinds-missing-")
        .expect("a scratch directory");
    let missing = scratch.path().join("missing");
    let (stdout, code) = run(&missing, &[]);
    assert_eq!(code, 2, "{stdout}");
}

/// The first record says whose file it is. The header of its parent can follow, and must not change
/// the place or the version. A last line cut short is counted, and nothing of a conversation is
/// printed.
#[test]
fn codex_child_inventory() {
    let dir = tempfile::TempDir::with_prefix("klarch-kinds-").unwrap();
    let nested = dir.path().join("sessions/2026/10/04");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join("rollout-child.jsonl"),r#"{"type":"session_meta","payload":{"cli_version":"0.178.0","parent_thread_id":"p","id":"c"}}
{"type":"session_meta","payload":{"cli_version":"0.177.4","id":"p"}}
{"type":"response_item","payload":{"type":"message","role":"user","content":"private-marker"}}
{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage"}}}
{"type":"x""#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["transcript-kinds", "--codex", "--json"])
        .env("CODEX_HOME", dir.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("private-marker"));
    let rows: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|r| r["place"] == "codex-child"));
    assert!(rows.iter().any(|r| r["kind"] == "(not JSON)"));
    assert!(rows
        .iter()
        .any(|r| r["kind"] == "response_item message user" && r["versions"][0] == "0.178.0"));
    assert!(rows.iter().any(
        |r| r["kind"] == "event_msg item_completed UserMessage" && r["keys"]["item.type"] == 1
    ));
}
