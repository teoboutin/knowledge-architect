//! Locate operations state in the principal checkout of real Git repositories.
use super::Location;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

const RULE: &str = "/.knowledge-architect/state/";
const STATE: &str = ".knowledge-architect/state";
const DB: &str = "execution.sqlite";
const SIDECARS: [&str; 3] = ["-journal", "-wal", "-shm"];
const BYTES: &[u8] = b"SQLite format 3\0";

fn fixture() -> TempDir {
    TempDir::with_prefix("klarch-location-").unwrap()
}

/// Run git in `dir`, isolated from the caller's repository and hooks.
fn git(dir: &Path, args: &[&str]) -> String {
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
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "git {args:?}: {stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    stdout.strip_suffix('\n').unwrap_or(&stdout).to_owned()
}

/// A committed repository with two project directories and `ignore` as its
/// only ignore file.
fn repository(ignore: &str) -> TempDir {
    let dir = fixture();
    let root = dir.path();
    git(root, &["init", "-q"]);
    fs::write(root.join(".gitignore"), ignore).unwrap();
    for project in ["a", "b"] {
        fs::create_dir(root.join(project)).unwrap();
        fs::write(root.join(project).join("file"), project).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "fixture"]);
    dir
}

fn protected() -> TempDir {
    repository(&format!("{RULE}\n"))
}

/// A linked checkout of `main` in a directory of its own.
fn linked(main: &TempDir) -> (TempDir, PathBuf) {
    let dir = fixture();
    let checkout = dir.path().join("feature");
    git(
        main.path(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "topic",
            checkout.to_str().unwrap(),
            "HEAD",
        ],
    );
    (dir, checkout)
}

fn operations(principal: &Path) -> PathBuf {
    principal.join(STATE).join("operations")
}

fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap()
}

fn is_empty(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().next().is_none()
}

/// Each project directory keeps its own prefix while every checkout shares
/// the state of the principal checkout. The same directory in two checkouts
/// is the same project.
#[test]
fn checkouts_share_state_and_keep_prefixes() {
    let main = protected();
    let (_keep, feature) = linked(&main);
    let shared = operations(main.path());
    let mut prefixes = Vec::new();
    for project in ["a", "b"] {
        let here = Location::open(&feature.join(project)).unwrap();
        let there = Location::open(&main.path().join(project)).unwrap();
        let expected = git(&feature.join(project), &["rev-parse", "--show-prefix"]);
        assert_eq!(here.prefix(), expected);
        assert_eq!(there.prefix(), expected);
        assert_eq!(real(here.directory()), real(&shared));
        assert_eq!(real(there.directory()), real(&shared));
        let seen = Location::existing(&feature.join(project)).unwrap().unwrap();
        assert_eq!(seen.prefix(), expected);
        assert_eq!(real(seen.directory()), real(&shared));
        prefixes.push(expected);
    }
    assert_ne!(prefixes[0], prefixes[1]);
    assert_eq!(Location::open(main.path()).unwrap().prefix(), "");
    assert!(!feature.join(".knowledge-architect").exists());
}

/// Inspection reports absence without creating directories, even from a
/// linked checkout or beside a partial state directory, and leaves an
/// opened location as it found it.
#[test]
fn inspection_creates_nothing() {
    let main = protected();
    let (_keep, feature) = linked(&main);
    for dir in [main.path(), &feature] {
        assert!(Location::existing(&dir.join("a")).unwrap().is_none());
        assert!(!dir.join(".knowledge-architect").exists());
    }
    let state = main.path().join(STATE);
    fs::create_dir_all(&state).unwrap();
    assert!(Location::existing(&feature).unwrap().is_none());
    assert!(is_empty(&state));
    let location = Location::open(main.path()).unwrap();
    assert!(!location.database_present().unwrap());
    assert!(Location::existing(&feature.join("b")).unwrap().is_some());
    assert!(is_empty(location.directory()));
}

/// Only the exact anchored rule protects the state, and no indexed path may
/// occupy it. Refusal creates nothing, and losing protection later refuses
/// both opening and inspection.
#[test]
fn unprotected_state_is_refused() {
    for ignore in [
        String::new(),
        ".knowledge-architect/state/\n".into(),
        "/.knowledge-architect/\n".into(),
        format!("{RULE}\n!{RULE}\n"),
    ] {
        let main = repository(&ignore);
        assert!(Location::open(main.path()).is_err(), "{ignore:?}");
        assert!(!main.path().join(".knowledge-architect").exists());
    }
    let main = protected();
    let tracked = main.path().join(STATE).join("tracked");
    fs::create_dir_all(tracked.parent().unwrap()).unwrap();
    fs::write(&tracked, "indexed").unwrap();
    git(main.path(), &["add", "-f", tracked.to_str().unwrap()]);
    assert!(Location::open(main.path()).is_err());
    assert!(!operations(main.path()).exists());

    let main = protected();
    let (_keep, feature) = linked(&main);
    Location::open(&feature).unwrap();
    fs::write(main.path().join(".gitignore"), "").unwrap();
    assert!(Location::open(&feature).is_err());
    assert!(Location::existing(&feature).is_err());
}

