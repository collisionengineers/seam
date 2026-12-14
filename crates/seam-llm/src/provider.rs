//! What a model stream is: the two traits the agent loop, the scheduler and
//! every wire family share (`plans/areas/15-models.md`, "One streaming event"
//! and "Retries and the scheduler").
//!
//! A [`Provider`] answers one [`Request`] with a [`ResponseStream`]: the
//! [`StreamEvent`]s of one answer, in order, then the end, told by [`Done`].
//! A request refused before any event is an `Err`, which is where a scheduler
//! retries and a budget gate refuses; a failure after events have streamed is
//! an `Error` event and the stream ends. Neither trait needs an asynchronous
//! runtime: [`ResponseStream::poll_next`] is a poll, and the scripted stream of
//! the fake provider ([`crate::faux`]) is ready at the first poll, so a test
//! drives it with a no-op waker.
//!
//! The example drives a stream without a runtime, as the loop's tests do:
//!
//! ```
//! use std::future::Future;
//! use std::pin::Pin;
//! use std::task::{Context, Poll, Waker};
//! use seam_llm::faux::{Faux, Script};
//! use seam_llm::{Message, ModelRef, Provider, Request, ResponseStreamExt};
//!
//! fn ready<F: Future>(future: F) -> F::Output {
//!     let mut future = Box::pin(future);
//!     let mut context = Context::from_waker(Waker::noop());
//!     for _ in 0..1_000 {
//!         if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
//!             return output;
//!         }
//!     }
//!     panic!("the future waits for a wake that nothing gives")
//! }
//!
//! let faux = Faux::new(Script::parse(r#"{"turns":[{"match":"hello","reply":"Hi."}]}"#)?)?;
//! let provider: Box<dyn Provider> = Box::new(faux);
//! let request = Request::new(ModelRef::new("faux", "faux-1"), vec![Message::user_text("hello")]);
//! let mut stream = ready(provider.stream(&request))?;
//! let collected = ready(stream.collect());
//! assert_eq!(collected.events.len(), 6);
//! assert_eq!(collected.done.stop_raw.as_deref(), Some("end_turn"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use crate::{ApiError, Done, FamilyId, Request, StreamEvent};

/// An owned future, as [`Provider::stream`] returns one.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// An owned response stream, as [`Provider::stream`] returns one.
pub type BoxStream<'a> = Box<dyn ResponseStream + Send + 'a>;

/// One model answer in progress: its events in order, then its end.
///
/// Dropping a stream cancels the request it answers; a stream is never polled
/// again after it has answered `None`.
pub trait ResponseStream: Send + Unpin {
    /// The next event, or `None` once the stream has ended.
    fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<Option<StreamEvent>>;

    /// For a stream whose timing is scripted, the virtual time since the
    /// stream began at which the next event is due. `None` when the stream has
    /// ended, and for a stream whose timing is not scripted: its next event is
    /// due as soon as it is polled.
    fn next_due(&self) -> Option<Duration> {
        None
    }

    /// How the stream ended, once [`Self::poll_next`] has answered `None`;
    /// `None` before that.
    fn done(&self) -> Option<&Done>;
}

/// [`ResponseStream`] as futures, for any stream: [`ResponseStreamExt::next`]
/// for one event and [`ResponseStreamExt::collect`] for the whole answer.
pub trait ResponseStreamExt: ResponseStream {
    /// A future for [`ResponseStream::poll_next`]: the next event, or `None`
    /// at the end.
    fn next(&mut self) -> Next<'_, Self> {
        Next { stream: self }
    }

    /// A future that drives the stream to its end and gives every event with
    /// its [`Done`]. It is ready at the first poll for a stream that is.
    fn collect(&mut self) -> Collect<'_, Self> {
        Collect {
            stream: self,
            events: Vec::new(),
        }
    }
}

impl<S: ?Sized + ResponseStream> ResponseStreamExt for S {}

/// The future behind [`ResponseStreamExt::next`].
#[derive(Debug)]
pub struct Next<'a, S: ?Sized> {
    stream: &'a mut S,
}

impl<S: ?Sized + ResponseStream> Future for Next<'_, S> {
    type Output = Option<StreamEvent>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        ResponseStream::poll_next(self.get_mut().stream, cx)
    }
}

/// What a finished stream gave: every event, and how it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Collected {
    /// Every event of the stream, in order.
    pub events: Vec<StreamEvent>,
    /// The stream's terminal metadata (all absent for a stream that was cut).
    pub done: Done,
}

/// The future behind [`ResponseStreamExt::collect`].
#[derive(Debug)]
pub struct Collect<'a, S: ?Sized> {
    stream: &'a mut S,
    events: Vec<StreamEvent>,
}

impl<S: ?Sized + ResponseStream> Future for Collect<'_, S> {
    type Output = Collected;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        loop {
            match ResponseStream::poll_next(this.stream, cx) {
                Poll::Ready(Some(event)) => this.events.push(event),
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => {
                    return Poll::Ready(Collected {
                        events: std::mem::take(&mut this.events),
                        done: this.stream.done().cloned().unwrap_or_default(),
                    });
                }
            }
        }
    }
}

/// A source of model answers: a wire family over an endpoint, the fake
/// provider, or a scheduler in front of either.
pub trait Provider: Send + Sync {
    /// The wire family this provider speaks.
    fn family(&self) -> FamilyId;
    /// Starts the answer to `request`.
    ///
    /// `Err` is a request refused before any event was streamed. The stream
    /// that follows ends with a `Stop` event, or with an `Error` event when
    /// something failed after events had streamed.
    fn stream(&self, request: &Request) -> BoxFuture<'_, Result<BoxStream<'_>, ApiError>>;
}
