//! `klarch history reword` and `klarch history backups`, run as a caller runs them, and what the
//! plan of `squash-scattered` says about old subjects. Each test builds a repository of its own.
//! What the commands promise is in `design@history@report-before-apply` and
//! `design@history@old-head-kept`.

mod support;

use std::path::PathBuf;
use std::process::Command;
use support::run_in;

/// A git repository with no manifest, removed when dropped. Its own configuration sets the
/// identity, no signing, a hooks directory without a hook and no conversion of line endings, so
/// that the settings of the machine change no commit. On Windows nothing else keeps them out, per
/// `design@knowledge-architect@tests-apart-from-the-callers-git`.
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
        let hooks = repo.dir.join(".git").join("no-hooks");
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["config", "user.name", "fixture"]);
        repo.git(&["config", "user.email", "fixture@example.invalid"]);
        repo.git(&["config", "commit.gpgSign", "false"]);
        repo.git(&["config", "core.hooksPath", hooks.to_str().expect("UTF-8")]);
        repo.git(&["config", "core.autocrlf", "false"]);
        repo
    }

    /// Runs git in the repository and returns its stdout. Panics if git fails. The variables that
    /// would point it elsewhere are removed. The dates are fixed in the past, so a rewrite that
    /// puts in the current time shows.
    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .env("GIT_AUTHOR_DATE", "1000000000 +0100")
            .env("GIT_COMMITTER_DATE", "1000000500 +0200")
            .current_dir(&self.dir)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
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
        self.id("HEAD")
    }

    fn id(&self, revision: &str) -> String {
        self.git(&["rev-parse", revision]).trim().to_string()
    }

    /// `bytes` written as an object of `kind` by `git hash-object`; its id.
    fn raw(&self, kind: &str, bytes: &[u8]) -> String {
        let file = self.dir.join(".git").join("klarch-raw-object");
        std::fs::write(&file, bytes).expect("the object's bytes");
        self.git(&[
            "hash-object",
            "-t",
            kind,
            "-w",
            file.to_str().expect("UTF-8"),
        ])
        .trim()
        .to_string()
    }

    /// The message of `commit`, byte for byte as its object holds it.
    fn message(&self, commit: &str) -> Vec<u8> {
        let out = Command::new("git")
            .args(["cat-file", "commit", commit])
            .current_dir(&self.dir)
            .output()
            .expect("git runs");
        let raw = out.stdout;
        let at = raw
            .windows(2)
            .position(|w| w == b"\n\n")
            .expect("a message");
        raw[at + 2..].to_vec()
    }

    /// Every ref with its object, and the counts of the object store. They are the same before and
    /// after a run that moved no ref and wrote no object.
    fn state(&self) -> String {
        let refs = self.git(&["for-each-ref", "--format=%(objectname) %(refname)"]);
        let counts = self.git(&["count-objects", "-v"]);
        let counts: Vec<&str> = counts
            .lines()
            .filter(|l| l.starts_with("count:") || l.starts_with("in-pack:"))
            .collect();
        format!("{refs}{}", counts.join("\n"))
    }

    /// A message file outside the repository's work tree; its path as an argument.
    fn message_file(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.dir.parent().expect("the scratch").join(name);
        std::fs::write(&path, bytes).expect("a message file");
        path.to_str().expect("UTF-8").to_string()
    }

    fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }

    /// Installs the git hook `name`, a shell script holding `body`, and points `core.hooksPath` at
    /// it.
    fn hook(&self, name: &str, body: &str) {
        let hooks = self.dir.join(".git").join("test-hooks");
        std::fs::create_dir_all(&hooks).expect("a hooks directory");
        let file = hooks.join(name);
        std::fs::write(&file, format!("#!/bin/sh\n{body}")).expect("a hook");
        // Git for Windows runs it without asking for a permission.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
        self.git(&["config", "core.hooksPath", hooks.to_str().expect("UTF-8")]);
    }
}

