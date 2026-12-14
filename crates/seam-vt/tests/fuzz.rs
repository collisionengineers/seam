//! The fuzz target of the parser (`fuzz/vt_parser` in the plan): seeded,
//! structure-aware random tests. They stand in for coverage-guided fuzzing,
//! which needs a nightly toolchain and cargo-fuzz (issue #45).
//!
//! The test run does a fixed number of cases. `cargo xtask fuzz` runs
//! [`fuzz_long`] for as long as it is told, from a seed it prints. A case that
//! fails prints its own seed; `SEAM_FUZZ_CASE=<seed>` runs that case alone:
//!
//! ```text
//! SEAM_FUZZ_CASE=123 cargo test -p seam-vt --test fuzz -- --ignored
//! ```
//!
//! What every case checks: no panic; no action beyond a cap; every print one
//! grapheme cluster; and the same actions whatever the pieces the bytes come
//! in, with the parser saved and restored between them.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
// A random number cut short is a random number.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

mod support;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use support::recordings::{self, CASES};
use support::{Collector, Random, merged};
use unicode_segmentation::UnicodeSegmentation;

use seam_vt::parser::{Action, End, Limit, MAX_STRING_BYTES, Parser, Sink};

const ESC: u8 = 0x1B;

/// What the cases reached: a generator that stops getting deep is noticed.
#[derive(Debug, Default)]
struct Reached {
    prints: u64,
    multibyte: u64,
    executes: u64,
    escs: u64,
    csis: u64,
    oscs: u64,
    bel: u64,
    dcss: u64,
    apcs: u64,
    renames: u64,
    cancels: u64,
    dropped_params: u64,
    dropped_param_bytes: u64,
    dropped_intermediates: u64,
    dropped_string: u64,
    floods: u64,
    pieces: u64,
}

impl Reached {
    fn add(&mut self, other: &Self) {
        macro_rules! sum {
            ($($field: ident),* $(,)?) => {
                $(self.$field += other.$field;)*
            };
        }
        sum!(
            prints,
            multibyte,
            executes,
            escs,
            csis,
            oscs,
            bel,
            dcss,
            apcs,
            renames,
            cancels,
            dropped_params,
            dropped_param_bytes,
            dropped_intermediates,
            dropped_string,
            floods,
            pieces,
        );
    }

    /// The counts by name.
    fn named(&self) -> Vec<(&'static str, u64)> {
        macro_rules! rows {
            ($($field: ident),* $(,)?) => {
                vec![$((stringify!($field), self.$field)),*]
            };
        }
        rows!(
            prints,
            multibyte,
            executes,
            escs,
            csis,
            oscs,
            bel,
            dcss,
            apcs,
            renames,
            cancels,
            dropped_params,
            dropped_param_bytes,
            dropped_intermediates,
            dropped_string,
            floods,
            pieces,
        )
    }
}

/// Receives the actions, checks them against the caps and counts them.
#[derive(Default)]
struct Check {
    collector: Collector,
    reached: Reached,
}

impl Sink for Check {
    fn action(&mut self, action: Action<'_>) {
        match &action {
            Action::Print(text) => {
                assert_eq!(
                    text.graphemes(true).count(),
                    1,
                    "{text:?} is not one cluster"
                );
                self.reached.prints += 1;
                self.reached.multibyte += u64::from(!text.is_ascii());
            }
            Action::Execute(_) => self.reached.executes += 1,
            Action::Esc { .. } => self.reached.escs += 1,
            Action::Csi { .. } => self.reached.csis += 1,
            Action::Osc { end, .. } => {
                self.reached.oscs += 1;
                self.reached.bel += u64::from(*end == End::Bel);
            }
            Action::Dcs { .. } => self.reached.dcss += 1,
            Action::Apc { end, .. } => {
                self.reached.apcs += 1;
                self.reached.cancels += u64::from(*end == End::Cancel);
            }
            Action::Rename { .. } => self.reached.renames += 1,
            Action::Dropped { limit, .. } => match limit {
                Limit::Params => self.reached.dropped_params += 1,
                Limit::ParamBytes => self.reached.dropped_param_bytes += 1,
                Limit::Intermediates => self.reached.dropped_intermediates += 1,
                Limit::String => self.reached.dropped_string += 1,
            },
        }
        self.collector.action(action);
    }
}

/// A parameter text: digits, colons and semicolons; now and then more
/// parameters than fit, or more bytes than fit.
fn params(random: &mut Random, out: &mut Vec<u8>) {
    if random.one_in(12) {
        // 25 to 31 one-digit parameters: one digit short of the byte cap,
        // so the parameter cap is the one hit.
        for _ in 0..25 + random.below(7) {
            out.push(b'0' + u8::try_from(random.below(10)).unwrap());
            out.push(b';');
        }
        return;
    }
    let count = if random.one_in(11) {
        0
    } else {
        random.below(6)
    };
    for index in 0..count {
        if index != 0 {
            out.push(if random.one_in(4) { b':' } else { b';' });
        }
        if random.one_in(3) {
            continue;
        }
        let digits = match random.below(10) {
            0 => 60 + random.below(10),
            1 => 5,
            _ => random.below(4),
        };
        for _ in 0..digits {
            out.push(b'0' + u8::try_from(random.below(10)).unwrap());
        }
    }
}

