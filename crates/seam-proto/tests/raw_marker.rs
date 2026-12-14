//! What `RawJson` does with `serde_json`'s internal marker key,
//! `$serde_json::private::RawValue`.
//!
//! `serde_json` 1.0.157 refuses a JSON object whose first key is the marker,
//! wherever it stands in the value (RUSTSEC-2026-0649, RUSTSEC-2026-0650). 1.0.154
//! accepted it. The protocol defines no value of that shape, so the refusal is the
//! contract (plans/areas/10-protocol.md). Each test below states what happens on
//! the pinned release; if an upgrade changes one, the test fails and the lead
//! decides whether the contract changes.

use seam_proto::{Error, RawJson};
use serde::Deserialize;

const MARKER: &str = "$serde_json::private::RawValue";

fn error_with_data(data: &str) -> String {
    format!(r#"{{"code":"x","message":"m","data":{data}}}"#)
}

/// The marker as the only key: refused from text and as `data` of an `Error`.
#[test]
fn marker_as_the_only_key_is_refused() {
    let data = format!(r#"{{"{MARKER}":"1"}}"#);
    assert!(RawJson::from_text(data.clone()).is_err());
    assert!(serde_json::from_str::<RawJson>(&data).is_err());
    assert!(serde_json::from_str::<Error>(&error_with_data(&data)).is_err());
}

/// The marker one level down: refused.
#[test]
fn marker_nested_one_level_down_is_refused() {
    let data = format!(r#"{{"a":{{"{MARKER}":1}}}}"#);
    assert!(RawJson::from_text(data.clone()).is_err());
    assert!(serde_json::from_str::<Error>(&error_with_data(&data)).is_err());
}

/// The marker as a second key in the text: accepted, and kept byte for byte.
/// Only a first key is the marker's place.
#[test]
fn marker_as_a_second_key_in_the_text_is_accepted() {
    let data = format!(r#"{{"a":1,"{MARKER}":2}}"#);
    let raw = RawJson::from_text(data.clone()).unwrap();
    assert_eq!(raw.get(), data);
    let error = serde_json::from_str::<Error>(&error_with_data(&data)).unwrap();
    assert_eq!(error.data().map(RawJson::get), Some(data.as_str()));
}

/// The marker with its `$` written as the JSON escape for U+0024 (backslash, `u`,
/// `0`, `0`, `2`, `4`) is the same key: refused.
#[test]
fn marker_written_with_a_dollar_escape_is_refused() {
    // A normal string, so that the backslash is really in the text.
    let data = "{\"\\u0024serde_json::private::RawValue\":1}";
    assert!(data.contains('\\') && !data.contains('$'), "{data}");
    assert!(
        data.as_bytes()
            .windows(6)
            .any(|window| window == *b"\\u0024")
    );
    assert!(RawJson::from_text(data.to_owned()).is_err());
    assert!(serde_json::from_str::<Error>(&error_with_data(data)).is_err());
}

/// Through `RawJson::encode` of a `Value`: the map keeps its keys in order, so
/// `$` sorts before `a`, the marker moves to the front and the value is refused.
#[test]
fn marker_moved_to_the_front_by_a_value_is_refused() {
    let text = format!(r#"{{"a":1,"{MARKER}":2}}"#);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(RawJson::encode(&value).is_err());
}

/// RUSTSEC-2026-0649: deserializing a `RawJson` from a `serde_json::Map` whose
/// marker value carries trailing content is an error. On 1.0.154 it gave `Ok`
/// with the text `1,"role":"admin"`, which is not one JSON value.
#[test]
fn raw_json_from_a_map_with_the_marker_and_trailing_content_is_an_error() {
    let text = serde_json::json!({ MARKER: r#"1,"role":"admin""# });
    let serde_json::Value::Object(map) = text else {
        panic!("an object");
    };
    assert!(RawJson::deserialize(&map).is_err());
    assert!(RawJson::deserialize(map.clone()).is_err());
}
