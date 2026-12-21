//! `klarch history`, run as a caller runs it: in a git repository with no manifest, where `check`
//! is refused, and in a project whose manifest the binary refuses, per
//! `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.
//!
//! A repository with no manifest is built by each test with git, in a directory of its own; a
//! project with a manifest is a copy of the mock `minimal`.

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

    /// One git command in the repository, which must succeed, with an identity of its own and
    /// none of the variables that would point git elsewhere; its stdout.
    fn git(&self, args: &[&str]) -> String {
        git_in(&self.dir, args)
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        std::fs::write(path, bytes).expect("a written file");
    }

    /// Stage everything and commit it; the new commit's id.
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

/// A blob of `n` bytes that no other test writes, so its id is its own.
fn big(n: usize, tag: u8) -> Vec<u8> {
    let mut bytes = vec![tag; n];
    bytes.push(b'\n');
    bytes
}

/// The claim (C10): in a repository with no manifest, `history list-large-paths --base <rev>` runs
/// and exits 0 over a range that adds a blob at or above the size, from a subdirectory too, while
/// `check` there is refused as before; outside every repository, `history` exits 2. Mutation
/// checked, in `history_without_manifest` of `path@cli@src/cli/mod.rs`:
/// `Err(FindError::NotFound { .. }) => true,` made `Err(FindError::NotFound { .. }) => false,`,
/// which refuses `history` where no manifest is found; caught.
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

