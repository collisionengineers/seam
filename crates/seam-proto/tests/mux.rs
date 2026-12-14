//! Streams and flow control: what each side may do, and what a peer that does
//! something else gets.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use seam_proto::frame::{Boundary, Decoder, Frame, StreamId};
use seam_proto::hello::{Limits, MIN_FRAME_BYTES};
use seam_proto::mux::{Event, Mux, Side};
use seam_proto::{ErrorCode, LimitData, LimitKind};
use support::{deliver, flush, frame, limits, ok, raw, refused};

const DATA: u8 = 0;
const CREDIT: u8 = 1;
const RESET: u8 = 2;
const END: u8 = 1;
const MORE: u8 = 2;

fn pair() -> (Mux, Mux) {
    (
        ok(Mux::new(Side::Connector, &limits())),
        ok(Mux::new(Side::Acceptor, &limits())),
    )
}

/// A stream that both sides have and each may receive `window` bytes on.
fn stream(a: &mut Mux, b: &mut Mux, window: u32) -> StreamId {
    let id = ok(a.open());
    ok(b.accept(id));
    ok(b.grant(id, window));
    assert_eq!(flush(b, a), [Event::Writable { stream: id }]);
    ok(a.grant(id, window));
    assert_eq!(flush(a, b), [Event::Writable { stream: id }]);
    id
}

/// One call of `send`, delivered.
fn send(
    from: &mut Mux,
    to: &mut Mux,
    id: StreamId,
    bytes: &[u8],
    boundary: Boundary,
) -> (usize, Vec<Event>) {
    let mut wire = Vec::new();
    let taken = ok(from.send(id, bytes, boundary, &mut wire));
    (taken, ok(deliver(to, &wire)))
}

fn data(id: StreamId, payload: &[u8], boundary: Boundary) -> Event {
    Event::Data {
        stream: id,
        payload: payload.to_vec(),
        boundary,
    }
}

fn limit_of(error: &seam_proto::Error) -> (LimitKind, u64) {
    let data: LimitData = error.data_as().expect("no limit data");
    (data.limit, data.max)
}

#[test]
fn numbers_are_odd_or_even_and_rise() {
    let (mut a, mut b) = pair();
    assert_eq!(ok(a.open()), StreamId(1));
    assert_eq!(ok(a.open()), StreamId(3));
    assert_eq!(ok(b.open()), StreamId(2));
    ok(b.accept(StreamId(1)));
    ok(b.accept(StreamId(3)));
    ok(a.accept(StreamId(2)));
    assert_eq!((a.streams(), b.streams()), (3, 3));
}

#[test]
fn a_stream_is_opened_once() {
    let (_, mut b) = pair();
    ok(b.accept(StreamId(5)));
    // Again, and a lower number than one already used.
    for id in [5, 3] {
        refused(b.accept(StreamId(id)), &ErrorCode::InvalidParams);
    }
    // Also after it is gone.
    ok(b.reset(StreamId(5)));
    b.flush(&mut Vec::new());
    assert_eq!(b.streams(), 0);
    refused(b.accept(StreamId(5)), &ErrorCode::InvalidParams);
    // The connection stays.
    ok(b.accept(StreamId(7)));
}

#[test]
fn only_the_peer_s_numbers_are_accepted() {
    let (mut a, mut b) = pair();
    for id in [0, 2] {
        refused(b.accept(StreamId(id)), &ErrorCode::InvalidParams);
    }
    for id in [0, 1] {
        refused(a.accept(StreamId(id)), &ErrorCode::InvalidParams);
    }
}

#[test]
fn max_streams_is_an_error_with_a_code_and_the_connection_stays() {
    let (mut a, mut b) = pair();
    for _ in 0..4 {
        let id = ok(a.open());
        ok(b.accept(id));
    }
    let error = refused(a.open(), &ErrorCode::LimitExceeded);
    assert_eq!(limit_of(&error), (LimitKind::Streams, 4));
    let error = refused(b.accept(StreamId(9)), &ErrorCode::LimitExceeded);
    assert_eq!(limit_of(&error), (LimitKind::Streams, 4));
    // The refused number cannot be accepted again, and was never opened.
    refused(b.accept(StreamId(9)), &ErrorCode::InvalidParams);
    // Room again once one is gone and the peer has been told.
    ok(a.reset(StreamId(1)));
    refused(a.open(), &ErrorCode::LimitExceeded);
    assert_eq!(
        flush(&mut a, &mut b),
        [Event::Reset {
            stream: StreamId(1)
        }]
    );
    assert_eq!((a.streams(), b.streams()), (3, 3));
    let id = ok(a.open());
    assert_eq!(id, StreamId(9), "a refused `open` uses no number up");
    // Peer refused `9`: `drop_unopened` drops it without writing a frame.
    ok(a.drop_unopened(id));
    let mut wire = Vec::new();
    a.flush(&mut wire);
    assert_eq!(wire, b"");
    assert_eq!(a.streams(), 3);
    let next = ok(a.open());
    assert_eq!(next, StreamId(11));
    ok(b.accept(next));
}

