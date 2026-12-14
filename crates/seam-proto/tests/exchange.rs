//! "Two tasks exchange 1 GB over 16 streams through a 64 KB pipe without
//! deadlock or unbounded memory" (`plans/areas/10-protocol.md`, package P2).
//!
//! 1 GiB goes each way. The streams are read at four different paces, one of
//! them only when its sender is left with no credit. This is the only test of
//! its binary, so that the peak memory of the process is this test's.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use seam_proto::frame::{Boundary, StreamId};
use seam_proto::hello::Limits;
use seam_proto::mux::{Event, Mux, Side};
use support::ok;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};

const STREAMS: usize = 16;
const PIPE: usize = 64 * 1024;
const WINDOW: u32 = 64 * 1024;
const TOTAL: usize = 1 << 30;
const PER_STREAM: usize = TOTAL / STREAMS;
/// A side builds no more than this before it writes.
const OUT: usize = 64 * 1024;
const CHUNK: usize = 50_000;
const PERIOD: usize = 1_000_003;

/// What every stream carries: a block that repeats, entered at a place of the
/// stream's own, so that bytes of a wrong stream or offset do not compare.
struct Pattern(Vec<u8>);

impl Pattern {
    fn new() -> Self {
        let byte = |i: usize| u8::try_from((i % PERIOD * 31 + i % PERIOD / 251) % 256).unwrap();
        Self(
            (0..PERIOD + 2 * PIPE.max(CHUNK) + 256 * 1024)
                .map(byte)
                .collect(),
        )
    }

    fn at(&self, stream: StreamId, from: Side, offset: usize, len: usize) -> &[u8] {
        let shift = stream.0 as usize * 7919 + usize::from(from == Side::Acceptor) * 104_729;
        let start = (offset + shift) % PERIOD;
        &self.0[start..start + len]
    }
}

#[derive(Default)]
struct Progress {
    sent: usize,
    send_ended: bool,
    received: usize,
    recv_ended: bool,
    held: usize,
}

#[derive(Debug, Default)]
struct Report {
    received: usize,
    most_held: usize,
    most_out: usize,
    most_streams: usize,
    /// Times a stream's sender was left with a full window unread.
    stalls: usize,
}

struct Peer {
    side: Side,
    mux: Mux,
    streams: BTreeMap<StreamId, Progress>,
    control: Vec<u8>,
    pattern: Pattern,
    report: Report,
    turn: usize,
}

impl Peer {
    fn new(side: Side) -> Self {
        let limits = Limits {
            max_frame_bytes: 256 * 1024,
            max_json_depth: 64,
            max_message_bytes: 1 << 20,
            max_streams: STREAMS as u64,
            max_subscriptions: 1,
            max_requests: 64,
            key_retention_seconds: 1,
        };
        Self {
            side,
            mux: ok(Mux::new(side, &limits)),
            streams: BTreeMap::new(),
            control: Vec::new(),
            pattern: Pattern::new(),
            report: Report::default(),
            turn: 0,
        }
    }

    /// The connector asks for every stream.
    fn ask(&mut self) {
        for _ in 0..STREAMS {
            let id = ok(self.mux.open());
            self.streams.insert(id, Progress::default());
            ok(self
                .mux
                .send_control(&id.0.to_be_bytes(), &mut self.control));
        }
    }

    /// The request or the answer: both are the stream's number.
    fn on_control(&mut self, message: &[u8]) {
        let id = StreamId(u32::from_be_bytes(message.try_into().unwrap()));
        if self.side == Side::Acceptor {
            ok(self.mux.accept(id));
            self.streams.insert(id, Progress::default());
            ok(self.mux.send_control(message, &mut self.control));
        }
        ok(self.mux.grant(id, WINDOW));
    }

    /// The next bytes to write: credit first, then control, then one frame a
    /// stream in turn.
    fn fill(&mut self, out: &mut Vec<u8>) {
        self.mux.flush(out);
        out.append(&mut self.control);
        let ids: Vec<StreamId> = self.streams.keys().copied().collect();
        let mut idle = 0;
        while !ids.is_empty() && idle < ids.len() && out.len() < OUT {
            self.turn = (self.turn + 1) % ids.len();
            let id = ids[self.turn];
            let progress = self.streams.get_mut(&id).unwrap();
            let len = CHUNK.min(PER_STREAM - progress.sent);
            if progress.send_ended || (len > 0 && self.mux.credit(id) == 0) {
                idle += 1;
                continue;
            }
            idle = 0;
            let bytes = self.pattern.at(id, self.side, progress.sent, len);
            let last = progress.sent + len == PER_STREAM;
            let boundary = if last { Boundary::End } else { Boundary::More };
            let taken = ok(self.mux.send(id, bytes, boundary, out));
            progress.sent += taken;
            progress.send_ended = last && taken == len;
        }
    }

