//! What the framing tests share.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
// Each test binary uses a part of it.
#![allow(dead_code)]

use seam_proto::hello::Limits;
use seam_proto::mux::{Event, Mux};
use seam_proto::{Error, ErrorCode};

/// Small limits, so that every one of them can be reached.
pub fn limits() -> Limits {
    Limits {
        max_frame_bytes: 110,
        max_json_depth: 64,
        max_message_bytes: 1000,
        max_streams: 4,
        max_subscriptions: 4,
        max_requests: 64,
        key_retention_seconds: 1,
    }
}

pub fn ok<T>(result: Result<T, Error>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    }
}

/// The error of a call that must fail, with this code.
pub fn refused<T: std::fmt::Debug>(result: Result<T, Error>, code: &ErrorCode) -> Error {
    match result {
        Ok(value) => panic!("accepted, not {code}: {value:?}"),
        Err(error) => {
            assert_eq!(error.code(), code, "{error}");
            error
        }
    }
}

/// All the events of `wire`.
pub fn deliver(mux: &mut Mux, wire: &[u8]) -> Result<Vec<Event>, Error> {
    let mut input = wire;
    let mut events = Vec::new();
    while let Some(event) = mux.receive(&mut input)? {
        events.push(event);
    }
    assert!(input.is_empty());
    Ok(events)
}

/// The frames due from `from`, delivered to `to`.
pub fn flush(from: &mut Mux, to: &mut Mux) -> Vec<Event> {
    let mut wire = Vec::new();
    from.flush(&mut wire);
    ok(deliver(to, &wire))
}

/// A frame as bytes, written by hand so that it can be wrong.
pub fn raw(len: u32, stream: u32, kind: u8, flags: u8, payload: &[u8]) -> Vec<u8> {
    let mut wire = len.to_be_bytes().to_vec();
    wire.extend_from_slice(&stream.to_be_bytes());
    wire.extend_from_slice(&[kind, flags]);
    wire.extend_from_slice(payload);
    wire
}

/// [`raw`] with the length of the payload.
pub fn frame(stream: u32, kind: u8, flags: u8, payload: &[u8]) -> Vec<u8> {
    let len = u32::try_from(payload.len()).unwrap();
    raw(len, stream, kind, flags, payload)
}

/// A small deterministic generator (`SplitMix64`).
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `n`.
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    /// True one time in `n`.
    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}