#[test]
fn nothing_is_sent_without_credit() {
    let (mut a, mut b) = pair();
    let id = ok(a.open());
    ok(b.accept(id));
    // A peer that never grants: nothing is taken and nothing is kept.
    let mut wire = Vec::new();
    for _ in 0..3 {
        assert_eq!(a.send(id, b"abc", Boundary::Complete, &mut wire), Ok(0));
    }
    assert_eq!(wire, b"");
    assert_eq!(a.credit(id), 0);
    // A grant counts only once it has arrived.
    ok(b.grant(id, 2));
    assert_eq!(a.credit(id), 0);
    flush(&mut b, &mut a);
    assert_eq!(a.credit(id), 2);
    let (taken, events) = send(&mut a, &mut b, id, b"abc", Boundary::Complete);
    assert_eq!((taken, events), (2, vec![data(id, b"ab", Boundary::More)]));
    assert_eq!(a.credit(id), 0);
    assert_eq!(a.send(id, b"c", Boundary::Complete, &mut wire), Ok(0));
}

#[test]
fn what_is_consumed_is_granted_again() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 5);
    assert_eq!(send(&mut a, &mut b, id, b"abcde", Boundary::Complete).0, 5);
    // Received is not consumed.
    assert_eq!(flush(&mut b, &mut a), []);
    ok(b.consume(id, 3));
    assert_eq!(a.credit(id), 0);
    assert_eq!(flush(&mut b, &mut a), [Event::Writable { stream: id }]);
    assert_eq!(a.credit(id), 3);
    // Once, not on every flush.
    assert_eq!(flush(&mut b, &mut a), []);
    refused(b.consume(id, 3), &ErrorCode::InvalidParams);
    ok(b.consume(id, 2));
    refused(b.consume(id, 1), &ErrorCode::InvalidParams);
    flush(&mut b, &mut a);
    assert_eq!(a.credit(id), 5);
}

#[test]
fn a_peer_that_sends_more_than_its_credit_is_cut_off() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 5);
    assert_eq!(
        deliver(&mut b, &frame(id.0, DATA, 0, b"abcd")),
        Ok(vec![data(id, b"abcd", Boundary::Complete)])
    );
    // One byte is left of the five.
    let error = refused(
        deliver(&mut b, &frame(id.0, DATA, 0, b"ef")),
        &ErrorCode::ProtocolError,
    );
    // For good.
    let mut input = &frame(id.0, DATA, 0, b"e")[..];
    assert_eq!(b.receive(&mut input), Err(error));
}

#[test]
fn credit_not_yet_written_does_not_count() {
    let (mut a, mut b) = pair();
    let id = ok(a.open());
    ok(b.accept(id));
    ok(b.grant(id, 5));
    refused(
        deliver(&mut b, &frame(id.0, DATA, 0, b"a")),
        &ErrorCode::ProtocolError,
    );
}

#[test]
fn consumed_bytes_are_credit_only_once_written() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 2);
    ok(deliver(&mut b, &frame(id.0, DATA, 0, b"ab")));
    ok(b.consume(id, 2));
    refused(
        deliver(&mut b, &frame(id.0, DATA, 0, b"c")),
        &ErrorCode::ProtocolError,
    );
}

fn all_four_frames(id: u32) -> [Vec<u8>; 4] {
    [
        frame(id, DATA, 0, b"x"),
        frame(id, DATA, END, b""),
        frame(id, CREDIT, 0, &[0, 0, 0, 1]),
        frame(id, RESET, 0, b""),
    ]
}

#[test]
fn frames_for_a_stream_that_was_never_opened() {
    // Data, end, credit and reset all end the connection on a stream that was
    // never opened: the next number, one of this side's own and a higher one.
    for id in [1, 2, 7] {
        for wire in all_four_frames(id) {
            let (_, mut b) = pair();
            refused(deliver(&mut b, &wire), &ErrorCode::ProtocolError);
        }
    }

    // Skipped numbers below the peer's highest opened stream (both while that
    // stream is open and after it has closed) end the connection too.
    for close_five in [false, true] {
        for skipped in [1, 3] {
            for wire in all_four_frames(skipped) {
                let (_, mut b) = pair();
                ok(b.accept(StreamId(5)));
                if close_five {
                    ok(b.reset(StreamId(5)));
                    b.flush(&mut Vec::new());
                }
                refused(deliver(&mut b, &wire), &ErrorCode::ProtocolError);
            }
        }
    }

    // A stream number refused at `max_streams` was never opened either; the same
    // holds on the opener after `drop_unopened`.
    for wire in all_four_frames(9) {
        let (mut a, mut b) = pair();
        for _ in 0..4 {
            let id = ok(a.open());
            ok(b.accept(id));
        }
        refused(b.accept(StreamId(9)), &ErrorCode::LimitExceeded);
        refused(deliver(&mut b, &wire), &ErrorCode::ProtocolError);
    }
    for wire in all_four_frames(1) {
        let (mut a, _) = pair();
        let id = ok(a.open());
        assert_eq!(id, StreamId(1));
        ok(a.drop_unopened(id));
        refused(deliver(&mut a, &wire), &ErrorCode::ProtocolError);
    }

    let (mut a, mut b) = pair();
    refused(b.consume(StreamId(1), 0), &ErrorCode::NotFound);
    refused(b.reset(StreamId(2)), &ErrorCode::NotFound);
    refused(b.grant(StreamId(1), 1), &ErrorCode::NotFound);
    refused(b.drop_unopened(StreamId(1)), &ErrorCode::NotFound);
    refused(
        b.send(StreamId(1), b"x", Boundary::Complete, &mut Vec::new()),
        &ErrorCode::NotFound,
    );
    // `drop_unopened` refuses peer streams and streams already used.
    let id = ok(a.open());
    ok(b.accept(id));
    refused(b.drop_unopened(id), &ErrorCode::InvalidParams);
    ok(a.grant(id, 4));
    refused(a.drop_unopened(id), &ErrorCode::InvalidParams);
}

