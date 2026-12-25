//! A command that cannot run, whose caller no longer reads stderr. It needs no mock project, so it stays
//! in this package, per `design@testing@binary-tests-in-testing`.

use std::process::{Command, Stdio};

/// `eprintln!` would panic here, and the caller would get 101 in place of 2. See
/// `design@knowledge-architect@output-nobody-reads`.
#[test]
fn a_command_that_cannot_run_exits_two_on_a_closed_stderr() {
    // Outside every project, as long as the temporary directory is.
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
