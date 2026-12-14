//! The script format of the fake provider: JSON data files
//! (`plans/areas/15-models.md`, "The fake provider").
//!
//! A script is one JSON object with one array, `turns`, tried in order for
//! every request: the first unspent turn whose `match` matches the last user
//! text answers (a turn without `match` matches every request). A field this
//! build does not know is refused, so a misspelt key fails the test that uses
//! the script instead of being ignored.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::{ApiErrorCode, RawJson, StopReason};

/// A whole scripted conversation: what the fake provider answers, turn by
/// turn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// The turns, tried in order for every request.
    #[serde(default)]
    pub turns: Vec<Turn>,
}

impl Script {
    /// Reads a script from its JSON text.
    ///
    /// # Errors
    ///
    /// Returns an error if `json` is not a script: not JSON, an unknown field,
    /// or a field of the wrong shape.
    pub fn parse(json: &str) -> Result<Self, ScriptError> {
        Ok(serde_json::from_str(json)?)
    }

    /// The JSON text of this script, as [`Script::parse`] reads it back.
    ///
    /// # Errors
    ///
    /// Returns an error if the script cannot be written as JSON.
    pub fn to_json(&self) -> Result<String, ScriptError> {
        Ok(serde_json::to_string(self)?)
    }
}

/// One scripted answer. The content fields (`thinking`, `reply`, `tool_calls`)
/// stream in that order; `error` after them ends the stream, or refuses the
/// request at once when there is no content; then `usage` and the stop.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    /// A regular expression matched against the text of the last `user`
    /// message: its text blocks in order, those inside `tool_result` blocks
    /// included, joined with line breaks. Absent matches every request.
    #[serde(rename = "match", default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Whether this turn answers once and is then spent, so a later request
    /// that matches it goes on to the next turn (a failure, then a success).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// Reasoning text, streamed as a thinking block before the text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
    /// The text of the answer, streamed word by word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<String>,
    /// Tool calls, streamed after the text, all in this one answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ScriptedToolCall>,
    /// An error: with content, it ends the stream after the content; alone, it
    /// refuses the request before any event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ScriptedError>,
    /// The usage the answer reports. Absent, it is estimated from the sizes of
    /// the request and the answer, with no cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<UsageSpec>,
    /// How far apart the deltas are on the stream's virtual clock.
    #[serde(default)]
    pub deltas: Deltas,
    /// Cuts the stream after this many events: the rest is not delivered, and
    /// a transport error ends the stream in its place. A number at least the
    /// count of events cuts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_after: Option<u32>,
    /// Why the model stopped. Absent: `tool_use` when the turn calls tools,
    /// `end_turn` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopReason>,
}

/// How far apart a turn's deltas are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deltas {
    /// A delta every 10 ms: many land in one frame.
    #[default]
    Fast,
    /// A delta every 100 ms: each one is seen on its own.
    Slow,
}

impl Deltas {
    /// The time between two deltas on the stream's virtual clock.
    #[must_use]
    pub const fn interval(self) -> Duration {
        match self {
            Self::Fast => Duration::from_millis(10),
            Self::Slow => Duration::from_millis(100),
        }
    }
}

/// One scripted tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptedToolCall {
    /// The tool's name.
    pub name: String,
    /// The call's JSON arguments, kept as written; absent, the call has none
    /// (`{}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<RawJson>,
    /// The call's id. Absent, one is made: `faux-call-<request>-<position>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl ScriptedToolCall {
    /// A call to `name` with `input` as its arguments.
    #[must_use]
    pub fn new(name: impl Into<String>, input: RawJson) -> Self {
        Self {
            name: name.into(),
            input: Some(input),
            id: None,
        }
    }

    /// The call's arguments as JSON text; `{}` when there are none.
    #[must_use]
    pub fn input_json(&self) -> &str {
        self.input.as_ref().map_or("{}", RawJson::get)
    }
}

