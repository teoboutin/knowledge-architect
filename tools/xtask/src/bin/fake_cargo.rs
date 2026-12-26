//! The `cargo` of the tests in `path@xtask@tests/gates_bin.rs`, which put it first on the path
//! under that name. It is a program because Windows does not start a script by the name `cargo`.
//!
//! It prints its arguments and the variables that a test looks at. It waits a little, so that a
//! test can act while gates still run. `FAIL_ON` makes it fail if its arguments hold that text.
//! `ALTERNATE` asks for that many pairs of lines, one on each stream. `CARGO_TERM_COLOR=always`
//! colours the failure. `SLOW` makes it warn of a slow test, as libtest does.

// Ties this target to its checkout, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. This package has no library that
// would.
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
    if !var("SLOW").is_empty() {
        println!("test soak::long has been running for over 60 seconds");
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
