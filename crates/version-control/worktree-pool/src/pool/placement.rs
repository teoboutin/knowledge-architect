//! Coexistence with working files left by the previous layout.
use super::*;
use crate::feature::{feature_path, feature_worktree, FeatureArgs};
use crate::release::{release_leases, ReleaseArgs};
use crate::test_support::{holder, slot_numbers, Repo, NOW};
use crate::time::take_id_base;
use knowledge_architect_git::{add_branch_worktree, add_detached_worktree, git, lock_worktree};

fn feature(branch: &str) -> FeatureArgs {
    FeatureArgs {
        branch: branch.into(),
        at: None,
    }
}

fn old_slot(repo: &Repo, n: u32) -> PathBuf {
    let path = repo.pool_dir().join("worktrees").join(n.to_string());
    add_detached_worktree(&repo.root(), &path, &repo.head()).unwrap();
    path
}

/// An old live lease, dirty free slot and absent registered slot each keep
/// their number. Release preserves the old scratch. New names must also
/// be unavailable to a binary that reserves names by creating old directories.
/// The released legacy experiment is disposable on first reuse.
#[test]
fn leases_survive_the_move() {
    let repo = Repo::new("legacy");
    let old = old_slot(&repo, 1);
    let dirty = old_slot(&repo, 2).join("README.md");
    std::fs::write(&dirty, "in progress").unwrap();
    std::fs::remove_dir_all(old_slot(&repo, 3)).unwrap();
    let take = take_id_base(NOW);
    Pool::open(&repo.root())
        .unwrap()
        .write_state(
            2,
            &SlotState {
                take: take.clone(),
                kind: None,
                taken: NOW,
                released: Some(NOW),
            },
        )
        .unwrap();
    let scratch = repo.pool_dir().join("scratch").join(&take);
    std::fs::create_dir_all(&scratch).unwrap();
    let lease = Holder {
        take: take.clone(),
        agent: "reader".into(),
        time: NOW,
    };
    assert!(lock_worktree(&old, &lease.text()).unwrap());
    let mut warnings = Vec::new();
    let new = repo
        .take_warned(&["another", "new"], NOW, &mut warnings)
        .unwrap();
    assert_eq!(slot_numbers(&new), [2, 4]);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(std::fs::read_to_string(dirty).unwrap(), "# R\n");
    assert_eq!(holder(&old), Some(lease));
    assert_ne!(new.take, take);
    for path in [
        repo.pool_dir().join("worktrees/4"),
        repo.pool_dir().join("scratch").join(&new.take),
    ] {
        assert_eq!(
            std::fs::create_dir(path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
    }
    let pool = Pool::open(&new.slots[0].path).unwrap();
    assert_eq!(
        pool.scratch_of(&take).canonicalize().unwrap(),
        scratch.canonicalize().unwrap()
    );
    release_leases(
        &pool.root,
        &ReleaseArgs::Take {
            take,
            slots: vec![],
        },
        NOW + 1,
    )
    .unwrap();
    assert!(holder(&old).is_none());
    assert!(scratch.is_dir());
    assert!(holder(&new.slots[0].path).is_some());
}

/// An old registered feature remains the active path. Its spelling
/// also blocks an alias with the same encoded directory.
/// Mutation caught by returning the prospective path unconditionally.
#[test]
fn legacy_feature_keeps_its_identity() {
    let repo = Repo::new("legacy-feature");
    let old = repo.pool_dir().join("features/topic+x");
    add_branch_worktree(&repo.root(), &old, "topic/x", &repo.head()).unwrap();
    assert_eq!(
        feature_path(&old, "topic/x")
            .unwrap()
            .canonicalize()
            .unwrap(),
        old.canonicalize().unwrap()
    );
    assert!(feature_path(&old, "topic+x").is_err());
    assert!(feature_worktree(&old, &feature("topic+x")).is_err());
    assert!(!repo.working_dir().exists());
}

/// Both commands check the principal checkout before their first write,
/// even if the linked caller carries its own correct rule.
/// Mutation caught by skipping the anchored rule test.
#[test]
fn allocation_requires_the_principal_rule() {
    let repo = Repo::new("principal-rule");
    let outside = tempfile::TempDir::new().unwrap();
    let linked = outside.path().join("linked");
    add_branch_worktree(&repo.root(), &linked, "caller", &repo.head()).unwrap();
    std::fs::write(repo.root().join(".gitignore"), "/target/\n").unwrap();
    assert!(
        crate::take::take_slots(&linked, &repo.args(&["one"], None), NOW, 1, &mut vec![]).is_err()
    );
    assert!(feature_worktree(&linked, &feature("other")).is_err());
    assert!(!repo.pool_dir().exists());
    assert!(!repo.working_dir().exists());
}

/// A tracked file can be hidden from ignore queries. Refuse allocation
/// before Git can reset that file or a later prune can remove it.
/// Mutation caught by omitting the index check at allocation.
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

/// Two directories for one identity must block cleanup before either is removed.
/// Mutation caught by skipping the take inventory before pruning.
#[test]
fn ambiguous_scratch_blocks_prune() {
    let repo = Repo::new("duplicate-scratch");
    let take = repo.take(&["one"], NOW).unwrap();
    repo.release_all(&take);
    let old = repo.pool_dir().join("scratch").join(&take.take);
    std::fs::remove_file(&old).unwrap();
    std::fs::create_dir(&old).unwrap();
    assert!(crate::prune::prune_pool(&repo.root(), 0, NOW + 1).is_err());
    assert!(take.slots[0].path.is_dir());
    assert!(take.slots[0].scratch.is_dir());
    assert!(old.is_dir());
}

/// Registration alone cannot authorize resetting a manually created checkout.
/// Mutation caught by omitting the slot reservation check.
#[test]
fn an_unreserved_checkout_is_never_cleaned() {
    let repo = Repo::new("manual");
    let path = repo.working_dir().join("slots/1");
    add_detached_worktree(&repo.root(), &path, &repo.head()).unwrap();
    let note = path.join("untracked");
    std::fs::write(&note, "mine").unwrap();
    let taken = repo.take(&["one"], NOW).unwrap();
    assert_eq!(slot_numbers(&taken), [2]);
    repo.release_all(&taken);
    let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 1).unwrap();
    assert_eq!(pruned.slots, [2]);
    assert!(note.exists());
}

/// A record alone cannot authorize deletion under a different scratch root.
/// Mutation caught by omitting the scratch reservation check.
#[test]
fn unreserved_scratch_is_never_pruned() {
    let repo = Repo::new("unreserved");
    let taken = repo.take(&["one"], NOW).unwrap();
    repo.release_all(&taken);
    std::fs::remove_file(repo.pool_dir().join("scratch").join(taken.take)).unwrap();
    let pruned = crate::prune::prune_pool(&repo.root(), 0, NOW + 1).unwrap();
    assert!(taken.slots[0].scratch.is_dir());
    assert!(pruned.takes.is_empty());
}

/// Even if the ignore rule goes away, a file in the principal index blocks cleanup.
/// Mutation caught by skipping the index check before prune.
#[test]
fn tracked_scratch_is_never_pruned() {
    let repo = Repo::new("tracked-prune");
    let taken = repo.take(&["one"], NOW).unwrap();
    repo.release_all(&taken);
    std::fs::write(repo.root().join(".gitignore"), "/target/\n").unwrap();
    git(&repo.root())
        .args(["add", ".knowledge-architect/worktrees/scratch"])
        .output()
        .unwrap();
    let result = crate::prune::prune_pool(&repo.root(), 0, NOW + 1);
    assert!(taken.slots[0].scratch.is_dir());
    assert!(result.is_err());
}

/// A reservation outlives a checkout. Replacing the checkout must not give
/// the pool permission to clean files belonging to its replacement.
/// Mutation caught by ignoring the error from `verify_owner`.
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

/// Checkout alone can leave a hidden edit in place.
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

#[cfg(unix)]
fn checkout_hook(repo: &Repo, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let hooks = repo.root().join(".git/no-hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("post-checkout");
    std::fs::write(&hook, format!("#!/bin/sh\nset -e\n{body}\n")).unwrap();
    std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A checkout hook can change a new slot after Git writes the commit.
#[cfg(unix)]
#[test]
fn hidden_after_checkout_blocks_delivery() {
    let repo = Repo::new("hidden-hook");
    checkout_hook(
        &repo,
        "if test \"$1\" = \"$2\"; then git update-index --assume-unchanged README.md; echo keep >README.md; fi",
    );
    let mut warnings = Vec::new();
    assert!(repo.take_warned(&["reader"], NOW, &mut warnings).is_err());
    assert!(
        warnings.iter().any(|w| w.contains("hidden index")),
        "{warnings:?}"
    );
}

/// A successful hook can change tracked material without hiding it.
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
}

/// A failing hook can leave edits hidden from Git's removal check in
/// either kind of new checkout. Rollback must name and preserve both.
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

/// A clean checkout at another commit is not the promised review tree.
/// Run the hook on detach alone so checking only the initial add cannot pass.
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

/// An add hook's own commit must remain reachable through the checkout
/// even if the hook failed or the next checkout would undo its change.
/// Only add starts with an all-zero object id. Mutate away the check
/// before detach so a second hook cannot recreate a lost commit.
#[cfg(unix)]
#[test]
fn moved_head_survives_add() {
    for status in [0, 1] {
        let repo = Repo::new("add-commit");
        checkout_hook(&repo, &format!("case \"$1\" in *[!0]*) exit 0;; *) git commit --allow-empty -m keep; exit {status};; esac"));
        let mut warnings = Vec::new();
        let err = repo
            .take_warned(&["reader"], NOW, &mut warnings)
            .unwrap_err();
        assert!(format!("{err} {warnings:?}").contains("unexpected HEAD"));
        assert_ne!(
            knowledge_architect_git::commit_of(&repo.working_dir().join("slots/1"), "HEAD")
                .unwrap(),
            repo.head()
        );
    }
}

/// Matching object ids cannot distinguish a detached slot from a branch.
/// Mutation omits the symbolic target comparison after detach.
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

/// A feature checkout needs the actual requested branch even if another
/// branch points to the same commit. Mutation skips feature verification.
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
