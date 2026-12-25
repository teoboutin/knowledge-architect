//! Write to stdout without a panic when the reader has gone, as with `| head`.
//!
//! Print through `outln!`. `println!` would panic there. The run ends with exit code 2 and no
//! message, since nobody received the answer. If you repair something here, repair the copies in
//! other crates too. `design@knowledge-architect@output-nobody-reads` lists them.

use std::io::{ErrorKind, Write};

/// Write to stdout. If that fails, end the process with exit code 2.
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
