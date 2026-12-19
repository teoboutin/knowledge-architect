use super::*;
use std::fs;
use std::process::Command;

mod contention;
mod database;

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap()
        .success());
    fs::write(
        dir.path().join(".gitignore"),
        "/.knowledge-architect/state/\n",
    )
    .unwrap();
    dir
}

#[derive(Debug, Serialize, Deserialize)]
struct Sample(pub u32);
impl Driver for Sample {
    const NAME: &'static str = "sample";
    const VERSION: u32 = 1;
}

fn request(store: &Store) -> Request {
    Request {
        target: Target {
            harness: "test".into(),
            model: None,
        },
        subject: "revision".into(),
        base: None,
        brief: store.put(b"question").unwrap(),
        evidence: vec![],
    }
}

fn start(store: &mut Store) -> (Checkpoint<Sample>, AttemptId) {
    let conversation = store.conversation_id().unwrap();
    let action = Action::Start(conversation, request(store));
    let checkpoint = store
        .submit("session", "inspect revision", Sample(0), &[action])
        .unwrap();
    let attempt = store.attempts(checkpoint.operation()).unwrap().remove(0);
    (checkpoint, attempt.id)
}

fn fact(identity: &str, fact: Fact) -> Observation {
    Observation {
        identity: identity.into(),
        fact,
    }
}

#[test]
fn checkpoint_and_followups_are_indivisible() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut store);
    let summary = store.recent("session", 1).unwrap().remove(0);
    assert_eq!(summary.latest.unwrap(), request(&store));
    let stale = store.checkpoint::<Sample>(initial.operation()).unwrap();
    let action = Action::Start(store.conversation_id().unwrap(), request(&store));
    assert!(store
        .advance(&initial, Sample(1), &[], &[action.clone(), action.clone()])
        .is_err());
    assert_eq!(
        store
            .checkpoint::<Sample>(initial.operation())
            .unwrap()
            .state
            .0,
        0
    );
    assert_eq!(store.attempts(initial.operation()).unwrap().len(), 1);
    assert_eq!(
        store.claim(&id, "runner", "scope").unwrap(),
        Claim::Acquired
    );
    let report = Receipt {
        code: Some(0),
        detail: None,
    };
    store.finish(&id, "scope", &report).unwrap();
    let snapshot = store.attempts(initial.operation()).unwrap().remove(0);
    let first = store
        .advance(&initial, Sample(1), &[&snapshot], &[action])
        .unwrap();
    let duplicate = Action::Start(store.conversation_id().unwrap(), request(&store));
    assert!(store
        .advance(&stale, Sample(2), &[], std::slice::from_ref(&duplicate))
        .is_err());
    assert!(store
        .advance(&first, Sample(2), &[&snapshot], &[duplicate])
        .is_err());
    let attempts = store.attempts(initial.operation()).unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].incorporated, Some(1));
    assert!(attempts[0].observations.is_empty());
    assert_eq!(attempts[0].receipt, Some(report));
    assert_eq!(
        store
            .checkpoint::<Sample>(initial.operation())
            .unwrap()
            .state
            .0,
        1
    );
}

#[test]
fn collection_survives_the_driver() {
    let dir = repo();
    let mut coordinator = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut coordinator);
    drop(coordinator);
    let mut runner = Store::open(dir.path()).unwrap();
    assert_eq!(
        runner.claim(&id, "runner", "scope").unwrap(),
        Claim::Acquired
    );
    let answer = fact("one", Fact::Answer(runner.put(b"text").unwrap()));
    runner.observe(&id, "scope", &answer).unwrap();
    runner.observe(&id, "scope", &answer).unwrap();
    let other = fact("two", answer.fact.clone());
    runner.observe(&id, "scope", &other).unwrap();
    assert!(runner
        .observe(&id, "scope", &fact("one", Fact::Gap("missing".into())))
        .is_err());
    let lease = fact("lease", Fact::Acquired("slot".into()));
    runner.observe(&id, "scope", &lease).unwrap();
    let report = Receipt {
        code: Some(2),
        detail: Some("failed after reply".into()),
    };
    runner.finish(&id, "scope", &report).unwrap();
    runner
        .db
        .execute("UPDATE operations SET version=99", [])
        .unwrap();
    assert!(runner.advance(&initial, Sample(2), &[], &[]).is_err());
    drop(runner);
    let reader = Store::existing(dir.path()).unwrap().unwrap();
    assert!(reader.checkpoint::<Sample>(initial.operation()).is_err());
    let saved = reader.attempts(initial.operation()).unwrap().remove(0);
    assert_eq!(saved.observations, [answer, other, lease]);
    assert_eq!(saved.receipt, Some(report));
    assert_eq!(saved.incorporated, None);
}