/// A repository with a commit tagged `base` and three commits above it, `one`, `two` and `three`,
/// each adding a file; their ids.
fn three_commits(tag: &str) -> (Repo, [String; 3]) {
    let repo = Repo::new(tag);
    repo.write("base.md", b"base\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    let mut ids = Vec::new();
    for name in ["one", "two", "three"] {
        repo.write(&format!("{name}.md"), format!("{name}\n").as_bytes());
        ids.push(repo.commit(name));
    }
    (repo, ids.try_into().expect("three ids"))
}

/// The line of `out` that opens with `prefix`, the prefix removed.
fn line<'a>(out: &'a str, prefix: &str) -> &'a str {
    out.lines()
        .find_map(|l| l.strip_prefix(prefix))
        .unwrap_or_else(|| panic!("no line `{prefix}` in:\n{out}"))
}

/// Without `--apply` nothing is written, not even an object, and the exit code says whether
/// `--apply` would succeed. The plan counts as rewritten only the commits from the first one named,
/// and mentions no note on a commit before it.
#[test]
fn a_plan_run_writes_nothing_and_says_whether_apply_would_succeed() {
    let (repo, [one, two, _]) = three_commits("reword-plan");
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let before = repo.state();
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("--apply would succeed"), "{out}");
    assert_eq!(repo.state(), before, "the plan run wrote");

    let base = repo.id("base");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &base,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("commit {base} is not in the range")),
        "{out}"
    );
    assert!(out.contains("--apply would refuse"), "{out}");
    assert_eq!(repo.state(), before, "the plan run wrote");

    repo.git(&["notes", "add", "-m", "a note", &one]);
    let file = repo.message_file("two.msg", b"two, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &two,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("plan: reword 1 commit(s), rewrite 2\n"),
        "{out}"
    );
    assert!(!out.contains(&format!("note: {one}")), "{out}");
}

/// `reword --apply` replaces the named messages byte for byte and nothing else. Trees, authors,
/// committers, dates and the other messages stay. The output names the backup ref and an undo that
/// works. The plan names a signature that it drops and a note that stays on an old commit.
#[test]
fn apply_replaces_the_named_messages_and_nothing_else() {
    let repo = Repo::new("reword-apply");
    repo.write("base.md", b"base\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("one.md", b"one\n");
    let one = repo.commit("one");
    repo.write("two.md", b"two\n");
    let unsigned = repo.commit("two");
    let tree = repo.id("HEAD^{tree}");
    let signed = repo.raw(
        "commit",
        format!(
            "tree {tree}\nparent {one}\nauthor fixture <fixture@example.invalid> 1000000000 +0100\n\
             committer fixture <fixture@example.invalid> 1000000500 +0200\n\
             gpgsig -----BEGIN PGP SIGNATURE-----\n fake\n -----END PGP SIGNATURE-----\n\ntwo\n"
        )
        .as_bytes(),
    );
    repo.git(&["update-ref", "refs/heads/main", &signed, &unsigned]);
    repo.write("three.md", b"three\n");
    let three = repo.commit("three");
    repo.git(&["notes", "add", "-m", "a note", &three]);

    let message = b"one, reworded\n\n# a line opening with a hash\n\n\n";
    let file = repo.message_file("one.msg", message);
    let log = |range: &str| {
        repo.git(&[
            "log",
            "--date=raw",
            "--format=%T %an %ae %ad %cn %ce %cd",
            range,
        ])
    };
    let before = log("base..HEAD");
    let head_tree = repo.id("HEAD^{tree}");

    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        "--message-for",
        &one,
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains(
            "    new: one, reworded\n    body: -0 +2 lines\n    blank lines at the end: 0 before, 2 now\n"
        ),
        "{out}"
    );
    assert!(
        out.contains(&format!("signature dropped: {signed}")),
        "{out}"
    );
    assert!(
        out.contains(&format!(
            "note: {three} carries a note in refs/notes/commits"
        )),
        "{out}"
    );
    let new_head = repo.id("HEAD");
    assert_ne!(new_head, three);
    assert_eq!(repo.id("HEAD^{tree}"), head_tree);
    assert_eq!(
        log("base..HEAD"),
        before,
        "a tree, an author, a committer or a date changed"
    );
    assert_eq!(repo.message(&repo.id("HEAD~2")), message.to_vec());
    assert_eq!(repo.message(&repo.id("HEAD~1")), b"two\n".to_vec());
    assert_eq!(repo.message(&new_head), b"three\n".to_vec());
    assert_eq!(repo.id("HEAD~3"), repo.id("base"));

    let backup = line(&out, "backup: ");
    assert!(
        backup.starts_with("refs/klarch-history/reword/main/"),
        "{backup}"
    );
    assert_eq!(repo.id(backup), three, "the backup ref holds the old head");
    let undo = line(&out, "undo:   ");
    assert_eq!(
        undo,
        format!("git update-ref refs/heads/main {three} {new_head}")
    );
    let words: Vec<&str> = undo.split(' ').skip(1).collect();
    repo.git(&words);
    assert_eq!(repo.id("HEAD"), three, "the undo moved the branch back");
}

