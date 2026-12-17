//! Exercise evidence credit and disposition on real stored requests.
use super::*;
use crate::{Artifact, Disposition, Effect, Record, Resolution, Verification};

fn reviewed(store: &Store, work: &Work, name: &str) -> (Work, Verification) {
    let id = store.operation_id().unwrap();
    let action = Action {
        effect: Effect::Read,
        input: store.put(name.as_bytes()).unwrap(),
    };
    let ready = store
        .reserve(work, id.clone(), name.into(), vec![action])
        .unwrap();
    let (active, dispatch) = store.claim(&ready, &id, 0).unwrap();
    let report = store.put(format!("report {name}").as_bytes()).unwrap();
    let event = Event {
        id: "delivered".into(),
        attempt: dispatch.attempt.clone(),
        observation: Observation::Report(report.clone()),
    };
    let (done, _) = store.observe(&active, event).unwrap();
    let verified = Verification {
        attempt: dispatch.attempt,
        report,
        source: store.put(b"checked").unwrap(),
        coverage: name.into(),
        dependencies: vec![store.put(format!("dependency {name}").as_bytes()).unwrap()],
        findings: vec![format!("finding {name}")],
    };
    (done, verified)
}

fn change(store: &Store, input: Artifact) -> Record {
    Record::Change {
        input,
        reason: "new revision".into(),
        source: store.put(b"new").unwrap(),
    }
}

/// A changed dependency invalidates only its own coverage. The original
/// verification is still inspectable, and its findings stay open.
/// Mutation caught by omitting the dependencies beyond the original request.
#[test]
fn only_dependent_evidence_expires() {
    let dir = fixture();
    let store = connect(&dir);
    let initial = store.create("review".into(), context("a")).unwrap();
    let (first, a) = reviewed(&store, &initial, "one");
    let (both, b) = reviewed(&store, &first, "two");
    assert!(both.assessment().unwrap().evidence.is_empty());
    let one = store.record(&both, Record::Verify(a.clone())).unwrap();
    let two = store.record(&one, Record::Verify(b)).unwrap();
    let changed = store
        .record(&two, change(&store, a.dependencies[0].clone()))
        .unwrap();
    let after = store.inspect(changed.id()).unwrap().unwrap();
    let view = after.assessment().unwrap();
    assert_eq!(view.evidence.len(), 2);
    assert_eq!(view.evidence[0].verification, &a);
    assert!(view.evidence[0].invalidated_by.is_some());
    assert!(view.evidence[1].invalidated_by.is_none());
    assert_eq!(view.obligations.len(), 3);
    assert!(view.obligations.iter().all(|o| o.open()));
    assert!(view.obligations[2].reason.contains("one"));
}

/// A report grants no credit by itself. A substitute report, a stale input
/// and a second verification of the same result cannot create coverage.
/// Mutation caught by accepting any report for the matching attempt.
#[test]
fn verification_must_match_the_actual_report() {
    let dir = fixture();
    let store = connect(&dir);
    let initial = store.create("review".into(), context("a")).unwrap();
    let (done, verification) = reviewed(&store, &initial, "crate");
    let mut other = verification.clone();
    other.report = other.source.clone();
    assert!(store.record(&done, Record::Verify(other)).is_err());
    let changed = store
        .record(&done, change(&store, verification.dependencies[0].clone()))
        .unwrap();
    assert!(store
        .record(&changed, Record::Verify(verification))
        .is_err());
    let (fresh, v) = reviewed(&store, &changed, "new");
    let accepted = store.record(&fresh, Record::Verify(v.clone())).unwrap();
    assert!(store.record(&accepted, Record::Verify(v)).is_err());
}

/// A single repair may close two concerns. Reopening or retiring one
/// preserves both the other disposition and the reasons that preceded it.
/// Mutation caught by accepting a conflicting disposition.
#[test]
fn resolutions_are_atomic_and_keep_reasons() {
    let dir = fixture();
    let store = connect(&dir);
    let mut work = store.create("repair".into(), context("a")).unwrap();
    let source = store.put(b"supporting material").unwrap();
    for reason in ["first", "second"] {
        work = store
            .record(
                &work,
                Record::Raise {
                    reason: reason.into(),
                    source: source.clone(),
                },
            )
            .unwrap();
    }
    let ids: Vec<_> = work
        .assessment()
        .unwrap()
        .obligations
        .into_iter()
        .map(|o| o.id)
        .collect();
    let decide = |concerns, disposition, why: &str| {
        Record::Decide(Resolution {
            concerns,
            disposition,
            reason: why.into(),
            source: source.clone(),
        })
    };
    let closed = store
        .record(
            &work,
            decide(ids.clone(), Disposition::Resolved, "same fix"),
        )
        .unwrap();
    assert!(closed
        .assessment()
        .unwrap()
        .obligations
        .iter()
        .all(|o| !o.open()));
    let one = vec![ids[0].clone()];
    let reopened = store
        .record(
            &closed,
            decide(one.clone(), Disposition::Reopened, "regression"),
        )
        .unwrap();
    assert!(store
        .record(&reopened, decide(ids, Disposition::Retired, "partial"))
        .is_err());
    assert_eq!(store.inspect(work.id()).unwrap().unwrap(), reopened);
    let retired = store
        .record(
            &reopened,
            decide(one, Disposition::Retired, "no longer applies"),
        )
        .unwrap();
    let view = retired.assessment().unwrap();
    assert!(!view.obligations[0].open());
    assert_eq!(
        view.obligations[0]
            .history
            .iter()
            .map(|r| r.reason.as_str())
            .collect::<Vec<_>>(),
        ["same fix", "regression", "no longer applies"]
    );
    assert_eq!(view.obligations[1].history.len(), 1);
}

/// A request that changed while queued must never be dispatched.
/// Mutation caught by reversing the reservation revision comparison.
#[test]
fn a_changed_request_cannot_be_claimed() {
    let dir = fixture();
    let store = connect(&dir);
    let work = store.create("queued".into(), context("a")).unwrap();
    let id = store.operation_id().unwrap();
    let input = store.put(b"request").unwrap();
    let action = Action {
        effect: Effect::Launch,
        input: input.clone(),
    };
    let ready = store
        .reserve(&work, id.clone(), "scope".into(), vec![action])
        .unwrap();
    let changed = store.record(&ready, change(&store, input)).unwrap();
    assert!(store.claim(&changed, &id, 0).is_err());
}
