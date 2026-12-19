//! Every write to stdout goes through `outln!`, so a reader that closes the pipe early ends the run
//! quietly instead of with a panic, per `design@cli@exit-code-ladder`.
//!
//! A copy of the writer of `check`, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`.
//!
//! The runtime's `SIGPIPE` stays ignored, per `design@knowledge-architect@sigpipe-stays-ignored`,
//! so a write to a closed pipe returns `ErrorKind::BrokenPipe`, and a message to stderr is written
//! with `writeln!`, its error ignored, per
//! `design@knowledge-architect@stderr-written-with-its-error-ignored`. The standard `print!`
//! macros turn that error into a panic. A closed stdout means the run could not deliver its output,
//! which is the ladder's exit 2; it is never a verdict. Nothing is printed to stderr for it: the
//! reader closed the pipe on purpose.

use std::io::{ErrorKind, Write};

thread_local! {
    static OUTPUT: std::cell::RefCell<Option<String>>=const {std::cell::RefCell::new(None)};
}

/// Render one synchronous query into memory for delivery by its caller.
/// Direct library calls retain streaming stdout by default.
pub fn collect_output<T>(query: impl FnOnce() -> T) -> (T, String) {
    struct Previous(Option<String>);
    impl Drop for Previous {
        fn drop(&mut self) {
            OUTPUT.set(self.0.take());
        }
    }
    let previous = Previous(OUTPUT.replace(Some(String::new())));
    let value = query();
    let output = OUTPUT.take().unwrap_or_default();
    drop(previous);
    (value, output)
}

/// Writes formatted output to stdout, ending the process with exit 2 on a broken pipe.
pub(crate) fn write(args: std::fmt::Arguments<'_>) {
    if OUTPUT.with_borrow_mut(|current| {
        let Some(buffer) = current else { return false };
        std::fmt::write(buffer, args).expect("format query");
        true
    }) {
        return;
    }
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
