//! The claim: a command of this crate, which holds the fourth copy of the writer, ends with exit 2
//! and reports nothing on stderr when its stdout is closed, per `principle@exit-code-ladder`.
//!
//! The test runs `list` in a child process, this same executable, whose stdout is a pipe whose
//! reader is closed. It owns its `main`, declared with `harness = false`, since the test harness
//! would write its own lines to that stdout before the command did. Mutation checked, in
//! `path@worktree-pool@src/output.rs`: `std::process::exit(2)` made `std::process::exit(0)`;
//! caught.

use knowledge_architect_worktree_pool::{list, ListArgs};
use std::process::{Command, ExitCode};

/// The variable that makes this executable the child, naming the repository it lists.
const CHILD: &str = "KLARCH_WORKTREE_POOL_CLOSED_STDOUT_CHILD";

fn main() -> ExitCode {
    if let Some(root) = std::env::var_os(CHILD) {
        return match list(std::path::Path::new(&root), &ListArgs::default()) {
            Ok(code) => code,
            Err(why) => {
                eprintln!("{why}");
                ExitCode::from(3)
            }
        };
    }
    let scratch = tempfile::TempDir::with_prefix("klarch-worktree-pool-closed-stdout-")
        .expect("a scratch directory");
    knowledge_architect_git::git(scratch.path())
        .args(["init", "-q"])
        .output()
        .expect("a repository");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(std::env::current_exe().expect("this executable"))
        .env(CHILD, scratch.path())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .stdout(writer)
        .output()
        .expect("the child runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
    println!("test a_closed_stdout_ends_a_command_with_exit_2 ... ok");
    ExitCode::SUCCESS
}
