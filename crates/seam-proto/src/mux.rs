//! The streams of one connection on a byte stream and their flow control
//! (`plans/areas/10-protocol.md`, "Framing"). [`Mux`] does no I/O: it is given
//! the bytes that arrived and appends the bytes to send to a buffer of the
//! caller. Which stream sends next, and how much may wait to be written, is the
//! write scheduler's business, not its own.
//!
//! # Opening and closing
//!
//! Stream 0 is control and is always there. A data stream is opened by a control
//! request. The side that sends the request calls [`Mux::open`], which picks the
//! number, before the request goes out; the side that reads it calls
//! [`Mux::accept`] with that number, in the order the requests arrive and before
//! it answers. The side that opened the byte stream picks odd numbers, the other
//! even ones; a number is used once.
//!
//! A new stream has no credit either way. The side that accepted may call
//! [`Mux::grant`] and [`Mux::send`] at any time after [`Mux::accept`]. The side
//! that asked does neither, not even to end its direction, until the answer says
//! that the peer has the stream: a grant or data for a stream that the peer
//! never had is a protocol error. If the answer is a refusal, it resets the
//! stream.
//!
//! Either side ends its own direction with [`Boundary::End`] and goes on
//! receiving until the other ends too. [`Mux::reset`] abandons both directions;
//! what has arrived on the stream is then to be dropped, as after
//! [`Event::Reset`]. A stream is gone once both have ended and what arrived has
//! been consumed, or once either side reset it; what is still on its way for it
//! is ignored.
//!
//! # What a peer can make this side hold
//!
//! A peer that sends more than its credit, data on a stream that was never
//! opened or after its own end, or malformed frames ends the connection. So the
//! most held here is `max_streams` entries of a fixed size, one unfinished frame
//! and one unfinished control message of at most `max_message_bytes`; the data
//! handed to the caller and not yet consumed is at most the sum of the grants.
//! A peer that never grants credit makes [`Mux::send`] take nothing: no data
//! waits here.
//!
//! # The order of what is written
//!
//! [`Mux::flush`] gives the credit and reset frames that are due. A caller
//! writes them ahead of its next control message, so that a request for a new
//! stream never overtakes the reset that made room for it. A reset never
//! overtakes the control message that asked for its stream: the peer would
//! ignore the reset and then keep the stream for good.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::frame::{Boundary, Decoder, Frame, StreamId, max_payload};
use crate::hello::Limits;
use crate::{Error, LimitData, LimitKind};

/// Which end of the byte stream this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The side that opened the byte stream. It picks odd stream numbers.
    Connector,
    /// The side that was connected to. It picks even stream numbers.
    Acceptor,
}

/// Something the peer did that the caller has to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A whole control message, as the bytes that arrived.
    Control(Vec<u8>),
    /// A control message was longer than `max_message_bytes` and is dropped. The
    /// error is `limit_exceeded`; the connection stays.
    ControlTooLarge(Error),
    /// Data of a stream. It counts against the stream's grant until
    /// [`Mux::consume`] is told that it has been dealt with.
    Data {
        /// The stream.
        stream: StreamId,
        /// The bytes of one frame; empty only with [`Boundary::End`].
        payload: Vec<u8>,
        /// Whether the message, or the peer's direction, ends here.
        boundary: Boundary,
    },
    /// The peer granted credit on a stream this side has not ended.
    Writable {
        /// The stream.
        stream: StreamId,
    },
    /// The peer abandoned a stream. It is gone; what arrived on it is of no use.
    Reset {
        /// The stream.
        stream: StreamId,
    },
}

#[derive(Debug)]
struct Stream {
    /// This side has not sent its end.
    send_open: bool,
    /// The peer has not sent its end.
    recv_open: bool,
    /// This side reset the stream and the frame is still to be written.
    reset: bool,
    /// The bytes this side may still send.
    send_credit: u32,
    /// All this side has granted and not had back: `allowed + due + held`.
    window: u32,
    /// The bytes the peer may still send.
    allowed: u32,
    /// Granted and not yet written out in a credit frame.
    due: u32,
    /// Arrived and not yet consumed.
    held: u32,
}

