//! The fake provider: a `faux` family whose answers are scripted, for unit,
//! end-to-end and client tests (`plans/areas/15-models.md`, "The fake
//! provider"; `plans/02-repo-and-toolchain.md`, "Tests").
//!
//! It costs nothing, needs no network and behaves the same on every run and
//! every platform. A [`Script`] is a JSON data file (or a [`Script`] built in
//! code) that says what to stream, with what timing, which errors and which
//! usage; [`Faux`] plays it through [`Provider`], the trait
//! the agent loop, the scheduler and the real families share. The fixtures in
//! `fixtures/faux/` are ready-made conversations for the areas that test
//! against it.
//!
//! # How a request is answered
//!
//! - The turns of the script are tried in order. The first unspent turn whose
//!   `match` (a regular expression) matches the **last user text** answers;
//!   a turn without `match` matches every request, so one placed last is the
//!   fallback. The last user text is the text of the last `user` message: its
//!   text blocks in order, those inside `tool_result` blocks included, joined
//!   with line breaks. A turn with `once: true` is spent after one answer, so
//!   the next matching request goes on to the next turn: a failure, then a
//!   success.
//! - No turn matching is a request refused before any event, with
//!   `invalid_request` and the text that matched nothing: a script with a gap
//!   fails the test that uses it, loudly.
//! - The answer streams `start`, then `thinking`, `text` and `tool_use`
//!   blocks in that order (text word by word, tool input in pieces of a few
//!   characters), then `usage` and `stop`. An `error` with content ends the
//!   stream after the content with an `error` event; alone it refuses the
//!   request at once, as a wire family refuses a 4xx or a 5xx before any
//!   byte is streamed. `cut_after` delivers only that many events and ends
//!   with a transport error, the same ones in the same order every time.
//! - Time is virtual: each event is due at a time since the stream began that
//!   [`crate::ResponseStream::next_due`] reports (`fast`: a delta every
//!   10 ms; `slow`: every 100 ms), and the stream is ready at the first poll.
//!   A test never sleeps, and one that ignores time gets the same events.
//! - Usage is the turn's, or estimated from the sizes of the request and the
//!   answer (one token per four characters, no cost).
//!
//! A conversation driven through the public API, as a loop test drives one:
//!
//! ```
//! use seam_llm::faux::{Faux, Script};
//! use seam_llm::{Block, Message, ModelRef, RawJson, Request, StreamEvent};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let script = Script::parse(r#"{
//!     "turns": [
//!         { "match": "weather", "tool_calls": [
//!             { "name": "weather", "input": {"city":"Paris"} } ] },
//!         { "match": "15", "reply": "It is 15 degrees in Paris." }
//!     ]
//! }"#)?;
//! let faux = Faux::new(script)?;
//! let mut history = vec![Message::user_text("What is the weather in Paris?")];
//! let request = Request::new(ModelRef::new("faux", "faux-1"), history.clone());
//! let mut stream = faux.open(&request)?;
//! let mut input = String::new();
//! while let Some((_, event)) = stream.next_event() {
//!     match event {
//!         StreamEvent::ToolUseStart { id, name, .. } => println!("call {id}: {name}"),
//!         StreamEvent::ToolInputDelta { delta, .. } => input.push_str(&delta),
//!         StreamEvent::Stop { reason } => println!("stop: {reason}"),
//!         _ => {}
//!     }
//! }
//! // The input arrives exactly as the script wrote it.
//! assert_eq!(input, r#"{"city":"Paris"}"#);
//! // The loop runs the tool and appends the assistant answer and the result.
//! history.push(Message::assistant(vec![Block::tool_use(
//!     "faux-call-1-0", "weather", RawJson::from_text(input)?,
//! )]));
//! history.push(Message::user(vec![Block::tool_result(
//!     "faux-call-1-0", vec![Block::text("15 degrees, clear")], false,
//! )]));
//! let second = Request::new(ModelRef::new("faux", "faux-1"), history);
//! let collected = seam_llm::faux::drive(&mut faux.open(&second)?);
//! assert_eq!(collected.done.stop_raw.as_deref(), Some("end_turn"));
//! # Ok(())
//! # }
//! ```
//!
//! [`drive`] is the harness for tests that have no executor: it polls a
//! stream to its end without a runtime. A test with one (a loop under
//! `tokio`, or a committer's reply from another task) awaits
//! [`ResponseStreamExt::next`] or [`ResponseStreamExt::collect`] instead;
//! the fake provider's futures are ready at the first poll either way.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use crate::faux::schedule::{Planned, last_user_text, plan, refusal};
use crate::faux::script::CompiledTurn;
use crate::{
    ApiError, ApiErrorCode, BoxFuture, BoxStream, Collected, Done, FamilyId, Provider, Request,
    ResponseStream, ResponseStreamExt, StreamEvent,
};

