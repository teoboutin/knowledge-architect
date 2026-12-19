use super::*;
use knowledge_architect_agents::QUESTION;
use knowledge_architect_execution::{Claim, Observation};
use std::process::Command;

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap()
        .success());
    std::fs::write(
        dir.path().join(".gitignore"),
        "/.knowledge-architect/state/\n",
    )
    .unwrap();
    dir
}

fn assignment(scope: &str, subject: &str) -> Assignment {
    Assignment {
        brief: Brief {
            handbook_role: false,
            journal_through: None,
            native_through: None,
            worksheet: None,
            preparation: None,
            inputs: Default::default(),
            role: "searcher".into(),
            instructions: "method".into(),
            contract: "report".into(),
            scope: scope.into(),
        },
        target: Target {
            harness: "test".into(),
            model: None,
        },
        subject: subject.into(),
        base: None,
    }
}

fn note(store: &mut Store, id: &AttemptId, scope: &str, identity: &str, fact: Fact) {
    let observation = Observation {
        identity: identity.into(),
        fact,
    };
    store.observe(id, scope, &observation).unwrap();
}

/// A complete supervised run: optional native handle, lease, one reply,
/// receipt, verified termination and release.
fn run(store: &mut Store, id: &AttemptId, scope: &str, reply: &str, handle: Option<&str>) {
    if let Some(handle) = handle {
        note(
            store,
            id,
            scope,
            "handle",
            Fact::Confirmed(handle.into(), None),
        );
    }
    note(store, id, scope, "lease", Fact::Acquired(scope.into()));
    let answer = store.put(reply.as_bytes()).unwrap();
    note(store, id, scope, "answer", Fact::Answer(answer));
    let receipt = Receipt {
        code: Some(0),
        detail: None,
    };
    store.finish(id, scope, &receipt).unwrap();
    note(store, id, scope, "stop", Fact::Stopped("exited".into()));
    note(store, id, scope, "release", Fact::Released(scope.into()));
}

fn delivered(member: &Member) -> Option<Delivery> {
    member.outcome.as_ref().map(|o| o.delivery)
}

#[test]
fn a_question_does_not_stall_siblings_and_a_follow_up_keeps_order() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let first = "a".repeat(40);
    let second = "b".repeat(40);
    let jobs = ["A", "B", "C"].map(|s| assignment(s, &first));
    let start = Batch::start(
        &mut store,
        "session",
        "three searches",
        Purpose::Search,
        &jobs,
        Some(2.try_into().unwrap()),
    )
    .unwrap();
    let op = start.operation().clone();
    let ids: Vec<_> = store
        .attempts(&op)
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    for (member, id) in start.state.members.iter().zip(&ids) {
        assert_eq!(member.exchange, id.exchange);
    }
    let [a, b, c] = [&ids[0], &ids[1], &ids[2]];
    assert_eq!(store.claim(a, "a", "a").unwrap(), Claim::Acquired);
    assert_eq!(store.claim(b, "b", "b").unwrap(), Claim::Acquired);
    assert_eq!(store.claim(c, "c", "c").unwrap(), Claim::Queued);

    // A asks while B runs. C takes the released place.
    let question = format!("{QUESTION}\nWhich module?");
    run(&mut store, a, "a", &question, Some("native-a"));
    assert_eq!(store.claim(c, "c", "c").unwrap(), Claim::Acquired);
    let asked = collect(&mut store, &op).unwrap().state;
    assert_eq!(delivered(&asked.members[0]), Some(Delivery::Question));
    assert!(asked.members[0].outcome.as_ref().unwrap().needs_attention());
    assert_eq!(delivered(&asked.members[1]), None);
    assert_eq!(delivered(&asked.members[2]), None);
    assert!(asked.reports().is_none());

    // C then B, each collected without the other, across a reopen.
    run(&mut store, c, "c", "report C", None);
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    let state = collect(&mut store, &op).unwrap().state;
    assert_eq!(delivered(&state.members[2]), Some(Delivery::Report));
    assert_eq!(delivered(&state.members[1]), None);
    run(&mut store, b, "b", "report B", None);
    let answered = collect(&mut store, &op).unwrap().state;
    assert_eq!(delivered(&answered.members[1]), Some(Delivery::Report));
    assert!(answered.reports().is_none());

    // The follow-up changes only the revision and keeps the conversation.
    let next = follow_up(&mut store, &op, &a.exchange, &assignment("A", &second)).unwrap();
    assert_eq!(next.operation(), &op);
    let member = &next.state.members[0];
    assert_eq!(member.exchange.conversation, a.exchange.conversation);
    assert_eq!(member.exchange.position, 2);
    assert!(member.outcome.is_none());
    assert_eq!(&next.state.members[1..], &answered.members[1..]);
    let attempts = store.attempts(&op).unwrap();
    let new = attempts.last().unwrap();
    assert_eq!(new.id.exchange, member.exchange);
    assert_eq!(new.request.subject, second);
    let unchanged = Request {
        subject: first.clone(),
        ..new.request.clone()
    };
    assert_eq!(unchanged, attempts[0].request);
    // A repeated answer to the earlier question cannot continue the later request.
    assert!(follow_up(&mut store, &op, &a.exchange, &assignment("A", &second)).is_err());

    let a2 = new.id.clone();
    assert_eq!(store.claim(&a2, "a2", "a2").unwrap(), Claim::Acquired);
    run(&mut store, &a2, "a2", "report A", None);
    let done = collect(&mut store, &op).unwrap().state;
    let texts: Vec<_> = done
        .reports()
        .unwrap()
        .into_iter()
        .map(|r| String::from_utf8(store.read(r).unwrap()).unwrap())
        .collect();
    assert_eq!(texts, ["report A", "report B", "report C"]);
    // C returned no confirmed native identity. Only an explicit replacement can proceed.
    assert!(follow_up(&mut store, &op, &c.exchange, &jobs[2]).is_err());
    let fresh = replace(&mut store, &op, &c.exchange, &jobs[2])
        .unwrap()
        .state;
    assert_ne!(
        fresh.members[2].exchange.conversation,
        c.exchange.conversation
    );
    assert_eq!(&fresh.members[..2], &done.members[..2]);
    assert!(replace(&mut store, &op, &c.exchange, &jobs[2]).is_err());
    let replacement = store.attempts(&op).unwrap().pop().unwrap();
    let brief: Brief =
        serde_json::from_slice(&store.read(&replacement.request.brief).unwrap()).unwrap();
    assert!(brief.scope.contains(&c.exchange.conversation.0));
    assert!(replacement.binding.confirmed.is_none());
}

