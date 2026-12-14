//! What the parser tests share: owned actions and a small generator.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
// A random number cut short is a random number.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
// Each test binary uses a part of it.
#![allow(dead_code)]

pub mod recordings;

use seam_vt::parser::{
    Action, End, Limit, MAX_CLUSTER_BYTES, MAX_INTERMEDIATES, MAX_PARAMS, MAX_STRING_BYTES, Parser,
    Sequence, Sink,
};

/// Every action, owned, compared after the parser moved on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owned {
    Print(String),
    Execute(u8),
    Esc(Vec<u8>, u8),
    Csi(Vec<Vec<u16>>, Vec<u8>, u8),
    Osc(Vec<u8>, End),
    Dcs(Vec<Vec<u16>>, Vec<u8>, u8, Vec<u8>, End),
    Apc(Vec<u8>, End),
    Rename(Vec<u8>, End),
    Dropped(Sequence, Limit),
}

/// Receives the actions into a vector, checking each against the caps.
#[derive(Debug, Default)]
pub struct Collector {
    pub actions: Vec<Owned>,
}

impl Sink for Collector {
    fn action(&mut self, action: Action<'_>) {
        let owned = match action {
            Action::Print(text) => {
                assert!(
                    text.len() <= MAX_CLUSTER_BYTES,
                    "a cluster of {} bytes",
                    text.len()
                );
                Owned::Print(text.to_owned())
            }
            Action::Execute(byte) => Owned::Execute(byte),
            Action::Esc {
                intermediates,
                byte,
            } => {
                assert!(intermediates.len() <= MAX_INTERMEDIATES);
                Owned::Esc(intermediates.to_vec(), byte)
            }
            Action::Csi {
                params,
                intermediates,
                byte,
            } => {
                assert!(params.len() <= MAX_PARAMS, "{params:?}");
                assert!(intermediates.len() <= MAX_INTERMEDIATES);
                Owned::Csi(
                    params.iter().map(<[u16]>::to_vec).collect(),
                    intermediates.to_vec(),
                    byte,
                )
            }
            Action::Osc { text, end } => {
                assert!(text.len() <= MAX_STRING_BYTES);
                Owned::Osc(text.to_vec(), end)
            }
            Action::Dcs {
                params,
                intermediates,
                byte,
                text,
                end,
            } => {
                assert!(params.len() <= MAX_PARAMS, "{params:?}");
                assert!(intermediates.len() <= MAX_INTERMEDIATES);
                assert!(text.len() <= MAX_STRING_BYTES);
                Owned::Dcs(
                    params.iter().map(<[u16]>::to_vec).collect(),
                    intermediates.to_vec(),
                    byte,
                    text.to_vec(),
                    end,
                )
            }
            Action::Apc { text, end } => {
                assert!(text.len() <= MAX_STRING_BYTES);
                Owned::Apc(text.to_vec(), end)
            }
            Action::Rename { text, end } => {
                assert!(text.len() <= MAX_STRING_BYTES);
                Owned::Rename(text.to_vec(), end)
            }
            Action::Dropped { sequence, limit } => Owned::Dropped(sequence, limit),
        };
        self.actions.push(owned);
    }
}

/// Parses `bytes` in one call.
pub fn parse(parser: &mut Parser, bytes: &[u8]) -> Vec<Owned> {
    let mut collector = Collector::default();
    parser.advance(bytes, &mut collector);
    collector.actions
}

/// Parses `bytes` in pieces of `piece` bytes, saving and restoring the parser
/// between pieces.
pub fn parse_in_pieces(
    parser: &mut Parser,
    bytes: &[u8],
    piece: usize,
    random: &mut Random,
) -> Vec<Owned> {
    let mut collector = Collector::default();
    let mut rest = bytes;
    while !rest.is_empty() {
        let take = 1 + random.below(piece).min(rest.len() - 1);
        let (input, after) = rest.split_at(take);
        rest = after;
        parser.advance(input, &mut collector);
        let saved = parser.save();
        let mut again = Parser::new();
        again.restore(saved.clone());
        assert_eq!(again.save(), saved, "a restored parser saves the same");
        *parser = again;
    }
    collector.actions
}

/// The actions with neighbouring prints joined: what is the same whatever the
/// pieces, since a cluster cut by the end of a read arrives as two prints.
pub fn merged(actions: Vec<Owned>) -> Vec<Owned> {
    let mut out: Vec<Owned> = Vec::with_capacity(actions.len());
    for action in actions {
        if let (Some(Owned::Print(before)), Owned::Print(text)) = (out.last_mut(), &action) {
            before.push_str(text);
            continue;
        }
        out.push(action);
    }
    out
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

    /// A UTF-8 scalar value, mostly from a few scripts and symbols.
    pub fn scalar(&mut self) -> char {
        match self.below(8) {
            0 => char::from(u8::try_from(self.below(96)).unwrap() + 0x20),
            1 => char::from_u32(0x4E00 + self.below(0x500) as u32).unwrap(),
            2 => char::from_u32(0x3040 + self.below(0x60) as u32).unwrap(),
            3 => ['\u{301}', '\u{300}', '\u{FE0F}', '\u{200D}'][self.below(4)],
            4 => ['👩', '💻', '🇺', '🏴'][self.below(4)],
            5 => char::from_u32(0x1F300 + self.below(0x200) as u32).unwrap(),
            6 => char::from_u32(0x80 + self.below(0x780) as u32).unwrap(),
            _ => char::from_u32(self.below(0x11000) as u32).unwrap_or('x'),
        }
    }
}
