//! Look things up in a project's record and in the changelogs of its dependencies. These functions
//! are behind the commands `show`, `issues`, `anchors`, `id`, `partition` and `changelog` of
//! `klarch`. They do without the checker, as `design@query@query-depends-on-no-check` explains.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! elsewhere. Its API may change in any release without an entry in its changelog, except for what
//! a crate of the consumer interface re-exports. See
//! `design@knowledge-architect@this-repository-s-consumer-interface`. A project pins
//! `knowledge-architect`, whose binary has these commands.
//!
//! # What the caller has to do
//!
//! - Configure the manifest first, with `extension::configure` of `knowledge-architect-check` and
//!   the extensions of the running program. `knowledge_architect::cli::run` does. Nothing enforces
//!   it. Without it, a file that an extension generates is read as if somebody had written it, and
//!   [`id()`] refuses a table that only an extension knows. The example below skips this step, which
//!   suits only a project without extensions. See
//!   `design@query@a-function-takes-a-configured-manifest`.
//! - Compare the version that the project pins with the running one. No function here does.
//! - Pass as `checker` the source directories of the running binary, such as [`component_dir`].
//!
//! # What comes back
//!
//! Most functions print as they go and return an exit code. 0 means that the command ran and 1 that
//! the answer is negative. An `Err` means that it could not run, and the caller prints the message
//! and exits 2. See `design@cli@exit-code-ladder`. If stdout is closed, a function that prints ends
//! the process with code 2. Returning the answer as data is proposed in
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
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

// An item is public only through the re-exports below. The lint reports a `pub` that nobody can
// reach. See `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Reading the variable makes Cargo rebuild this crate for another checkout. Outside this repository
// it is unset, which changes nothing. See
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use knowledge_architect_cargo_reader as cargo_reader;
use knowledge_architect_model as model;
use model::{Manifest, Model};

mod anchors;
mod changelog;
mod id;
mod output;
mod partition;
pub use partition::{partitions, print_no_partition, Partition};
mod premises;
mod reverse;
mod rows;
mod show;
mod subjects;
mod tagged;
mod unread;

pub use anchors::anchors;
pub use changelog::{changelog, ChangelogRequest, VersionRange};
pub use id::id;
pub use rows::{issues, IssuesFilter};
pub use show::{show, ShowView};
/// The directory this crate was compiled from.
///
/// A binary passes it to the commands with those of its other libraries, and the string literals in
/// the source there are read as data. In a project that uses the published crate, the directory
/// lies outside the tree and nothing is exempt. See
/// `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The directory this crate was compiled from. A binary compares it with the project it runs in, to
/// refuse a build from another checkout. See `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
