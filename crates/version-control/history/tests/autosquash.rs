//! `squash-scattered --fixups` beside git's own `git rebase -i --autosquash`, one history for each
//! rule. It shows what the installed git does, so run it when git changes. Keep a single test in
//! this file, since it sets variables for the whole process.

use knowledge_architect_git::{self as git, ObjectId};
use knowledge_architect_history::{run, Command, Selection, SquashScatteredArgs};
use std::path::Path;
use std::process::ExitCode;

/// A repository on `feature` that the settings of the machine cannot change. It is removed when
/// dropped.
fn repository(tag: &str) -> tempfile::TempDir {
    let scratch = tempfile::TempDir::with_prefix(format!("klarch-history-autosquash-{tag}-"))
        .expect("a scratch directory");
    let repo = scratch.path();
    let hooks = repo.join(".git").join("no-hooks");
    let hooks = hooks.to_str().expect("a UTF-8 path").to_string();
    for args in [
        vec!["init", "-q", "-b", "feature"],
        vec!["config", "user.name", "fixture"],
        vec!["config", "user.email", "fixture@example.invalid"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["config", "core.hooksPath", &hooks],
        vec!["config", "core.autocrlf", "false"],
    ] {
        git::git(repo).args(args).output().expect("a repository");
    }
    scratch
}

fn git_in(repo: &Path, args: &[&str]) -> String {
    let out = git::git(repo).args(args).output().expect("git runs");
    String::from_utf8_lossy(&out).trim().to_string()
}

/// Commit a new file with `message` unchanged, and return the id.
fn commit(repo: &Path, file: &str, message: &str) -> ObjectId {
    std::fs::write(repo.join(file), format!("{file}\n")).expect("a file");
    git::git(repo).args(["add", "-A"]).output().expect("staged");
    git::git(repo)
        .args(["commit", "-q", "--cleanup=verbatim", "-m", message])
        .output()
        .expect("a commit");
    ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD"])).expect("an id")
}

/// The tree and the stored message of each commit of `base..<tip>`, oldest first.
fn commits(repo: &Path, tip: &str) -> Vec<(String, String)> {
    let ids = git_in(repo, &["rev-list", "--reverse", &format!("base..{tip}")]);
    ids.lines()
        .map(|id| {
            let tree = git_in(repo, &["rev-parse", &format!("{id}^{{tree}}")]);
            let raw = git::git(repo)
                .args(["cat-file", "commit", id])
                .output()
                .expect("the commit");
            let raw = String::from_utf8(raw).expect("UTF-8");
            let message = raw.split_once("\n\n").expect("a message").1.to_string();
            (tree, message)
        })
        .collect()
}

/// What git or `--fixups` made of the range.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Commits(Vec<(String, String)>),
    Refused,
}

/// Commit one file for each message, then run git's autosquash on a copy of the branch and
/// `--fixups` on `feature`. Returns the range before, git's result and ours. In a message, `{0}`
/// stands for the first seven digits of the id of commit 0, and `[0]` for the first three.
fn row(tag: &str, messages: &[&str]) -> (Vec<(String, String)>, Outcome, Outcome) {
    let scratch = repository(tag);
    let repo = scratch.path();
    commit(repo, "base.txt", "base\n");
    git_in(repo, &["tag", "base"]);
    let mut ids: Vec<ObjectId> = Vec::new();
    for (i, message) in messages.iter().enumerate() {
        let mut message = message.to_string();
        for (j, id) in ids.iter().enumerate() {
            message = message.replace(&format!("{{{j}}}"), &id.as_str()[..7]);
            message = message.replace(&format!("[{j}]"), &id.as_str()[..3]);
        }
        ids.push(commit(repo, &format!("f{i}.txt"), &message));
    }
    let original = commits(repo, "feature");

    git_in(repo, &["checkout", "-q", "-B", "scripted", "feature"]);
    let ran = git::git(repo)
        .args(["rebase", "-q", "-i", "--autosquash", "base"])
        .output();
    let scripted = if ran.is_ok() {
        Outcome::Commits(commits(repo, "scripted"))
    } else {
        git::git(repo)
            .args(["rebase", "--abort"])
            .output()
            .expect("the rebase aborted");
        Outcome::Refused
    };
    git_in(repo, &["checkout", "-q", "feature"]);

    let command = Command::SquashScattered(SquashScatteredArgs {
        selection: Selection::Fixups,
        base: Some("base".to_string()),
        apply: true,
    });
    let code = run(repo, &command, None, None).expect("the run answers");
    let replayed = if code == ExitCode::SUCCESS {
        Outcome::Commits(commits(repo, "feature"))
    } else {
        assert_eq!(code, ExitCode::from(1), "{tag}: a refusal");
        Outcome::Refused
    };
    (original, scripted, replayed)
}

/// The commits of a row where git and `--fixups` must agree.
fn same(tag: &str, messages: &[&str]) -> Vec<(String, String)> {
    let (_, scripted, replayed) = row(tag, messages);
    assert_eq!(replayed, scripted, "{tag}: `--fixups` and git's autosquash");
    match scripted {
        Outcome::Commits(commits) => commits,
        Outcome::Refused => panic!("{tag}: git's autosquash stopped"),
    }
}

fn messages(commits: &[(String, String)]) -> Vec<&str> {
    commits.iter().map(|(_, m)| m.as_str()).collect()
}

