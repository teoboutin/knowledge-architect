//! Exercise independent lifetimes with this test executable as both
//! coordinator and runner. A local shell supplies deterministic wire events.
use super::*;
use knowledge_architect_agents::{Backend, Conversation, Decoder, Event, Prepared, WorkerRequest};
use std::path::Path;
use std::time::{Duration, Instant};

const ROOT: &str = "KLARCH_TEST_BATCH";
const ID: &str = "KLARCH_TEST_RUNNER";

struct Local;
impl Decoder for Local {
    fn record(&mut self, line: &[u8]) -> Vec<Event> {
        let name = std::str::from_utf8(line).unwrap();
        match name {
            "question" => vec![Event::Reply(format!("{QUESTION}\nWhich?"))],
            "answer" => vec![Event::Reply("done".into())],
            _ => vec![Event::Session(name.into())],
        }
    }
    fn finish(&mut self) -> Vec<Event> {
        vec![]
    }
}
struct Fixture<'a>(&'a Path);
impl Backend for Fixture<'_> {
    fn target(&self, _: &str) -> Target {
        Target {
            harness: "test".into(),
            model: None,
        }
    }
    fn prepare(&self, req: &WorkerRequest) -> Result<Prepared, String> {
        let expected = match &req.conversation {
            Conversation::Start => req.scope.clone(),
            Conversation::Continue(binding) => binding.confirmed.clone().unwrap(),
        };
        let mut command = Command::new("/bin/sh");
        req.environment.apply(&mut command);
        command
            .args([
                "-c",
                r#"
            echo "$2" >> "$1/starts"
            echo "$3"
            if test "$2" = A; then echo question; exit; fi
            if test "$2" = B; then
                while ! test -f "$1/finish"; do sleep 0.1; done
            fi
            echo answer
        "#,
                "worker",
            ])
            .arg(self.0)
            .arg(&req.scope)
            .arg(&expected);
        Ok(Prepared {
            command,
            input: req.prompt(),
            expected: Some(expected),
            decoder: Box::new(Local),
        })
    }
}
fn child(root: &Path) -> Command {
    let mut cmd = Command::new("/proc/self/exe");
    cmd.args(["--exact", "investigations::tests::processes::internal"])
        .env(ROOT, root);
    cmd
}

#[test]
fn internal() {
    let Some(path) = std::env::var_os(ROOT) else {
        return;
    };
    let root = Path::new(&path);
    let mut db = Store::open(root).unwrap();
    let op = db.recent("group", 1).unwrap().remove(0).operation;
    if let Ok(id) = std::env::var(ID) {
        run_one(
            &mut db,
            &op,
            &serde_json::from_str(&id).unwrap(),
            &Fixture(root),
            Duration::from_secs(30),
        )
        .unwrap();
    } else {
        coordinate(
            &mut db,
            &op,
            |id| {
                child(root)
                    .env(ID, serde_json::to_string(id).unwrap())
                    .spawn()
                    .map_err(|e| e.to_string())
            },
            |_| Ok(Box::new(Local)),
        )
        .unwrap();
    }
}

fn until(mut f: impl FnMut() -> bool) {
    let start = Instant::now();
    while !f() {
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "timed out waiting for batch"
        );
        std::thread::sleep(Duration::from_millis(100))
    }
}

#[test]
#[allow(clippy::print_stderr, reason = "report absence of a user manager")]
fn coordinator_loss_and_racing_recovery() {
    if !Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("Skipping coordinator trial without a systemd user manager");
        return;
    }
    let (dir, _, _) = crate::ground::tests::repository();
    let root = dir.path();
    let mut db = Store::open(root).unwrap();
    let subject = knowledge_architect_git::rev_parse(root, "HEAD").unwrap();
    let assignments = ["A", "B", "C"].map(|role| assignment(role, &subject));
    let initial = Batch::start(
        &mut db,
        "group",
        "investigate",
        Purpose::Review,
        &assignments,
        Some(2.try_into().unwrap()),
    )
    .unwrap();
    let op = initial.operation();
    let mut first = child(root).spawn().unwrap();
    until(|| {
        let state = db.checkpoint::<Batch>(op).unwrap().state;
        delivered(&state.members[0]) == Some(Delivery::Question)
            && delivered(&state.members[2]) == Some(Delivery::Report)
            && db.attempts(op).unwrap()[1].binding.confirmed.is_some()
    });
    first.kill().unwrap();
    first.wait().unwrap();
    let previous = &initial.state.members[0].exchange;
    follow_up(&mut db, op, previous, &assignment("follow", &subject)).unwrap();
    let mut left = child(root).spawn().unwrap();
    let mut right = child(root).spawn().unwrap();
    until(|| {
        db.checkpoint::<Batch>(op).unwrap().state.members[0]
            .outcome
            .is_some()
    });
    std::fs::write(root.join("finish"), "").unwrap();
    until(|| left.try_wait().unwrap().is_some() && right.try_wait().unwrap().is_some());
    assert!(left.wait().unwrap().success() && right.wait().unwrap().success());
    let saved = db.checkpoint::<Batch>(op).unwrap().state;
    assert_eq!(saved.reports().unwrap().len(), 3);
    let launches = std::fs::read_to_string(root.join("starts")).unwrap();
    let mut roles: Vec<_> = launches.lines().collect();
    roles.sort_unstable();
    assert_eq!(roles, ["A", "B", "C", "follow"]);
}
