//! Turning a matched turn into the events of one answer on a virtual clock
//! (`plans/areas/15-models.md`, "The fake provider").
//!
//! Nothing here waits: each event is given the time at which it is due, as
//! time since the stream began, and the stream hands events out as fast as it
//! is polled. The clock is the consumer's: a test that cares about time reads
//! [`crate::ResponseStream::next_due`], and one that does not gets the same
//! events either way.

use std::time::Duration;

use crate::faux::script::{CostSpec, ScriptedError, Turn, UsageSpec};
use crate::{
    ApiError, ApiErrorCode, Block, Cost, Done, RawJson, Request, Role, StopReason, StreamEvent,
    Usage,
};

/// The longest piece a tool call's input is streamed in, in characters.
const INPUT_PIECE_CHARS: usize = 16;

/// One answer as the fake provider streams it.
#[derive(Debug)]
pub(crate) struct Planned {
    /// The events, each with the time since the stream began at which it is
    /// due.
    pub(crate) events: Vec<(Duration, StreamEvent)>,
    /// How the answer ended.
    pub(crate) done: Done,
}

/// Plans the answer of `turn` to `request`. `ordinal` is the position of the
/// request among those this provider answers, from 1; it numbers the request
/// id and the tool call ids.
///
/// A turn that is an `error` alone refuses the request instead: see
/// [`refusal`], which the provider asks first.
pub(crate) fn plan(turn: &Turn, request: &Request, ordinal: u64) -> Planned {
    let request_id = format!("faux-req-{ordinal}");
    let interval = turn.deltas.interval();
    let mut now = Duration::ZERO;
    let mut index: u32 = 0;
    let mut events = Vec::new();
    events.push((
        now,
        StreamEvent::Start {
            model: request.model.clone(),
            request_id: Some(request_id.clone()),
        },
    ));

    if let Some(thinking) = &turn.thinking {
        events.push((now, StreamEvent::ThinkingStart { index }));
        for piece in pieces(thinking) {
            now += interval;
            events.push((
                now,
                StreamEvent::ThinkingDelta {
                    index,
                    delta: piece.to_owned(),
                },
            ));
        }
        events.push((
            now,
            StreamEvent::ThinkingEnd {
                index,
                provider_data: None,
            },
        ));
        index += 1;
    }

    if let Some(reply) = &turn.reply {
        events.push((now, StreamEvent::TextStart { index }));
        for piece in pieces(reply) {
            now += interval;
            events.push((
                now,
                StreamEvent::TextDelta {
                    index,
                    delta: piece.to_owned(),
                },
            ));
        }
        events.push((
            now,
            StreamEvent::TextEnd {
                index,
                provider_data: None,
            },
        ));
        index += 1;
    }

    for (position, call) in turn.tool_calls.iter().enumerate() {
        let id = call
            .id
            .clone()
            .unwrap_or_else(|| format!("faux-call-{ordinal}-{position}"));
        events.push((
            now,
            StreamEvent::ToolUseStart {
                index,
                id,
                name: call.name.clone(),
            },
        ));
        for piece in pieces_of(call.input_json()) {
            now += interval;
            events.push((
                now,
                StreamEvent::ToolInputDelta {
                    index,
                    delta: piece.to_owned(),
                },
            ));
        }
        events.push((
            now,
            StreamEvent::ToolUseEnd {
                index,
                provider_data: None,
            },
        ));
        index += 1;
    }

    if let Some(scripted) = &turn.error {
        let error = api_error(scripted, &request_id);
        events.push((now, StreamEvent::Error(error)));
        return cut(events, turn, &request_id, Done::default());
    }

    let usage = turn
        .usage
        .map(Usage::from)
        .unwrap_or_else(|| estimate(request, turn));
    events.push((now, StreamEvent::Usage(usage)));
    let reason = stop_reason(turn);
    events.push((
        now,
        StreamEvent::Stop {
            reason: reason.clone(),
        },
    ));
    let done = Done {
        raw_usage: RawJson::encode(&usage).ok(),
        stop_raw: Some(reason.to_string()),
    };
    cut(events, turn, &request_id, done)
}

/// The error a turn that is an `error` alone refuses the request with, before
/// any event is streamed; `None` for a turn that streams.
pub(crate) fn refusal(turn: &Turn, request_id: &str) -> Option<ApiError> {
    turn.error
        .as_ref()
        .filter(|_| !turn.has_content())
        .map(|scripted| api_error(scripted, request_id))
}
/// Applies `cut_after`: a stream cut after `n` events keeps the first `n`,
/// ends with a transport error in place of the rest, due when the last kept
/// event was, and reported no terminal metadata.
fn cut(
    mut events: Vec<(Duration, StreamEvent)>,
    turn: &Turn,
    request_id: &str,
    done: Done,
) -> Planned {
    if let Some(n) = turn.cut_after
        && let Ok(n) = usize::try_from(n)
        && n < events.len()
    {
        events.truncate(n);
        let at = events.last().map_or(Duration::ZERO, |(at, _)| *at);
        let error = ApiError::transport(format!("faux: the stream was cut after {n} events"))
            .with_request_id(request_id.to_owned());
        events.push((at, StreamEvent::Error(error)));
        return Planned {
            events,
            done: Done::default(),
        };
    }
    Planned { events, done }
}

