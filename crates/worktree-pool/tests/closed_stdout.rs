//! The claims: a command of this crate, which holds the fourth copy of the writer, ends with exit 2
//! and reports nothing on stderr when its stdout is closed, per `principle@exit-code-ladder`; and
//! a `take` whose stdout is closed ends the leases it made before it exits, since its caller never
//! receives the take id it would release by.
//!
//! The test runs `list`, then `take`, in a child process, this same executable, whose stdout is a
//! pipe whose reader is closed. It owns its `main`, declared with `harness = false`, since the test
//! harness would write its own lines to that stdout before the command did. Mutations checked, in
//! `path@worktree-pool@src/output.rs`: `std::process::exit(2)` made `std::process::exit(0)`;
//! caught. In `take` of `path@worktree-pool@src/take.rs`: the call
//! `abandon(&pool, &taken.take, &taken.commit, &leased, now);` made
//! `let _ = (&pool, &leased);`; caught.

use knowledge_architect_worktree_pool::{list, parse_agent, take, ListArgs, TakeArgs};
use std::process::{Command, ExitCode};

/// The variable that makes this executable the child, naming the repository it runs in.
const CHILD: &str = "KLARCH_WORKTREE_POOL_CLOSED_STDOUT_CHILD";
/// The variable that names the verb the child runs, `list` or `take`.
const VERB: &str = "KLARCH_WORKTREE_POOL_CLOSED_STDOUT_VERB";

fn main() -> ExitCode {
    if let Some(root) = std::env::var_os(CHILD) {
        let root = std::path::Path::new(&root);
        let run = if std::env::var_os(VERB).is_some_and(|v| v == "take") {
            let args = TakeArgs {
                agents: vec![parse_agent("a").expect("an agent")],
                at: None,
                json: false,
            };
            take(root, &args)
        } else {
            list(root, &ListArgs::default())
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

    std::fs::write(root.join(".gitignore"), "/target/\n").expect("a .gitignore");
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
    let slot = root.join(".git").join("klarch").join("worktrees").join("1");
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
    ExitCode::SUCCESS
}
