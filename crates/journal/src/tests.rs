//! Record, deduplicate and index journal events per project across checkouts.
use super::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Run git in `dir`, isolated from the caller's repository and hooks.
fn git(dir: &Path, args: &[&str]) {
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

/// A repository with ignored state, committed projects `a` and `b`, and a
/// linked checkout of it.
fn checkouts() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let main = tempfile::tempdir().unwrap();
    git(main.path(), &["init", "-q"]);
    fs::write(
        main.path().join(".gitignore"),
        "/.knowledge-architect/state/\n",
    )
    .unwrap();
    for project in ["a", "b"] {
        fs::create_dir_all(main.path().join(project)).unwrap();
        fs::write(main.path().join(project).join("file"), project).unwrap();
    }
    git(main.path(), &["add", "-A"]);
    git(main.path(), &["commit", "-qm", "fixture"]);
    let keep = tempfile::TempDir::with_prefix("klarch-journal-").unwrap();
    let feature = keep.path().join("feature");
    let target = feature.to_str().unwrap();
    git(
        main.path(),
        &["worktree", "add", "-q", "-b", "topic", target, "HEAD"],
    );
    (main, keep, feature)
}

fn note(text: &str) -> Event {
    Event::Note {
        text: text.into(),
        sources: vec!["src".into()],
    }
}

/// Inspection finds nothing before the first open, and the journal afterwards.
#[test]
fn existing_follows_open() {
    let (main, _keep, _feature) = checkouts();
    let a = main.path().join("a");
    assert!(Journal::existing(&a).unwrap().is_none());
    let journal = Journal::open(&a).unwrap();
    assert_eq!(journal.position().unwrap(), 0);
    drop(journal);
    let seen = Journal::existing(&a).unwrap().unwrap();
    assert_eq!(seen.position().unwrap(), 0);
}

/// A project shares its records with its linked checkout and none with its
/// sibling project in the same repository.
#[test]
fn projects_are_isolated_and_shared_across_checkouts() {
    let (main, _keep, feature) = checkouts();
    let mut a = Journal::open(&main.path().join("a")).unwrap();
    let mut b = Journal::open(&main.path().join("b")).unwrap();
    let ctx = Context::default();
    let id = a.append("k", &ctx, &note("in a")).unwrap();
    assert_eq!(a.position().unwrap(), id);
    assert_eq!(b.position().unwrap(), 0);
    assert!(b.get(id).unwrap().is_none());

    let mut linked = Journal::open(&feature.join("a")).unwrap();
    assert_eq!(linked.position().unwrap(), id);
    let record = linked.get(id).unwrap().unwrap();
    assert_eq!((record.context, record.event), (ctx.clone(), note("in a")));
    assert_eq!(linked.append("k", &ctx, &note("in a")).unwrap(), id);

    let other = b.append("k", &ctx, &note("in b")).unwrap();
    assert_ne!(other, id);
    assert_eq!(b.position().unwrap(), other);
    assert_eq!(b.get(other).unwrap().unwrap().event, note("in b"));
    assert!(a.get(other).unwrap().is_none());
}

/// A key replays its own record, refuses another context or event, and
/// identical notes under different keys remain distinct records.
#[test]
fn keys_deduplicate_and_reject_conflicts() {
    let (main, _keep, _feature) = checkouts();
    let mut journal = Journal::open(&main.path().join("a")).unwrap();
    let ctx = Context {
        family: Some("x".into()),
        ..Default::default()
    };
    let first = journal.append("k", &ctx, &note("same")).unwrap();
    assert_eq!(journal.append("k", &ctx, &note("same")).unwrap(), first);
    assert_eq!(journal.position().unwrap(), first);

    assert!(journal.append("k", &ctx, &note("other")).is_err());
    assert!(journal
        .append("k", &Context::default(), &note("same"))
        .is_err());
    assert_eq!(journal.position().unwrap(), first);

    let second = journal.append("j", &ctx, &note("same")).unwrap();
    assert_ne!(second, first);
    assert_eq!(journal.position().unwrap(), second);
    for id in [first, second] {
        let record = journal.get(id).unwrap().unwrap();
        assert_eq!((record.context, record.event), (ctx.clone(), note("same")));
    }
}

/// A lost index entry is detected and restored from the original records.
#[test]
fn rebuild_restores_lost_index() {
    let (main, _keep, _feature) = checkouts();
    let mut journal = Journal::open(&main.path().join("a")).unwrap();
    let ctx = Context::default();
    let kept = journal.append("k1", &ctx, &note("kept")).unwrap();
    let lost = journal.append("k2", &ctx, &note("lost")).unwrap();
    assert!(journal.verify_index().unwrap());

    let removed = journal
        .db
        .execute("DELETE FROM listing WHERE seq=?", [lost])
        .unwrap();
    assert_eq!(removed, 1);
    assert!(!journal.verify_index().unwrap());

    journal.rebuild().unwrap();
    assert!(journal.verify_index().unwrap());
    assert_eq!(journal.position().unwrap(), lost);
    assert_eq!(journal.get(kept).unwrap().unwrap().event, note("kept"));
    assert_eq!(journal.get(lost).unwrap().unwrap().event, note("lost"));
    assert_eq!(journal.append("k2", &ctx, &note("lost")).unwrap(), lost);
}

/// A lost report is a gap, even if the remaining text yields a match.
#[test]
fn literal_evidence_survives_an_unreadable_neighbor() {
    let (main, _keep, _feature) = checkouts();
    let mut journal = Journal::open(&main.path().join("a")).unwrap();
    let file = Artifact::of(b"report");
    let dir = journal.location.directory().join("artifacts");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join(file.digest()), b"report").unwrap();
    let event = Event::Worker {
        conversation: "one".into(),
        exchange: 1,
        attempt: 1,
        observation: WorkerEvent::Report { file: file.clone() },
    };
    let context = Context {
        worker: Some("runner".into()),
        ..Context::default()
    };
    let gap = journal.append("missing", &context, &event).unwrap();
    fs::remove_file(
        journal
            .location
            .directory()
            .join("artifacts")
            .join(file.digest()),
    )
    .unwrap();
    let text = "line one\n\"two\"";
    let id = journal.append("note", &context, &note(text)).unwrap();
    let mut selection = Selection {
        scope: Scope::Worker("runner".into()),
        through: None,
        kind: None,
        call: None,
        pattern: Some(regex::Regex::new(&regex::escape(text)).unwrap()),
    };
    let found = journal.select(&selection).unwrap();
    assert_eq!(found.gaps[0].0, gap);
    assert_eq!(found.records[0].id, id);
    selection.scope = Scope::Manual;
    let manual = journal.select(&selection).unwrap();
    assert!(manual.records.is_empty() && manual.gaps.is_empty());
}