/// A scripted error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScriptedError {
    /// An HTTP status, classified as a wire family classifies one: 400
    /// `invalid_request`, 401 `authentication`, 403 `permission_denied`,
    /// 404 `not_found`, 408 `timeout`, 409 `conflict`, 429 `rate_limited`,
    /// 529 `overloaded`, any other 5xx `server`, any other 4xx
    /// `invalid_request`. `timeout`, `conflict`, `rate_limited`, 529 and the
    /// 5xx are retryable; the rest are not.
    Status {
        /// The status code, 400 to 599.
        status: u16,
        /// A code in place of the status's own (for example
        /// `context_overflow` on a 400).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<ApiErrorCode>,
        /// A `retry-after` delay in milliseconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after_ms: Option<u64>,
        /// The message in place of the default one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message: Option<String>,
    },
    /// The provider's `overloaded_error` (529), retryable.
    Overload {
        /// A `retry-after` delay in milliseconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after_ms: Option<u64>,
    },
}

/// The usage a turn reports. Every field defaults: counts to `0`, `cost` to
/// absent (prices unknown), `known` to `true`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default = "UsageSpec::default", deny_unknown_fields)]
pub struct UsageSpec {
    /// Tokens read that were not served from a prompt cache.
    pub input: u64,
    /// Tokens generated.
    pub output: u64,
    /// Tokens read from the prompt cache.
    pub cache_read: u64,
    /// Tokens written into the prompt cache.
    pub cache_write: u64,
    /// Reasoning tokens.
    pub reasoning: u64,
    /// The cost in US dollars. Absent, the usage carries no cost.
    pub cost: Option<CostSpec>,
    /// Whether the provider reported these counts.
    pub known: bool,
}

impl Default for UsageSpec {
    fn default() -> Self {
        Self {
            input: 0,
            output: 0,
            cache_read: 0,
            cache_write: 0,
            reasoning: 0,
            cost: None,
            known: true,
        }
    }
}

/// The cost a scripted usage carries, in US dollars. Every field defaults to
/// `0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CostSpec {
    /// Cost of uncached input tokens.
    pub input: f64,
    /// Cost of output tokens.
    pub output: f64,
    /// Cost of prompt-cache read tokens.
    pub cache_read: f64,
    /// Cost of prompt-cache write tokens.
    pub cache_write: f64,
    /// Total cost.
    pub total: f64,
}

/// A script that cannot be used: a fault of the test that wrote it, not of a
/// provider. It is found when the fake provider is built, before any request.
///
/// This is the crate's second error type beside [`crate::ApiError`], which is
/// the wire error of a model call: a script that does not parse is neither a
/// request nor a provider failing, and a test must hear of it at once.
#[derive(Debug, thiserror::Error)]
pub enum ScriptError {
    /// JSON that is not a script.
    #[error("faux script: {0}")]
    Json(#[from] serde_json::Error),
    /// A `match` that is not a regular expression.
    #[error("faux script: turns[{turn}]: `match` does not compile, `{pattern}`: {source}")]
    Pattern {
        /// The turn's position in `turns`.
        turn: usize,
        /// The pattern as written.
        pattern: String,
        /// Why the pattern does not compile.
        #[source]
        source: regex::Error,
    },
    /// A turn with no `thinking`, `reply`, `tool_calls` and `error`.
    #[error(
        "faux script: turns[{turn}] does nothing: give it a reply, thinking, \
         tool_calls or an error"
    )]
    Empty {
        /// The turn's position in `turns`.
        turn: usize,
    },
    /// `stop: tool_use` on a turn that calls no tool.
    #[error("faux script: turns[{turn}] stops with `tool_use` but calls no tool")]
    ToolUseWithoutToolCall {
        /// The turn's position in `turns`.
        turn: usize,
    },
    /// A `stop` on a turn that calls tools: tool calls end with `tool_use`.
    #[error(
        "faux script: turns[{turn}] calls tools and stops with `{reason}`: \
         tool calls end with `tool_use`, so leave `stop` out"
    )]
    ToolCallsWithStop {
        /// The turn's position in `turns`.
        turn: usize,
        /// The stop reason as written.
        reason: String,
    },
    /// Both an error and a stop reason on one turn.
    #[error("faux script: turns[{turn}] has an error and a stop reason: an error has no stop")]
    StopWithError {
        /// The turn's position in `turns`.
        turn: usize,
    },
    /// A status outside 400 to 599.
    #[error("faux script: turns[{turn}] has status {status}: a scripted status is 400 to 599")]
    Status {
        /// The turn's position in `turns`.
        turn: usize,
        /// The status as written.
        status: u16,
    },
}

