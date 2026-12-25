//! Write to stdout without a panic when the reader has gone, as with `| head`.
//!
//! Print through `out!` and `outln!`. `println!` would panic there. The run ends with exit code 2
//! and no message, since nobody received the answer and the code must not claim one.
//! [`super::render`] prints with these, and so do the commands that set up a project. Several
//! crates have a copy of this file, listed in `design@knowledge-architect@output-nobody-reads`.

use std::io::{ErrorKind, Write};

/// Write to stdout. If that fails, end the process with exit code 2.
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
