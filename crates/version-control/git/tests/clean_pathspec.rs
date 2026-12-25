//! One test alone in its program, since it sets `GIT_LITERAL_PATHSPECS` for the whole process. A
//! hook gets that variable from `git --literal-pathspecs commit`.

use knowledge_architect_git::{
    add_detached_worktree, clean_slot, commit_of, git, ignores, init_repository,
};

/// Under the variable, git takes the pathspec `:/` for the name of a file and cleans nothing. The
/// pool would then hand on a slot that it takes for clean.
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

    std::env::set_var("GIT_LITERAL_PATHSPECS", "1");
    let cleaned = clean_slot(&slot, "target");
    let ignored = ignores(repo, "a.md");
    std::env::remove_var("GIT_LITERAL_PATHSPECS");
    cleaned.expect("cleaned");
    assert!(!ignored.expect("an answer, where git refuses the path under the variable"));
    assert!(
        !slot.join("stray.txt").exists(),
        "the untracked file is deleted"
    );
    assert!(slot.join("a.md").is_file());
}
