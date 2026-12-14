//! The frames of a byte stream (`plans/areas/10-protocol.md`, "Framing"):
//!
//! ```text
//! frame := len:u32 | stream:u32 | kind:u8 | flags:u8 | payload
//! ```
//!
//! The integers are big-endian. `len` counts the payload only; a whole frame,
//! these ten bytes of header included, is at most `max_frame_bytes` of `hello`
//! (at least [`MIN_FRAME_BYTES`], and never more than [`MAX_FRAME_BYTES`]).
//!
//! | `kind` | Frame | `stream` | `flags` | Payload |
//! |---|---|---|---|---|
//! | 0 | data | any | `0x01` end, `0x02` more, never both | the bytes; at least one unless `end` |
//! | 1 | credit | not 0 | none | `u32`, not zero: how many more data bytes the sender of this frame takes |
//! | 2 | reset | not 0 | none | none |
//!
//! `more` says that the message goes on in the next data frame of the same
//! stream: this is how a payload larger than a frame is split. `end` says that
//! the sender sends no more data on the stream; stream 0, the control stream,
//! does not end. Anything else is malformed, and after malformed framing nothing
//! that follows can be trusted.
//!
//! [`Decoder`] reads frames from bytes that arrive in any pieces. It does no I/O,
//! checks a header as soon as it is complete, and only ever holds bytes that
//! have arrived: a length is never used to allocate.

use std::fmt;
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::hello::MAX_FRAME_BYTES;
pub use crate::hello::MIN_FRAME_BYTES;

/// The bytes of a frame header.
pub const HEADER_LEN: usize = 10;

const _: () = assert!(MIN_FRAME_BYTES == HEADER_LEN as u64 + 4);
const MAX_PAYLOAD: u32 = 256 * 1024 - 10;
const _: () = assert!(MAX_PAYLOAD as u64 + HEADER_LEN as u64 == MAX_FRAME_BYTES);

const KIND_DATA: u8 = 0;
const KIND_CREDIT: u8 = 1;
const KIND_RESET: u8 = 2;

const FLAG_END: u8 = 0x01;
const FLAG_MORE: u8 = 0x02;

/// The number of a stream of one connection. Stream 0 is control; the others
/// carry data and are opened by a control request.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct StreamId(pub u32);

impl StreamId {
    /// The control stream.
    pub const CONTROL: Self = Self(0);
}

impl fmt::Display for StreamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "stream {}", self.0)
    }
}

/// What a data frame says about what follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    /// The message is complete with this frame.
    Complete,
    /// The message goes on in the next data frame of the stream.
    More,
    /// The message is complete and the sender sends no more data on the stream.
    End,
}

impl Boundary {
    fn flags(self) -> u8 {
        match self {
            Self::Complete => 0,
            Self::More => FLAG_MORE,
            Self::End => FLAG_END,
        }
    }
}

/// One frame. `P` is the payload's owner: a decoder gives a `Vec<u8>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame<P = Vec<u8>> {
    /// Bytes of a stream.
    Data {
        /// The stream.
        stream: StreamId,
        /// What follows.
        boundary: Boundary,
        /// The bytes.
        payload: P,
    },
    /// The sender of this frame takes this many more bytes of data on the stream.
    Credit {
        /// The stream.
        stream: StreamId,
        /// The bytes granted.
        bytes: NonZeroU32,
    },
    /// The sender abandons the stream, both ways.
    Reset {
        /// The stream.
        stream: StreamId,
    },
}

impl<P: AsRef<[u8]>> Frame<P> {
    /// Appends the frame to `out`.
    ///
    /// # Errors
    ///
    /// `invalid_params`, and nothing appended, if a decoder would not take the
    /// frame: too long for any connection, or a combination the table above
    /// does not have.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        let credit;
        let (stream, kind, flags, payload): (_, _, _, &[u8]) = match self {
            Self::Data {
                stream,
                boundary,
                payload,
            } => (*stream, KIND_DATA, boundary.flags(), payload.as_ref()),
            Self::Credit { stream, bytes } => {
                credit = bytes.get().to_be_bytes();
                (*stream, KIND_CREDIT, 0, &credit)
            }
            Self::Reset { stream } => (*stream, KIND_RESET, 0, &[]),
        };
        let header = Header {
            len: u32::try_from(payload.len()).unwrap_or(u32::MAX),
            stream,
            kind,
            flags,
        };
        header.check(MAX_PAYLOAD).map_err(Error::invalid_params)?;
        out.reserve(HEADER_LEN + payload.len());
        out.extend_from_slice(&header.len.to_be_bytes());
        out.extend_from_slice(&header.stream.0.to_be_bytes());
        out.push(header.kind);
        out.push(header.flags);
        out.extend_from_slice(payload);
        Ok(())
    }
}

