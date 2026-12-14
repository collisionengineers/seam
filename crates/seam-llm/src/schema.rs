//! Exported JSON Schemas for every public wire type of `seam-llm`.
//!
//! `10/P6` (`xtask schema`, issue #14) picks up this list when generating
//! `docs/reference/` files.

use schemars::transform::transform_subschemas;
use schemars::{JsonSchema, Schema, schema_for};
use serde_json::Value;

use crate::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, Message, Metadata, ModelRef, ProviderData, RawJson, Request,
    Role, StopReason, StreamEvent, SystemSection, TextBlock, Thinking, ThinkingBlock, ToolChoice,
    ToolResultBlock, ToolSpec, ToolUseBlock, Usage,
};

/// Adds explicit `maximum` bounds matching Rust's unsigned integer types
/// (`uint32` -> `u32::MAX`, `uint64` -> `u64::MAX`) to a schema and all of its
/// subschemas so JSON Schema validators match the serde decoder's exact bounds.
pub(crate) fn bound_unsigned_integers(schema: &mut Schema) {
    if let Some(format) = schema.get("format").and_then(Value::as_str) {
        match format {
            "uint32" => {
                schema.insert("minimum".to_owned(), Value::from(0u32));
                schema.insert("maximum".to_owned(), Value::from(u32::MAX));
            }
            "uint64" => {
                schema.insert("minimum".to_owned(), Value::from(0u64));
                schema.insert("maximum".to_owned(), Value::from(u64::MAX));
            }
            _ => {}
        }
    }
    transform_subschemas(&mut bound_unsigned_integers, schema);
}

/// Appends the open catch-all branch to a `"kind"`-tagged `oneOf` schema so any
/// object whose `"kind"` is a string outside `known` validates, while malformed
/// objects with a known `"kind"` remain subject to their known variant.
pub(crate) fn append_open_kind_branch(schema: &mut Schema, known: &[&str]) {
    if let Some(branches) = schema.get_mut("oneOf").and_then(Value::as_array_mut) {
        branches.push(serde_json::json!({
            "type": "object",
            "description": "A kind this build does not know, kept verbatim as received.",
            "properties": {
                "kind": {
                    "type": "string",
                    "not": { "enum": known }
                }
            },
            "required": ["kind"]
        }));
    }
}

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
///
/// `Usage` and `RawJson` are exported as `llm_usage` (`LlmUsage`) and
/// `llm_raw_json` (`LlmRawJson`) so their schema names cannot collide with
/// `seam-proto` when `10/P6` merges crate schemas.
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
        entry::<Usage>("llm_usage"),
        entry::<Cost>("cost"),
        entry::<ApiError>("api_error"),
        entry::<ApiErrorCode>("api_error_code"),
        entry::<RawJson>("llm_raw_json"),
    ]
}
