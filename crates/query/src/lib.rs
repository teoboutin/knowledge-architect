//! Tools over a project's record, or the changelogs of its dependencies, as a library: the logic of the
//! commands `show`, `issues`, `tripwires`, `anchors`, `id`, `worklist` and `changelog` of `klarch`,
//! behind typed functions with no argument parser in them. They read the model, or, for
//! `changelog`, the changelogs of the project's dependencies through `cargo metadata`, run no check,
//! and depend on nothing of the checks.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! Each command's function takes a manifest, and, but `changelog`, which builds no model, the directories of
//! the running binary's own source, and prints as it works, which diverges from
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, so a closed
//! stdout ends the process with exit 2. **Its exit code says whether it ran before it says
//! what it found**, per `design@cli@exit-code-ladder`: 0 ran-and-clean, 1 ran-and-negative, and `Err`
//! could-not-run, which the caller prints before it exits 2. `id` and `worklist` writing a work list
//! refuse over a model whose first three phases stop.
//!
//! **Each command's function takes a manifest as its caller's extensions have configured it**, as
//! `knowledge_architect::cli::run` does with `extension::configure` of `knowledge-architect-check` before
//! it calls one: a file an extension generates is outside every walk, and `id` and `worklist` refuse a
//! table no extension claims, per `design@query@a-function-takes-a-configured-manifest`. Nothing here enforces that, per
//! `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`, and a
//! caller that configures no extension, as the example below, reads a project with an extension
//! through an unconfigured manifest.
//! None of these functions refuses a project pinned to another version: a binary does that before it
//! dispatches.
//!
//! **A project does not name this package**: it pins `knowledge-architect`, whose binary offers these
//! commands, and `knowledge-architect`'s library depends on this one, as the example below calls it.
//!
//! ```no_run
//! use knowledge_architect_query::{issues, IssuesFilter};
//! use knowledge_architect_model::Manifest;
//!
//! let manifest = Manifest::find(std::path::Path::new(".")).map_err(|e| e.to_string())?;
//! let code = issues(&manifest, &IssuesFilter::default(), &[])?;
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

use knowledge_architect_cargo_reader as cargo_reader;
use knowledge_architect_git as git;
use knowledge_architect_model as model;
use model::{Manifest, Model};

mod anchors;
mod audit;
mod changelog;
mod graph;
mod id;
mod output;
pub use output::collect_output;
mod partition;
pub use partition::{partitions, Partition};
mod rows;
mod selection;
pub use selection::UNCERTAIN_PREFIX;
mod show;
mod worklist;

pub use anchors::anchors;
pub use audit::audit_inventory;
pub use changelog::{changelog, ChangelogRequest, VersionRange};
pub use id::id;
pub use rows::{issues, tripwires, IssuesFilter, TripwiresFilter};
pub use show::show;
pub use worklist::{
    worklist, CheckedSearch, CheckedVerdict, PreparedSearch, SearchRequest, SearchSnapshot,
    WorklistMode,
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
