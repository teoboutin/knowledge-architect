//! The merge replay under a git older than 2.40. A test binary of its own, since the test sets
//! `PATH` for its whole process, and a test running beside it in the same process would run its
//! git.

/// The claim (C2 of slice 2): below git 2.40, `move-commits --apply` is refused as a run that could
/// not answer, exit 2, naming the version found and the floor, no ref moved: a `git` first on `PATH`
/// answers `git --version` with `git version 2.39.5` and runs the real git for every other call.
/// `git`'s `merge_tree` alone, which a second caller may run, refuses the same git with
/// `MergeTreeError::GitTooOld`. Mutations checked, in `path@git@src/rewrite.rs`: in `check_floor`,
/// `found < MERGE_TREE_FLOOR` made `found < (GitVersion { major: 2, minor: 39, patch: 0 })`, which
/// admits 2.39.5; in `merge_tree`, its line `check_floor(version(root).map_err(MergeTreeError::Git)?)?;`
/// removed; each caught.
#[cfg(unix)]
#[test]
fn below_git_2_40_the_merge_replay_is_refused_naming_the_floor() {
    use knowledge_architect_git as git;
    use knowledge_architect_history::{run, Command, Destination, MoveCommitsArgs};
    use std::os::unix::fs::PermissionsExt;

    let scratch =
        tempfile::TempDir::with_prefix("klarch-history-old-git-").expect("a scratch directory");
    let repo = scratch.path().join("repo");
    std::fs::create_dir_all(&repo).expect("a directory");
    let hooks = repo.join(".git").join("no-hooks");
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.name", "fixture"],
        vec!["config", "user.email", "fixture@example.invalid"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["config", "core.hooksPath", hooks.to_str().expect("UTF-8")],
    ] {
        git::git(&repo).args(args).output().expect("a repository");
    }
    for (file, message) in [("a.md", "base"), ("b.md", "one"), ("c.md", "two")] {
        std::fs::write(repo.join(file), "x\n").expect("a file");
        git::git(&repo)
            .args(["add", "-A"])
            .output()
            .expect("staged");
        git::git(&repo)
            .args(["commit", "-q", "-m", message])
            .output()
            .expect("a commit");
    }
    let refs = || {
        git::git(&repo)
            .args(["for-each-ref"])
            .output()
            .expect("the refs")
    };
    let before = refs();

    let path = std::env::var_os("PATH").unwrap_or_default();
    let real = std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .expect("git on PATH");
    let bin = scratch.path().join("bin");
    std::fs::create_dir_all(&bin).expect("a directory");
    let fake = bin.join("git");
    std::fs::write(
        &fake,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = --version ] && {{ echo 'git version 2.39.5'; exit 0; }}; done\nexec '{}' \"$@\"\n",
            real.display()
        ),
    )
    .expect("the old git");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&path));

    // The one test of this binary, so no other thread runs git while `PATH` is set.
    std::env::set_var("PATH", std::env::join_paths(paths).expect("a PATH"));
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: vec!["HEAD".to_string()],
        destination: Destination::After("HEAD~2".to_string()),
        base: Some("HEAD~2".to_string()),
        apply: true,
    });
    let refused = run(&repo, &command, None, None);
    let head =
        git::ObjectId::from_hex(&git::rev_parse(&repo, "HEAD").expect("HEAD")).expect("an id");
    let merged = git::merge_tree(&repo, &head, &head, &head);
    std::env::set_var("PATH", path);
    assert!(
        matches!(merged, Err(git::MergeTreeError::GitTooOld(_))),
        "{merged:?}"
    );

    let refused = refused.expect_err("refused, exit 2");
    assert!(refused.contains("git 2.39.5"), "{refused}");
    assert!(refused.contains("2.40.0"), "{refused}");
    assert_eq!(refs(), before);
}