#[test]
fn late_frames_on_closed_and_reset_streams_are_ignored() {
    let (mut a, mut b) = pair();
    let ended = stream(&mut a, &mut b, 8);
    send(&mut a, &mut b, ended, b"hi", Boundary::End);
    ok(b.consume(ended, 2));
    send(&mut b, &mut a, ended, b"", Boundary::End);

    let reset_ours = stream(&mut a, &mut b, 8);
    ok(b.reset(reset_ours));
    flush(&mut b, &mut a);

    let reset_peer = stream(&mut a, &mut b, 8);
    ok(a.reset(reset_peer));
    flush(&mut a, &mut b);

    assert_eq!((a.streams(), b.streams()), (0, 0));
    for id in [ended, reset_ours, reset_peer] {
        for wire in all_four_frames(id.0) {
            assert_eq!(deliver(&mut a, &wire), Ok(vec![]));
            assert_eq!(deliver(&mut b, &wire), Ok(vec![]));
        }
    }
}

#[test]
fn many_opened_and_closed_streams_stay_distinct_from_skipped_ones() {
    let (mut a, mut b) = pair();
    // Skip 1 and 3, then open and close 1,000 streams (mixing clean end, local
    // reset and peer reset, with occasional skipped numbers along the way).
    let _ = ok(a.open()); // 1, never sent
    ok(a.drop_unopened(StreamId(1)));
    let _ = ok(a.open()); // 3, never sent
    ok(a.drop_unopened(StreamId(3)));

    let mut opened = Vec::new();
    let mut skipped = vec![1u32, 3];
    for step in 0..1_000u32 {
        if step % 97 == 50 {
            let s = ok(a.open());
            ok(a.drop_unopened(s));
            skipped.push(s.0);
        }
        let id = ok(a.open());
        ok(b.accept(id));
        opened.push(id.0);
        match step % 3 {
            0 => {
                send(&mut a, &mut b, id, b"", Boundary::End);
                send(&mut b, &mut a, id, b"", Boundary::End);
            }
            1 => {
                ok(a.reset(id));
                flush(&mut a, &mut b);
            }
            _ => {
                ok(b.reset(id));
                flush(&mut b, &mut a);
            }
        }
    }
    assert_eq!((a.streams(), b.streams()), (0, 0));

    // Every closed or reset stream ignores late frames.
    for &id in &opened {
        for wire in all_four_frames(id) {
            assert_eq!(deliver(&mut b, &wire), Ok(vec![]));
        }
    }
    // Every skipped stream closes the connection on any frame.
    for &id in &skipped {
        for wire in all_four_frames(id) {
            let mut probe = ok(Mux::new(Side::Acceptor, &limits()));
            for &open_id in &[5u32, opened[500], *opened.last().unwrap()] {
                if open_id != id {
                    ok(probe.accept(StreamId(open_id)));
                    ok(probe.reset(StreamId(open_id)));
                    probe.flush(&mut Vec::new());
                }
            }
            refused(deliver(&mut probe, &wire), &ErrorCode::ProtocolError);
        }
    }
    // And on `b` itself after all 1,000 streams, a skipped number still cuts off.
    refused(
        deliver(&mut b, &frame(skipped[5], DATA, 0, b"x")),
        &ErrorCode::ProtocolError,
    );
}

#[test]
fn a_half_closed_stream_goes_on_the_other_way() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    let (taken, events) = send(&mut a, &mut b, id, b"ask", Boundary::End);
    assert_eq!((taken, events), (3, vec![data(id, b"ask", Boundary::End)]));
    // This side may not send again, and takes no more credit for itself.
    for boundary in [Boundary::Complete, Boundary::End] {
        refused(
            a.send(id, b"", boundary, &mut Vec::new()),
            &ErrorCode::InvalidParams,
        );
    }
    assert_eq!(a.credit(id), 0);
    // The other way still flows, credit and all.
    ok(b.consume(id, 3));
    assert_eq!(flush(&mut b, &mut a), [], "no credit after the peer's end");
    let (_, events) = send(&mut b, &mut a, id, b"answered", Boundary::Complete);
    assert_eq!(events, [data(id, b"answered", Boundary::Complete)]);
    assert_eq!(b.credit(id), 0);
    ok(a.consume(id, 8));
    assert_eq!(flush(&mut a, &mut b), [Event::Writable { stream: id }]);
    assert_eq!((a.streams(), b.streams()), (1, 1));
    let (_, events) = send(&mut b, &mut a, id, b"", Boundary::End);
    assert_eq!(events, [data(id, b"", Boundary::End)]);
    // Gone where both have ended and all is consumed.
    assert_eq!((a.streams(), b.streams()), (0, 0));
}

