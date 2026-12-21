//! `klarch history reword` and `klarch history backups`, run as a caller runs them, in git
//! repositories built by each test with git, in a directory of their own, never in this checkout,
//! per `design@history@report-before-apply`, `design@history@old-head-kept` and
//! `design@history@backups-drop-only-what-another-ref-holds`.
//!
//! A file of its own beside `path@testing@tests/history.rs`, which holds `list-large-paths` and the
//! dispatch, per `issue@testing@binary-rs-is-past-one-read`: the rewrites need a repository whose
//! own configuration isolates every commit from the machine's, which that file's repository does
//! not set.

mod support;

use std::path::PathBuf;
use std::process::Command;
use support::run_in;

/// A git repository with no manifest, in a scratch directory removed when dropped, whose own
/// configuration sets the identity, signing off, a hooks directory that holds no hook and no line
/// ending conversion, so the machine's configuration reaches no commit, per
/// `issue@check@the-tests-read-the-machine-s-git-configuration`.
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

    /// One git command in the repository, which must succeed, with none of the variables that
    /// would point git elsewhere, and fixed dates; its stdout.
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

    /// The message of `commit`, every byte of its object after the blank line ending its headers.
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

    /// Every ref with its object, and the object store's counts: equal before and after a run that
    /// moved no ref and wrote no object.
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

    /// The git hook `name`, a shell script holding `body`, in a hooks directory of its own that
    /// the repository's configuration then names.
    #[cfg(unix)]
    fn hook(&self, name: &str, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        let hooks = self.dir.join(".git").join("test-hooks");
        std::fs::create_dir_all(&hooks).expect("a hooks directory");
        let file = hooks.join(name);
        std::fs::write(&file, format!("#!/bin/sh\n{body}")).expect("a hook");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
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

/// The claim (C6): `reword` without `--apply` writes nothing, no ref moved and no object written,
/// and exits 0 where `--apply` would succeed and 1 where it would refuse; the plan counts as
/// rewritten the commits from the first one named, and names no note on a commit before it.
/// Mutations checked, in `reword` of `path@history@src/reword.rs`: `let _ = git::reword(top,
/// &old.iter().map(|(i, _)| i.clone()).collect::<Vec<_>>(), &plan.messages);` put before
/// `if !args.apply {`, which writes the new commits in the plan run; and the refusal's
/// `return Ok(ExitCode::from(1));` made `return Ok(ExitCode::SUCCESS);`; and in `plan` (R6 of the
/// adversarial review of `reword`), `first = first.min(at);` made `first = 0;`, which counts every
/// commit of the range; each caught.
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

/// The claim (C7): `reword --apply` replaces the messages it names, byte for byte, and nothing
/// else: every rewritten commit keeps its tree, author, committer and dates, every commit it did
/// not name keeps its message, the tree at HEAD is unchanged, the backup ref holds the old head,
/// the branch moved, and the output names the backup ref and the undo, which moves the branch back;
/// the plan names a signature it drops and a note left on an old commit. Mutations checked: in
/// `CommitObject::rewritten` of `path@git@src/objects.rs`, `raw.extend_from_slice(bytes);` made
/// `raw.extend_from_slice(if name == b"committer" { b"committer x <x@x> 1 +0000\n" } else { bytes });`,
/// a fresh committer on each rewritten commit, which the run's verification refuses; in `plan` of
/// `path@history@src/reword.rs`, `messages.insert(commits[at].0.clone(), message.clone());` made
/// `messages.insert(commits[(at + 1).min(commits.len() - 1)].0.clone(), message.clone());`, which
/// rewords the commit after the one named; and in `plan_lines`, `if let Some(refs) = notes.get(id) {`
/// made `if let Some(refs) = None::<&Vec<String>> {`; each caught.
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

/// The claim (C8, P4 of the milestone): `reword --apply` with staged and unstaged changes and an
/// untracked file leaves the index, the working tree and `git status --porcelain=v2`, read with
/// `--no-optional-locks`, byte-identical. The status is read with `--no-optional-locks` since a
/// plain `git status` rewrites `.git/index` when its cached stat data is stale, which would change
/// the index this test compares. Measured with git 2.53.0, the Debian package: after a `touch` of a
/// tracked file, the index's bytes and its modification time are unchanged by
/// `git --no-optional-locks status --porcelain`, and both change with `git status --porcelain`. The
/// script, run in a new empty directory:
///
/// ```sh
/// export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
/// export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
/// git init -q -b main st; cd st; git config commit.gpgsign false
/// echo a >a; git add a; git commit -qm a; sleep 1.1; touch a
/// sha1sum .git/index; stat -c %y .git/index
/// git --no-optional-locks status --porcelain; sha1sum .git/index; stat -c %y .git/index   # same
/// git status --porcelain; sha1sum .git/index; stat -c %y .git/index                       # changed
/// ```
///
/// Mutations checked, in `apply` of
/// `path@history@src/reword.rs`, put after `Moved::Done { backup } => {`:
/// `let _ = git::git(top).args(["reset", "-q"]).output();`, a reset of the index to HEAD; and,
/// separately, `let _ = git::git(top).args(["checkout", "-q", "--force", "main"]).output();`; each
/// caught.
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

/// The claim (C12, P5 of the milestone): the plan prints the base, and, where it is a
/// remote-tracking ref, when that ref last moved, the newest entry of its reflog, or that its
/// reflog holds no entry. Mutations checked: in `ref_last_moved` of `path@git@src/refs.rs`,
/// `"1",` made `"2",`, which reads the older entry of two; and in `base_line` of
/// `path@history@src/range.rs`, `Some((name, moved.map(crate::utc::seconds)))` made
/// `moved.map(|m| (name, Some(crate::utc::seconds(m))))`, which omits the line where the reflog
/// holds no entry; each caught.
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

/// The claim (C15): a range holding a merge commit is refused, exit 1 in the plan run, naming the
/// merge by its two parents, and `--apply` then writes nothing; the refusal holds where
/// `git replace --graft` makes the merge look single-parent, and where a `.git/info/grafts` line
/// does; a detached HEAD is refused the same way. Mutations checked: in `read_commit_object` of
/// `path@git@src/objects.rs`, `"--no-replace-objects",` removed, which the replace case sees as no
/// merge; in `commits` of `path@history@src/reword.rs`, each object rewritten with the parents
/// `commits_with_parents` lists, `.map(|(id, listed)|` and
/// `Ok((id, object.rewritten(&object.tree(), &listed, object.message())))`, which the grafts case
/// sees as no merge; and in `plan`, the arm `(None, None) => refusals.push(` made
/// `(None, None) => {}` with its message removed; each caught.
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

/// Run `reword` on `commit` with the message `bytes`, plan then `--apply`, and assert each is
/// refused, exit 1, naming the commit and `expected`, with nothing written.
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

/// The claim (C18): a message holding a NUL byte is refused, exit 1 in the plan run, naming the
/// commit, and `--apply` then writes nothing, by `git`'s `check_message`, before `hash-object`
/// runs. Mutation checked, in `check_message` of `path@git@src/rewrite.rs`:
/// `match message.iter().position(|b| *b == 0) {` made `match None::<usize> {`; caught.
#[test]
fn a_message_holding_a_nul_byte_is_refused() {
    let (repo, [one, ..]) = three_commits("reword-nul");
    refused_message(&repo, &one, b"one\0reworded\n", "NUL byte");
}

/// The claim (C19): a new message equal to the commit's own, an empty one, zero bytes or only
/// whitespace, and a target whose `encoding` header is not UTF-8 are each refused, exit 1 in the
/// plan run, naming the commit, and `--apply` then writes nothing; a target whose header says
/// UTF-8 in another case, or under the name `utf8`, is reworded. Mutations checked, in `plan` of
/// `path@history@src/reword.rs`: `} else if message.iter().all(u8::is_ascii_whitespace) {` made
/// `} else if false {`; `} else if message == object.message() {` made `} else if false {`; and
/// `object.header("encoding").filter(|e| {` made
/// `object.header("encoding").filter(|_| false).filter(|e| {`; and (R5 of the adversarial review of
/// `reword`) `const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];` made
/// `const UTF8_NAMES: [&str; 2] = ["utf-8", "utf-8"];`; each caught.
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

/// The claim, `design@history@reword-refuses-a-message-that-is-not-utf-8`: a new message whose
/// bytes are not valid UTF-8 is refused, exit 1 in the plan run, naming the commit and the byte,
/// and `--apply` then writes nothing; the same text in UTF-8 is written byte for byte, and so is a
/// noncharacter, which git's own check refuses and UTF-8 admits. Mutation checked, in `plan` of
/// `path@history@src/reword.rs`: `} else if let Err(error) = std::str::from_utf8(message) {` made
/// `} else if let (false, Err(error)) = (true, std::str::from_utf8(message)) {`; caught.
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

/// The claim (finding F5 of the decision-record re-review of the repairs after the harvest of
/// slice 1, finding 2 of pass A of the adversarial check before it): a commit after the one
/// reworded whose new object git's own object check refuses, its author line naming no email, is
/// refused by the plan run, exit 1, naming that commit and git's reason, where `--apply` would
/// write it, and `--apply` then refuses it the same way, nothing written. Mutation checked, in
/// `reword` of `path@history@src/reword.rs`, `if plan.refusals.is_empty() {` made `if false {`,
/// which skips the check, so the plan exits 0; caught.
#[test]
fn a_new_commit_git_refuses_to_write_is_refused_by_the_plan() {
    let (repo, [_, _, three]) = three_commits("reword-object-check");
    let tree = repo.id("HEAD^{tree}");
    let file = repo.dir.join(".git").join("klarch-raw-object");
    std::fs::write(
        &file,
        format!(
            "tree {tree}\nparent {three}\nauthor no-email 1000000000 +0000\n\
             committer f <f@x> 1000000000 +0000\n\nmalformed\n"
        ),
    )
    .expect("the object's bytes");
    let bad = repo
        .git(&[
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--literally",
            file.to_str().expect("UTF-8"),
        ])
        .trim()
        .to_string();
    repo.git(&["update-ref", "refs/heads/main", &bad]);
    let message = repo.message_file("three.msg", b"three, reworded\n");
    let before = repo.state();
    for apply in [false, true] {
        let mut args = vec![
            "history",
            "reword",
            &three,
            "--message-file",
            &message,
            "--base",
            "base",
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = repo.run(&args);
        assert_eq!(code, 1, "--apply {apply}: {out}{err}");
        assert!(
            out.contains(&format!(
                "refused: commit {bad}: git refuses to write its new commit object"
            )),
            "{out}"
        );
        assert!(out.contains("missingEmail"), "{out}");
        assert_eq!(repo.state(), before, "--apply {apply}: written");
    }
}

/// The backup refs of the fixture of `backups`, by their full names, a stamp of 2000 old and one
/// of 2999 young whatever the clock says.
const OLD_HELD: &str = "refs/klarch-history/reword/main/20000101T000000Z";
const OLD_UNHELD: &str = "refs/klarch-history/reword/gone/20000101T000000Z";
const OLD_UNHELD_TWIN: &str = "refs/klarch-history/reword/gone/20000101T000000Z-2";
const YOUNG_HELD: &str = "refs/klarch-history/reword/main/29991231T000000Z";

/// A repository holding four backup refs: one old whose commits `main` holds, two old of the same
/// commit, on a branch since deleted, which no other ref holds, and one young whose commits `main`
/// holds; the unheld commit's id.
fn with_backups(tag: &str) -> (Repo, String) {
    let (repo, [one, ..]) = three_commits(tag);
    repo.git(&["checkout", "-q", "-b", "gone"]);
    let gone = repo.commit("gone");
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["branch", "-D", "gone"]);
    for (name, id) in [
        (OLD_HELD, &one),
        (OLD_UNHELD, &gone),
        (OLD_UNHELD_TWIN, &gone),
        (YOUNG_HELD, &one),
    ] {
        repo.git(&["update-ref", name, id, ""]);
    }
    (repo, gone)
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

/// The claim: the undo command `reword --apply` prints, run by `sh` as printed, moves a branch whose name
/// holds `;` and `$(` back to its old head and runs nothing else. Mutation checked, in `undo` of
/// `path@history@src/backup.rs`, `quoted(branch),` made `branch.to_string(),`, the line of the
/// port before the repair; caught.
#[cfg(unix)]
#[test]
fn the_printed_undo_runs_as_one_command_whatever_the_branch_s_name() {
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
    let undo = line(&out, "undo:   ");
    let ran = Command::new("sh")
        .args(["-c", undo])
        .current_dir(&repo.dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .output()
        .expect("sh runs");
    assert!(
        ran.status.success(),
        "{undo}: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(repo.id(&format!("refs/heads/{branch}")), old, "{undo}");
    assert!(!repo.dir.join("pwned").exists(), "{undo}");
}

/// The claim (C13): `backups` without `--apply` lists every backup ref, marking each that holds a
/// commit no other ref holds, prints what `--older-than` and `--drop` select, and moves no ref; with
/// `--apply`, `--older-than <n>d` drops exactly the old ones another ref holds, two backup refs of
/// the same commits that no other ref holds both kept, and `--drop` drops the ref it names
/// whatever its age; `--drop` naming one that holds a commit no other ref holds is refused, exit 1,
/// nothing dropped, naming the ref and the commit; a name that is no backup ref is refused, exit
/// 2, nothing dropped. Mutations checked, in `select` of `path@history@src/backups.rs`:
/// `} else if old {\n            selection.kept.push(i);` made
/// `} else if old {\n            selection.drop.push(i);`, a drop by age with no check of the
/// other refs; `selection.refused.push(i);` made `selection.drop.push(i);`, a `--drop` with no
/// check; and in `backups`, `commits_only_reached_by(top, &id, PREFIX)` made
/// `commits_only_reached_by(top, &id, "refs/klarch-none/")`, the backup refs counted among the
/// holders; and (B4 of the adversarial review of `backups`) `if !selection.refused.is_empty() {`
/// made `if args.apply && !selection.refused.is_empty() {`, which lets a plan run naming such a
/// ref answer 0; each caught.
#[test]
fn backups_drop_only_what_another_ref_holds() {
    let (repo, gone) = with_backups("backups");
    let all = backup_refs(&repo);
    assert_eq!(all.len(), 4);

    let before = repo.state();
    let (out, err, code) = repo.run(&[
        "history",
        "backups",
        "--older-than",
        "30d",
        "--drop",
        YOUNG_HELD,
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains(&format!("  {OLD_UNHELD} {gone} ")), "{out}");
    assert!(
        out.contains("holds 1 commit(s) no other ref holds"),
        "{out}"
    );
    assert!(out.contains(&format!("would drop: {OLD_HELD}\n")), "{out}");
    assert!(
        out.contains(&format!("would drop: {YOUNG_HELD}\n")),
        "{out}"
    );
    assert!(out.contains(&format!("kept: {OLD_UNHELD},")), "{out}");
    assert!(out.contains(&format!("kept: {OLD_UNHELD_TWIN},")), "{out}");
    assert_eq!(repo.state(), before, "the listing moved a ref");

    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "30d", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        backup_refs(&repo),
        [OLD_UNHELD, OLD_UNHELD_TWIN, YOUNG_HELD]
    );

    let before = repo.state();
    for apply in [false, true] {
        let mut args = vec![
            "history", "backups", "--drop", YOUNG_HELD, "--drop", OLD_UNHELD,
        ];
        if apply {
            args.push("--apply");
        }
        let (out, err, code) = repo.run(&args);
        assert_eq!(code, 1, "--apply {apply}: {out}{err}");
        assert!(
            out.contains(&format!("refused: {OLD_UNHELD} holds")),
            "{out}"
        );
        assert!(out.contains(&gone), "{out}");
        assert!(!out.contains("would drop"), "{out}");
        assert_eq!(repo.state(), before, "dropped");
    }

    let (out, err, code) = repo.run(&[
        "history",
        "backups",
        "--drop",
        "refs/heads/main",
        "--drop",
        YOUNG_HELD,
        "--apply",
    ]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("`refs/heads/main` is no backup ref"), "{err}");
    assert_eq!(repo.state(), before, "dropped");

    let (out, err, code) = repo.run(&["history", "backups", "--drop", YOUNG_HELD, "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(backup_refs(&repo), [OLD_UNHELD, OLD_UNHELD_TWIN]);
}

/// The claim (C13, its last part): no other command drops a backup ref: a second `reword --apply`
/// keeps the first's backup ref beside its own. Regression guard: `delete_ref` is called by
/// `path@history@src/backups.rs` alone.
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
    assert_eq!(backup_refs(&repo).len(), 2);
}

/// The claim (B1 and B2 of the adversarial review of `backups`): a symbolic ref under
/// `refs/klarch-history/`, and a ref there naming a blob or an annotated tag, are no backup ref:
/// listed apart, never selected by `--older-than`, so the branch a symbolic ref points to and the
/// object of the others stay, and refused by `--drop`, exit 2, nothing dropped. Mutations checked,
/// in `backups` of `path@history@src/backups.rs`: `refs.into_iter().partition(|r|
/// not_a_backup(r).is_some());` made `refs.into_iter().partition(|_| false);`, which drops the
/// symbolic ref, the blob's ref and the tag's ref by age; and, in the refusal of a `--drop` that
/// names one, `.find(|r| r.name == *name)` made `.find(|_| false)`, which refuses it with no word
/// of why; each caught.
#[test]
fn backups_never_select_a_symbolic_ref_or_a_ref_naming_no_commit() {
    let (repo, [one, ..]) = three_commits("backups-not-backups");
    repo.git(&["checkout", "-q", "-b", "side"]);
    let side = repo.commit("side");
    repo.git(&["checkout", "-q", "main"]);
    let link = "refs/klarch-history/reword/side/20000101T000000Z";
    repo.git(&["symbolic-ref", link, "refs/heads/side"]);
    let blob = repo.raw("blob", b"precious\n");
    let blob_ref = "refs/klarch-history/hand/blob";
    repo.git(&["update-ref", blob_ref, &blob, ""]);
    repo.git(&["tag", "-a", "-m", "a note", "noted", &one]);
    let tag = repo.id("refs/tags/noted");
    let tag_ref = "refs/klarch-history/hand/tag";
    repo.git(&["update-ref", tag_ref, &tag, ""]);
    repo.git(&["tag", "-d", "noted"]);
    repo.git(&["update-ref", OLD_HELD, &one, ""]);

    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "30d"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("backups: 1\n"), "{out}");
    assert!(
        out.contains(&format!(
            "no backup ref: {link}, a symbolic ref to refs/heads/side; never selected"
        )),
        "{out}"
    );
    assert!(
        out.contains(&format!("no backup ref: {blob_ref}, names the blob {blob}")),
        "{out}"
    );
    assert!(
        out.contains(&format!("no backup ref: {tag_ref}, names the tag {tag}")),
        "{out}"
    );
    assert!(!out.contains(&format!("would drop: {link}")), "{out}");

    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "30d", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        repo.id("refs/heads/side"),
        side,
        "the branch the link points to"
    );
    assert_eq!(backup_refs(&repo), [blob_ref, tag_ref, link]);

    let before = repo.state();
    for (name, why) in [
        (link, "a symbolic ref to refs/heads/side"),
        (blob_ref, "names the blob"),
        (tag_ref, "names the tag"),
    ] {
        let (out, err, code) = repo.run(&["history", "backups", "--drop", name, "--apply"]);
        assert_eq!(code, 2, "{name}: {out}{err}");
        assert!(
            err.contains(&format!("`{name}` is no backup ref: it is {why}")),
            "{err}"
        );
        assert_eq!(repo.state(), before, "{name}: dropped");
    }
}

/// The claim (finding 1 of the adversarial review of the repairs of step 5): a symbolic ref
/// outside `refs/klarch-history/` whose target is a backup ref, and a HEAD that is a symbolic ref
/// to one, hold nothing: the backup ref is listed as holding a commit no other ref holds, kept by
/// `--older-than`, and refused by `--drop`, exit 1, nothing dropped, so its commit stays reached.
/// Mutation checked, in `holders` of `path@git@src/history.rs`,
/// `outside(&r.name) && r.symref.as_deref().is_none_or(outside)` made `outside(&r.name)` with the
/// guard `if branch.as_deref().is_none_or(outside)` removed, the holders of the repairs of step 5;
/// caught.
#[test]
fn a_symbolic_ref_or_a_head_into_the_backup_refs_holds_nothing() {
    let (repo, _) = three_commits("backups-symbolic-holder");
    repo.git(&["checkout", "-q", "-b", "gone"]);
    let lost = repo.commit("lost");
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["branch", "-D", "gone"]);
    repo.git(&["update-ref", OLD_UNHELD, &lost, ""]);

    repo.git(&["symbolic-ref", "refs/heads/keep", OLD_UNHELD]);
    let (out, err, code) = repo.run(&["history", "backups", "--older-than", "1d", "--apply"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains(&format!("  {OLD_UNHELD} {lost} ")), "{out}");
    assert!(
        out.contains("holds 1 commit(s) no other ref holds"),
        "{out}"
    );
    assert!(out.contains(&format!("kept: {OLD_UNHELD},")), "{out}");
    assert_eq!(backup_refs(&repo), [OLD_UNHELD]);
    repo.git(&["symbolic-ref", "-d", "refs/heads/keep"]);

    repo.git(&["symbolic-ref", "HEAD", OLD_UNHELD]);
    let before = repo.state();
    let (out, err, code) = repo.run(&["history", "backups", "--drop", OLD_UNHELD, "--apply"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!(
            "refused: {OLD_UNHELD} holds commit(s) no other ref holds"
        )),
        "{out}"
    );
    assert!(out.contains(&lost), "{out}");
    assert_eq!(repo.state(), before, "dropped");
}

/// The claim (finding F4 of the decision-record re-review of the repairs after the harvest of
/// slice 1, finding 1 of pass A of the adversarial check before it): the HEAD of a worktree git
/// marks prunable, its directory removed, holds nothing, so `backups --drop --apply` refuses to
/// drop the backup ref that alone holds the old head of a reword, exit 1, nothing dropped, and
/// the old head stays reached by a ref after `git worktree prune`. Mutation checked, in
/// `parse_worktree_heads` of `path@git@src/history.rs`, `if prunable {` made `if false {`, which
/// counts that HEAD as a holder, so the drop runs and the prune leaves the old head reached by no
/// ref; caught.
#[test]
fn the_head_of_a_prunable_worktree_holds_nothing() {
    let (repo, [_, _, three]) = three_commits("backups-prunable-holder");
    let file = repo.message_file("three.msg", b"three, reworded\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &three,
        "--message-file",
        &file,
        "--base",
        "base",
        "--apply",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let backup = backup_refs(&repo).remove(0);
    let worktree = repo
        .dir
        .parent()
        .expect("the scratch")
        .join("gone-worktree");
    let path = worktree.to_str().expect("UTF-8");
    repo.git(&["worktree", "add", "-q", "--detach", path, &three]);
    std::fs::remove_dir_all(&worktree).expect("the worktree's directory removed");
    assert!(
        repo.git(&["worktree", "list", "--porcelain"])
            .contains("prunable"),
        "git marks the worktree prunable"
    );

    let before = repo.state();
    let (out, err, code) = repo.run(&["history", "backups", "--drop", &backup, "--apply"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!(
            "refused: {backup} holds commit(s) no other ref holds"
        )),
        "{out}"
    );
    assert!(out.contains(&three), "{out}");
    assert_eq!(repo.state(), before, "dropped");
    repo.git(&["worktree", "prune"]);
    assert!(
        repo.git(&["rev-list", "--all"]).contains(&three),
        "the old head is reached by no ref"
    );
}

/// The claim (the rows "the first drop failed" and "a drop failed after another ref was dropped"
/// of the milestone's table "Outcome to exit code", B5 and B6 of the adversarial review of
/// `backups`): where git refuses the first drop, the run exits 2, nothing dropped; where it refuses
/// a later one, the run exits 1, naming the ref, the earlier drop made. git's refusal is a
/// `reference-transaction` hook that aborts the delete of one ref. Mutations checked, in `backups`
/// of `path@history@src/backups.rs`: `Err(e) if dropped == 0 => {` made `Err(e) if false => {`;
/// and the `return Ok(ExitCode::from(1));` after `not dropped` made
/// `return Ok(ExitCode::SUCCESS);`; each caught.
#[cfg(unix)]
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
        "history", "backups", "--drop", OLD_HELD, "--drop", YOUNG_HELD, "--apply",
    ];

    let (repo, _) = with_backups("backups-first-drop-fails");
    repo.hook("reference-transaction", &refuse(OLD_HELD));
    let before = repo.state();
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains(&format!("cannot drop {OLD_HELD}")), "{err}");
    assert!(err.contains("nothing dropped"), "{err}");
    assert_eq!(repo.state(), before, "dropped");

    let (repo, _) = with_backups("backups-later-drop-fails");
    repo.hook("reference-transaction", &refuse(YOUNG_HELD));
    let (out, err, code) = repo.run(&args);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("dropped: {OLD_HELD}\n")), "{out}");
    assert!(
        out.contains(&format!("not dropped: {YOUNG_HELD}:")),
        "{out}"
    );
    assert_eq!(
        backup_refs(&repo),
        [OLD_UNHELD, OLD_UNHELD_TWIN, YOUNG_HELD]
    );
}

