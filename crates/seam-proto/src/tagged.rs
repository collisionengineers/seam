//! Tagged enums with payloads that a newer peer may extend: a variant this
//! build does not know is kept as the JSON text it arrived as, tag included,
//! so that it passes through an older build with nothing lost.

use std::collections::BTreeMap;

use schemars::Schema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::value::RawValue;
use serde_json::{Map, Value};

use crate::raw::RawJson;

/// A variant of a tagged kind this build does not know: its JSON text as it
/// arrived, tag included, so that a number keeps its digits and its exponent
/// and the fields keep their order.
///
/// It is made by decoding, never by this build. What was written decodes to it
/// again, and it writes back the text it came as.
#[derive(Debug, Clone, PartialEq)]
pub struct UnknownVariant {
    tag: String,
    text: RawJson,
}

impl UnknownVariant {
    /// A variant from its tag and its text, which the decoder has read.
    pub(crate) fn new(tag: String, text: RawJson) -> Self {
        Self { tag, text }
    }

    /// The tag, as received.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The JSON text of the variant, as received.
    #[must_use]
    pub fn text(&self) -> &str {
        self.text.get()
    }

    /// The text, to write it as it is.
    pub(crate) fn as_raw(&self) -> &RawJson {
        &self.text
    }
}

/// The value at the deserializer, captured as its text before anything is
/// decoded from it. Only `serde_json` can do it (see [`RawJson`]): from a value
/// this is an error, never a loss.
pub(crate) fn capture<'de, D: Deserializer<'de>>(
    deserializer: D,
    what: &str,
) -> Result<Box<RawValue>, D::Error> {
    Box::<RawValue>::deserialize(deserializer)
        .map_err(|why| D::Error::custom(format!("{what}: {why}")))
}

/// The members of a tagged variant's text, each as its text.
pub(crate) type Members = BTreeMap<String, Box<RawValue>>;

/// The members of a tagged value's text.
pub(crate) fn members<Error: serde::de::Error>(text: &str) -> Result<Members, Error> {
    serde_json::from_str(text).map_err(|why| Error::custom(why.to_string()))
}

/// The tag member of a tagged value's text, decoded as a string.
pub(crate) fn tag_of<Error: serde::de::Error>(
    members: &Members,
    tag: &str,
    what: &str,
) -> Result<String, Error> {
    let raw = members
        .get(tag)
        .ok_or_else(|| Error::custom(format!("missing field `{tag}`")))?;
    serde_json::from_str(raw.get()).map_err(|_| Error::custom(format!("the {what} is a string")))
}

/// One member of a tagged value's text, decoded from that member's own text,
/// so that a number in it is read as the member's type reads numbers.
pub(crate) fn member<Value0, Error: serde::de::Error>(
    members: &Members,
    key: &str,
) -> Result<Value0, Error>
where
    Value0: DeserializeOwned,
{
    let raw = members
        .get(key)
        .ok_or_else(|| Error::custom(format!("missing field `{key}`")))?;
    serde_json::from_str(raw.get()).map_err(|why| Error::custom(format!("{key}: {why}")))
}

/// The schema branch of every variant this build does not know: an object whose
/// tag is none of the known ones, so that a known variant matches exactly one
/// branch of the enum's schema and an unknown one this one.
fn open_branch(tag: &str, known: &[&str]) -> Schema {
    let mut properties = Map::new();
    properties.insert(
        tag.to_owned(),
        serde_json::json!({ "type": "string", "not": { "enum": known } }),
    );
    let mut schema = Map::new();
    schema.insert("type".to_owned(), Value::String("object".to_owned()));
    schema.insert(
        "description".to_owned(),
        Value::String("A variant this build does not know, kept as received.".to_owned()),
    );
    schema.insert("properties".to_owned(), Value::Object(properties));
    schema.insert("required".to_owned(), serde_json::json!([tag]));
    schema.into()
}

/// The schema of a tagged enum: its known variants as the schema derive gives
/// them, then the branch of every other tag. A test holds the branches.
pub(crate) fn open_schema(
    mut known: Schema,
    tag: &str,
    variants: &[&str],
    description: &str,
) -> Schema {
    if let Some(branches) = known.get_mut("oneOf").and_then(Value::as_array_mut) {
        branches.push(open_branch(tag, variants).as_value().clone());
    }
    known.insert(
        "description".to_owned(),
        Value::String(description.to_owned()),
    );
    known
}

/// A tagged enum whose variants are all structures, and that keeps a variant
/// it does not know as [`UnknownVariant`]. The tag is written first. The
/// fields' names are their names on the wire.
macro_rules! open_tagged {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident,
        tag = $tag:literal,
        unknown = $unknown:ident,
        what = $what:literal,
        description = $description:literal
        {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident {
                    $( $(#[$field_meta:meta])* $field:ident : $type:ty ),+ $(,)?
                } = $wire:literal
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        ///
        /// A variant this build does not know is kept as the JSON text it
        /// arrived as.
        #[derive(Debug, Clone, PartialEq)]
        $vis enum $name {
            $(
                $(#[$variant_meta])*
                $variant { $( $(#[$field_meta])* $field: $type ),+ },
            )+
            /// A variant this build does not know, kept as it was received.
            $unknown(UnknownVariant),
        }

        // Everything but the enum is private to this expansion: the mirror of
        // the known variants, and the three impls.
        const _: () = {
            use std::borrow::Cow;

            use schemars::{JsonSchema, Schema, SchemaGenerator};
            use serde::ser::SerializeStruct as _;
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            use crate::raw::RawJson;
            use crate::tagged::{UnknownVariant, capture, member, members, open_schema, tag_of};

            /// The known variants, as the schema derive gives them. Nothing
            /// constructs it: it is read for its schema.
            #[derive(JsonSchema)]
            #[allow(dead_code)]
            #[serde(tag = $tag, rename_all = "snake_case")]
            enum Known {
                $(
                    #[serde(rename = $wire)]
                    $variant { $( $(#[$field_meta])* $field: $type ),+ },
                )+
            }

            impl Serialize for $name {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    match self {
                        $(
                            Self::$variant { $( $field ),+ } => {
                                let mut fields = serializer.serialize_struct(
                                    stringify!($name),
                                    [$( stringify!($field) ),+].len() + 1,
                                )?;
                                fields.serialize_field($tag, $wire)?;
                                $( fields.serialize_field(stringify!($field), $field)?; )+
                                fields.end()
                            }
                        )+
                        Self::$unknown(unknown) => unknown.as_raw().serialize(serializer),
                    }
                }
            }

            impl<'de> Deserialize<'de> for $name {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let raw = capture(deserializer, concat!("the ", $what))?;
                    let members = members(raw.get())?;
                    let tag = tag_of(&members, $tag, $what)?;
                    Ok(match tag.as_str() {
                        $(
                            $wire => Self::$variant {
                                $( $field: member(&members, stringify!($field))?, )+
                            },
                        )+
                        _ => Self::$unknown(UnknownVariant::new(tag, RawJson::from_raw(raw))),
                    })
                }
            }

            impl JsonSchema for $name {
                fn schema_name() -> Cow<'static, str> {
                    stringify!($name).into()
                }

                fn json_schema(generator: &mut SchemaGenerator) -> Schema {
                    let known = <Known as JsonSchema>::json_schema(generator);
                    open_schema(known, $tag, &[$( $wire ),+], $description)
                }
            }
        };
    };
}

pub(crate) use open_tagged;
