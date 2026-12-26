//! Nobody reads the output of a command. It ends with exit 2 and says nothing on stderr, per
//! `design@knowledge-architect@output-nobody-reads`. `take` ends its leases before that, and
//! `feature` removes its worktree and branch, since their caller never learns the id or the path.
//!
//! The test starts itself again as a child whose stdout is a closed pipe. It has a `main` of its
//! own, because the test harness would write to that stdout first.

use knowledge_architect_worktree_pool::{
    feature, list, parse_agent, render, take, FeatureArgs, TakeArgs,
};
use std::process::{Command, ExitCode};

/// Names the repository. If it is set, this program is the child.
const CHILD: &str = "KLARCH_WORKTREE_POOL_CLOSED_STDOUT_CHILD";
/// The command that the child runs, `list`, `take` or `feature`.
const VERB: &str = "KLARCH_WORKTREE_POOL_CLOSED_STDOUT_VERB";

fn main() -> ExitCode {
    if let Some(root) = std::env::var_os(CHILD) {
        let root = std::path::Path::new(&root);
        let verb = std::env::var(VERB).unwrap_or_default();
        let run = match verb.as_str() {
            "take" => {
                let args = TakeArgs {
                    agents: vec![parse_agent("a").expect("an agent")],
                    at: None,
                };
                render::take(root, take(root, &args), false)
            }
            "feature" => {
                let args = FeatureArgs {
                    branch: "feat".to_string(),
                    at: None,
                };
                feature(root, &args).map(|made| render::feature(root, &made))
            }
            _ => list(root).map(|listing| render::list(&listing, false)),
        };
        return match run {
            Ok(code) => code,
            Err(why) => {
                #[expect(
                    clippy::print_stderr,
                    reason = "the child of the test says why its command failed, for the test's \
                              report; no command's exit code is at stake here"
                )]
                {
                    eprintln!("{why}");
                }
                ExitCode::from(3)
            }
        };
    }
    let scratch = tempfile::TempDir::with_prefix("klarch-worktree-pool-closed-stdout-")
        .expect("a scratch directory");
    let root = scratch.path();
    let git = |args: &[&str]| {
        knowledge_architect_git::git(root)
            .args(args)
            .output()
            .expect("git runs");
    };
    git(&["init", "-q"]);
    let child = |verb: &str| {
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        Command::new(std::env::current_exe().expect("this executable"))
            .env(CHILD, root)
            .env(VERB, verb)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .stdout(writer)
            .output()
            .expect("the child runs")
    };

    let out = child("list");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
    println!("test a_closed_stdout_ends_a_command_with_exit_2 ... ok");

    std::fs::write(
        root.join(".gitignore"),
        "/target/\n/.knowledge-architect/worktrees/\n",
    )
    .expect("a .gitignore");
    git(&["add", "-A"]);
    git(&[
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "the first commit",
    ]);
    let out = child("take");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    let slot = root.join(".knowledge-architect/worktrees/slots/1");
    assert!(
        slot.join(".git").is_file(),
        "the take made its slot: {stderr}"
    );
    assert_eq!(
        knowledge_architect_git::worktree_lock_holder(&slot).expect("the lease"),
        None,
        "the take's lease is ended"
    );
    println!("test a_take_whose_stdout_is_closed_ends_its_leases ... ok");

    // The hook makes the slot's private directory read-only, so the lease cannot be ended. Root can
    // end it all the same, and Windows has no Unix mode bits, per
    // `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &std::path::Path, mode| {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("a mode");
        };
        let private = root.join(".git/worktrees/1");
        let hook = root.join(".git/hooks/post-checkout");
        std::fs::create_dir_all(root.join(".git/hooks")).expect("the hooks");
        let script = format!("#!/bin/sh\nchmod 555 '{}'\n", private.display());
        std::fs::write(&hook, script).expect("a hook");
        mode(&hook, 0o755);
        let out = child("take");
        mode(&private, 0o755);
        std::fs::remove_file(&hook).expect("the hook removed");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
        let lease = knowledge_architect_git::worktree_lock_holder(&slot).expect("the lease");
        assert_eq!(
            stderr.contains("cannot end the lease of slot 1") && stderr.contains("`release "),
            lease.is_some(),
            "stderr: {stderr}"
        );
        knowledge_architect_git::unlock_worktree(&slot).expect("the lease ended");
        println!("test a_lease_that_stays_when_stdout_is_closed_is_named ... ok");
    }

    let out = child("feature");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    let features = root.join(".knowledge-architect/worktrees/features");
    assert!(
        !features.join("feat").exists(),
        "the worktree is removed: {stderr}"
    );
    assert!(
        knowledge_architect_git::list_refs(root, "refs/heads/feat")
            .expect("the refs")
            .is_empty(),
        "the branch is removed: {stderr}"
    );
    println!("test a_feature_whose_stdout_is_closed_removes_its_worktree ... ok");
    ExitCode::SUCCESS
}
