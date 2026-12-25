//! One test alone in its program, since it sets `GIT_INDEX_FILE` for the whole process.

use knowledge_architect_git::{
    add_branch_worktree, add_detached_worktree, clean_slot, commit_of, common_dir, git, git_path,
    hidden_files, hidden_index_entries, init_repository, lock_worktree, registered_worktrees,
    remove_slot, remove_worktree, reset_detached_slot, slot_admin, tracked_differs_from_head,
    unlock_worktree, untracked_entries, worktree_clean, worktree_lock_holder,
};

/// In a commit's hook, each of these would act on the index of that commit. Add a new operation on
/// worktrees by hand, since nothing finds one that is missing here. `update_worktree` has a test of
/// its own in `path@git@tests/update_worktree_refusal.rs`.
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

    std::env::set_var("GIT_INDEX_FILE", repo.join(".git").join("index"));

    for (what, result) in [
        ("common_dir", common_dir(repo).map(drop)),
        ("registered_worktrees", registered_worktrees(repo).map(drop)),
        (
            "add_detached_worktree",
            add_detached_worktree(repo, &other, &commit),
        ),
        (
            "add_branch_worktree",
            add_branch_worktree(repo, &other, "feat", &commit),
        ),
        (
            "tracked_differs_from_head",
            tracked_differs_from_head(&slot).map(drop),
        ),
        ("git_path", git_path(&slot, "locked").map(drop)),
        ("lock_worktree", lock_worktree(&slot, "holder").map(drop)),
        (
            "worktree_lock_holder",
            worktree_lock_holder(&slot).map(drop),
        ),
        ("unlock_worktree", unlock_worktree(&slot).map(drop)),
        ("remove_worktree", remove_worktree(repo, &slot)),
        ("worktree_clean", worktree_clean(&slot).map(drop)),
        (
            "hidden_index_entries",
            hidden_index_entries(&slot).map(drop),
        ),
        ("hidden_files", hidden_files(&slot).map(drop)),
        ("untracked_entries", untracked_entries(&slot).map(drop)),
        ("slot_admin", slot_admin(&slot).map(drop)),
        ("reset_detached_slot", reset_detached_slot(&slot, &commit)),
        ("clean_slot", clean_slot(&slot, "target")),
        ("remove_slot", remove_slot(repo, &slot)),
    ] {
        let e = result.expect_err(what).to_string();
        assert!(e.contains("GIT_INDEX_FILE"), "{what}: {e}");
        assert!(e.contains("Nothing was run"), "{what}: {e}");
    }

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
