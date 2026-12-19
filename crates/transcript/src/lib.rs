//! Local Claude Code and Codex history for `klarch transcript`.
//! The query entry point takes typed arguments.
//! [`review_evidence`] captures selected messages and actions without
//! printing. Keep tool evidence in scratch and inspect gaps before reliance.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! [`transcript`] lists a project's sessions, shows one, or searches them, and prints as it works, which
//! diverges from `design@knowledge-architect@a-typed-command-returns-its-outcome`, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, so a
//! closed stdout ends the process with exit 2. It reads under `CLAUDE_CONFIG_DIR`, or under `.claude` of `HOME` where that is
//! unset or empty. Codex storage uses `CODEX_HOME` or `~/.codex`. Under `show --redact`, it also reads the environment, the hostname and the
//! user-level file `redact.toml`, under `$XDG_CONFIG_HOME/knowledge-architect`, or
//! `~/.config/knowledge-architect` where that is unset, empty or relative, and
//! `%APPDATA%\knowledge-architect` on Windows, per `design@transcript@user-level-redaction-file`;
//! [`ShowOptions::redact`] says what it reads and replaces.
//! Queries include verified checkouts of the caller's repository.
//! Each reader reports incomplete evidence and preserves source locations.
//! [`check_since`] and [`check_pattern`] are the rules [`transcript`] applies to a date and to a
//! pattern, for a binary's declaration of those arguments to call while parsing.
//!
//! **A project does not name this package**: it pins `knowledge-architect`, whose binary offers the
//! command, and `knowledge-architect`'s library depends on this one, as the example below calls it.
//!
//! ```no_run
//! use knowledge_architect_transcript::{transcript, ListOptions, TranscriptVerb};
//!
//! let root = std::path::Path::new(".");
//! let code = transcript(root, &TranscriptVerb::List(ListOptions::default()))?;
//! # let _ = code;
//! # Ok::<(), String>(())
//! ```

// A `pub` item no consumer can reach is refused, so an item is public only through the re-exports
// below, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod command;
mod inventory;
// Declared for its own tests alone: the maintenance tool includes it, per
// `design@knowledge-architect@internals-included-not-exported`.
#[cfg(test)]
mod kinds;
mod output;
mod reader;
pub use reader::event::Actor;
pub use reader::{Event, Evidence};
mod live;
pub use live::{Native, Observation, Position, Snapshot, Source, Tail};
mod redact;

pub use command::{
    check_pattern, check_since, review_evidence, transcript, ListOptions, ReviewEvidence,
    ReviewSource, SearchOptions, ShowFrom, ShowOptions, ShowTo, TranscriptVerb, ROLES,
};

/// The directory of the Component this library belongs to: its own crate directory, evaluated at
/// build time.
///
/// A binary that links this library hands it to the walk beside the directories of its other
/// libraries, so the string literals of this crate's source are read as data, per
/// `design@check@checker-directories-are-compiled-in`. Once the library is consumed as a published
/// crate, the directory is outside the tree being checked and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time, which a binary's refusal of a build from another checkout
/// compares with the tree it runs over, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, as its `Cargo.toml` declares it.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

/// Apply the same user and project redactions as transcript display to
/// a selected excerpt. Return diagnostics separately for local inspection.
///
/// # Errors
/// User redaction configuration or required context is unavailable.
pub fn redact_excerpt(root: &std::path::Path, text: &str) -> Result<(String, String), String> {
    let mut rules = redact::Redaction::from_env(&[root.to_path_buf()])?;
    let result = rules.text(text);
    let mut notes = rules
        .notes()
        .into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<_>>();
    notes.push(rules.counts_line().1);
    Ok((result, notes.join("\n")))
}
