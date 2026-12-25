//! Reads the sessions that Claude Code and Codex store on this machine, for `klarch transcript`.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! [`transcript`] lists the sessions of a project, shows one or searches them. It prints as it
//! works instead of returning its result, see
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`. If the
//! reader of stdout has gone, it ends the process with exit 2.
//!
//! The sessions of Claude Code are read under `CLAUDE_CONFIG_DIR`, or under `.claude` of `HOME`
//! where that is unset or empty, and those of Codex under `CODEX_HOME` or `~/.codex`.
//! [`ShowOptions::redact`] says what `show --redact` reads besides. A project in a Git
//! repository includes every worktree that Git confirms.
//!
//! A program that declares these arguments can call [`check_since`] and [`check_pattern`] while it
//! parses them.
//!
//! A project depends on `knowledge-architect` and never names this package. That crate's binary
//! offers the command, and its library depends on this one, as the example calls it.
//!
//! ```no_run
//! use knowledge_architect_transcript::{transcript, ListOptions, Project, TranscriptVerb};
//!
//! let project = Project::WorkTree(".".into());
//! let code = transcript(&project, &TranscriptVerb::List(ListOptions::default()))?;
//! # let _ = code;
//! # Ok::<(), String>(())
//! ```

// This lint refuses a `pub` item that is not re-exported below, per
// `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Reading it makes cargo rebuild this crate when another checkout builds it, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. It is unset outside this
// repository, and nothing changes there.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod command;
mod inventory;
// The maintenance tool compiles `inventory`, `kinds` and `reader` as well, so each dependency and
// each `crate::` path that they use has to exist there too. The library declares `kinds` for its
// tests alone. See `design@knowledge-architect@internals-included-not-exported`.
#[cfg(test)]
mod kinds;
mod output;
mod reader;
mod redact;

pub use command::{
    check_pattern, check_since, transcript, ListOptions, Project, SearchOptions, ShowFrom,
    ShowOptions, ShowTo, TranscriptVerb, ROLES,
};

/// The directory this crate was built from.
///
/// A binary hands it to the checker, which then reads the string literals of this crate as data,
/// per `design@check@checker-directories-are-compiled-in`. For a published crate the directory is
/// outside the tree being checked and changes nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The directory this crate was built from. A binary compares it with the tree it runs over and
/// refuses a build from another checkout, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The name of this package.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