impl Stream {
    fn new() -> Self {
        Self {
            send_open: true,
            recv_open: true,
            reset: false,
            send_credit: 0,
            window: 0,
            allowed: 0,
            due: 0,
            held: 0,
        }
    }

    fn done(&self) -> bool {
        !self.send_open && !self.recv_open && !self.reset && self.held == 0
    }
}

/// The framing of one connection: see the module's documentation.
#[derive(Debug)]
pub struct Mux {
    side: Side,
    decoder: Decoder,
    max_payload: u32,
    max_streams: u64,
    max_message: usize,
    streams: BTreeMap<StreamId, Stream>,
    /// The next number this side picks; `None` when they are used up.
    next: Option<u32>,
    /// The highest number of the peer's that was accepted or refused.
    peer_last: u32,
    message: Vec<u8>,
    /// The rest of a control message that was too long is being dropped.
    skipping: bool,
    failed: Option<Error>,
}

impl Mux {
    /// The framing of a new connection with these limits.
    #[must_use]
    pub fn new(side: Side, limits: &Limits) -> Self {
        let mut mux = Self {
            side,
            decoder: Decoder::new(limits.max_frame_bytes),
            max_payload: 0,
            max_streams: 0,
            max_message: 0,
            streams: BTreeMap::new(),
            next: Some(match side {
                Side::Connector => 1,
                Side::Acceptor => 2,
            }),
            peer_last: 0,
            message: Vec::new(),
            skipping: false,
            failed: None,
        };
        mux.set_limits(limits);
        mux
    }

    /// Takes the limits that `hello` stated. Streams already open stay, even
    /// above a lower `max_streams`.
    pub fn set_limits(&mut self, limits: &Limits) {
        self.decoder.set_max_frame_bytes(limits.max_frame_bytes);
        self.max_payload = max_payload(limits.max_frame_bytes);
        self.max_streams = limits.max_streams;
        self.max_message = usize::try_from(limits.max_message_bytes).unwrap_or(usize::MAX);
    }

    /// The number of data streams this side still keeps.
    #[must_use]
    pub fn streams(&self) -> usize {
        self.streams.len()
    }

    /// Reads from what arrived up to the next event. Takes from the front of
    /// `input` what it used; call it again until it gives `None`, which means
    /// that all of `input` is taken.
    ///
    /// # Errors
    ///
    /// `protocol_error`: the connection is to be closed. Nothing more is read,
    /// and the same error is given again.
    pub fn receive(&mut self, input: &mut &[u8]) -> Result<Option<Event>, Error> {
        if let Some(failed) = &self.failed {
            return Err(failed.clone());
        }
        let event = self.read(input);
        if let Err(error) = &event {
            self.failed = Some(error.clone());
            self.message = Vec::new();
        }
        event
    }

    fn read(&mut self, input: &mut &[u8]) -> Result<Option<Event>, Error> {
        while let Some(frame) = self.decoder.decode(input)? {
            let event = match frame {
                Frame::Data {
                    stream: StreamId::CONTROL,
                    boundary,
                    payload,
                } => self.on_control(payload, boundary),
                Frame::Data {
                    stream,
                    boundary,
                    payload,
                } => self.on_data(stream, payload, boundary)?,
                Frame::Credit { stream, bytes } => self.on_credit(stream, bytes)?,
                Frame::Reset { stream } => self.on_reset(stream),
            };
            if event.is_some() {
                return Ok(event);
            }
        }
        Ok(None)
    }

    fn on_control(&mut self, payload: Vec<u8>, boundary: Boundary) -> Option<Event> {
        let last = boundary != Boundary::More;
        if self.skipping {
            self.skipping = !last;
            return None;
        }
        // `message` is never longer than the limit, unless the limit was lowered.
        if payload.len() > self.max_message.saturating_sub(self.message.len()) {
            self.message = Vec::new();
            self.skipping = !last;
            return Some(Event::ControlTooLarge(over(
                LimitKind::MessageBytes,
                self.max_message as u64,
            )));
        }
        if self.message.is_empty() {
            self.message = payload;
        } else {
            self.message.extend_from_slice(&payload);
        }
        last.then(|| Event::Control(std::mem::take(&mut self.message)))
    }

