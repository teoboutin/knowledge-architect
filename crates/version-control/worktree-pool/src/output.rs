//! Write to stdout. Only [`crate::render`] does. `println!` panics when the reader has closed the
//! pipe.
//!
//! `check`, `query`, `transcript` and `history` have copies of [`write()`]. Look at them too when
//! you change it. `design@knowledge-architect@output-nobody-reads` says why the process ends, and
//! why messages for stderr go through `writeln!` with the result ignored.

use std::io::{ErrorKind, Write};

/// Write to stdout, or end the process as [`exit_on`] does.
pub(crate) fn write(text: &str) {
    if let Err(e) = try_write(text) {
        exit_on(&e);
    }
}

/// Write to stdout and flush it, or return the failure, for a caller that has something to undo
/// before it calls [`exit_on`].
pub(crate) fn try_write(text: &str) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(text.as_bytes())?;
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
