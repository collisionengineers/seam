//! Conversation messages, content blocks and provider lineage tags
//! (`plans/areas/15-models.md`, "Request and messages" and "Images to the model").
//!
//! The compile-fail tests below are here and not on the types themselves, whose
//! documentation is their schema description. Neither [`UnknownImageDetail`]
//! nor [`UnknownBlock`] can be forged with a known spelling:
//!
//! ```compile_fail
//! use seam_llm::{ImageDetail, UnknownImageDetail};
//! let detail = ImageDetail::Unknown(UnknownImageDetail("auto".to_owned()));
//! ```
//!
//! ```compile_fail
//! use seam_llm::{Block, RawJson, UnknownBlock};
//! let raw = RawJson::from_text(r#"{"kind":"text","text":"hi"}"#.to_owned()).unwrap();
//! let block = Block::Unknown(UnknownBlock { kind: "text".to_owned(), raw });
//! ```

use schemars::JsonSchema;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::RawJson;
use crate::open_enum::open_enum;
use crate::raw::extract_kind;

/// Who spoke a [`Message`] in a model request.
///
/// System instructions travel separately in [`Request::system`](crate::Request::system),
/// and tool results travel as [`Block::ToolResult`] inside a [`Role::User`]
/// message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Input from the user, tool results, or injected context.
    User,
    /// Output previously produced by the model.
    Assistant,
}

/// One turn's message in a model request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Message {
    /// Who produced this message.
    pub role: Role,
    /// Ordered content blocks in this message.
    pub content: Vec<Block>,
}

impl Message {
    /// Creates a [`Role::User`] message from `content`.
    #[must_use]
    pub const fn user(content: Vec<Block>) -> Self {
        Self {
            role: Role::User,
            content,
        }
    }

    /// Creates a [`Role::Assistant`] message from `content`.
    #[must_use]
    pub const fn assistant(content: Vec<Block>) -> Self {
        Self {
            role: Role::Assistant,
            content,
        }
    }

    /// Creates a [`Role::User`] message containing a single text block.
    #[must_use]
    pub fn user_text(text: impl Into<String>) -> Self {
        Self::user(vec![Block::text(text)])
    }

    /// Creates a [`Role::Assistant`] message containing a single text block.
    #[must_use]
    pub fn assistant_text(text: impl Into<String>) -> Self {
        Self::assistant(vec![Block::text(text)])
    }
}

/// Which provider, model, account and prefix produced a block's opaque replay
/// data.
///
/// When a fork, compaction, model change or account change breaks this lineage,
/// the wire family adapts or drops the provider data instead of replaying
/// incompatible state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Lineage {
    /// The provider id that produced the block.
    pub provider: String,
    /// The model id that produced the block.
    pub model: String,
    /// The stable account id that produced the block, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The conversation prefix identifier this block belongs to, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

/// Provider-specific replay data carried on a [`Block`], always tagged with its
/// [`Lineage`].
///
/// `opaque` is kept as [`RawJson`], preserving `null` vs absence and exact JSON
/// bytes across round trips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProviderData {
    /// Which provider, model, account and prefix produced this data.
    pub lineage: Lineage,
    /// Provider-specific JSON payload kept byte-for-byte for round-trip replay.
    #[serde(
        default,
        deserialize_with = "crate::raw::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub opaque: Option<RawJson>,
}

open_enum! {
    /// Requested visual detail level for an [`ImageBlock`].
    ///
    /// Wire families that support a detail parameter (such as `OpenAI`) send it;
    /// others ignore it.
    pub enum ImageDetail, unknown UnknownImageDetail {
        /// Let the provider choose the detail level.
        Auto = "auto",
        /// Lower resolution and fewer tokens.
        Low = "low",
        /// Higher resolution and more tokens.
        High = "high",
    }
}

