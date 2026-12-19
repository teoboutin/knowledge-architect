//! A command that cannot run, run with its stderr on a pipe whose reader has closed, as a caller
//! that stops reading early leaves it. It needs no mock project, so it stays in this package, per
//! `design@testing@binary-tests-in-testing`.

use std::process::{Command, Stdio};

/// The claim: `klarch check` outside every project could not run, and exits 2 even where its
/// stderr is a pipe whose read end is closed, per `design@cli@exit-code-ladder`: the message is
/// written with its error ignored, where `eprintln!` panics on the broken pipe and the process
/// exits 101. Mutation checked: in `main` of `path@cli@src/main.rs`,
/// `let _ = writeln!(std::io::stderr(), "error: {e}");` made `eprintln!("error: {e}");`; caught,
/// the run exiting 101.
#[test]
fn a_command_that_cannot_run_exits_two_on_a_closed_stderr() {
    // Outside every git worktree and every project, as long as the temporary directory is.
    let scratch =
        tempfile::TempDir::with_prefix("klarch-closed-stderr-").expect("a scratch directory");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .arg("check")
        .current_dir(scratch.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(writer)
        .status()
        .expect("the binary runs");
    assert_eq!(status.code(), Some(2), "{status:?}");
}