pub mod script;

mod schedule;

pub use script::{
    CostSpec, Deltas, Script, ScriptError, ScriptedError, ScriptedToolCall, Turn, UsageSpec,
};

/// The scripted fake provider.
///
/// It is `Send + Sync`: one provider serves any number of requests from any
/// number of tasks, in the order they ask. The same script and the same
/// sequence of requests give the same events every time.
#[derive(Debug)]
pub struct Faux {
    script: Script,
    turns: Vec<CompiledTurn>,
    answered: AtomicU64,
    asked: Mutex<Vec<Request>>,
}

impl Faux {
    /// A provider playing `script`.
    ///
    /// # Errors
    ///
    /// Returns an error if a turn of the script cannot be used: a `match`
    /// that does not compile, a turn that does nothing, a `stop` that
    /// contradicts the turn's content, or a status outside 400 to 599.
    pub fn new(script: Script) -> Result<Self, ScriptError> {
        let turns = script.compile()?;
        Ok(Self {
            script,
            turns,
            answered: AtomicU64::new(0),
            asked: Mutex::new(Vec::new()),
        })
    }

    /// A provider playing the script in `json`.
    ///
    /// # Errors
    ///
    /// Returns an error if `json` is not a script, or one a provider cannot
    /// play ([`Faux::new`]).
    pub fn parse(json: &str) -> Result<Self, ScriptError> {
        Self::new(Script::parse(json)?)
    }

    /// The script this provider plays.
    #[must_use]
    pub fn script(&self) -> &Script {
        &self.script
    }

    /// The turn that would answer a request whose last user text is `text`:
    /// the first unspent turn that matches, or `None` when no turn does (a
    /// request with that text is then refused). Nothing is spent and no
    /// counter moves: this only looks.
    #[must_use]
    pub fn turn_for(&self, text: &str) -> Option<&Turn> {
        self.turns
            .iter()
            .find(|compiled| compiled.matches(text) && compiled.unspent())
            .map(|compiled| &compiled.turn)
    }

    /// Every request this provider was asked, in the order it was asked,
    /// refused ones included.
    #[must_use]
    pub fn requests(&self) -> Vec<Request> {
        asked(&self.asked).clone()
    }

    /// How many requests this provider answered: streamed, or refused by the
    /// error of the turn that matched. A request no turn matches is not
    /// counted.
    #[must_use]
    pub fn answered(&self) -> u64 {
        self.answered.load(Ordering::Acquire)
    }

    /// Starts the answer to `request`, without boxing it.
    ///
    /// # Errors
    ///
    /// Returns an error if no turn of the script matches the request's last
    /// user text, or if the turn that matches refuses the request before any
    /// event: an `error` alone.
    //
    // `ApiError` is the crate's wire error of a model call (L1), 136 bytes
    // and carried by value on purpose, as `Provider::stream` carries it: a
    // refusal here and a refusal from any other provider are the same type.
    #[allow(clippy::result_large_err)]
    pub fn open(&self, request: &Request) -> Result<FauxStream, ApiError> {
        asked(&self.asked).push(request.clone());
        let text = last_user_text(request);
        let compiled = self
            .turns
            .iter()
            .filter(|compiled| compiled.matches(&text))
            .find(|compiled| compiled.claim())
            .ok_or_else(|| no_turn_matches(&text))?;
        let ordinal = self.answered.fetch_add(1, Ordering::AcqRel) + 1;
        if let Some(error) = refusal(&compiled.turn, &format!("faux-req-{ordinal}")) {
            return Err(error);
        }
        Ok(FauxStream::new(plan(&compiled.turn, request, ordinal)))
    }
}

/// The guard of the provider's record of requests, poison or not: a panic in
/// a test that used the provider must not hide the requests from the next one.
fn asked(asked: &Mutex<Vec<Request>>) -> MutexGuard<'_, Vec<Request>> {
    asked.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The error a request nothing in the script answers is refused with.
fn no_turn_matches(text: &str) -> ApiError {
    const SHOWN: usize = 80;
    let shown: String = text.chars().take(SHOWN).collect();
    let more = if text.chars().nth(SHOWN).is_some() {
        "…"
    } else {
        ""
    };
    ApiError::new(
        ApiErrorCode::InvalidRequest,
        format!(
            "faux: no turn of the script matches the last user text `{shown}{more}`: \
             add a turn for it, or a turn without `match` as the fallback"
        ),
    )
}

impl Provider for Faux {
    fn family(&self) -> FamilyId {
        FamilyId::Faux
    }

