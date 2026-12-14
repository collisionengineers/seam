//! The four control message shapes. Decode embedded protocol values directly
//! from their text, particularly [errors](Error) and [hello](crate::hello).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::hello::Capability;

/// A call. Each side allocates IDs independently.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Request<P> {
    /// The ID to echo in the response.
    pub id: u64,
    /// Canonical method name.
    pub method: String,
    /// Features needed to interpret the request safely.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Capability>,
    /// Method-specific arguments, including any caller key or expectation.
    pub params: P,
}

/// A message that gets no reply.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Notification<P> {
    /// Notification name.
    pub method: String,
    /// Notification-specific data.
    pub params: P,
}

/// A successful response.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Success<R> {
    /// The request this answers.
    pub id: u64,
    /// Method-specific result. A JSON null is a result too.
    pub result: R,
}

/// A failed response.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    /// The request this answers.
    pub id: u64,
    /// Stable code, human-readable message and optional data.
    pub error: Error,
}
