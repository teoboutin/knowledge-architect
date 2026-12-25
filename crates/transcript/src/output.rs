//! Write to stdout through `outln!`. If the reader has closed the pipe, the run ends with exit 2,
//! where `println!` would panic. See `design@knowledge-architect@output-nobody-reads`.
//!
//! `check`, `query`, `worktree-pool` and `history` have copies of this function. Look at them too
//! when you change it.

use std::io::{ErrorKind, Write};

/// Write to stdout. If that fails, end the process with exit 2, and say why unless the reader
/// closed the pipe.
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