/// A peer that has ended takes no more credit: none is written to it.
#[test]
fn no_credit_is_written_after_the_peer_s_end() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    send(&mut a, &mut b, id, b"abc", Boundary::Complete);
    // Due and not yet written when the end arrives.
    ok(b.consume(id, 1));
    send(&mut a, &mut b, id, b"de", Boundary::End);
    // Consumed and granted after it.
    ok(b.consume(id, 2));
    ok(b.grant(id, 5));
    let mut wire = Vec::new();
    b.flush(&mut wire);
    assert_eq!(wire, b"");
}

#[test]
fn an_ended_stream_stays_until_what_arrived_is_consumed() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    send(&mut b, &mut a, id, b"", Boundary::End);
    send(&mut a, &mut b, id, b"abc", Boundary::End);
    assert_eq!(a.streams(), 0);
    assert_eq!(b.streams(), 1);
    ok(b.consume(id, 2));
    assert_eq!(b.streams(), 1);
    ok(b.consume(id, 1));
    assert_eq!(b.streams(), 0);
    assert_eq!(b.consume(id, 1), Ok(()), "gone");
}

#[test]
fn data_after_the_peer_s_end_is_cut_off() {
    for after in [frame(1, DATA, 0, b"x"), frame(1, DATA, END, b"")] {
        let (mut a, mut b) = pair();
        let id = stream(&mut a, &mut b, 8);
        assert_eq!(id, StreamId(1));
        send(&mut a, &mut b, id, b"a", Boundary::End);
        refused(deliver(&mut b, &after), &ErrorCode::ProtocolError);
    }
}

#[test]
fn an_end_needs_no_credit() {
    let (mut a, mut b) = pair();
    let id = ok(a.open());
    ok(b.accept(id));
    assert_eq!(
        send(&mut a, &mut b, id, b"", Boundary::End).1,
        [data(id, b"", Boundary::End)]
    );
    // An empty message that ends nothing is no frame at all.
    let mut wire = Vec::new();
    for boundary in [Boundary::Complete, Boundary::More] {
        assert_eq!(b.send(id, b"", boundary, &mut wire), Ok(0));
    }
    assert_eq!(wire, b"");
}

#[test]
fn the_end_waits_for_the_last_byte() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 2);
    let (taken, events) = send(&mut a, &mut b, id, b"abc", Boundary::End);
    assert_eq!((taken, events), (2, vec![data(id, b"ab", Boundary::More)]));
    ok(b.consume(id, 2));
    flush(&mut b, &mut a);
    let (taken, events) = send(&mut a, &mut b, id, b"c", Boundary::End);
    assert_eq!((taken, events), (1, vec![data(id, b"c", Boundary::End)]));
}

#[test]
fn a_payload_larger_than_a_frame_is_split() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 500);
    // 110 bytes of frame hold 100 of payload.
    let (taken, events) = send(&mut a, &mut b, id, &[9; 150], Boundary::Complete);
    assert_eq!(taken, 100);
    assert_eq!(events, [data(id, &[9; 100], Boundary::More)]);
    let (taken, events) = send(&mut a, &mut b, id, &[9; 100], Boundary::Complete);
    assert_eq!(taken, 100);
    assert_eq!(events, [data(id, &[9; 100], Boundary::Complete)]);
    // `More` stays `More` when all of it is taken.
    let (_, events) = send(&mut a, &mut b, id, b"x", Boundary::More);
    assert_eq!(events, [data(id, b"x", Boundary::More)]);
}

#[test]
fn a_slow_reader_stops_its_own_stream_only() {
    let (mut a, mut b) = pair();
    let slow = stream(&mut a, &mut b, 4);
    let quick = stream(&mut a, &mut b, 4);
    assert_eq!(send(&mut a, &mut b, slow, b"1234", Boundary::Complete).0, 4);
    for _ in 0..50 {
        assert_eq!(
            send(&mut a, &mut b, quick, b"1234", Boundary::Complete).0,
            4
        );
        ok(b.consume(quick, 4));
        flush(&mut b, &mut a);
        assert_eq!(send(&mut a, &mut b, slow, b"5", Boundary::Complete).0, 0);
    }
}

