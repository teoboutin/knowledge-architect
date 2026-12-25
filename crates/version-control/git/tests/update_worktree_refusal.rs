//! One test alone in its program, since it sets `GIT_INDEX_FILE` for the whole process.

use knowledge_architect_git::{commit_of, git, init_repository, update_worktree, ObjectId};
use std::path::Path;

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

/// `read-tree` would write the index that the variable names, and leave the repository's own at the
/// old commit. The error has to name the variable. Without our refusal git fails here as well,
/// because `a.md` looks untracked to it, and nobody would guess the cause.
#[test]
fn update_worktree_refuses_while_git_index_file_is_set_and_writes_no_index() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-git-update-index-file-").expect("a scratch");
    let repo = scratch.path();
    init_repository(repo).expect("a repository");
    // GitHub's Windows machines set `core.autocrlf`, and the file read below would then hold
    // "old\r\n". On Windows nothing keeps such a setting out of our tests, per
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
