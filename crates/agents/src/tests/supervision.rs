//! Drive the supervisor with controlled shell processes.
use super::*;
use crate::process::execute;
use rustix::process::{kill_process_group, Pid, Signal};

fn shell(script: &str, env: &WorkerEnvironment) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    env.apply(&mut command);
    command
}

/// Run a script, stop anything left in its group and return the events.
fn supervise(script: &str, timeout: Duration, cancel: bool) -> Vec<Event> {
    let dir = tempfile::tempdir().unwrap();
    let env = environment(dir.path().to_owned());
    std::fs::create_dir(&env.scratch).unwrap();
    let mut events = Vec::new();
    let mut session = WorkerSession::new("one".into());
    execute(
        &mut shell(script, &env),
        "",
        "test",
        timeout,
        &AtomicBool::new(cancel),
        &mut |event| {
            events.push(event.clone());
            session.observe("one", event)
        },
        |bytes| {
            let text = String::from_utf8_lossy(bytes).into_owned();
            Ok(vec![Event::Reply(match text.strip_prefix("unfinished:") {
                Some(rest) => WorkerResponse::Unfinished(rest.into()),
                None => WorkerResponse::Report(text),
            })])
        },
    )
    .unwrap();
    if let Some(Event::Started(launch)) = events.first() {
        let pid = launch["pid=".len()..].split(' ').next().unwrap();
        let group = Pid::from_raw(pid.parse().unwrap()).unwrap();
        let _ = kill_process_group(group, Signal::KILL);
    }
    assert_eq!(session.events(), events);
    events
}

fn response(events: &[Event]) -> Option<WorkerResponse> {
    let mut session = WorkerSession::new("one".into());
    for event in events {
        session.observe("one", event.clone()).unwrap();
    }
    session.response().cloned()
}

/// A clean exit with a reply and no remaining group member delivers.
/// Children see scratch, the assigned target and job count, and no
/// inherited Git location.
/// Mutation caught by omitting the target variable.
#[test]
fn clean_exit_in_the_environment() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path().canonicalize().unwrap();
    let env = environment(dir.clone());
    std::fs::create_dir(&env.scratch).unwrap();
    let mut command = Command::new("sh");
    command.env("GIT_DIR", &dir).args([
        "-c",
        r#"printf '%s|%s|%s|%s' "$PWD" "$CARGO_TARGET_DIR" "$CARGO_BUILD_JOBS" "${GIT_DIR-none}""#,
    ]);
    env.apply(&mut command);
    let mut events = Vec::new();
    execute(
        &mut command,
        "",
        "test",
        Duration::from_secs(10),
        &AtomicBool::new(false),
        &mut |e| {
            events.push(e);
            Ok(())
        },
        |bytes| {
            Ok(vec![Event::Reply(WorkerResponse::Report(
                String::from_utf8_lossy(bytes).into(),
            ))])
        },
    )
    .unwrap();
    let expected = format!("{}|{}|3|none", env.scratch.display(), env.target.display());
    assert!(matches!(
        &events[..],
        [Event::Started(_), Event::Reply(_), Event::Exited(Some(0))]
    ));
    assert_eq!(response(&events), Some(WorkerResponse::Report(expected)));
}

/// A missing executable starts nothing.
/// Mutation caught by reporting the launch error as a failure.
#[test]
fn no_launch() {
    let dir = tempfile::tempdir().unwrap();
    let env = environment(dir.path().to_owned());
    let mut command = Command::new(dir.path().join("missing"));
    env.apply(&mut command);
    let mut events = Vec::new();
    execute(
        &mut command,
        "",
        "test",
        Duration::from_secs(10),
        &AtomicBool::new(false),
        &mut |e| {
            events.push(e);
            Ok(())
        },
        |_| Ok(vec![]),
    )
    .unwrap();
    assert!(matches!(&events[..], [Event::NotStarted(_)]));
}

/// A reported unfinished job is delivered as such and never as a report.
/// Mutation caught by decoding unfinished work as a report.
#[test]
fn reported_unfinished_work() {
    let events = supervise(
        "printf 'unfinished:build in checkout'",
        Duration::from_secs(10),
        false,
    );
    assert_eq!(
        response(&events),
        Some(WorkerResponse::Unfinished("build in checkout".into()))
    );
}

/// A child left running in the group invalidates the delivery even with a
/// clean exit and a report.
/// Mutation caught by skipping the group check after a clean exit.
#[test]
fn surviving_child() {
    let events = supervise("sleep 30 & printf done", Duration::from_secs(10), false);
    assert!(matches!(
        &events[..],
        [
            Event::Started(_),
            Event::Reply(_),
            Event::Exited(Some(0)),
            Event::Surviving(_)
        ]
    ));
    assert_eq!(response(&events), None);
}

/// Expiry stops the whole group, including a background child.
/// Mutation caught by stopping only the leader.
#[test]
fn timeout_stops_the_group() {
    let events = supervise("sleep 30 & sleep 30", Duration::ZERO, false);
    assert!(matches!(
        &events[..],
        [
            Event::Started(_),
            Event::Timeout,
            Event::Reply(_),
            Event::Exited(None)
        ]
    ));
    assert_eq!(response(&events), None);
}

/// Cancellation stops the group and offers no response.
/// Mutation caught by ignoring the cancel flag.
#[test]
fn cancellation_stops_the_group() {
    let events = supervise("sleep 30 & sleep 30", Duration::from_secs(10), true);
    assert!(matches!(
        &events[..],
        [
            Event::Started(_),
            Event::Cancelled,
            Event::Reply(_),
            Event::Exited(None)
        ]
    ));
    assert_eq!(response(&events), None);
}
