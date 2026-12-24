//! `klarch history reword` and `klarch history backups`, run as a caller runs them, in git
//! repositories built by each test with git, in a directory of their own, never in this checkout,
//! per `design@history@report-before-apply` and `design@history@old-head-kept`.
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
/// `} else if false {`; `} else if message == object.message() {` made `} else if false {`; and in
/// `path@history@src/encoding.rs`, `match object.header("encoding") {` made
/// `match None::<Vec<u8>> {`; and (R5 of the adversarial review of `reword`) `const UTF8_NAMES: [&str; 2] = ["utf-8", "utf8"];` made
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

/// The claim, `design@history@messages-in-another-encoding`: a new message whose
/// bytes are not valid UTF-8 is refused, exit 1 in the plan run, naming the commit and the byte,
/// and `--apply` then writes nothing; the same text in UTF-8 is written byte for byte, and so is a
/// noncharacter, which git's own check refuses and UTF-8 admits. Mutation checked, in
/// `file_refusal` of `path@history@src/encoding.rs`: `std::str::from_utf8(message).err().map(` made
/// `std::str::from_utf8(message).err().filter(|_| false).map(`; caught.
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

/// The backup refs of the fixture of `backups`, a stamp of 2000 old and one of 2999 young whatever
/// the clock says.
const OLD: &str = "refs/klarch-history/reword/gone/20000101T000000Z";
const YOUNG: &str = "refs/klarch-history/reword/gone/29991231T000000Z";

/// A repository holding two backup refs of a branch since deleted, whose commit nothing else holds,
/// as after a rebase merge.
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

/// The undo and the clean-up commands `reword --apply` prints, run by `sh` as printed, handle a branch
/// whose name holds `;` and `$(` and run nothing else. Mutation checked, in `undo` of
/// `path@history@src/backup.rs`, `quoted(branch),` made `branch.to_string(),`, the line of the
/// port before the repair; caught.
#[cfg(unix)]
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
    let kept = backup_refs(&repo);
    assert_eq!(kept.len(), 2);

    // The command the report gives to clean up drops this rewrite's backup alone.
    let drop = line(&out, "clean up, once you have checked the result: git ");
    repo.git(&drop.split(' ').collect::<Vec<_>>());
    let left = backup_refs(&repo);
    assert_eq!(left.len(), 1);
    assert!(drop.split(' ').all(|word| word != left[0]), "{drop}");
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
