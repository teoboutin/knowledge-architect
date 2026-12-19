use super::*;
use crate::Event;
use serde_json::json;
use std::io::Write;

fn append(source: &Source, bytes: &[u8]) {
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&source.path)
        .unwrap()
        .write_all(bytes)
        .unwrap();
}

fn source(dir: &Path, native: Native) -> Source {
    Source {
        native,
        session: "native".into(),
        path: dir.join("session.jsonl"),
    }
}

#[test]
fn live_and_finished_boundaries() {
    for native in [Native::Claude, Native::Codex] {
        let dir = tempfile::tempdir().unwrap();
        let s = source(dir.path(), native);
        assert!(s.read(None, false).is_err());
        let (first, next) = match native {
            Native::Claude => (
                json!({"type":"user","uuid":"u","sessionId":"native","message":{"content":"first"}}),
                json!({"type":"assistant","parentUuid":"u","uuid":"v","sessionId":"native","message":{"content":[{"type":"text","text":"second"}]}}),
            ),
            Native::Codex => (
                json!({"type":"session_meta","payload":{"id":"native","cwd":"/repo","source":"exec"}}),
                json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"v","content":"second"}}}),
            ),
        };
        let row = next.to_string();
        let (a, b) = row.split_at(row.len() / 2);
        append(&s, format!("{first}\n{a}").as_bytes());
        let before = s.read(None, false).unwrap();
        assert_eq!(before.tail, Tail::Pending(2));
        let frozen = s.mark().unwrap();
        assert_eq!(frozen, before.next);
        append(&s, format!("{b}\nbad\n{{").as_bytes());
        let prior = s.through(&frozen).unwrap();
        assert_eq!(prior.events.len(), before.events.len());
        assert_eq!(prior.next, before.next);
        assert!(prior.gaps.is_empty());
        let after = s.read(Some(&before.next), false).unwrap();
        assert_eq!(after.events.len(), 1);
        assert_eq!(after.events[0].text, "second");
        assert!(after.gaps.iter().any(|g| g.contains("L3")));
        assert_eq!(after.tail, Tail::Pending(4));
        let again = s.read(Some(&after.next), false).unwrap();
        assert!(again.events.is_empty());
        assert_eq!(again.next, after.next);
        let done = s.read(Some(&again.next), true).unwrap();
        assert_eq!(done.tail, Tail::Truncated(4));
        std::fs::write(&s.path, format!("{first}\n")).unwrap();
        assert!(s.read(Some(&after.next), false).is_err());
        std::fs::write(&s.path, format!("{first}\n{row}\nbad\n")).unwrap();
        let current = s.read(None, false).unwrap();
        let old = dir.path().join("old");
        std::fs::rename(&s.path, &old).unwrap();
        std::fs::copy(&old, &s.path).unwrap();
        #[cfg(unix)]
        assert!(s.read(Some(&current.next), false).is_err());
        #[cfg(unix)]
        assert!(s.through(&frozen).is_err());
        std::fs::write(&s.path, format!("{first}\n{row}\nnew bad\n")).unwrap();
        assert!(s.read(Some(&current.next), false).is_err());
    }
}

#[test]
fn codex_keeps_one_answer_and_the_full_mcp_observation() {
    let dir = tempfile::tempdir().unwrap();
    let s = source(dir.path(), Native::Codex);
    for row in [
        json!({"type":"session_meta","payload":{"id":"native","cwd":"/project","source":"cli"}}),
        json!({"type":"response_item","payload":{"type":"message","role":"assistant","content":"answer"}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"a","content":"answer"}}}),
        json!({"type":"event_msg","payload":{"type":"task_complete","last_agent_message":"answer"}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","item":{"id":"m","type":"McpToolCall","server":"project","tool":"inspect","status":"completed","arguments":{"id":"job"},"result":{"content":[{"text":"result"}]}}}}),
        json!({"type":"response_item","payload":{"type":"function_call","name":"read","call_id":"f","arguments":"{}"}}),
    ] {
        append(&s, format!("{row}\n").as_bytes())
    }
    let live = s.read(None, false).unwrap();
    assert!(live.gaps.is_empty(), "{:?}", live.gaps);
    let stopped = s.read(Some(&live.next), true).unwrap();
    assert!(stopped
        .gaps
        .iter()
        .any(|g| g.contains("call without recorded result")));
    assert!(s.read(Some(&stopped.next), true).unwrap().gaps.is_empty());
    let snapshot = s.read(None, true).unwrap();
    assert_eq!(snapshot.events.len(), 3);
    assert_eq!(snapshot.events[0].text, "answer");
    assert!(
        matches!(&snapshot.events[1].evidence.event,Event::Tool{arguments:Some(input),result:Some(out),..} if input["id"]=="job" && out["content"][0]["text"]=="result")
    );
    assert!(matches!(
        &snapshot.events[2].evidence.event,
        Event::Tool {
            completed: false,
            failed: None,
            result: None,
            ..
        }
    ));
}

#[test]
fn native_user_is_not_an_attribution() {
    let dir = tempfile::tempdir().unwrap();
    let s = source(dir.path(), Native::Claude);
    for row in [
        json!({"type":"user","uuid":"u","sessionId":"native","message":{"role":"user","content":"inspect this"}}),
        json!({"type":"user","uuid":"i","parentUuid":"u","sessionId":"native","message":{"role":"user","content":"[Request interrupted by user]"}}),
    ] {
        append(&s, format!("{row}\n").as_bytes())
    }
    let mut snapshot = s.read(None, false).unwrap();
    snapshot.as_worker();
    assert_eq!(snapshot.events[0].evidence.actor, Actor::Unknown);
    assert_eq!(snapshot.events[1].evidence.role.as_deref(), Some("user"));
    assert_eq!(snapshot.events[1].evidence.actor, Actor::Harness);
}

#[test]
fn command_arriving_after_its_echo_is_one_observation() {
    let dir = tempfile::tempdir().unwrap();
    let s = source(dir.path(), Native::Claude);
    append(&s,br#"{"type":"user","sessionId":"native","uuid":"u","message":{"content":"<command-name>/clear</command-name>"}}
"#);
    let initial = s.read(None, false).unwrap();
    assert_eq!(initial.events.len(), 1);
    append(&s,br#"{"type":"system","sessionId":"native","subtype":"local_command","uuid":"s","parentUuid":"u","commandRun":{"command":"clear","args":""}}
"#);
    let next = s.read(Some(&initial.next), false).unwrap();
    assert!(next.events.is_empty());
    assert_eq!(s.read(None, true).unwrap().events.len(), 1);
}
