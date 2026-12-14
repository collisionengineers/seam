//! The fuzz targets of the framing: seeded, structure-aware random tests. They
//! stand in for coverage-guided fuzzing, which needs a nightly toolchain and
//! cargo-fuzz (issue #45).
//!
//! The test run does a fixed number of cases. `cargo xtask fuzz` runs
//! [`fuzz_long`] for as long as it is told, from a seed it prints. A case that
//! fails prints its own seed; `SEAM_FUZZ_CASE=<seed>` runs that case alone:
//!
//! ```text
//! SEAM_FUZZ_CASE=123 cargo test -p seam-proto --test fuzz -- --ignored
//! ```

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
// A random number cut short is a random number.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation
)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use seam_proto::dispatch::{Connection, Delivery, Method, Routes};
use seam_proto::frame::{Boundary, Decoder, Frame, MIN_FRAME_BYTES, StreamId};
use seam_proto::hello::{Limits, Permission};
use seam_proto::message::Request;
use seam_proto::mux::{Event, Mux, Side};
use seam_proto::{Error, ErrorCode};
use support::{Random, limits, ok, raw, refused};

/// What the cases reached: a generator that stops getting deep, or leaves any
/// error path behind one shared counter, is noticed.
#[derive(Debug, Default)]
struct Reached {
    frames: u64,
    malformed: u64,
    bad_limits: u64,
    min_frame_limit: u64,
    control: u64,
    too_large: u64,
    data: u64,
    ends: u64,
    writable: u64,
    resets: u64,
    late_ignored: u64,
    mux_malformed: u64,
    data_never_opened: u64,
    credit_never_opened: u64,
    reset_never_opened: u64,
    skipped_never_opened: u64,
    refused_never_opened: u64,
    data_after_end: u64,
    over_credit: u64,
    credit_overflow: u64,
    refused_streams: u64,
    completed_streams: u64,
    dispatched: u64,
    bad_json: u64,
}

/// Mostly small, now and then anything.
fn number(random: &mut Random) -> u32 {
    let n = match random.below(8) {
        0 => random.next(),
        1 => random.next() % 70_000,
        2 => u64::from(u32::MAX) - random.next() % 3,
        _ => random.next() % 10,
    };
    n as u32
}

/// Bytes shaped like frames, a good part of them not quite right.
fn shaped(random: &mut Random) -> Vec<u8> {
    let mut wire = Vec::new();
    for _ in 0..random.below(12) {
        let kind = if random.one_in(16) {
            random.next() as u8
        } else {
            random.below(3) as u8
        };
        let flags = if random.one_in(16) {
            random.next() as u8
        } else if kind == 0 {
            random.below(3) as u8
        } else {
            0
        };
        let payload: Vec<u8> = match kind {
            1 if !random.one_in(8) => number(random).to_be_bytes().to_vec(),
            2 if !random.one_in(8) => Vec::new(),
            _ => (0..random.below(130)).map(|i| i as u8).collect(),
        };
        let len = if random.one_in(16) {
            number(random)
        } else {
            payload.len() as u32
        };
        wire.extend(raw(len, number(random), kind, flags, &payload));
    }
    damage(random, &mut wire);
    wire
}

fn damage(random: &mut Random, wire: &mut Vec<u8>) {
    while !wire.is_empty() && random.one_in(4) {
        let at = random.below(wire.len());
        match random.below(4) {
            0 => wire[at] ^= 1 << random.below(8),
            1 => drop(wire.remove(at)),
            2 => wire.insert(at, random.next() as u8),
            _ => wire.truncate(at),
        }
    }
}

/// Decodes `wire` in pieces of at most `piece` bytes.
fn decode(
    wire: &[u8],
    max_frame_bytes: u64,
    piece: usize,
    random: &mut Random,
) -> (Vec<Frame>, Option<Error>) {
    let mut decoder = ok(Decoder::new(max_frame_bytes));
    let mut frames = Vec::new();
    let mut rest = wire;
    while !rest.is_empty() {
        let (mut input, after) = rest.split_at(1 + random.below(piece.min(rest.len())));
        rest = after;
        loop {
            match decoder.decode(&mut input) {
                Ok(Some(frame)) => frames.push(frame),
                Ok(None) => break,
                Err(error) => return (frames, Some(error)),
            }
        }
        assert!(input.is_empty(), "no frame and input left");
    }
    (frames, None)
}

