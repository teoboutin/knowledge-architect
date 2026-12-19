//! Durable operation checkpoints and worker attempts. The driver owns the
//! interpretation of its checkpoint. Observations survive independently.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod attempts;
mod capacity;
pub use capacity::Claim;
mod checkpoints;
mod database;
#[cfg(target_os = "linux")]
pub mod supervision;

pub use attempts::{Attempt, Fact, Observation, Receipt};
pub use checkpoints::{Action, Checkpoint, Driver, Request, Summary};
pub use database::Store;

use knowledge_architect_agents::{AttemptId, ConversationId, ExchangeId, OperationId, Target};
use knowledge_architect_local_state::{Artifact, Location};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;

fn message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn encode(value: &impl Serialize) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(message)
}

fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(message)
}

#[cfg(test)]
mod tests;

/// Source directory and package for the standalone dispatch inventory.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
/// Published package used to refuse a build from a different checkout.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
/// Directory whose source literals the checker treats as data.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}