#[test]
fn a_reset_drops_both_ways() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    // What is on its way when the reset is made.
    let mut late = Vec::new();
    ok(a.send(id, b"late", Boundary::End, &mut late));
    ok(b.consume(id, 0));
    ok(b.reset(id));
    refused(
        b.send(id, b"x", Boundary::Complete, &mut Vec::new()),
        &ErrorCode::NotFound,
    );
    refused(b.grant(id, 1), &ErrorCode::NotFound);
    assert_eq!(b.credit(id), 0);
    assert_eq!(b.streams(), 1, "until the frame is written");
    // Before and after the frame is written, what arrives is dropped, even more
    // than was granted.
    assert_eq!(deliver(&mut b, &frame(id.0, DATA, 0, &[0; 50])), Ok(vec![]));
    assert_eq!(
        deliver(&mut b, &frame(id.0, CREDIT, 0, &[0, 0, 0, 9])),
        Ok(vec![])
    );
    assert_eq!(b.consume(id, 99), Ok(()));
    assert_eq!(flush(&mut b, &mut a), [Event::Reset { stream: id }]);
    assert_eq!((a.streams(), b.streams()), (0, 0));
    assert_eq!(deliver(&mut b, &late), Ok(vec![]));
    for wire in [
        frame(id.0, DATA, 0, b"x"),
        frame(id.0, CREDIT, 0, &[0, 0, 0, 1]),
        frame(id.0, RESET, 0, b""),
    ] {
        assert_eq!(deliver(&mut a, &wire), Ok(vec![]));
        assert_eq!(deliver(&mut b, &wire), Ok(vec![]));
    }
    refused(
        a.send(id, b"x", Boundary::Complete, &mut Vec::new()),
        &ErrorCode::NotFound,
    );
    assert_eq!(a.reset(id), Ok(()));
    let mut wire = Vec::new();
    a.flush(&mut wire);
    assert_eq!(wire, b"", "a stream that is gone is not reset again");
}

#[test]
fn two_resets_that_cross() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    ok(a.reset(id));
    ok(b.reset(id));
    assert_eq!(flush(&mut a, &mut b), []);
    assert_eq!(flush(&mut b, &mut a), []);
    assert_eq!((a.streams(), b.streams()), (0, 0));
}

/// Opening and resetting again and again, with nothing written, cannot pile up.
#[test]
fn resets_that_wait_to_be_written_are_bounded() {
    let (_, mut b) = pair();
    for n in 0..1000u32 {
        let id = StreamId(2 * n + 1);
        if b.accept(id).is_ok() {
            ok(b.reset(id));
        }
    }
    assert_eq!(b.streams(), 4);
    let mut wire = Vec::new();
    b.flush(&mut wire);
    assert_eq!(wire.len(), 4 * 10);
}

#[test]
fn flush_writes_one_frame_a_stream() {
    let (mut a, mut b) = pair();
    let id = ok(a.open());
    ok(b.accept(id));
    ok(b.grant(id, 3));
    ok(b.grant(id, 4));
    let mut wire = Vec::new();
    b.flush(&mut wire);
    assert_eq!(wire, frame(id.0, CREDIT, 0, &[0, 0, 0, 7]));
}

#[test]
fn a_window_cannot_pass_what_the_wire_holds() {
    let (mut a, _) = pair();
    let id = ok(a.open());
    ok(a.grant(id, u32::MAX - 1));
    ok(a.grant(id, 1));
    refused(a.grant(id, 1), &ErrorCode::InvalidParams);
}

#[test]
fn control_messages() {
    let (mut a, mut b) = pair();
    // As long as allowed, in ten frames of 100 bytes.
    let long: Vec<u8> = (0..=u8::MAX).cycle().take(1000).collect();
    let mut wire = Vec::new();
    ok(a.send_control(&long, &mut wire));
    assert_eq!(wire.len(), 1000 + 10 * 10);
    ok(a.send_control(b"{}", &mut wire));
    // A byte at a time.
    let mut events = Vec::new();
    for byte in wire.chunks(1) {
        events.extend(ok(deliver(&mut b, byte)));
    }
    assert_eq!(
        events,
        [Event::Control(long), Event::Control(b"{}".to_vec())]
    );
}

#[test]
fn a_control_message_may_be_interrupted_by_data() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 8);
    let mut wire = frame(0, DATA, MORE, b"ab");
    wire.extend(frame(id.0, DATA, 0, b"data"));
    wire.extend(frame(0, DATA, 0, b"cd"));
    assert_eq!(
        deliver(&mut b, &wire),
        Ok(vec![
            data(id, b"data", Boundary::Complete),
            Event::Control(b"abcd".to_vec())
        ])
    );
}

