//! Exercise real SQLite connections. The state machine needs no running worker.
use super::*;
use knowledge_architect_git::{add_branch_worktree, git};
use tempfile::TempDir;

fn fixture() -> TempDir {
    TempDir::with_prefix("klarch-work-").unwrap()
}

fn context(name: &str) -> Context {
    Context {
        checkout: "here".into(),
        session: Some(name.into()),
        reference: Some("refs/heads/topic".into()),
        commit: "start".into(),
    }
}

fn connect(dir: &TempDir) -> Store {
    Store::connect(dir.path().into(), "").unwrap()
}

/// Two requests in the same context remain distinct. A rebase or a
/// branch rename adds a context without changing which Work is inspected.
/// Mutation caught by listing other projects as candidates.
#[test]
fn contexts_do_not_determine_identity() {
    let dir = fixture();
    let store = connect(&dir);
    let first = store.create("one".into(), context("a")).unwrap();
    let second = store.create("two".into(), context("a")).unwrap();
    assert_ne!(first.id(), second.id());
    let mut renamed = context("b");
    renamed.reference = Some("refs/heads/new".into());
    renamed.commit = "rebased".into();
    let changed = store.associate(&first, renamed.clone()).unwrap();
    assert_eq!(changed.id(), first.id());
    assert_eq!(changed.contexts(), [context("a"), renamed]);
    drop(store);
    assert_eq!(connect(&dir).candidates().unwrap(), [changed, second]);
    let nested = Store::connect(dir.path().into(), "nested/").unwrap();
    assert!(nested.candidates().unwrap().is_empty());
    assert!(nested.inspect(first.id()).unwrap().is_none());
    assert!(nested.associate(&first, context("c")).is_err());
}

/// Independent connections read the same revision. Only the first writer
/// succeeds, and a forged snapshot cannot change unrelated fields.
/// Mutation caught by dropping the revision and snapshot predicates.
#[test]
fn one_writer_per_revision() {
    let dir = fixture();
    let a = connect(&dir);
    let b = connect(&dir);
    let work = a.create("ground".into(), context("first")).unwrap();
    let old = b.inspect(work.id()).unwrap().unwrap();
    let winner = a.associate(&work, context("winner")).unwrap();
    assert!(b.associate(&old, context("late")).is_err());
    let mut forged = winner.clone();
    forged.purpose = "other".into();
    assert!(b.associate(&forged, context("late")).is_err());
    assert_eq!(b.inspect(work.id()).unwrap(), Some(winner));
}

/// A migration that fails after writing its version leaves no schema or
/// version on reopen. A newer database keeps its version and its bytes.
/// Mutation caught by accepting any version of this application.
#[test]
fn migrations_are_atomic_and_unknown_versions_survive() {
    let dir = fixture();
    let path = dir.path().join("work.sqlite");
    let mut db = Connection::open(&path).unwrap();
    {
        let tx = db.transaction().unwrap();
        assert!(migrate(&tx, &format!("{SCHEMA} INVALID SQL")).is_err());
    }
    drop(db);
    let store = connect(&dir);
    assert!(store.candidates().unwrap().is_empty());
    store.db.execute_batch("PRAGMA user_version=9").unwrap();
    drop(store);
    let before = std::fs::read(&path).unwrap();
    let error = Store::connect(dir.path().into(), "").err().unwrap();
    assert!(error.contains("schema 9"), "{error}");
    assert_eq!(std::fs::read(path).unwrap(), before);
}

fn repository(dir: &TempDir) {
    let root = dir.path();
    git(root).args(["init", "-q"]).output().unwrap();
    std::fs::write(root.join(".gitignore"), format!("{RULE}\n")).unwrap();
    git(root).args(["add", ".gitignore"]).output().unwrap();
    git(root)
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=.git/no-hooks",
            "commit",
            "-qm",
            "fixture",
        ])
        .output()
        .unwrap();
}

/// A linked checkout sees exactly the original Work. A different repository
/// with the same branch name does not share the database.
/// Mutation caught by storing state below the caller.
#[test]
fn the_principal_checkout_hosts_state() {
    let main = fixture();
    repository(&main);
    let linked = fixture();
    let checkout = linked.path().join("feature");
    add_branch_worktree(main.path(), &checkout, "topic", "HEAD").unwrap();
    let work = Store::open(&checkout)
        .unwrap()
        .create("change".into(), context("a"))
        .unwrap();
    assert!(!checkout.join(".knowledge-architect").exists());
    let store = Store::open(main.path()).unwrap();
    assert_eq!(store.inspect(work.id()).unwrap(), Some(work.clone()));
    let other = fixture();
    repository(&other);
    assert!(Store::open(other.path())
        .unwrap()
        .inspect(work.id())
        .unwrap()
        .is_none());
    std::fs::write(main.path().join(".gitignore"), "").unwrap();
    assert!(Store::open(&checkout).is_err());
}

