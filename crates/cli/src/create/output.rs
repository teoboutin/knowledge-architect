//! `outln!` over the checker's writer, the writer of its renderer, so a stdout closed early ends these
//! commands, which still print as they work, as it ends every other, per
//! `design@cli@exit-code-ladder`. This crate depends on `check`, so it needs no copy
//! of the writer. See `design@knowledge-architect@output-nobody-reads`.

macro_rules! outln {
    () => { $crate::check::commands::output::write(format_args!("\n")) };
    ($($arg:tt)*) => { $crate::check::commands::output::write(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(crate) use outln;
