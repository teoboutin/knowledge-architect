//! Open, inspect and share the execution database across real checkouts.
use super::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Run git in `dir`, isolated from the caller's repository and hooks.
pub(super) fn git(dir: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
    ] {
        command.env_remove(var);
    }
    let out = command
        .current_dir(dir)
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=no-hooks",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repository with committed projects `a` and `b` and a linked checkout of it.
pub(super) fn checkouts() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let main = repo();
    for project in ["a", "b"] {
        fs::create_dir_all(main.path().join(project)).unwrap();
        fs::write(main.path().join(project).join("file"), project).unwrap();
    }
    git(main.path(), &["add", "-A"]);
    git(main.path(), &["commit", "-qm", "fixture"]);
    let keep = tempfile::TempDir::with_prefix("klarch-execution-").unwrap();
    let feature = keep.path().join("feature");
    git(
        main.path(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "topic",
            feature.to_str().unwrap(),
            "HEAD",
        ],
    );
    (main, keep, feature)
}

fn database(project: &Path) -> PathBuf {
    Location::open(project).unwrap().database()
}

fn pragma(path: &Path, name: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .pragma_query_value(None, name, |r| r.get(0))
        .unwrap()
}

fn projects(store: &Store) -> i64 {
    store
        .db
        .query_row("SELECT count(*) FROM projects", [], |r| r.get(0))
        .unwrap()
}

/// Inspection creates no directory or database, registers no project and
/// refuses to publish bytes.
#[test]
fn existing_is_read_only() {
    let dir = repo();
    let root = dir.path();
    fs::create_dir(root.join("a")).unwrap();
    assert!(Store::existing(root).unwrap().is_none());
    assert!(!root.join(".knowledge-architect").exists());
    let path = database(root);
    assert!(Store::existing(root).unwrap().is_none());
    assert!(!path.exists());

    drop(Store::open(root).unwrap());
    let before = fs::read(&path).unwrap();
    assert!(Store::existing(&root.join("a")).unwrap().is_none());
    let store = Store::existing(root).unwrap().unwrap();
    assert_eq!(projects(&store), 1);
    assert!(store.put(b"bytes").is_err());
    assert!(!path.parent().unwrap().join("artifacts").exists());
    assert!(store.recent("session", 10).unwrap().is_empty());
    drop(store);
    assert_eq!(fs::read(&path).unwrap(), before);
}

/// Another application or schema version is refused by both opening and
/// inspection, and neither rewrites the stored identifiers.
#[test]
fn foreign_format_is_rejected() {
    let dir = repo();
    let root = dir.path();
    drop(Store::open(root).unwrap());
    let path = database(root);
    let (app, version) = (
        pragma(&path, "application_id"),
        pragma(&path, "user_version"),
    );
    for (name, value) in [("application_id", 1), ("user_version", version + 1)] {
        let db = Connection::open(&path).unwrap();
        db.pragma_update(None, "application_id", app).unwrap();
        db.pragma_update(None, name, value).unwrap();
        drop(db);
        assert!(Store::open(root).is_err(), "{name}");
        assert!(Store::existing(root).is_err(), "{name}");
        assert_eq!(pragma(&path, name), value, "{name}");
    }
}

/// A non-empty file that is not this database, whether another SQLite schema
/// or not SQLite at all, is refused and left byte-for-byte intact.
#[test]
fn occupied_unrecognized_database_is_intact() {
    for sqlite in [true, false] {
        let dir = repo();
        let root = dir.path();
        let path = database(root);
        if sqlite {
            Connection::open(&path)
                .unwrap()
                .execute_batch("CREATE TABLE other(x); INSERT INTO other VALUES (1);")
                .unwrap();
        } else {
            fs::write(&path, b"not a database, but somebody's data").unwrap();
        }
        let before = fs::read(&path).unwrap();
        assert!(Store::open(root).is_err(), "sqlite {sqlite}");
        assert!(Store::existing(root).is_err(), "sqlite {sqlite}");
        assert_eq!(fs::read(&path).unwrap(), before, "sqlite {sqlite}");
    }
}

