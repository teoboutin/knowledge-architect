//! Each contender runs the test executable again with an isolated connection.
//! Exiting without unwinding leaves SQLite to recover an interrupted transaction.
use super::*;
use std::io::Write;
use std::process::{Child, Stdio};

const PROJECT: &str = "KLARCH_TEST_CLAIM_PROJECT";

fn launch(project: &Path, point: &str) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::contention::contender"])
        .env(PROJECT, project)
        .env("KLARCH_TEST_POINT", point)
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

#[test]
fn contender() {
    let Some(path) = std::env::var_os(PROJECT) else {
        return;
    };
    let project = Path::new(&path);
    let point = std::env::var("KLARCH_TEST_POINT").unwrap();
    let store = Store::open(project).unwrap();
    let operation = store.recent("session", 1).unwrap().remove(0).operation;
    let id = store.attempts(&operation).unwrap().remove(0).id;
    let runner = std::process::id().to_string();
    if point == "uncommitted" {
        let _tx = store.db.unchecked_transaction().unwrap();
        store.claim(&id, &runner, &runner).unwrap();
        std::process::exit(42);
    }
    if let Err(error) = store.claim(&id, &runner, &runner) {
        assert!(error.contains("already claimed"), "{error}");
        assert_eq!(point, "race");
        return;
    }
    if point == "committed" {
        std::process::exit(42)
    }
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(project.join("launches"))
        .unwrap();
    writeln!(file, "{runner}").unwrap();
    file.sync_all().unwrap();
    if point == "launched" {
        std::process::exit(42)
    }
}

#[test]
fn only_an_uncommitted_claim_allows_another_runner() {
    for (point, expected) in [("uncommitted", 1), ("committed", 0), ("launched", 1)] {
        let dir = repo();
        let mut store = Store::open(dir.path()).unwrap();
        let (initial, id) = start(&mut store);
        assert_eq!(launch(dir.path(), point).wait().unwrap().code(), Some(42));
        let children: Vec<_> = (0..8).map(|_| launch(dir.path(), "race")).collect();
        for mut child in children {
            assert!(child.wait().unwrap().success())
        }
        let saved = store.attempts(initial.operation()).unwrap().remove(0);
        let (winner, scope) = saved.claim.unwrap();
        let path = dir.path().join("launches");
        if expected == 0 {
            assert!(!path.exists())
        } else {
            assert_eq!(fs::read_to_string(path).unwrap(), format!("{winner}\n"))
        }
        let retry = Action::Retry(id.clone());
        store
            .finish(
                &id,
                &scope,
                &Receipt {
                    code: None,
                    detail: Some("interrupted".into()),
                },
            )
            .unwrap();
        let advance = |store: &mut Store| {
            let snapshot = store.attempts(initial.operation()).unwrap().remove(0);
            store.advance(
                &initial,
                Sample(1),
                &[&snapshot],
                std::slice::from_ref(&retry),
            )
        };
        assert!(advance(&mut store).is_err());
        store
            .observe(
                &id,
                &scope,
                &fact("stop", Fact::Stopped("waited for all child exits".into())),
            )
            .unwrap();
        advance(&mut store).unwrap();
        let saved = store.attempts(initial.operation()).unwrap();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[1].id.number, 2);
        assert_eq!(saved[1].request, saved[0].request);
        assert!(saved[1].claim.is_none());
    }
}
