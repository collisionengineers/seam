//! Normalized streaming events, stop reasons and recorder terminal metadata
//! (`plans/areas/15-models.md`, "One streaming event").
//!
//! The compile-fail tests below are here and not on the types themselves, whose
//! documentation is their schema description. Neither [`UnknownStopReason`] nor
//! [`UnknownStreamEvent`] can be forged with a known spelling:
//!
//! ```compile_fail
//! use seam_llm::{StopReason, UnknownStopReason};
//! let reason = StopReason::Unknown(UnknownStopReason("end_turn".to_owned()));
//! ```
//!
//! ```compile_fail
//! use seam_llm::{RawJson, StreamEvent, UnknownStreamEvent};
//! let raw = RawJson::from_text(r#"{"kind":"text_start","index":0}"#.to_owned()).unwrap();
//! let event = StreamEvent::Unknown(UnknownStreamEvent { kind: "text_start".to_owned(), raw });
//! ```

use schemars::{JsonSchema, Schema};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::open_enum::open_enum;
use crate::raw::extract_kind_and_provider_data;
use crate::schema::{append_open_kind_branch, bound_unsigned_integers};
use crate::{ApiError, Lineage, ModelRef, ProviderData, RawJson, Usage};

const KNOWN_STREAM_EVENT_KINDS: &[&str] = &[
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
];

fn stream_event_schema_transform(schema: &mut Schema) {
    append_open_kind_branch(schema, KNOWN_STREAM_EVENT_KINDS);
    bound_unsigned_integers(schema);
}

open_enum! {
    /// Why a model stopped generating tokens.
    pub enum StopReason, unknown UnknownStopReason {
        /// The model finished its response naturally.
        EndTurn = "end_turn",
        /// The model emitted one or more tool calls and awaits results.
        ToolUse = "tool_use",
        /// Generation hit the output token limit.
        MaxTokens = "max_tokens",
        /// Generation matched a requested stop sequence.
        StopSequence = "stop_sequence",
        /// The model refused to answer.
        Refusal = "refusal",
        /// Output was stopped by a provider content filter.
        ContentFilter = "content_filter",
        /// The input exceeded the model's context window (signalled so area 14 can compact and retry once).
        Overflow = "overflow",
    }
}

/// Raw terminal metadata returned by a wire family when a stream ends, kept for
/// recordings and replay.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub struct Done {
    /// The provider's raw usage JSON payload, kept byte-for-byte when present.
    #[serde(
        default,
        deserialize_with = "crate::raw::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub raw_usage: Option<RawJson>,
    /// The provider's raw stop or finish reason string, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_raw: Option<String>,
}

/// A streaming event whose `"kind"` this build does not know, kept verbatim as
/// JSON so that newer versions' event kinds round-trip byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownStreamEvent {
    kind: String,
    raw: RawJson,
    provider_data: Option<ProviderData>,
}

impl UnknownStreamEvent {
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

    /// Lineage-tagged provider data extracted from the wire object, if present
    /// and valid.
    #[must_use]
    pub const fn provider_data(&self) -> Option<&ProviderData> {
        self.provider_data.as_ref()
    }

    /// Provenance lineage extracted from `provider_data`, if present.
    #[must_use]
    pub const fn lineage(&self) -> Option<&Lineage> {
        match &self.provider_data {
            Some(pd) => Some(&pd.lineage),
            None => None,
        }
    }
}

/// One normalized event emitted by a streaming model response. The wire tag is
/// `"kind"`.
///
/// Unknown fields on known event kinds are ignored. An event whose `"kind"`
/// this build does not know is kept verbatim as received.
// `serde(..)` is read by the schema derive; serialization and deserialization
// go through the manual implementations below so `RawJson` fields inside
// `provider_data`, `ApiError::details` and unknown events survive byte-for-byte.
#[derive(Debug, Clone, PartialEq, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(transform = stream_event_schema_transform)]
pub enum StreamEvent {
    /// The stream started with the resolved model and optional provider request id.
    Start {
        /// The model answering this request.
        model: ModelRef,
        /// The provider's request identifier, if reported.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
    },
    /// A text content block started at `index`.
    TextStart {
        /// Zero-based block index within the assistant message.
        index: u32,
    },
    /// An incremental chunk of text for block `index`.
    TextDelta {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Incremental UTF-8 text fragment.
        delta: String,
    },
    /// The text content block at `index` finished.
    TextEnd {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Optional lineage-tagged provider replay data for this block.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider_data: Option<ProviderData>,
    },
    /// A thinking / reasoning content block started at `index`.
    ThinkingStart {
        /// Zero-based block index within the assistant message.
        index: u32,
    },
    /// An incremental chunk of thinking text for block `index`.
    ThinkingDelta {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Incremental thinking text fragment.
        delta: String,
    },
    /// An incremental chunk of the thinking signature for block `index`.
    ThinkingSignature {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Incremental signature fragment.
        delta: String,
    },
    /// The thinking content block at `index` finished.
    ThinkingEnd {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Optional lineage-tagged provider replay data (for example encrypted reasoning).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider_data: Option<ProviderData>,
    },
    /// A tool-use content block started at `index`.
    ToolUseStart {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// The tool call identifier.
        id: String,
        /// The name of the tool being called.
        name: String,
    },
    /// An incremental JSON fragment of tool arguments for block `index`.
    ToolInputDelta {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Incremental JSON argument text fragment.
        delta: String,
    },
    /// The tool-use content block at `index` finished.
    ToolUseEnd {
        /// Zero-based block index within the assistant message.
        index: u32,
        /// Optional lineage-tagged provider replay data (for example thought signatures on tool calls).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider_data: Option<ProviderData>,
    },
    /// Token usage and optional cost reported for the response.
    Usage(Usage),
    /// The model stopped generating for `reason`.
    Stop {
        /// Why generation stopped.
        reason: StopReason,
    },
    /// The stream terminated with an error.
    Error(ApiError),
    /// An event kind this build does not know, kept verbatim as JSON.
    #[schemars(skip)]
    Unknown(UnknownStreamEvent),
}

