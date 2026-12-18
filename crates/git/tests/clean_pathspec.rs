//! The clean of a worktree under `GIT_LITERAL_PATHSPECS`. A test binary of its own, since the test
//! sets the variable for its whole process, and a test running beside it in the same process would
//! run git under it.

use knowledge_architect_git::{
    add_detached_worktree, clean_untracked, commit_of, git, init_repository,
};

/// The claim: `clean_untracked` deletes an untracked file no ignore rule covers while the caller's
/// environment sets `GIT_LITERAL_PATHSPECS`, under which git reads the pathspec `:/` as a file name
/// that matches nothing. Mutation checked, in `clean_untracked` of `path@git@src/worktree.rs`:
/// `clean = clean.env_remove(variable);` made `let _ = variable;`, which keeps the variable; caught.
#[test]
fn the_clean_deletes_an_untracked_file_under_literal_pathspecs() {
    let scratch = tempfile::TempDir::with_prefix("klarch-git-literal-pathspecs-")
        .expect("a scratch directory");
    let repo = scratch.path();
    init_repository(repo).expect("a repository");
    std::fs::write(repo.join("a.md"), "# A\n").expect("a file");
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
            "the first commit",
        ])
        .output()
        .expect("a commit");
    let commit = commit_of(repo, "HEAD").expect("HEAD");
    let slot = repo.join(".git").join("klarch").join("worktrees").join("1");
    add_detached_worktree(repo, &slot, &commit).expect("a slot");
    std::fs::write(slot.join("stray.txt"), "untracked\n").expect("an untracked file");

    // The one test of this binary, so no other thread runs git while the variable is set.
    std::env::set_var("GIT_LITERAL_PATHSPECS", "1");
    let cleaned = clean_untracked(&slot);
    std::env::remove_var("GIT_LITERAL_PATHSPECS");
    cleaned.expect("cleaned");
    assert!(
        !slot.join("stray.txt").exists(),
        "the untracked file is deleted"
    );
    assert!(slot.join("a.md").is_file());
    std::fs::write(slot.join("experiment"), "discard").unwrap();
    std::env::set_var("GIT_LITERAL_PATHSPECS", "1");
    let result = knowledge_architect_git::clean_slot(&slot, "");
    std::env::remove_var("GIT_LITERAL_PATHSPECS");
    result.unwrap();
    assert!(!slot.join("experiment").exists());
    assert!(slot.join("a.md").is_file());
}
