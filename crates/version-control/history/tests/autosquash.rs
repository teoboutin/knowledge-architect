//! `squash-scattered --fixups` against git's own autosquash, `git rebase -i --autosquash` with the
//! editors set to `true`, over one history per row of the mapping table of `--fixups`: the
//! measurement of git's convention on the git of the machine that runs it. A test binary of its
//! own, since the test sets the editor variables for its whole process.

use knowledge_architect_git::{self as git, ObjectId};
use knowledge_architect_history::{run, Command, Selection, SquashScatteredArgs};
use std::path::Path;
use std::process::ExitCode;

/// A repository on `feature`, its identity, signing, hooks and line endings pinned, removed when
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

/// A commit of a file of its own, `message` kept byte for byte; its id.
fn commit(repo: &Path, file: &str, message: &str) -> ObjectId {
    std::fs::write(repo.join(file), format!("{file}\n")).expect("a file");
    git::git(repo).args(["add", "-A"]).output().expect("staged");
    git::git(repo)
        .args(["commit", "-q", "--cleanup=verbatim", "-m", message])
        .output()
        .expect("a commit");
    ObjectId::from_hex(&git_in(repo, &["rev-parse", "HEAD"])).expect("an id")
}

/// Each commit of `base..<tip>`, oldest first: its tree and its raw message.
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

/// What one side gave: the commits of its new range, or a refusal.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Commits(Vec<(String, String)>),
    Refused,
}

/// A history of one commit per message, each writing a file of its own, then git's autosquash
/// on a branch of its own, `scripted`, then `--fixups --apply` on `feature`. A message may name
/// the id of an earlier commit as `{<index>}`, replaced by its first seven digits, or as
/// `[<index>]`, replaced by its first three.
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

/// The rows where `--fixups` gives what git gives.
fn same(tag: &str, messages: &[&str]) -> Vec<(String, String)> {
    let (_, scripted, replayed) = row(tag, messages);
    assert_eq!(replayed, scripted, "{tag}: `--fixups` and git's autosquash");
    match scripted {
        Outcome::Commits(commits) => commits,
        Outcome::Refused => panic!("{tag}: git's autosquash stopped"),
    }
}

/// The messages of `commits`.
fn messages(commits: &[(String, String)]) -> Vec<&str> {
    commits.iter().map(|(_, m)| m.as_str()).collect()
}

/// The claim (C9 for the mapping table of `--fixups`): on the git that runs the test, git's
/// autosquash, run as `git rebase -i --autosquash` with both editors `true`, gives each row's
/// outcome, and `--fixups` gives the same trees and messages byte for byte, but in two kinds of
/// rows: a `squash!` body that git's cleanup changes, its lines opening with `#` or the white space
/// ending a line, which `--fixups` keeps, and a fixup with no target before it, which git leaves
/// unfolded and `--fixups` refuses. Run it with
/// `cargo test -p knowledge-architect-history --test autosquash` to take the measurement again.
/// Mutations checked, in `path@history@src/squash_scattered.rs`, each caught: in `fixups`,
/// `Kind::Amend if !squashed[target] =>` made `Kind::Amend if true =>`,
/// `let target = into[found].unwrap_or(found);` made `let target = found;`, and
/// `&& wanted.len() >= 4` made `&& wanted.len() >= 1`; in `body`, the test of a blank line made
/// `if true {`; in `subject`, the paragraph's lines joined made its first line alone; in the
/// closure `appended`, `if added.is_empty() {` made `if false {`.
#[test]
fn fixups_give_what_git_s_autosquash_gives_row_by_row() {
    // The one test of this binary, so no other thread runs git while the variables are set.
    std::env::set_var("GIT_EDITOR", "true");
    std::env::set_var("GIT_SEQUENCE_EDITOR", "true");

    // fixup!: the target keeps its message.
    let c = same("fixup", &["T\n\nbody\n", "fixup! T\n"]);
    assert_eq!(messages(&c), ["T\n\nbody\n"]);

    // amend!: the body after the first line and the blank line that follows it, `#` lines kept.
    let c = same("amend", &["T\n", "amend! T\n\nNew\n\n# kept\n"]);
    assert_eq!(messages(&c), ["New\n\n# kept\n"]);

    // squash!: the target's message, a blank line, then the body.
    let c = same("squash", &["T\n", "squash! T\n\nmore\n"]);
    assert_eq!(messages(&c), ["T\n\nmore\n"]);

    // squash! with an empty body, before a fixup: nothing appended.
    let c = same(
        "squash-empty",
        &["T\n\nb\n", "squash! T\n", "squash! T\n\n\n", "fixup! T\n"],
    );
    assert_eq!(messages(&c), ["T\n\nb\n"]);

    // squash! with a `#` line, or with white space ending a line: git's cleanup removes it,
    // `--fixups` keeps it.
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

    // Nested prefixes: as the outermost, into the target.
    let c = same("nested", &["T\n", "fixup! amend! squash! T\n\nNew\n"]);
    assert_eq!(messages(&c), ["T\n"]);

    // A commit id's prefix names its commit.
    let c = same("id", &["T\n", "Other\n", "fixup! {0}\n"]);
    assert_eq!(messages(&c), ["T\n", "Other\n"]);

    // A subject that is the beginning of another's: into the first commit it begins.
    let c = same("prefix", &["Add the parser\n", "fixup! Add the\n"]);
    assert_eq!(messages(&c), ["Add the parser\n"]);

    // Several matches: into the first in range order.
    let c = same("several", &["T\n", "T\n\nsecond\n", "fixup! T\n"]);
    assert_eq!(messages(&c), ["T\n", "T\n\nsecond\n"]);

    // A fixup then a squash of one target, and another subject left as it is.
    let c = same(
        "chain",
        &["T\n", "Other\n", "fixup! T\n", "squash! T\n\nb\n"],
    );
    assert_eq!(messages(&c), ["T\n\nb\n", "Other\n"]);

    // An `amend!` after a `squash!` of its target is appended, as the `squash!` is.
    let c = same(
        "amend-after-squash",
        &[
            "T\n\nbody\n",
            "squash! T\n\nS body\n",
            "amend! T\n\nA body\n",
        ],
    );
    assert_eq!(messages(&c), ["T\n\nbody\n\nS body\n\nA body\n"]);

    // Every blank line after an `amend!` subject is skipped.
    let c = same("amend-blank-lines", &["T\n", "amend! T\n\n\nA body\n"]);
    assert_eq!(messages(&c), ["A body\n"]);

    // The subject is the first paragraph, its lines joined by one space.
    let c = same(
        "paragraph",
        &["X\ncontinued\n\nb\n", "X\n\nc\n", "fixup! X\n"],
    );
    assert_eq!(messages(&c), ["X\ncontinued\n\nb\n", "X\n\nc\n"]);

    // A fixup naming a fixup by its id folds into that fixup's target.
    let c = same(
        "fixup-of-fixup",
        &["T\n", "Other\n", "fixup! T\n", "fixup! {2}\n"],
    );
    assert_eq!(messages(&c), ["T\n", "Other\n"]);

    // A target after the fixup, no target, a subject paragraph of two lines that names none, and
    // an id of three digits, below git's four: git leaves the range as it was; `--fixups` refuses.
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
