//! Assemble the committed handbook and page dynamic tool results.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The Component directory supplied to the checker under
/// `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The crate directory at build time, used to detect a different checkout
/// under `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The package name declared by this crate.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

mod delivery;
pub use delivery::{Cursor, Delivery, DeliveryBudget, Document};

pub mod handbook;
mod project;
pub use project::Project;

#[cfg(test)]
mod tests;

mod introduction;
pub use introduction::{introduction, Introduction};
