//! Model request types: system sections, tool specs, thinking levels, prompt
//! caching and request metadata (`plans/areas/15-models.md`).
//!
//! The compile-fail test below is here and not on [`CacheTtl`], whose
//! documentation is its schema description. The payload of an unknown TTL is
//! private, so nobody can forge a known spelling inside `Unknown`:
//!
//! ```compile_fail
//! use seam_llm::{CacheTtl, UnknownCacheTtl};
//! let ttl = CacheTtl::Unknown(UnknownCacheTtl("1h".to_owned()));
//! ```

use std::fmt;

use schemars::JsonSchema;
use seam_base::ThreadId;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::open_enum::open_enum;
use crate::raw::{extract_kind, member_keys, serialize_finite_opt_f64};
use crate::{Message, ModelRef, RawJson};

/// One named section of a request's system prompt.
///
/// Sections are ordered from most to least stable so that changing a later
/// section leaves the prefix up to that section identical.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct SystemSection {
    /// The section's name (for example `preamble`, `tools`, `environment`).
    pub name: String,
    /// The section's text.
    pub text: String,
}

/// The declaration of one tool offered to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct ToolSpec {
    /// The tool's name.
    pub name: String,
    /// What the tool does, for the model.
    pub description: String,
    /// JSON Schema describing the tool's input parameters, kept byte-for-byte
    /// so prompt prefixes stay stable for caching.
    pub parameters: RawJson,
    /// Optional strict-schema hint for providers that support strict tool
    /// schemas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
}

/// How the model may choose among the tools listed on a request.
///
/// A tool choice narrows what the model may do, so it fails closed: a field
/// not listed here is refused, and so is a field of another variant (a `name`
/// on anything but `tool`), because either could be a restriction that
/// ignoring would widen. Unknown `"kind"` values are refused as well.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ToolChoice {
    /// The model decides whether to call a tool or reply with text.
    #[default]
    Auto,
    /// The model must not call any tool.
    None,
    /// The model must call at least one tool.
    Required,
    /// The model must call the named tool.
    Tool {
        /// The name of the required tool.
        name: String,
    },
}

#[derive(Deserialize)]
struct ToolChoiceToolWire {
    name: String,
}

impl<'de> Deserialize<'de> for ToolChoice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        let kind = extract_kind(raw.get()).map_err(serde::de::Error::custom)?;
        let allowed: &[&str] = match kind.as_str() {
            "auto" | "none" | "required" => &["kind"],
            "tool" => &["kind", "name"],
            other => {
                return Err(serde::de::Error::custom(format!(
                    "unknown tool_choice kind `{other}`"
                )));
            }
        };
        for key in member_keys(raw.get()).map_err(serde::de::Error::custom)? {
            if !allowed.contains(&key.as_str()) {
                return Err(serde::de::Error::custom(format!(
                    "field `{key}` is not allowed in a tool_choice of kind `{kind}`"
                )));
            }
        }
        match kind.as_str() {
            "auto" => Ok(Self::Auto),
            "none" => Ok(Self::None),
            "required" => Ok(Self::Required),
            _ => serde_json::from_str::<ToolChoiceToolWire>(raw.get())
                .map(|w| Self::Tool { name: w.name })
                .map_err(serde::de::Error::custom),
        }
    }
}

/// Requested reasoning or thinking effort level, ordered from lowest to highest.
///
/// The model registry maps these levels per model and clamps unsupported levels
/// without guessing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Thinking {
    /// Reasoning disabled.
    Off,
    /// Minimal reasoning effort.
    Minimal,
    /// Low reasoning effort.
    Low,
    /// Medium reasoning effort.
    Medium,
    /// High reasoning effort.
    High,
    /// Extra-high reasoning effort.
    Xhigh,
    /// Maximum reasoning effort supported by the model.
    Max,
}

impl Thinking {
    /// Every thinking level, in ascending order from `Off` to `Max`.
    pub const ALL: &'static [Self] = &[
        Self::Off,
        Self::Minimal,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Xhigh,
        Self::Max,
    ];

    /// The wire spelling of this thinking level.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }
}

/// Read from a string only: the object form serde's derive also accepts
/// (`{"high":null}`) is refused, as the schema says.
impl<'de> Deserialize<'de> for Thinking {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::ALL
            .iter()
            .copied()
            .find(|level| level.as_str() == text)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown thinking level `{text}`")))
    }
}

