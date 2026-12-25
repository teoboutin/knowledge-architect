//! The maintenance commands of this repository, `cargo x <command>`. The package is never
//! published.
//!
//! A new command is a module, a variant below and a line in `path@xtask@README.md`. Which commands
//! belong here is `design@xtask@a-local-task-is-the-maintenance-tool-s`. Print with `say` and
//! `complain` of the gates library. `println!` panics when the reader of a pipe has gone.

mod ci_watch;
mod gates;
mod mutate;
mod release_checks;
mod transcript_kinds;

// The transcript reader's own files, so that `transcript-kinds` reads and labels as
// `klarch transcript` does. See `design@knowledge-architect@internals-included-not-exported`.
//
// They name each other as `crate::reader`, `crate::inventory` and `crate::environment`, so they have
// to be declared at this root under these names. A module of that crate that they begin to use has
// to be added here. Each holds code that this command does not use.
#[path = "../../../crates/transcript/src/environment.rs"]
#[allow(dead_code)]
mod environment;
#[path = "../../../crates/transcript/src/inventory.rs"]
#[allow(dead_code)]
mod inventory;
#[path = "../../../crates/transcript/src/kinds.rs"]
#[allow(dead_code)]
mod kinds;
#[path = "../../../crates/transcript/src/reader.rs"]
#[allow(dead_code)]
mod reader;

use clap::{Parser, Subcommand};
use knowledge_architect_gates::GatesArgs;
use std::process::ExitCode;

// Ties this program to its checkout, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The checker's manifest, which marks the project's root. Taking the constant of
/// `knowledge-architect` would link that whole program into this one. A test compares them.
const MANIFEST_NAME: &str = "knowledge-architect.toml";

#[derive(Parser)]
#[command(name = "xtask", about = "Workflow automation for this repository.")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Wait for GitHub's check of the commit you pushed, and exit with its result. Never merges.
    CiWatch(ci_watch::CiWatchArgs),
    /// Run the CI gates, keep full logs, print what needs acting.
    Gates(GatesArgs),
    /// Apply one mutation you write, run a command against it, and put the file back.
    Mutate {
        #[command(subcommand)]
        command: knowledge_architect_mutate::MutateCommand,
    },
    /// Compare what a release would publish with our record, our lists and crates.io. It publishes
    /// nothing.
    ReleaseChecks,
    /// Count the line kinds of every project's transcripts, with their harness versions
    /// and keys.
    TranscriptKinds {
        /// Survey local Codex sessions instead of Claude Code.
        #[arg(long)]
        codex: bool,
        /// One JSON object per line, the header first.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::CiWatch(args) => ci_watch::run(&args),
        Command::Gates(args) => gates::run(&args),
        Command::Mutate { command } => mutate::run(&command),
        Command::ReleaseChecks => release_checks::run(),
        Command::TranscriptKinds { json, codex } => transcript_kinds::run(json, codex),
    }
}

/// The output of a command, or what it wrote to stderr if it failed.
fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{program}: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_has_the_name_the_checker_gives_it() {
        assert_eq!(MANIFEST_NAME, knowledge_architect::MANIFEST_NAME);
    }

    // clap reports a mistake in these declarations, such as conflicting flags, only when a command
    // is parsed.
    #[test]
    fn cli_declaration_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
