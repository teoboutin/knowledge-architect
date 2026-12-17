//! Recheck a prior assessment against current facts before moving a file.
use super::*;
use crate::{ArtifactDisposition, Record};
use std::fs;

fn open(dir: &TempDir) -> Store {
    repository(dir);
    Store::open(dir.path()).unwrap()
}

/// The only automatic disposition offered for unused bytes is reversible.
/// An unknown file stays where it is with a question for the main session.
/// Mutation caught by keeping the live name after linking the backup.
#[test]
fn unused_bytes_round_trip_and_unknown_files_stay() {
    let dir = fixture();
    let store = open(&dir);
    let id = store.put(b"material").unwrap();
    let root = store.directory().join("artifacts");
    let other = root.join("notes");
    fs::write(&other, "mine").unwrap();
    let entries = store.review_artifacts().unwrap();
    assert!(entries
        .iter()
        .any(|e| e.disposition == ArtifactDisposition::Unreferenced(id.clone())));
    assert!(entries.iter().any(|e| e.path == other && matches!(&e.disposition, ArtifactDisposition::Investigate { reason, question } if !reason.is_empty() && !question.is_empty())));
    let backup = store.retain_unused(&id).unwrap();
    assert!(store.read(&id).is_err());
    assert_eq!(fs::read(&backup).unwrap(), b"material");
    drop(store);
    let store = Store::open(dir.path()).unwrap();
    assert!(store
        .review_artifacts()
        .unwrap()
        .iter()
        .any(|e| e.disposition == ArtifactDisposition::Retained(id.clone())));
    store.restore_retained(&id).unwrap();
    assert_eq!(store.read(&id).unwrap(), b"material");
    assert_eq!(fs::read(other).unwrap(), b"mine");
}

/// Another project can reference the content between inspection and action.
/// Even a retired concern must retain its source.
/// Mutation caught by classifying a referenced digest as unused.
#[test]
fn references_in_other_projects_block_retirement() {
    let dir = fixture();
    let store = open(&dir);
    let nested = dir.path().join("nested");
    fs::create_dir(&nested).unwrap();
    let other = Store::open(&nested).unwrap();
    let source = store.put(b"source").unwrap();
    assert!(matches!(
        store.review_artifacts().unwrap()[0].disposition,
        ArtifactDisposition::Unreferenced(_)
    ));
    let work = other.create("investigate".into(), context("b")).unwrap();
    let raised = other
        .record(
            &work,
            Record::Raise {
                reason: "issue".into(),
                source: source.clone(),
            },
        )
        .unwrap();
    let concern = raised.assessment().unwrap().obligations[0].id.clone();
    other
        .record(
            &raised,
            Record::Decide(crate::Resolution {
                concerns: vec![concern],
                reason: "old scope".into(),
                disposition: crate::Disposition::Retired,
                source: other.put(b"retirement").unwrap(),
            }),
        )
        .unwrap();
    assert!(store.retain_unused(&source).is_err());
    assert_eq!(other.read(&source).unwrap(), b"source");
}

/// A prepared reference that loses the race against retirement cannot be
/// published even when its caller already checked the bytes.
/// Mutation caught by comparing new references with themselves.
#[test]
fn retirement_cannot_leave_a_new_reference_dangling() {
    let dir = fixture();
    let store = open(&dir);
    let work = store.create("intent".into(), context("a")).unwrap();
    let input = store.put(b"input").unwrap();
    let action = Action {
        effect: crate::Effect::Launch,
        input: input.clone(),
    };
    let next = work
        .reserve(store.operation_id().unwrap(), "scope".into(), vec![action])
        .unwrap();
    Store::open(dir.path())
        .unwrap()
        .retain_unused(&input)
        .unwrap();
    assert!(store.save(&work, next).is_err());
    assert_eq!(store.inspect(work.id()).unwrap(), Some(work));
}

/// A digest without a creation record proves content, never ownership.
/// A new index entry must also block moving previously eligible bytes.
/// Mutation caught by claiming existing unowned bytes on publication.
#[test]
fn unknown_or_tracked_artifacts_stay_in_place() {
    let dir = fixture();
    let store = open(&dir);
    let stray = crate::Artifact::of(b"unrecorded");
    crate::artifact::publish(store.directory(), b"unrecorded", &stray).unwrap();
    assert_eq!(store.put(b"unrecorded").unwrap(), stray);
    assert!(store.retain_unused(&stray).is_err());
    let known = store.put(b"tracked").unwrap();
    let path = store.directory().join("artifacts").join(known.digest());
    git(dir.path())
        .args(["add", "-f"])
        .args([&path])
        .output()
        .unwrap();
    assert!(store.retain_unused(&known).is_err());
    assert_eq!(store.read(&known).unwrap(), b"tracked");
}

