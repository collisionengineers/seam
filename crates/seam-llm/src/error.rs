//! Model-layer errors: taxonomy and retry hints (`plans/areas/15-models.md`).
//!
//! The test below is here and not on [`ApiErrorCode`], whose documentation is
//! its schema's description. The payload of an unknown code is private, so
//! nobody can forge a known spelling inside `Unknown`:
//!
//! ```compile_fail
//! use seam_llm::{ApiErrorCode, UnknownApiErrorCode};
//! let code = ApiErrorCode::Unknown(UnknownApiErrorCode("rate_limited".to_owned()));
//! ```

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::RawJson;
use crate::open_enum::open_enum;

open_enum! {
    /// The stable classification of a model API error.
    pub enum ApiErrorCode, unknown UnknownApiErrorCode {
        /// The provider rate-limited the account or request (for example HTTP 429).
        RateLimited = "rate_limited",
        /// The provider reported temporary overload (for example `overloaded_error` or HTTP 529).
        Overloaded = "overloaded",
        /// Authentication failed: missing, invalid or revoked credentials (HTTP 401).
        Authentication = "authentication",
        /// The account is not entitled to this route, model or feature (HTTP 403).
        PermissionDenied = "permission_denied",
        /// The requested model, alias, deployment or endpoint does not exist (HTTP 404).
        NotFound = "not_found",
        /// The request was rejected before or by the provider (bad parameters, unmapped thinking level, unsupported image input).
        InvalidRequest = "invalid_request",
        /// The request exceeded the model's context window.
        ContextOverflow = "context_overflow",
        /// The provider timed out (HTTP 408) or the request deadline expired.
        Timeout = "timeout",
        /// The provider returned a conflict (HTTP 409).
        Conflict = "conflict",
        /// The provider returned an upstream server failure (HTTP 5xx).
        Server = "server",
        /// Transport, connection or mid-stream failure before a terminal event.
        Transport = "transport",
        /// The provider response or stream could not be decoded.
        Decode = "decode",
        /// The budget reservation for this attempt was refused before any byte was sent.
        BudgetExceeded = "budget_exceeded",
        /// The request was cancelled by the caller.
        Cancelled = "cancelled",
    }
}

/// An error returned by a model provider, wire family, transport or scheduler.
///
/// `details` is carried as raw JSON, keeping `null` and absence distinct and
/// preserving the exact JSON bytes on round trips. Unknown fields sent by newer
/// versions are ignored.
///
/// Integers on this wire are written without a fraction or an exponent (`1`, not `1.0` or `1e0`); a value spelt otherwise is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, thiserror::Error)]
#[schemars(transform = crate::schema::bound_unsigned_integers)]
#[error("{code}: {message}")]
#[serde(remote = "Self")]
pub struct ApiError {
    /// The stable error classification.
    pub code: ApiErrorCode,
    /// What happened, for people. Programs must not depend on its wording.
    pub message: String,
    /// HTTP status code returned by the provider, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Whether retrying the request is permitted by the error taxonomy and provider headers.
    #[serde(default)]
    pub retryable: bool,
    /// Provider-supplied delay before retrying, in milliseconds (from `retry-after-ms` or `retry-after`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<u64>,
    /// The provider's own error type or code string (for example `overloaded_error`), if reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_code: Option<String>,
    /// The provider's request identifier, if reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Additional structured error payload from the provider, kept byte-for-byte.
    #[serde(
        default,
        deserialize_with = "crate::raw::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub details: Option<RawJson>,
}

impl ApiError {
    /// Creates an error with `code` and `message`, defaulting `retryable` to `false`.
    #[must_use]
    pub fn new(code: ApiErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            status: None,
            retryable: false,
            retry_after_ms: None,
            provider_code: None,
            request_id: None,
            details: None,
        }
    }

    /// A [`ApiErrorCode::RateLimited`] error, marked retryable by default.
    #[must_use]
    pub fn rate_limited(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::RateLimited, message).with_retryable(true)
    }

    /// An [`ApiErrorCode::Overloaded`] error, marked retryable by default.
    #[must_use]
    pub fn overloaded(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Overloaded, message).with_retryable(true)
    }

    /// An [`ApiErrorCode::Authentication`] error.
    #[must_use]
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Authentication, message)
    }

    /// A [`ApiErrorCode::PermissionDenied`] error.
    #[must_use]
    pub fn permission_denied(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::PermissionDenied, message)
    }

    /// A [`ApiErrorCode::NotFound`] error.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::NotFound, message)
    }

    /// An [`ApiErrorCode::InvalidRequest`] error.
    #[must_use]
    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::InvalidRequest, message)
    }

    /// A [`ApiErrorCode::ContextOverflow`] error.
    #[must_use]
    pub fn context_overflow(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::ContextOverflow, message)
    }

    /// A [`ApiErrorCode::Timeout`] error, marked retryable by default.
    #[must_use]
    pub fn timeout(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Timeout, message).with_retryable(true)
    }

    /// A [`ApiErrorCode::Conflict`] error, marked retryable by default.
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Conflict, message).with_retryable(true)
    }

    /// A [`ApiErrorCode::Server`] error, marked retryable by default.
    #[must_use]
    pub fn server(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Server, message).with_retryable(true)
    }

    /// A [`ApiErrorCode::Transport`] error, marked retryable by default.
    #[must_use]
    pub fn transport(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Transport, message).with_retryable(true)
    }

    /// A [`ApiErrorCode::Decode`] error.
    #[must_use]
    pub fn decode(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Decode, message)
    }

    /// A [`ApiErrorCode::BudgetExceeded`] error.
    #[must_use]
    pub fn budget_exceeded(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::BudgetExceeded, message)
    }

    /// A [`ApiErrorCode::Cancelled`] error.
    #[must_use]
    pub fn cancelled(message: impl Into<String>) -> Self {
        Self::new(ApiErrorCode::Cancelled, message)
    }

    /// Attaches an HTTP status code.
    #[must_use]
    pub const fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets whether this error may be retried.
    #[must_use]
    pub const fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    /// Attaches a provider-supplied retry delay in milliseconds.
    #[must_use]
    pub const fn with_retry_after_ms(mut self, retry_after_ms: u64) -> Self {
        self.retry_after_ms = Some(retry_after_ms);
        self
    }

    /// Attaches the provider's own error code or type string.
    #[must_use]
    pub fn with_provider_code(mut self, provider_code: impl Into<String>) -> Self {
        self.provider_code = Some(provider_code.into());
        self
    }

    /// Attaches the provider's request identifier.
    #[must_use]
    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    /// Attaches raw provider error details.
    #[must_use]
    pub fn with_details(mut self, details: RawJson) -> Self {
        self.details = Some(details);
        self
    }
}

crate::raw::object_only!(ApiError);
