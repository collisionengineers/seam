//! The protocol error: a stable code, a message for people and typed `data`
//! (`plans/areas/10-protocol.md`, "Messages", rule 3).

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hello::{Capability, ProtocolVersion};
use crate::open_enum::open_enum;

open_enum! {
    /// The stable code of a protocol error or of a reason to close a connection.
    pub enum ErrorCode {
        /// Malformed framing. The connection is closed.
        ProtocolError = "protocol_error",
        /// The peer's socket accepted nothing for too long while control frames
        /// waited. The connection is closed.
        Stalled = "stalled",
        /// The major protocol versions differ. The connection is refused.
        VersionMismatch = "version_mismatch",
        /// The parameters of a request cannot be read or make no sense.
        InvalidParams = "invalid_params",
        /// The receiver does not know the method.
        MethodNotFound = "method_not_found",
        /// The request requires a capability the receiver does not know.
        Unsupported = "unsupported",
        /// The caller may not do this.
        PermissionDenied = "permission_denied",
        /// There is no such object.
        NotFound = "not_found",
        /// The object changed since the revision the caller expected.
        Conflict = "conflict",
        /// The idempotency key was already used with other parameters.
        KeyReused = "key_reused",
        /// A limit stated in `hello` was exceeded. The connection stays.
        LimitExceeded = "limit_exceeded",
        /// A person holds the pane's input lease.
        InputLeased = "input_leased",
        /// The budget does not allow the request.
        BudgetExceeded = "budget_exceeded",
        /// An index is being rebuilt and cannot answer yet.
        Rebuilding = "rebuilding",
        /// Whether an effect outside the node happened is not known.
        OutcomeUnknown = "outcome_unknown",
        /// The node failed in a way that is not the caller's doing.
        Internal = "internal",
    }
}

/// A protocol error: the `error` of a response.
///
/// `data` is typed by the code: see [`ErrorData`]. It is kept as received, so
/// that a forwarded error is relayed unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, thiserror::Error)]
#[error("{code}: {message}")]
pub struct Error {
    /// The stable code.
    pub code: ErrorCode,
    /// What happened, for people. Programs must not depend on its text.
    pub message: String,
    /// More about the error; its shape depends on the code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl Error {
    /// An error without `data`.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    /// An error whose code and `data` come from `data`.
    #[must_use]
    pub fn with_data<D: ErrorData>(message: impl Into<String>, data: &D) -> Self {
        Self {
            // The data types are structs of numbers and strings, which always
            // serialise.
            data: serde_json::to_value(data).ok(),
            ..Self::new(D::CODE, message)
        }
    }

    /// The `data` as `D`, if the code is `D`'s and the data has its shape.
    #[must_use]
    pub fn data_as<D: ErrorData>(&self) -> Option<D> {
        if self.code != D::CODE {
            return None;
        }
        D::deserialize(self.data.as_ref()?).ok()
    }
}

/// The typed `data` of one error code.
pub trait ErrorData: Serialize + DeserializeOwned {
    /// The code this data belongs to.
    const CODE: ErrorCode;
}

/// The `data` of `conflict`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConflictData {
    /// The object's current revision.
    pub rev: u64,
}

impl ErrorData for ConflictData {
    const CODE: ErrorCode = ErrorCode::Conflict;
}

/// The `data` of `unsupported`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnsupportedData {
    /// The required capabilities the receiver does not know.
    pub requires: Vec<Capability>,
}

impl ErrorData for UnsupportedData {
    const CODE: ErrorCode = ErrorCode::Unsupported;
}

/// The `data` of `version_mismatch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VersionMismatchData {
    /// The protocol version of the side that refused.
    pub protocol: ProtocolVersion,
}

impl ErrorData for VersionMismatchData {
    const CODE: ErrorCode = ErrorCode::VersionMismatch;
}

open_enum! {
    /// Which limit of `hello` was exceeded: the name of its field in `limits`.
    pub enum LimitKind {
        /// The size of one frame.
        FrameBytes = "max_frame_bytes",
        /// The nesting depth of a JSON message.
        JsonDepth = "max_json_depth",
        /// The size of one JSON message.
        MessageBytes = "max_message_bytes",
        /// Streams open on one connection.
        Streams = "max_streams",
        /// Subscriptions on one connection.
        Subscriptions = "max_subscriptions",
    }
}

/// The `data` of `limit_exceeded`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LimitData {
    /// The limit that was exceeded.
    pub limit: LimitKind,
    /// The largest value allowed.
    pub max: u64,
}

impl ErrorData for LimitData {
    const CODE: ErrorCode = ErrorCode::LimitExceeded;
}