/// `reword --apply` works beside uncommitted changes, and leaves the index, the files and the
/// status byte for byte as they were.
///
/// Read the status here with `--no-optional-locks`. A plain `git status` can write the index that
/// this test compares, per `grounding@version-control@stale-index-entries`.
#[test]
fn apply_with_a_dirty_tree_leaves_the_index_the_tree_and_the_status_as_they_were() {
    let (repo, [one, ..]) = three_commits("reword-dirty");
    repo.write("one.md", b"one, staged\n");
    repo.git(&["add", "one.md"]);
    repo.write("one.md", b"one, staged, then changed\n");
    repo.write("two.md", b"two, unstaged\n");
    repo.write("untracked.md", b"untracked\n");
    let snapshot = || {
        let status = repo.git(&["--no-optional-locks", "status", "--porcelain=v2"]);
        let index = std::fs::read(repo.dir.join(".git/index")).expect("the index");
        let files: Vec<Vec<u8>> = ["one.md", "two.md", "three.md", "untracked.md"]
            .iter()
            .map(|f| std::fs::read(repo.dir.join(f)).expect("a file"))
            .collect();
        (status, index, files)
    };
    let before = snapshot();
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert_ne!(repo.id("HEAD~2"), one, "the branch moved");
    assert!(
        snapshot() == before,
        "the index, a file or the status changed"
    );
}

/// The plan prints the base. For a remote-tracking ref it adds when the ref last moved, since an
/// old one puts commits into the range that have landed. The time is that of the newest entry in
/// the reflog, so the reflog here has two. Without an entry the plan says so.
#[test]
fn the_plan_prints_when_a_remote_tracking_base_last_moved() {
    let (repo, [one, ..]) = three_commits("reword-base");
    let base = repo.id("base");
    let first = one.clone();
    repo.git(&["update-ref", "refs/remotes/origin/main", &base]);
    let zero = "0".repeat(40);
    let log = repo.dir.join(".git/logs/refs/remotes/origin/main");
    std::fs::write(
        &log,
        format!(
            "{zero} {first} f <f@x> 1000000000 +0000\tfetch: one\n\
             {first} {base} f <f@x> 1796481002 +0000\tfetch: two\n"
        ),
    )
    .expect("a reflog");
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let args = [
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "origin/main",
    ];
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        line(&out, "base: "),
        "origin/main, refs/remotes/origin/main last moved 2026-12-05T14:30:02Z"
    );

    std::fs::remove_file(&log).expect("the reflog removed");
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    let printed = line(&out, "base: ");
    assert!(printed.contains("refs/remotes/origin/main"), "{printed}");
    assert!(printed.contains("reflog holds no entry"), "{printed}");

    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(line(&out, "base: "), "base");
}

