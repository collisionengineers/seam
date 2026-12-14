//! One writer per connection. Control messages are indivisible on stream zero.
//! A data turn is at most one frame, even when the peer grants unlimited credit.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use crate::Error;
use crate::frame::{Boundary, StreamId};
use crate::hello::{Capability, Limits, MAX_FRAME_BYTES};
use crate::mux::{Event, Mux, Side};

use super::{Call, Connection, Method, QUEUE};

/// Socket inactivity allowed while control waits.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

struct Data {
    stream: StreamId,
    bytes: Box<[u8]>,
    offset: usize,
    boundary: Boundary,
}

pub(super) struct Control {
    pub request: Option<u64>,
    pub object: Option<Arc<str>>,
    pub after: Option<Call>,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
struct Partial {
    bytes: Vec<u8>,
    offset: usize,
    control: bool,
    reply: Option<u64>,
    request: Option<u64>,
}

impl Partial {
    fn offer(&mut self, write: impl FnOnce(&[u8]) -> usize) -> usize {
        let rest = &self.bytes[self.offset..];
        let n = write(rest).min(rest.len());
        self.offset += n;
        if self.offset == self.bytes.len() {
            self.clear();
        }
        n
    }

    fn clear(&mut self) {
        self.bytes.clear();
        self.offset = 0;
        self.control = false;
        self.reply = None;
        self.request = None;
    }
}

pub(super) struct Writer {
    pub(super) mux: Mux,
    clock: Box<dyn Fn() -> Duration + Send + Sync>,
    timeout: Duration,
    deadline: Option<Duration>,
    closed: Option<Error>,
    // No ordinary request, event or notification can take a reply slot.
    replies: VecDeque<(u64, Vec<u8>)>,
    control: VecDeque<Control>,
    data: VecDeque<Data>,
    partial: Partial,
    // A flood of credit cannot keep interposing itself before a waiting RPC.
    flushed: bool,
}

impl Writer {
    pub(super) fn new(
        side: Side,
        limits: &Limits,
        clock: impl Fn() -> Duration + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        Ok(Self {
            mux: Mux::new(side, limits)?,
            clock: Box::new(clock),
            timeout: DEFAULT_TIMEOUT,
            deadline: None,
            closed: None,
            replies: VecDeque::new(),
            control: VecDeque::new(),
            data: VecDeque::new(),
            partial: Partial::default(),
            flushed: false,
        })
    }

    pub(super) fn check(&mut self) -> Result<(), Error> {
        if let Some(error) = &self.closed {
            return Err(error.clone());
        }
        if self.deadline.is_some_and(|d| (self.clock)() >= d) {
            let error = Error::stalled("socket stopped accepting bytes while control waited");
            self.closed = Some(error.clone());
            return Err(error);
        }
        Ok(())
    }

    pub(super) fn reply_count(&self) -> usize {
        self.replies.len() + usize::from(self.partial.reply.is_some())
    }

    pub(super) fn answering(&self, id: u64) -> bool {
        self.partial.reply == Some(id) || self.replies.iter().any(|(reply, _)| *reply == id)
    }

    pub(super) fn unsent(&self, id: u64) -> bool {
        self.partial.request == Some(id) || self.control.iter().any(|c| c.request == Some(id))
    }

    pub(super) fn answer(&mut self, id: u64, bytes: Vec<u8>, cause: Option<&Call>) {
        self.replies.push_back((id, bytes));
        if let Some(cause) = cause {
            for frame in &mut self.control {
                if frame.after.as_ref().is_some_and(|c| c.same(cause)) {
                    frame.after = None;
                }
            }
        }
        self.arm();
    }

    pub(super) fn queue(&mut self, frame: Control) -> Result<(), Error> {
        if self.control.len() >= QUEUE {
            return Err(Error::would_block("control queue full"));
        }
        self.control.push_back(frame);
        self.arm();
        Ok(())
    }

    pub(super) fn withdraw(&mut self, id: u64) -> bool {
        let len = self.control.len();
        self.control.retain(|c| c.request != Some(id));
        self.arm();
        self.control.len() != len
    }

    // Publications arrive in commit order. A barrier holds back later events
    // of that object only. Replies go first, including the one opening it.
    fn ready(&self) -> Option<usize> {
        let mut held = BTreeSet::new();
        self.control.iter().position(|c| {
            if let Some(object) = &c.object {
                if c.after.is_some() {
                    held.insert(object);
                }
                !held.contains(object)
            } else {
                true
            }
        })
    }

    fn arm(&mut self) {
        if self.partial.control || !self.replies.is_empty() || self.ready().is_some() {
            self.deadline
                .get_or_insert_with(|| (self.clock)().saturating_add(self.timeout));
        } else {
            self.deadline = None;
        }
    }

