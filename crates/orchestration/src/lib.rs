//! Coordinate activities while retaining their evidence in Work.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod ground;
pub use ground::{
    unavailable, Grounded, Grounding, Progress, SearchReport, SearchState, Selection,
};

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

mod worker;
pub use worker::{
    outstanding_workers, Assignment, EvidenceDelivery, Execution, Material, MaterialUse, Run,
};

mod inspect;
pub use inspect::{candidates, inspect};

pub mod investigations;
pub mod review;
