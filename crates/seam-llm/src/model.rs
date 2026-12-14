//! Model references and wire family identifiers (`plans/areas/15-models.md`).
//!
//! The test below is here and not on [`FamilyId`], whose documentation is its
//! schema's description. The payload of an unknown family is private, so nobody
//! can forge a known spelling inside `Unknown`:
//!
//! ```compile_fail
//! use seam_llm::{FamilyId, UnknownFamilyId};
//! let family = FamilyId::Unknown(UnknownFamilyId("faux".to_owned()));
//! ```

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::open_enum::open_enum;

open_enum! {
    /// A wire protocol family implemented by `seam-llm`.
    pub enum FamilyId, unknown UnknownFamilyId {
        /// Anthropic Messages API.
        AnthropicMessages = "anthropic_messages",
        /// `OpenAI` Responses API.
        OpenAiResponses = "openai_responses",
        /// `OpenAI` Chat Completions API and compatible hosts.
        OpenAiChat = "openai_chat",
        /// Google Gemini `GenerateContent` API (and Vertex variant).
        GoogleGemini = "google_gemini",
        /// The scripted fake provider used for offline tests.
        Faux = "faux",
    }
}

/// A reference to a model, optionally pinned to a specific provider.
///
/// When `provider` is present, `id` is the model identifier on that provider
/// (which may itself contain `/` or `:`, as on `OpenRouter` or Ollama). When
/// `provider` is absent, `id` is resolved as a registry alias.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(remote = "Self")]
pub struct ModelRef {
    /// The provider id, if pinned (for example `anthropic`, `openrouter` or `faux`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// The model id on `provider`, or a registry alias when `provider` is absent.
    pub id: String,
}

impl ModelRef {
    /// A model reference pinned to `provider` and `id`.
    #[must_use]
    pub fn new(provider: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            provider: Some(provider.into()),
            id: id.into(),
        }
    }

    /// A model reference naming a registry alias without pinning a provider.
    #[must_use]
    pub fn alias(id: impl Into<String>) -> Self {
        Self {
            provider: None,
            id: id.into(),
        }
    }
}

impl fmt::Display for ModelRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.provider {
            Some(provider) => write!(f, "{provider}/{}", self.id),
            None => f.write_str(&self.id),
        }
    }
}

crate::raw::object_only!(ModelRef);
