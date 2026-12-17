//! Exercise the boundary between committing intent and receiving a reply.
use super::*;
use crate::{Attempt, Effect};

fn prepare(store: &Store, effects: &[Effect]) -> (Work, OperationId) {
    let work = store.create("ground".into(), context("dispatch")).unwrap();
    let id = store.operation_id().unwrap();
    let actions = effects
        .iter()
        .map(|&effect| Action {
            effect,
            input: store.put(b"request").unwrap(),
        })
        .collect();
    (
        store
            .reserve(&work, id.clone(), "crate".into(), actions)
            .unwrap(),
        id,
    )
}

fn event(attempt: &Attempt, id: &str, observation: Observation) -> Event {
    Event {
        attempt: attempt.clone(),
        id: id.into(),
        observation,
    }
}

/// Kill the process with a committed intent before and after the simulated
/// external launch. Absence of a reply cannot authorize a second launch.
/// A backend that finds its external id can resume the same attempt.
/// Mutation caught by allowing replay of uncertain launches.
/// Skipping verification of the absence proof at retry was caught too.
#[test]
fn lost_reply_requires_reconciliation() {
    const ROOT: &str = "KLARCH_TEST_LOST_REPLY_ROOT";
    const LAUNCH: &str = "KLARCH_TEST_LOST_REPLY_LAUNCH";
    if let Some(path) = std::env::var_os(ROOT) {
        let path = PathBuf::from(path);
        let store = Store::connect(path.clone(), "").unwrap();
        let (ready, id) = prepare(&store, &[Effect::Launch]);
        let (_, dispatch) = store.claim(&ready, &id, 0).unwrap();
        if std::env::var_os(LAUNCH).is_some() {
            std::fs::write(
                path.join("external"),
                serde_json::to_vec(&dispatch.attempt).unwrap(),
            )
            .unwrap();
        }
        // No unwinding, no explicit close, no observation.
        std::process::exit(42);
    }
    for launched in [false, true] {
        let dir = fixture();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "store::tests::effects::lost_reply_requires_reconciliation",
            ])
            .env(ROOT, dir.path())
            .env_remove(LAUNCH);
        if launched {
            child.env(LAUNCH, "1");
        }
        let result = child.output().unwrap();
        assert_eq!(result.status.code(), Some(42), "{result:?}");
        let store = connect(&dir);
        let work = store.candidates().unwrap().pop().unwrap();
        let op = &work.operations()[0];
        let (_, ticket, status) = op.actions().next().unwrap();
        assert_eq!(status, &Status::Uncertain);
        assert!(store.claim(&work, op.id(), 0).is_err());
        let ticket = ticket.unwrap();
        assert_eq!(ticket.revision, work.revision());
        if launched {
            let bytes = std::fs::read(dir.path().join("external")).unwrap();
            assert_eq!(serde_json::from_slice::<Attempt>(&bytes).unwrap(), *ticket);
            let start = event(ticket, "start", Observation::Started("worker".into()));
            let (running, status) = store.observe(&work, start).unwrap();
            assert_eq!(status, Status::Running("worker".into()));
            assert!(store.claim(&running, op.id(), 0).is_err());
        } else {
            // Only explicit external evidence permits the retry.
            let proof = store.put(b"backend confirms no launch").unwrap();
            let (absent, _) = store
                .observe(
                    &work,
                    event(ticket, "absent", Observation::NotStarted(proof.clone())),
                )
                .unwrap();
            std::fs::remove_file(store.directory().join("artifacts").join(proof.digest())).unwrap();
            assert!(store.claim(&absent, op.id(), 0).is_err());
            store.put(b"backend confirms no launch").unwrap();
            let (_, retry) = store.claim(&absent, op.id(), 0).unwrap();
            assert_eq!(retry.attempt.number, 2);
        }
    }
}

/// A duplicate result returns its receipt without advancing the revision.
/// Sibling progress cannot invalidate the other outstanding attempt.
/// Mutation caught by returning an unrelated status instead of the receipt.
/// Rejecting a replay made from its original snapshot was caught too.
#[test]
fn replay_returns_the_prior_receipt() {
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Launch, Effect::Launch]);
    let (one, first) = store.claim(&ready, &id, 0).unwrap();
    assert!(store.claim(&ready, &id, 0).is_err());
    let (two, second) = store.claim(&one, &id, 1).unwrap();
    let start = event(&first.attempt, "a", Observation::Started("worker".into()));
    let (running, outcome) = store.observe(&two, start.clone()).unwrap();
    let report = Observation::Report(store.put(b"unverified").unwrap());
    let (done, _) = store
        .observe(&running, event(&first.attempt, "b", report.clone()))
        .unwrap();
    drop(store);
    let store = connect(&dir);
    let (replay, status) = store.observe(&two, start).unwrap();
    assert_eq!(replay, done);
    assert_eq!(status, outcome);
    assert_eq!(replay.operations()[0].events().count(), 2);
    assert!(store
        .observe(&done, event(&second.attempt, "a", report.clone()))
        .is_err());
    assert!(store
        .observe(&done, event(&second.attempt, "c", report))
        .is_ok());
}

