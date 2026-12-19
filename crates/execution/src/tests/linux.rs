use super::*;
use knowledge_architect_agents::{Decoder, Event, Prepared};
use std::time::{Duration, Instant};
use supervision::{reconcile, reserve, Reservation};
const PROJECT: &str = "KLARCH_SCOPE_FIXTURE";

struct Lines;
impl Decoder for Lines {
    fn record(&mut self, line: &[u8]) -> Vec<Event> {
        match line {
            b"native" => vec![Event::Session("native".into())],
            b"answer" => vec![Event::Reply("answer".into())],
            _ => panic!("unexpected output"),
        }
    }
    fn finish(&mut self) -> Vec<Event> {
        vec![]
    }
}
#[allow(clippy::print_stderr, reason = "explain a skipped platform test")]
fn available() -> bool {
    if Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return true;
    }
    eprintln!("Skipping Linux scope trial without a systemd user manager");
    false
}

fn prepare(project: &Path, script: &str) -> Prepared {
    let mut command = Command::new("/bin/sh");
    command
        .current_dir(project)
        .args(["-c", script, "worker", "$HOME"]);
    Prepared {
        command,
        input: "native\n".into(),
        expected: Some("native".into()),
        decoder: Box::new(Lines),
    }
}

#[test]
fn separate_runner() {
    let Some(path) = std::env::var_os(PROJECT) else {
        return;
    };
    let project = Path::new(&path);
    let mut db = Store::open(project).unwrap();
    let op = db.recent("session", 1).unwrap().remove(0).operation;
    let id = db.attempts(&op).unwrap().remove(0).id;
    let Reservation::Ready(runner) = reserve(&db, &op, &id).unwrap() else {
        panic!()
    };
    let worker = prepare(
        project,
        r#"
        echo start >>launches
        test "$1" = '$HOME' || exit 12
        cat
        for i in $(seq 1 400); do
            if test -e finish; then echo answer; exit 7; fi
            sleep 0.05
        done
        exit 13
    "#,
    );
    runner
        .execute(&mut db, worker, Duration::from_secs(30))
        .unwrap();
}

fn until(mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "condition never reached"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn runner_loss_does_not_lose_the_live_session_or_launch_again() {
    if !available() {
        return;
    }
    let dir = repo();
    let mut db = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut db);
    let op = initial.operation();
    let mut runner = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::linux::separate_runner"])
        .env(PROJECT, dir.path())
        .spawn()
        .unwrap();
    until(|| db.attempts(op).unwrap()[0].binding.confirmed.as_deref() == Some("native"));
    assert!(reconcile(&mut db, op, &id, &mut Lines)
        .unwrap_err()
        .contains("runner can still launch"));
    runner.kill().unwrap();
    runner.wait().unwrap();
    assert!(reconcile(&mut db, op, &id, &mut Lines)
        .unwrap_err()
        .contains("still active"));
    fs::write(dir.path().join("finish"), "").unwrap();
    until(|| reconcile(&mut db, op, &id, &mut Lines).is_ok());
    let saved = db.attempts(op).unwrap().remove(0);
    assert_eq!(saved.receipt.unwrap().code, None);
    assert!(saved
        .observations
        .iter()
        .any(|o| matches!(&o.fact,Fact::Answer(a) if db.read(a).unwrap()==b"answer")));
    assert_eq!(
        fs::read_to_string(dir.path().join("launches")).unwrap(),
        "start\n"
    );
    assert!(reserve(&db, op, &id).is_err());
}

#[test]
fn answer_and_exit_are_independent() {
    if !available() {
        return;
    }
    for (script, code, answer) in [("cat; echo answer; exit 7", 7, true), ("cat", 0, false)] {
        let dir = repo();
        let mut db = Store::open(dir.path()).unwrap();
        let (initial, id) = start(&mut db);
        let op = initial.operation();
        let Reservation::Ready(runner) = reserve(&db, op, &id).unwrap() else {
            panic!()
        };
        runner
            .execute(
                &mut db,
                prepare(dir.path(), script),
                Duration::from_secs(10),
            )
            .unwrap();
        let saved = db.attempts(op).unwrap().remove(0);
        assert_eq!(saved.receipt.unwrap().code, Some(code));
        assert_eq!(saved.binding.confirmed.as_deref(), Some("native"));
        assert_eq!(
            saved
                .observations
                .iter()
                .any(|o| matches!(o.fact, Fact::Answer(_))),
            answer
        );
        assert!(!saved
            .observations
            .iter()
            .any(|o| matches!(o.fact, Fact::Gap(_))));
    }
}