/// Neither the directories nor the database may lead elsewhere.
#[cfg(unix)]
#[test]
fn redirected_paths_are_refused() {
    use std::os::unix::fs::symlink;
    let outside = fixture();
    let main = protected();
    symlink(outside.path(), main.path().join(".knowledge-architect")).unwrap();
    assert!(Location::open(main.path()).is_err());
    assert!(Location::existing(main.path()).is_err());
    let main = protected();
    fs::create_dir_all(main.path().join(STATE)).unwrap();
    symlink(outside.path(), operations(main.path())).unwrap();
    assert!(Location::open(main.path()).is_err());
    assert!(Location::existing(main.path()).is_err());
    assert!(is_empty(outside.path()));

    let main = protected();
    let location = Location::open(main.path()).unwrap();
    let target = outside.path().join("foreign");
    fs::write(&target, BYTES).unwrap();
    symlink(&target, location.directory().join(DB)).unwrap();
    assert!(location.database_present().is_err());
    assert_eq!(fs::read(target).unwrap(), BYTES);
}

/// A second link would give the database or one of its sidecars two
/// independent locations.
#[test]
fn hard_links_are_refused() {
    for suffix in std::iter::once("").chain(SIDECARS) {
        let main = protected();
        let location = Location::open(main.path()).unwrap();
        let file = location.directory().join(format!("{DB}{suffix}"));
        fs::write(location.directory().join(DB), BYTES).unwrap();
        fs::write(&file, BYTES).unwrap();
        assert!(location.database_present().unwrap(), "{suffix}");
        let other = fixture();
        fs::hard_link(&file, other.path().join("copy")).unwrap();
        assert!(location.database_present().is_err(), "{suffix}");
        assert_eq!(fs::read(file).unwrap(), BYTES);
    }
}

/// A sidecar or artifacts surviving a missing database need recovery rather
/// than a fresh database.
#[test]
fn surviving_files_without_database_need_recovery() {
    let surviving = SIDECARS.map(|s| format!("{DB}{s}"));
    for name in surviving.iter().map(String::as_str).chain(["artifacts"]) {
        let main = protected();
        let location = Location::open(main.path()).unwrap();
        let path = location.directory().join(name);
        let evidence = if name == "artifacts" {
            fs::create_dir(&path).unwrap();
            path.join("digest")
        } else {
            path
        };
        fs::write(&evidence, b"surviving evidence").unwrap();
        assert!(location.database_present().is_err(), "{name}");
        assert_eq!(fs::read(evidence).unwrap(), b"surviving evidence");
        assert!(!location.directory().join(DB).exists());
    }
}

/// The Work database and artifacts of the state directory are neighbors,
/// neither evidence nor obstacles, and stay untouched.
#[test]
fn neighboring_work_state_is_left_alone() {
    let main = protected();
    let state = main.path().join(STATE);
    let neighbors = [
        state.join("work.sqlite"),
        state.join("work.sqlite-wal"),
        state.join("artifacts").join("old"),
    ];
    fs::create_dir_all(state.join("artifacts")).unwrap();
    for file in &neighbors {
        fs::write(file, BYTES).unwrap();
    }
    let location = Location::open(main.path()).unwrap();
    assert!(!location.database_present().unwrap());
    assert!(Location::existing(main.path()).unwrap().is_some());
    assert!(is_empty(location.directory()));
    for file in &neighbors {
        assert_eq!(fs::read(file).unwrap(), BYTES);
    }
}

/// Publishing first would leave a fresh clone indistinguishable from one
/// that lost its database and needs recovery.
#[test]
fn premature_publication_preserves_initialization() {
    let main = protected();
    let location = Location::open(main.path()).unwrap();
    assert!(location.put(b"first").is_err());
    fs::write(location.database(), []).unwrap();
    assert!(location.put(b"first").is_err());
    assert!(!location.database_present().unwrap());
    fs::write(location.database(), BYTES).unwrap();
    let id = location.put(b"first").unwrap();
    assert_eq!(location.read(&id).unwrap(), b"first");
}