/// The claim (C10): where no manifest is found, a binary built from another checkout is refused,
/// the comparison made over the top level of the repository the working directory is in, run from
/// a subdirectory that holds no copy itself. Mutation checked, in `history` of
/// `path@cli@src/cli/mod.rs`: `refuse_a_foreign_build(&top, libraries, packages)?;` removed;
/// caught.
#[test]
fn a_foreign_build_is_refused_over_the_top_level_where_no_manifest_is_found() {
    let repo = Repo::new("foreign");
    repo.write(
        "crates/cli/Cargo.toml",
        b"[package]\nname = \"knowledge-architect\"\n",
    );
    repo.write("sub/a.md", b"# a\n");
    repo.commit("a copy of the tool");
    let (out, err, code) = run_in(
        &repo.dir.join("sub"),
        &["history", "list-large-paths", "--base", "HEAD"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("built from another checkout"), "{err}");
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// A copy of `minimal` with one commit, its manifest's text replaced by `edit` of the pinned text.
fn committed_project(tag: &str, edit: impl Fn(&str) -> String) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    let path = sandbox.path("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the manifest");
    std::fs::write(&path, edit(&text)).expect("the manifest rewritten");
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", "the project"]);
    sandbox
}

/// The claim (C9, its first site, `klarch`): in a project whose manifest pins another version,
/// `history` exits 2 with the version refusal, though it would run there otherwise. Mutation
/// checked, in `main` of `path@cli@src/main.rs`: the guard
/// `if knowledge_architect::cli::history_without_manifest(&found) =>` made `if true =>`, which
/// hands `history` to `cli::history` before the refusals in every case; caught.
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

/// The claim (H7 of the adversarial review of slice 1's steps 2 to 4, in the milestone's decided
/// design of the dispatch): a git repository of its own nested in a project's directory, with no
/// manifest of its own, is governed by no manifest: the project's pin of another version refuses
/// nothing there, the project's `[project] base` is not its base, and `--base` runs it; in the
/// project itself, the same manifest still refuses. Mutation checked, in
/// `history_without_manifest` of `path@cli@src/cli/mod.rs`:
/// `Ok(manifest) => !in_the_work_tree(manifest.root()),` made `Ok(_) => false,`, which governs the
/// nested repository by the project's manifest; and in `in_the_work_tree`,
/// `canonical(root).starts_with(canonical(&top))` made `canonical(&top).starts_with(canonical(root))`;
/// each caught.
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

/// The claim (C11, its refusal): a manifest that cannot be read refuses `history`, exit 2, naming
/// the manifest, rather than running it as where no manifest is found. Mutation checked, in
/// `history_without_manifest` of `path@cli@src/cli/mod.rs`:
/// `Err(FindError::Unreadable(_)) => false,` made `Err(FindError::Unreadable(_)) => true,`, which
/// runs `history` over an unreadable manifest; caught.
#[test]
fn a_manifest_that_cannot_be_read_refuses_history() {
    let sandbox = committed_project("history-unreadable", |text| format!("{text}\n[walk\n"));
    let (out, err, code) = sandbox.run(&["history", "list-large-paths", "--base", "HEAD"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("knowledge-architect.toml"), "{err}");
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The claim (C11, with a manifest): `[project] base` is the base where no `--base` is given,
/// and `--base` overrides it. Mutation checked, in `run` of `path@cli@src/cli/mod.rs`:
/// `manifest.base(),` made `None,`; caught.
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

/// The claim (C14): `list-large-paths` reports each blob the range adds at or above the size, each
/// path it is added under with the commits that add it there, alive or dead at HEAD, and leaves
/// out a blob below the size and one the base already holds; a blob added as `big1`, copied to
/// `big2`, then `big1` deleted, is reported under both paths, `big1` dead; with no blob at or above
/// the size it exits 1. It writes nothing: the refs and the object count are unchanged. Mutations
/// checked: in `list_large_paths` of `path@history@src/large_paths.rs`, the exit code
/// `ExitCode::from(1)` made `ExitCode::SUCCESS`; the two C14 names, alive read as the blob itself
/// among HEAD's tree's entries, `holds_file(&head_tree, &added.path, &mut read)` made
/// `read(&head_tree).map(|entries| entries.iter().any(|e| e.id == blob.id))`; and in `added_blobs`
/// of `path@git@src/history.rs`, the blobs read by `rev-list --objects <base>..<head>` in place of
/// `git log --raw`, which names `big2` alone and, naming no commit, HEAD for each; each caught.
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

/// The claim (C14, the range): the range starts at the merge base of the base and HEAD, not at
/// the base: where the base has moved past the branch point and adds the same blob as the branch,
/// the blob is still reported, under the branch's path, and the range printed opens at the branch
/// point. Mutation checked, in `range` of `path@history@src/range.rs`: `merge_base,` made
/// `merge_base: { let _ = merge_base; base_commit.clone() },`, which reads the base's tree as the
/// range's start; caught.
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

/// The claim (C11, with no manifest): with no `--base` and no manifest, the run exits 2 naming
/// both repairs, and a `--base` that names no commit exits 2 with git's reason. Regression guard
/// of the base's refusal, whose discriminating test is the unit test of
/// `path@history@src/range.rs`.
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

/// The claim (C20): `history` refuses while `GIT_INDEX_FILE` is set, exit 2, before any git runs,
/// nothing written, for each command, `list-large-paths`, `reword --apply`, `backups --apply`,
/// `move-commits --onto --apply` and `squash-scattered --fixups --apply`: in a repository with no manifest, outside every work tree, and in a project
/// whose manifest is found; no file at the index the variable names, and, where the system runs a
/// shell script, a `git` first on `PATH` that logs each call is never called. Mutation checked,
/// in `history` of `path@cli@src/cli/mod.rs`: `knowledge_architect_history::refuse_index_file()?;`
/// removed, which asks git for the top level first, and outside every work tree reports that
/// instead; and in `history_without_manifest` of the same file, its arm
/// `Ok(_) if knowledge_architect_history::refuse_index_file().is_err() => true,` removed, which
/// asks git for the top level in the project; each caught. The order within each of `cli`'s two
/// entries is also the test of `path@testing@tests/history_index_file.rs`, in process; for
/// the other commands the runs here are a regression guard, since `cli` refuses before the
/// history crate does, and the discriminating test of the history crate's own refusal for each
/// command is that of `path@history@tests/index_file.rs`.
#[test]
fn history_refuses_while_git_index_file_is_set() {
    let repo = Repo::new("index-file");
    repo.write("big", &big(2000, b'i'));
    repo.commit("base");
    let outside = tempfile::TempDir::with_prefix("klarch-history-outside-").expect("a directory");
    let project = committed_project("history-index-file", str::to_string);
    let index = repo.dir.join("other-index");
    let scratch = tempfile::TempDir::with_prefix("klarch-history-git-log-").expect("a directory");
    let log = scratch.path().join("git-calls.log");
    // Extended below where the system runs a shell script alone.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut path = std::env::var_os("PATH").unwrap_or_default();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let git = scratch.path().join("git");
        std::fs::write(
            &git,
            format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", log.display()),
        )
        .expect("the logging git");
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).expect("executable");
        let mut paths = vec![scratch.path().to_path_buf()];
        paths.extend(std::env::split_paths(&path));
        path = std::env::join_paths(paths).expect("a PATH");
    }
    let commands: [&[&str]; 5] = [
        &["history", "list-large-paths", "--base", "HEAD"],
        &[
            "history",
            "reword",
            "HEAD",
            "--message-file",
            "m",
            "--base",
            "HEAD~1",
            "--apply",
        ],
        &["history", "backups", "--older-than", "0d", "--apply"],
        &[
            "history",
            "move-commits",
            "--onto",
            "HEAD",
            "--base",
            "HEAD",
            "--apply",
        ],
        &[
            "history",
            "squash-scattered",
            "--fixups",
            "--base",
            "HEAD",
            "--apply",
        ],
    ];
    for (dir, args) in [
        repo.dir.as_path(),
        outside.path(),
        project.path("").as_path(),
    ]
    .into_iter()
    .flat_map(|dir| commands.iter().map(move |args| (dir, *args)))
    {
        let out = Command::new(klarch())
            .args(args)
            .current_dir(dir)
            .env("GIT_INDEX_FILE", &index)
            .env("PATH", &path)
            .output()
            .expect("the binary runs");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{}: {err}", dir.display());
        assert!(
            err.contains("GIT_INDEX_FILE is set"),
            "{}: {err}",
            dir.display()
        );
        assert!(out.stdout.is_empty());
    }
    assert!(!index.exists());
    assert!(
        !log.exists(),
        "git ran: {:?}",
        std::fs::read_to_string(&log)
    );
}

/// The claim (C21): with no merge base of the base and HEAD, the run of `list-large-paths`, and
/// in the shallow clone of `reword` too, exits 2 naming both causes,
/// and, in a clone `--depth 2` of a branch of three commits, `git fetch --unshallow`; in a full
/// repository whose base shares no commit with HEAD, no such repair. Mutation checked, in `range`
/// of `path@history@src/range.rs`: `Err(no_merge_base(base, shallow))` made
/// `Ok::<Range, String>(Range { base: base.to_string(), merge_base: head.clone(), head })`
/// followed by `.or(Err(no_merge_base(base, shallow)))`, which reads the absent merge base as an
/// empty range; caught.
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

/// The claim: `history`, whose crate holds the fifth copy of the writer, ends with exit 2 and
/// reports nothing on stderr when its stdout is closed, per `design@cli@exit-code-ladder`. Mutation
/// checked, in `path@history@src/output.rs`: `std::process::exit(2)` made
/// `std::process::exit(0)`; caught.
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

/// The claim (C6): in a repository with no manifest the binary runs `move-commits` with no hook,
/// and a conflict stops the plan run, exit 1, naming the commit and the path, no ref moved.
/// Mutation checked, in `replay` of `path@history@src/replay.rs`: `} else if !conflicted.is_empty() {`
/// made `} else if false {`, which leaves the conflicted tree to the verification; caught, the
/// message naming no conflict.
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