/// The stop reason of a turn: the one it gives, or `tool_use` when it calls
/// tools and `end_turn` otherwise.
fn stop_reason(turn: &Turn) -> StopReason {
    turn.stop.clone().unwrap_or(if turn.tool_calls.is_empty() {
        StopReason::EndTurn
    } else {
        StopReason::ToolUse
    })
}

/// The error a scripted error is on the wire.
pub(crate) fn api_error(scripted: &ScriptedError, request_id: &str) -> ApiError {
    match scripted {
        ScriptedError::Status {
            status,
            code,
            retry_after_ms,
            message,
        } => {
            let (mapped, retryable, provider_code) = classify(*status);
            let message = message
                .clone()
                .unwrap_or_else(|| format!("faux: status {status}"));
            let mut error = ApiError::new(code.clone().unwrap_or(mapped), message)
                .with_status(*status)
                .with_retryable(retryable)
                .with_request_id(request_id.to_owned());
            if let Some(provider_code) = provider_code {
                error = error.with_provider_code(provider_code);
            }
            if let Some(retry_after_ms) = *retry_after_ms {
                error = error.with_retry_after_ms(retry_after_ms);
            }
            error
        }
        ScriptedError::Overload { retry_after_ms } => {
            let mut error = ApiError::overloaded("faux: overloaded")
                .with_status(529)
                .with_provider_code("overloaded_error")
                .with_request_id(request_id.to_owned());
            if let Some(retry_after_ms) = *retry_after_ms {
                error = error.with_retry_after_ms(retry_after_ms);
            }
            error
        }
    }
}

/// How a status is classified: the code, whether it is retryable, and the
/// provider's own error type where it has one.
fn classify(status: u16) -> (ApiErrorCode, bool, Option<&'static str>) {
    match status {
        401 => (ApiErrorCode::Authentication, false, None),
        403 => (ApiErrorCode::PermissionDenied, false, None),
        404 => (ApiErrorCode::NotFound, false, None),
        408 => (ApiErrorCode::Timeout, true, None),
        409 => (ApiErrorCode::Conflict, true, None),
        429 => (ApiErrorCode::RateLimited, true, None),
        529 => (ApiErrorCode::Overloaded, true, Some("overloaded_error")),
        500..=599 => (ApiErrorCode::Server, true, None),
        _ => (ApiErrorCode::InvalidRequest, false, None),
    }
}

/// The usage of an answer that reports none: one token per four characters,
/// of what the request carries on the way in and of what the answer carries
/// on the way out, with no cost. It is deterministic for the same request and
/// the same answer, and grows with the conversation, so a budget can be met
/// without a script saying so.
fn estimate(request: &Request, turn: &Turn) -> Usage {
    let mut input: usize = request
        .system
        .iter()
        .map(|section| section.text.chars().count())
        .sum();
    for message in &request.messages {
        input += characters(&message.content);
    }
    let mut output = turn
        .thinking
        .as_ref()
        .map_or(0, |text| text.chars().count())
        + turn.reply.as_ref().map_or(0, |text| text.chars().count());
    for call in &turn.tool_calls {
        output += call.input_json().chars().count();
    }
    Usage {
        input: tokens(input),
        output: tokens(output),
        cache_read: 0,
        cache_write: 0,
        reasoning: 0,
        cost: None,
        known: true,
    }
}

fn tokens(chars: usize) -> u64 {
    u64::try_from(chars / 4).unwrap_or(u64::MAX)
}

/// The characters of the text in `blocks`: text blocks, a tool call's
/// arguments, and the content of tool results, recursively.
fn characters(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|block| match block {
            Block::Text(text) => text.text.chars().count(),
            Block::ToolUse(call) => call.input.get().chars().count(),
            Block::ToolResult(result) => characters(&result.content),
            _ => 0,
        })
        .sum()
}

/// The text a turn's `match` is tried against: the text blocks of the last
/// `user` message, those inside `tool_result` blocks included, joined with
/// line breaks; empty when there is no `user` message.
pub(crate) fn last_user_text(request: &Request) -> String {
    request
        .messages
        .iter()
        .rev()
        .find(|message| message.role == Role::User)
        .map(|message| texts(&message.content).join("\n"))
        .unwrap_or_default()
}

fn texts(blocks: &[Block]) -> Vec<String> {
    let mut found = Vec::new();
    for block in blocks {
        match block {
            Block::Text(text) => found.push(text.text.clone()),
            Block::ToolResult(result) => found.extend(texts(&result.content)),
            _ => {}
        }
    }
    found
}