    fn write(&mut self, write: impl FnOnce(&[u8]) -> usize) -> Result<usize, Error> {
        self.check()?;
        let n = self.step(write).inspect_err(|error| {
            self.closed = Some(error.clone());
        })?;
        if n > 0 {
            self.deadline = None;
        }
        self.arm();
        Ok(n)
    }

    fn step(&mut self, write: impl FnOnce(&[u8]) -> usize) -> Result<usize, Error> {
        if !self.partial.bytes.is_empty() {
            return Ok(self.partial.offer(write));
        }
        // The reset that freed a slot must precede an open reusing the slot.
        let reply = !self.replies.is_empty();
        let index = if reply { Some(0) } else { self.ready() };
        if !self.flushed || index.is_none() {
            self.mux.flush(&mut self.partial.bytes);
            if !self.partial.bytes.is_empty() {
                self.flushed = true;
                return Ok(self.partial.offer(write));
            }
        }
        if let Some(index) = index {
            let message = if reply {
                self.partial.reply = Some(self.replies[0].0);
                &self.replies[0].1
            } else {
                self.partial.request = self.control[index].request;
                &self.control[index].bytes
            };
            self.mux.send_control(message, &mut self.partial.bytes)?;
            self.partial.control = true;
            let n = self.partial.offer(write);
            self.flushed = n == 0;
            if n == 0 {
                // Still cancellable. A reply may take precedence next time.
                self.partial.clear();
            } else if reply {
                self.replies.pop_front();
            } else {
                self.control.remove(index);
            }
            return Ok(n);
        }
        self.flushed = false;
        self.data_turn(write)
    }

    fn data_turn(&mut self, write: impl FnOnce(&[u8]) -> usize) -> Result<usize, Error> {
        for _ in 0..self.data.len() {
            let Some(mut chunk) = self.data.pop_front() else {
                break;
            };
            let rest = &chunk.bytes[chunk.offset..];
            if !rest.is_empty() && self.mux.credit(chunk.stream) == 0 {
                self.data.push_back(chunk);
                continue;
            }
            let mut n = 0;
            let partial = &mut self.partial;
            chunk.offset += self
                .mux
                .send_if(chunk.stream, rest, chunk.boundary, |frame| {
                    frame.encode(&mut partial.bytes)?;
                    n = partial.offer(write);
                    if n == 0 {
                        partial.clear();
                    }
                    Ok(n > 0)
                })?;
            if n == 0 {
                self.data.push_front(chunk);
            } else if chunk.offset < chunk.bytes.len() {
                self.data.push_back(chunk);
            }
            return Ok(n);
        }
        Ok(0)
    }
}

impl<T> Connection<T> {
    /// Set the inactivity interval before use. An armed deadline keeps its
    /// old interval until the next successful write.
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.writer.timeout = timeout;
    }

    /// Wake the driver at this instant even if the socket stays unwritable.
    #[must_use]
    pub fn deadline(&self) -> Option<Duration> {
        self.writer.deadline
    }

    /// Check the deadline even when there is no I/O.
    ///
    /// # Errors
    ///
    /// A terminal `stalled` or framing error. Drop the transport.
    pub fn check(&mut self) -> Result<(), Error> {
        self.writer.check()
    }

    /// Give a nonblocking transport at most one write. Return how many bytes
    /// it accepted. Report zero for a full socket. Retry until zero or idle,
    /// and again on readiness, new work, credit or the [deadline](Self::deadline).
    ///
    /// # Errors
    ///
    /// A terminal `stalled` or framing error. Drop the transport.
    pub fn write(&mut self, write: impl FnOnce(&[u8]) -> usize) -> Result<usize, Error> {
        self.writer.write(write)
    }

    /// Read up to one mux event. Feed a control payload to [dispatch](Self::dispatch).
    /// A control message dropped for size has no recoverable ID.
    ///
    /// # Errors
    ///
    /// A terminal `stalled` or framing error. Drop the transport.
    pub fn receive(&mut self, input: &mut &[u8]) -> Result<Option<Event>, Error> {
        self.check()?;
        match self.writer.mux.receive(input) {
            Ok(Some(Event::Reset { stream })) => {
                self.writer.data.retain(|d| d.stream != stream);
                Ok(Some(Event::Reset { stream }))
            }
            Err(error) => {
                self.writer.closed = Some(error.clone());
                Err(error)
            }
            event => event,
        }
    }

    /// How many data streams this connection holds, including pending opens.
    #[must_use]
    pub fn streams(&self) -> usize {
        self.writer.mux.streams()
    }

