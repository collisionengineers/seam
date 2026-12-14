//! JSON that is carried as the text it arrived as.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

/// One JSON value, kept as its text: decoding and encoding it again gives the
/// same bytes, so numbers keep their digits and objects their order.
///
/// Decode it, and every type that holds one ([`Error`](crate::Error) and
/// [`HelloResult`](crate::hello::HelloResult)), from the message text:
/// `serde_json`'s `from_str`, `from_slice` or `from_reader`, or a `&RawValue` or
/// `Box<RawValue>` cut from that text. **Never from a `serde_json::Value`:**
/// `from_value` succeeds and changes the data without an error, because the text
/// is gone by then and the value is written out anew.
///
/// A value holding an object whose first key is `serde_json`'s internal marker,
/// `$serde_json::private::RawValue`, is refused wherever a `RawJson` is read or
/// made: the protocol defines no such value.
///
/// Decoding from inside `#[serde(untagged)]`, an internally tagged enum or
/// `#[serde(flatten)]` fails with an error. Only `serde_json` can decode it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RawJson(Box<RawValue>);

impl RawJson {
    /// The JSON text of `value`.
    ///
    /// # Errors
    ///
    /// If `value` cannot be written as JSON.
    pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        serde_json::value::to_raw_value(value).map(Self)
    }

    /// Takes `text` as it is, without the white space around it.
    ///
    /// # Errors
    ///
    /// If `text` is not one JSON value.
    pub fn from_text(text: String) -> Result<Self, serde_json::Error> {
        RawValue::from_string(text).map(Self)
    }

    /// Takes a value `serde_json` has just captured as its text.
    pub(crate) fn from_raw(raw: Box<RawValue>) -> Self {
        Self(raw)
    }

    /// The text.
    #[must_use]
    pub fn get(&self) -> &str {
        self.0.get()
    }
}

/// Equal text, not equal meaning: `1.0` and `1.00` differ.
impl PartialEq for RawJson {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

impl Eq for RawJson {}

impl JsonSchema for RawJson {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "RawJson".into()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        concat!(module_path!(), "::RawJson").into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "Any JSON value, carried as the text it arrived as: decoding and \
                encoding it again gives the same bytes, so numbers keep their digits and \
                objects their order."
        })
    }
}