impl Turn {
    /// Whether this turn streams anything before an error, a usage or a stop.
    pub(crate) fn has_content(&self) -> bool {
        self.reply.is_some() || self.thinking.is_some() || !self.tool_calls.is_empty()
    }

    /// Checks this turn as a script is compiled.
    pub(crate) fn check(&self, turn: usize) -> Result<(), ScriptError> {
        if !self.has_content() && self.error.is_none() {
            return Err(ScriptError::Empty { turn });
        }
        let tool_use = StopReason::ToolUse;
        match (&self.stop, self.tool_calls.is_empty()) {
            (Some(reason), true) if *reason == tool_use => {
                return Err(ScriptError::ToolUseWithoutToolCall { turn });
            }
            (Some(reason), false) => {
                return Err(ScriptError::ToolCallsWithStop {
                    turn,
                    reason: reason.to_string(),
                });
            }
            _ => {}
        }
        if self.stop.is_some() && self.error.is_some() {
            return Err(ScriptError::StopWithError { turn });
        }
        if let Some(ScriptedError::Status { status, .. }) = self.error
            && !(400..=599).contains(&status)
        {
            return Err(ScriptError::Status { turn, status });
        }
        Ok(())
    }
}

impl Script {
    /// Compiles every turn's pattern and checks every turn.
    pub(crate) fn compile(&self) -> Result<Vec<CompiledTurn>, ScriptError> {
        let mut turns = Vec::with_capacity(self.turns.len());
        for (turn, scripted) in self.turns.iter().enumerate() {
            scripted.check(turn)?;
            let pattern = match &scripted.pattern {
                Some(pattern) => {
                    Some(
                        regex::Regex::new(pattern).map_err(|source| ScriptError::Pattern {
                            turn,
                            pattern: pattern.clone(),
                            source,
                        })?,
                    )
                }
                None => None,
            };
            turns.push(CompiledTurn {
                pattern,
                turn: scripted.clone(),
                spent: AtomicBool::new(false),
            });
        }
        Ok(turns)
    }
}

/// A turn with its pattern compiled and its `once` state.
#[derive(Debug)]
pub(crate) struct CompiledTurn {
    pub(crate) pattern: Option<regex::Regex>,
    pub(crate) turn: Turn,
    spent: AtomicBool,
}

impl CompiledTurn {
    /// Whether this turn answers a request whose last user text is `text`.
    pub(crate) fn matches(&self, text: &str) -> bool {
        self.pattern
            .as_ref()
            .is_none_or(|pattern| pattern.is_match(text))
    }

    /// Whether this turn can answer again: always, unless it is a `once` turn
    /// that has already answered.
    pub(crate) fn unspent(&self) -> bool {
        !self.turn.once || !self.spent.load(Ordering::Acquire)
    }

    /// Takes this turn for one answer: true unless it is a `once` turn that
    /// has already answered.
    pub(crate) fn claim(&self) -> bool {
        !self.turn.once || !self.spent.swap(true, Ordering::AcqRel)
    }
}

impl fmt::Display for Script {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_json() {
            Ok(json) => f.write_str(&json),
            Err(error) => write!(f, "faux script: {error}"),
        }
    }
}
