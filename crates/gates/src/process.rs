//! Starts a command and captures what it says. The gates use it, and a project's other commands can
//! too. A command started in another way gets none of the protection described at [`Spec`].

use knowledge_architect_git::REPOSITORY_VARIABLES;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

/// What to start. The child inherits the environment, except `RUSTC_BOOTSTRAP` and the variables by
/// which Git names a repository or its index: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`,
/// `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES` and `GIT_INDEX_FILE`. A command that
/// needs one of them sets it in `envs`. The child's input is empty.
pub struct Spec<'a> {
    /// The program to run.
    pub program: &'a str,
    /// Its arguments.
    pub args: &'a [&'a str],
    /// Variables to set. Each replaces an inherited one of the same name.
    pub envs: &'a [(&'a str, &'a str)],
    /// The child's working directory. The gates pass the project root, so that `target/` is the
    /// same place for the child and for the logs.
    pub cwd: &'a Path,
}

/// A finished child.
pub struct Completed {
    /// Every byte of stdout and stderr, in the order the child wrote them.
    pub output: Vec<u8>,
    /// Whether the child exited with success.
    pub success: bool,
}

/// Runs the child to its end and captures both streams. With `live` its output also goes to this
/// process's stdout as it arrives.
///
/// The call returns once every process that holds the child's output has closed it. A server that
/// the child leaves running therefore holds the call until the server ends.
///
/// # Errors
///
/// When the child cannot be started, as for a missing program or working directory, and when
/// reading its output or waiting for it fails. A child that exits with a failure is no error. It
/// gives `Completed { success: false, .. }` with what it printed.
pub fn run_captured(spec: &Spec, live: bool) -> std::io::Result<Completed> {
    let (output, status) = capture(spec, live)?;
    Ok(Completed {
        output,
        success: status.success(),
    })
}

/// [`run_captured`], with the child's exit status.
pub(crate) fn capture(spec: &Spec, live: bool) -> std::io::Result<(Vec<u8>, ExitStatus)> {
    // Give both streams one pipe. Cargo names a test binary on stderr and libtest prints its
    // failures on stdout, so with two pipes a failure can appear under another binary's name. See
    // `design@gates@distill-over-full-logs`.
    let (mut reader, writer) = std::io::pipe()?;
    let mut command = Command::new(spec.program);
    command
        .args(spec.args)
        // With it a stable compiler accepts code that fails for everyone else. See
        // `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap`, which covers Git's variables below too.
        // Remove before setting `envs`, so that a command can set any of them for itself.
        .env_remove("RUSTC_BOOTSTRAP");
    // Git sets them for a hook and under `git rebase -x`, and a test that makes a repository would
    // then write into the caller's. The documentation of `Spec` and `path@xtask@tests/gates_bin.rs`
    // name each one, so change them if the list changes.
    for variable in REPOSITORY_VARIABLES {
        command.env_remove(variable);
    }
    command
        .env_remove("GIT_INDEX_FILE")
        .envs(spec.envs.iter().copied())
        .current_dir(spec.cwd)
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer);
    let mut child = command.spawn()?;
    // It still holds our write ends of the pipe, and the reader would wait for them for ever.
    drop(command);

    let mut output = Vec::new();
    let mut chunk = [0u8; 8192];
    let read = loop {
        match reader.read(&mut chunk) {
            Ok(0) => break Ok(()),
            Ok(n) => {
                if live {
                    // Go on if stdout is closed, since the log still needs the output.
                    let _ = std::io::stdout().write_all(&chunk[..n]);
                }
                output.extend_from_slice(&chunk[..n]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => break Err(error),
        }
    };
    // Before the wait, or a child that still writes after a failed read would block for ever.
    drop(reader);
    let status = child.wait()?;
    read?;
    Ok((output, status))
}

/// Writes to stdout and ignores an error. If the reader has gone, as with `cargo x gates | head`,
/// only the report is cut, and not the run, the logs or the exit code.
pub fn say(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

/// Writes a line to stderr and ignores an error, as [`say`] does.
pub fn complain(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// Prints the name of a step before it starts, so that a long silence has a name. Only on a
/// terminal, where the next line overwrites it. In a file every name would stay.
pub fn announce(name: &str) {
    use std::io::IsTerminal;
    if std::io::stdout().is_terminal() {
        say(&format!("{}\r", announcement(name)));
        let _ = std::io::stdout().flush();
    }
}

/// The line that `announce` writes. The step's result has to be at least as long to cover it.
pub(crate) fn announcement(name: &str) -> String {
    format!("{name:<10} ...")
}

/// The project root: the nearest directory from `start` upwards that holds a file named `marker`,
/// such as the checker's manifest.
pub fn project_root(start: &Path, marker: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(marker).is_file())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gates use `capture`, so their tests never reach this function. The child is this test
    /// program itself.
    #[test]
    fn a_child_that_fails_is_reported_as_failed() {
        let program = std::env::current_exe().expect("the test program");
        let run = |option| {
            let spec = Spec {
                program: program.to_str().expect("a UTF-8 path"),
                args: &[option],
                envs: &[],
                cwd: Path::new("."),
            };
            run_captured(&spec, false).expect("the test program starts")
        };
        let refused = run("--no-such-option");
        assert!(!refused.success);
        assert!(!refused.output.is_empty(), "its message is captured");
        assert!(run("--help").success);
    }

    #[test]
    fn a_missing_program_is_an_error_not_a_failed_gate() {
        let spec = Spec {
            program: "gates-no-such-program",
            args: &[],
            envs: &[],
            cwd: Path::new("."),
        };
        assert!(run_captured(&spec, false).is_err());
    }

    #[test]
    fn project_root_walks_up_to_the_marker() {
        let here = std::env::current_dir().expect("the test has a working directory");
        let root = project_root(&here, "Cargo.lock").expect("the crate sits inside a workspace");
        assert!(root.join("Cargo.lock").is_file());
        assert!(here.starts_with(&root));
        assert_eq!(project_root(Path::new("/"), "Cargo.lock"), None);
    }
}
