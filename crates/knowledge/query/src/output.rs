//! Write to stdout. Only [`crate::render`] does. `println!` panics when the reader has closed the
//! pipe.
//!
//! Several other crates have a copy of this code. See
//! `design@knowledge-architect@output-nobody-reads` for which, and why the process ends.

use std::io::{ErrorKind, Write};

/// Write to stdout, or end the process with exit code 2. A closed pipe gets no message, since the
/// reader closed it on purpose.
pub(crate) fn write(text: &str) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    if let Err(e) = lock.write_all(text.as_bytes()) {
        if e.kind() != ErrorKind::BrokenPipe {
            let _ = writeln!(std::io::stderr(), "error: cannot write to stdout: {e}");
        }
        std::process::exit(2);
    }
}

/// Add a line to a `String`.
macro_rules! line {
    ($text:expr) => { $text.push('\n') };
    ($text:expr, $($arg:tt)*) => {{
        $text.push_str(&format!($($arg)*));
        $text.push('\n');
    }};
}

pub(crate) use line;
