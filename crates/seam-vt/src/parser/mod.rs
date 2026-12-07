//! The escape sequence parser: bytes in, [`Action`]s out.

mod cluster;
mod machine;
mod params;
mod utf8;

use cluster::Cluster;
use params::ParamBuffer;
use utf8::Utf8;

pub use params::{ParamIter, Params};

/// At most this many parameters in one control sequence, as tmux 3.8
/// (`input.c`, `param_list`). A sequence with more is dropped whole.
pub const MAX_PARAMS: usize = 24;

/// At most this many bytes of parameter text in one sequence: tmux 3.8's
/// 64-byte `param_buf`, whose last byte is the NUL. A longer one is dropped
/// whole.
pub const MAX_PARAM_BYTES: usize = 63;

/// At most this many intermediate bytes in one sequence: tmux 3.8's 4-byte
/// `interm_buf`, whose last byte is the NUL. A longer one is dropped whole.
pub const MAX_INTERMEDIATES: usize = 3;

/// At most this many subparameters in all, which is all that fits in
/// [`MAX_PARAM_BYTES`] (`1:` thirty-one times, then `1`).
pub const MAX_SUBPARAMS: usize = 32;

/// At most this many bytes of an OSC, DCS, APC or rename string, as tmux 3.8
/// (`INPUT_BUF_DEFAULT_SIZE`). The buffer grows as needed up to here; a
/// longer string is dropped whole and reported.
pub const MAX_STRING_BYTES: usize = 1 << 20;

/// At most this many bytes of one grapheme cluster. The grid keeps 31; a
/// cluster up to here is handed over whole so the screen can put a
/// placeholder where the grid refused it. What follows a cut cluster begins a
/// new one.
pub const MAX_CLUSTER_BYTES: usize = 64;

/// What the parser hands the screen. The text borrows the parser and is valid
/// until [`Sink::action`] returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action<'a> {
    /// Text to print: one whole grapheme cluster, or U+FFFD for bytes that
    /// were not UTF-8.
    Print(&'a str),
    /// A C0 control to execute.
    Execute(u8),
    /// `ESC`, optional intermediates and a final byte.
    Esc {
        /// The intermediate bytes, `0x20` to `0x2F`.
        intermediates: &'a [u8],
        /// The final byte, `0x30` to `0x7E`.
        byte: u8,
    },
    /// A control sequence: `CSI`, parameters, optional intermediates and a
    /// final byte.
    Csi {
        /// The parameters as written.
        params: Params<'a>,
        /// The intermediate bytes, `0x20` to `0x2F`.
        intermediates: &'a [u8],
        /// The final byte, `0x40` to `0x7E`.
        byte: u8,
    },
    /// An operating system command.
    Osc {
        /// The bytes between `ESC ]` and the terminator, raw.
        text: &'a [u8],
        /// How it ended.
        end: End,
    },
    /// A device control string.
    Dcs {
        /// The parameters as written.
        params: Params<'a>,
        /// The intermediate bytes.
        intermediates: &'a [u8],
        /// The final byte of the introducer, for example `q` of DECRQSS.
        byte: u8,
        /// The bytes after it, raw. An `ESC` inside the string that did not
        /// begin `ESC \` is dropped, as in tmux. `CAN` and `SUB` are data
        /// inside a DCS.
        text: &'a [u8],
        /// How it ended: always [`End::St`], since only `ST` ends it.
        end: End,
    },
    /// An application program command.
    Apc {
        /// The bytes between `ESC _` and the terminator, raw.
        text: &'a [u8],
        /// How it ended.
        end: End,
    },
    /// The text of `ESC k … ST`, which screen used to rename a window.
    Rename {
        /// The bytes between `ESC k` and the terminator, raw.
        text: &'a [u8],
        /// How it ended.
        end: End,
    },
    /// A sequence dropped whole because it was longer than a cap.
    Dropped {
        /// What kind of sequence it was.
        sequence: Sequence,
        /// The cap it hit first.
        limit: Limit,
    },
}

/// How a string ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// `ESC \`, the string terminator.
    St,
    /// `BEL`, which ends an OSC only.
    Bel,
    /// `CAN` or `SUB`, which cut the string short.
    Cancel,
}