#[test]
fn delivery_follows_the_replies_alone() {
    let question = format!("{QUESTION}\nWhich?");
    let report = "findings".to_string();
    assert_eq!(delivery(&[]), Delivery::Missing);
    assert_eq!(delivery(std::slice::from_ref(&report)), Delivery::Report);
    assert_eq!(
        delivery(std::slice::from_ref(&question)),
        Delivery::Question
    );
    assert_eq!(delivery(&[QUESTION.to_string()]), Delivery::Ambiguous);
    assert_eq!(delivery(&[report, question]), Delivery::Ambiguous);
}
#[cfg(target_os = "linux")]
mod processes;

#[test]
fn cancel_blocks_both_queued_work_and_continuation() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let jobs = ["A", "B"].map(|role| assignment(role, &"a".repeat(40)));
    let batch = Batch::start(
        &mut store,
        "session",
        "review",
        Purpose::Review,
        &jobs,
        None,
    )
    .unwrap();
    let op = batch.operation();
    let attempts = store.attempts(op).unwrap();
    let first = &attempts[0].id;
    assert_eq!(store.claim(first, "a", "a").unwrap(), Claim::Acquired);
    run(&mut store, first, "a", "answer", Some("native"));
    store.cancel(op).unwrap();
    let saved = collect(&mut store, op).unwrap();
    assert_eq!(delivered(&saved.state.members[0]), Some(Delivery::Report));
    assert!(follow_up(&mut store, op, &first.exchange, &jobs[0]).is_err());
    assert_eq!(
        store.claim(&attempts[1].id, "b", "b").unwrap(),
        Claim::Cancelled
    );
    assert_eq!(store.attempts(op).unwrap().len(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn one_failed_spawn_leaves_the_other_assignments_eligible() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let jobs = ["A", "B"].map(|role| assignment(role, &"a".repeat(40)));
    let batch = Batch::start(
        &mut store,
        "session",
        "review",
        Purpose::Review,
        &jobs,
        None,
    )
    .unwrap();
    let mut offered = vec![];
    let result = coordinate(
        &mut store,
        batch.operation(),
        |id| {
            offered.push(id.exchange.clone());
            Err("spawn refused".into())
        },
        |_| panic!(),
    );
    assert!(result.unwrap_err().contains("spawn refused"));
    assert_eq!(
        offered,
        batch
            .state
            .members
            .iter()
            .map(|m| m.exchange.clone())
            .collect::<Vec<_>>()
    );
}
