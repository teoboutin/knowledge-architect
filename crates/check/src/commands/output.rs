//! The writer of [`super::render`], which prints every outcome of the checker's commands, and of
//! `create`, whose commands still print as they work. `query`, `transcript`, `worktree-pool` and
//! `history` each hold a copy of it, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`.
//!
//! Every write to stdout goes through `out!` and `outln!`, so a reader that closes the pipe
//! early ends the run quietly instead of with a panic.
//!
//! The runtime's `SIGPIPE` stays ignored, per `design@knowledge-architect@sigpipe-stays-ignored`,
//! so a write to a closed pipe returns `ErrorKind::BrokenPipe`, and a message to stderr is written
//! with `writeln!`, its error ignored, per
//! `design@knowledge-architect@stderr-written-with-its-error-ignored`. The standard `print!`
//! macros turn that error into a panic whose message lands on stderr of whoever piped the output
//! into `head`. A closed stdout means the run could not deliver its output, which is the ladder's
//! exit 2 per `design@cli@exit-code-ladder`; it is never a verdict, so neither 0 nor 1 may be
//! reported for it. Nothing is printed to stderr for it either: the reader closed the pipe on
//! purpose.

use std::io::{ErrorKind, Write};

/// Writes formatted output to stdout, ending the process with exit 2 on a broken pipe.
pub fn write(args: std::fmt::Arguments<'_>) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    if let Err(e) = lock.write_fmt(args) {
        if e.kind() == ErrorKind::BrokenPipe {
            std::process::exit(2);
        }
        let _ = writeln!(std::io::stderr(), "error: cannot write to stdout: {e}");
        std::process::exit(2);
    }
}

macro_rules! out {
    ($($arg:tt)*) => { $crate::commands::output::write(format_args!($($arg)*)) };
}

macro_rules! outln {
    () => { $crate::commands::output::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::commands::output::write(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(crate) use {out, outln};