/// The decoder alone: no panic, the same whatever the pieces, and only the one
/// encoding of each frame.
fn decoder_case(random: &mut Random, reached: &mut Reached) {
    if random.one_in(8) {
        let bad = random.below(MIN_FRAME_BYTES as usize) as u64;
        refused(Decoder::new(bad), &ErrorCode::InvalidParams);
        reached.bad_limits += 1;
    }
    let max_frame_bytes = if random.one_in(10) {
        reached.min_frame_limit += 1;
        MIN_FRAME_BYTES
    } else {
        limits().max_frame_bytes
    };
    let wire = shaped(random);
    let (frames, error) = decode(&wire, max_frame_bytes, usize::MAX, random);
    assert_eq!(
        decode(&wire, max_frame_bytes, 7, random),
        (frames.clone(), error.clone())
    );
    let mut again = Vec::new();
    for frame in &frames {
        ok(frame.encode(&mut again));
    }
    assert!(wire.starts_with(&again), "decoding lost something");
    reached.frames += frames.len() as u64;
    if let Some(error) = error {
        assert_eq!(error.code(), &ErrorCode::ProtocolError);
        reached.malformed += 1;
    }
}

/// What the case knows about one stream of the side under attack.
#[derive(Default)]
struct Seen {
    /// Credit this side has written out.
    credit: u64,
    /// Data this side has handed over.
    delivered: u64,
    held: u64,
    /// Credit the peer has sent to this side.
    peer_credit: u64,
    /// The peer has sent its end.
    ended: bool,
    /// This side has ended its direction.
    send_ended: bool,
    /// Either side has reset this stream.
    reset: bool,
}

impl Seen {
    fn gone(&self) -> bool {
        self.reset || (self.ended && self.send_ended && self.held == 0)
    }
}

fn well_formed_for(id: u32, kind: usize) -> Vec<u8> {
    match kind % 4 {
        0 => raw(1, id, 0, 0, b"x"),
        1 => raw(0, id, 0, 1, b""),
        2 => raw(4, id, 1, 0, &[0, 0, 0, 1]),
        _ => raw(0, id, 2, 0, b""),
    }
}

