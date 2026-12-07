//! The frame codec: the exact wire form, what is malformed, and that bytes in
//! any pieces give the same frames and never a panic.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::num::NonZeroU32;

use proptest::prelude::*;
use seam_proto::frame::{Boundary, Decoder, Frame, HEADER_LEN, MIN_FRAME_BYTES, StreamId};
use seam_proto::hello::MAX_FRAME_BYTES;
use seam_proto::{Error, ErrorCode};
use support::{frame, ok, raw, refused};

const MAX_PAYLOAD: usize = 256 * 1024 - HEADER_LEN;

fn data(stream: u32, boundary: Boundary, payload: &[u8]) -> Frame {
    Frame::Data {
        stream: StreamId(stream),
        boundary,
        payload: payload.to_vec(),
    }
}

fn credit(stream: u32, bytes: u32) -> Frame {
    Frame::Credit {
        stream: StreamId(stream),
        bytes: NonZeroU32::new(bytes).unwrap(),
    }
}

fn reset(stream: u32) -> Frame {
    Frame::Reset {
        stream: StreamId(stream),
    }
}

fn encoded(frame: &Frame) -> Vec<u8> {
    let mut wire = Vec::new();
    ok(frame.encode(&mut wire));
    wire
}

fn decode(decoder: &mut Decoder, wire: &[u8]) -> Result<Vec<Frame>, Error> {
    let mut input = wire;
    let mut frames = Vec::new();
    while let Some(frame) = decoder.decode(&mut input)? {
        frames.push(frame);
    }
    assert!(input.is_empty(), "input was left");
    Ok(frames)
}

/// `len:u32 | stream:u32 | kind:u8 | flags:u8 | payload`, big-endian.
#[test]
fn the_wire_form() {
    for (value, wire) in [
        (
            data(0x0102_0304, Boundary::Complete, b"ab"),
            &[0, 0, 0, 2, 1, 2, 3, 4, 0, 0, b'a', b'b'][..],
        ),
        (
            data(0, Boundary::More, b"{"),
            &[0, 0, 0, 1, 0, 0, 0, 0, 0, 2, b'{'],
        ),
        (data(1, Boundary::End, b""), &[0, 0, 0, 0, 0, 0, 0, 1, 0, 1]),
        (
            credit(5, 0x0001_0000),
            &[0, 0, 0, 4, 0, 0, 0, 5, 1, 0, 0, 1, 0, 0],
        ),
        (reset(6), &[0, 0, 0, 0, 0, 0, 0, 6, 2, 0]),
    ] {
        assert_eq!(encoded(&value), wire, "{value:?}");
        let mut decoder = ok(Decoder::new(MAX_FRAME_BYTES));
        assert_eq!(decode(&mut decoder, wire), Ok(vec![value]));
    }
}

#[test]
fn what_is_malformed() {
    let four = [0, 0, 0, 1];
    for (name, wire) in [
        ("unknown kind", frame(1, 3, 0, b"x")),
        ("unknown flag", frame(1, 0, 4, b"x")),
        ("unknown flag beside a known one", frame(1, 0, 0x82, b"x")),
        ("end and more", frame(1, 0, 3, b"x")),
        ("the control stream ending", frame(0, 0, 1, b"x")),
        ("empty data", frame(1, 0, 0, b"")),
        ("empty data with more", frame(1, 0, 2, b"")),
        ("empty control", frame(0, 0, 0, b"")),
        ("credit on control", frame(0, 1, 0, &four)),
        ("reset on control", frame(0, 2, 0, b"")),
        ("credit with a flag", frame(1, 1, 1, &four)),
        ("reset with a flag", frame(1, 2, 2, b"")),
        ("short credit", frame(1, 1, 0, &[0, 0, 1])),
        ("long credit", frame(1, 1, 0, &[0, 0, 0, 0, 1])),
        ("credit of nothing", frame(1, 1, 0, &[0, 0, 0, 0])),
        ("reset with a payload", frame(1, 2, 0, b"x")),
    ] {
        let mut decoder = ok(Decoder::new(MAX_FRAME_BYTES));
        let error = refused(decode(&mut decoder, &wire), &ErrorCode::ProtocolError);
        // Nothing that follows is trusted, a good frame included.
        let good = encoded(&reset(1));
        let mut input = good.as_slice();
        assert_eq!(decoder.decode(&mut input), Err(error), "{name}");
        assert_eq!(input.len(), good.len(), "{name}: bytes were taken");
    }
}

/// Refused from the header alone: the payload is never waited for.
#[test]
fn a_frame_longer_than_the_limit() {
    for (limit, longest) in [
        (MIN_FRAME_BYTES, 4),
        (MAX_FRAME_BYTES, MAX_PAYLOAD),
        (100, 100 - HEADER_LEN),
        // No limit raises the protocol's.
        (u64::MAX, MAX_PAYLOAD),
    ] {
        let longest_len = u32::try_from(longest).unwrap();
        let mut decoder = ok(Decoder::new(limit));
        let wire = frame(1, 0, 0, &vec![7; longest]);
        assert_eq!(decode(&mut decoder, &wire).unwrap().len(), 1, "{limit}");
        for len in [longest_len + 1, u32::MAX] {
            let mut decoder = ok(Decoder::new(limit));
            refused(
                decode(&mut decoder, &raw(len, 1, 0, 0, b"")),
                &ErrorCode::ProtocolError,
            );
        }
    }
}

