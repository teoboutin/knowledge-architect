//! `klarch history`, run as a caller runs it, in a repository without a manifest and in a project.
//! It also works where most commands need a project, per
//! `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use support::{klarch, run_in, Sandbox};

/// A git repository with no manifest, in a scratch directory removed when dropped.
struct Repo {
    _scratch: tempfile::TempDir,
    dir: PathBuf,
}

impl Repo {
    fn new(tag: &str) -> Self {
        let scratch =
            tempfile::TempDir::with_prefix(format!("klarch-history-{tag}-")).expect("a directory");
        let dir = scratch.path().join("repo");
        std::fs::create_dir_all(&dir).expect("the repository's directory");
        let repo = Repo {
            _scratch: scratch,
            dir,
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    /// What one Git command in the repository prints. It must succeed.
    fn git(&self, args: &[&str]) -> String {
        git_in(&self.dir, args)
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        std::fs::write(path, bytes).expect("a written file");
    }

    /// Stages and commits everything. Returns the commit's identifier.
    fn commit(&self, subject: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", subject]);
        self.git(&["rev-parse", "HEAD"]).trim().to_string()
    }

    fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// `n` bytes of `tag` and a line break, so `n + 1` bytes.
fn big(n: usize, tag: u8) -> Vec<u8> {
    let mut bytes = vec![tag; n];
    bytes.push(b'\n');
    bytes
}

/// `history` runs without a manifest, from a subdirectory too, where `check` is refused. Outside
/// every repository it exits with 2.
#[test]
fn history_runs_with_no_manifest_where_check_is_refused() {
    let repo = Repo::new("no-manifest");
    repo.write("small.md", b"# small\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("sub/big.bin", &big(2000, b'a'));
    repo.commit("a large file");
    for dir in [repo.dir.clone(), repo.dir.join("sub")] {
        let (out, err, code) = run_in(
            &dir,
            &[
                "history",
                "list-large-paths",
                "--base",
                "base",
                "--min-bytes",
                "1K",
            ],
        );
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.contains("  alive sub/big.bin\n"), "{out}");
    }
    let (out, err, code) = repo.run(&["check"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("no knowledge-architect.toml at or above"),
        "{err}"
    );

    let outside = tempfile::TempDir::with_prefix("klarch-history-outside-").expect("a directory");
    let (out, err, code) = run_in(
        outside.path(),
        &["history", "list-large-paths", "--base", "HEAD"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("lies in no git work tree"), "{err}");
}

/// A copy of `minimal` with one commit. `edit` changes its manifest, which pins this version.
fn committed_project(tag: &str, edit: impl Fn(&str) -> String) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    let path = sandbox.path("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the manifest");
    std::fs::write(&path, edit(&text)).expect("the manifest rewritten");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "the project"]);
    sandbox
}

/// `history` needs no manifest, but one that pins another version still refuses it.
#[test]
fn history_is_refused_where_the_manifest_pins_another_version() {
    let pinned = |text: &str| {
        let version = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
        assert!(text.contains(&version), "{text}");
        text.replace(&version, "checker-version = \"0.0.1\"")
    };
    let sandbox = committed_project("history-pin", pinned);
    let (out, err, code) = sandbox.run(&["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("0.0.1"), "{err}");
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// Somebody makes a trial repository inside a project. The project's manifest does not govern it,
/// so neither its pin nor its base may play a part there, per
/// `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`. With `--base` the command
/// runs.
#[test]
fn a_repository_nested_in_a_project_is_governed_by_no_manifest() {
    let sandbox = committed_project("history-nested", |text| {
        let version = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
        assert!(text.contains(&version), "{text}");
        let text = text.replace(&version, "checker-version = \"0.0.1\"");
        text.replacen("[project]\n", "[project]\nbase = \"nowhere\"\n", 1)
    });
    let inner = sandbox.path("inner");
    std::fs::create_dir_all(&inner).expect("the nested repository's directory");
    git_in(&inner, &["init", "-q", "-b", "main"]);
    git_in(&inner, &["commit", "-q", "--allow-empty", "-m", "inner"]);
    let (out, err, code) = run_in(&inner, &["history", "list-large-paths"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("`--base <rev>`") && err.contains("`[project]`"),
        "{err}"
    );
    assert!(!err.contains("0.0.1") && !err.contains("nowhere"), "{err}");
    let (out, err, code) = run_in(&inner, &["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(", base HEAD\n"), "{out}");
    let (out, err, code) = sandbox.run(&["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("0.0.1"), "{err}");
}

/// A manifest that cannot be read is not the same as none. `history` is refused and the message
/// names the file.
#[test]
fn a_manifest_that_cannot_be_read_refuses_history() {
    let sandbox = committed_project("history-unreadable", |text| format!("{text}\n[walk\n"));
    let (out, err, code) = sandbox.run(&["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("knowledge-architect.toml"), "{err}");
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The base of the manifest serves without `--base`, and `--base` replaces it.
#[test]
fn the_manifest_s_base_serves_and_the_argument_overrides_it() {
    let sandbox = committed_project("history-base", |text| {
        text.replacen("[project]\n", "[project]\nbase = \"nowhere\"\n", 1)
    });
    let (out, err, code) = sandbox.run(&["history", "list-large-paths"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("`nowhere` names no commit"), "{err}");
    let (out, err, code) = sandbox.run(&["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(", base HEAD\n"), "{out}");
}

/// A large file was copied and then deleted under its first name. It is reported under both names,
/// each with the commit that added it, and `big1` as dead. A small file and one that the base
/// already holds are left out. The command changes nothing in the repository. Without a large file
/// it exits with 1.
#[test]
fn a_copied_blob_is_reported_under_both_paths_the_deleted_one_dead() {
    let repo = Repo::new("copied");
    repo.write("old.bin", &big(3000, b'o'));
    repo.write("small.md", b"# small\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("big1", &big(2000, b'b'));
    repo.write("small2.md", b"# small too\n");
    let first = repo.commit("add big1");
    repo.write("big2", &big(2000, b'b'));
    let second = repo.commit("copy it to big2");
    std::fs::remove_file(repo.dir.join("big1")).expect("big1 removed");
    repo.commit("remove big1");
    let refs = repo.git(&["for-each-ref"]);
    let objects = repo.git(&["count-objects", "-v"]);
    let (out, err, code) = repo.run(&[
        "history",
        "list-large-paths",
        "--base",
        "base",
        "--min-bytes",
        "1K",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("at or above 1024 bytes: 1 blob(s)\n"), "{out}");
    assert!(
        out.contains(&format!(
            "  dead big1\n    {first}\n  alive big2\n    {second}\n"
        )),
        "{out}"
    );
    assert_eq!(out.matches("\nblob ").count(), 1, "{out}");
    assert!(out.contains(", 2001 bytes\n"), "{out}");
    assert!(!out.contains("old.bin") && !out.contains("small"), "{out}");
    assert_eq!(repo.git(&["for-each-ref"]), refs);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    let (out, err, code) = repo.run(&[
        "history",
        "list-large-paths",
        "--base",
        "base",
        "--min-bytes",
        "1G",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(": 0 blob(s)\n"), "{out}");
}

/// The base has moved on and holds the same large file. The range starts where the branch left the
/// base and not at the base, so the file is still reported under the branch's path.
#[test]
fn the_range_starts_at_the_merge_base_where_the_base_moved_past_the_branch_point() {
    let repo = Repo::new("moved-base");
    repo.write("small.md", b"# small\n");
    let point = repo.commit("the branch point");
    repo.git(&["checkout", "-q", "-b", "topic"]);
    repo.write("topic/big.bin", &big(2000, b'm'));
    let added = repo.commit("the branch adds a large file");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("main/big.bin", &big(2000, b'm'));
    repo.commit("the base adds the same file");
    repo.git(&["checkout", "-q", "topic"]);
    let (out, err, code) = repo.run(&[
        "history",
        "list-large-paths",
        "--base",
        "main",
        "--min-bytes",
        "1K",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.starts_with(&format!("range: {point}..{added}, base main\n")),
        "{out}"
    );
    assert!(
        out.contains(&format!("  alive topic/big.bin\n    {added}\n")),
        "{out}"
    );
}

/// With no manifest and no `--base`, the message names both places where the base can be given.
#[test]
fn with_no_base_the_run_names_both_repairs() {
    let repo = Repo::new("no-base");
    repo.commit("base");
    let (out, err, code) = repo.run(&["history", "list-large-paths"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("`--base <rev>`") && err.contains("`[project]`"),
        "{err}"
    );
    let (out, err, code) = repo.run(&["history", "list-large-paths", "--base", "nowhere"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("`nowhere` names no commit"), "{err}");
}

/// The base and HEAD share no commit. In a shallow clone the message says so and gives `git fetch
/// --unshallow`, for `reword` as well. In a full clone the histories are unrelated and that command
/// would not help.
#[test]
fn with_no_merge_base_the_run_names_both_causes_and_the_unshallow() {
    let source = Repo::new("shallow-source");
    source.commit("one");
    source.git(&["branch", "side"]);
    source.commit("two");
    source.commit("three");
    source.git(&["checkout", "-q", "side"]);
    source.commit("side");
    source.git(&["checkout", "-q", "main"]);
    let url = format!("file://{}", source.dir.display());
    let into = tempfile::TempDir::with_prefix("klarch-history-shallow-").expect("a directory");
    git_in(
        into.path(),
        &[
            "clone",
            "-q",
            "--depth",
            "2",
            "--no-single-branch",
            &url,
            "clone",
        ],
    );
    let clone = into.path().join("clone");
    std::fs::write(clone.join("m"), "a message\n").expect("a message file");
    for args in [
        &["history", "list-large-paths", "--base", "origin/side"][..],
        &[
            "history",
            "reword",
            "HEAD",
            "--message-file",
            "m",
            "--base",
            "origin/side",
        ],
    ] {
        let (out, err, code) = run_in(&clone, args);
        assert_eq!(code, 2, "{out}{err}");
        assert!(
            err.contains("share no commit") && err.contains("shallow"),
            "{err}"
        );
        assert!(err.contains("git fetch --unshallow"), "{err}");
    }

    source.git(&["checkout", "-q", "--orphan", "alone"]);
    source.commit("alone");
    let (out, err, code) = source.run(&["history", "list-large-paths", "--base", "main"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("share no commit"), "{err}");
    assert!(!err.contains("git fetch --unshallow"), "{err}");
}

/// `history` has a copy of its own of the function that prints, per
/// `design@knowledge-architect@output-nobody-reads`. When the reader has closed the pipe, it ends
/// with 2 and says nothing.
#[test]
fn a_closed_stdout_ends_history_with_exit_2() {
    let repo = Repo::new("closed-stdout");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("big", &big(2000, b'c'));
    repo.commit("big");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args([
            "history",
            "list-large-paths",
            "--base",
            "base",
            "--min-bytes",
            "1K",
        ])
        .current_dir(&repo.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}

/// Without a manifest no file can be generated again, so any conflict stops the plan. It names the
/// path, and no ref moves.
#[test]
fn with_no_manifest_a_conflict_stops_the_move() {
    let repo = Repo::new("no-manifest-conflict");
    repo.write("a.md", b"a\n");
    let base = repo.commit("base");
    repo.write("a.md", b"one\n");
    repo.commit("one");
    repo.write("a.md", b"two\n");
    let two = repo.commit("two");
    let before = repo.git(&["for-each-ref"]);
    let (out, err, code) = repo.run(&[
        "history",
        "move-commits",
        &two,
        "--after",
        &base,
        "--base",
        &base,
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("its change conflicts at a.md"), "{out}");
    assert_eq!(repo.git(&["for-each-ref"]), before);
}
