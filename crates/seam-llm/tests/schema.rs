//! Schema export checks (`plans/areas/15-models.md`, L1 "Done when"): every
//! public wire type exports a documented JSON Schema whose properties, required
//! fields, tags and enum constants match what serde writes.

use std::collections::BTreeSet;

use schemars::{JsonSchema, schema_for};
use seam_llm::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, Message, Metadata, ModelRef, ProviderData, RawJson, Request,
    Role, StopReason, StreamEvent, SystemSection, TextBlock, Thinking, ThinkingBlock, ToolChoice,
    ToolResultBlock, ToolSpec, ToolUseBlock, Usage, schemas,
};
use serde_json::Value;

/// A description is reference text for any client; Rust examples and tests do
/// not belong in it.
fn no_code_blocks(schema: &Value) {
    match schema {
        Value::Object(map) => {
            if let Some(text) = map.get("description").and_then(Value::as_str) {
                assert!(
                    !text.contains("```") && !text.contains("~~~"),
                    "a code block in a description: {text}"
                );
            }
            map.values().for_each(no_code_blocks);
        }
        Value::Array(list) => list.iter().for_each(no_code_blocks),
        _ => {}
    }
}

/// The schema of a wire type: documented, and without code blocks anywhere in
/// it, the types it refers to included.
fn schema<T: JsonSchema>() -> Value {
    let schema = schema_for!(T).to_value();
    no_code_blocks(&schema);
    assert!(
        schema["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty()),
        "no description: {schema}"
    );
    schema
}

/// An object schema with exactly these properties, each documented or a
/// reference to a documented type, and these of them required.
fn object<T: JsonSchema>(properties: &[&str], required: &[&str]) {
    let schema = schema::<T>();
    assert_eq!(schema["type"], "object", "{schema}");
    let Some(found) = schema["properties"].as_object() else {
        panic!("no properties: {schema}");
    };
    let mut names: Vec<&str> = found.keys().map(String::as_str).collect();
    let mut expected = properties.to_vec();
    names.sort_unstable();
    expected.sort_unstable();
    assert_eq!(names, expected, "{schema}");
    for (name, property) in found {
        assert!(
            property.get("description").is_some() || property.get("$ref").is_some(),
            "{name} is not documented: {schema}"
        );
    }
    let mut got: Vec<&str> = schema["required"]
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut required = required.to_vec();
    got.sort_unstable();
    required.sort_unstable();
    assert_eq!(got, required, "{schema}");
}

fn all_required<T: JsonSchema>(properties: &[&str]) {
    object::<T>(properties, properties);
}

/// Collects every string a schema names as a `const` or in an `enum`.
fn constants(schema: &Value, found: &mut Vec<String>) {
    match schema {
        Value::Object(map) => {
            if let Some(text) = map.get("const").and_then(Value::as_str) {
                found.push(text.to_owned());
            }
            if let Some(list) = map.get("enum").and_then(Value::as_array) {
                found.extend(list.iter().filter_map(Value::as_str).map(str::to_owned));
            }
            map.values().for_each(|value| constants(value, found));
        }
        Value::Array(list) => list.iter().for_each(|value| constants(value, found)),
        _ => {}
    }
}

/// Collects every `"kind"` `const` from a tagged enum's top-level `oneOf` variants.
fn tagged_kinds(schema: &Value) -> Vec<String> {
    let Some(variants) = schema["oneOf"].as_array() else {
        panic!("no oneOf variants: {schema}");
    };
    variants
        .iter()
        .filter_map(|variant| {
            variant
                .pointer("/properties/kind/const")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}

/// The schema of an open enum names every known value.
fn open_enum_names<T: JsonSchema>(known: &[impl ToString]) {
    let mut found = Vec::new();
    constants(&schema::<T>(), &mut found);
    let known: Vec<String> = known.iter().map(ToString::to_string).collect();
    assert_eq!(found, known);
}

#[test]
fn structs() {
    object::<ModelRef>(&["provider", "id"], &["id"]);
    all_required::<SystemSection>(&["name", "text"]);
    object::<ToolSpec>(
        &["name", "description", "parameters", "strict"],
        &["name", "description", "parameters"],
    );
    object::<CachePolicy>(&["breakpoints", "ttl", "one_off", "key"], &[]);
    object::<Metadata>(&["thread", "turn", "call"], &[]);
    // Metadata.thread inherits ThreadId's pattern from seam-base.
    assert_eq!(
        schema::<Metadata>()["$defs"]["ThreadId"]["pattern"],
        schema_for!(seam_base::ThreadId).to_value()["pattern"]
    );
    object::<Request>(
        &[
            "model",
            "system",
            "messages",
            "tools",
            "tool_choice",
            "thinking",
            "max_tokens",
            "stop",
            "temperature",
            "cache",
            "metadata",
            "stream",
        ],
        &["model", "messages"],
    );
    all_required::<Message>(&["role", "content"]);
    object::<Lineage>(
        &["provider", "model", "account", "prefix"],
        &["provider", "model"],
    );
    object::<ProviderData>(&["lineage", "opaque"], &["lineage"]);
    object::<TextBlock>(&["text", "provider_data"], &["text"]);
    object::<ThinkingBlock>(&["text", "signature", "provider_data"], &["text"]);
    object::<ToolUseBlock>(
        &["id", "name", "input", "provider_data"],
        &["id", "name", "input"],
    );
    object::<ToolResultBlock>(
        &["tool_use_id", "content", "is_error", "provider_data"],
        &["tool_use_id", "content"],
    );
    object::<ImageBlock>(
        &["media", "data", "detail", "provider_data"],
        &["media", "data"],
    );
    object::<Usage>(
        &[
            "input",
            "output",
            "cache_read",
            "cache_write",
            "reasoning",
            "cost",
            "known",
        ],
        &[
            "input",
            "output",
            "cache_read",
            "cache_write",
            "reasoning",
            "known",
        ],
    );
    all_required::<Cost>(&["input", "output", "cache_read", "cache_write", "total"]);
    object::<Done>(&["raw_usage", "stop_raw"], &[]);
    object::<ApiError>(
        &[
            "code",
            "message",
            "status",
            "retryable",
            "retry_after_ms",
            "provider_code",
            "request_id",
            "details",
        ],
        &["code", "message"],
    );
    let raw_schema = schema::<RawJson>();
    assert!(raw_schema.get("type").is_none(), "{raw_schema}");
}

#[test]
fn enums_and_tagged_unions() {
    open_enum_names::<FamilyId>(FamilyId::KNOWN);
    open_enum_names::<ImageDetail>(ImageDetail::KNOWN);
    open_enum_names::<CacheTtl>(CacheTtl::KNOWN);
    open_enum_names::<StopReason>(StopReason::KNOWN);
    open_enum_names::<ApiErrorCode>(ApiErrorCode::KNOWN);

    let mut roles = Vec::new();
    constants(&schema::<Role>(), &mut roles);
    assert_eq!(roles, ["user", "assistant"]);

    let mut thinking = Vec::new();
    constants(&schema::<Thinking>(), &mut thinking);
    assert_eq!(
        thinking,
        ["off", "minimal", "low", "medium", "high", "xhigh", "max"]
    );

    assert_eq!(
        tagged_kinds(&schema::<ToolChoice>()),
        ["auto", "none", "required", "tool"]
    );
    assert_eq!(
        tagged_kinds(&schema::<CacheBreakpoints>()),
        ["none", "system", "system_and_tools", "last_turns"]
    );
    assert_eq!(
        tagged_kinds(&schema::<Block>()),
        ["text", "thinking", "tool_use", "tool_result", "image"]
    );
    assert_eq!(
        tagged_kinds(&schema::<StreamEvent>()),
        [
            "start",
            "text_start",
            "text_delta",
            "text_end",
            "thinking_start",
            "thinking_delta",
            "thinking_signature",
            "thinking_end",
            "tool_use_start",
            "tool_input_delta",
            "tool_use_end",
            "usage",
            "stop",
            "error",
        ]
    );
}

#[test]
fn exported_schema_list_is_complete_unique_and_documented() {
    let exported = schemas();
    let mut names = BTreeSet::new();
    for entry in exported {
        assert!(
            names.insert(entry.name),
            "duplicate exported schema name: {}",
            entry.name
        );
        let value = entry.schema.to_value();
        no_code_blocks(&value);
        assert!(
            value["description"].as_str().is_some_and(|d| !d.is_empty()),
            "{} has no description: {value}",
            entry.name
        );
    }
    for required_name in [
        "model_ref",
        "family_id",
        "request",
        "message",
        "block",
        "stream_event",
        "stop_reason",
        "done",
        "usage",
        "cost",
        "api_error",
        "api_error_code",
    ] {
        assert!(
            names.contains(required_name),
            "missing exported schema {required_name}"
        );
    }
}

/// Checks that every serialized instance of a tagged enum (`Block` or
/// `StreamEvent`) matches its variant in the derived JSON Schema: every written
/// property is declared in the schema and every schema-required property is
/// present.
fn assert_tagged_wire_matches_schema<T: JsonSchema + serde::Serialize>(instances: &[T]) {
    let root = schema::<T>();
    let Some(variants) = root["oneOf"].as_array() else {
        panic!("no oneOf variants: {root}");
    };
    for instance in instances {
        let Ok(wire) = serde_json::to_string(instance) else {
            panic!("failed to serialize instance");
        };
        let Ok(Value::Object(actual)) = serde_json::from_str::<Value>(&wire) else {
            panic!("serialized instance is not a JSON object: {wire}");
        };
        let Some(kind) = actual.get("kind").and_then(Value::as_str) else {
            panic!("missing kind in {wire}");
        };
        let Some(variant) = variants
            .iter()
            .find(|v| v.pointer("/properties/kind/const").and_then(Value::as_str) == Some(kind))
        else {
            panic!("kind {kind:?} missing from schema: {root}");
        };
        fn collect<'a>(
            node: &'a Value,
            allowed: &mut BTreeSet<&'a str>,
            required: &mut BTreeSet<&'a str>,
        ) {
            if let Some(props) = node.get("properties").and_then(Value::as_object) {
                allowed.extend(props.keys().map(String::as_str));
            }
            if let Some(reqs) = node.get("required").and_then(Value::as_array) {
                required.extend(reqs.iter().filter_map(Value::as_str));
            }
        }
        let mut allowed: BTreeSet<&str> = BTreeSet::new();
        let mut required: BTreeSet<&str> = BTreeSet::new();
        collect(variant, &mut allowed, &mut required);
        if let Some(ref_path) = variant.get("$ref").and_then(Value::as_str) {
            let Some(def_name) = ref_path.strip_prefix("#/$defs/") else {
                panic!("unexpected $ref {ref_path:?} in {variant}");
            };
            let Some(def) = root.pointer(&format!("/$defs/{def_name}")) else {
                panic!("missing $defs entry {def_name:?} in {root}");
            };
            collect(def, &mut allowed, &mut required);
        }
        for key in actual.keys() {
            assert!(
                allowed.contains(key.as_str()),
                "serialized property {key:?} not in schema for {kind:?}: {variant}"
            );
        }
        for req in required {
            assert!(
                actual.contains_key(req),
                "schema-required property {req:?} missing from serialized {kind:?}: {wire}"
            );
        }
    }
}

#[test]
fn manual_tagged_serializers_match_derived_schemas() {
    let Ok(raw_obj) = RawJson::from_text(r#"{"a":1}"#.to_owned()) else {
        panic!("valid json");
    };
    let pd = ProviderData {
        lineage: Lineage {
            provider: "anthropic".into(),
            model: "claude-sonnet-4-5".into(),
            account: Some("acct".into()),
            prefix: Some("p".into()),
        },
        opaque: Some(raw_obj.clone()),
    };

    let blocks = vec![
        Block::text("hi"),
        Block::Text(TextBlock {
            text: "hi".into(),
            provider_data: Some(pd.clone()),
        }),
        Block::thinking("hmm"),
        Block::Thinking(ThinkingBlock {
            text: "hmm".into(),
            signature: Some("sig".into()),
            provider_data: Some(pd.clone()),
        }),
        Block::tool_use("id1", "read", raw_obj.clone()),
        Block::ToolUse(ToolUseBlock {
            id: "id1".into(),
            name: "read".into(),
            input: raw_obj.clone(),
            provider_data: Some(pd.clone()),
        }),
        Block::tool_result("id1", vec![Block::text("ok")], false),
        Block::ToolResult(ToolResultBlock {
            tool_use_id: "id1".into(),
            content: vec![Block::text("ok")],
            is_error: true,
            provider_data: Some(pd.clone()),
        }),
        Block::image("image/png", "AAAA"),
        Block::Image(ImageBlock {
            media: "image/png".into(),
            data: "AAAA".into(),
            detail: Some(ImageDetail::High),
            provider_data: Some(pd.clone()),
        }),
    ];
    assert_tagged_wire_matches_schema(&blocks);

    let events = vec![
        StreamEvent::Start {
            model: ModelRef::alias("m"),
            request_id: None,
        },
        StreamEvent::Start {
            model: ModelRef::new("p", "m"),
            request_id: Some("r".into()),
        },
        StreamEvent::TextStart { index: 0 },
        StreamEvent::TextDelta {
            index: 0,
            delta: "a".into(),
        },
        StreamEvent::TextEnd {
            index: 0,
            provider_data: None,
        },
        StreamEvent::TextEnd {
            index: 0,
            provider_data: Some(pd.clone()),
        },
        StreamEvent::ThinkingStart { index: 0 },
        StreamEvent::ThinkingDelta {
            index: 0,
            delta: "a".into(),
        },
        StreamEvent::ThinkingSignature {
            index: 0,
            delta: "s".into(),
        },
        StreamEvent::ThinkingEnd {
            index: 0,
            provider_data: Some(pd.clone()),
        },
        StreamEvent::ToolUseStart {
            index: 0,
            id: "c".into(),
            name: "n".into(),
        },
        StreamEvent::ToolInputDelta {
            index: 0,
            delta: "{".into(),
        },
        StreamEvent::ToolUseEnd {
            index: 0,
            provider_data: Some(pd),
        },
        StreamEvent::Usage(Usage::default()),
        StreamEvent::Usage(Usage {
            cost: Some(Cost::default()),
            known: true,
            ..Usage::default()
        }),
        StreamEvent::Stop {
            reason: StopReason::EndTurn,
        },
        StreamEvent::Error(ApiError::server("err")),
        StreamEvent::Error(
            ApiError::rate_limited("slow")
                .with_status(429)
                .with_retry_after_ms(500)
                .with_provider_code("rate_limit")
                .with_request_id("req")
                .with_details(raw_obj),
        ),
    ];
    assert_tagged_wire_matches_schema(&events);
}