/// Intermediates, now and then one too many.
fn intermediates(random: &mut Random, out: &mut Vec<u8>) {
    for _ in 0..random.below(6) {
        out.push(0x20 + u8::try_from(random.below(16)).unwrap());
    }
}

fn scalar(out: &mut Vec<u8>, c: char) {
    let mut buffer = [0; 4];
    out.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
}

/// Text with clusters: marks, ZWJ sequences, wide characters, Hangul, flags,
/// and now and then a cluster longer than the cap.
fn text(random: &mut Random, out: &mut Vec<u8>, len: usize) {
    for _ in 0..len {
        match random.below(24) {
            0 | 1 => scalar(out, '\u{301}'),
            2 => {
                scalar(out, '👩');
                scalar(out, '\u{200D}');
                scalar(out, '💻');
            }
            3 => {
                scalar(out, '🇺');
                scalar(out, '🇸');
            }
            4 | 5 => scalar(out, '界'),
            6 => {
                scalar(out, '\u{1100}');
                scalar(out, '\u{1161}');
            }
            7 => {
                out.push(b'x');
                for _ in 0..40 {
                    scalar(out, '\u{301}');
                }
            }
            _ => {
                let c = random.scalar();
                scalar(out, c);
            }
        }
    }
}

/// The content of a string: text, controls, C1 bytes, now and then an `ESC`
/// that is not `ST`.
fn string_body(random: &mut Random, out: &mut Vec<u8>, len: usize) {
    for _ in 0..len {
        match random.below(16) {
            0 => out.push(u8::try_from(random.below(32)).unwrap()),
            1 => out.push(0x7F + u8::try_from(random.below(129)).unwrap()),
            2 if random.one_in(2) => out.extend_from_slice(&[ESC, b'[']),
            3 if random.one_in(2) => out.push(ESC),
            _ => {
                let c = random.scalar();
                scalar(out, c);
            }
        }
    }
}

/// How a string ends: BEL (an OSC only), CAN, SUB, nothing, or `ST`.
fn terminator(random: &mut Random, out: &mut Vec<u8>, osc: bool) {
    match random.below(7) {
        0 if osc => out.push(0x07),
        1 => out.push(0x18),
        2 => out.push(0x1A),
        3 | 4 => {}
        _ => out.extend_from_slice(&[ESC, b'\\']),
    }
}

/// Bytes shaped like terminal output, a good part of it not quite right.
fn shaped(random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..random.below(30) {
        match random.below(12) {
            0..=2 => {
                let n = random.below(30);
                text(random, &mut out, n);
            }
            3..=5 => {
                // A control sequence, right or not quite.
                out.extend_from_slice(&[ESC, b'[']);
                params(random, &mut out);
                intermediates(random, &mut out);
                match random.below(8) {
                    0 => out.push(0x7F),
                    1 => out.push(0x80 + u8::try_from(random.below(128)).unwrap()),
                    _ => out.push(0x40 + u8::try_from(random.below(64)).unwrap()),
                }
            }
            6 | 7 => {
                out.push(ESC);
                match random.below(10) {
                    0..=4 => {
                        // OSC, APC or rename: a string, ended somehow or not.
                        let osc = random.one_in(2);
                        out.push(match random.below(3) {
                            0 if osc => b']',
                            1 => b'_',
                            2 => b'k',
                            _ => b']',
                        });
                        {
                            let n = random.below(40);
                            string_body(random, &mut out, n);
                        };
                        terminator(random, &mut out, osc);
                    }
                    5 | 6 => {
                        // A DCS: parameters, a final byte, data, an end or none.
                        out.push(b'P');
                        params(random, &mut out);
                        intermediates(random, &mut out);
                        out.push(0x40 + u8::try_from(random.below(64)).unwrap());
                        {
                            let n = random.below(40);
                            string_body(random, &mut out, n);
                        };
                        if random.one_in(2) {
                            out.extend_from_slice(&[ESC, b'\\']);
                        }
                    }
                    7 => {
                        // SOS: swallowed to ST.
                        out.push(b'X');
                        {
                            let n = random.below(10);
                            string_body(random, &mut out, n);
                        };
                        out.extend_from_slice(&[ESC, b'\\']);
                    }
                    _ => {
                        // An escape sequence, right or not quite.
                        intermediates(random, &mut out);
                        match random.below(6) {
                            0 => out.push(0x7F),
                            1 => out.push(0xFF),
                            2 => out.push(ESC),
                            _ => out.push(0x30 + u8::try_from(random.below(79)).unwrap()),
                        }
                    }
                }
            }
            8 => out.push(u8::try_from(random.below(32)).unwrap()),
            9 => out.extend_from_slice(&[ESC, 0x18]),
            10 => out.push(u8::try_from(random.below(256)).unwrap()),
            _ => {
                // A scalar value's bytes, one by one, with damage.
                let c = random.scalar();
                scalar(&mut out, c);
                if random.one_in(2) {
                    let at = out.len() - 1;
                    out[at] ^= 1 << random.below(8);
                }
            }
        }
    }
    damage(random, &mut out);
    out
}

