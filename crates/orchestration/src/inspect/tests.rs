use super::*;
use crate::ground::tests::{deliver, report, repository, state};
use knowledge_architect_methodology::DeliveryBudget;
use knowledge_architect_work::{Action, Authority, Effect, Event, Question};

/// Subject filtering cannot hide a light demand. Check the original
/// report, then invalidate coverage and refuse its projection.
/// Mutation probe removes open obligations from inspection.
#[test]
fn light_demand_survives_subject_filter() {
    let (_dir, store, work) = repository();
    let id = store.operation_id().unwrap();
    let search = state();
    let reserved = search.reserve(&store, &work, id.clone()).unwrap();
    let raw = report("first", "- first | keep this constraint");
    let first = deliver(&store, &reserved, &id, 0, &raw);
    let complete = deliver(&store, &first, &id, 1, &report("second", "- second | none"));
    let (saved, _) = search.publish(&store, &complete, &id).unwrap();
    let subject = Some("whole-work");
    let view = inspect(&store, &saved, subject, None).unwrap();
    assert!(view.units[0].contains("keep this constraint"));
    assert!(view
        .units
        .iter()
        .any(|u| u.contains("verdicts-whole-work.md")));
    assert!(view.page(None, DeliveryBudget::default()).is_ok());
    let assessment = saved.assessment().unwrap();
    let v = &assessment.evidence[0];
    let digest = Some(v.verification.report.digest());
    assert!(inspect(&store, &saved, None, digest)
        .unwrap()
        .units
        .iter()
        .any(|u| u.contains(&raw)));
    let changed = store
        .record(
            &saved,
            Record::Change {
                input: v.request.clone(),
                source: store.put(b"updated").unwrap(),
                reason: "input changed".into(),
            },
        )
        .unwrap();
    assert!(inspect(&store, &changed, subject, None).is_err());
    assert!(inspect(&store, &changed, None, None)
        .unwrap()
        .units
        .iter()
        .any(|u| u.contains("Stale after")));
}

/// Select only journal-backed sources and include the unanswered question
/// even while looking at its evidence. Empty candidate lists are pageable.
/// Mutation probe omits question sources from the reachable set.
#[test]
fn reachable_question() {
    let (_dir, store, work) = repository();
    let id = store.operation_id().unwrap();
    let work = store
        .reserve(
            &work,
            id.clone(),
            "probe".into(),
            vec![Action {
                effect: Effect::Launch,
                input: store.put(b"run").unwrap(),
            }],
        )
        .unwrap();
    let (work, dispatch) = store.claim(&work, &id, 0).unwrap();
    let source = store.put(b"original evidence").unwrap();
    let (work, _) = store
        .observe(
            &work,
            Event {
                id: "q1".into(),
                attempt: dispatch.attempt,
                observation: Observation::Question(Question {
                    text: "why?".into(),
                    alternatives: vec![],
                    required: Authority::Main,
                    source: source.clone(),
                }),
            },
        )
        .unwrap();
    let view = inspect(&store, &work, None, Some(source.digest())).unwrap();
    assert!(view.units[0].contains("Question q1"));
    assert!(view.units.iter().any(|u| u.contains("original evidence")));
    let unreferenced = store.put(b"unrelated").unwrap();
    assert!(inspect(&store, &work, None, Some(unreferenced.digest())).is_err());
    assert!(candidates(&[])
        .unwrap()
        .page(None, DeliveryBudget::default())
        .is_ok());
    assert!(candidates(&[work]).unwrap().units[0].contains("ground"));
}