#[test]
fn a_control_message_that_is_too_long_is_refused_and_the_connection_stays() {
    let (mut a, _) = pair();
    let mut wire = Vec::new();
    let error = refused(
        a.send_control(&[0; 1001], &mut wire),
        &ErrorCode::LimitExceeded,
    );
    assert_eq!(limit_of(&error), (LimitKind::MessageBytes, 1000));
    refused(a.send_control(b"", &mut wire), &ErrorCode::InvalidParams);
    assert_eq!(wire, b"");

    // From a peer that sends it all the same: one error, whatever the frames.
    for (frames, last) in [(10, 1), (10, 100), (30, 100)] {
        let (_, mut b) = pair();
        let mut wire = Vec::new();
        for _ in 0..frames {
            wire.extend(frame(0, DATA, MORE, &[1; 100]));
        }
        wire.extend(frame(0, DATA, 0, &vec![1; last]));
        wire.extend(frame(0, DATA, 0, b"next"));
        let events = ok(deliver(&mut b, &wire));
        let [Event::ControlTooLarge(error), Event::Control(next)] = events.as_slice() else {
            panic!("{events:?}");
        };
        assert_eq!(error.code(), &ErrorCode::LimitExceeded);
        assert_eq!(limit_of(error), (LimitKind::MessageBytes, 1000));
        assert_eq!(next, b"next");
    }
    // Too long in its last frame: nothing is skipped afterwards.
    let (_, mut b) = pair();
    for _ in 0..3 {
        ok(deliver(&mut b, &frame(0, DATA, MORE, &[1; 100])));
    }
    ok(b.set_limits(&Limits {
        max_message_bytes: 300,
        ..limits()
    }));
    let mut wire = frame(0, DATA, 0, &[1; 1]);
    wire.extend(frame(0, DATA, MORE, &[2; 100]));
    wire.extend(frame(0, DATA, MORE, &[2; 100]));
    wire.extend(frame(0, DATA, 0, &[2; 100]));
    let events = ok(deliver(&mut b, &wire));
    let [Event::ControlTooLarge(_), Event::Control(next)] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(next, &[2; 300]);
}

#[test]
fn a_lowered_limit_below_what_has_arrived() {
    let (_, mut b) = pair();
    for _ in 0..3 {
        ok(deliver(&mut b, &frame(0, DATA, MORE, &[1; 100])));
    }
    ok(b.set_limits(&Limits {
        max_message_bytes: 256,
        ..limits()
    }));
    let events = ok(deliver(&mut b, &frame(0, DATA, 0, b"x")));
    assert!(
        matches!(events.as_slice(), [Event::ControlTooLarge(_)]),
        "{events:?}"
    );
}

#[test]
fn a_frame_longer_than_the_limit_ends_the_connection() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 500);
    let error = refused(
        deliver(&mut b, &raw(101, id.0, DATA, 0, b"")),
        &ErrorCode::ProtocolError,
    );
    let mut input = &frame(0, DATA, 0, b"{}")[..];
    assert_eq!(b.receive(&mut input), Err(error));
}

#[test]
fn new_limits_hold_both_ways() {
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 500);
    let lower = Limits {
        max_frame_bytes: 20,
        max_streams: 1,
        ..limits()
    };
    ok(a.set_limits(&lower));
    assert_eq!(send(&mut a, &mut b, id, &[0; 50], Boundary::Complete).0, 10);
    refused(a.open(), &ErrorCode::LimitExceeded);
    let mut wire = Vec::new();
    ok(a.send_control(&[0; 15], &mut wire));
    assert_eq!(wire.len(), 15 + 2 * 10);
    refused(
        deliver(&mut a, &raw(11, 0, DATA, 0, b"")),
        &ErrorCode::ProtocolError,
    );
}

#[test]
fn frame_limits_below_the_minimum_are_refused_in_both_directions() {
    assert_eq!(MIN_FRAME_BYTES, 14);
    for bad in [0, 10, 13] {
        let too_small = Limits {
            max_frame_bytes: bad,
            ..limits()
        };
        refused(too_small.accept(), &ErrorCode::InvalidParams);
        refused(
            Mux::new(Side::Connector, &too_small),
            &ErrorCode::InvalidParams,
        );
        refused(
            Mux::new(Side::Acceptor, &too_small),
            &ErrorCode::InvalidParams,
        );
    }

    // `set_limits` refuses 0, 10 and 13 without changing existing limits.
    let (mut a, mut b) = pair();
    let id = stream(&mut a, &mut b, 50);
    let twenty = Limits {
        max_frame_bytes: 20,
        ..limits()
    };
    ok(a.set_limits(&twenty));
    for bad in [0, 10, 13] {
        refused(
            a.set_limits(&Limits {
                max_frame_bytes: bad,
                max_streams: 0,
                max_message_bytes: 0,
                ..limits()
            }),
            &ErrorCode::InvalidParams,
        );
    }
    assert_eq!(send(&mut a, &mut b, id, &[5; 25], Boundary::Complete).0, 10);
    assert_eq!(
        deliver(&mut a, &frame(0, DATA, 0, &[6; 10])),
        Ok(vec![Event::Control(vec![6; 10])])
    );
    refused(
        deliver(&mut a, &frame(0, DATA, 0, &[6; 11])),
        &ErrorCode::ProtocolError,
    );

    // At the 14-byte minimum, both directions honour 14 bytes (4 bytes payload)
    // and never emit or accept a 15-byte frame.
    let min_limits = Limits {
        max_frame_bytes: 14,
        ..limits()
    };
    ok(min_limits.accept());
    let mut c = ok(Mux::new(Side::Connector, &min_limits));
    let mut d = ok(Mux::new(Side::Acceptor, &min_limits));
    let id = ok(c.open());
    ok(d.accept(id));
    ok(d.grant(id, 20));
    let mut out = Vec::new();
    d.flush(&mut out);
    assert_eq!(out.len(), 14, "credit frame is 14 bytes");
    assert_eq!(
        deliver(&mut c, &out),
        Ok(vec![Event::Writable { stream: id }])
    );

    out.clear();
    let taken = ok(c.send(id, b"abcdefghi", Boundary::Complete, &mut out));
    assert_eq!(taken, 4);
    assert_eq!(out.len(), 14, "outbound data frame never exceeds 14 bytes");
    assert_eq!(
        deliver(&mut d, &out),
        Ok(vec![data(id, b"abcd", Boundary::More)])
    );

    out.clear();
    ok(c.send_control(b"012345678", &mut out));
    let mut check_dec = ok(Decoder::new(14));
    let mut slice = out.as_slice();
    let mut count = 0;
    while let Some(decoded) = ok(check_dec.decode(&mut slice)) {
        if let Frame::Data { payload, .. } = decoded {
            assert!(payload.len() <= 4);
        }
        count += 1;
    }
    assert_eq!(count, 3);
    assert_eq!(
        deliver(&mut d, &out),
        Ok(vec![Event::Control(b"012345678".to_vec())])
    );
    refused(
        deliver(&mut d, &frame(id.0, DATA, 0, b"12345")),
        &ErrorCode::ProtocolError,
    );
}

