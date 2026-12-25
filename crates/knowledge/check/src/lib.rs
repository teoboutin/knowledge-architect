//! The checker of knowledge-architect as a library: the checks of a project's documents, and the
//! commands of `klarch` that run them, without an argument parser.
//!
//! Internal. knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API may change in any release without an entry in its
//! changelog, except for what a crate of the consumer interface re-exports, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! A project depends on `knowledge-architect` instead. That crate re-exports what an extension
//! needs from here, and its documentation shows how to write one. `knowledge-architect-testing`
//! re-exports [`run`] for the tests of an extension.
//!
//! The checker reads the documents of a project once, as Git lists them, into one model. Each check
//! is a function of that model and of what was gathered with it. It opens no file and starts no
//! process. The project's `knowledge-architect.toml` declares what is checked. The design and its
//! reasons are in the repository, <https://github.com/teoboutin/knowledge-architect>, at
//! `register@check@design`.
//!
//! | module | for |
//! | --- | --- |
//! | the crate root | the types every caller meets, such as [`Manifest`], [`Model`], [`Document`] and [`Finding`], and what this library says about its own build |
//! | [`commands`] | running `check`, `generate` (the function [`commands::index`]), `model` and `commits`, and refusing a binary of another checkout or version |
//! | [`extension`] | writing an extension |
//! | [`document`] | reading a parsed document |
//! | [`run`] | driving the phases of a run |
//!
//! The root also exports the kinds of findings of each family, for the crates and tests of this
//! repository.

// Report a `pub` item that nobody can reach, so that the public API is what is exported below, per
// `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Do not remove this as unused. Reading the variable makes Cargo build again when the checkout
// changes, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Outside this
// repository it is not set, which changes nothing.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

// Keep these private, and export what a caller needs below or in one of the public modules. A file
// can then move without breaking a path.
mod build_origin;
mod check;
mod currency;
#[cfg(test)]
mod links;

// Call Git through this crate only, per `principle@git-is-reached-through-the-shared-library`.
use knowledge_architect_git as git;

use knowledge_architect_model as model;

// One public module for each kind of use.
pub mod commands;
pub mod document;
pub mod extension;
pub mod run;

pub use check::agents::finding::AgentsFinding;
pub use check::changelog::finding::{ChangelogFinding, Preamble};
pub use check::citation_free::{CitationFreeRepair, EntriesRefusal, LevelRefusal, LevelRepair};
pub use check::finding::Finding;
pub use check::generated::finding::{GeneratedFinding, GeneratedRepair};
pub use check::lists::finding::{Label, ListsFinding};
pub use check::references::finding::{IdForm, LinkRepair, ReferencesFinding};
pub use check::registers::finding::{Members, RegistersFinding};
pub use check::versions::VersionsFinding;
pub use commands::history::finding::{CommitsFinding, GitRead, Link, Unloadable};
pub use model::{
    CommitId, Custom, Document, FindError, Fix, Found, Judged, Manifest, Model, ModelFinding,
    Position, Region, RenderContext, Source, MANIFEST_NAME,
};

/// The version of the checker, whatever binary links it.
///
/// `[project] checker-version` has to hold it for [`commands::refuse_another_version`] to accept a
/// project. A test that copies a test project elsewhere writes this into the copy, since
/// `"fixture"` is refused there. Do not use `CARGO_PKG_VERSION` in an extension's crate for that.
/// It is the version of the extension.
pub const CHECKER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The source directory of this library at build time, as a path.
///
/// A binary passes it to the commands with those of its other libraries, so that the strings in the
/// checker's own tests are not read as citations, per
/// `design@check@checker-directories-are-compiled-in`. In a project that uses the published crate,
/// the directory lies outside the project and changes nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The source directory of this library at build time. A binary compares it with the project it
/// runs on, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The name of this package.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