/// Plain text content inside a [`Message`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TextBlock {
    /// The text content.
    pub text: String,
    /// Optional lineage-tagged provider replay data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// Model reasoning / thinking content inside an assistant [`Message`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ThinkingBlock {
    /// The reasoning text or summary.
    pub text: String,
    /// Provider signature binding this thinking block for replay, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Optional lineage-tagged provider replay data (for example encrypted reasoning items).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// A tool invocation emitted by the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolUseBlock {
    /// The call identifier, paired with [`ToolResultBlock::tool_use_id`].
    pub id: String,
    /// The name of the tool being called.
    pub name: String,
    /// The JSON arguments passed to the tool, kept byte-for-byte.
    pub input: RawJson,
    /// Optional lineage-tagged provider replay data (for example thought signatures on tool calls).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// The result of executing a [`ToolUseBlock`], returned to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolResultBlock {
    /// The [`ToolUseBlock::id`] this result answers.
    pub tool_use_id: String,
    /// Content blocks returned by the tool (typically text, and images when supported).
    pub content: Vec<Block>,
    /// Whether the tool call failed.
    #[serde(default)]
    pub is_error: bool,
    /// Optional lineage-tagged provider replay data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// An inline image sent to a model that supports image input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ImageBlock {
    /// MIME media type (for example `image/png`, `image/jpeg`, `image/webp`, `image/gif`).
    pub media: String,
    /// Standard base64-encoded image bytes.
    pub data: String,
    /// Optional visual detail hint for providers that accept one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<ImageDetail>,
    /// Optional lineage-tagged provider replay data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// A [`Block`] whose `"kind"` this build does not know, kept verbatim as JSON
/// so that newer versions' block kinds round-trip byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownBlock {
    kind: String,
    raw: RawJson,
}

impl UnknownBlock {
    /// The unknown `"kind"` tag as received.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The entire JSON object as received.
    #[must_use]
    pub fn raw(&self) -> &RawJson {
        &self.raw
    }
}

/// One typed content block inside a [`Message`]. The wire tag is `"kind"`.
///
/// Unknown fields on known block kinds are ignored. A block whose `"kind"` this
/// build does not know is preserved verbatim in [`Block::Unknown`].
// `serde(..)` is read by the schema derive; serialization and deserialization
// go through the manual implementations below so `RawJson` fields and unknown
// block payloads survive byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    /// Plain text.
    Text(TextBlock),
    /// Model reasoning / thinking with optional signature and lineage-tagged provider data.
    Thinking(ThinkingBlock),
    /// A tool call requested by the model.
    ToolUse(ToolUseBlock),
    /// The result of a tool call returned to the model.
    ToolResult(ToolResultBlock),
    /// An inline image for vision-capable models.
    Image(ImageBlock),
    /// A block kind this build does not know, kept verbatim as JSON.
    #[schemars(skip)]
    Unknown(UnknownBlock),
}

/// Maximum nesting depth of [`Block::ToolResult`] blocks accepted when decoding.
/// Matches `serde_json`'s 128-level structural limit (each nested `ToolResult`
/// adds an object and a `content` array).
const MAX_BLOCK_DEPTH: usize = 64;

#[derive(Deserialize)]
struct ToolResultWire {
    tool_use_id: String,
    content: Vec<RawJson>,
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    provider_data: Option<ProviderData>,
}

