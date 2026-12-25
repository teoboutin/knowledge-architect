//! Reads what the tools of knowledge-architect need to know from Cargo.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API may change in any release, with no entry in its changelog,
//! except for an item that a crate in the consumer interface re-exports. See
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! - [`read_manifest`] reads the text of a `Cargo.toml` as written. [`Package::inherit`] fills in
//!   what a package inherits from its workspace.
//! - [`read_lock`] reads the text of a `Cargo.lock`.
//! - [`run_metadata`] runs `cargo metadata`, and [`read_metadata`] reads what it prints.
//! - [`include_matches`] and [`exclude_matches`] say whether a package's patterns keep a file.
//!
//! Only [`run_metadata`] starts a program or touches the disk. For the others the caller reads the
//! text, and finds the workspace's manifest. A failure is always an error with its reason, and
//! never an empty answer.
//!
//! ```
//! use knowledge_architect_cargo_reader::{read_manifest, Field};
//!
//! let manifest = read_manifest("[package]\nname = \"a-crate\"\nversion = \"1.0.0\"\n")?;
//! let package = manifest.package.expect("a package");
//! assert_eq!(package.name, "a-crate");
//! assert_eq!(package.version, Field::Set("1.0.0".to_string()));
//! # Ok::<(), knowledge_architect_cargo_reader::ManifestError>(())
//! ```

// An item is public only through the re-exports below. The clippy gate refuses any other `pub`
// item.
#![warn(unreachable_pub)]

// Cargo rebuilds this crate when another checkout builds it, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Outside this repository the
// variable is unset, which is fine.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

// One module for each format of Cargo's. Record what you learn about a format in
// `register@cargo-reader@grounding`.
mod include;
mod lock;
mod manifest;
mod metadata;

pub use include::{exclude_matches, include_matches, PatternError};
pub use lock::{read_lock, LockError, LockedPackage};
pub use manifest::{
    read_manifest, Field, Manifest, ManifestError, Package, Publish, Readme, Workspace,
    WorkspacePackage,
};
pub use metadata::{read_metadata, run_metadata, Metadata, MetadataError, MetadataPackage};

/// The directory this crate was compiled from.
///
/// A binary that links this library passes it to the checker, which then reads the string literals
/// of this source as data and not as citations. Used as a published crate, the directory lies
/// outside the project and exempts nothing. See `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time. A binary compares it with the project to refuse a build
/// from another checkout.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, as its `Cargo.toml` declares it.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
