//! Exercise delivery without provider credentials.
use super::*;

fn request() -> WorkerRequest {
    WorkerRequest {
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
        jobs: 3,
    }
}

fn replay(events: Vec<Event>) -> WorkerSession {
    let request = request();
    let mut session = WorkerSession::new(request.attempt.clone());
    Scripted(events.clone())
        .run(&request, &AtomicBool::new(false), &mut |e| {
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
    let report = Reply(WorkerResponse::Report("report".into()));
    assert_eq!(
        replay(vec![
            started.clone(),
            Session("session".into()),
            report.clone(),
            ok.clone()
        ])
        .response(),
        Some(&WorkerResponse::Report("report".into()))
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

/// A question or partial reply is available without counting as a report.
/// Mutation caught by accepting an empty report.
#[test]
fn missing_content_is_incomplete() {
    for wire in [
        r#"{"unfinished":"cargo test still running in the checkout"}"#,
        r#"{"partial":"read one file"}"#,
        r#"{"refusal":"scope"}"#,
        r#"{"question":{"question":"which?","alternatives":["one"],"evidence":"conflict"}}"#,
    ] {
        let reply: WorkerResponse = serde_json::from_str(wire).unwrap();
        let session = replay(vec![
            Event::Started("a".into()),
            Event::Reply(reply.clone()),
            Event::Exited(Some(0)),
        ]);
        assert_eq!(session.response(), Some(&reply));
        assert!(!matches!(reply, WorkerResponse::Report(_)));
    }
    assert!(replay(vec![
        Event::Started("a".into()),
        Event::Reply(WorkerResponse::Report(" ".into())),
        Event::Exited(Some(0))
    ])
    .response()
    .is_none());
    assert!(serde_json::from_str::<WorkerResponse>(r#"{"report":"x","partial":"y"}"#).is_err());
    assert!(replay(vec![
        Event::Started("a".into()),
        Event::Reply(WorkerResponse::Unfinished("\n".into())),
        Event::Exited(Some(0))
    ])
    .response()
    .is_none());
}

/// The prompt names the unfinished reply ahead of partial ones, the
/// obligation to finish and every leased path after the shared text.
/// Mutation caught by dropping the target from the brief.
#[test]
fn brief_carries_the_environment() {
    let req = request();
    let prompt = req.prompt();
    let unfinished = prompt.find(r#"{"unfinished":"#).unwrap();
    assert!(unfinished < prompt.find(r#"{"partial":"#).unwrap());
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
    assert!(prompt.ends_with("Build jobs: 3"));
}

/// Relative paths or no build jobs cannot launch.
/// Mutation caught by accepting a relative target.
#[test]
fn environment_is_validated() {
    for change in [
        |e: &mut WorkerEnvironment| e.scratch = "scratch".into(),
        |e: &mut WorkerEnvironment| e.checkout = "checkout".into(),
        |e: &mut WorkerEnvironment| e.target = "target".into(),
        |e: &mut WorkerEnvironment| e.jobs = 0,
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
    let mut session = WorkerSession::new("one".into());
    assert!(session.observe("two", Event::Timeout).is_err());
    let mut backend = Scripted(vec![Event::Started("a".into()), Event::Exited(Some(0))]);
    let mut req = request();
    let cancel = AtomicBool::new(true);
    backend
        .run(&req, &cancel, &mut |e| session.observe("one", e))
        .unwrap();
    assert_eq!(session.events(), [Event::Cancelled]);
    cancel.store(false, Ordering::Relaxed);
    req.scope.clear();
    assert!(backend
        .run(&req, &cancel, &mut |_| panic!("unexpected launch"))
        .is_err());
    let mut calls = 0;
    assert!(backend
        .run(&request(), &cancel, &mut |_| {
            calls += 1;
            Err("write failed".into())
        })
        .is_err());
    assert_eq!(calls, 1);
}

#[cfg(unix)]
mod supervision;