/// The reviewer's input: returns how many late frames `a` ignored in an
/// interval that absorbed a forgotten gap.
fn pipelined_refusals_case(refusals: u32) -> u64 {
    const YES: u8 = 1;
    const NO: u8 = 2;
    let reply = |tag: u8, id: StreamId| {
        let mut msg = vec![tag];
        msg.extend_from_slice(&id.0.to_be_bytes());
        msg
    };

    let a_limits = Limits {
        max_streams: 10_000,
        ..limits()
    };
    let b_limits = Limits {
        max_streams: u64::from(refusals) + 1,
        ..limits()
    };
    let mut a = ok(Mux::new(Side::Connector, &a_limits));
    let mut b = ok(Mux::new(Side::Acceptor, &b_limits));

    // Fill `b` to one slot below `max_streams` with streams of its own that
    // will come and go as `a`'s pipelined requests arrive.
    let mut b_own = Vec::new();
    for _ in 0..refusals {
        let even = ok(b.open());
        ok(a.accept(even));
        b_own.push(even);
    }

    // 1. A opens stream 1 and pipelines `2 * refusals` more open requests.
    let first = ok(a.open());
    assert_eq!(first, StreamId(1));
    let mut pipelined = Vec::with_capacity(2 * refusals as usize);
    for _ in 0..(2 * refusals) {
        pipelined.push(ok(a.open()));
    }

    // 2. B accepts stream 1 (reaching `max_streams`), then refuses and accepts
    // every other pipelined request as its own streams finish one by one.
    ok(b.accept(first));
    let mut b_first_answer = Vec::new();
    ok(b.send_control(&reply(YES, first), &mut b_first_answer));
    assert_eq!(
        deliver(&mut a, &b_first_answer),
        Ok(vec![Event::Control(reply(YES, first))])
    );

    // 3. A grants credit on 1, and B prepares its remaining answers followed by
    // 4 bytes on 1.
    ok(a.grant(first, 8));
    assert_eq!(flush(&mut a, &mut b), [Event::Writable { stream: first }]);

    let mut b_wire = Vec::new();
    let mut b_resets = Vec::new();
    for (k, &[refused_id, accepted_id]) in pipelined.as_chunks::<2>().0.iter().enumerate() {
        refused(b.accept(refused_id), &ErrorCode::LimitExceeded);
        ok(b.send_control(&reply(NO, refused_id), &mut b_wire));

        ok(b.reset(b_own[k]));
        b.flush(&mut b_resets);

        ok(b.accept(accepted_id));
        ok(b.send_control(&reply(YES, accepted_id), &mut b_wire));
    }
    assert_eq!(
        ok(b.send(first, b"late", Boundary::Complete, &mut b_wire)),
        4
    );

    // 4. A resets 1 and flushes; B has not yet read the reset.
    ok(a.reset(first));
    let mut a_reset = Vec::new();
    a.flush(&mut a_reset);

    // 5 & 6. A reads B's answers (calling `drop_unopened` on each refusal) and
    // then B's in-flight data on stream 1: the late data is ignored and the
    // connection stays up.
    let mut slice = b_wire.as_slice();
    let mut saw_yes = 0u32;
    let mut saw_no = 0u32;
    while let Some(event) = ok(a.receive(&mut slice)) {
        match event {
            Event::Control(bytes) => {
                let id = StreamId(u32::from_be_bytes(bytes[1..5].try_into().unwrap()));
                match bytes[0] {
                    YES => saw_yes += 1,
                    NO => {
                        ok(a.drop_unopened(id));
                        saw_no += 1;
                    }
                    other => panic!("unexpected control tag {other}"),
                }
            }
            other => panic!("unexpected event on reset stream: {other:?}"),
        }
    }
    assert_eq!((saw_yes, saw_no), (refusals, refusals));
    // The connection is still up: a later frame is read, not refused.
    assert_eq!(deliver(&mut a, &frame(1, DATA, 0, b"x")), Ok(vec![]));
    a.late_in_forgotten_gaps()
}

