//! `klarch history reword` and `klarch history backups`, run as a caller runs them, in git
//! repositories built by each test with git, in a directory of their own, never in this checkout,
//! per slice 1's spec of `milestone@plans@history-commands`.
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
/// and exits 0 where `--apply` would succeed and 1 where it would refuse. Mutations checked, in
/// `reword` of `path@history@src/reword.rs`: `let _ = git::reword(top, &old.iter().map(|(i, _)|
/// i.clone()).collect::<Vec<_>>(), &plan.messages);` put before `if !args.apply {`, which writes
/// the new commits in the plan run; and the refusal's `return Ok(ExitCode::from(1));` made
/// `return Ok(ExitCode::SUCCESS);`; each caught.
#[test]
fn a_plan_run_writes_nothing_and_says_whether_apply_would_succeed() {
    let (repo, [one, ..]) = three_commits("reword-plan");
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
/// `--no-optional-locks`, byte-identical. Mutations checked, in `apply` of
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
/// sees as no merge; and in `plan`, `if branch.is_none() {` made `if false {`; each caught.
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
/// UTF-8 in another case is reworded. Mutations checked, in `plan` of
/// `path@history@src/reword.rs`: `} else if message.iter().all(u8::is_ascii_whitespace) {` made
/// `} else if false {`; `} else if message == object.message() {` made `} else if false {`; and
/// `object.header("encoding").filter(|e| {` made
/// `object.header("encoding").filter(|_| false).filter(|e| {`; each caught.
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
    let utf8 = header("UTF-8");
    repo.git(&["update-ref", "refs/heads/main", &utf8]);
    let file = repo.message_file("utf8.msg", b"cafe\n");
    let (out, err, code) = repo.run(&[
        "history",
        "reword",
        &utf8,
        "--message-file",
        &file,
        "--base",
        "base",
    ]);
    assert_eq!(code, 0, "{out}{err}");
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
/// holders; each caught.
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
    let (out, err, code) = repo.run(&[
        "history", "backups", "--drop", YOUNG_HELD, "--drop", OLD_UNHELD, "--apply",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("refused: {OLD_UNHELD} holds")),
        "{out}"
    );
    assert!(out.contains(&gone), "{out}");
    assert_eq!(repo.state(), before, "dropped");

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
