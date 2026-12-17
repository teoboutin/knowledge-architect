//! The worktree operations under `GIT_INDEX_FILE`. A test binary of its own, since the test sets
//! the variable for its whole process, and a test running beside it in the same process would run
//! git against the index it names.

use knowledge_architect_git::{
    add_branch_worktree, add_detached_worktree, clean_untracked, commit_of, common_dir, detach_at,
    git, git_path, hidden_index_entries, init_repository, lock_worktree, prune_worktrees,
    remove_worktree, tracked_differs_from_head, unlock_worktree, unreached_commit_since,
    worktree_clean, worktree_lock_holder,
};

/// The claim: every worktree operation refuses while `GIT_INDEX_FILE` is set, naming the variable,
/// and runs nothing: no worktree is added, no file is cleaned, no lock is written. Mutation checked,
/// in `clean_untracked` of `path@git@src/worktree.rs`: its refusal
/// `refuse_index_file("cleaning a worktree")?;` removed, which cleans; caught.
#[test]
fn every_worktree_operation_refuses_while_git_index_file_is_set_and_runs_nothing() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-git-index-file-").expect("a scratch directory");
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
    let other = repo.join(".git").join("klarch").join("worktrees").join("2");

    // The one test of this binary, so no other thread runs git while the variable is set.
    std::env::set_var("GIT_INDEX_FILE", repo.join(".git").join("index"));

    let refused = |what: &str, e: std::io::Error| {
        let e = e.to_string();
        assert!(e.contains("GIT_INDEX_FILE"), "{what}: {e}");
        assert!(e.contains("Nothing was run"), "{what}: {e}");
    };
    refused("common_dir", common_dir(repo).expect_err("common_dir"));
    refused(
        "registered_worktrees",
        knowledge_architect_git::registered_worktrees(repo).expect_err("registry"),
    );
    refused(
        "add_detached_worktree",
        add_detached_worktree(repo, &other, &commit).expect_err("add"),
    );
    refused(
        "add_branch_worktree",
        add_branch_worktree(repo, &other, "feat", &commit).expect_err("add on a branch"),
    );
    refused("detach_at", detach_at(&slot, &commit).expect_err("detach"));
    refused(
        "tracked_differs_from_head",
        tracked_differs_from_head(&slot).expect_err("differs"),
    );
    refused(
        "unreached_commit_since",
        unreached_commit_since(&slot, Some(&commit)).expect_err("unreached"),
    );
    refused(
        "clean_untracked",
        clean_untracked(&slot).expect_err("clean"),
    );
    refused("git_path", git_path(&slot, "locked").expect_err("git_path"));
    refused(
        "lock_worktree",
        lock_worktree(&slot, "holder").expect_err("lock"),
    );
    refused(
        "worktree_lock_holder",
        worktree_lock_holder(&slot).expect_err("holder"),
    );
    refused(
        "unlock_worktree",
        unlock_worktree(&slot).expect_err("unlock"),
    );
    refused(
        "remove_worktree",
        remove_worktree(repo, &slot).expect_err("remove"),
    );
    refused("prune_worktrees", prune_worktrees(repo).expect_err("prune"));
    refused(
        "worktree_clean",
        worktree_clean(&slot).expect_err("worktree_clean"),
    );
    refused(
        "hidden_index_entries",
        hidden_index_entries(&slot).expect_err("hidden_index_entries"),
    );

    std::env::remove_var("GIT_INDEX_FILE");
    assert!(!other.exists(), "no worktree was added");
    assert!(slot.join("stray.txt").is_file(), "nothing was cleaned");
    assert!(slot.is_dir(), "the slot was not removed");
    assert_eq!(
        worktree_lock_holder(&slot).expect("the holder"),
        None,
        "no lock was written"
    );
}
