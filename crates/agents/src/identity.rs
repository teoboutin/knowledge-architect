//! Identities shared by worker requests, execution and evidence.
use serde::{Deserialize, Serialize};

/// One requested investigation, including its driver's decisions.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct OperationId(pub String);

/// One context held by a harness, independent of its native identifier.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ConversationId(pub String);

/// One request in a conversation.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ExchangeId {
    /// Local conversation identity.
    pub conversation: ConversationId,
    /// One-based sequence number.
    pub position: u32,
}

/// One effort to carry out an exchange.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct AttemptId {
    /// Immutable request.
    pub exchange: ExchangeId,
    /// One-based sequence number, including interrupted attempts.
    pub number: u32,
}
