//! Checkouts, files and hooks that the pool did not expect, at the places it uses. The hooks change
//! something while Git checks the files out.
use crate::feature::{feature_worktree, FeatureArgs};
use crate::test_support::{slot_numbers, Repo, NOW};
use knowledge_architect_git::{add_branch_worktree, add_detached_worktree, git};

fn feature(branch: &str) -> FeatureArgs {
    FeatureArgs {
        branch: branch.into(),
        at: None,
    }
}

/// The principal checkout does not ignore the pool, and the worktree that the command runs in does.
/// Its own rule does not help, since the files go into the principal checkout.
#[test]
fn allocation_requires_the_principal_rule() {
    let repo = Repo::new("principal-rule");
    let outside = tempfile::TempDir::with_prefix("klarch-pool-").unwrap();
    let linked = outside.path().join("linked");
    add_branch_worktree(&repo.root(), &linked, "caller", &repo.head()).unwrap();
    std::fs::write(repo.root().join(".gitignore"), "/target/\n").unwrap();
    assert!(
        crate::take::take_slots(&linked, &repo.args(&["one"], None), NOW, &mut vec![]).is_err()
    );
    assert!(feature_worktree(&linked, &feature("other")).is_err());
    assert!(!repo.pool_dir().exists());
    assert!(!repo.working_dir().exists());
}

/// An ignore rule says nothing about a file that is already tracked, so the index is asked too.
/// Otherwise a reset or a prune could delete a file of the project.
#[test]
fn tracked_pool_files_refuse_allocation() {
    let repo = Repo::new("tracked");
    std::fs::create_dir_all(repo.working_dir()).unwrap();
    std::fs::write(repo.working_dir().join("data"), "tracked").unwrap();
    git(&repo.root())
        .args(["add", "-f", ".knowledge-architect/worktrees/data"])
        .output()
        .unwrap();
    assert!(repo.take(&["one"], NOW).is_err());
    assert!(!repo.pool_dir().exists());
}

/// Someone made this worktree with Git at the place of slot 1. Git lists it like a slot, and only
/// our mark tells them apart. Neither a take nor a prune may delete its files.
#[test]
fn a_checkout_made_by_hand_is_never_cleaned() {
    let repo = Repo::new("manual");
    let path = repo.working_dir().join("slots/1");
    add_detached_worktree(&repo.root(), &path, &repo.head()).unwrap();
    let note = path.join("untracked");
    std::fs::write(&note, "mine").unwrap();
    let taken = repo.take(&["one"], NOW).unwrap();
    assert_eq!(slot_numbers(&taken), [2]);
    repo.release_all(&taken);
    let pruned =
        crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 1)
            .unwrap();
    assert_eq!(pruned.slots, [2]);
    assert!(note.exists());
}

/// `prune` checks the index too, since someone can remove the ignore rule and stage a scratch
/// directory after the take.
#[test]
fn tracked_scratch_is_never_pruned() {
    let repo = Repo::new("tracked-prune");
    let taken = repo.take(&["one"], NOW).unwrap();
    repo.release_all(&taken);
    std::fs::write(repo.root().join(".gitignore"), "/target/\n").unwrap();
    // Git adds nothing of a repository without a commit.
    std::fs::remove_dir_all(taken.slots[0].scratch.join(".git")).unwrap();
    git(&repo.root())
        .args(["add", ".knowledge-architect/worktrees/scratch"])
        .output()
        .unwrap();
    let result =
        crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 1);
    assert!(taken.slots[0].scratch.is_dir());
    assert!(result.is_err());
}

/// Someone removed a slot and made a worktree of their own at its path. Our state file still
/// describes the old one. The mark went away with it, so the new worktree is not reset.
#[test]
fn replacing_a_slot_does_not_transfer_ownership() {
    let repo = Repo::new("replaced");
    let taken = repo.take(&["one"], NOW).unwrap();
    repo.release_all(&taken);
    let slot = &taken.slots[0].path;
    knowledge_architect_git::remove_worktree(&repo.root(), slot).unwrap();
    add_detached_worktree(&repo.root(), slot, &repo.head()).unwrap();
    let note = slot.join("mine");
    std::fs::write(&note, "keep").unwrap();
    let other = repo.take(&["two"], NOW + 1).unwrap();
    assert!(note.is_file());
    assert_eq!(slot_numbers(&other), [2]);
}

/// `git checkout --force` leaves an edit in a file marked `skip-worktree`, and the next holder
/// would read it as part of the commit. It restores a file marked `assume-unchanged` but leaves the
/// mark (2.53.0), which would hide an edit of the next holder.
#[test]
fn reset_clears_hidden_edits_and_index_flags() {
    let repo = Repo::new("hidden");
    let first = repo.take(&["a", "b"], NOW).unwrap();
    for (slot, flag) in first
        .slots
        .iter()
        .zip(["--assume-unchanged", "--skip-worktree"])
    {
        git(&slot.path)
            .args(["update-index", flag, "README.md"])
            .output()
            .unwrap();
        std::fs::write(slot.path.join("README.md"), "keep").unwrap();
    }
    repo.release_all(&first);
    let mut warnings = Vec::new();
    let next = repo
        .take_warned(&["reader"], NOW + 1, &mut warnings)
        .unwrap();
    assert_eq!(slot_numbers(&next), [1]);
    let second = repo.take(&["next"], NOW + 2).unwrap();
    assert_eq!(slot_numbers(&second), [2]);
    for slot in first.slots {
        assert_eq!(
            std::fs::read_to_string(slot.path.join("README.md")).unwrap(),
            "# R\n"
        );
        assert!(knowledge_architect_git::hidden_index_entries(&slot.path)
            .unwrap()
            .is_empty());
    }
}

