//! The `cargo` of the tests of `path@xtask@tests/gates_bin.rs`, which put it first on the path of the
//! run they start, under the name `cargo`. A program, not a shell script, since Windows runs no script
//! as a program.
//!
//! Internal: a binary of knowledge-architect's own repository, never published and not intended
//! for use outside that repository, so it changes with no changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! It prints its arguments, the value of each variable a test reads and every variable of Git's, waits briefly so that the caller
//! can act while gates still run, and fails when `FAIL_ON` names a part of its arguments. `ALTERNATE` asks
//! for that many pairs of lines, one on each stream, and `CARGO_TERM_COLOR` for a coloured failure.

// Read so that cargo rebuilds this target when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    std::thread::sleep(std::time::Duration::from_millis(200));
    let args = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let git = std::env::vars()
        .filter(|(name, _)| name.starts_with("GIT_"))
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(" ");
    println!(
        "fake cargo: {args} bootstrap=[{}] rustdocflags=[{}] git=[{git}]",
        var("RUSTC_BOOTSTRAP"),
        var("CARGO_ENCODED_RUSTDOCFLAGS"),
    );
    for i in 0..var("ALTERNATE").parse().unwrap_or(0) {
        println!("line {i} out");
        let _ = writeln!(std::io::stderr(), "line {i} err");
    }
    let fail_on = var("FAIL_ON");
    if !fail_on.is_empty() && args.contains(&fail_on) {
        if var("CARGO_TERM_COLOR") == "always" {
            println!("\u{1b}[31minduced\u{1b}[0m failure");
        } else {
            println!("induced failure");
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
