//! Conversation messages, content blocks and provider lineage tags
//! (`plans/areas/15-models.md`, "Request and messages" and "Images to the model").
//!
//! The compile-fail tests below are here and not on the types themselves, whose
//! documentation is their schema description. Neither [`UnknownImageDetail`]
//! nor [`UnknownBlock`] can be forged with a known spelling, and
//! [`ThinkingBlock`] cannot be constructed with a signature lacking lineage:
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
//!
//! ```compile_fail
//! use seam_llm::ThinkingBlock;
//! let block = ThinkingBlock {
//!     text: String::new(),
//!     signature: Some("sig".to_owned()),
//!     provider_data: None,
//! };
//! ```

use schemars::{JsonSchema, Schema};
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::open_enum::open_enum;
use crate::raw::{Provenance, extract_kind_and_provider_data};
use crate::schema::append_open_kind_branch;
use crate::{FamilyId, RawJson};

/// Maximum nesting depth of content blocks accepted by both the encoder and
/// the decoder (counting the outermost block as depth 1).
///
/// A plain block has depth 1; a `tool_result` block wrapping a plain block has
/// depth 2; at most `MAX_BLOCK_DEPTH - 1` nested `tool_result` wrappers may
/// surround a leaf block. Keeping this well below `serde_json`'s 128-level
/// structural limit ensures valid blocks also encode and decode inside
/// messages and requests.
pub const MAX_BLOCK_DEPTH: usize = 32;

const BLOCK_DEPTH_ERROR: &str = "block nesting depth limit exceeded";

const THINKING_SIGNATURE_LINEAGE_ERROR: &str =
    "thinking block with a signature requires provider_data with full lineage";

const KNOWN_BLOCK_KINDS: &[&str] = &["text", "thinking", "tool_use", "tool_result", "image"];

/// Who spoke a message in a model request.
///
/// This enum is closed (`user` and `assistant` only): system instructions
/// travel separately in the request's `system` list, and tool results travel as
/// `tool_result` blocks inside a `user` message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Input from the user, tool results, or injected context.
    User,
    /// Output previously produced by the model.
    Assistant,
}

/// Read from a string only: the object form serde's derive also accepts
/// (`{"user":null}`) is refused, as the schema says.
impl<'de> Deserialize<'de> for Role {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match String::deserialize(deserializer)?.as_str() {
            "user" => Ok(Self::User),
            "assistant" => Ok(Self::Assistant),
            other => Err(serde::de::Error::custom(format!("unknown role `{other}`"))),
        }
    }
}

/// One turn's message in a model request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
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

/// Which wire family, provider, model, account and prefix produced a block's
/// opaque replay data.
///
/// All five fields are required so a wire family can decide whether to replay,
/// adapt or drop provider state after a fork, compaction, model change or
/// account change. A field not listed here is refused, because it could be a
/// further condition on replay.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Lineage {
    /// The wire protocol family that produced the block.
    pub family: FamilyId,
    /// The provider id that produced the block.
    pub provider: String,
    /// The model id that produced the block.
    pub model: String,
    /// The stable account id that produced the block.
    pub account: String,
    /// The conversation prefix identifier this block belongs to.
    pub prefix: String,
}

/// Provider-specific replay data carried on a block, always tagged with its
/// full lineage. A field not listed here is refused, because it could condition
/// replay.
///
/// `opaque` is kept as raw JSON, preserving `null` vs absence and exact JSON
/// bytes across round trips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ProviderData {
    /// Which wire family, provider, model, account and prefix produced this data.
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
    /// Requested visual detail level for an image block.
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

/// Plain text content inside a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct TextBlock {
    /// The text content.
    pub text: String,
    /// Optional lineage-tagged provider replay data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

fn thinking_block_schema_transform(schema: &mut Schema) {
    schema.insert(
        "if".to_owned(),
        serde_json::json!({
            "properties": {
                "signature": { "type": "string" }
            },
            "required": ["signature"]
        }),
    );
    schema.insert(
        "then".to_owned(),
        serde_json::json!({
            "required": ["provider_data"],
            "properties": {
                "provider_data": { "type": "object" }
            }
        }),
    );
}