/// The kinds a dropped sequence can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequence {
    /// An escape sequence.
    Esc,
    /// A control sequence.
    Csi,
    /// An operating system command.
    Osc,
    /// A device control string.
    Dcs,
    /// An application program command.
    Apc,
    /// `ESC k`.
    Rename,
}

/// The caps of the parser, for [`Action::Dropped`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// More than [`MAX_PARAMS`] parameters.
    Params,
    /// More than [`MAX_PARAM_BYTES`] bytes of parameter text.
    ParamBytes,
    /// More than [`MAX_INTERMEDIATES`] intermediate bytes.
    Intermediates,
    /// More than [`MAX_STRING_BYTES`] bytes of string.
    String,
}

/// What receives the actions.
pub trait Sink {
    /// One action; its text is valid until the call returns.
    fn action(&mut self, action: Action<'_>);
}

impl<S: Sink + ?Sized> Sink for &mut S {
    fn action(&mut self, action: Action<'_>) {
        (**self).action(action);
    }
}

/// The parser between two calls, to be saved and restored mid-stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    state: machine::State,
    intermediates: [u8; MAX_INTERMEDIATES],
    intermediate_count: u8,
    params: ParamBuffer,
    string: Vec<u8>,
    final_byte: u8,
    utf8: Utf8,
    limit: Option<Limit>,
}

/// The parser. It keeps the state of a sequence cut by the end of a read, a
/// scalar value cut likewise, and its buffers, so that it can be saved
/// mid-stream with [`Parser::save`]. It allocates only for strings, up to
/// [`MAX_STRING_BYTES`].
#[derive(Debug, Default)]
pub struct Parser {
    state: machine::State,
    /// The intermediates of the sequence being collected.
    intermediates: [u8; MAX_INTERMEDIATES],
    intermediate_count: u8,
    params: ParamBuffer,
    /// The OSC, DCS, APC or rename string being collected.
    string: Vec<u8>,
    /// The final byte of a DCS introducer.
    final_byte: u8,
    utf8: Utf8,
    /// The cluster whose next scalar is not known yet.
    cluster: Cluster,
    /// Why the sequence being collected will be dropped.
    limit: Option<Limit>,
}

impl Parser {
    /// A parser in the ground state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses `bytes`, handing each action to `sink` in order. A cluster that
    /// is still waiting for its next scalar when the call ends is printed, so
    /// a cluster cut by the end of a read arrives as two actions, the second
    /// starting with the scalar that would have extended the first (a
    /// zero-width mark, or the pictographic after a ZWJ); the screen combines
    /// that with the cell before the cursor, as tmux does. A scalar value cut
    /// by the end of a read is held until the next call.
    pub fn advance(&mut self, bytes: &[u8], sink: &mut impl Sink) {
        for &byte in bytes {
            self.step(byte, sink);
        }
        self.print_pending(sink);
    }

    /// Whether no sequence is being collected.
    #[must_use]
    pub fn is_in_ground(&self) -> bool {
        self.state == machine::State::Ground
    }

    /// Returns to the ground state, dropping what is being collected. The
    /// caller decides when a sequence has waited too long for its end; the
    /// parser has no clock.
    pub fn reset(&mut self) {
        self.clear();
        self.enter_ground();
        self.utf8.cut();
        self.cluster.clear();
    }

    /// The state to restore later with [`Parser::restore`].
    #[must_use]
    pub fn save(&self) -> Saved {
        Saved {
            state: self.state,
            intermediates: self.intermediates,
            intermediate_count: self.intermediate_count,
            params: self.params.clone(),
            string: self.string.clone(),
            final_byte: self.final_byte,
            utf8: self.utf8,
            limit: self.limit,
        }
    }