/// Identical bytes in a nested project cannot transfer a retained name.
/// A missing retained copy still needs investigation before re-publication.
/// Mutation caught by allowing re-publication when the retained file is missing.
#[test]
fn retained_requires_recorded_restore() {
    let dir = fixture();
    let store = open(&dir);
    let nested = dir.path().join("nested");
    fs::create_dir(&nested).unwrap();
    let other = Store::open(&nested).unwrap();
    let id = store.put(b"x").unwrap();
    let path = store.retain_unused(&id).unwrap();
    assert!(other.put(b"x").is_err());
    assert!(other.restore_retained(&id).is_err());
    store.restore_retained(&id).unwrap();
    assert_eq!(other.put(b"x").unwrap(), id);
    store.retain_unused(&id).unwrap();
    fs::remove_file(path).unwrap();
    assert!(store.put(b"x").is_err());
}

/// A live creation record cannot authorize touching a matching backup
/// placed there by hand or left behind by a crash.
/// Mutation caught by ignoring an occupied backup path on publication.
#[test]
fn unexpected_backup_is_preserved() {
    let dir = fixture();
    let store = open(&dir);
    let id = store.put(b"x").unwrap();
    let backup = store.directory().join("retained");
    fs::create_dir(&backup).unwrap();
    let path = backup.join(id.digest());
    fs::write(&path, b"x").unwrap();
    assert!(store.put(b"x").is_err());
    fs::remove_file(store.directory().join("artifacts").join(id.digest())).unwrap();
    assert!(store.restore_retained(&id).is_err());
    assert!(store
        .review_artifacts()
        .unwrap()
        .iter()
        .all(|e| matches!(e.disposition, ArtifactDisposition::Investigate { .. })));
    assert_eq!(fs::read(path).unwrap(), b"x");
}

/// An alternative spelling makes a move ambiguous on every platform.
/// Mutation caught by ignoring case aliases in the inventory.
#[test]
fn alias_is_preserved() {
    let dir = fixture();
    let store = open(&dir);
    let id = store.put(b"x").unwrap();
    let root = store.directory().join("artifacts");
    let file = root.join(id.digest());
    let alias = root.join(id.digest().to_uppercase());
    fs::rename(&file, root.join("tmp")).unwrap();
    fs::rename(root.join("tmp"), &alias).unwrap();
    if !file.exists() {
        fs::write(&file, b"x").unwrap();
    }
    assert!(store
        .review_artifacts()
        .unwrap()
        .iter()
        .all(|e| matches!(e.disposition, ArtifactDisposition::Investigate { .. })));
    assert!(store.retain_unused(&id).is_err());
    assert_eq!(fs::read(alias).unwrap(), b"x");
}

/// The pathname is addressed by digest alone. A conflicting length in a
/// well-formed snapshot cannot turn a reference into an unused artifact.
/// Mutation caught by accepting multiple lengths for one digest.
#[test]
fn conflicting_length_protects_the_path() {
    let dir = fixture();
    let store = open(&dir);
    let work = store.create("intent".into(), context("a")).unwrap();
    let input = store.put(b"x").unwrap();
    let action = Action {
        effect: crate::Effect::Launch,
        input: input.clone(),
    };
    let next = store
        .reserve(
            &work,
            store.operation_id().unwrap(),
            "scope".into(),
            vec![action],
        )
        .unwrap();
    let bytes = serde_json::to_string(&next)
        .unwrap()
        .replace(r#""length":1"#, r#""length":2"#);
    store
        .db
        .execute("UPDATE work SET snapshot=?1", [bytes.as_bytes()])
        .unwrap();
    assert_ne!(store.inspect(work.id()).unwrap().unwrap(), next);
    assert!(matches!(
        store.review_artifacts().unwrap()[0].disposition,
        ArtifactDisposition::Investigate { .. }
    ));
    assert!(store.retain_unused(&input).is_err());
    assert_eq!(store.read(&input).unwrap(), b"x");
}