impl fmt::Display for Thinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where explicit prompt-cache breakpoints are placed on wire families that
/// support them.
///
/// Integers on this wire are written without a fraction or an exponent (`1`, not `1.0` or `1e0`); a value spelt otherwise is refused.
///
/// Unknown fields on known variants are ignored without parsing their numbers;
/// unknown `"kind"` values are refused. A field that limits spend or retention
/// is only ever sent with a capability named in the request's `requires`
/// (which this build refuses), which is why an unknown field here may be
/// ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(transform = crate::schema::bound_unsigned_integers)]
pub enum CacheBreakpoints {
    /// Place no explicit cache breakpoints.
    None,
    /// Place a breakpoint at the end of the system prompt.
    System,
    /// Place breakpoints on the system prompt and tool definitions.
    #[default]
    SystemAndTools,
    /// Place breakpoints on the system prompt, tools, and the last `turns`
    /// trailing message boundaries.
    LastTurns {
        /// Number of trailing turn boundaries to mark.
        turns: u32,
    },
}

#[derive(Deserialize)]
struct LastTurnsWire {
    turns: u32,
}

impl<'de> Deserialize<'de> for CacheBreakpoints {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        let kind = extract_kind(raw.get()).map_err(serde::de::Error::custom)?;
        match kind.as_str() {
            "none" => Ok(Self::None),
            "system" => Ok(Self::System),
            "system_and_tools" => Ok(Self::SystemAndTools),
            "last_turns" => serde_json::from_str::<LastTurnsWire>(raw.get())
                .map(|w| Self::LastTurns { turns: w.turns })
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unknown cache breakpoints kind `{other}`"
            ))),
        }
    }
}

open_enum! {
    /// Explicit cache time-to-live requested for prompt cache entries.
    pub enum CacheTtl, unknown UnknownCacheTtl {
        /// Request a one-hour cache lifetime where supported (for example Anthropic's 1h cache).
        OneHour = "1h",
    }
}

/// Prompt caching preferences for one model request.
///
/// Unknown fields are ignored. A field that limits spend or retention is only
/// ever sent with a capability named in the request's `requires` (which this
/// build refuses), which is why an unknown field here may be ignored.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct CachePolicy {
    /// Where explicit cache breakpoints should be placed when supported.
    #[serde(default)]
    pub breakpoints: CacheBreakpoints,
    /// Optional cache time-to-live; omit to use the provider's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<CacheTtl>,
    /// True for one-off calls (such as compaction summaries) that should not
    /// write new cache entries.
    #[serde(default)]
    pub one_off: bool,
    /// Optional cache lineage key (for example the origin thread lineage id
    /// sent as `OpenAI` Responses `prompt_cache_key`, preserved across forks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

/// Correlation metadata attached to a model request for tracing, scheduling,
/// reservations and recordings.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct Metadata {
    /// The thread that originated this request, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<ThreadId>,
    /// The turn identifier within the thread, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    /// The identifier of this model call within the turn, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call: Option<String>,
}

/// Stable error message when `stream` is set to `false`.
const STREAM_FALSE_ERROR: &str =
    "invalid_request: stream must be true; model requests are streaming-only";

const fn default_stream() -> bool {
    true
}

fn serialize_stream_true<S: Serializer>(value: &bool, serializer: S) -> Result<S::Ok, S::Error> {
    if !*value {
        return Err(serde::ser::Error::custom(STREAM_FALSE_ERROR));
    }
    serializer.serialize_bool(true)
}

fn deserialize_stream_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    let value = bool::deserialize(deserializer)?;
    if !value {
        return Err(serde::de::Error::custom(STREAM_FALSE_ERROR));
    }
    Ok(true)
}

/// Stable error text when `requires` names a capability this build lacks.
const REQUIRES_ERROR: &str =
    "unsupported: the request requires a capability this build does not know";

fn deserialize_requires<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    let names = Vec::<String>::deserialize(deserializer)?;
    if names.is_empty() {
        Ok(names)
    } else {
        Err(serde::de::Error::custom(format!(
            "{REQUIRES_ERROR}: {}",
            names.join(", ")
        )))
    }
}

fn serialize_requires<S: Serializer>(names: &[String], serializer: S) -> Result<S::Ok, S::Error> {
    if names.is_empty() {
        names.serialize(serializer)
    } else {
        Err(serde::ser::Error::custom(REQUIRES_ERROR))
    }
}

fn requires_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "type": "array",
        "items": { "type": "string" },
        "maxItems": 0,
        "default": [],
    })
}

fn stream_true_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "type": "boolean",
        "const": true,
        "default": true,
    })
}