// Helper structs for deserializing each struct variant directly from raw JSON
// while preserving nested `RawJson` fields and ignoring unknown extra fields.
#[derive(Deserialize)]
struct StartWire {
    model: ModelRef,
    #[serde(default)]
    request_id: Option<String>,
}

#[derive(Deserialize)]
struct IndexWire {
    index: u32,
}

#[derive(Deserialize)]
struct DeltaWire {
    index: u32,
    delta: String,
}

#[derive(Deserialize)]
struct EndWire {
    index: u32,
    #[serde(default)]
    provider_data: Option<ProviderData>,
}

#[derive(Deserialize)]
struct ToolUseStartWire {
    index: u32,
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct StopWire {
    reason: StopReason,
}

impl StreamEvent {
    /// Decodes a [`StreamEvent`] from one raw JSON object, routing known
    /// `"kind"` values to typed variants and unknown `"kind"` values to
    /// [`StreamEvent::Unknown`].
    ///
    /// # Errors
    ///
    /// Returns an error if `raw` is not a JSON object with a single string
    /// `"kind"` field, or if a known kind's payload is malformed.
    pub fn from_raw(raw: RawJson) -> Result<Self, serde_json::Error> {
        let (kind, unknown_pd) = extract_kind_and_provider_data(raw.get())?;
        let json = raw.get();
        match kind.as_str() {
            "start" => {
                let w: StartWire = serde_json::from_str(json)?;
                Ok(Self::Start {
                    model: w.model,
                    request_id: w.request_id,
                })
            }
            "text_start" => {
                let w: IndexWire = serde_json::from_str(json)?;
                Ok(Self::TextStart { index: w.index })
            }
            "text_delta" => {
                let w: DeltaWire = serde_json::from_str(json)?;
                Ok(Self::TextDelta {
                    index: w.index,
                    delta: w.delta,
                })
            }
            "text_end" => {
                let w: EndWire = serde_json::from_str(json)?;
                Ok(Self::TextEnd {
                    index: w.index,
                    provider_data: w.provider_data,
                })
            }
            "thinking_start" => {
                let w: IndexWire = serde_json::from_str(json)?;
                Ok(Self::ThinkingStart { index: w.index })
            }
            "thinking_delta" => {
                let w: DeltaWire = serde_json::from_str(json)?;
                Ok(Self::ThinkingDelta {
                    index: w.index,
                    delta: w.delta,
                })
            }
            "thinking_signature" => {
                let w: DeltaWire = serde_json::from_str(json)?;
                Ok(Self::ThinkingSignature {
                    index: w.index,
                    delta: w.delta,
                })
            }
            "thinking_end" => {
                let w: EndWire = serde_json::from_str(json)?;
                Ok(Self::ThinkingEnd {
                    index: w.index,
                    provider_data: w.provider_data,
                })
            }
            "tool_use_start" => {
                let w: ToolUseStartWire = serde_json::from_str(json)?;
                Ok(Self::ToolUseStart {
                    index: w.index,
                    id: w.id,
                    name: w.name,
                })
            }
            "tool_input_delta" => {
                let w: DeltaWire = serde_json::from_str(json)?;
                Ok(Self::ToolInputDelta {
                    index: w.index,
                    delta: w.delta,
                })
            }
            "tool_use_end" => {
                let w: EndWire = serde_json::from_str(json)?;
                Ok(Self::ToolUseEnd {
                    index: w.index,
                    provider_data: w.provider_data,
                })
            }
            "usage" => serde_json::from_str(json).map(Self::Usage),
            "stop" => {
                let w: StopWire = serde_json::from_str(json)?;
                Ok(Self::Stop { reason: w.reason })
            }
            "error" => serde_json::from_str(json).map(Self::Error),
            _ => Ok(Self::Unknown(UnknownStreamEvent {
                kind,
                raw,
                provider_data: unknown_pd,
            })),
        }
    }
}

fn serialize_index_event<S: Serializer>(
    kind: &str,
    index: u32,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(2))?;
    map.serialize_entry("kind", kind)?;
    map.serialize_entry("index", &index)?;
    map.end()
}

