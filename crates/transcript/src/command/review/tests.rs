//! Exercise the real history readers against isolated, disposable stores.
use super::*;
use serde_json::json;
use std::fs;

fn source() -> ReviewSource {
    ReviewSource {
        handle: "codex:abcde012-work".into(),
        opening: "Begin work".into(),
        from_line: None,
        through_line: None,
    }
}

/// Exact listed handles and exact source lines alone can disambiguate a repeated
/// owner opening. An agent's copy or automation cannot authorize a start.
/// Mutation probes accept an agent as the owner and ignore a second marker.
#[test]
fn bounds() {
    let mut session = Session {
        handle: source().handle,
        ..Default::default()
    };
    let entry = |line, label| Entry {
        evidence: crate::reader::Evidence::from_label(None, &label),
        line,
        label,
        text: "Begin work on it".into(),
        timestamp: String::new(),
        event_id: None,
        cuts: vec![],
        tool_use_id: None,
    };
    session.entries = vec![entry(2, Label::Agent), entry(3, Label::Unattributed)];
    assert!(lookup(std::slice::from_ref(&session), "codex:abcde012").is_err());
    assert!(select(&session, &source()).is_err());
    session.entries.push(entry(4, Label::Owner));
    session.entries.push(entry(6, Label::Agent));
    session.entries.push(entry(8, Label::OwnerQueued));
    assert!(select(&session, &source()).is_err());
    let mut req = ReviewSource {
        from_line: Some(6),
        through_line: Some(6),
        ..source()
    };
    assert_eq!(select(&session, &req).unwrap()[0].line, 6);
    req.from_line = Some(5);
    assert!(select(&session, &req).is_err());
    req.from_line = None;
    assert_eq!(select(&session, &req).unwrap().len(), 2);
    req.through_line = Some(7);
    assert!(select(&session, &req).is_err());
    req.through_line = Some(8);
    req.from_line = Some(8);
    session.entries[4].text = "Another message".into();
    assert!(select(&session, &req).is_err());
}

/// A pinned range survives later messages, unrelated failures and
/// provider id collisions. Open calls stay visible in scratch only.
/// Mutation probes remove the serialization exclusion and tool gap,
/// or keep the changing whole-file count of unanswered calls.
#[test]
fn captured() {
    const FIXTURE: &str = "KLARCH_REVIEW_FIXTURE";
    if std::env::var_os(FIXTURE).is_none() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        knowledge_architect_git::git(&root)
            .args(["init", "-q"])
            .output()
            .unwrap();
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        for key in [
            "HOME",
            "USERPROFILE",
            "CODEX_HOME",
            "CLAUDE_CONFIG_DIR",
            "APPDATA",
            "XDG_CONFIG_HOME",
        ] {
            command.env(key, &root);
        }
        let status = command
            .env(FIXTURE, &root)
            .current_dir(root)
            .args(["--exact", "command::review::tests::captured"])
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(std::env::var_os(FIXTURE).as_deref(), Some(root.as_os_str()));
    let rows = |values: Vec<serde_json::Value>| {
        values.iter().map(|v| format!("{v}\n")).collect::<String>()
    };
    fs::create_dir("sessions").unwrap();
    fs::create_dir_all("projects/linked").unwrap();
    let file = "sessions/rollout-one.jsonl";
    let owner = json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","content":[{"type":"text","text":"Begin work"}]}}});
    let body = rows(vec![
        json!({"type":"session_meta","payload":{"source":"cli","id":"abcde012-work","cwd":root}}),
        owner.clone(),
        json!({"type":"response_item","payload":{"type":"reasoning","text":"private-marker"}}),
        json!({"type":"response_item","payload":{"type":"function_call","name":"read","arguments":"scratch-marker","call_id":"read-1"}}),
    ]);
    fs::write(file, &body).unwrap();
    fs::write("projects/linked/owner.jsonl",rows(vec![
        json!({"type":"user","uuid":"u","parentUuid":null,"sessionId":"abcde012-second","cwd":root,"origin":{"kind":"human"},"message":{"content":"Begin work"}})
    ])).unwrap();
    let claude = ReviewSource {
        handle: "claude:abcde012".into(),
        ..source()
    };
    let missing = ReviewSource {
        handle: "absent".into(),
        ..source()
    };
    let mut batch = review_evidence(&root, &[missing, claude, source()]);
    let first = batch.pop().unwrap().unwrap();
    assert_eq!(batch.pop().unwrap().unwrap().from_line, 1);
    assert!(batch.pop().unwrap().is_err());
    assert_eq!(first.through_line, 4);
    assert!(first.tools.contains("scratch-marker"));
    assert!(first
        .gaps
        .iter()
        .any(|g| g.contains("missing tool result for L4")));
    let stored = serde_json::to_string(&first).unwrap();
    assert!(!stored.contains("scratch-marker"));
    assert!(!stored.contains("private-marker"));
    fs::write(file,body+&rows(vec![
        json!({"type":"response_item","payload":{"type":"function_call_output","call_id":"read-1","output":"evidence"}}),
        owner
    ])).unwrap();
    let pinned = ReviewSource {
        through_line: Some(first.through_line),
        ..source()
    };
    let again = review_evidence(&root, &[pinned, source()]);
    let after = again[0].as_ref().unwrap();
    assert_eq!(after.tools, first.tools);
    assert_eq!(after.messages, first.messages);
    assert_eq!(after.gaps, first.gaps);
    assert!(again[1].is_err());
}
