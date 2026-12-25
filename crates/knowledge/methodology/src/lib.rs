//! Assembles the handbook that a project commits, from our sources and the project's own.
#![warn(unreachable_pub)]

// Cargo rebuilds this crate when another checkout builds it, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. Outside this repository the
// variable is unset, which is fine.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The directory this crate was compiled from. A binary passes it to the checker, per
/// `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time, by which a binary recognises a build from another
/// checkout. See `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

mod expand;
pub mod handbook;

#[cfg(test)]
mod tests;