/// The longest payload of a frame of at most `max_frame_bytes`. A limit above
/// the protocol's is capped at [`MAX_FRAME_BYTES`]; one below
/// [`MIN_FRAME_BYTES`] is refused.
pub(crate) fn max_payload(max_frame_bytes: u64) -> Result<u32, Error> {
    if max_frame_bytes < MIN_FRAME_BYTES {
        return Err(Error::invalid_params(format!(
            "max_frame_bytes is {max_frame_bytes}, below the minimum of {MIN_FRAME_BYTES}"
        )));
    }
    let frame = max_frame_bytes.min(MAX_FRAME_BYTES);
    Ok(u32::try_from(frame - HEADER_LEN as u64).unwrap_or(u32::MAX))
}

#[derive(Debug, Clone, Copy)]
struct Header {
    len: u32,
    stream: StreamId,
    kind: u8,
    flags: u8,
}

impl Header {
    fn parse(bytes: [u8; HEADER_LEN]) -> Self {
        let [l0, l1, l2, l3, s0, s1, s2, s3, kind, flags] = bytes;
        Self {
            len: u32::from_be_bytes([l0, l1, l2, l3]),
            stream: StreamId(u32::from_be_bytes([s0, s1, s2, s3])),
            kind,
            flags,
        }
    }

    /// Everything that can be said against a frame before its payload is here.
    fn check(self, max_payload: u32) -> Result<(), String> {
        let Self {
            len,
            stream,
            kind,
            flags,
        } = self;
        if len > max_payload {
            return Err(format!(
                "a frame of {len} bytes of payload, where {max_payload} are allowed"
            ));
        }
        let control = stream == StreamId::CONTROL;
        match kind {
            KIND_DATA => {
                if !matches!(flags, 0 | FLAG_END | FLAG_MORE) {
                    return Err(format!("a data frame with flags {flags:#04x}"));
                }
                if control && flags == FLAG_END {
                    return Err("the control stream does not end".into());
                }
                if len == 0 && flags != FLAG_END {
                    return Err("an empty data frame that does not end its stream".into());
                }
            }
            KIND_CREDIT | KIND_RESET => {
                let expected = if kind == KIND_CREDIT { 4 } else { 0 };
                if control {
                    return Err(format!("a frame of kind {kind} on the control stream"));
                }
                if flags != 0 {
                    return Err(format!("a frame of kind {kind} with flags {flags:#04x}"));
                }
                if len != expected {
                    return Err(format!("a frame of kind {kind} with {len} bytes"));
                }
            }
            _ => return Err(format!("a frame of unknown kind {kind}")),
        }
        Ok(())
    }
}

/// Reads frames from a byte stream. It holds at most one frame that is not yet
/// complete.
#[derive(Debug)]
pub struct Decoder {
    max_payload: u32,
    header: [u8; HEADER_LEN],
    header_len: usize,
    payload: Vec<u8>,
    failed: Option<Error>,
}

impl Decoder {
    /// A decoder of frames of at most `max_frame_bytes`, header included.
    ///
    /// # Errors
    ///
    /// `invalid_params` if `max_frame_bytes` is below [`MIN_FRAME_BYTES`].
    pub fn new(max_frame_bytes: u64) -> Result<Self, Error> {
        Ok(Self {
            max_payload: max_payload(max_frame_bytes)?,
            header: [0; HEADER_LEN],
            header_len: 0,
            payload: Vec::new(),
            failed: None,
        })
    }

