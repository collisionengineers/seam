//! JSON that is carried as the text it arrived as, plus helpers for finite
//! floats and tagged-enum decoding.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

/// One JSON value, kept as its text: decoding and encoding it again gives the
/// same bytes, so numbers keep their digits and objects their order.
///
/// Decode this type, and every type that holds one, directly from the JSON text
/// (`serde_json`'s `from_str`, `from_slice` or `from_reader`, or a `&RawValue`
/// or `Box<RawValue>` cut from that text). Never decode through
/// `serde_json::Value`: `from_value` succeeds and re-serializes the data, which
/// can round numbers and reorder keys.
///
/// Decoding from inside `#[serde(untagged)]`, a derived internally tagged enum
/// or `#[serde(flatten)]` fails with an error. Only `serde_json` can decode it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RawJson(Box<RawValue>);

impl RawJson {
    /// The JSON text of `value`.
    ///
    /// # Errors
    ///
    /// Returns an error if `value` cannot be written as JSON.
    pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        serde_json::value::to_raw_value(value).map(Self)
    }

    /// Takes `text` as it is, trimming outer JSON white space (` `, `\t`, `\n`, `\r`).
    ///
    /// # Errors
    ///
    /// Returns an error if `text` is not one valid JSON value.
    pub fn from_text(text: String) -> Result<Self, serde_json::Error> {
        let trimmed = text.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r'));
        let owned = if trimmed.len() == text.len() {
            text
        } else {
            trimmed.to_owned()
        };
        RawValue::from_string(owned).map(Self)
    }

    /// The raw JSON text.
    #[must_use]
    pub fn get(&self) -> &str {
        self.0.get()
    }
}

impl FromStr for RawJson {
    type Err = serde_json::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_text(text.to_owned())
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
    fn schema_name() -> Cow<'static, str> {
        "LlmRawJson".into()
    }

    fn schema_id() -> Cow<'static, str> {
        concat!(module_path!(), "::RawJson").into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "Any valid JSON value, carried verbatim as its raw text.",
        })
    }
}

/// Deserializes a field that is present, keeping explicit `null` distinct from
/// absence (`Option` alone would decode `null` as `None`).
pub(crate) fn present<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<RawJson>, D::Error> {
    RawJson::deserialize(deserializer).map(Some)
}

/// Extracts the string `"kind"` field from a JSON object without converting any
/// other field's numbers to `f64`, so unknown variants containing arbitrarily
/// large or high-precision JSON numbers survive verbatim.
pub(crate) fn extract_kind(json: &str) -> Result<String, serde_json::Error> {
    struct KindVisitor;

    impl<'de> Visitor<'de> for KindVisitor {
        type Value = String;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object with a string `kind` field")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<String, A::Error> {
            let mut kind: Option<String> = None;
            while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                if key == "kind" {
                    if kind.is_some() {
                        return Err(serde::de::Error::duplicate_field("kind"));
                    }
                    kind = Some(map.next_value::<String>()?);
                } else {
                    let _ = map.next_value::<&RawValue>()?;
                }
            }
            kind.ok_or_else(|| serde::de::Error::missing_field("kind"))
        }
    }

    let mut de = serde_json::Deserializer::from_str(json);
    let kind = Deserializer::deserialize_map(&mut de, KindVisitor)?;
    de.end()?;
    Ok(kind)
}

/// Extracts the string `"kind"` field and, when present and valid, any
/// `"provider_data"` object without converting numbers in other fields.
///
/// An absent, `null`, or unrecognized `"provider_data"` value yields `None`
/// without failing the decode so unknown future block and event kinds still
/// round-trip verbatim.
pub(crate) fn extract_kind_and_provider_data(
    json: &str,
) -> Result<(String, Option<crate::ProviderData>), serde_json::Error> {
    struct KindAndProviderDataVisitor;

    impl<'de> Visitor<'de> for KindAndProviderDataVisitor {
        type Value = (String, Option<crate::ProviderData>);

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object with a string `kind` field")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut kind: Option<String> = None;
            let mut provider_data: Option<crate::ProviderData> = None;
            while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                if key == "kind" {
                    if kind.is_some() {
                        return Err(serde::de::Error::duplicate_field("kind"));
                    }
                    kind = Some(map.next_value::<String>()?);
                } else if key == "provider_data" {
                    let raw_pd = map.next_value::<&RawValue>()?;
                    provider_data = serde_json::from_str::<crate::ProviderData>(raw_pd.get()).ok();
                } else {
                    let _ = map.next_value::<&RawValue>()?;
                }
            }
            let kind = kind.ok_or_else(|| serde::de::Error::missing_field("kind"))?;
            Ok((kind, provider_data))
        }
    }

    let mut de = serde_json::Deserializer::from_str(json);
    let result = Deserializer::deserialize_map(&mut de, KindAndProviderDataVisitor)?;
    de.end()?;
    Ok(result)
}

/// Serializes a finite `f64`, refusing `NaN` and infinities instead of turning
/// them into JSON `null`.
pub(crate) fn serialize_finite_f64<S: Serializer>(
    value: &f64,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if !value.is_finite() {
        return Err(serde::ser::Error::custom(
            "non-finite floating-point value cannot be encoded as JSON",
        ));
    }
    serializer.serialize_f64(*value)
}

/// Serializes an optional finite `f64`, refusing `Some(NaN)` and infinities.
pub(crate) fn serialize_finite_opt_f64<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(number) => serialize_finite_f64(number, serializer),
        None => serializer.serialize_none(),
    }
}
