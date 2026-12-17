//! Workflow automation for this repository. One subcommand per workflow.
//!
//! Use the gates library's say and complain for output. Bare printing can panic
//! on a closed pipe. The fake Cargo child has its own output contract.
//!
//! Internal: a binary of knowledge-architect's own repository, never published and not intended
//! for use outside that repository, so it changes with no changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! What each subcommand does and how to invoke it is `path@xtask@README.md`; why the tool is
//! shaped this way is `register@xtask@design`. Adding a subcommand is one module plus one
//! variant below, per `design@xtask@one-module-per-subcommand`.

mod gates;
mod mutate;
mod skill;
mod transcript_kinds;

// The transcript reader's own files, so `transcript-kinds` reads and labels as every verb does, per
// `design@knowledge-architect@internals-included-not-exported`. `kinds.rs` names the reader as `crate::reader`, and
// the reader names the inventory as `crate::inventory`, so the three sit at this crate's root. Each
// serves part of its file here, so each allows dead code.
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

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration sees it unset, and still compiles.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

#[derive(Parser)]
#[command(name = "xtask", about = "Workflow automation for this repository.")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the CI gates, keep full logs, print what needs acting.
    Gates(GatesArgs),
    /// Print the source of a shipped skill, agent, saved workflow or the primer, its fragments
    /// and snippets inlined and its comments kept.
    Skill {
        /// The installed name, with or without the installer's prefix, or `primer`.
        name: String,
    },
    /// Apply one mutation you write, run a command against it, and put the file back.
    Mutate {
        #[command(subcommand)]
        command: knowledge_architect_mutate::MutateCommand,
    },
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
        Command::Gates(args) => gates::run(&args),
        Command::Skill { name } => skill::run(&name),
        Command::Mutate { command } => mutate::run(&command),
        Command::TranscriptKinds { json, codex } => transcript_kinds::run(json, codex),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // clap's own consistency check over the whole derive: conflicting flags, broken
    // defaults. It is what catches a malformed argument declaration at test time
    // rather than at first invocation.
    #[test]
    fn cli_declaration_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    // The claim: the two flags parse, both default to off, and an unknown flag is a
    // refusal rather than a silent acceptance — the failure the hand-rolled parsers had.
    #[test]
    fn gates_flags_parse_and_default_off() {
        let Command::Gates(defaults) = Cli::parse_from(["xtask", "gates"]).command else {
            panic!("`gates` parses as the gates command");
        };
        assert!(!defaults.fail_fast);
        assert!(!defaults.full);

        let Command::Gates(both) =
            Cli::parse_from(["xtask", "gates", "--fail-fast", "--full"]).command
        else {
            panic!("`gates` parses as the gates command");
        };
        assert!(both.fail_fast);
        assert!(both.full);

        assert!(Cli::try_parse_from(["xtask", "gates", "--no-such-flag"]).is_err());
    }
}
