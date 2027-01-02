//! The two macros for a line of our own. They ignore a write error. On a pipe that its reader closed,
//! `println!` would panic, and the run would end before it clears its record or gives its verdict.
//!
//! Do not use them between writing the mutant and restoring the file, since a stalled reader would
//! hold it there. Hand the line to `command::run`, per `design@mutate@what-can-leave-a-mutant-or-a-command-behind`.

/// Writes one line to stdout, ignoring a write error.
macro_rules! say {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

/// Writes one line to stderr, ignoring a write error.
macro_rules! complain {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub(crate) use {complain, say};