/// Trees and messages come out as git leaves them, except in two cases. `--fixups` keeps the lines
/// of a `squash!` body that git's clean-up removes or trims. It also refuses a fixup without an
/// earlier target, which git leaves in the branch without a word.
#[test]
fn fixups_give_what_git_s_autosquash_gives_row_by_row() {
    // No other thread runs git meanwhile, since this is the only test of the file.
    std::env::set_var("GIT_EDITOR", "true");
    std::env::set_var("GIT_SEQUENCE_EDITOR", "true");

    // The target of a `fixup!` keeps its message.
    let c = same("fixup", &["T\n\nbody\n", "fixup! T\n"]);
    assert_eq!(messages(&c), ["T\n\nbody\n"]);

    // An `amend!` replaces the message, and its lines with `#` stay.
    let c = same("amend", &["T\n", "amend! T\n\nNew\n\n# kept\n"]);
    assert_eq!(messages(&c), ["New\n\n# kept\n"]);

    // The body of a `squash!` is added after a blank line.
    let c = same("squash", &["T\n", "squash! T\n\nmore\n"]);
    assert_eq!(messages(&c), ["T\n\nmore\n"]);

    // An empty body adds nothing, not even the blank line.
    let c = same(
        "squash-empty",
        &["T\n\nb\n", "squash! T\n", "squash! T\n\n\n", "fixup! T\n"],
    );
    assert_eq!(messages(&c), ["T\n\nb\n"]);

    // Git's clean-up removes a line with `#` and white space at the end of a line. We keep both.
    for (tag, body, git_message, ours_message) in [
        (
            "squash-hash",
            "more\n# kept\n",
            "T\n\nmore\n",
            "T\n\nmore\n# kept\n",
        ),
        ("squash-space", "more   \n", "T\n\nmore\n", "T\n\nmore   \n"),
    ] {
        let squash = format!("squash! T\n\n{body}");
        let (_, scripted, replayed) = row(tag, &["T\n", &squash]);
        let (Outcome::Commits(git_side), Outcome::Commits(ours)) = (&scripted, &replayed) else {
            panic!("{tag}: {scripted:?} {replayed:?}");
        };
        assert_eq!(messages(git_side), [git_message], "{tag}");
        assert_eq!(messages(ours), [ours_message], "{tag}");
        assert_eq!(git_side[0].0, ours[0].0, "{tag}: the trees");
    }

    // Of several prefixes the first counts.
    let c = same("nested", &["T\n", "fixup! amend! squash! T\n\nNew\n"]);
    assert_eq!(messages(&c), ["T\n"]);

    // A fixup can name its target by the beginning of an id.
    let c = same("id", &["T\n", "Other\n", "fixup! {0}\n"]);
    assert_eq!(messages(&c), ["T\n", "Other\n"]);

    // It can also name it by the beginning of a subject.
    let c = same("prefix", &["Add the parser\n", "fixup! Add the\n"]);
    assert_eq!(messages(&c), ["Add the parser\n"]);

    // The oldest match wins.
    let c = same("several", &["T\n", "T\n\nsecond\n", "fixup! T\n"]);
    assert_eq!(messages(&c), ["T\n", "T\n\nsecond\n"]);

    // Two commits go into one target, and a commit that is no target stays as it is.
    let c = same(
        "chain",
        &["T\n", "Other\n", "fixup! T\n", "squash! T\n\nb\n"],
    );
    assert_eq!(messages(&c), ["T\n\nb\n", "Other\n"]);

    // After a `squash!` an `amend!` adds to the message and does not replace it.
    let c = same(
        "amend-after-squash",
        &[
            "T\n\nbody\n",
            "squash! T\n\nS body\n",
            "amend! T\n\nA body\n",
        ],
    );
    assert_eq!(messages(&c), ["T\n\nbody\n\nS body\n\nA body\n"]);

    // Every blank line below the subject is skipped.
    let c = same("amend-blank-lines", &["T\n", "amend! T\n\n\nA body\n"]);
    assert_eq!(messages(&c), ["A body\n"]);

    // The subject is the whole first paragraph, so `X` names the second commit.
    let c = same(
        "paragraph",
        &["X\ncontinued\n\nb\n", "X\n\nc\n", "fixup! X\n"],
    );
    assert_eq!(messages(&c), ["X\ncontinued\n\nb\n", "X\n\nc\n"]);

    // A fixup of a fixup goes into the target of the first one.
    let c = same(
        "fixup-of-fixup",
        &["T\n", "Other\n", "fixup! T\n", "fixup! {2}\n"],
    );
    assert_eq!(messages(&c), ["T\n", "Other\n"]);

    // None of these has a target. It comes later, does not exist, has another subject paragraph, or
    // is named by three digits where git wants four.
    for (tag, messages) in [
        ("after", &["fixup! T\n", "T\n"][..]),
        ("none", &["T\n", "fixup! U\n"][..]),
        ("paragraph-fixup", &["X\n", "fixup! X\nmore\n"][..]),
        ("short-id", &["T\n", "fixup! [0]\n"][..]),
    ] {
        let (original, scripted, replayed) = row(tag, messages);
        assert_eq!(
            scripted,
            Outcome::Commits(original),
            "{tag}: git folds nothing"
        );
        assert_eq!(replayed, Outcome::Refused, "{tag}");
    }
}
