//! Clone-local Work, the evidence it holds and the effects it can resume.
//! This library is internal to knowledge-architect.
#![warn(unreachable_pub)]

// Tie builds to their source checkout.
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

mod artifact;
pub use artifact::Artifact;
mod evidence;
pub use evidence::{
    Assessment, Disposition, Evidence, Obligation, ObligationId, Record, Resolution, Verification,
};
mod operation;
pub use operation::{
    Action, Answer, Attempt, Authority, Dispatch, Effect, Event, Observation, Operation,
    OperationId, Question, Status,
};
mod store;
use serde::{Deserialize, Serialize};
pub use store::{ArtifactDisposition, ArtifactReview, Store};

/// An opaque identity allocated once per project in a clone.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectId(String);

/// A purpose can outlive a session, checkout, branch or commit.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkId(String);

/// Evidence of where Work has happened. Any combination can be shared by
/// several independent requests. None of these fields grants authority.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Context {
    /// Checkout as reported by the caller.
    pub checkout: String,
    /// Harness and session identifier, if known.
    pub session: Option<String>,
    /// Full ref name, absent on a detached checkout.
    pub reference: Option<String>,
    /// Revision at this observation.
    pub commit: String,
}

/// One durable purpose. Mutations go through the store with an expected revision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Work {
    project: ProjectId,
    id: WorkId,
    revision: i64,
    purpose: String,
    contexts: Vec<Context>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    operations: Vec<Operation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    records: Vec<evidence::Entry>,
}

impl Work {
    /// Opaque identity within the project.
    pub fn id(&self) -> &WorkId {
        &self.id
    }

    /// The project this Work belongs to.
    pub fn project(&self) -> &ProjectId {
        &self.project
    }

    /// Version used for optimistic concurrency.
    pub fn revision(&self) -> i64 {
        self.revision
    }

    /// The request that created this Work.
    pub fn purpose(&self) -> &str {
        &self.purpose
    }

    /// Contexts in the order they were first recorded.
    pub fn contexts(&self) -> &[Context] {
        &self.contexts
    }
}