    fn on_data(
        &mut self,
        id: StreamId,
        payload: Vec<u8>,
        boundary: Boundary,
    ) -> Result<Option<Event>, Error> {
        let spent = self.spent(id);
        let Some(stream) = self.streams.get_mut(&id) else {
            if spent {
                // It was on its way when the stream went.
                return Ok(None);
            }
            return Err(Error::protocol_error(format!(
                "data on {id}, which was never opened"
            )));
        };
        if stream.reset {
            return Ok(None);
        }
        if !stream.recv_open {
            return Err(Error::protocol_error(format!("data on {id} after its end")));
        }
        let len = u32::try_from(payload.len()).unwrap_or(u32::MAX);
        let Some(allowed) = stream.allowed.checked_sub(len) else {
            return Err(Error::protocol_error(format!(
                "{len} bytes on {id}, which had credit for {}",
                stream.allowed
            )));
        };
        stream.allowed = allowed;
        stream.held += len;
        if boundary == Boundary::End {
            stream.recv_open = false;
            stream.due = 0;
        }
        self.drop_if_done(id);
        Ok(Some(Event::Data {
            stream: id,
            payload,
            boundary,
        }))
    }

    fn on_credit(&mut self, id: StreamId, bytes: NonZeroU32) -> Result<Option<Event>, Error> {
        let spent = self.spent(id);
        let Some(stream) = self.streams.get_mut(&id) else {
            if spent {
                return Ok(None);
            }
            return Err(Error::protocol_error(format!(
                "credit for {id}, which was never opened"
            )));
        };
        if stream.reset {
            return Ok(None);
        }
        stream.send_credit = stream
            .send_credit
            .checked_add(bytes.get())
            .ok_or_else(|| Error::protocol_error(format!("more credit for {id} than fits")))?;
        Ok(stream.send_open.then_some(Event::Writable { stream: id }))
    }

    fn on_reset(&mut self, id: StreamId) -> Option<Event> {
        // A reset for a stream that is not here asks for nothing: it may have
        // crossed this side's own reset, or a refusal of the request.
        let stream = self.streams.remove(&id)?;
        (!stream.reset).then_some(Event::Reset { stream: id })
    }

    /// Opens a stream that this side is about to ask for.
    ///
    /// # Errors
    ///
    /// `limit_exceeded` at `max_streams`; `internal` when this connection has no
    /// number left.
    pub fn open(&mut self) -> Result<StreamId, Error> {
        self.room()?;
        let id = self
            .next
            .ok_or_else(|| Error::internal("the stream numbers of this connection are used up"))?;
        self.next = id.checked_add(2);
        self.streams.insert(StreamId(id), Stream::new());
        Ok(StreamId(id))
    }

    /// Opens the stream that a request of the peer's names. Its number is used up
    /// by this call, whether it succeeds or hits the limit.
    ///
    /// # Errors
    ///
    /// `invalid_params` if the number is not one the peer picks, or was used
    /// before (a stream is opened once); `limit_exceeded` at `max_streams`. The
    /// connection stays.
    pub fn accept(&mut self, id: StreamId) -> Result<(), Error> {
        if id == StreamId::CONTROL || self.ours(id) {
            return Err(Error::invalid_params(format!(
                "{id} is not a number the peer picks"
            )));
        }
        if id.0 <= self.peer_last {
            return Err(Error::invalid_params(format!(
                "{id} was opened before, or a later one was"
            )));
        }
        self.peer_last = id.0;
        self.room()?;
        self.streams.insert(id, Stream::new());
        Ok(())
    }

    /// Lets the peer send `bytes` more on a stream. What is consumed is granted
    /// again by itself, so one call sets a stream's window.
    ///
    /// # Errors
    ///
    /// `not_found` if there is no such stream; `invalid_params` if the window
    /// would pass `u32::MAX`.
    pub fn grant(&mut self, id: StreamId, bytes: u32) -> Result<(), Error> {
        let stream = self.live(id)?;
        if !stream.recv_open {
            return Ok(());
        }
        stream.window = stream
            .window
            .checked_add(bytes)
            .ok_or_else(|| Error::invalid_params(format!("the window of {id} is too large")))?;
        stream.due += bytes;
        Ok(())
    }