/// No part of the correlation tuple can change. A read may retry, but
/// that does not make the prior response applicable to a later attempt.
/// Mutation caught by checking the dispatch revision alone.
#[test]
fn foreign_and_stale_events_are_rejected() {
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Read]);
    let (one, first) = store.claim(&ready, &id, 0).unwrap();
    let (two, second) = store.claim(&one, &id, 0).unwrap();
    let result = Observation::Report(store.put(b"read").unwrap());
    let accept = |t: &Attempt| two.observe(event(t, "reply", result.clone()));
    assert!(accept(&first.attempt).is_err());
    let current = second.attempt;
    for field in 0..6 {
        let mut bad = current.clone();
        match field {
            0 => bad.number -= 1,
            1 => bad.revision -= 1,
            2 => bad.action += 1,
            3 => bad.operation = store.operation_id().unwrap(),
            4 => bad.project.0.push('x'),
            _ => bad.work.0.push('x'),
        }
        assert!(accept(&bad).is_err(), "{field}");
    }
    assert!(accept(&current).is_ok());
    assert_eq!(store.inspect(two.id()).unwrap(), Some(two));
}

/// Cancellation prevents dispatch. The caller must still account for
/// a possibly running effect and cannot synthesize a stop from silence.
/// Mutation caught by ignoring cancellation at claim.
#[test]
fn cancellation_preserves_the_uncertainty() {
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Read, Effect::Write]);
    let (one, first) = store.claim(&ready, &id, 0).unwrap();
    let cancelled = store.cancel(&one, &id).unwrap();
    assert!(store.claim(&cancelled, &id, 0).is_err());
    assert!(store.claim(&cancelled, &id, 1).is_err());
    let statuses = |w: &Work| {
        w.operations()[0]
            .actions()
            .map(|(_, _, s)| s.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(statuses(&cancelled), [Status::Uncertain, Status::Stopped]);
    let proof = store.put(b"confirmed").unwrap();
    let (stopped, _) = store
        .observe(
            &cancelled,
            event(&first.attempt, "end", Observation::Stopped(proof)),
        )
        .unwrap();
    assert_eq!(statuses(&stopped), [Status::Stopped, Status::Stopped]);
}

/// A version-one snapshot contains no operation field. Opening it upgrades
/// the schema while retaining the exact bytes needed for a first update.
/// Mutation caught by skipping the schema upgrade.
/// Encoding an empty operation list in the legacy snapshot was caught too.
#[test]
fn earlier_work_can_acquire_operations() {
    let dir = fixture();
    let store = connect(&dir);
    let work = store.create("earlier".into(), context("a")).unwrap();
    // Frozen schema-one field order, independent of today's Work serializer.
    let original = format!(
        r#"{{"project":"{}","id":"{}","revision":0,"purpose":"earlier","contexts":[{{"checkout":"here","session":"a","reference":"refs/heads/topic","commit":"start"}}]}}"#,
        work.project.0, work.id.0
    );
    store
        .db
        .execute("UPDATE work SET snapshot=?1", [original.as_bytes()])
        .unwrap();
    store
        .db
        .execute_batch("DROP TABLE owned; PRAGMA user_version=1")
        .unwrap();
    drop(store);
    let store = connect(&dir);
    let version: i64 = store
        .db
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 5);
    assert_eq!(store.inspect(work.id()).unwrap().as_ref(), Some(&work));
    let action = Action {
        effect: Effect::Read,
        input: store.put(b"first").unwrap(),
    };
    let id = store.operation_id().unwrap();
    let next = store
        .reserve(&work, id.clone(), "one".into(), vec![action.clone()])
        .unwrap();
    assert_eq!(
        store
            .reserve(&next, id.clone(), "one".into(), vec![action.clone()])
            .unwrap(),
        next
    );
    assert!(store
        .reserve(&next, id, "other".into(), vec![action])
        .is_err());
}

