//! The four control message shapes. Decode embedded protocol values directly
//! from their text, particularly [errors](Error) and [hello](crate::hello).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::hello::Capability;

// An Option body is nullable but its field must still appear. Ask schemars
// for the type's ordinary schema without treating it as an optional field.
fn body<T: JsonSchema>(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    generator.subschema_for::<T>()
}

/// A call. Each side allocates IDs independently.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(bound = "P: JsonSchema")]
pub struct Request<P> {
    /// The ID to echo in the response.
    pub id: u64,
    /// Canonical method name.
    pub method: String,
    /// Features needed to interpret the request safely.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Capability>,
    /// Method-specific arguments, including any caller key or expectation.
    #[serde(
        deserialize_with = "Deserialize::deserialize",
        bound(deserialize = "P: Deserialize<'de>")
    )]
    #[schemars(schema_with = "body::<P>")]
    pub params: P,
}

/// A message that gets no reply.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(bound = "P: JsonSchema")]
pub struct Notification<P> {
    /// Notification name.
    pub method: String,
    /// Notification-specific data.
    #[serde(
        deserialize_with = "Deserialize::deserialize",
        bound(deserialize = "P: Deserialize<'de>")
    )]
    #[schemars(schema_with = "body::<P>")]
    pub params: P,
}

/// A successful response.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(bound = "R: JsonSchema")]
pub struct Success<R> {
    /// The request this answers.
    pub id: u64,
    /// Method-specific result. A JSON null is a result too.
    #[serde(
        deserialize_with = "Deserialize::deserialize",
        bound(deserialize = "R: Deserialize<'de>")
    )]
    #[schemars(schema_with = "body::<R>")]
    pub result: R,
}

/// A failed response.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    /// The request this answers.
    pub id: u64,
    /// Stable code, human-readable message and optional data.
    pub error: Error,
}