#[test]
fn a_changed_limit_holds_for_the_next_frame() {
    let mut decoder = ok(Decoder::new(MAX_FRAME_BYTES));
    let wire = frame(1, 0, 0, &[0; 91]);
    assert!(decode(&mut decoder, &wire).is_ok());
    ok(decoder.set_max_frame_bytes(100));
    refused(decode(&mut decoder, &wire), &ErrorCode::ProtocolError);
}

#[test]
fn a_limit_below_the_minimum_is_refused() {
    assert_eq!(MIN_FRAME_BYTES, 14);
    for limit in [0, 10, 13] {
        refused(Decoder::new(limit), &ErrorCode::InvalidParams);
    }
    let mut decoder = ok(Decoder::new(20));
    for limit in [0, 10, 13] {
        refused(
            decoder.set_max_frame_bytes(limit),
            &ErrorCode::InvalidParams,
        );
    }
    // The failed change left the limit of 20 (10 bytes of payload) untouched.
    assert_eq!(
        decode(&mut decoder, &frame(1, 0, 0, &[7; 10]))
            .unwrap()
            .len(),
        1
    );
    refused(
        decode(&mut decoder, &frame(1, 0, 0, &[7; 11])),
        &ErrorCode::ProtocolError,
    );

    // At 14 bytes: credit (4 bytes), reset, end, and 1..=4 bytes of data pass; 5 fails.
    let mut at_min = ok(Decoder::new(14));
    for good in [
        encoded(&credit(1, 9)),
        encoded(&reset(1)),
        encoded(&data(1, Boundary::End, b"")),
        encoded(&data(1, Boundary::Complete, b"x")),
        encoded(&data(1, Boundary::Complete, b"abcd")),
    ] {
        assert_eq!(decode(&mut at_min, &good).unwrap().len(), 1);
    }
    refused(
        decode(&mut at_min, &frame(1, 0, 0, b"abcde")),
        &ErrorCode::ProtocolError,
    );
}

#[test]
fn the_encoder_writes_nothing_a_decoder_refuses() {
    let mut wire = b"before".to_vec();
    for value in [
        data(1, Boundary::Complete, b""),
        data(1, Boundary::More, b""),
        data(0, Boundary::End, b"x"),
        data(1, Boundary::Complete, &vec![0; MAX_PAYLOAD + 1]),
        credit(0, 1),
        reset(0),
    ] {
        refused(value.encode(&mut wire), &ErrorCode::InvalidParams);
        assert_eq!(wire, b"before");
    }
    ok(data(1, Boundary::Complete, &vec![0; MAX_PAYLOAD]).encode(&mut wire));
}

fn frames() -> impl Strategy<Value = Frame> {
    let payload = proptest::collection::vec(any::<u8>(), 1..300);
    let boundary = prop_oneof![
        Just(Boundary::Complete),
        Just(Boundary::More),
        Just(Boundary::End)
    ];
    prop_oneof![
        (1..=u32::MAX, boundary, payload.clone()).prop_map(|(s, b, p)| data(s, b, &p)),
        (any::<bool>(), payload).prop_map(|(more, p)| {
            let boundary = if more {
                Boundary::More
            } else {
                Boundary::Complete
            };
            data(0, boundary, &p)
        }),
        (1..=u32::MAX).prop_map(|s| data(s, Boundary::End, b"")),
        (1..=u32::MAX, 1..=u32::MAX).prop_map(|(s, n)| credit(s, n)),
        (1..=u32::MAX).prop_map(reset),
    ]
}

/// Gives `wire` to a decoder in the pieces that `cuts` makes.
fn in_pieces(wire: &[u8], cuts: &[usize]) -> (Vec<Frame>, Option<Error>) {
    let mut decoder = ok(Decoder::new(MAX_FRAME_BYTES));
    let mut frames = Vec::new();
    let mut rest = wire;
    let mut cuts = cuts.iter().copied().cycle();
    while !rest.is_empty() {
        let (piece, after) = rest.split_at(cuts.next().unwrap_or(1).clamp(1, rest.len()));
        rest = after;
        let mut input = piece;
        loop {
            match decoder.decode(&mut input) {
                Ok(Some(frame)) => frames.push(frame),
                Ok(None) => break,
                Err(error) => return (frames, Some(error)),
            }
        }
        assert!(input.is_empty());
    }
    (frames, None)
}

proptest! {
    #[test]
    fn frames_survive_any_pieces(
        sent in proptest::collection::vec(frames(), 1..8),
        cuts in proptest::collection::vec(1..40usize, 1..8),
    ) {
        let wire: Vec<u8> = sent.iter().flat_map(encoded).collect();
        prop_assert_eq!(in_pieces(&wire, &cuts), (sent, None));
    }

    /// Arbitrary bytes never panic, and give the same however they are cut.
    #[test]
    fn arbitrary_bytes(
        wire in proptest::collection::vec(any::<u8>(), 0..400),
        small in proptest::collection::vec(prop_oneof![Just(0u8), 0..4u8, any::<u8>()], 0..400),
        cuts in proptest::collection::vec(1..20usize, 1..8),
    ) {
        // Mostly small bytes get past the header checks far more often.
        for wire in [wire, small] {
            let whole = in_pieces(&wire, &[usize::MAX]);
            prop_assert_eq!(in_pieces(&wire, &cuts), whole);
        }
    }
}