    /// Continues from `saved`.
    pub fn restore(&mut self, saved: Saved) {
        let Saved {
            state,
            intermediates,
            intermediate_count,
            params,
            string,
            final_byte,
            utf8,
            limit,
        } = saved;
        self.state = state;
        self.intermediates = intermediates;
        self.intermediate_count = intermediate_count;
        self.params = params;
        self.string = string;
        self.final_byte = final_byte;
        self.utf8 = utf8;
        self.limit = limit;
        self.cluster.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every action, owned.
    #[derive(Debug, PartialEq, Eq)]
    enum Owned {
        Print(String),
        Execute(u8),
        Esc(Vec<u8>, u8),
        Csi(Vec<Vec<u16>>, Vec<u8>, u8),
        String(Sequence, Vec<u8>, End),
        Dropped(Sequence, Limit),
    }

    #[derive(Default)]
    struct Collector(Vec<Owned>);

    impl Sink for Collector {
        fn action(&mut self, action: Action<'_>) {
            let owned = match action {
                Action::Print(text) => Owned::Print(text.to_owned()),
                Action::Execute(byte) => Owned::Execute(byte),
                Action::Esc {
                    intermediates,
                    byte,
                } => Owned::Esc(intermediates.to_vec(), byte),
                Action::Csi {
                    params,
                    intermediates,
                    byte,
                } => Owned::Csi(
                    params.iter().map(<[u16]>::to_vec).collect(),
                    intermediates.to_vec(),
                    byte,
                ),
                Action::Osc { text, end } => Owned::String(Sequence::Osc, text.to_vec(), end),
                Action::Apc { text, end } => Owned::String(Sequence::Apc, text.to_vec(), end),
                Action::Rename { text, end } => Owned::String(Sequence::Rename, text.to_vec(), end),
                Action::Dcs { text, end, .. } => Owned::String(Sequence::Dcs, text.to_vec(), end),
                Action::Dropped { sequence, limit } => Owned::Dropped(sequence, limit),
            };
            self.0.push(owned);
        }
    }

    fn parse(parser: &mut Parser, bytes: &[u8]) -> Vec<Owned> {
        let mut out = Collector::default();
        parser.advance(bytes, &mut out);
        out.0
    }

    fn csi(params: &[u16], byte: u8) -> Owned {
        Owned::Csi(
            params.iter().map(|value| vec![*value]).collect(),
            Vec::new(),
            byte,
        )
    }

    #[test]
    fn a_sink_behind_a_reference_or_a_box() {
        let mut collector = Collector::default();
        let mut sink: &mut dyn Sink = &mut collector;
        Parser::new().advance(b"x\x1b[31m", &mut sink);
        assert_eq!(collector.0, [Owned::Print("x".into()), csi(&[31], b'm')]);
        Parser::new().advance(b"y", &mut &mut collector);
        assert_eq!(collector.0.last(), Some(&Owned::Print("y".into())));
    }

    #[test]
    fn the_basics() {
        let mut parser = Parser::new();
        assert_eq!(
            parse(&mut parser, b"hi\x1b[31m\x1b]0;title\x07\x1b[2;3H"),
            [
                Owned::Print("h".into()),
                Owned::Print("i".into()),
                csi(&[31], b'm'),
                Owned::String(Sequence::Osc, b"0;title".to_vec(), End::Bel),
                csi(&[2, 3], b'H'),
            ]
        );
        assert!(parser.is_in_ground());
    }

    #[test]
    fn a_long_string_stops_allocating_at_the_cap() {
        let mut parser = Parser::new();
        let mut long = vec![0x1B, b']', b'0', b';'];
        long.extend(std::iter::repeat_n(b'x', 2 * MAX_STRING_BYTES));
        long.push(0x1B);
        long.push(b'\\');
        assert_eq!(
            parse(&mut parser, &long),
            [
                Owned::Dropped(Sequence::Osc, Limit::String),
                Owned::Esc(Vec::new(), b'\\'),
            ]
        );
        assert!(
            parser.string.capacity() <= MAX_STRING_BYTES,
            "{}",
            parser.string.capacity()
        );
        // The buffer was released on the return to ground and grows again.
        assert_eq!(
            parse(&mut parser, b"\x1b]2;a\x1b\\"),
            [
                Owned::String(Sequence::Osc, b"2;a".to_vec(), End::St),
                Owned::Esc(Vec::new(), b'\\'),
            ]
        );
        assert_eq!(parser.string.capacity(), 8);
    }
}
