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
            &[],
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

#[allow(clippy::print_stderr, reason = "report absence of a user manager")]
fn has_manager() -> bool {
    if !Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("Skipping coordinator trial without a systemd user manager");
        return false;
    }
    true
}

#[test]
fn coordinator_loss_and_racing_recovery() {
    if !has_manager() {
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

#[test]
fn preparation_serializes_only_the_builds() {
    if !has_manager() {
        return;
    }
    let (dir, _, _) = crate::ground::tests::repository();
    let root = dir.path();
    let mut db = Store::open(root).unwrap();
    let subject = knowledge_architect_git::rev_parse(root, "HEAD").unwrap();
    let mut jobs = ["one", "two", "free", "broken"].map(|role| assignment(role, &subject));
    for job in &mut jobs[..2] {
        job.brief.preparation = Some(
            r#"
            set -eu
            test -f .git
            test -n "$CARGO_TARGET_DIR"
            mkdir "$BUILD_ROOT/busy"
            echo "$CARGO_TARGET_DIR" >> "$BUILD_ROOT/built"
            while ! test -e "$BUILD_ROOT/go"; do sleep 0.1; done
            rmdir "$BUILD_ROOT/busy"
            echo ready
        "#
            .into(),
        );
    }
    jobs[3].brief.preparation = Some("echo failure >&2; exit 1".into());
    let initial = Batch::start(&mut db, "group", "prepare", Purpose::Review, &jobs, None).unwrap();
    let mut driver = child(root).env("BUILD_ROOT", root).spawn().unwrap();
    let starts = || std::fs::read_to_string(root.join("starts")).unwrap_or_default();
    until(|| {
        root.join("busy").exists()
            && starts().contains("free")
            && db
                .attempts(initial.operation())
                .unwrap()
                .iter()
                .filter(|a| {
                    a.observations
                        .iter()
                        .any(|o| matches!(o.fact, Fact::Acquired(_)))
                })
                .count()
                == 4
    });
    assert_eq!(starts(), "free\n");
    std::fs::write(root.join("go"), "").unwrap();
    until(|| driver.try_wait().unwrap().is_some());
    assert!(driver.wait().unwrap().success());
    let state = db.checkpoint::<Batch>(initial.operation()).unwrap().state;
    for member in &state.members[..3] {
        assert_eq!(delivered(member), Some(Delivery::Report), "{member:?}");
    }
    let failure = state.members[3].outcome.as_ref().unwrap();
    assert!(
        failure.gaps.iter().any(|g| g.contains("preparation")),
        "{failure:?}"
    );
    assert!(!starts().contains("broken"));
    let targets = std::fs::read_to_string(root.join("built")).unwrap();
    assert_eq!(
        targets
            .lines()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        2
    );
}
