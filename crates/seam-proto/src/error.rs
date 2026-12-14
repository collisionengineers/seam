//! The protocol error: a stable code, a message for people and typed `data`
//! (`plans/areas/10-protocol.md`, "Messages", rule 3).
//!
//! The test below is here and not on [`Error`], whose documentation is its
//! schema's description. The fields are private, so `conflict` without its
//! revision cannot be written down:
//!
//! ```compile_fail
//! use seam_proto::{Error, ErrorCode};
//! let error = Error { code: ErrorCode::Conflict, message: String::new(), data: None };
//! ```

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::RawJson;
use crate::hello::{Capability, ProtocolVersion};
use crate::open_enum::open_enum;

open_enum! {
    /// The stable code of a protocol error or of a reason to close a connection.
    pub enum ErrorCode, unknown UnknownErrorCode {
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
        /// A mesh retry with a verifiable age arrived after the receiver's
        /// deduplication window. The original outcome is unknown.
        DedupeWindowExpired = "dedupe_window_expired",
        /// A limit stated in `hello` was exceeded. The connection stays.
        LimitExceeded = "limit_exceeded",
        /// A local queue is full. Retry after the writer makes progress.
        WouldBlock = "would_block",
        /// A person holds the pane's input lease.
        InputLeased = "input_leased",
        /// The budget does not allow the request.
        BudgetExceeded = "budget_exceeded",
        /// An index is being rebuilt and cannot answer yet.
        Rebuilding = "rebuilding",
        /// Writing the journal failed: the node takes no changes until it has
        /// been restarted.
        StoreFault = "store_fault",
        /// Whether an effect outside the node happened is not known.
        OutcomeUnknown = "outcome_unknown",
        /// The node failed in a way that is not the caller's doing.
        Internal = "internal",
    }
}

/// A protocol error: the `error` of a response.
///
/// `data` is typed by the code: see [`ErrorData`]. A code that has such a type
/// is built only from it, with [`Error::with_data`]; every other code has a
/// constructor of its own name.
///
/// Decoding takes whatever a peer sent, and encoding it again gives `data` byte
/// for byte, `null` and absence kept apart. Other fields this build does not
/// know are dropped. See [`RawJson`] for how it must be decoded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, thiserror::Error)]
#[error("{code}: {message}")]
pub struct Error {
    /// The stable code.
    code: ErrorCode,
    /// What happened, for people. Programs must not depend on its text.
    message: String,
    /// More about the error; its shape depends on the code.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    data: Option<RawJson>,
}

/// A field that is there, `null` included. `Option` alone would read `null` as
/// absent.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<RawJson>, D::Error> {
    RawJson::deserialize(deserializer).map(Some)
}

/// One constructor for each code that has no `data`.
macro_rules! without_data {
    ($($name:ident = $code:ident,)+) => {
        impl Error {
            $(
                #[doc = concat!("The error [`ErrorCode::", stringify!($code), "`].")]
                #[must_use]
                pub fn $name(message: impl Into<String>) -> Self {
                    Self {
                        code: ErrorCode::$code,
                        message: message.into(),
                        data: None,
                    }
                }
            )+
        }
    };
}

without_data! {
    protocol_error = ProtocolError,
    stalled = Stalled,
    invalid_params = InvalidParams,
    method_not_found = MethodNotFound,
    permission_denied = PermissionDenied,
    not_found = NotFound,
    key_reused = KeyReused,
    would_block = WouldBlock,
    dedupe_window_expired = DedupeWindowExpired,
    input_leased = InputLeased,
    budget_exceeded = BudgetExceeded,
    rebuilding = Rebuilding,
    store_fault = StoreFault,
    outcome_unknown = OutcomeUnknown,
    internal = Internal,
}

impl Error {
    /// An error whose code and `data` come from `data`.
    ///
    /// # Errors
    ///
    /// An [`ErrorCode::Internal`] error that says why, if `data` cannot be
    /// encoded. The error that was asked for is not built without it.
    pub fn with_data<D: ErrorData>(message: impl Into<String>, data: &D) -> Result<Self, Self> {
        let data = RawJson::encode(data).map_err(|why| {
            Self::internal(format!("cannot encode the data of {}: {why}", D::CODE))
        })?;
        Ok(Self {
            code: D::CODE,
            message: message.into(),
            data: Some(data),
        })
    }

    /// The stable code.
    #[must_use]
    pub fn code(&self) -> &ErrorCode {
        &self.code
    }

    /// What happened, for people.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The `data` as it travels.
    #[must_use]
    pub fn data(&self) -> Option<&RawJson> {
        self.data.as_ref()
    }

    /// The `data` as `D`, if the code is `D`'s and the data has its shape.
    #[must_use]
    pub fn data_as<D: ErrorData>(&self) -> Option<D> {
        if self.code != D::CODE {
            return None;
        }
        serde_json::from_str(self.data.as_ref()?.get()).ok()
    }
}

mod sealed {
    pub trait Sealed {}
}

/// The typed `data` of one error code. Only this crate implements it: a code and
/// the shape of its data are part of the protocol.
pub trait ErrorData: sealed::Sealed + Serialize + DeserializeOwned {
    /// The code this data belongs to.
    const CODE: ErrorCode;
}

macro_rules! error_data {
    ($data:ident = $code:ident) => {
        impl sealed::Sealed for $data {}

        impl ErrorData for $data {
            const CODE: ErrorCode = ErrorCode::$code;
        }
    };
}

/// The `data` of `conflict`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConflictData {
    /// The object whose revision failed the comparison.
    pub object: String,
    /// The object's current revision.
    pub rev: u64,
}

error_data!(ConflictData = Conflict);

/// The `data` of `unsupported`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnsupportedData {
    /// A prefix of the unknown requirements. The encoded list contents are
    /// bounded to 142 bytes, so this may be empty even on a rejection.
    pub requires: Vec<Capability>,
}

error_data!(UnsupportedData = Unsupported);

/// The `data` of `version_mismatch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VersionMismatchData {
    /// The protocol version of the side that refused.
    pub protocol: ProtocolVersion,
}

error_data!(VersionMismatchData = VersionMismatch);

open_enum! {
    /// Which limit of `hello` was exceeded: the name of its field in `limits`.
    pub enum LimitKind, unknown UnknownLimitKind {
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
        /// Requests awaiting a response in one direction.
        Requests = "max_requests",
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

error_data!(LimitData = LimitExceeded);

#[cfg(test)]
mod tests {
    use serde::Serializer;

    use super::*;

    /// Data that cannot be written.
    #[derive(Debug, Deserialize)]
    struct Broken;

    impl Serialize for Broken {
        fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom("broken on purpose"))
        }
    }

    error_data!(Broken = Conflict);

    #[test]
    fn data_that_cannot_be_encoded_is_reported_and_not_dropped() {
        let Err(failure) = Error::with_data("the task changed", &Broken) else {
            panic!("built a conflict without its data");
        };
        assert_eq!(failure.code(), &ErrorCode::Internal);
        assert!(
            failure.message().contains("conflict")
                && failure.message().contains("broken on purpose"),
            "{failure}"
        );
    }
}
