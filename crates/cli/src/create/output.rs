//! `outln!` prints through the writer of the checker, which ends the run with exit 2 when nobody
//! reads the output, per `design@knowledge-architect@output-nobody-reads`. This crate depends on
//! `check`, so it needs no copy of that writer.

macro_rules! outln {
    () => { $crate::check::commands::output::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::check::commands::output::write(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(crate) use outln;