impl Block {
    /// Creates a [`Block::Text`] with no provider data.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(TextBlock {
            text: text.into(),
            provider_data: None,
        })
    }

    /// Creates a [`Block::Thinking`] with no signature or provider data.
    #[must_use]
    pub fn thinking(text: impl Into<String>) -> Self {
        Self::Thinking(ThinkingBlock {
            text: text.into(),
            signature: None,
            provider_data: None,
        })
    }

    /// Creates a [`Block::ToolUse`] with no provider data.
    #[must_use]
    pub fn tool_use(id: impl Into<String>, name: impl Into<String>, input: RawJson) -> Self {
        Self::ToolUse(ToolUseBlock {
            id: id.into(),
            name: name.into(),
            input,
            provider_data: None,
        })
    }

    /// Creates a [`Block::ToolResult`] with no provider data.
    #[must_use]
    pub fn tool_result(tool_use_id: impl Into<String>, content: Vec<Self>, is_error: bool) -> Self {
        Self::ToolResult(ToolResultBlock {
            tool_use_id: tool_use_id.into(),
            content,
            is_error,
            provider_data: None,
        })
    }

    /// Creates a [`Block::Image`] with no detail hint or provider data.
    #[must_use]
    pub fn image(media: impl Into<String>, data: impl Into<String>) -> Self {
        Self::Image(ImageBlock {
            media: media.into(),
            data: data.into(),
            detail: None,
            provider_data: None,
        })
    }

    /// Returns the lineage-tagged [`ProviderData`] attached to this block, if any.
    #[must_use]
    pub const fn provider_data(&self) -> Option<&ProviderData> {
        match self {
            Self::Text(b) => b.provider_data.as_ref(),
            Self::Thinking(b) => b.provider_data.as_ref(),
            Self::ToolUse(b) => b.provider_data.as_ref(),
            Self::ToolResult(b) => b.provider_data.as_ref(),
            Self::Image(b) => b.provider_data.as_ref(),
            Self::Unknown(_) => None,
        }
    }

    /// Decodes a [`Block`] from one raw JSON object, routing known `"kind"`
    /// values to typed variants and unknown `"kind"` values to
    /// [`Block::Unknown`].
    ///
    /// # Errors
    ///
    /// Returns an error if `raw` is not a JSON object with a single string
    /// `"kind"` field, if nesting exceeds the depth limit, or if a known kind's
    /// payload is malformed.
    pub fn from_raw(raw: RawJson) -> Result<Self, serde_json::Error> {
        Self::from_raw_depth(raw, 0)
    }

    fn from_raw_depth(raw: RawJson, depth: usize) -> Result<Self, serde_json::Error> {
        if depth >= MAX_BLOCK_DEPTH {
            return Err(serde::de::Error::custom(
                "block nesting depth limit exceeded",
            ));
        }
        let kind = extract_kind(raw.get())?;
        match kind.as_str() {
            "text" => serde_json::from_str(raw.get()).map(Self::Text),
            "thinking" => serde_json::from_str(raw.get()).map(Self::Thinking),
            "tool_use" => serde_json::from_str(raw.get()).map(Self::ToolUse),
            "tool_result" => {
                let wire: ToolResultWire = serde_json::from_str(raw.get())?;
                let mut content = Vec::with_capacity(wire.content.len());
                for item in wire.content {
                    content.push(Self::from_raw_depth(item, depth + 1)?);
                }
                Ok(Self::ToolResult(ToolResultBlock {
                    tool_use_id: wire.tool_use_id,
                    content,
                    is_error: wire.is_error,
                    provider_data: wire.provider_data,
                }))
            }
            "image" => serde_json::from_str(raw.get()).map(Self::Image),
            _ => Ok(Self::Unknown(UnknownBlock { kind, raw })),
        }
    }
}

impl Serialize for Block {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text(b) => {
                let len = 2 + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "text")?;
                map.serialize_entry("text", &b.text)?;
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Self::Thinking(b) => {
                let len =
                    2 + usize::from(b.signature.is_some()) + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "thinking")?;
                map.serialize_entry("text", &b.text)?;
                if let Some(signature) = &b.signature {
                    map.serialize_entry("signature", signature)?;
                }
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Self::ToolUse(b) => {
                let len = 4 + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "tool_use")?;
                map.serialize_entry("id", &b.id)?;
                map.serialize_entry("name", &b.name)?;
                map.serialize_entry("input", &b.input)?;
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Self::ToolResult(b) => {
                let len = 4 + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "tool_result")?;
                map.serialize_entry("tool_use_id", &b.tool_use_id)?;
                map.serialize_entry("content", &b.content)?;
                map.serialize_entry("is_error", &b.is_error)?;
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Self::Image(b) => {
                let len =
                    3 + usize::from(b.detail.is_some()) + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "image")?;
                map.serialize_entry("media", &b.media)?;
                map.serialize_entry("data", &b.data)?;
                if let Some(detail) = &b.detail {
                    map.serialize_entry("detail", detail)?;
                }
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Self::Unknown(unknown) => unknown.raw.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Block {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        Self::from_raw(raw).map_err(serde::de::Error::custom)
    }
}
