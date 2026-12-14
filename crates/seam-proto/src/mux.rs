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
//! that asked sends nothing on the stream, not even an end or a reset, until the
//! answer says that the peer has opened it: any frame (`data`, `end`, `credit`
//! or `reset`) for a stream number that was never opened, including a number
//! skipped below the peer's highest opened stream or one refused at
//! `max_streams`, is a `protocol_error` and closes the connection. If the
//! request is not sent or the peer refuses it, [`Mux::drop_unopened`] drops the
//! stream locally without writing a frame.
//!
//! Either side ends its own direction with [`Boundary::End`] and goes on
//! receiving until the other ends too. [`Mux::reset`] abandons both directions;
//! what has arrived on the stream is then to be dropped, as after
//! [`Event::Reset`]. A stream is gone once both have ended and what arrived has
//! been consumed, or once either side reset it; what is still on its way for a
//! stream that was opened and is now closed or reset is ignored.
//!
//! # What a peer can make this side hold
//!
//! A peer that sends more than its credit, any frame on a stream that was never
//! opened, data after its own end, or malformed frames ends the connection.
//! Streams that were opened (and have closed or been reset) are remembered as
//! sorted, non-adjacent inclusive intervals of same-parity numbers, at most 128
//! intervals per parity. Consecutive opens and out-of-order closes coalesce
//! into one interval; a skipped or refused number is a gap between intervals.
//! At most 127 gaps are remembered: when a 128th arises, the lowest-numbered
//! gap is forgotten, that is, the two intervals beside it are joined; an opened
//! stream is never forgotten. So a stream that was opened is always known as opened and a late
//! frame for it is always ignored, and `protocol_error` "never opened" is only
//! raised for a number that truly was never opened. The cost: once 128
//! gaps have arisen, a frame for one of the forgotten gaps is
//! ignored as late where it would have been an error. A peer gains nothing by
//! forcing it, since the frame is dropped either way.
//! [`Mux::late_in_forgotten_gaps`] counts frames ignored in an interval that
//! has absorbed a forgotten gap. So
//! the most held here is `max_streams` stream entries and at most 256 intervals
//! of a fixed size, one unfinished frame and one unfinished control message of
//! at most `max_message_bytes`; the data handed to the caller and not yet
//! consumed is at most the sum of the grants. A peer that never grants credit
//! makes [`Mux::send`] take nothing: no data waits here.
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

const MAX_OPENED_RANGES: usize = 128;

#[derive(Debug, Clone, Copy)]
struct Range {
    lo: u32,
    hi: u32,
    /// A gap inside this interval was forgotten to stay within the bound, so
    /// not every number in it was opened.
    forgotten: bool,
}

/// Same-parity stream numbers that were opened, kept as sorted, non-adjacent
/// inclusive `[lo, hi]` intervals, at most `MAX_OPENED_RANGES` of them.
///
/// A number that was opened is always in an interval. A number that was never
/// opened (skipped, or refused and dropped) is a gap between two intervals.
/// With the bound of intervals, at most 127 gaps are remembered. When a 128th
/// gap arises (a 129th interval would be needed), the lowest-numbered gap, the
/// one between the two lowest intervals, is forgotten: the two intervals are
/// joined. The cost is that a
/// frame for a number in a forgotten gap is ignored as late where it would have
/// been a `protocol_error`; the peer gains nothing, since the frame is dropped
/// either way. The error "never opened" is only raised for a number that was
/// truly never opened. The table is never more than `MAX_OPENED_RANGES`
/// intervals of 12 bytes whatever the peer sends.
#[derive(Debug, Default)]
struct OpenedRanges {
    ranges: Vec<Range>,
}

impl OpenedRanges {
    /// `None` if `id` was never opened (or its gap is still remembered);
    /// otherwise whether it lies in an interval that has absorbed a forgotten
    /// gap.
    fn lookup(&self, id: u32) -> Option<bool> {
        let i = self.ranges.partition_point(|r| r.hi < id);
        self.ranges
            .get(i)
            .filter(|r| r.lo <= id)
            .map(|r| r.forgotten)
    }

