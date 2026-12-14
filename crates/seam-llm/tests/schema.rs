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
            "requires",
            "stream",
        ],
        &["model", "messages"],
    );
    all_required::<Message>(&["role", "content"]);
    all_required::<Lineage>(&["family", "provider", "model", "account", "prefix"]);
    object::<ProviderData>(&["lineage", "opaque"], &["lineage"]);
    object::<TextBlock>(&["text", "provider_data"], &["text"]);
    object::<ThinkingBlock>(&["text", "signature", "provider_data"], &["text"]);
    object::<ToolUseBlock>(
        &["id", "name", "input", "provider_data"],
        &["id", "name", "input"],
    );
    object::<ToolResultBlock>(
        &[
            "tool_use_id",
            "name",
            "content",
            "is_error",
            "provider_data",
        ],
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

/// The public items of `lib.rs` that are not wire types with a schema of their
/// own: the schema list itself, the nesting constant, the payload types of
/// unknown values, which are part of the schema of the type that holds them, and
/// the stream traits of the fake provider's package (L2), which are Rust
/// interfaces and travel on no wire.
const NOT_WIRE_TYPES: &[&str] = &[
    "ExportedSchema",
    "schemas",
    "MAX_BLOCK_DEPTH",
    "BoxFuture",
    "BoxStream",
    "Collected",
    "Provider",
    "ResponseStream",
    "ResponseStreamExt",
    "Provenance",
    "UnknownApiErrorCode",
    "UnknownBlock",
    "UnknownCacheTtl",
    "UnknownFamilyId",
    "UnknownImageDetail",
    "UnknownStopReason",
    "UnknownStreamEvent",
];

/// The names a public type is exported under: `snake_case` of its own name,
/// except for the two that would collide with `seam-proto` in one `$defs`.
fn export_name(type_name: &str) -> String {
    match type_name {
        "Usage" => "llm_usage".to_owned(),
        "RawJson" => "llm_raw_json".to_owned(),
        other => {
            let mut name = String::new();
            for (index, letter) in other.chars().enumerate() {
                if letter.is_uppercase() && index > 0 {
                    name.push('_');
                }
                name.extend(letter.to_lowercase());
            }
            name
        }
    }
}

/// R1: every public wire type of the crate is in `schemas()`, and the list holds
/// nothing else. The inventory comes from the `pub use` items of `lib.rs`.
#[test]
fn exported_schema_list_is_the_complete_public_inventory() {
    let lib = include_str!("../src/lib.rs");
    let mut public: BTreeSet<String> = BTreeSet::new();
    for item in lib.split("pub use ").skip(1) {
        let item = item.split(';').next().unwrap_or_default();
        let names = item.split_once('{').map_or(item, |(_, rest)| rest);
        for name in names.split([',', '{', '}', ':']) {
            let name = name.trim();
            if !name.is_empty()
                && !name.contains(char::is_whitespace)
                && name.chars().next().is_some_and(char::is_alphabetic)
                && !NOT_WIRE_TYPES.contains(&name)
                && !matches!(
                    name,
                    "error"
                        | "faux"
                        | "message"
                        | "model"
                        | "provider"
                        | "raw"
                        | "request"
                        | "schema"
                        | "stream"
                        | "usage"
                )
            {
                public.insert(name.to_owned());
            }
        }
    }
    assert!(public.len() >= 25, "the inventory was not read: {public:?}");
    let exported: BTreeSet<String> = schemas().iter().map(|e| e.name.to_owned()).collect();
    let expected: BTreeSet<String> = public.iter().map(|name| export_name(name)).collect();
    assert_eq!(
        expected.difference(&exported).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "public wire types missing from schemas()"
    );
    assert_eq!(
        exported.difference(&expected).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "schemas() lists names that are not public types"
    );
    // Each entry is the schema of the type its name says: its title is the
    // type's own name, or the collision-free name of the two renamed.
    for entry in schemas() {
        let value = entry.schema.to_value();
        let title = value["title"].as_str().unwrap_or_default();
        let type_name = public
            .iter()
            .find(|name| export_name(name) == entry.name)
            .map(String::as_str)
            .unwrap_or_default();
        let wanted = match type_name {
            "Usage" => "LlmUsage",
            "RawJson" => "LlmRawJson",
            other => other,
        };
        assert_eq!(
            title, wanted,
            "{} exports another type's schema",
            entry.name
        );
    }
}

#[test]
fn exported_schema_names_are_unique_documented_and_cannot_collide() {
    let mut names = BTreeSet::new();
    for entry in schemas() {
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
        // R6: the names `seam-proto` uses never appear in this crate's schemas.
        for taken in ["Usage", "RawJson"] {
            assert_ne!(value["title"], taken, "{}", entry.name);
            assert!(
                value.pointer(&format!("/$defs/{taken}")).is_none(),
                "{} defines {taken}",
                entry.name
            );
        }
    }
}

/// R5: a description is documentation of the wire format. It has no rustdoc
/// link syntax, no Rust path and no name of a Rust function.
#[test]
fn descriptions_say_nothing_of_rust() {
    fn walk(path: &str, value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(text) = map.get("description").and_then(Value::as_str) {
                    for bad in [
                        "[`",
                        "](",
                        "from_wire",
                        "as_str",
                        "crate::",
                        "::",
                        "rustdoc",
                        "Block::",
                        "Option<",
                        "Vec<",
                        "fn ",
                    ] {
                        if text.contains(bad) {
                            found.push(format!("{path}: {bad:?} in {text:?}"));
                        }
                    }
                }
                for (key, child) in map {
                    walk(&format!("{path}/{key}"), child, found);
                }
            }
            Value::Array(list) => {
                for (index, child) in list.iter().enumerate() {
                    walk(&format!("{path}/{index}"), child, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for entry in schemas() {
        walk(entry.name, &entry.schema.to_value(), &mut found);
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A small validator for the parts of JSON Schema this crate's schemas use,
/// so the exported schema and the decoder can be asked the same question.
fn accepts(root: &Value, schema: &Value, instance: &Value) -> bool {
    // Draft 2020-12: a `$ref` applies together with its sibling keywords.
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let target = if reference == "#" {
            Some(root)
        } else {
            reference
                .strip_prefix("#/$defs/")
                .and_then(|n| root.pointer(&format!("/$defs/{n}")))
        };
        let Some(target) = target else {
            panic!("unresolved {reference}");
        };
        if !accepts(root, target, instance) {
            return false;
        }
    }
    if schema.as_bool() == Some(true) {
        return true;
    }
    if let Some(branches) = schema.get("oneOf").and_then(Value::as_array) {
        let n = branches
            .iter()
            .filter(|b| accepts(root, b, instance))
            .count();
        if n != 1 {
            return false;
        }
    }
    if let Some(branches) = schema.get("anyOf").and_then(Value::as_array)
        && !branches.iter().any(|b| accepts(root, b, instance))
    {
        return false;
    }
    if let Some(constant) = schema.get("const")
        && constant != instance
    {
        return false;
    }
    if let Some(list) = schema.get("enum").and_then(Value::as_array)
        && !list.contains(instance)
    {
        return false;
    }
    if let Some(not) = schema.get("not")
        && accepts(root, not, instance)
    {
        return false;
    }
    if let Some(types) = schema.get("type") {
        let names: Vec<&str> = match types {
            Value::String(one) => vec![one.as_str()],
            Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        let matches_type = |name: &&str| match *name {
            "object" => instance.is_object(),
            "array" => instance.is_array(),
            "string" => instance.is_string(),
            "boolean" => instance.is_boolean(),
            "null" => instance.is_null(),
            // As JSON Schema says: `1.0` is an integer. The decoder does not
            // take it (a named exception, see `named_exceptions`).
            "integer" => {
                instance.as_u64().is_some()
                    || instance.as_i64().is_some()
                    || instance
                        .as_f64()
                        .is_some_and(|n| n.is_finite() && n.fract() == 0.0)
            }
            "number" => instance.is_number(),
            _ => true,
        };
        if !names.iter().any(matches_type) {
            return false;
        }
    }
    if let Some(number) = instance.as_u64()
        && schema
            .get("maximum")
            .and_then(Value::as_u64)
            .is_some_and(|max| number > max)
    {
        return false;
    }
    if instance.as_u64().is_none()
        && instance.as_i64().is_none()
        && let (Some(number), Some(max)) = (
            instance.as_f64(),
            schema.get("maximum").and_then(Value::as_u64),
        )
    {
        // A number past `u64` reads as a float. `u64::MAX` is not exact as one:
        // it is the float `2^64`, so reaching it already is past the maximum.
        #[allow(clippy::cast_precision_loss)]
        let limit = max as f64;
        if number > limit || (max == u64::MAX && number >= limit) {
            return false;
        }
    }
    if instance.as_i64().is_some_and(|n| n < 0)
        && schema.get("minimum").and_then(Value::as_i64) == Some(0)
    {
        return false;
    }
    if let (Some(object), Some(false)) = (
        instance.as_object(),
        schema.get("additionalProperties").and_then(Value::as_bool),
    ) {
        let declared = schema.get("properties").and_then(Value::as_object);
        if object
            .keys()
            .any(|key| declared.is_none_or(|properties| !properties.contains_key(key)))
        {
            return false;
        }
    }
    if let (Some(list), Some(max)) = (
        instance.as_array(),
        schema.get("maxItems").and_then(Value::as_u64),
    ) && list.len() as u64 > max
    {
        return false;
    }
    if let Some(object) = instance.as_object() {
        if let Some(required) = schema.get("required").and_then(Value::as_array)
            && !required
                .iter()
                .filter_map(Value::as_str)
                .all(|k| object.contains_key(k))
        {
            return false;
        }
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (key, value) in object {
                if let Some(property) = properties.get(key)
                    && !accepts(root, property, value)
                {
                    return false;
                }
            }
        }
    }
    if let (Some(items), Some(list)) = (schema.get("items"), instance.as_array())
        && !list.iter().all(|item| accepts(root, items, item))
    {
        return false;
    }
    if let Some(condition) = schema.get("if")
        && accepts(root, condition, instance)
        && let Some(then) = schema.get("then")
        && !accepts(root, then, instance)
    {
        return false;
    }
    true
}

fn exported(name: &str) -> Value {
    let Some(entry) = schemas().into_iter().find(|e| e.name == name) else {
        panic!("no exported schema {name}");
    };
    entry.schema.to_value()
}

/// R1: for each type, the decoder and the exported schema give the same answer
/// on the same instance: known and valid, unknown (kept or refused), known and
/// malformed.
fn same_answer<T: serde::de::DeserializeOwned>(schema_name: &str, instance: &str, expect: bool) {
    let root = exported(schema_name);
    let value: Value = match serde_json::from_str(instance) {
        Ok(value) => value,
        Err(error) => panic!("{error}: {instance}"),
    };
    let decoded = serde_json::from_str::<T>(instance).is_ok();
    let validated = accepts(&root, &root, &value);
    assert_eq!(decoded, expect, "decoder, {schema_name}: {instance}");
    assert_eq!(validated, expect, "schema, {schema_name}: {instance}");
}

#[test]
fn schema_and_decoder_agree_on_unknown_kinds() {
    // Open tagged unions keep an unknown kind: both accept it.
    for instance in [
        r#"{"kind":"audio","media":"audio/opus"}"#,
        r#"{"kind":"redacted_thinking","data":"AA=="}"#,
        r#"{"kind":"TEXT","text":"x"}"#,
    ] {
        same_answer::<Block>("block", instance, true);
    }
    for instance in [
        r#"{"kind":"citation_delta","index":0}"#,
        r#"{"kind":"future_event"}"#,
    ] {
        same_answer::<StreamEvent>("stream_event", instance, true);
    }
    // A known kind keeps its own requirements: both refuse the malformed one.
    for instance in [
        r#"{"kind":"text"}"#,
        r#"{"kind":"image","media":"image/png"}"#,
        r#"{"kind":"tool_use","id":"i","name":"n"}"#,
        r#"{"kind":"tool_result","tool_use_id":"c"}"#,
        r#"{"kind":"thinking","text":"t","signature":"s"}"#,
        r#"{"kind":"thinking","text":"t","signature":"s","provider_data":{"lineage":{"provider":"p","model":"m"}}}"#,
        r#"{"text":"no kind"}"#,
        r#"{"kind":1}"#,
    ] {
        same_answer::<Block>("block", instance, false);
    }
    for instance in [
        r#"{"kind":"text_delta","index":0}"#,
        r#"{"kind":"stop"}"#,
        r#"{"kind":"usage","input":1}"#,
        r#"{"kind":"error","code":"server"}"#,
    ] {
        same_answer::<StreamEvent>("stream_event", instance, false);
    }
    for instance in [
        r#"{"kind":"text","text":"x"}"#,
        r#"{"kind":"thinking","text":"t"}"#,
        r#"{"kind":"thinking","text":"t","signature":"s","provider_data":{"lineage":{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"}}}"#,
        r#"{"kind":"tool_result","tool_use_id":"c","content":[{"kind":"text","text":"x"}]}"#,
    ] {
        same_answer::<Block>("block", instance, true);
    }
    same_answer::<StreamEvent>("stream_event", r#"{"kind":"stop","reason":"x"}"#, true);
    // Closed tagged unions (request parameters) refuse an unknown kind, in both.
    same_answer::<ToolChoice>("tool_choice", r#"{"kind":"auto"}"#, true);
    same_answer::<ToolChoice>("tool_choice", r#"{"kind":"future"}"#, false);
    same_answer::<ToolChoice>("tool_choice", r#"{"kind":"tool"}"#, false);
    same_answer::<CacheBreakpoints>("cache_breakpoints", r#"{"kind":"system"}"#, true);
    same_answer::<CacheBreakpoints>("cache_breakpoints", r#"{"kind":"future"}"#, false);
    same_answer::<CacheBreakpoints>("cache_breakpoints", r#"{"kind":"last_turns"}"#, false);
    // Closed enums refuse an unknown value; open ones keep it.
    same_answer::<Role>("role", r#""system""#, false);
    same_answer::<Role>("role", r#""user""#, true);
    same_answer::<Thinking>("thinking", r#""extreme""#, false);
    same_answer::<FamilyId>("family_id", r#""future_family""#, true);
    same_answer::<FamilyId>("family_id", r#""faux""#, true);
    same_answer::<FamilyId>("family_id", "1", false);
    same_answer::<StopReason>("stop_reason", r#""new_reason""#, true);
    same_answer::<ApiErrorCode>("api_error_code", r#""new_code""#, true);
    same_answer::<ImageDetail>("image_detail", r#""ultra""#, true);
    same_answer::<CacheTtl>("cache_ttl", r#""24h""#, true);
}

#[test]
fn schema_and_decoder_agree_on_integer_bounds_and_stream() {
    let request = |field: &str, value: &str| {
        format!(r#"{{"model":{{"id":"m"}},"messages":[],"{field}":{value}}}"#)
    };
    for (value, expect) in [
        ("0", true),
        ("18446744073709551615", true),
        ("18446744073709551616", false),
        ("-1", false),
        ("1.5", false),
    ] {
        same_answer::<Request>("request", &request("max_tokens", value), expect);
    }
    same_answer::<Request>("request", &request("stream", "true"), true);
    same_answer::<Request>("request", &request("stream", "false"), false);
    let usage = |value: &str| {
        format!(
            r#"{{"input":{value},"output":0,"cache_read":0,"cache_write":0,"reasoning":0,"known":true}}"#
        )
    };
    for (value, expect) in [
        ("0", true),
        ("18446744073709551615", true),
        ("18446744073709551616", false),
        ("-1", false),
    ] {
        same_answer::<Usage>("llm_usage", &usage(value), expect);
    }
    let error = |field: &str, value: &str| {
        format!(r#"{{"code":"server","message":"m","{field}":{value}}}"#)
    };
    for (field, max, over) in [
        (
            "retry_after_ms",
            "18446744073709551615",
            "18446744073709551616",
        ),
        ("status", "65535", "65536"),
    ] {
        same_answer::<ApiError>("api_error", &error(field, max), true);
        same_answer::<ApiError>("api_error", &error(field, over), false);
        same_answer::<ApiError>("api_error", &error(field, "-1"), false);
    }
    let turns = |value: &str| format!(r#"{{"kind":"last_turns","turns":{value}}}"#);
    same_answer::<CacheBreakpoints>("cache_breakpoints", &turns("4294967295"), true);
    same_answer::<CacheBreakpoints>("cache_breakpoints", &turns("4294967296"), false);
    let index = |value: &str| format!(r#"{{"kind":"text_start","index":{value}}}"#);
    same_answer::<StreamEvent>("stream_event", &index("4294967295"), true);
    same_answer::<StreamEvent>("stream_event", &index("4294967296"), false);
    // Lineage needs all five fields, in the schema as in the decoder.
    same_answer::<Lineage>(
        "lineage",
        r#"{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"}"#,
        true,
    );
    same_answer::<Lineage>("lineage", r#"{"provider":"p","model":"m"}"#, false);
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
            family: FamilyId::AnthropicMessages,
            provider: "anthropic".into(),
            model: "claude-sonnet-4-5".into(),
            account: "acct".into(),
            prefix: "p".into(),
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
        Block::thinking_replayable("hmm", Some("sig".into()), pd.clone()),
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
            name: Some("read".into()),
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

/// F1: the schemas of the types that fail closed say so.
#[test]
fn closed_types_say_additional_properties_false() {
    let tool_choice = exported("tool_choice");
    let variants = tool_choice["oneOf"].as_array().cloned().unwrap_or_default();
    assert_eq!(variants.len(), 4);
    for variant in &variants {
        assert_eq!(variant["additionalProperties"], false, "{variant}");
    }
    assert_eq!(exported("lineage")["additionalProperties"], false);
    assert_eq!(exported("provider_data")["additionalProperties"], false);
    // The decoder and the schema agree on the inputs of the second round.
    for (instance, expect) in [
        (r#"{"kind":"auto"}"#, true),
        (r#"{"kind":"auto","allowed_tools":["read"]}"#, false),
        (r#"{"kind":"required","name":"read"}"#, false),
        (
            r#"{"kind":"tool","name":"read","disable_parallel_tool_use":true}"#,
            false,
        ),
        (r#"{"kind":"tool","name":"read"}"#, true),
    ] {
        same_answer::<ToolChoice>("tool_choice", instance, expect);
    }
    let lineage = |extra: &str| {
        format!(
            r#"{{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"{extra}}}"#
        )
    };
    same_answer::<Lineage>("lineage", &lineage(""), true);
    same_answer::<Lineage>("lineage", &lineage(r#","workspace":"w""#), false);
    same_answer::<ProviderData>(
        "provider_data",
        &format!(r#"{{"lineage":{}}}"#, lineage("")),
        true,
    );
    same_answer::<ProviderData>(
        "provider_data",
        &format!(r#"{{"lineage":{},"scope":1}}"#, lineage("")),
        false,
    );
}

/// F2 and F5: `requires`, and the object-only reading, agree in schema and decoder.
#[test]
fn requires_and_object_form_agree() {
    let request = |extra: &str| format!(r#"{{"model":{{"id":"m"}},"messages":[]{extra}}}"#);
    for (extra, expect) in [
        ("", true),
        (r#","requires":[]"#, true),
        (r#","requires":["llm.tool_allowlist"]"#, false),
        (r#","requires":false"#, false),
        (r#","requires":[1]"#, false),
        (r#","requires":null"#, false),
    ] {
        same_answer::<Request>("request", &request(extra), expect);
    }
    same_answer::<Request>("request", r#"{"model":[null,"m"],"messages":[]}"#, false);
    same_answer::<Request>("request", r#"[]"#, false);
}

/// F5: the two things a schema cannot say, named. For each, the decoder refuses
/// what the schema accepts, and the description of the schema says so; no other
/// exception is allowed (every other instance in this file has equal answers).
#[test]
fn named_exceptions() {
    // The whole list of places where schema and decoder differ. Every other
    // instance in this file has equal answers; a fourth needs a ruling.
    const NAMED: [&str; 3] = ["plain integers", "nesting limit", "float range"];
    let mut shown: Vec<&str> = Vec::new();
    // 1. Integers written with a fraction or an exponent: JSON Schema calls
    //    `1.0` an integer; the decoder refuses it.
    for spelling in ["1.0", "1e2"] {
        let instance = format!(r#"{{"model":{{"id":"m"}},"messages":[],"max_tokens":{spelling}}}"#);
        let root = exported("request");
        let value: Value = serde_json::from_str(&instance).unwrap_or_default();
        assert!(accepts(&root, &root, &value), "{instance}");
        assert!(
            serde_json::from_str::<Request>(&instance).is_err(),
            "{instance}"
        );
        let description = root["description"].as_str().unwrap_or_default();
        assert!(description.contains("without a fraction or an exponent"));
    }
    shown.push("plain integers");
    // 2. Nesting: a text leaf under 32 tool results is 33 levels; the schema is
    //    recursive and accepts it, the decoder refuses it.
    let mut text = r#"{"kind":"text","text":"leaf"}"#.to_owned();
    for _ in 0..32 {
        text = format!(r#"{{"kind":"tool_result","tool_use_id":"c","content":[{text}]}}"#);
    }
    let root = exported("block");
    let value: Value = serde_json::from_str(&text).unwrap_or_default();
    assert!(accepts(&root, &root, &value));
    assert!(serde_json::from_str::<Block>(&text).is_err());
    assert!(
        exported("tool_result_block")["description"]
            .as_str()
            .is_some_and(|d| d.contains("32 levels"))
    );
    shown.push("nesting limit");
    // 3. A number outside the range of a 64-bit float: no `serde_json::Value`
    //    can hold it, so a validator reading the text cannot take it as a
    //    number the way the schema (`type: number`) says; the decoder refuses it.
    let instance = r#"{"model":{"id":"m"},"messages":[],"temperature":1e400}"#;
    assert!(serde_json::from_str::<Value>(instance).is_err());
    assert!(serde_json::from_str::<Request>(instance).is_err());
    let description = exported("request")["properties"]["temperature"]["description"]
        .as_str()
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(description.contains("outside the range of a 64-bit float"));
    shown.push("float range");
    assert_eq!(shown, NAMED);
}

/// F6 (GLM new 5): every unsigned integer in every exported schema carries its
/// maximum, so removing one from `bound_unsigned_integers` fails here and not
/// only in a validator that might read a big number as a float.
#[test]
fn unsigned_integers_carry_their_maximum() {
    fn walk(path: &str, node: &Value, found: &mut Vec<String>, bad: &mut Vec<String>) {
        match node {
            Value::Object(map) => {
                if let Some(format) = map.get("format").and_then(Value::as_str) {
                    let max: Option<u64> = match format {
                        "uint16" => Some(u64::from(u16::MAX)),
                        "uint32" => Some(u64::from(u32::MAX)),
                        "uint64" => Some(u64::MAX),
                        _ => None,
                    };
                    if let Some(max) = max {
                        found.push(format!("{path}:{format}"));
                        if map.get("maximum").and_then(Value::as_u64) != Some(max)
                            || map.get("minimum").and_then(Value::as_u64) != Some(0)
                        {
                            bad.push(format!("{path}:{format}"));
                        }
                    }
                }
                for (key, child) in map {
                    walk(&format!("{path}/{key}"), child, found, bad);
                }
            }
            Value::Array(list) => {
                for (index, child) in list.iter().enumerate() {
                    walk(&format!("{path}/{index}"), child, found, bad);
                }
            }
            _ => {}
        }
    }
    let (mut found, mut bad) = (Vec::new(), Vec::new());
    for entry in schemas() {
        walk(entry.name, &entry.schema.to_value(), &mut found, &mut bad);
    }
    assert!(bad.is_empty(), "no bound: {bad:?}");
    for field in [
        "request",
        "llm_usage",
        "api_error",
        "cache_breakpoints",
        "stream_event",
    ] {
        assert!(
            found.iter().any(|f| f.starts_with(field)),
            "no unsigned integer found under {field}: {found:?}"
        );
    }
    assert!(found.iter().any(|f| f.ends_with("uint64")));
    assert!(found.iter().any(|f| f.ends_with("uint32")));
}