    fn receive(&mut self, mut input: &[u8]) {
        let from = match self.side {
            Side::Connector => Side::Acceptor,
            Side::Acceptor => Side::Connector,
        };
        while let Some(event) = ok(self.mux.receive(&mut input)) {
            match event {
                Event::Control(message) => self.on_control(&message),
                Event::Data {
                    stream,
                    payload,
                    boundary,
                } => {
                    let progress = self.streams.get_mut(&stream).unwrap();
                    assert!(!progress.recv_ended);
                    let expected = self
                        .pattern
                        .at(stream, from, progress.received, payload.len());
                    assert!(payload == expected, "{stream} at {}", progress.received);
                    progress.received += payload.len();
                    progress.held += payload.len();
                    progress.recv_ended = boundary == Boundary::End;
                    self.report.received += payload.len();
                    self.consume(stream);
                }
                Event::Writable { .. } => {}
                other => panic!("{other:?}"),
            }
            let held: usize = self.streams.values().map(|progress| progress.held).sum();
            self.report.most_held = self.report.most_held.max(held);
            self.report.most_streams = self.report.most_streams.max(self.mux.streams());
        }
    }

    fn consume(&mut self, id: StreamId) {
        let progress = self.streams.get_mut(&id).unwrap();
        let window = WINDOW as usize;
        let now = if progress.recv_ended {
            progress.held
        } else {
            match id.0 / 2 % 4 {
                // At once.
                0 => progress.held,
                // In small pieces.
                1 => progress.held / 997 * 997,
                // Half a window at a time.
                2 if progress.held >= window / 2 => progress.held,
                // Only once the sender can send nothing more.
                3 if progress.held == window => {
                    self.report.stalls += 1;
                    progress.held
                }
                _ => 0,
            }
        };
        progress.held -= now;
        ok(self.mux.consume(id, now));
    }

    fn done(&self) -> bool {
        self.streams.len() == STREAMS
            && self
                .streams
                .values()
                .all(|p| p.send_ended && p.recv_ended && p.held == 0)
    }

    /// Reads and writes at once until this side is done and the other has
    /// closed.
    async fn run(mut self, pipe: DuplexStream) -> Report {
        let (mut reader, mut writer) = tokio::io::split(pipe);
        if self.side == Side::Connector {
            self.ask();
        }
        let mut input = vec![0; PIPE];
        let mut out = Vec::new();
        let mut written = 0;
        let (mut closed, mut eof) = (false, false);
        loop {
            if written == out.len() && !closed {
                out.clear();
                written = 0;
                self.fill(&mut out);
                self.report.most_out = self.report.most_out.max(out.len());
                if out.is_empty() && self.done() {
                    writer.shutdown().await.unwrap();
                    closed = true;
                }
            }
            if closed && eof {
                break;
            }
            tokio::select! {
                n = writer.write(&out[written..]), if written < out.len() => written += n.unwrap(),
                n = reader.read(&mut input), if !eof => match n.unwrap() {
                    0 => eof = true,
                    n => self.receive(&input[..n]),
                },
                else => panic!("{:?}: nothing to read or write, and not done", self.side),
            }
        }
        assert!(self.done());
        assert_eq!(self.mux.streams(), 0);
        self.report
    }
}

/// The most memory this process has held, in bytes.
#[cfg(target_os = "linux")]
fn peak_memory() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap();
    let kib: usize = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    kib * 1024
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gigabyte_each_way_over_16_streams_through_a_64_kib_pipe() {
    let (left, right) = tokio::io::duplex(PIPE);
    let started = Instant::now();
    let connector = tokio::spawn(Peer::new(Side::Connector).run(left));
    let acceptor = tokio::spawn(Peer::new(Side::Acceptor).run(right));
    let both = async { (connector.await.unwrap(), acceptor.await.unwrap()) };
    // A deadlock would otherwise hang the test run.
    let (connector, acceptor) = tokio::time::timeout(Duration::from_secs(300), both)
        .await
        .expect("no end: a deadlock");
    println!("{:?}", started.elapsed());
    for report in [connector, acceptor] {
        println!("{report:?}");
        assert_eq!(report.received, TOTAL);
        assert_eq!(report.most_streams, STREAMS);
        assert!(report.most_held <= STREAMS * WINDOW as usize);
        // One chunk past the mark, with frame headers and credit frames.
        assert!(report.most_out <= OUT + CHUNK + 1024);
        assert!(report.stalls > 100, "the slow readers did not stall");
    }
    #[cfg(target_os = "linux")]
    {
        let peak = peak_memory();
        println!("peak memory of the process: {} KiB", peak / 1024);
        // 2 GiB went through; held at once is a small part of it.
        assert!(peak < 64 << 20, "{peak}");
    }
}