    fn contains(&self, id: u32) -> bool {
        self.lookup(id).is_some()
    }

    fn insert(&mut self, id: u32) {
        let i = self.ranges.partition_point(|r| r.hi < id);
        if self.ranges.get(i).is_some_and(|r| r.lo <= id) {
            return;
        }
        let join_left = i > 0 && self.ranges[i - 1].hi.checked_add(2) == Some(id);
        let join_right = i < self.ranges.len() && id.checked_add(2) == Some(self.ranges[i].lo);
        match (join_left, join_right) {
            (true, true) => {
                let right = self.ranges.remove(i);
                self.ranges[i - 1].hi = right.hi;
                self.ranges[i - 1].forgotten |= right.forgotten;
            }
            (true, false) => self.ranges[i - 1].hi = id,
            (false, true) => self.ranges[i].lo = id,
            (false, false) => {
                self.ranges.insert(
                    i,
                    Range {
                        lo: id,
                        hi: id,
                        forgotten: false,
                    },
                );
                self.trim();
            }
        }
    }

    fn remove(&mut self, id: u32) {
        let i = self.ranges.partition_point(|r| r.hi < id);
        let Some(&Range { lo, hi, forgotten }) = self.ranges.get(i) else {
            return;
        };
        if id < lo {
            return;
        }
        if lo == hi {
            self.ranges.remove(i);
        } else if id == lo {
            self.ranges[i].lo = id + 2;
        } else if id == hi {
            self.ranges[i].hi = id - 2;
        } else {
            self.ranges[i].hi = id - 2;
            self.ranges.insert(
                i + 1,
                Range {
                    lo: id + 2,
                    hi,
                    forgotten,
                },
            );
            self.trim();
        }
    }

    /// Forgets the lowest-numbered gaps until the bound holds.
    fn trim(&mut self) {
        while self.ranges.len() > MAX_OPENED_RANGES && self.ranges.len() >= 2 {
            let next = self.ranges.remove(1);
            self.ranges[0].hi = next.hi;
            self.ranges[0].forgotten = true;
        }
    }
}

#[derive(Debug)]
struct Stream {
    /// This side has not sent its end.
    send_open: bool,
    /// The peer has not sent its end.
    recv_open: bool,
    /// This side reset the stream and the frame is still to be written.
    reset: bool,
    /// Anything has been granted, sent or received on the stream.
    used: bool,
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
            used: false,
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

