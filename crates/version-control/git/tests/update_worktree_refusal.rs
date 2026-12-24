//! `update_worktree` under `GIT_INDEX_FILE`. A test binary of its own, since the test sets the
//! variable for its whole process, and a test running beside it in the same process would run git
//! against the index it names.

use knowledge_architect_git::{commit_of, git, init_repository, update_worktree, ObjectId};
use std::path::Path;

/// Commit every change of `repo`'s work tree, and give the new HEAD.
fn commit(repo: &Path, message: &str) -> ObjectId {
    git(repo).args(["add", "-A"]).output().expect("staged");
    git(repo)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            message,
        ])
        .output()
        .expect("a commit");
    ObjectId::from_hex(&commit_of(repo, "HEAD").expect("HEAD")).expect("an id")
}

/// The claim (C15, `git`'s half): `update_worktree` refuses while `GIT_INDEX_FILE` is set, naming
/// the variable, before it runs `read-tree`: the file the variable names, which does not exist,
/// stays absent, and the repository's own index and working tree stay at the old tip. Mutation
/// checked, in `update_worktree` of `path@git@src/worktree.rs`: its refusal removed, which runs
/// `read-tree` against the empty index the variable names, where git refuses with its own reason,
/// that `a.md` is untracked and would be overwritten, which names no variable; caught.
#[test]
fn update_worktree_refuses_while_git_index_file_is_set_and_writes_no_index() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-git-update-index-file-").expect("a scratch");
    let repo = scratch.path();
    init_repository(repo).expect("a repository");
    // Line endings pinned off, so the checkout of `reset --hard` writes the bytes committed: a
    // Windows runner of GitHub sets `core.autocrlf` true, and the file would read "old\r\n". The
    // test reads the machine's git configuration otherwise, per
    // `design@knowledge-architect@tests-apart-from-the-callers-git`.
    git(repo)
        .args(["config", "core.autocrlf", "false"])
        .output()
        .expect("autocrlf off");
    std::fs::write(repo.join("a.md"), "old\n").expect("a file");
    let old = commit(repo, "old");
    std::fs::write(repo.join("a.md"), "new\n").expect("a file");
    let new = commit(repo, "new");
    git(repo)
        .args(["reset", "-q", "--hard", old.as_str()])
        .output()
        .expect("back at the old tip");
    let index = std::fs::read(repo.join(".git").join("index")).expect("the index");
    let named = repo.join(".git").join("another-index");

    // The one test of this binary, so no other thread runs git while the variable is set.
    std::env::set_var("GIT_INDEX_FILE", &named);
    let refused = update_worktree(repo, &old, &new);
    std::env::remove_var("GIT_INDEX_FILE");

    let e = refused.expect_err("refused").to_string();
    assert!(e.contains("GIT_INDEX_FILE"), "{e}");
    assert!(
        !named.exists(),
        "no index was written where the variable points"
    );
    assert_eq!(
        std::fs::read(repo.join(".git").join("index")).expect("the index"),
        index,
        "the repository's own index is unchanged"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("a.md")).expect("a.md"),
        "old\n"
    );
}