/// A merge in the range and a detached HEAD are refused, in the plan and with `--apply`, and
/// nothing is written. With a replace ref or a line in .git/info/grafts, git lists the merge with a
/// single parent. Rewriting it from that list would lose the other one, so the stored commit has to
/// decide.
#[test]
fn a_merge_in_the_range_and_a_detached_head_are_refused() {
    let repo = Repo::new("reword-merge");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("side.md", b"side\n");
    repo.commit("side");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("main.md", b"main\n");
    let first_parent = repo.commit("main");
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge", "side"]);
    let merge = repo.id("HEAD");
    repo.write("after.md", b"after\n");
    let after = repo.commit("after");
    let file = repo.message_file("after.msg", b"after, reworded\n");
    let refused = |case: &str| {
        let before = repo.state();
        for apply in [false, true] {
            let mut args = vec![
                "history",
                "reword",
                &after,
                "--message-file",
                &file,
                "--base",
                "base",
            ];
            if apply {
                args.push("--apply");
            }
            let (out, err, code) = repo.run(&args);
            assert_eq!(code, 1, "{case}: {out}{err}");
            assert!(
                out.contains(&format!("commit {merge} names 2 parents")),
                "{case}: {out}"
            );
            assert_eq!(
                repo.state(),
                before,
                "{case}: a ref moved or an object was written"
            );
        }
    };
    refused("a merge");
    repo.git(&["replace", "--graft", &merge, &first_parent]);
    refused("a replace graft");
    repo.git(&["replace", "-d", &merge]);
    std::fs::write(
        repo.dir.join(".git/info/grafts"),
        format!("{merge} {first_parent}\n"),
    )
    .expect("a grafts file");
    refused("a grafts line");
    std::fs::remove_file(repo.dir.join(".git/info/grafts")).expect("removed");

    let (repo, [one, ..]) = three_commits("reword-detached");
    repo.git(&["checkout", "-q", "--detach"]);
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let before = repo.state();
    for apply in [false, true] {
        let mut args = vec![
            "history",
            "reword",
            &one,
            "--message-file",
            &file,
            "--base",
            "base",
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = repo.run(&args);
        assert_eq!(code, 1, "{out}{err}");
        assert!(out.contains("HEAD is detached"), "{out}");
        assert_eq!(repo.state(), before);
    }
}

/// Runs `reword` on `commit` with the message `bytes`, first the plan and then `--apply`. Each has
/// to exit 1, name the commit, say `expected` and write nothing.
fn refused_message(repo: &Repo, commit: &str, bytes: &[u8], expected: &str) {
    let file = repo.message_file("refused.msg", bytes);
    let before = repo.state();
    for apply in [false, true] {
        let mut args = vec![
            "history",
            "reword",
            commit,
            "--message-file",
            &file,
            "--base",
            "base",
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = repo.run(&args);
        assert_eq!(code, 1, "{expected}: {out}{err}");
        assert!(out.contains(&format!("commit {commit}")), "{out}");
        assert!(out.contains(expected), "{expected}: {out}");
        assert_eq!(repo.state(), before, "{expected}: written");
    }
}

/// Git refuses to write a commit whose message holds a NUL byte. The plan has to say so before, and
/// nothing is written.
#[test]
fn a_message_holding_a_nul_byte_is_refused() {
    let (repo, [one, ..]) = three_commits("reword-nul");
    refused_message(&repo, &one, b"one\0reworded\n", "NUL byte");
}

/// The plan already refuses a message equal to the current one, an empty one, which includes white
/// space alone, and a commit whose `encoding` header is not UTF-8. `UTF-8` in any case and `utf8`
/// both count as UTF-8.
#[test]
fn an_equal_message_an_empty_one_and_a_foreign_encoding_are_refused() {
    let (repo, [one, ..]) = three_commits("reword-messages");
    refused_message(&repo, &one, b"one\n", "its current message");
    refused_message(&repo, &one, b"", "empty");
    refused_message(&repo, &one, b"\n \n\t\n", "empty");

    let repo = Repo::new("reword-encoding");
    let base = repo.commit("base");
    repo.git(&["tag", "base"]);
    let tree = repo.id("HEAD^{tree}");
    let header = |encoding: &str| {
        repo.raw(
            "commit",
            format!(
                "tree {tree}\nparent {base}\nauthor f <f@x> 1000000000 +0000\n\
                 committer f <f@x> 1000000000 +0000\nencoding {encoding}\n\ncaf\u{e9}\n"
            )
            .as_bytes(),
        )
    };
    let latin = header("ISO-8859-1");
    repo.git(&["update-ref", "refs/heads/main", &latin]);
    refused_message(&repo, &latin, b"cafe\n", "encoding header `ISO-8859-1`");
    let file = repo.message_file("utf8.msg", b"cafe\n");
    for name in ["UTF-8", "utf8"] {
        let utf8 = header(name);
        repo.git(&["update-ref", "refs/heads/main", &utf8]);
        let (out, err, code) = repo.run(&[
            "history",
            "reword",
            &utf8,
            "--message-file",
            &file,
            "--base",
            "base",
        ]);
        assert_eq!(code, 0, "{name}: {out}{err}");
    }
}

/// A message that is not valid UTF-8 is refused with the place of the first bad byte, per
/// `design@history@messages-in-another-encoding`. U+FFFE is valid UTF-8 and has to be written,
/// although git's own check refuses it.
#[test]
fn a_message_that_is_not_utf_8_is_refused() {
    let (repo, [.., three]) = three_commits("reword-not-utf8");
    refused_message(&repo, &three, b"caf\xe9\n", "not valid UTF-8 at byte 3");
    let mut commit = three;
    for message in ["caf\u{e9}\n", "x\u{fffe}\n"] {
        let file = repo.message_file("utf8.msg", message.as_bytes());
        let (out, err, code) = repo.run(&[
            "history",
            "reword",
            &commit,
            "--message-file",
            &file,
            "--base",
            "base",
            "--apply",
        ]);
        assert_eq!(code, 0, "{message:?}: {out}{err}");
        commit = repo.id("HEAD");
        assert_eq!(repo.message(&commit), message.as_bytes());
    }
}

/// The backup refs of `with_backups`. Their dates are far from the present, so one is old and the
/// other young whatever the clock says.
const OLD: &str = "refs/klarch-history/reword/gone/20000101T000000Z";
const YOUNG: &str = "refs/klarch-history/reword/gone/29991231T000000Z";

/// A repository with two backup refs of a deleted branch. Nothing else holds their commit, as after
/// a rebase merge.
fn with_backups(tag: &str) -> Repo {
    let (repo, _) = three_commits(tag);
    repo.git(&["checkout", "-q", "-b", "gone"]);
    let gone = repo.commit("gone");
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["branch", "-D", "gone"]);
    for name in [OLD, YOUNG] {
        repo.git(&["update-ref", name, &gone, ""]);
    }
    repo
}

fn backup_refs(repo: &Repo) -> Vec<String> {
    repo.git(&[
        "for-each-ref",
        "--format=%(refname)",
        "refs/klarch-history/",
    ])
    .lines()
    .map(str::to_string)
    .collect()
}

/// Someone pastes the printed undo and clean-up commands into a shell. With `;` and `$(` in the
/// name of the branch they still have to act on that branch and run nothing else.
#[test]
fn the_printed_commands_run_as_printed_whatever_the_branch_s_name() {
    let (repo, [_, two, _]) = three_commits("reword-hostile-branch");
    let branch = "x;touch$(pwned)";
    repo.git(&["checkout", "-q", "-b", branch]);
    let old = repo.id("HEAD");
    let file = repo.message_file("two.msg", b"two, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &two,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let paste = |command: &str| {
        let ran = Command::new("sh")
            .args(["-c", command])
            .current_dir(&repo.dir)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .output()
            .expect("sh runs");
        assert!(
            ran.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        assert!(!repo.dir.join("pwned").exists(), "{command}");
    };
    let undo = line(&out, "undo:   ");
    paste(undo);
    assert_eq!(repo.id(&format!("refs/heads/{branch}")), old, "{undo}");
    assert_eq!(backup_refs(&repo).len(), 1);
    paste(line(&out, "clean up, once you have checked the result: "));
    assert_eq!(backup_refs(&repo), [""; 0]);
}
/// Backups leave by age or by name, even when nothing else holds their commits. The listing alone
/// drops nothing, and a name outside the backups drops nothing either.
#[test]
fn backups_leave_by_age_or_by_name() {
    let repo = with_backups("backups");
    let before = repo.state();
    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "30d"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("backups: 2\n"), "{out}");
    // The id is what lets someone create a backup again after dropping it by mistake.
    let id = repo.id(OLD);
    assert!(out.contains(&format!("{OLD} {id} ")), "{out}");
    assert!(out.contains(&format!("would drop: {OLD}\n")), "{out}");
    assert!(!out.contains(&format!("would drop: {YOUNG}")), "{out}");
    let (out, err, code) = repo.run(&[
        "history",
        "backups",
        "--drop",
        "refs/heads/main",
        "--drop",
        YOUNG,
        "--apply",
    ]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("`refs/heads/main` is no backup ref"), "{err}");
    assert_eq!(repo.state(), before);

    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "30d", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(backup_refs(&repo), [YOUNG]);
    let (out, err, code) = repo.run(&["history", "backups", "--drop", YOUNG, "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(backup_refs(&repo), [""; 0]);
}

/// A second rewrite keeps the backup of the first beside its own.
#[test]
fn a_rewrite_drops_no_backup_ref() {
    let (repo, [one, two, _]) = three_commits("reword-keeps-backups");
    let file = repo.message_file("two.msg", b"two, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &two,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let kept = backup_refs(&repo);
    assert_eq!(kept.len(), 2);

    // The command the report gives to clean up drops this rewrite's backup alone.
    let drop = line(&out, "clean up, once you have checked the result: git ");
    repo.git(&drop.split(' ').collect::<Vec<_>>());
    let left = backup_refs(&repo);
    assert_eq!(left.len(), 1);
    assert!(drop.split(' ').all(|word| word != left[0]), "{drop}");
}

/// Exit 2 says that nothing was dropped, so it is right only if git refuses the first drop. After
/// another drop the exit code is 1 and the output names the ref that stayed. A
/// `reference-transaction` hook makes git refuse one ref.
#[test]
fn a_failed_drop_exits_2_where_it_is_the_first_and_1_after_another() {
    let refuse = |name: &str| {
        format!(
            "[ \"$1\" = prepared ] || exit 0\n\
             while read old new ref; do [ \"$ref\" = \"{name}\" ] && exit 1; done\n\
             exit 0\n"
        )
    };
    let args = [
        "history", "backups", "--drop", OLD, "--drop", YOUNG, "--apply",
    ];

    let repo = with_backups("backups-first-drop-fails");
    repo.hook("reference-transaction", &refuse(OLD));
    let before = repo.state();
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains(&format!("cannot drop {OLD}")), "{err}");
    assert!(err.contains("nothing dropped"), "{err}");
    assert_eq!(repo.state(), before, "dropped");

    let repo = with_backups("backups-later-drop-fails");
    repo.hook("reference-transaction", &refuse(YOUNG));
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("dropped: {OLD}\n")), "{out}");
    assert!(out.contains(&format!("not dropped: {YOUNG}:")), "{out}");
    assert_eq!(backup_refs(&repo), [YOUNG]);
}

/// A HEAD that points to a tag or to a remote-tracking ref is on no branch. Rewriting there would
/// move that ref, so it is refused like a detached HEAD. The `range:` line of the plan names the
/// ref too.
#[test]
fn a_head_on_a_tag_or_a_remote_tracking_ref_is_refused() {
    for (tag, target) in [
        ("reword-head-on-a-tag", "refs/tags/tip"),
        ("reword-head-on-a-remote", "refs/remotes/origin/feature"),
    ] {
        let (repo, [one, ..]) = three_commits(tag);
        repo.git(&["update-ref", target, "HEAD", ""]);
        repo.git(&["symbolic-ref", "HEAD", target]);
        let file = repo.message_file("one.msg", b"one, reworded\n");
        let before = repo.state();
        for apply in [false, true] {
            let mut args = vec![
                "history",
                "reword",
                &one,
                "--message-file",
                &file,
                "--base",
                "base",
            ];
            if apply {
                args.push("--apply");
            }
            let (out, err, code) = repo.run(&args);
            assert_eq!(code, 1, "{target}: {out}{err}");
            assert!(
                out.contains(&format!("refused: HEAD is on {target}, which is no branch")),
                "{out}"
            );
            assert!(
                line(&out, "range: ").ends_with(&format!(" on {target}")),
                "{out}"
            );
            assert_eq!(
                repo.state(),
                before,
                "{target}: a ref moved or an object was written"
            );
        }
    }
}

/// Someone else moves the branch after the backup ref is made and before the rewrite moves it.
/// Their move stays. `reword --apply` exits 1 and names the backup, which holds the old head. The
/// other writer here is a hook that runs once the backup ref is committed.
#[test]
fn a_lost_compare_and_swap_leaves_the_backup_ref_and_exits_1() {
    let (repo, [one, two, three]) = three_commits("reword-lost-swap");
    repo.hook(
        "reference-transaction",
        &format!(
            "[ \"$1\" = committed ] || exit 0\n\
             while read old new ref; do\n\
             case \"$ref\" in refs/klarch-history/*) git update-ref refs/heads/main {two} ;; esac\n\
             done\n\
             exit 0\n"
        ),
    );
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("not moved: refs/heads/main: "), "{out}");
    assert_eq!(repo.id("refs/heads/main"), two, "the other writer's move");
    let backup = line(&out, "backup: ");
    let backup = backup.split(',').next().expect("a name");
    assert!(
        backup.starts_with("refs/klarch-history/reword/main/"),
        "{backup}"
    );
    assert_eq!(repo.id(backup), three, "the backup ref holds the old head");
}