fn damage(random: &mut Random, wire: &mut Vec<u8>) {
    while !wire.is_empty() && random.one_in(3) {
        let at = random.below(wire.len());
        match random.below(5) {
            0 => wire[at] ^= 1 << random.below(8),
            1 => {
                wire.remove(at);
            }
            2 => wire.insert(at, u8::try_from(random.below(256)).unwrap()),
            3 => wire.truncate(at),
            _ => wire.insert(at, ESC),
        }
    }
}

/// A recording of the synthetic corpus, damaged and cut short: a window of at
/// most 32 KiB, from anywhere in it.
fn damaged_recording(random: &mut Random) -> Vec<u8> {
    const WINDOW: usize = 32 * 1024;
    let (program, cols, rows) = CASES[random.below(CASES.len())];
    let recording = recordings::recording(program, cols, rows, random);
    let start = random.below(recording.len());
    let mut wire = recording[start..(start + WINDOW).min(recording.len())].to_vec();
    wire.truncate(1 + random.below(wire.len()));
    for _ in 0..random.below(6) {
        let at = random.below(wire.len());
        match random.below(3) {
            0 => wire[at] ^= 1 << random.below(8),
            1 => wire.insert(at, u8::try_from(random.below(256)).unwrap()),
            _ => wire[at] = ESC,
        }
    }
    wire
}

/// One OSC string longer than the cap.
fn flood() -> Vec<u8> {
    let mut out = vec![ESC, b']', b'0', b';'];
    out.reserve(MAX_STRING_BYTES + 16);
    out.extend(std::iter::repeat_n(b'a', MAX_STRING_BYTES + 64));
    out.extend_from_slice(&[ESC, b'\\']);
    out
}

/// How much of an input is parsed in pieces with a save and restore between
/// them: the state is cloned per piece, so this is kept short.
const SPLIT_HEAD: usize = 8192;

/// One input: in one call and in random pieces over its head with the parser
/// saved and restored between them, with nothing handed over beyond a cap.
fn one(wire: &[u8], random: &mut Random, seed: u64) -> Reached {
    let started = Instant::now();
    let mut whole = Check::default();
    Parser::new().advance(wire, &mut whole);
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "seed {seed}: {} bytes took {:?}",
        wire.len(),
        started.elapsed()
    );

    let mut split = Check::default();
    let mut parser = Parser::new();
    let (head, tail) = wire.split_at(SPLIT_HEAD.min(wire.len()));
    let mut rest = head;
    let piece = 1 + random.below(97);
    let mut pieces = 0;
    while !rest.is_empty() {
        let take = 1 + random.below(piece).min(rest.len() - 1);
        let (input, after) = rest.split_at(take);
        rest = after;
        parser.advance(input, &mut split);
        let mut restored = Parser::new();
        restored.restore(parser.save());
        assert_eq!(restored.save(), parser.save(), "seed {seed}");
        parser = restored;
        pieces += 1;
    }
    parser.advance(tail, &mut split);
    parser.reset();
    assert!(parser.is_in_ground());
    assert_eq!(
        merged(split.collector.actions),
        merged(whole.collector.actions),
        "seed {seed}"
    );
    whole.reached.pieces = pieces;
    whole.reached
}

/// One case.
fn case(seed: u64, reached: &mut Reached) {
    let mut random = Random(seed);
    let flood = if random.one_in(16) {
        reached.floods += 1;
        Some(flood())
    } else {
        None
    };
    let inputs = [
        shaped(&mut random),
        shaped(&mut random),
        damaged_recording(&mut random),
        flood.unwrap_or_else(|| shaped(&mut random)),
    ];
    for wire in inputs {
        reached.add(&one(&wire, &mut random, seed));
    }
}

/// Every path of the target must have been taken.
fn all_reached(reached: &Reached, cases: u64) {
    println!("{cases} cases: {reached:?}");
    for (name, count) in reached.named() {
        if name == "dropped_params" || name == "cancels" || name == "pieces" {
            assert!(count > cases / 200, "{name} was reached {count} times");
        } else {
            assert!(count > cases / 20, "{name} was reached {count} times");
        }
    }
    // A flood runs one case in sixteen, on a quarter of the inputs.
    assert!(
        reached.floods > cases / 200,
        "floods was reached {} times",
        reached.floods
    );
}

/// A case, or that one case again from its seed.
fn run(seed: u64, reached: &mut Reached) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(seed, reached)));
    if let Err(panic) = outcome {
        eprintln!("failed: SEAM_FUZZ_CASE={seed}");
        std::panic::resume_unwind(panic);
    }
}

#[test]
fn fuzz_smoke() {
    let mut reached = Reached::default();
    for seed in 0..400 {
        run(seed, &mut reached);
    }
    all_reached(&reached, 400);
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
        run(seed, &mut reached);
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
        run(first.wrapping_add(cases), &mut reached);
        cases += 1;
    }
    println!("clean for {:?}, {cases} cases", started.elapsed());
    all_reached(&reached, cases);
}