    /// Says that `bytes` of the data that arrived on a stream have been dealt
    /// with, so the peer may send as many again. For a stream that is gone this
    /// does nothing.
    ///
    /// # Errors
    ///
    /// `invalid_params` if more is consumed than arrived; `not_found` if the
    /// stream was never opened.
    pub fn consume(&mut self, id: StreamId, bytes: usize) -> Result<(), Error> {
        let spent = self.spent(id);
        let stream = match self.streams.get_mut(&id) {
            Some(stream) if !stream.reset => stream,
            None if !spent => return Err(missing(id)),
            _ => return Ok(()),
        };
        let left = u32::try_from(bytes)
            .ok()
            .and_then(|bytes| Some((stream.held.checked_sub(bytes)?, bytes)));
        let Some((held, bytes)) = left else {
            return Err(Error::invalid_params(format!(
                "{bytes} bytes consumed on {id}, where {} wait",
                stream.held
            )));
        };
        stream.held = held;
        if stream.recv_open {
            stream.due += bytes;
        }
        self.drop_if_done(id);
        Ok(())
    }

    /// How many bytes [`Mux::send`] would take on a stream now, over as many
    /// frames as that needs.
    #[must_use]
    pub fn credit(&self, id: StreamId) -> u32 {
        self.streams
            .get(&id)
            .filter(|stream| stream.send_open && !stream.reset)
            .map_or(0, |stream| stream.send_credit)
    }

    /// Appends at most one data frame to `out` and says how many bytes of `data`
    /// it holds: as many as the credit and the frame limit allow.
    ///
    /// `boundary` is about the end of `data`. While less than all of it is taken,
    /// the frame says that the message goes on, and the caller calls again with
    /// the rest. An empty `data` sends a frame only for [`Boundary::End`], which
    /// needs no credit.
    ///
    /// # Errors
    ///
    /// `not_found` if there is no such stream, also one the peer has reset;
    /// `invalid_params` if this side has ended it.
    pub fn send(
        &mut self,
        id: StreamId,
        data: &[u8],
        boundary: Boundary,
        out: &mut Vec<u8>,
    ) -> Result<usize, Error> {
        let max_payload = self.max_payload;
        let stream = self.live(id)?;
        if !stream.send_open {
            return Err(Error::invalid_params(format!("{id} has been ended")));
        }
        let credit = stream.send_credit.min(max_payload);
        let taken = data
            .len()
            .min(usize::try_from(credit).unwrap_or(usize::MAX));
        if taken == 0 && !(data.is_empty() && boundary == Boundary::End) {
            return Ok(0);
        }
        let boundary = if taken < data.len() {
            Boundary::More
        } else {
            boundary
        };
        Frame::Data {
            stream: id,
            boundary,
            payload: &data[..taken],
        }
        .encode(out)?;
        stream.send_credit -= u32::try_from(taken).unwrap_or(u32::MAX);
        if boundary == Boundary::End {
            stream.send_open = false;
            self.drop_if_done(id);
        }
        Ok(taken)
    }

    /// Appends a control message to `out`, split into as many frames as it needs.
    /// The control stream has no credit.
    ///
    /// # Errors
    ///
    /// `limit_exceeded` if the message is longer than `max_message_bytes`, and
    /// `invalid_params` if it is empty; nothing is appended.
    pub fn send_control(&mut self, message: &[u8], out: &mut Vec<u8>) -> Result<(), Error> {
        if message.is_empty() {
            return Err(Error::invalid_params("an empty control message"));
        }
        if message.len() > self.max_message {
            return Err(over(LimitKind::MessageBytes, self.max_message as u64));
        }
        let size = usize::try_from(self.max_payload).unwrap_or(usize::MAX);
        let mut chunks = message.chunks(size).peekable();
        while let Some(chunk) = chunks.next() {
            Frame::Data {
                stream: StreamId::CONTROL,
                boundary: if chunks.peek().is_some() {
                    Boundary::More
                } else {
                    Boundary::Complete
                },
                payload: chunk,
            }
            .encode(out)?;
        }
        Ok(())
    }