fn stream_in_message(message: &str) -> Option<u32> {
    let (_, after) = message.split_once("stream ")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn record_cut_off(
    error: &Error,
    seen: &BTreeMap<u32, Seen>,
    skipped: &BTreeSet<u32>,
    refused_ids: &BTreeSet<u32>,
    peer_high: u32,
    reached: &mut Reached,
) {
    let msg = error.message();
    if msg.ends_with(", which was never opened") {
        let id = stream_in_message(msg).expect("stream id in never-opened error");
        assert!(
            !seen.contains_key(&id),
            "stream {id} was opened, yet reported as never opened: {msg}"
        );
        if msg.starts_with("data on ") {
            reached.data_never_opened += 1;
        } else if msg.starts_with("credit for ") {
            reached.credit_never_opened += 1;
        } else if msg.starts_with("reset on ") {
            reached.reset_never_opened += 1;
        } else {
            panic!("unexpected never-opened message: {msg}");
        }
        if skipped.contains(&id) && id < peer_high {
            reached.skipped_never_opened += 1;
        }
        if refused_ids.contains(&id) {
            reached.refused_never_opened += 1;
        }
    } else if msg.ends_with(" after its end") {
        reached.data_after_end += 1;
    } else if msg.contains(" which had credit for ") {
        reached.over_credit += 1;
    } else if msg.starts_with("more credit for ") {
        reached.credit_overflow += 1;
    } else {
        reached.mux_malformed += 1;
    }
}

/// One [`Mux`] against a peer that is mostly right: its frames name streams that
/// exist and keep to the credit, until now and then they do not.
fn hostile_case(random: &mut Random, reached: &mut Reached) {
    let limits = limits();
    if random.one_in(10) {
        let bad = Limits {
            max_frame_bytes: random.below(MIN_FRAME_BYTES as usize) as u64,
            ..limits
        };
        refused(bad.accept(), &ErrorCode::InvalidParams);
        refused(Mux::new(Side::Acceptor, &bad), &ErrorCode::InvalidParams);
        reached.bad_limits += 1;
    }
    let mut mux = ok(Mux::new(Side::Acceptor, &limits));
    if random.one_in(10) {
        let bad = Limits {
            max_frame_bytes: random.below(MIN_FRAME_BYTES as usize) as u64,
            ..limits
        };
        refused(mux.set_limits(&bad), &ErrorCode::InvalidParams);
        reached.bad_limits += 1;
    }
    let mut seen: BTreeMap<u32, Seen> = BTreeMap::new();
    let mut skipped: BTreeSet<u32> = BTreeSet::new();
    let mut refused_ids: BTreeSet<u32> = BTreeSet::new();
    let mut peer_next = 1u32;
    let mut peer_high = 0u32;
    let mut written = ok(Decoder::new(limits.max_frame_bytes));
    for _ in 0..random.below(400) {
        let known: Vec<u32> = seen.keys().copied().collect();
        let id = match known.len() {
            n if n > 0 && !random.one_in(10) => known[n - 1 - random.below(n.min(5))],
            _ => number(random),
        };
        let stream = StreamId(id);
        let mut out = Vec::new();
        // What this side does. Any answer but a panic will do.
        match random.below(10) {
            0 => {
                let candidate = if random.one_in(8) {
                    number(random)
                } else if random.one_in(5) {
                    // Deliberately skip `peer_next` and accept `peer_next + 2`.
                    let skip = peer_next;
                    let target = peer_next.saturating_add(2);
                    peer_next = target.saturating_add(2);
                    if mux.accept(StreamId(target)).is_ok() {
                        skipped.insert(skip);
                        peer_high = peer_high.max(target);
                        seen.insert(target, Seen::default());
                    } else {
                        reached.refused_streams += 1;
                    }
                    continue;
                } else {
                    let c = peer_next;
                    peer_next = peer_next.saturating_add(2);
                    c
                };
                match mux.accept(StreamId(candidate)) {
                    Ok(()) => {
                        if peer_next < candidate {
                            skipped.insert(peer_next);
                        }
                        if candidate >= peer_next {
                            peer_next = candidate.saturating_add(2);
                        }
                        peer_high = peer_high.max(candidate);
                        seen.insert(candidate, Seen::default());
                    }
                    Err(error) => {
                        if error.code() == &ErrorCode::LimitExceeded {
                            refused_ids.insert(candidate);
                            if candidate >= peer_next {
                                peer_next = candidate.saturating_add(2);
                            }
                        }
                        reached.refused_streams += 1;
                    }
                }
            }
            1 => {
                if let Ok(opened_id) = mux.open() {
                    if random.one_in(8) {
                        ok(mux.drop_unopened(opened_id));
                    } else {
                        seen.insert(opened_id.0, Seen::default());
                    }
                } else {
                    reached.refused_streams += 1;
                }
            }
            2 => drop(mux.grant(stream, number(random) % 500)),
            3 => {
                if let Some(entry) = seen.get_mut(&id) {
                    let n = random.below(entry.held as usize + 2) as u64;
                    if mux.consume(stream, n as usize).is_ok() {
                        entry.held = entry.held.saturating_sub(n);
                    }
                }
            }
            4 if random.one_in(4) => {
                if mux.reset(stream).is_ok()
                    && let Some(entry) = seen.get_mut(&id)
                {
                    entry.reset = true;
                }
            }
            5 => {
                let data = vec![1; random.below(300)];
                let boundary = [Boundary::Complete, Boundary::More, Boundary::End][random.below(3)];
                let credit = mux.credit(stream);
                if let Ok(taken) = mux.send(stream, &data, boundary, &mut out) {
                    assert!(taken <= data.len() && taken as u64 <= u64::from(credit));
                    assert!(taken <= 100 && out.len() <= 110);
                    if boundary == Boundary::End
                        && taken == data.len()
                        && let Some(entry) = seen.get_mut(&id)
                    {
                        entry.send_ended = true;
                    }
                }
            }
            6 => {
                let message = vec![2; random.below(1200)];
                let sent = mux.send_control(&message, &mut out);
                assert_eq!(sent.is_ok(), (1..=1000).contains(&message.len()));
            }
            _ => {
                mux.flush(&mut out);
                let mut input = out.as_slice();
                while let Some(frame) = ok(written.decode(&mut input)) {
                    if let Frame::Credit { stream, bytes } = frame {
                        let entry = seen.entry(stream.0).or_default();
                        entry.credit += u64::from(bytes.get());
                    }
                }
            }
        }
        assert!(mux.streams() as u64 <= limits.max_streams);

        // What the peer sends: mostly what it may, on streams that were opened.
        let wrong = random.one_in(90);
        let mut wire = Vec::new();
        let mut late_probe = false;
        if wrong {
            match random.below(9) {
                0 => {
                    // Over credit on an open, un-ended, un-reset stream.
                    if let Some((&sid, entry)) = seen
                        .iter()
                        .find(|(_, s)| !s.ended && !s.reset && s.credit - s.delivered < 100)
                    {
                        let allowed = (entry.credit - entry.delivered) as usize;
                        let len = allowed + 1;
                        wire = raw(len as u32, sid, 0, 0, &vec![3; len]);
                    }
                }
                1 => {
                    // Data after the peer's end while the stream is still held by `mux`.
                    if let Some((&sid, _)) = seen
                        .iter()
                        .find(|(_, s)| s.ended && !s.reset && (!s.send_ended || s.held > 0))
                    {
                        wire = raw(1, sid, 0, 0, b"z");
                    }
                }
                2 => {
                    // Credit overflow past `u32::MAX`.
                    if let Some((&sid, _)) = seen.iter().find(|(_, s)| !s.gone()) {
                        let max = NonZeroU32::new(u32::MAX).unwrap();
                        let one = NonZeroU32::new(1).unwrap();
                        let f1: Frame<&[u8]> = Frame::Credit {
                            stream: StreamId(sid),
                            bytes: max,
                        };
                        let f2: Frame<&[u8]> = Frame::Credit {
                            stream: StreamId(sid),
                            bytes: one,
                        };
                        ok(f1.encode(&mut wire));
                        ok(f2.encode(&mut wire));
                    }
                }
                3 => {
                    // Skipped stream number below `peer_high`.
                    let candidates: Vec<u32> =
                        skipped.iter().copied().filter(|&s| s < peer_high).collect();
                    if !candidates.is_empty() {
                        let s = candidates[random.below(candidates.len())];
                        wire = well_formed_for(s, random.below(4));
                    }
                }
                4 => {
                    // Stream number refused at `max_streams`.
                    let candidates: Vec<u32> = refused_ids.iter().copied().collect();
                    if !candidates.is_empty() {
                        let r = candidates[random.below(candidates.len())];
                        wire = well_formed_for(r, random.below(4));
                    }
                }
                5 => {
                    // Data or End on an unopened stream above `peer_next`.
                    let unopened = peer_next.saturating_add(20);
                    if !seen.contains_key(&unopened) {
                        wire = well_formed_for(unopened, random.below(2));
                    }
                }
                6 => {
                    // Credit on an unopened stream.
                    let unopened = peer_next.saturating_add(22);
                    if !seen.contains_key(&unopened) {
                        wire = well_formed_for(unopened, 2);
                    }
                }
                7 => {
                    // Reset on an unopened stream.
                    let unopened = peer_next.saturating_add(24);
                    if !seen.contains_key(&unopened) {
                        wire = well_formed_for(unopened, 3);
                    }
                }
                _ => wire = shaped(random),
            }
        } else {
            let state = seen.get(&id);
            let allowed = state.map_or(0, |s| s.credit - s.delivered);
            match random.below(10) {
                0..4 => {
                    if state.is_some_and(Seen::gone) && random.one_in(4) {
                        wire = well_formed_for(id, random.below(4));
                        late_probe = true;
                    } else if state.is_some_and(|s| !s.ended) {
                        let most = usize::try_from(allowed).unwrap().min(100);
                        let len = random.below(most + 1).min(100);
                        let end = random.one_in(12);
                        let flags = if end { 1 } else { 2 * random.below(2) as u8 };
                        if len > 0 || end {
                            wire = raw(len as u32, id, 0, flags, &vec![3; len]);
                        }
                    }
                }
                4 => {
                    let bytes = NonZeroU32::new(1 + number(random) % 500);
                    if let Some(bytes) = bytes.filter(|&bytes| {
                        state.is_some_and(|s| {
                            s.peer_credit + u64::from(bytes.get()) <= u64::from(u32::MAX)
                        })
                    }) {
                        let frame: Frame<&[u8]> = Frame::Credit { stream, bytes };
                        if frame.encode(&mut wire).is_ok()
                            && let Some(entry) = seen.get_mut(&id)
                        {
                            if entry.gone() {
                                late_probe = true;
                            } else {
                                entry.peer_credit += u64::from(bytes.get());
                            }
                        }
                    }
                }
                5 if random.one_in(5) && state.is_some() => {
                    wire = raw(0, id, 2, 0, b"");
                    if state.is_some_and(Seen::gone) {
                        late_probe = true;
                    }
                }
                6 | 7 => {
                    let long = random.one_in(8);
                    for _ in 0..if long { 11 } else { random.below(3) } {
                        wire.extend(raw(100, 0, 0, 2, &[4; 100]));
                    }
                    wire.extend(raw(1, 0, 0, 0, b"4"));
                }
                _ => {}
            }
        }
        if random.one_in(300) {
            damage(random, &mut wire);
            late_probe = false;
        }
        let mut rest = wire.as_slice();
        let mut produced_event = false;
        while !rest.is_empty() {
            let (mut input, after) = rest.split_at(1 + random.below(rest.len()));
            rest = after;
            loop {
                match mux.receive(&mut input) {
                    Ok(Some(event)) => {
                        produced_event = true;
                        on_hostile(event, &mut seen, reached);
                    }
                    Ok(None) => break,
                    Err(error) => {
                        assert_eq!(error.code(), &ErrorCode::ProtocolError);
                        record_cut_off(&error, &seen, &skipped, &refused_ids, peer_high, reached);
                        let mut more = &[0u8; 20][..];
                        assert_eq!(mux.receive(&mut more), Err(error));
                        return;
                    }
                }
                assert!(mux.streams() as u64 <= limits.max_streams);
            }
            assert!(input.is_empty());
        }
        if late_probe && !produced_event {
            reached.late_ignored += 1;
        }
    }
}

fn on_hostile(event: Event, seen: &mut BTreeMap<u32, Seen>, reached: &mut Reached) {
    match event {
        Event::Control(message) => {
            assert!(!message.is_empty() && message.len() <= 1000);
            reached.control += 1;
        }
        Event::ControlTooLarge(error) => {
            assert_eq!(error.code(), &ErrorCode::LimitExceeded);
            reached.too_large += 1;
        }
        Event::Data {
            stream,
            payload,
            boundary,
        } => {
            let seen = seen.get_mut(&stream.0).expect("data of no stream");
            seen.delivered += payload.len() as u64;
            seen.held += payload.len() as u64;
            seen.ended |= boundary == Boundary::End;
            assert!(
                seen.delivered <= seen.credit,
                "{stream} gave more than was granted"
            );
            reached.data += 1;
            reached.ends += u64::from(boundary == Boundary::End);
        }
        Event::Writable { stream } => {
            assert!(seen.contains_key(&stream.0));
            reached.writable += 1;
        }
        Event::Reset { stream } => {
            let entry = seen.get_mut(&stream.0).expect("reset of no stream");
            entry.reset = true;
            reached.resets += 1;
        }
    }
}

/// One direction of one stream, as its sender and its receiver know it.
struct Way {
    /// The bytes the sender means to send before it ends.
    length: usize,
    sent: usize,
    ended: bool,
    received: usize,
    end_received: bool,
    held: usize,
}

fn byte(stream: StreamId, from: usize, offset: usize) -> u8 {
    (stream.0 as usize * 31 + from * 101 + offset * 7 + offset / 251) as u8
}

struct Node {
    mux: Mux,
    /// The streams it has not reset, and whether it may grant on them.
    streams: BTreeMap<StreamId, bool>,
    /// What it has written and the peer has not read.
    wire: Vec<u8>,
}

/// A request, a yes or a no, and the stream's number.
fn message(kind: u8, id: StreamId) -> Vec<u8> {
    let mut message = vec![kind];
    message.extend(id.0.to_be_bytes());
    message
}

const ASK: u8 = 0;
const YES: u8 = 1;
const NO: u8 = 2;

/// Two conforming sides, taking turns at random.
struct Pair {
    nodes: [Node; 2],
    /// Indexed by the stream and the side that sends.
    ways: BTreeMap<(StreamId, usize), Way>,
    /// Reset or refused by one side: they need not finish. The other side may
    /// never hear of it, if it had finished the stream already.
    abandoned: BTreeSet<StreamId>,
}

impl Pair {
    /// `from` reads some of what the other side has written.
    fn read(&mut self, from: usize, most: usize, random: &mut Random, reached: &mut Reached) {
        let other = &mut self.nodes[1 - from].wire;
        let n = most.min(other.len());
        let wire: Vec<u8> = other.drain(..n).collect();
        let mut input = wire.as_slice();
        loop {
            let node = &mut self.nodes[from];
            let event = match node.mux.receive(&mut input) {
                Ok(Some(event)) => event,
                Ok(None) => break,
                Err(error) => panic!("two conforming sides: {error}"),
            };
            match event {
                Event::Control(bytes) => {
                    let id = StreamId(u32::from_be_bytes(bytes[1..].try_into().unwrap()));
                    match bytes[0] {
                        ASK => {
                            let answer = match node.mux.accept(id) {
                                Ok(()) => {
                                    node.streams.insert(id, true);
                                    YES
                                }
                                Err(error) => {
                                    assert_eq!(error.code(), &ErrorCode::LimitExceeded);
                                    reached.refused_streams += 1;
                                    NO
                                }
                            };
                            ok(node.mux.send_control(&message(answer, id), &mut node.wire));
                        }
                        YES => {
                            if let Some(ready) = node.streams.get_mut(&id) {
                                *ready = true;
                            }
                        }
                        _ => {
                            ok(node.mux.drop_unopened(id));
                            node.streams.remove(&id);
                            self.abandoned.insert(id);
                        }
                    }
                }
                Event::Data {
                    stream,
                    payload,
                    boundary,
                } => {
                    assert!(node.streams.contains_key(&stream));
                    let way = self.ways.get_mut(&(stream, 1 - from)).unwrap();
                    assert!(!way.end_received);
                    for got in payload {
                        assert_eq!(got, byte(stream, 1 - from, way.received));
                        way.received += 1;
                        way.held += 1;
                    }
                    if boundary == Boundary::End {
                        way.end_received = true;
                        assert_eq!((way.received, way.ended), (way.length, true));
                    }
                    if random.one_in(2) {
                        let n = random.below(way.held + 1);
                        self.consume(from, stream, n);
                    }
                }
                Event::Writable { stream } => assert!(node.mux.credit(stream) > 0),
                Event::Reset { stream } => {
                    node.streams.remove(&stream);
                    reached.resets += 1;
                }
                Event::ControlTooLarge(error) => panic!("{error}"),
            }
        }
    }

    fn consume(&mut self, side: usize, id: StreamId, bytes: usize) {
        if let Some(way) = self.ways.get_mut(&(id, 1 - side)) {
            way.held -= bytes;
            ok(self.nodes[side].mux.consume(id, bytes));
        }
    }

    fn ask(&mut self, side: usize, random: &mut Random) {
        let node = &mut self.nodes[side];
        let Ok(id) = node.mux.open() else {
            return;
        };
        node.streams.insert(id, false);
        ok(node.mux.send_control(&message(ASK, id), &mut node.wire));
        for from in 0..2 {
            let way = Way {
                length: random.below(600),
                sent: 0,
                ended: false,
                received: 0,
                end_received: false,
                held: 0,
            };
            self.ways.insert((id, from), way);
        }
    }

    fn grant(&mut self, side: usize, id: StreamId, bytes: u32) {
        if self.nodes[side].streams.get(&id) != Some(&true) {
            return;
        }
        // The stream may be finished, or the peer's reset may have arrived.
        if let Err(error) = self.nodes[side].mux.grant(id, bytes) {
            assert_eq!(error.code(), &ErrorCode::NotFound);
        }
    }

    /// One call of `send`, with some of what is left of the way.
    fn send(&mut self, side: usize, id: StreamId, most: usize) {
        // The side that was asked may send at once; the one that asked, only
        // after the answer.
        let node = &mut self.nodes[side];
        let way = self.ways.get_mut(&(id, side)).unwrap();
        if way.ended || node.streams.get(&id) != Some(&true) {
            return;
        }
        let len = most.min(way.length - way.sent);
        let data: Vec<u8> = (way.sent..way.sent + len)
            .map(|i| byte(id, side, i))
            .collect();
        let last = way.sent + len == way.length;
        let boundary = if last { Boundary::End } else { Boundary::More };
        match node.mux.send(id, &data, boundary, &mut node.wire) {
            Ok(taken) => {
                way.sent += taken;
                way.ended = last && taken == len;
            }
            // The peer's reset has arrived.
            Err(error) => assert_eq!(error.code(), &ErrorCode::NotFound),
        }
    }
}

/// Two sides that keep the rules never see an error, every byte arrives in
/// order, and whatever the order of events so far, all of it can be finished.
fn pair_case(random: &mut Random, reached: &mut Reached) {
    let pair_limits = if random.one_in(12) {
        reached.min_frame_limit += 1;
        Limits {
            max_frame_bytes: MIN_FRAME_BYTES,
            ..limits()
        }
    } else {
        limits()
    };
    let node = |side| Node {
        mux: ok(Mux::new(side, &pair_limits)),
        streams: BTreeMap::new(),
        wire: Vec::new(),
    };
    let mut pair = Pair {
        nodes: [node(Side::Connector), node(Side::Acceptor)],
        ways: BTreeMap::new(),
        abandoned: BTreeSet::new(),
    };
    for _ in 0..random.below(400) {
        let side = random.below(2);
        let ids: Vec<StreamId> = pair.nodes[side].streams.keys().copied().collect();
        let id = (!ids.is_empty()).then(|| ids[random.below(ids.len())]);
        match (random.below(10), id) {
            (0, _) => pair.ask(side, random),
            (1, Some(id)) => pair.grant(side, id, random.below(120) as u32),
            (2 | 3, Some(id)) => pair.send(side, id, random.below(250)),
            (4, Some(id)) => {
                if let Some(way) = pair.ways.get(&(id, 1 - side)) {
                    let n = random.below(way.held + 1);
                    pair.consume(side, id, n);
                }
            }
            (5, Some(id))
                if random.one_in(8) && pair.nodes[side].streams.get(&id) == Some(&true) =>
            {
                ok(pair.nodes[side].mux.reset(id));
                pair.nodes[side].streams.remove(&id);
                pair.abandoned.insert(id);
            }
            (6, _) => {
                let node = &mut pair.nodes[side];
                node.mux.flush(&mut node.wire);
            }
            _ => pair.read(side, 1 + random.below(300), random, reached),
        }
    }
    finish(&mut pair, random, reached);
}

/// Sends, reads and consumes all that is left. A byte of credit lost on the way
/// would leave a stream unfinished.
fn finish(pair: &mut Pair, random: &mut Random, reached: &mut Reached) {
    // One grant each, so that a stream nobody has granted on yet can go on.
    let mut granted = BTreeSet::new();
    for round in 0.. {
        assert!(round < 2000, "no end: a stream is stuck");
        let mut busy = false;
        for side in 0..2 {
            pair.read(side, usize::MAX, random, reached);
            let ids: Vec<StreamId> = pair.nodes[side].streams.keys().copied().collect();
            for id in ids {
                if pair.nodes[side].streams[&id] && granted.insert((side, id)) {
                    pair.grant(side, id, 1 + random.below(40) as u32);
                }
                pair.send(side, id, 250);
                if let Some(way) = pair.ways.get(&(id, 1 - side)) {
                    let held = way.held;
                    pair.consume(side, id, held);
                }
            }
            let node = &mut pair.nodes[side];
            node.mux.flush(&mut node.wire);
            busy |= !node.wire.is_empty();
        }
        let done = pair
            .ways
            .iter()
            .all(|((id, _), way)| pair.abandoned.contains(id) || way.end_received);
        if done && !busy {
            break;
        }
    }
    for node in &pair.nodes {
        assert_eq!(node.mux.streams(), 0, "a stream was left behind");
    }
    reached.completed_streams += pair.ways.values().filter(|way| way.end_received).count() as u64;
}

struct Echo;

impl Method for Echo {
    const NAME: &'static str = "test/read";
    const PERMISSION: Permission = Permission::Observe;
    type Params = u64;
    type Result = u64;
}

fn dispatch_case(random: &mut Random, reached: &mut Reached) {
    let mut routes = Routes::<u64>::default();
    ok(routes.request::<Echo>());
    let mut peer = ok(Connection::new(Side::Acceptor, limits(), &[], &[], || {
        Duration::ZERO
    }));
    let source = Request {
        id: random.next(),
        method: Echo::NAME.into(),
        params: random.next(),
        requires: vec![],
    };
    let mut bytes = serde_json::to_vec(&source).unwrap();
    if random.one_in(2) {
        let n = random.below(bytes.len());
        bytes[n] = random.next() as u8;
    }
    damage(random, &mut bytes);
    match peer.dispatch(&bytes, &routes, |_, _, _| true) {
        Ok(Some(Delivery::Request { call, params, .. })) => {
            let sent: Request<u64> = serde_json::from_slice(&bytes).unwrap();
            assert_eq!((call.id(), params), (sent.id, sent.params));
            ok(peer.reply(&call, &params));
            reached.dispatched += 1;
        }
        Err(_) => reached.bad_json += 1,
        Ok(None) => {}
        Ok(Some(_)) => panic!("unexpected delivery"),
    }
    while ok(peer.write(<[u8]>::len)) != 0 {}
}

fn case(seed: u64, reached: &mut Reached) {
    let mut random = Random(seed);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        decoder_case(&mut random, reached);
        hostile_case(&mut random, reached);
        hostile_case(&mut random, reached);
        pair_case(&mut random, reached);
        dispatch_case(&mut random, reached);
    }));
    if let Err(panic) = outcome {
        eprintln!("failed: SEAM_FUZZ_CASE={seed}");
        std::panic::resume_unwind(panic);
    }
}