/// Splits text into the pieces it streams as: a word with the white space
/// that follows it, up to the next word. `"Hello  world\n"` gives
/// `"Hello  "` and `"world\n"`; leading white space is a piece of its own.
fn pieces(text: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, piece)) = chars.next() {
        let end = at + piece.len_utf8();
        let last_of_its_run = chars.peek().is_none_or(|(_, next)| !next.is_whitespace());
        if piece.is_whitespace() && last_of_its_run {
            pieces.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        pieces.push(&text[start..]);
    }
    pieces
}

/// Splits text into pieces of at most [`INPUT_PIECE_CHARS`] characters each,
/// never inside a character.
fn pieces_of(text: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut count = 0;
    for (at, piece) in text.char_indices() {
        count += 1;
        if count == INPUT_PIECE_CHARS {
            pieces.push(&text[start..at + piece.len_utf8()]);
            start = at + piece.len_utf8();
            count = 0;
        }
    }
    if start < text.len() {
        pieces.push(&text[start..]);
    }
    pieces
}

impl From<UsageSpec> for Usage {
    fn from(spec: UsageSpec) -> Self {
        Self {
            input: spec.input,
            output: spec.output,
            cache_read: spec.cache_read,
            cache_write: spec.cache_write,
            reasoning: spec.reasoning,
            cost: spec.cost.map(Cost::from),
            known: spec.known,
        }
    }
}

impl From<CostSpec> for Cost {
    fn from(spec: CostSpec) -> Self {
        Self {
            input: spec.input,
            output: spec.output,
            cache_read: spec.cache_read,
            cache_write: spec.cache_write,
            total: spec.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_carry_their_trailing_white_space() {
        assert_eq!(pieces("Hello  world\n"), ["Hello  ", "world\n"]);
        assert_eq!(pieces("one two three"), ["one ", "two ", "three"]);
        assert_eq!(pieces("  leading"), ["  ", "leading"]);
        assert_eq!(pieces(" "), [" "]);
        assert_eq!(pieces(""), Vec::<&str>::new());
        assert_eq!(pieces("trailing  "), ["trailing  "]);
        assert_eq!(pieces("a\n\nb c\td"), ["a\n\n", "b ", "c\t", "d"]);
    }

    #[test]
    fn pieces_never_split_a_character() {
        let text = "ééééééééééééééééé xy";
        let pieces = pieces_of(text);
        assert_eq!(pieces.concat(), text);
        assert!(
            pieces
                .iter()
                .all(|piece| piece.chars().count() <= INPUT_PIECE_CHARS)
        );
        assert_eq!(pieces, ["éééééééééééééééé", "é xy"]);
        assert_eq!(pieces_of("{}"), ["{}"]);
        assert_eq!(pieces_of(""), Vec::<&str>::new());
    }

    #[test]
    fn statuses_are_classified_as_a_family_classifies_them() {
        for (status, code, retryable, provider) in [
            (400, ApiErrorCode::InvalidRequest, false, None),
            (401, ApiErrorCode::Authentication, false, None),
            (402, ApiErrorCode::InvalidRequest, false, None),
            (403, ApiErrorCode::PermissionDenied, false, None),
            (404, ApiErrorCode::NotFound, false, None),
            (408, ApiErrorCode::Timeout, true, None),
            (409, ApiErrorCode::Conflict, true, None),
            (413, ApiErrorCode::InvalidRequest, false, None),
            (429, ApiErrorCode::RateLimited, true, None),
            (500, ApiErrorCode::Server, true, None),
            (503, ApiErrorCode::Server, true, None),
            (
                529,
                ApiErrorCode::Overloaded,
                true,
                Some("overloaded_error"),
            ),
            (599, ApiErrorCode::Server, true, None),
        ] {
            assert_eq!(classify(status), (code, retryable, provider), "{status}");
        }
    }

    #[test]
    fn the_last_user_text_includes_tool_results_and_ignores_the_assistant() {
        let request = Request::new(
            crate::ModelRef::new("faux", "faux-1"),
            vec![
                crate::Message::user_text("first question"),
                crate::Message::assistant_text("an answer"),
                crate::Message::user(vec![Block::tool_result(
                    "call_1",
                    vec![
                        Block::text("it is"),
                        Block::tool_result("nested", vec![Block::text("15°C")], false),
                    ],
                    false,
                )]),
                crate::Message::assistant_text("last assistant"),
            ],
        );
        assert_eq!(last_user_text(&request), "it is\n15°C");
        let empty = Request::new(crate::ModelRef::new("faux", "faux-1"), vec![]);
        assert_eq!(last_user_text(&empty), "");
    }

    #[test]
    fn the_estimate_counts_a_token_per_four_characters() {
        let request = Request::new(
            crate::ModelRef::new("faux", "faux-1"),
            vec![crate::Message::user_text("0123456789")],
        );
        let turn: Turn = serde_json::from_str(r#"{"reply":"abcdefgh"}"#).unwrap();
        assert_eq!(
            estimate(&request, &turn),
            Usage {
                input: 2,
                output: 2,
                cache_read: 0,
                cache_write: 0,
                reasoning: 0,
                cost: None,
                known: true,
            }
        );
    }
}