    /// Abandons a stream, both ways. It keeps its place among `max_streams` until
    /// [`Mux::flush`] has given the frame that says so. For a stream that is gone
    /// this does nothing.
    ///
    /// # Errors
    ///
    /// `not_found` if the stream was never opened.
    pub fn reset(&mut self, id: StreamId) -> Result<(), Error> {
        let spent = self.spent(id);
        match self.streams.get_mut(&id) {
            Some(stream) => stream.reset = true,
            None if !spent => return Err(missing(id)),
            None => {}
        }
        Ok(())
    }

    /// Appends the credit and reset frames that are due: at most one of each
    /// stream.
    pub fn flush(&mut self, out: &mut Vec<u8>) {
        self.streams.retain(|&id, stream| {
            let frame: Frame<&[u8]> = if stream.reset {
                Frame::Reset { stream: id }
            } else if let Some(bytes) = NonZeroU32::new(stream.due) {
                Frame::Credit { stream: id, bytes }
            } else {
                return true;
            };
            // A credit or reset frame of a data stream is always well formed.
            let written = frame.encode(out).is_ok();
            if written && !stream.reset {
                stream.allowed += stream.due;
                stream.due = 0;
            }
            !(written && stream.reset)
        });
    }

    /// Whether this side picks the number.
    fn ours(&self, id: StreamId) -> bool {
        (id.0 % 2 == 1) == (self.side == Side::Connector)
    }

    /// Whether the number has been opened, or refused, at some time.
    fn spent(&self, id: StreamId) -> bool {
        if id == StreamId::CONTROL {
            false
        } else if self.ours(id) {
            self.next.is_none_or(|next| id.0 < next)
        } else {
            id.0 <= self.peer_last
        }
    }

    fn live(&mut self, id: StreamId) -> Result<&mut Stream, Error> {
        self.streams
            .get_mut(&id)
            .filter(|stream| !stream.reset)
            .ok_or_else(|| missing(id))
    }

    fn drop_if_done(&mut self, id: StreamId) {
        if self.streams.get(&id).is_some_and(Stream::done) {
            self.streams.remove(&id);
        }
    }

    fn room(&self) -> Result<(), Error> {
        if (self.streams.len() as u64) < self.max_streams {
            Ok(())
        } else {
            Err(over(LimitKind::Streams, self.max_streams))
        }
    }
}

/// The error `limit_exceeded` for one of the limits of `hello`.
fn over(limit: LimitKind, max: u64) -> Error {
    let message = format!("more than {limit} = {max}");
    // Either way an error comes out: `internal` if the data cannot be encoded.
    Error::with_data(message, &LimitData { limit, max }).unwrap_or_else(|failure| failure)
}

fn missing(id: StreamId) -> Error {
    Error::not_found(format!("there is no {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> Limits {
        Limits {
            max_frame_bytes: 1024,
            max_json_depth: 64,
            max_message_bytes: 4096,
            max_streams: 4,
            max_subscriptions: 4,
            key_retention_seconds: 1,
        }
    }

    #[test]
    fn the_numbers_run_out_instead_of_repeating() {
        let mut mux = Mux::new(Side::Connector, &limits());
        mux.next = Some(u32::MAX);
        assert_eq!(mux.open(), Ok(StreamId(u32::MAX)));
        assert!(mux.spent(StreamId(u32::MAX)));
        let Err(error) = mux.open() else {
            panic!("a number was used again");
        };
        assert_eq!(error.code(), &crate::ErrorCode::Internal);
    }

    /// A credit total past `u32::MAX` is not wrapped around.
    #[test]
    fn credit_that_does_not_fit_ends_the_connection() {
        let mut mux = Mux::new(Side::Connector, &limits());
        let Ok(id) = mux.open() else {
            panic!("no stream");
        };
        let mut wire = Vec::new();
        for bytes in [u32::MAX, 1] {
            let Some(bytes) = NonZeroU32::new(bytes) else {
                panic!("zero");
            };
            let frame: Frame<&[u8]> = Frame::Credit { stream: id, bytes };
            assert_eq!(frame.encode(&mut wire), Ok(()));
        }
        let mut input = wire.as_slice();
        assert_eq!(
            mux.receive(&mut input),
            Ok(Some(Event::Writable { stream: id }))
        );
        let Err(error) = mux.receive(&mut input) else {
            panic!("the credit wrapped around");
        };
        assert_eq!(error.code(), &crate::ErrorCode::ProtocolError);
    }
}