    /// The mux's count of late frames in intervals with forgotten gaps.
    #[must_use]
    pub fn late_in_forgotten_gaps(&self) -> u64 {
        self.writer.mux.late_in_forgotten_gaps()
    }

    /// Reserve a stream and queue its open request as one operation. The
    /// builder names the stream in the parameters. A successful response
    /// confirms acceptance. On cancellation the connection owns cleanup.
    ///
    /// # Errors
    ///
    /// Stream or request limits, a closed connection, exhausted IDs, queue
    /// pressure or invalid parameters.
    pub fn open<M: Method>(
        &mut self,
        params: impl FnOnce(StreamId) -> M::Params,
        requires: &[Capability],
    ) -> Result<(StreamId, u64), Error>
    where
        T: From<M::Result>,
    {
        self.check()?;
        let stream = self.writer.mux.open()?;
        match self.start::<M>(&params(stream), requires, Some(stream)) {
            Ok(id) => Ok((stream, id)),
            Err(error) => {
                self.writer.mux.drop_unopened(stream)?;
                Err(error)
            }
        }
    }

    fn check_stream(&mut self, stream: StreamId) -> Result<(), Error> {
        self.check()?;
        if self.pending.values().any(|p| p.opening == Some(stream)) {
            return Err(Error::invalid_params("stream open is still pending"));
        }
        Ok(())
    }

    /// Accept an open in request order.
    ///
    /// # Errors
    ///
    /// A closed connection, invalid number or stream limit.
    pub fn accept(&mut self, stream: StreamId) -> Result<(), Error> {
        self.check()?;
        self.writer.mux.accept(stream)
    }

    /// Increase a stream's receive window.
    ///
    /// # Errors
    ///
    /// A closed connection, unknown stream or window overflow.
    pub fn grant(&mut self, stream: StreamId, bytes: u32) -> Result<(), Error> {
        self.check_stream(stream)?;
        self.writer.mux.grant(stream, bytes)
    }

    /// Return credit for received data.
    ///
    /// # Errors
    ///
    /// A closed connection, unknown stream or consumption beyond receipt.
    pub fn consume(&mut self, stream: StreamId, bytes: usize) -> Result<(), Error> {
        self.check()?;
        self.writer.mux.consume(stream, bytes)
    }

    /// Abandon both directions, dropping any unsent data.
    ///
    /// # Errors
    ///
    /// A closed connection or unknown stream.
    pub fn reset(&mut self, stream: StreamId) -> Result<(), Error> {
        self.check_stream(stream)?;
        self.writer.mux.reset(stream)?;
        self.writer.data.retain(|d| d.stream != stream);
        Ok(())
    }

    /// Queue one bounded chunk, split into one frame per turn. Returns false
    /// if the last chunk on this stream is still waiting. Use [`Boundary::More`]
    /// to continue a larger payload.
    ///
    /// # Errors
    ///
    /// A closed connection, absent or ended stream, or a chunk larger than
    /// 256 KiB or empty without an end.
    pub fn send(
        &mut self,
        stream: StreamId,
        bytes: &[u8],
        boundary: Boundary,
    ) -> Result<bool, Error> {
        self.check_stream(stream)?;
        if bytes.len() as u64 > MAX_FRAME_BYTES || (bytes.is_empty() && boundary != Boundary::End) {
            return Err(Error::invalid_params("invalid chunk size"));
        }
        // Check the send half without charging credit or ending it.
        self.writer
            .mux
            .send(stream, &[], Boundary::More, &mut Vec::new())?;
        if self.writer.data.iter().any(|d| d.stream == stream) {
            return Ok(false);
        }
        self.writer.data.push_back(Data {
            stream,
            bytes: bytes.into(),
            offset: 0,
            boundary,
        });
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_framing_failure_while_writing_is_terminal() {
        let limits = Limits {
            max_frame_bytes: 256,
            max_json_depth: 4,
            max_message_bytes: 256,
            max_streams: 1,
            max_subscriptions: 1,
            max_requests: 1,
            key_retention_seconds: 1,
        };
        let mut writer = Writer::new(Side::Connector, &limits, || Duration::ZERO).unwrap();
        // Inject a bad frame below the dispatch encoder.
        writer
            .queue(Control {
                request: None,
                object: None,
                after: None,
                bytes: vec![],
            })
            .unwrap();
        let error = writer.write(|_| panic!()).unwrap_err();
        assert_eq!(error.code(), &crate::ErrorCode::InvalidParams);
        writer.control.clear();
        assert_eq!(writer.check(), Err(error.clone()));
        assert_eq!(writer.write(|_| panic!()), Err(error));
    }
}