/// Model reasoning or thinking content inside an assistant message.
///
/// Plain summaries omit both `signature` and `provider_data`. Whenever
/// `signature` is a string, `provider_data` (with full lineage: `family`,
/// `provider`, `model`, `account` and `prefix`) is required so a wire family
/// can check whether the block may be replayed.
#[derive(Debug, Clone, PartialEq, Eq, JsonSchema)]
#[schemars(transform = thinking_block_schema_transform)]
pub struct ThinkingBlock {
    /// The reasoning text or summary.
    pub text: String,
    /// Provider signature binding this thinking block for replay, if any.
    /// Requires `provider_data` with full lineage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    signature: Option<String>,
    /// Lineage-tagged provider replay data (for example encrypted reasoning
    /// items). Required whenever `signature` is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider_data: Option<ProviderData>,
}

impl ThinkingBlock {
    /// Creates a plain, non-replayable thinking summary with no signature or
    /// provider data.
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            signature: None,
            provider_data: None,
        }
    }

    /// Creates a replayable thinking block carrying full lineage-tagged
    /// `provider_data` and an optional provider `signature`.
    #[must_use]
    pub fn replayable(
        text: impl Into<String>,
        signature: Option<String>,
        provider_data: ProviderData,
    ) -> Self {
        Self {
            text: text.into(),
            signature,
            provider_data: Some(provider_data),
        }
    }

    /// Provider signature binding this thinking block for replay, if any.
    #[must_use]
    pub fn signature(&self) -> Option<&str> {
        self.signature.as_deref()
    }

    /// Lineage-tagged provider replay data attached to this block, if any.
    #[must_use]
    pub const fn provider_data(&self) -> Option<&ProviderData> {
        self.provider_data.as_ref()
    }

    /// Whether this thinking block carries lineage-tagged provider replay data.
    #[must_use]
    pub const fn is_replayable(&self) -> bool {
        self.provider_data.is_some()
    }
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct ThinkingBlockWire {
    text: String,
    #[serde(default)]
    signature: Option<String>,
    #[serde(default)]
    provider_data: Option<ProviderData>,
}

impl Serialize for ThinkingBlock {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.signature.is_some() && self.provider_data.is_none() {
            return Err(serde::ser::Error::custom(THINKING_SIGNATURE_LINEAGE_ERROR));
        }
        let len =
            1 + usize::from(self.signature.is_some()) + usize::from(self.provider_data.is_some());
        let mut map = serializer.serialize_map(Some(len))?;
        map.serialize_entry("text", &self.text)?;
        if let Some(signature) = &self.signature {
            map.serialize_entry("signature", signature)?;
        }
        if let Some(provider_data) = &self.provider_data {
            map.serialize_entry("provider_data", provider_data)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for ThinkingBlock {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = <ThinkingBlockWire as Deserialize>::deserialize(deserializer)?;
        if wire.signature.is_some() && wire.provider_data.is_none() {
            return Err(serde::de::Error::custom(THINKING_SIGNATURE_LINEAGE_ERROR));
        }
        Ok(Self {
            text: wire.text,
            signature: wire.signature,
            provider_data: wire.provider_data,
        })
    }
}

/// A tool invocation emitted by the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
pub struct ToolUseBlock {
    /// The call identifier, paired with a tool-result block's `tool_use_id`.
    pub id: String,
    /// The name of the tool being called.
    pub name: String,
    /// The JSON arguments passed to the tool, kept byte-for-byte.
    pub input: RawJson,
    /// Optional lineage-tagged provider replay data (for example thought signatures on tool calls).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

/// The result of executing a tool call, returned to the model.
///
/// Blocks nest through this one (a result holds blocks, which may be results)
/// at most 32 levels deep, the outermost block counting as level 1. A deeper
/// value is refused when written and when read, which a JSON Schema cannot say.
#[derive(Debug, Clone, PartialEq, Eq, JsonSchema)]
pub struct ToolResultBlock {
    /// The tool-use block's `id` this result answers.
    pub tool_use_id: String,
    /// Optional name of the tool that produced this result (needed by wire
    /// families such as Google Gemini `functionResponse`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Content blocks returned by the tool (typically text, and images when supported).
    pub content: Vec<Block>,
    /// Whether the tool call failed.
    #[serde(default)]
    pub is_error: bool,
    /// Optional lineage-tagged provider replay data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<ProviderData>,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct ToolResultWire {
    tool_use_id: String,
    #[serde(default)]
    name: Option<String>,
    content: Vec<RawJson>,
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    provider_data: Option<ProviderData>,
}

impl ToolResultBlock {
    fn from_wire_at_depth(
        wire: ToolResultWire,
        child_depth: usize,
    ) -> Result<Self, serde_json::Error> {
        let mut content = Vec::with_capacity(wire.content.len());
        for item in wire.content {
            content.push(Block::from_raw_depth(item, child_depth)?);
        }
        Ok(Self {
            tool_use_id: wire.tool_use_id,
            name: wire.name,
            content,
            is_error: wire.is_error,
            provider_data: wire.provider_data,
        })
    }
}

impl Serialize for ToolResultBlock {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let len = 3 + usize::from(self.name.is_some()) + usize::from(self.provider_data.is_some());
        let mut map = serializer.serialize_map(Some(len))?;
        map.serialize_entry("tool_use_id", &self.tool_use_id)?;
        if let Some(name) = &self.name {
            map.serialize_entry("name", name)?;
        }
        map.serialize_entry("content", &BoundedBlocks(&self.content, 2))?;
        map.serialize_entry("is_error", &self.is_error)?;
        if let Some(provider_data) = &self.provider_data {
            map.serialize_entry("provider_data", provider_data)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for ToolResultBlock {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = <ToolResultWire as Deserialize>::deserialize(deserializer)?;
        Self::from_wire_at_depth(wire, 2).map_err(serde::de::Error::custom)
    }
}

/// An inline image sent to a model that supports image input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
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

/// A content block whose `"kind"` this build does not know, kept verbatim as
/// JSON so that newer versions' block kinds round-trip byte-for-byte.
///
/// The lineage of its `provider_data` has three states (see [`Provenance`]):
/// absent, readable, or present but unreadable. A wire family may fall back to
/// the provenance of the containing thread item only when it is absent, and
/// never replays the block when it is unreadable. The bytes are kept in every
/// case. A repeated `provider_data` key is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownBlock {
    kind: String,
    raw: RawJson,
    provenance: Provenance,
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