/// One call changes a text in the messages of several commits. If one of them does not contain it
/// exactly once, nothing moves, and the refusal names that commit alone.
#[test]
fn replace_edits_the_messages_that_contain_the_text_once() {
    let (repo, [one, two, three]) = three_commits("reword-replace");
    let before = repo.state();
    let edit = |old: &str, new: &str, commits: &[&str]| {
        let mut args = vec!["history", "reword", "--base", "base", "--apply"];
        args.extend(commits);
        args.extend(["--replace", old, new]);
        repo.run(&args)
    };
    let (out, err, code) = edit("o", "0", &[&one, &two, &three]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches("refused: ").count(), 1, "{out}");
    assert!(
        out.contains(&format!(
            "refused: commit {three}: its message does not contain \"o\""
        )),
        "{out}"
    );
    let (out, err, code) = edit("e", "3", &[&one, &three]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches("refused: ").count(), 1, "{out}");
    assert!(
        out.contains(&format!(
            "refused: commit {three}: its message contains \"e\" 2 times"
        )),
        "{out}"
    );
    assert_eq!(repo.state(), before, "written");

    let (out, err, code) = edit("o", "-o-", &[&one, &two]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(repo.message("HEAD~2"), b"-o-ne\n");
    assert_eq!(repo.message("HEAD~1"), b"tw-o-\n");
    assert_eq!(repo.message("HEAD"), b"three\n");
}

/// A filter gets the message and the commit's id, and what it prints is kept byte for byte. If it
/// fails for one commit nothing moves, even if it printed a message first. A commit outside the
/// range never reaches it.
#[test]
fn filter_edits_each_message_and_a_failure_moves_nothing() {
    let (repo, [one, two, three]) = three_commits("reword-filter");
    let base = repo.id("base");
    let before = repo.state();
    let filter = |command: &str, commits: &[&str]| {
        let mut args = vec!["history", "reword", "--base", "base", "--apply"];
        args.extend(commits);
        args.extend(["--filter", command]);
        repo.run(&args)
    };
    let failing = format!("echo new; test $GIT_COMMIT != {two}");
    let (out, err, code) = filter(&failing, &[&one, &two]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("refused: commit {two}: the filter failed")),
        "{out}"
    );
    assert_eq!(out.matches("refused: ").count(), 1, "{out}");
    let (out, err, code) = filter("touch ran; echo new", &[&base]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("refused: commit {base} is not in the range")),
        "{out}"
    );
    assert!(!repo.dir.join("ran").exists(), "the filter ran");
    assert_eq!(repo.state(), before, "written");

    let (out, err, code) = filter("cat; echo; echo \"was $GIT_COMMIT\"", &[&one, &three]);
    assert_eq!(code, 0, "{out}{err}");
    let with_id = |name: &str, id: &str| format!("{name}\n\nwas {id}\n").into_bytes();
    assert_eq!(repo.message("HEAD~2"), with_id("one", &one));
    assert_eq!(repo.message("HEAD~1"), b"two\n");
    assert_eq!(repo.message("HEAD"), with_id("three", &three));
}

