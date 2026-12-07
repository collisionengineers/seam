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
use serde::{Deserialize, Serialize};

use crate::open_enum::open_enum;
use crate::raw::serialize_finite_opt_f64;
use crate::{Message, ModelRef, RawJson};

/// One named section of a request's system prompt.
///
/// Sections are ordered from most to least stable so that changing a later
/// section leaves the prefix up to that section identical.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SystemSection {
    /// The section's name (for example `preamble`, `tools`, `environment`).
    pub name: String,
    /// The section's text.
    pub text: String,
}

/// The declaration of one tool offered to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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

/// How the model may choose among the tools in [`Request::tools`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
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

/// Requested reasoning / thinking effort level, ordered from lowest to highest.
///
/// The model registry maps these levels per model and clamps unsupported levels
/// without guessing (`plans/areas/15-models.md`, "Thinking levels").
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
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

impl fmt::Display for Thinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where explicit prompt-cache breakpoints are placed on families that support
/// them (`plans/areas/15-models.md`, "Prompt caching").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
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

open_enum! {
    /// Explicit cache time-to-live requested for prompt cache entries.
    pub enum CacheTtl, unknown UnknownCacheTtl {
        /// Request a one-hour cache lifetime where supported (for example Anthropic's 1h cache).
        OneHour = "1h",
    }
}

/// Prompt caching preferences for one model request.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub struct CachePolicy {
    /// Where explicit cache breakpoints should be placed when supported.
    #[serde(default)]
    pub breakpoints: CacheBreakpoints,
    /// Optional cache time-to-live; `None` uses the provider's default.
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

/// Correlation metadata attached to a [`Request`] for tracing, scheduling,
/// reservations and recordings.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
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

const fn default_stream() -> bool {
    true
}

/// One provider-independent model request (`plans/areas/15-models.md`,
/// "Request and messages").
///
/// Unknown fields sent by newer versions are ignored. `temperature`, when
/// present, must be a finite floating-point number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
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
    /// Optional reasoning / thinking level requested for this call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<Thinking>,
    /// Maximum output tokens to generate, if constrained.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    /// Stop sequences that terminate generation early.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    /// Sampling temperature, when specified; must be finite.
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
    /// Whether the provider should stream incremental events (defaults to `true`).
    #[serde(default = "default_stream")]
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
            stream: true,
        }
    }
}