    fn untouched(&self) -> bool {
        !self.used && !self.reset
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
    /// Stream numbers (even at `0`, odd at `1`) that were actually opened.
    opened: [OpenedRanges; 2],
    /// Frames ignored as late for a number in an interval that has absorbed a
    /// forgotten gap.
    late_in_forgotten: u64,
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
    ///
    /// # Errors
    ///
    /// `invalid_params` if `limits.max_frame_bytes` is below
    /// [`crate::hello::MIN_FRAME_BYTES`].
    pub fn new(side: Side, limits: &Limits) -> Result<Self, Error> {
        limits.accept()?;
        let mut mux = Self {
            side,
            decoder: Decoder::new(limits.max_frame_bytes)?,
            max_payload: 0,
            max_streams: 0,
            max_message: 0,
            streams: BTreeMap::new(),
            opened: [OpenedRanges::default(), OpenedRanges::default()],
            late_in_forgotten: 0,
            next: Some(match side {
                Side::Connector => 1,
                Side::Acceptor => 2,
            }),
            peer_last: 0,
            message: Vec::new(),
            skipping: false,
            failed: None,
        };
        mux.set_limits(limits)?;
        Ok(mux)
    }

    /// Takes the limits that `hello` stated. Streams already open stay, even
    /// above a lower `max_streams`.
    ///
    /// # Errors
    ///
    /// `invalid_params`, with nothing changed, if `limits.max_frame_bytes` is
    /// below [`crate::hello::MIN_FRAME_BYTES`].
    pub fn set_limits(&mut self, limits: &Limits) -> Result<(), Error> {
        limits.accept()?;
        let max_payload = max_payload(limits.max_frame_bytes)?;
        self.decoder.set_max_frame_bytes(limits.max_frame_bytes)?;
        self.max_payload = max_payload;
        self.max_streams = limits.max_streams;
        self.max_message = usize::try_from(limits.max_message_bytes).unwrap_or(usize::MAX);
        Ok(())
    }

    /// How many frames were ignored as late for a stream number inside an
    /// interval of opened streams that has had a forgotten gap joined into it
    /// (see the module documentation). Most are frames for streams that were
    /// opened and closed; some may be frames that would have been a
    /// `protocol_error` had the gap not been forgotten. It is zero until a
    /// 128th gap arises, so a nonzero value is worth a look.
    #[must_use]
    pub fn late_in_forgotten_gaps(&self) -> u64 {
        self.late_in_forgotten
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
                Frame::Reset { stream } => self.on_reset(stream)?,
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
        let known = self.opened_lookup(id);
        let Some(stream) = self.streams.get_mut(&id) else {
            if let Some(forgotten) = known {
                // It was on its way when the stream went.
                self.count_late(forgotten);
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
        stream.used = true;
        stream.allowed = allowed;
        stream.held += len;
        if boundary == Boundary::End {
            stream.recv_open = false;
            stream.allowed = 0;
            stream.due = 0;
            stream.window = stream.held;
        }
        debug_assert_eq!(stream.window, stream.allowed + stream.due + stream.held);
        self.drop_if_done(id);
        Ok(Some(Event::Data {
            stream: id,
            payload,
            boundary,
        }))
    }

    fn on_credit(&mut self, id: StreamId, bytes: NonZeroU32) -> Result<Option<Event>, Error> {
        let known = self.opened_lookup(id);
        let Some(stream) = self.streams.get_mut(&id) else {
            if let Some(forgotten) = known {
                self.count_late(forgotten);
                return Ok(None);
            }
            return Err(Error::protocol_error(format!(
                "credit for {id}, which was never opened"
            )));
        };
        if stream.reset {
            return Ok(None);
        }
        stream.used = true;
        stream.send_credit = stream
            .send_credit
            .checked_add(bytes.get())
            .ok_or_else(|| Error::protocol_error(format!("more credit for {id} than fits")))?;
        Ok(stream.send_open.then_some(Event::Writable { stream: id }))
    }

    fn on_reset(&mut self, id: StreamId) -> Result<Option<Event>, Error> {
        let Some(stream) = self.streams.remove(&id) else {
            if let Some(forgotten) = self.opened_lookup(id) {
                self.count_late(forgotten);
                return Ok(None);
            }
            return Err(Error::protocol_error(format!(
                "reset on {id}, which was never opened"
            )));
        };
        self.opened_mut(id).insert(id.0);
        Ok((!stream.reset).then_some(Event::Reset { stream: id }))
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
        let stream_id = StreamId(id);
        self.opened_mut(stream_id).insert(id);
        self.streams.insert(stream_id, Stream::new());
        Ok(stream_id)
    }

    /// Drops a stream from [`Mux::open`] whose request was not sent or was
    /// refused by the peer, without writing a frame. Its number is not used
    /// again.
    ///
    /// # Errors
    ///
    /// `not_found` if there is no such stream; `invalid_params` if the peer
    /// opened it or anything has happened on it.
    pub fn drop_unopened(&mut self, id: StreamId) -> Result<(), Error> {
        let ours = self.ours(id);
        let Some(stream) = self.streams.get(&id) else {
            return Err(missing(id));
        };
        if !ours || !stream.untouched() {
            return Err(Error::invalid_params(format!(
                "{id} cannot be dropped without a reset"
            )));
        }
        self.streams.remove(&id);
        self.opened_mut(id).remove(id.0);
        Ok(())
    }

    /// Opens the stream that a request of the peer's names. Its number cannot be
    /// accepted again, whether this call succeeds or hits `max_streams`; if it
    /// hits `max_streams`, the stream was never opened and frames for it remain
    /// a protocol error.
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
        self.opened_mut(id).insert(id.0);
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
        stream.used = true;
        if !stream.recv_open {
            return Ok(());
        }
        stream.window = stream
            .window
            .checked_add(bytes)
            .ok_or_else(|| Error::invalid_params(format!("the window of {id} is too large")))?;
        stream.due += bytes;
        debug_assert_eq!(stream.window, stream.allowed + stream.due + stream.held);
        Ok(())
    }

    /// Says that `bytes` of the data that arrived on a stream have been dealt
    /// with, so the peer may send as many again. For a stream that was opened
    /// and is now gone this does nothing.
    ///
    /// # Errors
    ///
    /// `invalid_params` if more is consumed than arrived; `not_found` if the
    /// stream was never opened.
    pub fn consume(&mut self, id: StreamId, bytes: usize) -> Result<(), Error> {
        let was_opened = self.was_opened(id);
        let stream = match self.streams.get_mut(&id) {
            Some(stream) if !stream.reset => stream,
            None if !was_opened => return Err(missing(id)),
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
        } else {
            stream.window = held;
        }
        debug_assert_eq!(stream.window, stream.allowed + stream.due + stream.held);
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
        self.send_if(id, data, boundary, |frame| {
            frame.encode(out)?;
            Ok(true)
        })
    }

    /// A scheduler may offer a frame to a full socket. Only commit the
    /// credit and the end once the first byte is out and it must finish it.
    pub(crate) fn send_if(
        &mut self,
        id: StreamId,
        data: &[u8],
        boundary: Boundary,
        accept: impl FnOnce(Frame<&[u8]>) -> Result<bool, Error>,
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
        if !accept(Frame::Data {
            stream: id,
            boundary,
            payload: &data[..taken],
        })? {
            return Ok(0);
        }
        stream.used = true;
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
    /// [`Mux::flush`] has given the frame that says so. For a stream that was
    /// opened and is now gone this does nothing.
    ///
    /// # Errors
    ///
    /// `not_found` if the stream was never opened.
    pub fn reset(&mut self, id: StreamId) -> Result<(), Error> {
        let was_opened = self.was_opened(id);
        match self.streams.get_mut(&id) {
            Some(stream) => stream.reset = true,
            None if !was_opened => return Err(missing(id)),
            None => {}
        }
        Ok(())
    }

    /// Appends the credit and reset frames that are due: at most one of each
    /// stream.
    pub fn flush(&mut self, out: &mut Vec<u8>) {
        let opened = &mut self.opened;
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
                debug_assert_eq!(stream.window, stream.allowed + stream.due + stream.held);
            }
            if written && stream.reset {
                opened[(id.0 & 1) as usize].insert(id.0);
                false
            } else {
                true
            }
        });
    }

