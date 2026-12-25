//! Print to stdout with `outln!` alone. `println!` panics when the reader has closed the pipe.
//!
//! Several other crates have a copy of this code. See
//! `design@knowledge-architect@output-nobody-reads` for which, and why the process ends.

use std::io::{ErrorKind, Write};

/// Write to stdout, or end the process with exit code 2. A closed pipe gets no message, since the
/// reader closed it on purpose.
pub(crate) fn write(args: std::fmt::Arguments<'_>) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    if let Err(e) = lock.write_fmt(args) {
        if e.kind() != ErrorKind::BrokenPipe {
            let _ = writeln!(std::io::stderr(), "error: cannot write to stdout: {e}");
        }
        std::process::exit(2);
    }
}

macro_rules! outln {
    () => { $crate::output::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::output::write(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(crate) use outln;
