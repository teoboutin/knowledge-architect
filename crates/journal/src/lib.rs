//! Passive observations shared across the worktrees of one project.
//! The journal can fail independently of the activity it describes.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod query;
pub use query::{Matches, Scope, Selection};
mod store;
use knowledge_architect_local_state::Artifact;
use serde::{Deserialize, Serialize};
pub use store::Journal;

/// Independently observed associations. Inherited identifiers alone
/// cannot identify a person or even a specific descendant process.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    /// Native session family in its provider namespace, if known.
    pub family: Option<String>,
    /// Supervised execution scope inherited from a worker.
    pub worker: Option<String>,
    /// Parent operation, if established.
    pub operation: Option<String>,
    /// Outer shell or MCP call, which may contain multiple invocations.
    pub call: Option<String>,
    /// One particular invocation.
    pub invocation: Option<String>,
}

/// Information-producing activity. No entry establishes that anyone
/// read a response, accepted a finding or completed a task.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// Optional lead, with no expectation of action.
    Note {
        /// Author's text.
        text: String,
        /// Selected provenance, left as supplied.
        sources: Vec<String>,
    },
    /// A shell or MCP request captured at entry.
    Request {
        /// Interface used.
        channel: String,
        /// Original arguments or MCP name and parameters.
        arguments: serde_json::Value,
        /// Invoking directory.
        cwd: String,
        /// Project checkout at invocation.
        checkout: String,
        /// Executable package version.
        version: String,
    },
    /// The bytes intended for delivery, distinct from what a client read.
    Response {
        /// Standard output or MCP result.
        output: String,
        /// Standard error or protocol diagnostic.
        diagnostic: String,
        /// Known failure to write a stream.
        write_failure: Option<String>,
    },
    /// An execution fact stored without copying the artifact payload.
    Worker {
        /// Native conversation within the operation.
        conversation: String,
        /// Exchange position in the conversation.
        exchange: u32,
        /// Attempt within the exchange.
        attempt: u32,
        /// Typed source of this observation.
        observation: WorkerEvent,
    },
}

/// A worker's input, provider identity or original output. No provider
/// session identifier is inferred from a similar task or reused slot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkerEvent {
    /// Exact pre-launch assignment.
    Assignment {
        /// Provider selected by the caller.
        harness: String,
        /// Selected revision.
        subject: String,
        /// Comparison revision.
        base: Option<String>,
        /// Structured assignment frozen before dispatch.
        brief: Artifact,
        /// Other supplied files.
        evidence: Vec<Artifact>,
    },
    /// Actual prompt with the current lease paths.
    Prompt {
        /// Prompt bytes passed to the provider.
        file: Artifact,
    },
    /// Observed native handle.
    Confirmed {
        /// Harness identity.
        harness: String,
        /// Confirmed by the provider.
        session: String,
    },
    /// A correlated reply irrespective of process success.
    Report {
        /// Complete original text.
        file: Artifact,
    },
    /// Known problem in delivery or collection.
    Gap {
        /// Diagnostic from the original observation.
        reason: String,
    },
    /// Runner observation, independent of any answer or its quality.
    Receipt {
        /// Process exit code when known.
        code: Option<i32>,
        /// Failure or recovery explanation.
        detail: Option<String>,
    },
}

/// One immutable original with local order and source identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Record {
    /// Local sequence, also the lookup id.
    pub id: i64,
    /// Observation key shared with a source that may retry publication.
    pub key: String,
    /// Unix time of first publication in this journal.
    pub recorded: i64,
    /// Provenance at observation.
    pub context: Context,
    /// Preserved information.
    pub event: Event,
}

/// Build location used by the embedding program.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
/// Published package name.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
/// Source tree for the documentation checker.
pub fn component_dir() -> std::path::PathBuf {
    CRATE_DIR.into()
}

#[cfg(test)]
mod tests;
