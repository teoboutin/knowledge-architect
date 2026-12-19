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
        assert_eq!(
            store.claim_in(&_tx, &id, &runner, &runner).unwrap(),
            Claim::Acquired
        );
        std::process::exit(42);
    }
    match store.claim(&id, &runner, &runner) {
        Ok(Claim::Acquired) => (),
        Ok(Claim::Queued) if point == "capacity" => return,
        Ok(other) => panic!("unexpected {other:?}"),
        Err(error) => {
            assert!(error.contains("already claimed"), "{error}");
            assert_eq!(point, "race");
            return;
        }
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

#[test]
fn separate_projects_in_linked_checkouts_compete_for_one_place() {
    let (main, _keep, feature) = database::checkouts();
    let paths = [main.path().join("a"), feature.join("b")];
    let mut a = Store::open(&paths[0]).unwrap();
    let mut b = Store::open(&paths[1]).unwrap();
    start(&mut a);
    start(&mut b);
    a.set_capacity(1.try_into().unwrap()).unwrap();
    let children = paths.each_ref().map(|p| launch(p, "capacity"));
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    assert_eq!(
        paths.iter().filter(|p| p.join("launches").exists()).count(),
        1
    );
}

#[test]
fn waiting_for_an_answer_does_not_consume_a_released_place() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let actions: Vec<_> = (0..3)
        .map(|_| Action::Start(store.conversation_id().unwrap(), request(&store)))
        .collect();
    let op = store.submit("session", "ask", Sample(0), &actions).unwrap();
    let jobs = store.attempts(op.operation()).unwrap();
    let [a, b, c] = [&jobs[0].id, &jobs[1].id, &jobs[2].id];
    store
        .limit(op.operation(), Some(2.try_into().unwrap()))
        .unwrap();
    let other_store = Store::open(dir.path()).unwrap();
    let claim = |id, name| other_store.claim(id, name, name).unwrap();
    assert_eq!(claim(a, "a"), Claim::Acquired);
    assert_eq!(claim(b, "b"), Claim::Acquired);
    assert_eq!(claim(c, "c"), Claim::Queued);
    store
        .observe(a, "a", &fact("held", Fact::Acquired("slot".into())))
        .unwrap();
    store
        .observe(
            a,
            "a",
            &fact("answer", Fact::Answer(store.put(b"question").unwrap())),
        )
        .unwrap();
    store
        .finish(
            a,
            "a",
            &Receipt {
                code: Some(0),
                detail: None,
            },
        )
        .unwrap();
    store
        .observe(a, "a", &fact("stop", Fact::Stopped("verified".into())))
        .unwrap();
    assert_eq!(claim(c, "c"), Claim::Queued);
    store
        .observe(a, "a", &fact("free", Fact::Released("slot".into())))
        .unwrap();
    assert_eq!(claim(c, "c"), Claim::Acquired);
    assert!(store.claim(a, "again", "again").is_err());
    let (other, id) = start(&mut store);
    store.cancel(other.operation()).unwrap();
    assert_eq!(
        store.claim(&id, "runner", "scope").unwrap(),
        Claim::Cancelled
    );
    assert!(store.advance(&other, Sample(1), &[], &actions).is_err());
}
