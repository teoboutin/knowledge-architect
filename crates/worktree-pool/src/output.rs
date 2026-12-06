//! Every write to stdout goes through this module, `outln!` or [`try_write`], so a reader that closes the pipe early ends the run
//! quietly instead of with a panic, per `principle@exit-code-ladder`.
//!
//! A copy of the writer of `check`, the fourth, per
//! `design@knowledge-architect@a-copy-of-the-writer-per-crate`: this crate depends on `git` alone
//! among the workspace's crates, so it cannot use `check`'s.
//!
//! Rust ignores `SIGPIPE` before `main`, so a write to a closed pipe returns
//! `ErrorKind::BrokenPipe`, and the standard `print!` macros turn that into a panic. A closed stdout
//! means the run could not deliver its output, which is the ladder's exit 2; it is never a verdict.
//! Nothing is printed to stderr for it: the reader closed the pipe on purpose. The `SIGPIPE` default
//! disposition is not restored instead, because that would also kill the process on a write to a
//! git child that exited early, where the `git` crate reads the error and reports git's own message.
//!
//! A message to stderr is written with `writeln!`, its error ignored: `eprintln!` panics, exit 101,
//! where stderr is a pipe whose reader has closed, and the run's exit code is the ladder's.

use std::io::{ErrorKind, Write};

/// Writes formatted output to stdout, ending the process with exit 2 on a broken pipe.
pub(crate) fn write(args: std::fmt::Arguments<'_>) {
    if let Err(e) = try_write(args) {
        exit_on(&e);
    }
}

/// Writes formatted output to stdout and flushes it, returning the failure, for a command that
/// must undo its writes before it ends, as `take` ends its leases: it then calls [`exit_on`].
/// Beyond the other copies of the writer, since only this crate's `take` writes state that its
/// caller cannot reach without the output.
pub(crate) fn try_write(args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_fmt(args)?;
    lock.flush()
}

/// End the process with exit 2 after a failed write to stdout, reporting it on stderr unless the
/// reader closed the pipe.
pub(crate) fn exit_on(e: &std::io::Error) -> ! {
    if e.kind() != ErrorKind::BrokenPipe {
        let _ = writeln!(std::io::stderr(), "error: cannot write to stdout: {e}");
    }
    std::process::exit(2);
}

macro_rules! outln {
    () => { $crate::output::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::output::write(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(crate) use outln;