#[test]
fn late_data_after_pipelined_refusals_is_ignored_past_the_gap_bound() {
    // Inside the bound nothing is forgotten; past it the lowest-numbered gaps
    // are, and the late frames for stream 1 are counted.
    assert_eq!(pipelined_refusals_case(127), 0);
    // The late data on stream 1 and the frame the case sends after it.
    assert_eq!(pipelined_refusals_case(128), 2);
    assert!(pipelined_refusals_case(200) >= 1);
}

#[test]
fn a_never_opened_number_inside_the_gap_bound_is_still_a_protocol_error() {
    // 100 outstanding gaps (3, 5, ... are skipped between opened 1, 7, 13, ...)
    // is inside the bound of 128: every skipped number still ends the connection.
    let mut b = ok(Mux::new(Side::Acceptor, &limits()));
    let opened: Vec<u32> = (0..100u32).map(|k| 1 + 6 * k).collect();
    for &id in &opened {
        ok(b.accept(StreamId(id)));
        ok(b.reset(StreamId(id)));
        b.flush(&mut Vec::new());
    }
    for &id in &opened {
        assert_eq!(deliver(&mut b, &frame(id, DATA, 0, b"x")), Ok(vec![]));
    }
    assert_eq!(b.late_in_forgotten_gaps(), 0);
    for skipped in [3, 5, 9, 11, 3 + 6 * 98, 5 + 6 * 98] {
        for wire in all_four_frames(skipped) {
            let mut probe_b = ok(Mux::new(Side::Acceptor, &limits()));
            for &id in &opened {
                ok(probe_b.accept(StreamId(id)));
                ok(probe_b.reset(StreamId(id)));
                probe_b.flush(&mut Vec::new());
            }
            refused(deliver(&mut probe_b, &wire), &ErrorCode::ProtocolError);
        }
    }
}

#[test]
fn a_peer_that_makes_gaps_for_ever_never_makes_this_side_forget_an_opened_stream() {
    let mut b = ok(Mux::new(Side::Acceptor, &limits()));
    // Opens every third odd number, so each open leaves a gap; 5,000 of them.
    let opened: Vec<u32> = (0..5_000u32).map(|k| 1 + 6 * k).collect();
    for &id in &opened {
        ok(b.accept(StreamId(id)));
        ok(b.reset(StreamId(id)));
        b.flush(&mut Vec::new());
    }
    // Every opened stream is still known as opened: late frames are ignored.
    for &id in &opened {
        assert_eq!(deliver(&mut b, &frame(id, DATA, 0, b"x")), Ok(vec![]));
    }
    // The oldest gaps were forgotten, the newest are not.
    assert!(b.late_in_forgotten_gaps() >= 1);
    assert_eq!(
        deliver(&mut b, &frame(3, DATA, 0, b"x")),
        Ok(vec![]),
        "the oldest gap is forgotten and ignored as late"
    );
    refused(
        deliver(&mut b, &frame(3 + 6 * 4_998, DATA, 0, b"x")),
        &ErrorCode::ProtocolError,
    );
}

/// The first gap, stream 3, with 127 gaps remembered and with 128 arisen.
#[test]
fn the_128th_gap_forgets_the_lowest_numbered_one() {
    for (gaps, forgotten) in [(127u32, false), (128, true)] {
        let mut b = ok(Mux::new(Side::Acceptor, &limits()));
        // Opens 1, 5, 9, ...: each leaves one gap (3, 7, 11, ...) behind it.
        for k in 0..=gaps {
            let id = StreamId(1 + 4 * k);
            ok(b.accept(id));
            ok(b.reset(id));
            b.flush(&mut Vec::new());
        }
        assert_eq!(deliver(&mut b, &frame(1, DATA, 0, b"x")), Ok(vec![]));
        let on_3 = deliver(&mut b, &frame(3, DATA, 0, b"x"));
        if forgotten {
            assert_eq!(on_3, Ok(vec![]));
            assert_eq!(b.late_in_forgotten_gaps(), 2);
        } else {
            refused(on_3, &ErrorCode::ProtocolError);
            assert_eq!(b.late_in_forgotten_gaps(), 0);
        }
    }
}

/// Answers that come back in the reverse of the order of the requests: the
/// lowest-numbered gap is forgotten, which here is the newest one made.
#[test]
fn the_lowest_numbered_gap_goes_even_when_it_was_made_last() {
    let mut a = ok(Mux::new(
        Side::Connector,
        &Limits {
            max_streams: 10_000,
            ..limits()
        },
    ));
    let ids: Vec<StreamId> = (0..401).map(|_| ok(a.open())).collect();
    assert_eq!((ids[0], ids[400]), (StreamId(1), StreamId(801)));
    // Drop every other one from 799 down to 3: 200 gaps, and 3 is dropped last.
    for k in (1..400).rev().step_by(2) {
        ok(a.drop_unopened(ids[k]));
    }
    // 3, the gap made last, is forgotten: ignored as late.
    assert_eq!(deliver(&mut a, &frame(3, DATA, 0, b"x")), Ok(vec![]));
    // 799, the gap made first, is remembered: a protocol error.
    refused(
        deliver(&mut a, &frame(799, DATA, 0, b"x")),
        &ErrorCode::ProtocolError,
    );
}
