//! Exercise delivery without provider credentials.
use super::*;

fn request() -> WorkerRequest {
    WorkerRequest {
        outputs: vec![],
        conversation: Conversation::Start,
        target: Target {
            harness: "scripted".into(),
            model: None,
        },
        attempt: "one".into(),
        role: "search".into(),
        instructions: "read".into(),
        contract: "list matches".into(),
        revision: "tree".into(),
        scope: "docs".into(),
        environment: environment(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        timeout: Duration::from_secs(2),
    }
}

fn environment(root: PathBuf) -> WorkerEnvironment {
    WorkerEnvironment {
        scratch: root.join("scratch"),
        checkout: root.join("checkout"),
        target: root.join("checkout/target"),
    }
}

fn replay(events: Vec<Event>) -> AttemptEvents {
    let request = request();
    let mut session = AttemptEvents::new(request.attempt.clone());
    Scripted(events.clone())
        .exchange(&request, &AtomicBool::new(false), &mut |e| {
            session.observe(&request.attempt, e)
        })
        .unwrap();
    assert_eq!(session.events(), events);
    session
}

/// A successful exit cannot replace a reply. Ambiguous or failed delivery
/// cannot promote even a plausible report.
/// Mutation caught by fabricating a reply on clean exit.
#[test]
fn exit_is_not_delivery() {
    use Event::*;
    let started = Started("process".into());
    let ok = Exited(Some(0));
    let report = Reply("report".into());
    assert_eq!(
        replay(vec![
            started.clone(),
            Session("session".into()),
            report.clone(),
            ok.clone()
        ])
        .response(),
        Some("report")
    );
    assert!(replay(vec![started.clone(), ok.clone()])
        .response()
        .is_none());
    for bad in [
        Timeout,
        Cancelled,
        Failure("error".into()),
        report.clone(),
        Exited(Some(1)),
        started.clone(),
    ] {
        assert!(
            replay(vec![started.clone(), report.clone(), bad, ok.clone()])
                .response()
                .is_none()
        );
    }
    for last in [Exited(None), Exited(Some(1)), Timeout, Cancelled] {
        assert!(replay(vec![started.clone(), report.clone(), last])
            .response()
            .is_none());
    }
}

/// Only a standalone marker at the beginning requests intervention.
#[test]
fn intervention_preserves_original_text() {
    let prose = "Result\n[klarch:question]\nexample";
    assert_eq!(interpret(prose), Reply::Text(prose));
    let original = " \n[klarch:question]\r\nWhich?\nFindings";
    assert_eq!(
        interpret(original),
        Reply::Question {
            original,
            body: "Which?\nFindings"
        }
    );
    for damaged in [
        "",
        "[klarch:question]\n ",
        "[klarch:question",
        "[klarch:question] what?",
        "[klarch:qustion]",
    ] {
        assert_eq!(interpret(damaged), Reply::Ambiguous(damaged));
    }
}

#[test]
fn brief_carries_the_environment() {
    let req = request();
    let prompt = req.prompt();
    assert!(prompt.contains(QUESTION));
    assert!(prompt.contains("Finish or stop every command you started"));
    let shared = prompt.find("Input revision").unwrap();
    for path in [
        &req.environment.scratch,
        &req.environment.checkout,
        &req.environment.target,
    ] {
        assert!(prompt[shared..].contains(&*path.to_string_lossy()));
        assert!(!prompt[..shared].contains(&*path.to_string_lossy()));
    }
    assert!(prompt.ends_with(&format!("Target: {}", req.environment.target.display())));
    assert!(!prompt.contains("CARGO_BUILD_JOBS"));
    assert!(!prompt.contains("Build jobs"));
}

/// Relative paths cannot launch.
/// Mutation caught by accepting a relative target.
#[test]
fn environment_is_validated() {
    for change in [
        |e: &mut WorkerEnvironment| e.scratch = "scratch".into(),
        |e: &mut WorkerEnvironment| e.checkout = "checkout".into(),
        |e: &mut WorkerEnvironment| e.target = "target".into(),
    ] {
        let mut req = request();
        change(&mut req.environment);
        assert!(req.validate().is_err());
    }
    let env = request().environment;
    assert_eq!(env.writable(), [env.checkout.as_path()]);
    let outside = WorkerEnvironment {
        target: "/elsewhere/target".into(),
        ..env.clone()
    };
    assert_eq!(
        outside.writable(),
        [
            env.checkout.as_path(),
            std::path::Path::new("/elsewhere/target")
        ]
    );
}

/// A cancelled or incomplete request dispatches nothing. Observations from
/// another attempt cannot enter a session.
/// Mutation caught by dropping attempt comparison.
#[test]
fn dispatch_and_correlation() {
    let mut session = AttemptEvents::new("one".into());
    assert!(session.observe("two", Event::Timeout).is_err());
    let mut backend = Scripted(vec![Event::Started("a".into()), Event::Exited(Some(0))]);
    let mut req = request();
    let cancel = AtomicBool::new(true);
    backend
        .exchange(&req, &cancel, &mut |e| session.observe("one", e))
        .unwrap();
    assert_eq!(session.events(), [Event::Cancelled]);
    cancel.store(false, Ordering::Relaxed);
    req.scope.clear();
    assert!(backend
        .exchange(&req, &cancel, &mut |_| panic!("unexpected launch"))
        .is_err());
    let mut calls = 0;
    assert!(backend
        .exchange(&request(), &cancel, &mut |_| {
            calls += 1;
            Err("write failed".into())
        })
        .is_err());
    assert_eq!(calls, 1);
}

#[cfg(unix)]
mod supervision;

/// Follow up on a changed revision after a failed launch. A replay uses
/// the recorded attempts and has no access to the backend.
#[test]
fn reassessment_keeps_the_context_across_a_launch_failure() {
    let conversation = ConversationId("review".into());
    let mut recorded = Vec::new();
    let mut binding = Binding {
        harness: "scripted".into(),
        requested: None,
        confirmed: None,
        location: None,
    };
    for (position, number, revision, outcome) in [
        (1, 1, "A", Some("defect")),
        (2, 1, "B", None),
        (2, 2, "B", Some("resolved")),
    ] {
        let id = AttemptId {
            exchange: ExchangeId {
                conversation: conversation.clone(),
                position,
            },
            number,
        };
        let mut req = request();
        req.attempt = serde_json::to_string(&id).unwrap();
        req.revision = revision.into();
        if position == 2 {
            req.scope = "Check the repair at B".into();
            req.environment = environment(req.environment.scratch.join("another-slot"));
            req.conversation = Conversation::Continue(binding.clone());
            assert_eq!(
                req.conversation.handle("scripted").unwrap(),
                Some("confirmed")
            );
            assert!(req.prompt().contains("another-slot"));
        }
        let events = match outcome {
            Some(answer) => vec![
                Event::Started("process".into()),
                Event::Session("confirmed".into()),
                Event::Reply(answer.into()),
                Event::Exited(Some(0)),
            ],
            None => vec![Event::NotStarted("missing client".into())],
        };
        let mut attempt = AttemptEvents::new(req.attempt.clone());
        Scripted(events)
            .exchange(&req, &AtomicBool::new(false), &mut |event| {
                if let Event::Session(handle) = &event {
                    binding.confirmed = Some(handle.clone());
                }
                attempt.observe(&req.attempt, event)
            })
            .unwrap();
        recorded.push((id, attempt));
    }
    assert_eq!(recorded[1].0.exchange, recorded[2].0.exchange);
    assert_eq!(
        recorded
            .iter()
            .map(|(_, a)| a.response())
            .collect::<Vec<_>>(),
        [Some("defect"), None, Some("resolved")]
    );
}

mod files;
