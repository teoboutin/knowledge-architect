//! What a rewrite says under a git older than 2.43. Keep a single test in this file, since it sets
//! `PATH` for the whole process.

/// The refusal names the version found and the one needed, and no ref moves. The older git is a
/// script that lies about its version and passes every other call on to the real one. Windows runs no
/// script as `git`, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn below_git_2_43_the_merge_replay_is_refused_naming_the_floor() {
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
            "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = --version ] && {{ echo 'git version 2.42.9'; exit 0; }}; done\nexec '{}' \"$@\"\n",
            real.display()
        ),
    )
    .expect("the old git");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&path));

    // No other thread runs git meanwhile, since this is the only test of the file.
    std::env::set_var("PATH", std::env::join_paths(paths).expect("a PATH"));
    let command = Command::MoveCommits(MoveCommitsArgs {
        commits: vec!["HEAD".to_string()],
        destination: Destination::After("HEAD~2".to_string()),
        base: Some("HEAD~2".to_string()),
        apply: true,
    });
    let refused = run(&repo, &command, None, None);
    std::env::set_var("PATH", path);
    let refused = refused.expect_err("refused, exit 2");
    assert!(refused.contains("git 2.42.9"), "{refused}");
    assert!(refused.contains("2.43.0"), "{refused}");
    assert_eq!(refs(), before);
}