/// The claim (C15, R1 of the adversarial review of `reword`): a HEAD that is a symbolic ref to a
/// tag, or to a remote-tracking ref, is on no branch, and every rewrite refuses it as it refuses a
/// detached HEAD, exit 1 in the plan run, naming the ref, the plan's `range:` line naming it too,
/// and `--apply` then moves no ref.
/// Mutations checked: in `current_branch` of `path@git@src/refs.rs`,
/// `Ok(target.starts_with("refs/heads/").then_some(target))` made `Ok(Some(target))`, which moves
/// the tag; and in `plan` of `path@history@src/reword.rs`, the arm `(None, Some(target)) =>
/// refusals.push(format!(` made `(None, Some(_)) => {}` with its message removed, which plans the
/// run as if HEAD were on a branch; and (finding 2 of the adversarial review of the repairs of
/// step 5), in `reword` of the same file, `.or(head_ref.as_deref())` made `.or(None)`, which
/// prints the plan's `range:` line as on a detached HEAD; each caught.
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

/// The claim (the row "the compare-and-swap lost" of the milestone's table "Outcome to exit code",
/// R2 and R3 of the adversarial review of `reword`): where the branch moves between the creation
/// of the backup ref and the move, `reword --apply` exits 1, the branch as the other writer left
/// it, the backup ref left at the old head and named. The other writer is a
/// `reference-transaction` hook that moves `main` once a ref under `refs/klarch-history/` is
/// committed. Mutations checked: in `keep_and_move` of `path@history@src/backup.rs`, the arm
/// `Err(e) => Moved::NotMoved {` made to force the move, `Err(_) => { let _ =
/// git::git(top).args(["update-ref", branch, new.as_str()]).output(); Moved::Done { backup } }`;
/// and in `apply` of `path@history@src/reword.rs`, the `Ok(ExitCode::from(1))` of the arm
/// `Moved::NotMoved` made `Ok(ExitCode::SUCCESS)`; each caught.
#[cfg(unix)]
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