/// Each project directory registers its own prefix, and the same directory in
/// a linked checkout is the same project.
#[test]
fn projects_are_distinct_and_shared_across_checkouts() {
    let (main, _keep, feature) = checkouts();
    let mut ids = Vec::new();
    for project in ["a", "b"] {
        let here = Store::open(&main.path().join(project)).unwrap();
        let there = Store::open(&feature.join(project)).unwrap();
        let seen = Store::existing(&feature.join(project)).unwrap().unwrap();
        assert_eq!(here.location.prefix(), format!("{project}/"));
        assert_eq!(there.location.prefix(), here.location.prefix());
        assert_eq!(there.project, here.project);
        assert_eq!(seen.project, here.project);
        ids.push(here.project);
    }
    assert_ne!(ids[0], ids[1]);
    let store = Store::existing(&feature.join("a")).unwrap().unwrap();
    assert_eq!(projects(&store), 2);
}

/// Discovery returns the latest requests of one session in one project, and
/// identical submissions remain distinct operations.
#[test]
fn recent_is_limited_by_session_and_project() {
    let (main, _keep, feature) = checkouts();
    let mut a = Store::open(&main.path().join("a")).unwrap();
    let mut b = Store::open(&main.path().join("b")).unwrap();
    let first = a.submit("s", "review a", Sample(1), &[]).unwrap();
    let second = a.submit("s", "review a", Sample(1), &[]).unwrap();
    let other = a.submit("t", "review a", Sample(1), &[]).unwrap();
    let elsewhere = b.submit("s", "review b", Sample(1), &[]).unwrap();
    assert_ne!(first.operation(), second.operation());

    let ids = |store: &Store, session, limit| -> Vec<OperationId> {
        let found = store.recent(session, limit).unwrap();
        found.into_iter().map(|s| s.operation).collect()
    };
    let latest = vec![second.operation().clone(), first.operation().clone()];
    assert_eq!(ids(&a, "s", 10), latest);
    assert_eq!(ids(&a, "s", 1), latest[..1]);
    assert_eq!(ids(&a, "t", 10), [other.operation().clone()]);
    assert_eq!(ids(&b, "s", 10), [elsewhere.operation().clone()]);
    assert!(ids(&b, "t", 10).is_empty());
    let linked = Store::existing(&feature.join("a")).unwrap().unwrap();
    assert_eq!(ids(&linked, "s", 10), latest);

    let summary = &a.recent("s", 1).unwrap()[0];
    assert_eq!(summary.description, "review a");
    assert_eq!(summary.driver, Sample::NAME);
    assert_eq!(summary.version, Sample::VERSION);
}

#[test]
fn upgrade_counts_existing_uncertain_claims() {
    let dir = repo();
    let mut store = Store::open(dir.path()).unwrap();
    let (first, id) = start(&mut store);
    assert_eq!(
        store.claim(&id, "runner", "scope").unwrap(),
        Claim::Acquired
    );
    store
        .db
        .execute_batch(
            "DROP VIEW occupied_workers; DROP INDEX occupied; DROP TABLE capacity;
        ALTER TABLE operations DROP COLUMN workers;
        ALTER TABLE operations DROP COLUMN cancelled;
        PRAGMA user_version=1;",
        )
        .unwrap();
    drop(store);
    assert!(Store::existing(dir.path()).is_err());
    let mut store = Store::open(dir.path()).unwrap();
    assert!(!store.cancelled(first.operation()).unwrap());
    assert_eq!(
        store
            .db
            .query_row("SELECT workers FROM capacity", [], |row| row
                .get::<_, u32>(0))
            .unwrap(),
        20
    );
    store.set_capacity(1.try_into().unwrap()).unwrap();
    let (_, next) = start(&mut store);
    assert_eq!(store.claim(&next, "new", "other").unwrap(), Claim::Queued);
}