#[test]
fn unavailable_manager_refuses_before_claim() {
    let dir = repo();
    let mut db = Store::open(dir.path()).unwrap();
    let (initial, _) = start(&mut db);
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::linux::missing_bus"])
        .env(PROJECT, dir.path())
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/klarch-test",
        )
        .env("XDG_RUNTIME_DIR", dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    assert!(db.attempts(initial.operation()).unwrap()[0].claim.is_none());
}

#[test]
fn missing_bus() {
    let Some(path) = std::env::var_os(PROJECT) else {
        return;
    };
    let db = Store::open(Path::new(&path)).unwrap();
    let op = db.recent("session", 1).unwrap().remove(0).operation;
    let id = db.attempts(&op).unwrap().remove(0).id;
    assert!(reserve(&db, &op, &id).is_err());
}

#[test]
fn cancellation_stops_a_claimed_worker() {
    if !available() {
        return;
    }
    let dir = repo();
    let mut db = Store::open(dir.path()).unwrap();
    let (initial, _) = start(&mut db);
    let op = initial.operation();
    let mut runner = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::linux::separate_runner"])
        .env(PROJECT, dir.path())
        .spawn()
        .unwrap();
    until(|| db.attempts(op).unwrap()[0].binding.confirmed.is_some());
    db.cancel(op).unwrap();
    until(|| runner.try_wait().unwrap().is_some());
    assert!(runner.wait().unwrap().success());
    let saved = db.attempts(op).unwrap().remove(0);
    assert!(saved
        .receipt
        .unwrap()
        .detail
        .unwrap()
        .starts_with("cancelled"));
    assert!(saved
        .observations
        .iter()
        .any(|o| matches!(o.fact, Fact::Stopped(_))));
}

#[test]
fn descendants_keep_the_scope_after_leader_exit() {
    if !available() {
        return;
    }
    let dir = repo();
    let mut db = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut db);
    let op = initial.operation();
    let Reservation::Ready(runner) = reserve(&db, op, &id).unwrap() else {
        panic!()
    };
    let worker = prepare(
        dir.path(),
        "cat; echo answer; sleep 3 </dev/null >/dev/null 2>&1 & exit 0",
    );
    assert!(runner
        .execute(&mut db, worker, Duration::from_secs(10))
        .unwrap_err()
        .contains("still active"));
    let saved = db.attempts(op).unwrap().remove(0);
    assert!(saved.receipt.is_none());
    assert!(saved
        .observations
        .iter()
        .any(|o| matches!(o.fact, Fact::Answer(_))));
    assert!(!saved
        .observations
        .iter()
        .any(|o| matches!(o.fact, Fact::Stopped(_))));
}

#[test]
fn truncated_diagnostics_do_not_erase_the_reply() {
    if !available() {
        return;
    }
    let dir = repo();
    let mut db = Store::open(dir.path()).unwrap();
    let (initial, id) = start(&mut db);
    let op = initial.operation();
    let Reservation::Ready(runner) = reserve(&db, op, &id).unwrap() else {
        panic!()
    };
    let worker = prepare(
        dir.path(),
        "cat; echo answer; head -c 17000000 /dev/zero >&2; kill -TERM $$",
    );
    runner
        .execute(&mut db, worker, Duration::from_secs(10))
        .unwrap();
    let saved = db.attempts(op).unwrap().remove(0);
    assert_eq!(saved.receipt.unwrap().detail.as_deref(), Some("signal 15"));
    assert!(saved
        .observations
        .iter()
        .any(|o| matches!(o.fact, Fact::Answer(_))));
    assert!(saved
        .observations
        .iter()
        .any(|o| matches!(&o.fact,Fact::Gap(s) if s.contains("stderr"))));
}