#[test]
fn continuation_needs_a_confirmed_and_stopped_predecessor() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut store);
    let next = Action::Continue(id.exchange.clone(), request(&store));
    let advance = |store: &mut Store| {
        let snapshot = store.attempts(initial.operation()).unwrap().remove(0);
        store.advance(
            &initial,
            Sample(1),
            &[&snapshot],
            std::slice::from_ref(&next),
        )
    };
    assert_eq!(
        store.claim(&id, "runner", "scope").unwrap(),
        Claim::Acquired
    );
    store
        .observe(
            &id,
            "scope",
            &fact("request", Fact::Requested("native".into())),
        )
        .unwrap();
    assert!(store
        .observe(
            &id,
            "scope",
            &fact("handle", Fact::Confirmed("different".into(), None))
        )
        .is_err());
    store
        .observe(
            &id,
            "scope",
            &fact("handle", Fact::Confirmed("native".into(), None)),
        )
        .unwrap();
    store
        .finish(
            &id,
            "scope",
            &Receipt {
                code: Some(0),
                detail: None,
            },
        )
        .unwrap();
    assert!(advance(&mut store).is_err());
    store
        .observe(
            &id,
            "scope",
            &fact("stopped", Fact::Stopped("runner and scope gone".into())),
        )
        .unwrap();
    let second = advance(&mut store).unwrap();
    assert!(store
        .advance(&second, Sample(2), &[], &[Action::Retry(id)])
        .is_err());
    let attempts = store.attempts(initial.operation()).unwrap();
    assert_eq!(attempts[1].id.exchange.position, 2);
    assert_eq!(attempts[1].binding.confirmed.as_deref(), Some("native"));
}

#[test]
fn the_driver_must_observe_the_final_output_and_lease_state() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut store);
    assert_eq!(
        store.claim(&id, "runner", "scope").unwrap(),
        Claim::Acquired
    );
    let lease = fact("lease", Fact::Acquired("slot".into()));
    let release = fact("release", Fact::Released("slot".into()));
    assert!(store.observe(&id, "other", &lease).is_err());
    store.observe(&id, "scope", &lease).unwrap();
    let report = Receipt {
        code: Some(0),
        detail: None,
    };
    assert!(store.finish(&id, "other", &report).is_err());
    store.finish(&id, "scope", &report).unwrap();
    let snapshot = store.attempts(initial.operation()).unwrap().remove(0);
    let late = fact("answer", Fact::Answer(store.put(b"late").unwrap()));
    assert!(store.observe(&id, "scope", &late).is_err());
    assert!(store.observe(&id, "scope", &release).is_err());
    store
        .observe(&id, "scope", &fact("stop", Fact::Stopped("waited".into())))
        .unwrap();
    assert!(store
        .observe(&id, "scope", &fact("wrong", Fact::Released("other".into())))
        .is_err());
    store.observe(&id, "scope", &release).unwrap();
    assert!(store
        .advance(&initial, Sample(1), &[&snapshot], &[])
        .is_err());
    let current = store.attempts(initial.operation()).unwrap().remove(0);
    store
        .advance(&initial, Sample(1), &[&current], &[])
        .unwrap();
}

#[test]
fn independent_conversations_claim_in_parallel_and_requests_survive_retries() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let mut other = Store::open(dir.path()).unwrap();
    let actions = [0, 1].map(|_| Action::Start(store.conversation_id().unwrap(), request(&store)));
    let initial = store
        .submit("session", "both", Sample(0), &actions)
        .unwrap();
    let jobs = store.attempts(initial.operation()).unwrap();
    let id = &jobs[0].id;
    assert_eq!(store.claim(id, "first", "one").unwrap(), Claim::Acquired);
    assert_eq!(
        other.claim(&jobs[1].id, "second", "two").unwrap(),
        Claim::Acquired
    );
    let requested = fact("handle", Fact::Requested("native".into()));
    store.observe(id, "one", &requested).unwrap();
    store
        .observe(id, "one", &fact("stop", Fact::Stopped("no launch".into())))
        .unwrap();
    store
        .finish(
            id,
            "one",
            &Receipt {
                code: None,
                detail: Some("cancelled".into()),
            },
        )
        .unwrap();
    let saved = other.attempts(initial.operation()).unwrap();
    let follow = Action::Retry(id.clone());
    other
        .advance(&initial, Sample(1), &[&saved[0]], &[follow])
        .unwrap();
    let retry = &store.attempts(initial.operation()).unwrap()[2].id;
    assert_eq!(
        store.claim(retry, "third", "three").unwrap(),
        Claim::Acquired
    );
    assert!(store
        .observe(
            retry,
            "three",
            &fact("conflict", Fact::Requested("another".into()))
        )
        .is_err());
    store.observe(retry, "three", &requested).unwrap();
}
#[cfg(target_os = "linux")]
mod linux;
