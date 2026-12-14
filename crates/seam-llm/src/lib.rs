//! The model layer of Seam (`plans/areas/15-models.md`).
//!
//! Package `15/L1` provides the provider-independent wire types: `Request`,
//! `Message`, `Block`, `StreamEvent`, `Usage`, `Cost`, `StopReason`, `Done`,
//! `ApiError`, `ModelRef`, `FamilyId` and `RawJson`, together with their serde
//! implementations and JSON Schema exports. Every public wire type derives or
//! implements `serde` and `schemars::JsonSchema`, and [`schemas`] lists them
//! for `10/P6` (`xtask schema`) to export.
//!
//! Package `15/L2` adds what a model stream is ([`Provider`],
//! [`ResponseStream`]) and the fake provider that plays scripted conversations
//! through it ([`faux`]), for tests that need no network and no runtime. The
//! HTTP transport, the real wire families, the registry, usage and cost
//! calculation and the scheduler arrive with packages L3 to L25.

mod error;
pub mod faux;
mod message;
mod model;
mod open_enum;
mod provider;
mod raw;
mod request;
mod schema;
mod stream;
mod usage;

pub use error::{ApiError, ApiErrorCode, UnknownApiErrorCode};
pub use message::{
    Block, ImageBlock, ImageDetail, Lineage, MAX_BLOCK_DEPTH, Message, ProviderData, Role,
    TextBlock, ThinkingBlock, ToolResultBlock, ToolUseBlock, UnknownBlock, UnknownImageDetail,
};
pub use model::{FamilyId, ModelRef, UnknownFamilyId};
pub use provider::{BoxFuture, BoxStream, Collected, Provider, ResponseStream, ResponseStreamExt};
pub use raw::{Provenance, RawJson};
pub use request::{
    CacheBreakpoints, CachePolicy, CacheTtl, Metadata, Request, SystemSection, Thinking,
    ToolChoice, ToolSpec, UnknownCacheTtl,
};
pub use schema::{ExportedSchema, schemas};
pub use stream::{Done, StopReason, StreamEvent, UnknownStopReason, UnknownStreamEvent};
pub use usage::{Cost, Usage};