/// Install `body` as the `post-checkout` hook. Git calls it when it makes a worktree and again when
/// a take resets the slot. Only in the second call are the old and the new HEAD, `$1` and `$2`, the
/// same. A test uses that to change a slot after its creation was checked.
#[cfg(unix)]
fn checkout_hook(repo: &Repo, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let hooks = repo.root().join(".git/no-hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("post-checkout");
    std::fs::write(&hook, format!("#!/bin/sh\nset -e\n{body}\n")).unwrap();
    std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// The hook hides its change from `git status`, once by an edit and once by a deletion. The agent
/// would review files that are not in the commit.
#[cfg(unix)]
#[test]
fn hidden_after_checkout_blocks_delivery() {
    for change in [
        "git update-index --assume-unchanged README.md; echo keep >README.md",
        "git update-index --skip-worktree README.md; rm README.md",
    ] {
        let repo = Repo::new("hidden-hook");
        checkout_hook(
            &repo,
            &format!("if test \"$1\" = \"$2\"; then {change}; fi"),
        );
        let mut warnings = Vec::new();
        assert!(repo.take_warned(&["reader"], NOW, &mut warnings).is_err());
        assert!(
            warnings.iter().any(|w| w.contains("hidden index")),
            "{warnings:?}"
        );
    }
}

/// The hook commits and then fails. Removing the new worktree would lose the commit, so it stays.
#[cfg(unix)]
#[test]
fn a_commit_of_a_failed_hook_blocks_rollback() {
    let repo = Repo::new("failed-commit");
    checkout_hook(&repo, "git commit --allow-empty -qm keep; exit 1");
    let why = repo.take(&["reader"], NOW).unwrap_err();
    assert!(why.contains("unexpected HEAD"), "{why}");
    let why = feature_worktree(&repo.root(), &feature("topic")).unwrap_err();
    assert!(why.contains("unexpected HEAD"), "{why}");
    for name in ["slots/1", "features/topic"] {
        assert!(repo.working_dir().join(name).join("README.md").is_file());
    }
}

/// The hook changes a file in plain sight and succeeds, so Git reports no failure.
#[cfg(unix)]
#[test]
fn dirty_after_checkout_blocks_delivery() {
    let repo = Repo::new("dirty-hook");
    checkout_hook(
        &repo,
        "if test \"$1\" = \"$2\"; then echo keep >README.md; fi",
    );
    let mut warnings = Vec::new();
    assert!(repo.take_warned(&["reader"], NOW, &mut warnings).is_err());
    assert!(
        warnings.iter().any(|w| w.contains("tracked files differ")),
        "{warnings:?}"
    );
    // The refused take leaves a slot behind, which has to have a state for `prune` to remove it.
    let pruned =
        crate::prune::prune_pool(&repo.root(), &crate::test_support::unused_for(0), NOW + 1)
            .unwrap();
    assert_eq!(pruned.slots, [1], "{:?}", pruned.skipped);
}

/// The hook hides an edit and fails. `git worktree remove` would delete the edit without a word, so
/// the worktree stays and the message names it.
#[cfg(unix)]
#[test]
fn hidden_after_failed_add_blocks_rollback() {
    let repo = Repo::new("hidden-failure");
    checkout_hook(
        &repo,
        "git update-index --assume-unchanged README.md\necho keep >README.md\nexit 1",
    );
    let why = repo.take(&["reader"], NOW).unwrap_err();
    assert!(why.contains("hidden index"), "{why}");
    let why = feature_worktree(&repo.root(), &feature("topic")).unwrap_err();
    assert!(why.contains("hidden index"), "{why}");
    for name in ["slots/1", "features/topic"] {
        assert_eq!(
            std::fs::read_to_string(repo.working_dir().join(name).join("README.md")).unwrap(),
            "keep\n"
        );
    }
}

/// The hook moves the slot to another commit. The files are clean, and are not the ones asked for.
#[cfg(unix)]
#[test]
fn moved_head_blocks_delivery() {
    let repo = Repo::new("moved-head");
    let other = repo.head();
    repo.commit_files(&[("README.md", "new\n")], "new tree");
    checkout_hook(
        &repo,
        &format!("if test \"$1\" = \"$2\"; then git reset --hard {other}; fi"),
    );
    let mut warnings = Vec::new();
    assert!(repo.take_warned(&["reader"], NOW, &mut warnings).is_err());
    assert!(
        warnings.iter().any(|w| w.contains("unexpected HEAD")),
        "{warnings:?}"
    );
}

/// The hook puts the slot on a branch at the same commit. An agent's commits would then move that
/// branch, so comparing the commit is not enough.
#[cfg(unix)]
#[test]
fn attached_slot_is_not_delivered() {
    let repo = Repo::new("attached-slot");
    checkout_hook(
        &repo,
        r#"if test "$1" = "$2"; then
        git branch unexpected HEAD
        git symbolic-ref HEAD refs/heads/unexpected
    fi"#,
    );
    let mut warnings = Vec::new();
    assert!(repo.take_warned(&["reader"], NOW, &mut warnings).is_err());
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("detached linked checkout")),
        "{warnings:?}"
    );
}

/// The same for a feature worktree. The session would commit to another branch than it asked for.
#[cfg(unix)]
#[test]
fn switched_feature_is_not_delivered() {
    let repo = Repo::new("switched-feature");
    checkout_hook(
        &repo,
        "git branch unexpected HEAD\ngit symbolic-ref HEAD refs/heads/unexpected",
    );
    let why = feature_worktree(&repo.root(), &feature("topic")).unwrap_err();
    assert!(why.contains("unexpected HEAD target"), "{why}");
    assert!(repo.working_dir().join("features/topic/.git").is_file());
}