/// One provider-independent model request.
///
/// Model requests are streaming-only: `stream` defaults to `true` when omitted
/// and `false` is refused. Unknown fields sent by newer versions are ignored,
/// except that a field which narrows or conditions the request is only ever
/// sent together with the capability it needs in `requires`: a request that
/// lists a capability this build does not know is refused as `unsupported`
/// before anything in it is acted on. This build knows no capability, so any
/// non-empty `requires` is refused; the field is an array of strings and any
/// other shape is malformed.
///
/// Integers on this wire are written without a fraction or an exponent (`1`, not `1.0` or `1e0`); a value spelt otherwise is refused.
///
/// `temperature`, when present, must be a finite floating-point number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::schema::bound_unsigned_integers)]
#[serde(remote = "Self")]
pub struct Request {
    /// The target model (pinned to a provider or named by registry alias).
    pub model: ModelRef,
    /// Ordered system prompt sections.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub system: Vec<SystemSection>,
    /// Conversation history to send to the model.
    pub messages: Vec<Message>,
    /// Tools available to the model for this request.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolSpec>,
    /// Optional constraint on how the model chooses tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
    /// Optional reasoning or thinking level requested for this call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<Thinking>,
    /// Maximum output tokens to generate, if constrained.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    /// Stop sequences that terminate generation early.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    /// Sampling temperature, when specified; must be finite. A number outside
    /// the range of a 64-bit float, such as `1e400`, is refused.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_finite_opt_f64"
    )]
    pub temperature: Option<f64>,
    /// Prompt caching policy for this request.
    #[serde(default)]
    pub cache: CachePolicy,
    /// Correlation metadata for tracing, scheduling and recording.
    #[serde(default)]
    pub metadata: Metadata,
    /// Capabilities the request needs; empty or absent when it needs none. A
    /// capability this build does not know refuses the request as
    /// `unsupported`, and this build knows none, so the list is always empty.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "serialize_requires",
        deserialize_with = "deserialize_requires"
    )]
    #[schemars(schema_with = "requires_schema")]
    pub requires: Vec<String>,
    /// Always `true`: model requests are streaming-only. Defaults to `true`
    /// when omitted; `false` is refused.
    #[serde(
        default = "default_stream",
        serialize_with = "serialize_stream_true",
        deserialize_with = "deserialize_stream_true"
    )]
    #[schemars(schema_with = "stream_true_schema")]
    pub stream: bool,
}

impl Request {
    /// Creates a streaming request for `model` and `messages` with empty
    /// sections, tools, stop sequences and default policy and metadata.
    #[must_use]
    pub fn new(model: ModelRef, messages: Vec<Message>) -> Self {
        Self {
            model,
            system: Vec::new(),
            messages,
            tools: Vec::new(),
            tool_choice: None,
            thinking: None,
            max_tokens: None,
            stop: Vec::new(),
            temperature: None,
            cache: CachePolicy::default(),
            metadata: Metadata::default(),
            requires: Vec::new(),
            stream: true,
        }
    }
}

crate::raw::object_only!(SystemSection);

crate::raw::object_only!(ToolSpec);

crate::raw::object_only!(CachePolicy);

crate::raw::object_only!(Metadata);

impl Serialize for Request {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

/// Reads `requires` from the raw object before anything else is decoded, so a
/// request that names a capability this build does not know is refused as
/// `unsupported` wherever the key stands and whatever else in the request this
/// build cannot read.
fn check_requires_first(json: &str) -> Result<(), serde_json::Error> {
    struct RequiresVisitor;

    impl<'de> serde::de::Visitor<'de> for RequiresVisitor {
        type Value = ();

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            let mut seen = false;
            while let Some(key) = map.next_key::<String>()? {
                if key == "requires" {
                    if seen {
                        return Err(serde::de::Error::duplicate_field("requires"));
                    }
                    seen = true;
                    deserialize_requires(map.next_value::<serde_json::Value>()?).map_err(
                        |why: serde_json::Error| serde::de::Error::custom(why.to_string()),
                    )?;
                } else {
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
            }
            Ok(())
        }
    }

    let mut de = serde_json::Deserializer::from_str(json);
    Deserializer::deserialize_map(&mut de, RequiresVisitor)
}

impl<'de> Deserialize<'de> for Request {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        check_requires_first(raw.get()).map_err(serde::de::Error::custom)?;
        let mut de = serde_json::Deserializer::from_str(raw.get());
        Self::deserialize(crate::raw::ObjectOnly(&mut de)).map_err(serde::de::Error::custom)
    }
}
