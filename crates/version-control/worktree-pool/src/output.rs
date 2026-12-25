//! Print to stdout with `outln!` or [`try_write`] alone. `println!` panics when the reader has
//! closed the pipe.
//!
//! `check`, `query`, `transcript` and `history` have copies of [`write()`]. Look at them too when
//! you change it. `design@knowledge-architect@output-nobody-reads` says why the process ends, and
//! why messages for stderr go through `writeln!` with the result ignored.

use std::io::{ErrorKind, Write};

/// Write to stdout, or end the process as [`exit_on`] does.
pub(crate) fn write(args: std::fmt::Arguments<'_>) {
    if let Err(e) = try_write(args) {
        exit_on(&e);
    }
}

/// Write to stdout and flush it, or return the failure. `take` and `feature` use it, since they
/// have to undo their work before they call [`exit_on`]. Their caller has not received the take id
/// or the path, and could not undo it.
pub(crate) fn try_write(args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_fmt(args)?;
    lock.flush()
}

/// End the process with exit 2 after a failed write to stdout. A closed pipe gets no message, since
/// the reader closed it on purpose.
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