/// Every path of the targets must have been taken.
fn all_reached(reached: &Reached, cases: u64) {
    println!("{cases} cases: {reached:?}");
    for (name, count, floor) in [
        ("frames", reached.frames, cases / 20),
        ("dispatched", reached.dispatched, cases / 20),
        ("bad_json", reached.bad_json, cases / 20),
        ("malformed", reached.malformed, cases / 20),
        ("bad_limits", reached.bad_limits, cases / 20),
        ("min_frame_limit", reached.min_frame_limit, cases / 20),
        ("control", reached.control, cases / 20),
        ("too_large", reached.too_large, cases / 20),
        ("data", reached.data, cases / 20),
        ("ends", reached.ends, cases / 20),
        ("writable", reached.writable, cases / 20),
        ("resets", reached.resets, cases / 20),
        ("late_ignored", reached.late_ignored, cases / 20),
        ("mux_malformed", reached.mux_malformed, cases / 60),
        ("data_never_opened", reached.data_never_opened, cases / 60),
        (
            "credit_never_opened",
            reached.credit_never_opened,
            cases / 60,
        ),
        ("reset_never_opened", reached.reset_never_opened, cases / 60),
        (
            "skipped_never_opened",
            reached.skipped_never_opened,
            cases / 60,
        ),
        (
            "refused_never_opened",
            reached.refused_never_opened,
            cases / 60,
        ),
        ("data_after_end", reached.data_after_end, cases / 60),
        ("over_credit", reached.over_credit, cases / 60),
        ("credit_overflow", reached.credit_overflow, cases / 60),
        ("refused_streams", reached.refused_streams, cases / 20),
        ("completed_streams", reached.completed_streams, cases / 20),
    ] {
        assert!(
            count > floor,
            "{name} was reached {count} times (wanted > {floor})"
        );
    }
}

#[test]
fn fuzz_smoke() {
    let mut reached = Reached::default();
    for seed in 0..1500 {
        case(seed, &mut reached);
    }
    all_reached(&reached, 1500);
}

fn setting(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?;
    Some(value.parse().unwrap_or_else(|_| panic!("{name}={value}")))
}

#[test]
#[ignore = "runs for minutes: cargo xtask fuzz"]
fn fuzz_long() {
    let mut reached = Reached::default();
    if let Some(seed) = setting("SEAM_FUZZ_CASE") {
        case(seed, &mut reached);
        return;
    }
    let seconds = setting("SEAM_FUZZ_SECONDS").unwrap_or(600);
    let first = setting("SEAM_FUZZ_SEED").unwrap_or_else(|| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        now.as_nanos() as u64
    });
    println!("fuzzing for {seconds} s from seed {first}");
    let started = Instant::now();
    let mut cases = 0u64;
    while started.elapsed() < Duration::from_secs(seconds) {
        case(first.wrapping_add(cases), &mut reached);
        cases += 1;
    }
    println!("clean for {:?}", started.elapsed());
    all_reached(&reached, cases);
}