/// The places that the plan names for each old subject, one line each, without the commit ids.
fn quoted(out: &str) -> Vec<String> {
    out.lines()
        .skip_while(|l| !l.starts_with("old subject still quoted: "))
        .take_while(|l| l.starts_with("old subject") || l.starts_with("    "))
        .map(|l| match l.strip_prefix("    commit ") {
            Some(rest) => rest.split_once(' ').expect("an id and a subject").1.into(),
            None => l.trim_start().to_string(),
        })
        .collect()
}

/// A reader who follows such a quotation later finds no commit of that name. Most are wrapped, so
/// both are here, and `words.md` holds the same words in another order. A quotation that the same
/// run repairs is not reported.
#[test]
fn a_reword_names_what_still_quotes_the_old_subject() {
    let repo = Repo::new("quoted-reword");
    // Colour codes around a path would hide the file from the plan.
    repo.git(&["config", "color.ui", "always"]);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    let parser = repo.commit("[a] Add the date parser");
    repo.write("notes.md", b"See \"Add the date\n  parser\".\n");
    repo.write("words.md", b"The parser: Add\nthe date.\n");
    repo.commit("later\n\nIt needs \"[a] Add the\ndate parser\".");
    let last = repo.commit("last\n\nAlso \"Add the date parser\".");
    let subject = repo.message_file("parser.msg", b"[a] Read dates\n");
    let mut args = vec!["history", "reword", "--base", "base"];
    args.extend(["--message-for", &parser, &subject]);
    let found = "old subject still quoted: Add the date parser";

    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(quoted(&out), [found, "later", "last", "notes.md"], "{out}");

    let repaired = repo.message_file("last.msg", b"last\n\nAlso \"Read dates\".\n");
    args.extend(["--message-for", &last, &repaired, "--apply"]);
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(quoted(&out), [found, "later", "notes.md"], "{out}");
}

