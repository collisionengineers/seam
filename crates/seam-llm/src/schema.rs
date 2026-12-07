//! Exported JSON Schemas for every public wire type of `seam-llm`.
//!
//! `10/P6` (`xtask schema`, issue #14) picks up this list when generating
//! `docs/reference/` files.

use schemars::{JsonSchema, Schema, schema_for};

use crate::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, Message, Metadata, ModelRef, ProviderData, RawJson, Request,
    Role, StopReason, StreamEvent, SystemSection, TextBlock, Thinking, ThinkingBlock, ToolChoice,
    ToolResultBlock, ToolSpec, ToolUseBlock, Usage,
};

/// One named JSON Schema exported by `seam-llm`.
#[derive(Debug, Clone)]
pub struct ExportedSchema {
    /// Stable file/reference name (`snake_case`) for this schema.
    pub name: &'static str,
    /// The generated JSON Schema document.
    pub schema: Schema,
}

fn entry<T: JsonSchema>(name: &'static str) -> ExportedSchema {
    ExportedSchema {
        name,
        schema: schema_for!(T),
    }
}

/// Returns the JSON Schema for every public wire type in `seam-llm`.
#[must_use]
pub fn schemas() -> Vec<ExportedSchema> {
    vec![
        entry::<ModelRef>("model_ref"),
        entry::<FamilyId>("family_id"),
        entry::<Request>("request"),
        entry::<SystemSection>("system_section"),
        entry::<ToolSpec>("tool_spec"),
        entry::<ToolChoice>("tool_choice"),
        entry::<Thinking>("thinking"),
        entry::<CachePolicy>("cache_policy"),
        entry::<CacheBreakpoints>("cache_breakpoints"),
        entry::<CacheTtl>("cache_ttl"),
        entry::<Metadata>("metadata"),
        entry::<Message>("message"),
        entry::<Role>("role"),
        entry::<Block>("block"),
        entry::<TextBlock>("text_block"),
        entry::<ThinkingBlock>("thinking_block"),
        entry::<ToolUseBlock>("tool_use_block"),
        entry::<ToolResultBlock>("tool_result_block"),
        entry::<ImageBlock>("image_block"),
        entry::<ImageDetail>("image_detail"),
        entry::<Lineage>("lineage"),
        entry::<ProviderData>("provider_data"),
        entry::<StreamEvent>("stream_event"),
        entry::<StopReason>("stop_reason"),
        entry::<Done>("done"),
        entry::<Usage>("usage"),
        entry::<Cost>("cost"),
        entry::<ApiError>("api_error"),
        entry::<ApiErrorCode>("api_error_code"),
        entry::<RawJson>("raw_json"),
    ]
}