fn serialize_delta_event<S: Serializer>(
    kind: &str,
    index: u32,
    delta: &str,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(3))?;
    map.serialize_entry("kind", kind)?;
    map.serialize_entry("index", &index)?;
    map.serialize_entry("delta", delta)?;
    map.end()
}

fn serialize_end_event<S: Serializer>(
    kind: &str,
    index: u32,
    provider_data: Option<&ProviderData>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let len = 2 + usize::from(provider_data.is_some());
    let mut map = serializer.serialize_map(Some(len))?;
    map.serialize_entry("kind", kind)?;
    map.serialize_entry("index", &index)?;
    if let Some(provider_data) = provider_data {
        map.serialize_entry("provider_data", provider_data)?;
    }
    map.end()
}

impl Serialize for StreamEvent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Start { model, request_id } => {
                let len = 2 + usize::from(request_id.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "start")?;
                map.serialize_entry("model", model)?;
                if let Some(request_id) = request_id {
                    map.serialize_entry("request_id", request_id)?;
                }
                map.end()
            }
            Self::TextStart { index } => serialize_index_event("text_start", *index, serializer),
            Self::TextDelta { index, delta } => {
                serialize_delta_event("text_delta", *index, delta, serializer)
            }
            Self::TextEnd {
                index,
                provider_data,
            } => serialize_end_event("text_end", *index, provider_data.as_ref(), serializer),
            Self::ThinkingStart { index } => {
                serialize_index_event("thinking_start", *index, serializer)
            }
            Self::ThinkingDelta { index, delta } => {
                serialize_delta_event("thinking_delta", *index, delta, serializer)
            }
            Self::ThinkingSignature { index, delta } => {
                serialize_delta_event("thinking_signature", *index, delta, serializer)
            }
            Self::ThinkingEnd {
                index,
                provider_data,
            } => serialize_end_event("thinking_end", *index, provider_data.as_ref(), serializer),
            Self::ToolUseStart { index, id, name } => {
                let mut map = serializer.serialize_map(Some(4))?;
                map.serialize_entry("kind", "tool_use_start")?;
                map.serialize_entry("index", index)?;
                map.serialize_entry("id", id)?;
                map.serialize_entry("name", name)?;
                map.end()
            }
            Self::ToolInputDelta { index, delta } => {
                serialize_delta_event("tool_input_delta", *index, delta, serializer)
            }
            Self::ToolUseEnd {
                index,
                provider_data,
            } => serialize_end_event("tool_use_end", *index, provider_data.as_ref(), serializer),
            Self::Usage(usage) => {
                let len = 7 + usize::from(usage.cost.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "usage")?;
                map.serialize_entry("input", &usage.input)?;
                map.serialize_entry("output", &usage.output)?;
                map.serialize_entry("cache_read", &usage.cache_read)?;
                map.serialize_entry("cache_write", &usage.cache_write)?;
                map.serialize_entry("reasoning", &usage.reasoning)?;
                if let Some(cost) = &usage.cost {
                    map.serialize_entry("cost", cost)?;
                }
                map.serialize_entry("known", &usage.known)?;
                map.end()
            }
            Self::Stop { reason } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("kind", "stop")?;
                map.serialize_entry("reason", reason)?;
                map.end()
            }
            Self::Error(error) => {
                let len = 4
                    + usize::from(error.status.is_some())
                    + usize::from(error.retry_after_ms.is_some())
                    + usize::from(error.provider_code.is_some())
                    + usize::from(error.request_id.is_some())
                    + usize::from(error.details.is_some());
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("kind", "error")?;
                map.serialize_entry("code", &error.code)?;
                map.serialize_entry("message", &error.message)?;
                if let Some(status) = error.status {
                    map.serialize_entry("status", &status)?;
                }
                map.serialize_entry("retryable", &error.retryable)?;
                if let Some(retry_after_ms) = error.retry_after_ms {
                    map.serialize_entry("retry_after_ms", &retry_after_ms)?;
                }
                if let Some(provider_code) = &error.provider_code {
                    map.serialize_entry("provider_code", provider_code)?;
                }
                if let Some(request_id) = &error.request_id {
                    map.serialize_entry("request_id", request_id)?;
                }
                if let Some(details) = &error.details {
                    map.serialize_entry("details", details)?;
                }
                map.end()
            }
            Self::Unknown(unknown) => unknown.raw.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for StreamEvent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawJson::deserialize(deserializer)?;
        Self::from_raw(raw).map_err(serde::de::Error::custom)
    }
}
