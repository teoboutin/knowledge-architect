//! The program `klarch`: every command, with no extension registered. A project with checks of its
//! own builds another, per `design@cli@the-commands-are-a-library-module`. Whatever can be done without
//! a process is in `path@cli@src/klarch.rs`, where a test can call it.

// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@output-nobody-reads`.
use std::io::Write as _;
use std::process::ExitCode;

use knowledge_architect::klarch;

fn main() -> ExitCode {
    // Parsed before the project is looked for, so that `--help` works in any directory.
    let command = klarch::parse(std::env::args_os()).unwrap_or_else(|e| e.exit());
    let outcome = std::env::current_dir()
        .map_err(|e| format!("cannot read the working directory: {e}"))
        .and_then(|dir| klarch::run(command, &dir));
    match outcome {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: {e}");
            ExitCode::from(2)
        }
    }
}