/// Fabricated proof of nonexecution cannot turn a recorded launch into a
/// retry. Validate both persisted bytes and direct inputs to the claim API.
/// Mutation caught by trusting the stored outcome without replaying the observation.
#[test]
fn a_contradictory_receipt_cannot_authorize_a_retry() {
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Launch]);
    let (one, dispatch) = store.claim(&ready, &id, 0).unwrap();
    let start = event(
        &dispatch.attempt,
        "worker",
        Observation::Started("active".into()),
    );
    let (running, _) = store.observe(&one, start).unwrap();
    let mut altered = serde_json::to_value(&running).unwrap();
    altered["operations"][0]["receipts"][0]["outcome"] = "Absent".into();
    let invalid: Work = serde_json::from_value(altered).unwrap();
    let bytes = serde_json::to_vec(&invalid).unwrap();
    store
        .db
        .execute("UPDATE work SET snapshot=?1", [bytes])
        .unwrap();
    assert!(store.inspect(invalid.id()).is_err());
    assert!(store.claim(&invalid, &id, 0).is_err());
}

/// Only a matching answer with sufficient authority releases a suspension.
/// Other actions can still report, and reopening preserves the question.
/// Mutations admit a main-session answer to an owner question or let a
/// worker supply its own answer through dispatch receipt processing.
#[test]
fn one_question_blocks_only_its_action() {
    use crate::{Answer, Authority, Question};
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Launch, Effect::Launch]);
    let (one, a) = store.claim(&ready, &id, 0).unwrap();
    let (two, b) = store.claim(&one, &id, 1).unwrap();
    let question = Question {
        text: "Which interface?".into(),
        alternatives: vec!["private".into(), "public".into()],
        required: Authority::Owner,
        source: store.put(b"tradeoffs").unwrap(),
    };
    let (waiting, _) = store
        .observe(
            &two,
            event(&a.attempt, "which", Observation::Question(question.clone())),
        )
        .unwrap();
    let report = Observation::Report(store.put(b"result").unwrap());
    assert!(store
        .observe(&waiting, event(&a.attempt, "early", report.clone()))
        .is_err());
    let (other, _) = store
        .observe(&waiting, event(&b.attempt, "other", report.clone()))
        .unwrap();
    drop(store);
    let store = connect(&dir);
    let work = store.inspect(other.id()).unwrap().unwrap();
    assert_eq!(
        work.operations()[0].questions().next().unwrap().1,
        &question
    );
    let mut answer = Answer {
        question: "which".into(),
        respondent: "owner".into(),
        authority: Authority::Main,
        decision: "private".into(),
        source: store.put(b"source of the decision").unwrap(),
    };
    let resume = |answer| store.resume(&work, a.attempt.clone(), "answer".into(), answer);
    assert!(resume(answer.clone()).is_err());
    answer.authority = Authority::Owner;
    answer.question = "different".into();
    assert!(resume(answer.clone()).is_err());
    answer.question = "which".into();
    assert!(store
        .observe(
            &work,
            event(&a.attempt, "answer", Observation::Answer(answer.clone()))
        )
        .is_err());
    assert!(store
        .receive(event(
            &a.attempt,
            "answer",
            Observation::Answer(answer.clone())
        ))
        .is_err());
    let (answered, _) = resume(answer).unwrap();
    assert_eq!(answered.operations()[0].questions().count(), 0);
    assert!(store
        .observe(&answered, event(&a.attempt, "final", report))
        .is_ok());
}

/// Settling a question after confirmed cancellation cannot restart its worker.
/// Mutation caught by returning the ordinary continuation after a confirmed stop.
#[test]
fn cancellation_does_not_discard_a_question() {
    use crate::{Answer, Authority, Question};
    let dir = fixture();
    let store = connect(&dir);
    let (ready, id) = prepare(&store, &[Effect::Launch]);
    let (one, a) = store.claim(&ready, &id, 0).unwrap();
    let question = Question {
        text: "Which scope?".into(),
        alternatives: vec![],
        required: Authority::Main,
        source: store.put(b"scope").unwrap(),
    };
    let (waiting, _) = store
        .observe(
            &one,
            event(&a.attempt, "which", Observation::Question(question)),
        )
        .unwrap();
    let cancelled = store.cancel(&waiting, &id).unwrap();
    let (stopped, _) = store
        .observe(
            &cancelled,
            event(
                &a.attempt,
                "end",
                Observation::Stopped(store.put(b"ended").unwrap()),
            ),
        )
        .unwrap();
    assert_eq!(stopped.operations()[0].questions().count(), 1);
    let answer = Answer {
        question: "which".into(),
        respondent: "main".into(),
        authority: Authority::Main,
        decision: "cancelled".into(),
        source: store.put(b"cancelled").unwrap(),
    };
    let (done, status) = store
        .resume(&stopped, a.attempt, "answer".into(), answer)
        .unwrap();
    assert_eq!(status, Status::Stopped);
    assert_eq!(done.operations()[0].questions().count(), 0);
    assert!(store.claim(&done, &id, 0).is_err());
}