    /// Where this block's replay data comes from: absent, readable or
    /// unreadable. See [`Provenance`].
    #[must_use]
    pub const fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}

fn block_schema_transform(schema: &mut Schema) {
    append_open_kind_branch(schema, KNOWN_BLOCK_KINDS);
}

/// One typed content block inside a message. The wire tag is `"kind"`.
///
/// Unknown fields on known block kinds are ignored. A block whose `"kind"` this
/// build does not know is kept verbatim as received. Nested `tool_result`
/// blocks are bounded to at most 32 levels deep on both encoding and decoding.
// `serde(..)` is read by the schema derive; serialization and deserialization
// go through the manual implementations below so `RawJson` fields, nesting
// bounds and unknown block payloads survive byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(transform = block_schema_transform)]
pub enum Block {
    /// Plain text.
    Text(TextBlock),
    /// Model reasoning or thinking with optional signature and lineage-tagged provider data.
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

impl Block {
    /// Creates a [`Block::Text`] with no provider data.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(TextBlock {
            text: text.into(),
            provider_data: None,
        })
    }

    /// Creates a plain, non-replayable [`Block::Thinking`] with no signature or
    /// provider data.
    #[must_use]
    pub fn thinking(text: impl Into<String>) -> Self {
        Self::Thinking(ThinkingBlock::plain(text))
    }

