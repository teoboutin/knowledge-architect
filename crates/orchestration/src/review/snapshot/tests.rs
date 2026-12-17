//! Scope differences are observed in real commits and checkouts.
use super::*;
use std::fs;

fn run(root: &Path, args: &[&str]) {
    git::git(root)
        .args([
            "-c",
            "user.name=probe",
            "-c",
            "user.email=probe@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=.git/no-hooks",
        ])
        .args(args)
        .output()
        .unwrap();
}

fn commit(root: &Path, text: &str) -> String {
    run(root, &["add", "-A"]);
    run(root, &["commit", "-qm", text]);
    git::commit_of(root, "HEAD").unwrap()
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    run(root, &["init", "-q", "-b", "topic"]);
    fs::write(root.join("old"), "moving").unwrap();
    fs::write(root.join("gone"), "deleted").unwrap();
    commit(root, "before");
    dir
}

/// A diverged baseline contributes no unrelated work. The patch and
/// message stream retain a move, deletion, binary and message-only change.
/// Mutations drop binary data, a merge base or an intermediate commit.
#[test]
fn branch_evidence() {
    let dir = fixture();
    let root = dir.path();
    let base = git::commit_of(root, "HEAD").unwrap();
    run(root, &["switch", "-qc", "baseline"]);
    fs::write(root.join("unrelated"), "unrelated").unwrap();
    commit(root, "upstream");
    run(root, &["switch", "-q", "topic"]);
    fs::rename(root.join("old"), root.join("new")).unwrap();
    fs::remove_file(root.join("gone")).unwrap();
    fs::write(root.join("binary"), [0, 255, 1]).unwrap();
    let first = commit(root, "changes\n\nbody");
    run(root, &["commit", "--allow-empty", "-qm", "message only"]);
    let snapshot = capture(root, Some("baseline")).unwrap();
    assert_eq!(snapshot.head, git::commit_of(root, "HEAD").unwrap());
    assert_eq!(snapshot.files, ["binary", "new"]);
    let range = snapshot.range.unwrap();
    assert_eq!(range.base, base);
    assert_eq!(range.changed, ["binary", "gone", "new", "old"]);
    assert!(range.diff.contains("GIT binary patch"));
    assert!(range.diff.contains("-deleted"));
    assert!(!range.diff.contains("unrelated"));
    assert_eq!(
        range.messages,
        format!(
            "commit {first} bytes 14\nchanges\n\nbody\n\ncommit {} bytes 13\nmessage only\n\n",
            snapshot.head
        )
    );
}

/// A baseline can advance independently without changing the merge base.
/// Mutation records the merge base in place of the resolved baseline tip.
#[test]
fn advancing_baseline() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["branch", "baseline"]);
    fs::write(root.join("topic"), "change").unwrap();
    commit(root, "topic");
    let before = capture(root, Some("baseline")).unwrap();
    run(root, &["switch", "-q", "baseline"]);
    fs::write(root.join("upstream"), "independent").unwrap();
    let tip = commit(root, "upstream");
    run(root, &["switch", "-q", "topic"]);
    let after = capture(root, Some("baseline")).unwrap();
    assert_ne!(before, after);
    let mut expected = before;
    expected.range.as_mut().unwrap().baseline = tip;
    assert_eq!(expected, after);
}

/// Auditing an unchanged tree is meaningful. A dirty, hidden or nested
/// surface is never a clean audit. Mutation omits hidden index checks.
#[test]
fn audit_surface() {
    let dir = fixture();
    let root = dir.path();
    let audit = capture(root, None).unwrap();
    assert!(audit.range.is_none());
    assert_eq!(audit.files, ["gone", "old"]);
    for base in ["missing", "HEAD", "-p", "HEAD..HEAD"] {
        assert!(capture(root, Some(base)).is_err());
    }
    fs::create_dir(root.join("nested")).unwrap();
    assert!(capture(&root.join("nested"), None).is_err());
    fs::write(root.join("old"), "different").unwrap();
    assert!(capture(root, None).is_err());
    run(root, &["update-index", "--assume-unchanged", "old"]);
    assert!(capture(root, None).is_err());
}

/// A textual patch containing invalid UTF-8 cannot degrade into a
/// different diff. Mutation substitutes a lossy decoder.
#[test]
fn unreadable_patch() {
    let dir = fixture();
    let root = dir.path();
    let base = git::commit_of(root, "HEAD").unwrap();
    fs::write(root.join(".gitattributes"), "text diff\n").unwrap();
    fs::write(root.join("text"), [0xff]).unwrap();
    commit(root, "invalid text");
    assert!(capture(root, Some(&base))
        .unwrap_err()
        .contains("non-UTF-8 text"));
}

/// A criss-cross review has two equally valid bases. Mutation asks Git
/// for an arbitrary single base and hides the second.
#[test]
fn ambiguous_history() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["branch", "left"]);
    fs::write(root.join("a"), "A").unwrap();
    let right = commit(root, "right");
    run(root, &["switch", "-q", "left"]);
    fs::write(root.join("b"), "B").unwrap();
    let left = commit(root, "left");
    run(root, &["merge", "--quiet", "-m", "combine", &right]);
    run(root, &["switch", "-q", "topic"]);
    run(root, &["merge", "--quiet", "-m", "combine", &left]);
    assert!(capture(root, Some("left"))
        .unwrap_err()
        .contains("exactly one merge base"));
}