    fn stream(&self, request: &Request) -> BoxFuture<'_, Result<BoxStream<'_>, ApiError>> {
        Box::pin(std::future::ready(
            self.open(request)
                .map(|stream| Box::new(stream) as BoxStream<'_>),
        ))
    }
}

/// One scripted answer, ready at the first poll.
///
/// Its events are due on a virtual clock that starts at the stream's first
/// event; [`ResponseStream::next_due`] says when the next one is due. The
/// clock does not wait: a consumer that polls gets the next event at once.
#[derive(Debug)]
pub struct FauxStream {
    events: VecDeque<(Duration, StreamEvent)>,
    done: Option<Done>,
}

impl FauxStream {
    fn new(planned: Planned) -> Self {
        Self {
            events: planned.events.into(),
            done: Some(planned.done),
        }
    }

    /// The next event with the time since the stream began at which it is
    /// due, or `None` once the stream has ended.
    pub fn next_event(&mut self) -> Option<(Duration, StreamEvent)> {
        self.events.pop_front()
    }

    /// The events still to come with their times, without taking any.
    pub fn pending(&self) -> impl Iterator<Item = (Duration, &StreamEvent)> {
        self.events.iter().map(|(at, event)| (*at, event))
    }
}

impl ResponseStream for FauxStream {
    fn poll_next(&mut self, _cx: &mut Context<'_>) -> Poll<Option<StreamEvent>> {
        Poll::Ready(self.events.pop_front().map(|(_, event)| event))
    }

    fn next_due(&self) -> Option<Duration> {
        self.events.front().map(|(at, _)| *at)
    }

    fn done(&self) -> Option<&Done> {
        if self.events.is_empty() {
            self.done.as_ref()
        } else {
            None
        }
    }
}

/// Drives a stream to its end without a runtime: every event, and how the
/// stream ended. It is for a stream that is ready at the first poll, as the
/// fake provider's is; a test with an executor awaits the stream's own
/// futures instead.
///
/// # Panics
///
/// If the stream is not ready after a thousand polls: it waits for a wake
/// that a no-op waker never gives.
#[must_use]
pub fn drive<S: ?Sized + ResponseStream>(stream: &mut S) -> Collected {
    use std::future::Future;
    use std::task::Waker;

    const POLLS: usize = 1_000;
    let mut future = Box::pin(stream.collect());
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..POLLS {
        if let Poll::Ready(collected) = future.as_mut().poll(&mut context) {
            return collected;
        }
    }
    panic!("faux: a stream did not end: it waits for a wake that nothing gives");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_provider_is_shared_between_tasks_and_the_stream_is_unpinned() {
        fn is_send_sync<T: Send + Sync>() {}
        fn is_send<T: Send>() {}
        fn is_unpin<T: Unpin>() {}
        is_send_sync::<Faux>();
        is_send_sync::<Script>();
        is_send::<FauxStream>();
        is_unpin::<FauxStream>();
        is_send::<BoxStream<'static>>();
        is_send::<BoxFuture<'static, ()>>();
    }

    #[test]
    fn a_turn_that_nothing_matches_is_refused_with_the_text() {
        let faux = Faux::parse(r#"{"turns":[{"match":"a","reply":"x"}]}"#).unwrap();
        let request = Request::new(
            crate::ModelRef::new("faux", "faux-1"),
            vec![crate::Message::user_text("b")],
        );
        let error = faux.open(&request).unwrap_err();
        assert_eq!(error.code, ApiErrorCode::InvalidRequest);
        assert_eq!(
            error.message,
            "faux: no turn of the script matches the last user text `b`: add a turn for it, \
             or a turn without `match` as the fallback"
        );
        assert_eq!(faux.answered(), 0);
        assert_eq!(faux.requests(), vec![request]);
    }

    #[test]
    fn a_turn_refused_by_its_error_is_answered_and_counted() {
        let faux = Faux::parse(r#"{"turns":[{"error":{"kind":"overload"}}]}"#).unwrap();
        let request = Request::new(
            crate::ModelRef::new("faux", "faux-1"),
            vec![crate::Message::user_text("anything")],
        );
        let error = faux.open(&request).unwrap_err();
        assert_eq!(error.code, ApiErrorCode::Overloaded);
        assert_eq!(error.request_id.as_deref(), Some("faux-req-1"));
        assert_eq!(faux.answered(), 1);
    }

    #[test]
    fn a_long_text_is_shown_cut_in_the_refusal() {
        let text: String = "é".repeat(100);
        let error = no_turn_matches(&text);
        assert!(
            error
                .message
                .contains(&format!("`{}…`: add a turn", "é".repeat(80))),
            "{}",
            error.message
        );
        let exact = no_turn_matches(&"é".repeat(80));
        assert!(exact.message.contains(&"é".repeat(80)), "{}", exact.message);
        assert!(!exact.message.contains('…'), "{}", exact.message);
        let shown: String = error
            .message
            .split('`')
            .nth(1)
            .unwrap_or_default()
            .trim_end_matches('…')
            .to_owned();
        assert_eq!(shown.chars().count(), 80);
    }
}
