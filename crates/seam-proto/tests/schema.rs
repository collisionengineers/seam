//! "Schema exports": every wire type gives a JSON Schema with its documentation,
//! whose properties are the ones serde writes. Generating the files is
//! `10/P6`'s job.

use schemars::{JsonSchema, schema_for};
use seam_proto::capabilities::Capabilities;
use seam_proto::frame::StreamId;
use seam_proto::hello::{
    Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
    Permission, ProtocolVersion, Token,
};
use seam_proto::message::{Failure, Notification, Request, Success};
use seam_proto::{
    ConflictData, Cursor, Error, ErrorCode, LimitData, LimitKind, UnsupportedData,
    VersionMismatchData,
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

#[test]
fn structs() {
    all_required::<ProtocolVersion>(&["major", "minor"]);
    all_required::<ClientInfo>(&["name", "version", "kind"]);
    all_required::<NodeInfo>(&["id", "name", "version", "build"]);
    all_required::<HelloParams>(&["protocol", "client", "identity", "capabilities", "want"]);
    let result = [
        "protocol",
        "node",
        "capabilities",
        "granted",
        "client",
        "limits",
    ];
    let mut properties = result.to_vec();
    properties.push("capability_set");
    object::<HelloResult>(&properties, &result);
    let set = schema::<Capabilities>();
    assert_eq!(set["type"], "object");
    assert_eq!(
        set["additionalProperties"],
        serde_json::json!(false),
        "a set is a ceiling: nothing unknown is dropped"
    );
    // The node's name is an address name, with its pattern.
    assert_eq!(
        schema::<NodeInfo>()["$defs"]["Name"]["pattern"],
        schema::<seam_base::Name>()["pattern"]
    );
    let required = [
        "max_frame_bytes",
        "max_json_depth",
        "max_message_bytes",
        "max_streams",
        "max_subscriptions",
        "key_retention_seconds",
    ];
    let mut properties = required.to_vec();
    properties.push("max_requests");
    object::<Limits>(&properties, &required);
    object::<Error>(&["code", "message", "data"], &["code", "message"]);
    all_required::<ConflictData>(&["object", "rev"]);
    all_required::<UnsupportedData>(&["requires"]);
    all_required::<VersionMismatchData>(&["protocol"]);
    all_required::<LimitData>(&["limit", "max"]);
}

#[test]
fn envelopes_require_even_a_nullable_body() {
    object::<Request<Option<u64>>>(
        &["id", "method", "requires", "params"],
        &["id", "method", "params"],
    );
    all_required::<Notification<Option<u64>>>(&["method", "params"]);
    all_required::<Success<Option<u64>>>(&["id", "result"]);
    all_required::<Failure>(&["id", "error"]);
    let schema = schema::<Success<Option<u64>>>();
    assert!(
        schema["properties"]["result"]["type"]
            .as_array()
            .is_some_and(|types| types.iter().any(|t| t == "null")),
        "{schema}"
    );
}

/// A stream's number travels in control messages.
#[test]
fn a_stream_number_is_an_integer() {
    assert_eq!(schema::<StreamId>()["type"], "integer");
}

#[test]
fn strings() {
    for schema in [
        schema::<Cursor>(),
        schema::<Capability>(),
        schema::<Token>(),
    ] {
        assert_eq!(schema["type"], "string", "{schema}");
    }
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

/// The schema of an open enum names every known value, which also shows that
/// `KNOWN` leaves none out.
fn names<T: JsonSchema>(known: &[impl ToString]) {
    let mut found = Vec::new();
    constants(&schema::<T>(), &mut found);
    let known: Vec<String> = known.iter().map(ToString::to_string).collect();
    assert_eq!(found, known);
}

#[test]
fn enums() {
    names::<ErrorCode>(ErrorCode::KNOWN);
    names::<Permission>(Permission::KNOWN);
    names::<ClientKind>(ClientKind::KNOWN);
    names::<LimitKind>(LimitKind::KNOWN);

    let mut kinds = Vec::new();
    constants(&schema::<Identity>(), &mut kinds);
    assert_eq!(kinds, ["local", "mesh", "token"]);
}