/// An `amend!` replaces the subject of its target. A gather loses the subjects of the commits it
/// folds, unless their messages are joined.
#[test]
fn a_fold_names_what_still_quotes_a_subject_that_it_drops() {
    let repo = Repo::new("quoted-fold");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    let parser = repo.commit("Add the date parser");
    let printer = repo.commit("Add the date printer");
    repo.write("notes.md", b"See \"Add the date printer\".\n");
    repo.commit("later\n\nIt needs \"Add the date parser\".");
    let gather = ["history", "squash-scattered", "--base", "base"];

    let (out, err, code) = repo.run(&[&gather[..], &[&parser, &printer]].concat());
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(quoted(&out), [""; 0], "{out}");
    let keep = [&parser, &printer, "--keep-anchor-message"];
    let (out, err, code) = repo.run(&[&gather[..], &keep].concat());
    assert_eq!(code, 0, "{out}{err}");
    let found = "old subject still quoted: Add the date printer";
    assert_eq!(quoted(&out), [found, "notes.md"], "{out}");

    repo.commit("amend! Add the date parser\n\nRead dates");
    let (out, err, code) = repo.run(&[&gather[..], &["--fixups", "--apply"]].concat());
    assert_eq!(code, 0, "{out}{err}");
    let found = "old subject still quoted: Add the date parser";
    assert_eq!(quoted(&out), [found, "later"], "{out}");
}