/// The claim (R4 of the adversarial review of `reword`): a commit named twice, under two
/// revisions, is refused, exit 2, nothing written. Mutation checked, in `reword` of
/// `path@history@src/reword.rs`: `if named.iter().any(|(n, _)| *n == id) {` made `if false {`;
/// caught.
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

/// The claim (G8 of slice 1's inventory of the triocfd tool, kept as R19): a range with no commit,
/// the base at HEAD, is refused, exit 1 in the plan run and with `--apply`, nothing written,
/// naming the empty range and the named commit outside it. Mutation checked, in `reword_refusals`
/// of `path@git@src/rewrite.rs`, `if commits.is_empty() {` made `if false {`; caught.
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

/// The claim (R7 of the adversarial review of `reword`): a commit whose stored parent is not the
/// commit before it in the range, as a grafts line makes the range read, is refused, exit 1 in the
/// plan run. Mutation checked, in `reword_refusals` of `path@git@src/rewrite.rs`, which the plan
/// calls: `if !matches!(&parents[..], [one] if one == previous) {` made
/// `if !matches!(&parents[..], [_]) {`; caught.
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

/// The claim (the row "a verification that fails before the move" of the milestone's table
/// "Outcome to exit code", R8 of the adversarial review of `reword`): where a new commit is not
/// what the plan wrote, `reword --apply` exits 1, no ref moved. The fault is a `git` first on
/// `PATH` that rewrites the committer of each commit object `hash-object` writes. Mutation checked,
/// in `apply` of `path@history@src/reword.rs`: the `return Ok(ExitCode::from(1));` after
/// `no ref moved` made `return Ok(ExitCode::SUCCESS);`; caught.
#[cfg(unix)]
#[test]
fn a_failed_verification_moves_no_ref_and_exits_1() {
    use std::os::unix::fs::PermissionsExt;
    let (repo, [one, ..]) = three_commits("reword-verification");
    let real = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .expect("sh runs");
    let real = String::from_utf8_lossy(&real.stdout).trim().to_string();
    assert!(!real.is_empty(), "git on PATH");
    let bin = repo.dir.parent().expect("the scratch").join("bin");
    std::fs::create_dir_all(&bin).expect("a directory");
    let wrapper = bin.join("git");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\n\
             for a in \"$@\"; do\n\
             if [ \"$a\" = hash-object ]; then\n\
             sed 's/^committer fixture/committer other/' | '{real}' \"$@\"; exit $?\n\
             fi\n\
             done\n\
             exec '{real}' \"$@\"\n"
        ),
    )
    .expect("the wrapper");
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&path));
    let path = std::env::join_paths(paths).expect("a PATH");

    let file = repo.message_file("one.msg", b"one, reworded\n");
    let refs = || repo.git(&["for-each-ref", "--format=%(objectname) %(refname)"]);
    let before = refs();
    let (out, err, code) = support::run_with_env(
        &repo.dir,
        &[
            "history",
            "reword",
            &one,
            "--message-file",
            &file,
            "--base",
            "base",
            "--apply",
        ],
        &[("PATH", std::path::Path::new(&path))],
    );
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("verification failed: "), "{out}");
    assert!(out.contains("`committer` header changed"), "{out}");
    assert!(out.contains("no ref moved"), "{out}");
    assert_eq!(refs(), before, "a ref moved");
}