    /// Whether this side picks the number.
    fn ours(&self, id: StreamId) -> bool {
        (id.0 % 2 == 1) == (self.side == Side::Connector)
    }

    /// Whether the stream was actually opened at some time.
    fn was_opened(&self, id: StreamId) -> bool {
        id != StreamId::CONTROL && self.opened[(id.0 & 1) as usize].contains(id.0)
    }

    /// `Some(forgotten)` if the stream was opened; see [`OpenedRanges::lookup`].
    fn opened_lookup(&self, id: StreamId) -> Option<bool> {
        if id == StreamId::CONTROL {
            return None;
        }
        self.opened[(id.0 & 1) as usize].lookup(id.0)
    }

    fn count_late(&mut self, forgotten: bool) {
        if forgotten {
            self.late_in_forgotten = self.late_in_forgotten.saturating_add(1);
        }
    }

    fn opened_mut(&mut self, id: StreamId) -> &mut OpenedRanges {
        &mut self.opened[(id.0 & 1) as usize]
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
            self.opened_mut(id).insert(id.0);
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
pub(crate) fn over(limit: LimitKind, max: u64) -> Error {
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
        let mut mux = Mux::new(Side::Connector, &limits()).unwrap();
        mux.next = Some(u32::MAX);
        assert_eq!(mux.open(), Ok(StreamId(u32::MAX)));
        assert!(mux.was_opened(StreamId(u32::MAX)));
        assert!(!mux.was_opened(StreamId(1)));
        let Err(error) = mux.open() else {
            panic!("a number was used again");
        };
        assert_eq!(error.code(), &crate::ErrorCode::Internal);
    }

    /// A credit total past `u32::MAX` is not wrapped around.
    #[test]
    fn credit_that_does_not_fit_ends_the_connection() {
        let mut mux = Mux::new(Side::Connector, &limits()).unwrap();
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

    #[test]
    fn receive_window_invariant_holds_after_the_peer_s_end() {
        let mut a = Mux::new(Side::Connector, &limits()).unwrap();
        let mut b = Mux::new(Side::Acceptor, &limits()).unwrap();
        let id = a.open().unwrap();
        b.accept(id).unwrap();
        b.grant(id, 8).unwrap();
        let mut wire = Vec::new();
        b.flush(&mut wire);
        let mut input = wire.as_slice();
        assert!(a.receive(&mut input).unwrap().is_some());

        wire.clear();
        a.send(id, b"abc", Boundary::Complete, &mut wire).unwrap();
        let mut input = wire.as_slice();
        assert!(b.receive(&mut input).unwrap().is_some());
        b.consume(id, 1).unwrap();
        let s = &b.streams[&id];
        assert_eq!((s.allowed, s.due, s.held, s.window), (5, 1, 2, 8));
        assert_eq!(s.window, s.allowed + s.due + s.held);

        wire.clear();
        a.send(id, b"de", Boundary::End, &mut wire).unwrap();
        let mut input = wire.as_slice();
        assert!(b.receive(&mut input).unwrap().is_some());
        let s = &b.streams[&id];
        assert_eq!((s.allowed, s.due, s.held, s.window), (0, 0, 4, 4));
        assert_eq!(s.window, s.allowed + s.due + s.held);

        b.consume(id, 2).unwrap();
        b.grant(id, 5).unwrap();
        let s = &b.streams[&id];
        assert_eq!((s.allowed, s.due, s.held, s.window), (0, 0, 2, 2));
        assert_eq!(s.window, s.allowed + s.due + s.held);

        b.consume(id, 2).unwrap();
        let s = &b.streams[&id];
        assert_eq!((s.allowed, s.due, s.held, s.window), (0, 0, 0, 0));
    }

    #[test]
    fn opened_ranges_stay_bounded_across_many_streams_and_gaps() {
        let mut mux = Mux::new(Side::Acceptor, &limits()).unwrap();
        // 5,000 consecutive streams after skipping 1 and 3 coalesce into one range.
        for k in 0..5_000u32 {
            let id = StreamId(5 + 2 * k);
            mux.accept(id).unwrap();
            mux.reset(id).unwrap();
            mux.flush(&mut Vec::new());
        }
        assert_eq!(mux.streams(), 0);
        assert_eq!(mux.opened[1].ranges.len(), 1);
        assert!(!mux.was_opened(StreamId(1)));
        assert!(!mux.was_opened(StreamId(3)));
        assert!(mux.was_opened(StreamId(5)));
        assert!(mux.was_opened(StreamId(5 + 2 * 4_999)));

        // Alternating skips and opens beyond MAX_OPENED_RANGES never exceed the
        // cap and never forget an opened stream; only the lowest-numbered gaps go.
        let base = 20_001u32;
        let span = u32::try_from(MAX_OPENED_RANGES).unwrap() + 200;
        for g in 0..span {
            let opened_id = StreamId(base + 4 * g);
            mux.accept(opened_id).unwrap();
            mux.reset(opened_id).unwrap();
            mux.flush(&mut Vec::new());
            assert!(mux.opened[1].ranges.len() <= MAX_OPENED_RANGES);
            assert!(mux.was_opened(opened_id));
        }
        for g in 0..span {
            assert!(mux.was_opened(StreamId(base + 4 * g)));
        }
        // The highest gap is still a gap; the lowest was forgotten.
        let newest_gap = StreamId(base + 4 * (span - 2) + 2);
        assert!(!mux.was_opened(newest_gap));
        assert!(mux.was_opened(StreamId(base + 2)));
    }
}