/// Two messages for one commit, named by two revisions, are refused with exit 2 and nothing is
/// written.
#[test]
fn a_commit_named_twice_is_refused() {
    let (repo, [one, ..]) = three_commits("reword-twice");
    let first = repo.message_file("first.msg", b"one, first\n");
    let second = repo.message_file("second.msg", b"one, second\n");
    let before = repo.state();
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        "--message-for",
        &one,
        &first,
        "--message-for",
        "HEAD~2",
        &second,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains(&format!(
            "commit {one} is named twice, the second time as `HEAD~2`"
        )),
        "{err}"
    );
    assert_eq!(repo.state(), before, "written");
}

/// With the base at HEAD the range is empty. The refusal says so, and names the commit that is
/// outside it.
#[test]
fn an_empty_range_is_refused() {
    let (repo, [.., three]) = three_commits("reword-empty-range");
    let file = repo.message_file("three.msg", b"three, reworded\n");
    let before = repo.state();
    for apply in [false, true] {
        let mut args = vec![
            "history",
            "reword",
            &three,
            "--message-file",
            &file,
            "--base",
            "main",
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = repo.run(&args);
        assert_eq!(code, 1, "--apply {apply}: {out}{err}");
        assert!(out.contains("refused: the range holds no commit"), "{out}");
        assert!(
            out.contains(&format!("refused: commit {three} is not in the range")),
            "{out}"
        );
        assert_eq!(repo.state(), before, "written");
    }
}

/// With a line in .git/info/grafts, git can list a range whose commits do not follow each other.
/// The stored parent decides, and the plan refuses.
#[test]
fn a_parent_that_is_not_the_commit_before_it_is_refused() {
    let (repo, [one, _, three]) = three_commits("reword-grafted");
    std::fs::write(
        repo.dir.join(".git/info/grafts"),
        format!("{three} {one}\n"),
    )
    .expect("a grafts file");
    let file = repo.message_file("one.msg", b"one, reworded\n");
    let before = repo.state();
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &one,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!(
            "commit {three}: its parent is not the commit before it in the range"
        )),
        "{out}"
    );
    assert_eq!(repo.state(), before, "written");
}