    /// Changes the limit, for every header completed from now on.
    ///
    /// # Errors
    ///
    /// `invalid_params`, and the limit is unchanged, if `max_frame_bytes` is
    /// below [`MIN_FRAME_BYTES`].
    pub fn set_max_frame_bytes(&mut self, max_frame_bytes: u64) -> Result<(), Error> {
        self.max_payload = max_payload(max_frame_bytes)?;
        Ok(())
    }

    /// The next frame. Takes from the front of `input` what it needs and leaves
    /// the rest; `None` means that all of `input` was taken and the frame is not
    /// complete yet.
    ///
    /// # Errors
    ///
    /// `protocol_error` if the framing is malformed. The decoder takes nothing
    /// afterwards and gives the same error again.
    pub fn decode(&mut self, input: &mut &[u8]) -> Result<Option<Frame>, Error> {
        if let Some(failed) = &self.failed {
            return Err(failed.clone());
        }
        self.read(input).map_err(|why| {
            let error = Error::protocol_error(why);
            self.failed = Some(error.clone());
            self.payload = Vec::new();
            error
        })
    }

    fn read(&mut self, input: &mut &[u8]) -> Result<Option<Frame>, String> {
        let wanted = HEADER_LEN - self.header_len;
        if wanted > 0 {
            let taken = take(input, wanted);
            self.header[self.header_len..self.header_len + taken.len()].copy_from_slice(taken);
            self.header_len += taken.len();
            if self.header_len < HEADER_LEN {
                return Ok(None);
            }
            Header::parse(self.header).check(self.max_payload)?;
        }
        let header = Header::parse(self.header);
        let len = usize::try_from(header.len).map_err(|_| "a frame too long for this machine")?;
        // Only what has arrived is stored.
        let taken = take(input, len - self.payload.len());
        self.payload.extend_from_slice(taken);
        if self.payload.len() < len {
            return Ok(None);
        }
        self.header_len = 0;
        let payload = std::mem::take(&mut self.payload);
        let stream = header.stream;
        Ok(Some(match header.kind {
            KIND_DATA => Frame::Data {
                stream,
                boundary: match header.flags {
                    FLAG_END => Boundary::End,
                    FLAG_MORE => Boundary::More,
                    _ => Boundary::Complete,
                },
                payload,
            },
            KIND_CREDIT => {
                let bytes = <[u8; 4]>::try_from(payload.as_slice())
                    .ok()
                    .and_then(|bytes| NonZeroU32::new(u32::from_be_bytes(bytes)))
                    .ok_or("a credit frame that grants nothing")?;
                Frame::Credit { stream, bytes }
            }
            _ => Frame::Reset { stream },
        }))
    }
}

/// The first `wanted` bytes of `input`, or all there are, taken off its front.
fn take<'a>(input: &mut &'a [u8], wanted: usize) -> &'a [u8] {
    let (taken, rest) = input.split_at(wanted.min(input.len()));
    *input = rest;
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_not_used_to_allocate() {
        let mut decoder = Decoder::new(MAX_FRAME_BYTES).unwrap();
        // A data frame on stream 1 that claims the longest payload allowed.
        let mut bytes = MAX_PAYLOAD.to_be_bytes().to_vec();
        bytes.extend_from_slice(&[0, 0, 0, 1, KIND_DATA, 0]);
        let mut input = bytes.as_slice();
        assert_eq!(decoder.decode(&mut input), Ok(None));
        assert_eq!(decoder.payload.capacity(), 0);
        let mut three = &[7u8; 3][..];
        assert_eq!(decoder.decode(&mut three), Ok(None));
        assert!(
            decoder.payload.capacity() < 64,
            "{}",
            decoder.payload.capacity()
        );
    }

    #[test]
    fn the_limit_is_checked_and_capped() {
        for small in [0, 10, 13] {
            assert_eq!(
                max_payload(small).unwrap_err().code(),
                &crate::ErrorCode::InvalidParams
            );
        }
        assert_eq!(max_payload(14), Ok(4));
        assert_eq!(max_payload(1000), Ok(990));
        assert_eq!(max_payload(u64::MAX), Ok(256 * 1024 - 10));
    }
}
