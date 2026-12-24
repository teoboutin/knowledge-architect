//! Spawning a child and capturing what it said. The gates use it, and a project's own commands
//! may too: a new command calls this and never edits it.

use knowledge_architect_git::REPOSITORY_VARIABLES;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

/// What to spawn. The child inherits the environment, except `RUSTC_BOOTSTRAP` and the variables by which
/// Git names a repository or its index: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`,
/// `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES` and `GIT_INDEX_FILE`. A command that needs
/// one of them sets it in `envs`.
pub struct Spec<'a> {
    /// The program to run.
    pub program: &'a str,
    /// Its arguments.
    pub args: &'a [&'a str],
    /// Variables set beside the inherited environment, each replacing an inherited one of its
    /// name.
    pub envs: &'a [(&'a str, &'a str)],
    /// The child's working directory. Gates pass the project root, so the child and the
    /// log paths agree on where `target/` is whatever directory the tool was invoked from.
    pub cwd: &'a Path,
}

/// A finished child.
pub struct Completed {
    /// Every byte of stdout and stderr, in the order the child wrote them.
    pub output: Vec<u8>,
    /// Whether the child exited with success.
    pub success: bool,
}

/// Runs the child to completion, capturing both streams. When `live` is set, every chunk
/// is also written to this process's stdout as it arrives.
///
/// The child's processes share one pipe for the two streams. The call returns once all of them have
/// closed it, so a server that the child leaves running holds the call until the server ends.
///
/// # Errors
///
/// When the child cannot be spawned, as for a program not found or a working directory that does
/// not exist; when waiting for it fails; or when reading its output fails. A child that
/// exits nonzero is no error: that is `Completed { success: false, .. }`, with whatever output the
/// child produced.
pub fn run_captured(spec: &Spec, live: bool) -> std::io::Result<Completed> {
    let (output, status) = capture(spec, live)?;
    Ok(Completed {
        output,
        success: status.success(),
    })
}

/// [`run_captured`], with how the child ended.
pub(crate) fn capture(spec: &Spec, live: bool) -> std::io::Result<(Vec<u8>, ExitStatus)> {
    // One pipe for both streams. Cargo names the test binary on stderr and libtest prints its
    // failures on stdout, so with two pipes a failure could appear under another binary's name. See
    // `design@gates@distill-over-full-logs`.
    let (mut reader, writer) = std::io::pipe()?;
    let mut command = Command::new(spec.program);
    command
        .args(spec.args)
        // A stable toolchain accepts unstable features under this variable, and CI does not have
        // it. See `design@gates@gates-scrub-rustc-bootstrap`. A spec that needs it sets it in `envs`.
        .env_remove("RUSTC_BOOTSTRAP");
    // Git sets them for a hook and below `git rebase -x`. A test that makes a repository would then write
    // into the caller's. Same design, and `envs` comes after them for the same reason.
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
    // It holds our own write ends. Until they are closed the reader below never sees the end.
    drop(command);

    let mut output = Vec::new();
    let mut chunk = [0u8; 8192];
    let read = loop {
        match reader.read(&mut chunk) {
            Ok(0) => break Ok(()),
            Ok(n) => {
                if live {
                    // A closed stdout must not stop the capture, which the log still needs.
                    let _ = std::io::stdout().write_all(&chunk[..n]);
                }
                output.extend_from_slice(&chunk[..n]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => break Err(error),
        }
    };
    // Closed before the wait, so that a child still writing after a failed read is not stuck.
    drop(reader);
    let status = child.wait()?;
    read?;
    Ok((output, status))
}

/// stdout is best-effort: when the reader closed the pipe (`cargo x gates | head`), what
/// is printed truncates, and never the run, the logs or the exit code.
pub fn say(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

/// stderr, same contract as `say`.
pub fn complain(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// A step name, printed before its child runs so a long silence is attributed. Terminal
/// only: in a capture the carriage return does not erase, and the captured report would
/// carry every announce beside its result line.
pub fn announce(name: &str) {
    use std::io::IsTerminal;
    if std::io::stdout().is_terminal() {
        say(&format!("{}\r", announcement(name)));
        let _ = std::io::stdout().flush();
    }
}

/// The line `announce` writes for a step, which the step's own line is printed over.
pub(crate) fn announcement(name: &str) -> String {
    format!("{name:<10} ...")
}

/// The project root: the nearest ancestor of `start` holding a file named `marker`, such as the
/// checker's manifest. `None` when no ancestor holds one.
pub fn project_root(start: &Path, marker: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(marker).is_file())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gates themselves use `capture`, so no run of the whole program reaches this function. The
    /// child is this test program, which refuses an option it does not have.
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