/// The state directory must never redirect into someone else's storage.
#[cfg(unix)]
/// Mutation caught by following links in the path metadata query.
#[test]
fn state_cannot_be_redirected() {
    let main = fixture();
    repository(&main);
    let outside = fixture();
    std::os::unix::fs::symlink(outside.path(), main.path().join(".knowledge-architect")).unwrap();
    assert!(Store::open(main.path()).is_err());
    assert!(outside.path().read_dir().unwrap().next().is_none());
    let db = fixture();
    let target = outside.path().join("foreign");
    std::fs::write(&target, []).unwrap();
    std::os::unix::fs::symlink(&target, db.path().join("work.sqlite")).unwrap();
    assert!(Store::connect(db.path().into(), "").is_err());
    assert_eq!(std::fs::metadata(target).unwrap().len(), 0);
}

/// Opening storage must preserve a surviving journal or artifact directory
/// even if SQLite would initialize a new empty database there.
/// Mutation caught by ignoring orphaned sidecars.
#[test]
fn surviving_evidence_blocks_reinitialization() {
    for name in [
        "work.sqlite-journal",
        "work.sqlite-wal",
        "work.sqlite-shm",
        "artifacts",
    ] {
        let dir = fixture();
        let file = dir.path().join(name);
        std::fs::write(&file, b"surviving evidence").unwrap();
        assert!(Store::connect(dir.path().into(), "").is_err());
        assert_eq!(std::fs::read(file).unwrap(), b"surviving evidence");
        assert!(!dir.path().join("work.sqlite").exists());
    }
}

/// A second link would give one database two independent journal locations.
/// Mutation caught by accepting more than one link.
#[test]
fn hard_links_cannot_share_a_database() {
    let dir = fixture();
    let other = fixture();
    let file = dir.path().join("work.sqlite");
    std::fs::write(&file, []).unwrap();
    std::fs::hard_link(&file, other.path().join("work.sqlite")).unwrap();
    assert!(Store::connect(dir.path().into(), "").is_err());
    assert_eq!(std::fs::metadata(file).unwrap().len(), 0);
}

/// A decoded snapshot must obey creation invariants and be suitable for
/// bytewise comparison in the next update.
/// Mutation caught by skipping canonical encoding validation.
#[test]
fn inconsistent_snapshots_are_not_candidates() {
    let dir = fixture();
    let store = connect(&dir);
    let mut work = store.create("valid".into(), context("a")).unwrap();
    let mut bytes = serde_json::to_vec(&work).unwrap();
    bytes.push(b' ');
    work.contexts.clear();
    for invalid in [bytes, serde_json::to_vec(&work).unwrap()] {
        store
            .db
            .execute("UPDATE work SET snapshot=?1", [invalid])
            .unwrap();
        assert!(store.inspect(work.id()).is_err());
    }
}

mod cleanup;
mod effects;
mod records;

/// Inspecting candidates cannot create a database, register a nested
/// project or initialize a missing database beside a journal. The connection
/// refuses writes and an older schema stays unchanged.
/// Mutations caught by opening the discovery connection for writing
/// and skipping the read-only guard before artifact publication.
#[test]
fn discovery_preserves_state() {
    let dir = fixture();
    repository(&dir);
    let root = dir.path();
    let state = root.join(RULE.trim_matches('/'));
    assert!(Store::existing(root).unwrap().is_none());
    assert!(!root.join(".knowledge-architect").exists());
    std::fs::create_dir_all(&state).unwrap();
    assert!(Store::existing(root).unwrap().is_none());
    assert!(!state.join("work.sqlite").exists());
    let journal = state.join("work.sqlite-journal");
    std::fs::write(&journal, b"recover").unwrap();
    assert!(Store::existing(root).is_err());
    assert_eq!(std::fs::read(&journal).unwrap(), b"recover");
    std::fs::remove_file(journal).unwrap();
    let store = Store::open(root).unwrap();
    let work = store.create("one".into(), context("a")).unwrap();
    let nested = root.join("nested");
    std::fs::create_dir(&nested).unwrap();
    assert!(Store::existing(&nested).unwrap().is_none());
    let count: i64 = store
        .db
        .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 1);
    let view = Store::existing(root).unwrap().unwrap();
    assert_eq!(view.candidates().unwrap(), [work]);
    assert!(view.create("two".into(), context("b")).is_err());
    assert!(view.put(b"scratch").is_err());
    assert!(!state.join("artifacts").exists());
    drop(view);
    store.db.execute_batch("PRAGMA user_version=4").unwrap();
    assert!(Store::existing(root).is_err());
    assert_eq!(format_version(&store.db).unwrap().1, 4);
}