    /// Creates a replayable [`Block::Thinking`] carrying full lineage-tagged
    /// `provider_data` and an optional provider `signature`.
    #[must_use]
    pub fn thinking_replayable(
        text: impl Into<String>,
        signature: Option<String>,
        provider_data: ProviderData,
    ) -> Self {
        Self::Thinking(ThinkingBlock::replayable(text, signature, provider_data))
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

    /// Creates a [`Block::ToolResult`] with no tool name or provider data.
    #[must_use]
    pub fn tool_result(tool_use_id: impl Into<String>, content: Vec<Self>, is_error: bool) -> Self {
        Self::ToolResult(ToolResultBlock {
            tool_use_id: tool_use_id.into(),
            name: None,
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
            Self::Thinking(b) => b.provider_data(),
            Self::ToolUse(b) => b.provider_data.as_ref(),
            Self::ToolResult(b) => b.provider_data.as_ref(),
            Self::Image(b) => b.provider_data.as_ref(),
            Self::Unknown(u) => u.provenance.readable(),
        }
    }

    /// Returns the [`Lineage`] attached to this block's provider data, if any.
    #[must_use]
    pub const fn lineage(&self) -> Option<&Lineage> {
        match self.provider_data() {
            Some(pd) => Some(&pd.lineage),
            None => None,
        }
    }

    /// Decodes a [`Block`] from one raw JSON object, routing known `"kind"`
    /// values to typed variants and unknown `"kind"` values to
    /// [`Block::Unknown`].
    ///
    /// # Errors
    ///
    /// Returns an error if `raw` is not a JSON object with a single string
    /// `"kind"` field, if nesting exceeds [`MAX_BLOCK_DEPTH`], or if a known
    /// kind's payload is malformed.
    pub fn from_raw(raw: RawJson) -> Result<Self, serde_json::Error> {
        Self::from_raw_depth(raw, 1)
    }

    fn from_raw_depth(raw: RawJson, depth: usize) -> Result<Self, serde_json::Error> {
        if depth > MAX_BLOCK_DEPTH {
            return Err(serde::de::Error::custom(BLOCK_DEPTH_ERROR));
        }
        let (kind, provenance) = extract_kind_and_provider_data(raw.get())?;
        match kind.as_str() {
            "text" => serde_json::from_str(raw.get()).map(Self::Text),
            "thinking" => serde_json::from_str(raw.get()).map(Self::Thinking),
            "tool_use" => serde_json::from_str(raw.get()).map(Self::ToolUse),
            "tool_result" => {
                let wire: ToolResultWire = serde_json::from_str(raw.get())?;
                ToolResultBlock::from_wire_at_depth(wire, depth + 1).map(Self::ToolResult)
            }
            "image" => serde_json::from_str(raw.get()).map(Self::Image),
            _ => Ok(Self::Unknown(UnknownBlock {
                kind,
                raw,
                provenance,
            })),
        }
    }
}

struct BoundedBlock<'a>(&'a Block, usize);

struct BoundedBlocks<'a>(&'a [Block], usize);

impl Serialize for BoundedBlocks<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
        for block in self.0 {
            seq.serialize_element(&BoundedBlock(block, self.1))?;
        }
        seq.end()
    }
}

impl Serialize for BoundedBlock<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let depth = self.1;
        if depth > MAX_BLOCK_DEPTH {
            return Err(serde::ser::Error::custom(BLOCK_DEPTH_ERROR));
        }
        match self.0 {
            Block::Text(b) => {
                let len = 2 + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "text")?;
                map.serialize_entry("text", &b.text)?;
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Block::Thinking(b) => {
                if b.signature.is_some() && b.provider_data.is_none() {
                    return Err(serde::ser::Error::custom(THINKING_SIGNATURE_LINEAGE_ERROR));
                }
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
            Block::ToolUse(b) => {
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
            Block::ToolResult(b) => {
                let len =
                    4 + usize::from(b.name.is_some()) + usize::from(b.provider_data.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "tool_result")?;
                map.serialize_entry("tool_use_id", &b.tool_use_id)?;
                if let Some(name) = &b.name {
                    map.serialize_entry("name", name)?;
                }
                map.serialize_entry("content", &BoundedBlocks(&b.content, depth + 1))?;
                map.serialize_entry("is_error", &b.is_error)?;
                if let Some(provider_data) = &b.provider_data {
                    map.serialize_entry("provider_data", provider_data)?;
                }
                map.end()
            }
            Block::Image(b) => {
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
            Block::Unknown(unknown) => unknown.raw.serialize(serializer),
        }
    }
}

impl Serialize for Block {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        BoundedBlock(self, 1).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Block {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        Self::from_raw(raw).map_err(serde::de::Error::custom)
    }
}

crate::raw::object_only!(Message);

crate::raw::object_only!(Lineage);

crate::raw::object_only!(ProviderData);

crate::raw::object_only!(TextBlock);

crate::raw::object_only!(ToolUseBlock);

crate::raw::object_only!(ImageBlock);

crate::raw::object_only!(ThinkingBlockWire, de);

crate::raw::object_only!(ToolResultWire, de);
