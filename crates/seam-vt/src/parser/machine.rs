//! The state machine, byte by byte: tmux 3.8's seventeen states.
//!
//! The states and their transitions follow `input.c` of tmux, which is under
//! the ISC licence (see `NOTICE` at the root), as [area 12] asks; this file is
//! written anew and not copied. Where it differs from tmux on purpose, the
//! tests in `tests/parser.rs` and `docs/decisions/emulator-parser.md` say so.
//!
//! [area 12]: https://github.com/collisionengineers/seam/blob/main/plans/areas/12-multiplexer.md

use super::utf8::Decoded;
use super::{
    Action, End, Limit, MAX_INTERMEDIATES, MAX_STRING_BYTES, ParamBuffer, Parser, Sequence, Sink,
};

/// The states of the machine, named as tmux names them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum State {
    /// Text and controls.
    #[default]
    Ground,
    /// After `ESC`.
    EscEnter,
    /// After `ESC` and an intermediate.
    EscIntermediate,
    /// After `CSI`.
    CsiEnter,
    CsiParameter,
    CsiIntermediate,
    /// A sequence that cannot be dispatched; swallowed to its end.
    CsiIgnore,
    /// After `DCS`.
    DcsEnter,
    DcsParameter,
    DcsIntermediate,
    /// Inside the string of a DCS.
    DcsHandler,
    /// `ESC` inside a DCS: the next byte decides.
    DcsEscape,
    DcsIgnore,
    /// Inside an OSC string.
    OscString,
    /// Inside an APC string.
    ApcString,
    /// Inside `ESC k`.
    RenameString,
    /// SOS and PM: swallowed to `ST`.
    ConsumeSt,
}

const CAN: u8 = 0x18;
const ESC: u8 = 0x1B;
const SUB: u8 = 0x1A;
const BEL: u8 = 0x07;
const ST: u8 = 0x5C;

/// The C0 controls tmux executes: all but `ESC`, `CAN`, `SUB` and `DEL`.
const fn is_c0(byte: u8) -> bool {
    matches!(byte, 0x00..=0x17 | 0x19 | 0x1C..=0x1F)
}

/// A capacity above which the string buffer is released on return to ground.
const BIG_STRING: usize = 1024;

impl Parser {
    /// Feeds one byte.
    pub(super) fn step(&mut self, byte: u8, sink: &mut impl Sink) {
        if self.state == State::Ground {
            if byte >= 0x80 {
                self.multibyte(byte, sink);
                return;
            }
            // Anything else ends a scalar value that was cut.
            if self.utf8.cut() {
                self.print('\u{FFFD}', sink);
            }
        }

        // From anywhere, but not inside the data of a DCS: CAN and SUB are
        // executed, ESC begins a sequence, and a string ends first.
        if !matches!(self.state, State::DcsHandler | State::DcsEscape) {
            match byte {
                CAN | SUB => {
                    self.print_pending(sink);
                    self.leave_string(sink, End::Cancel);
                    self.enter_ground();
                    self.execute(sink, byte);
                    return;
                }
                ESC => {
                    self.print_pending(sink);
                    self.leave_string(sink, End::St);
                    self.enter(State::EscEnter);
                    return;
                }
                _ => {}
            }
        }

        match self.state {
            State::Ground => match byte {
                0x20..=0x7E => self.print(char::from(byte), sink),
                _ if is_c0(byte) => self.execute(sink, byte),
                _ => {}
            },
            State::EscEnter => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x20..=0x2F => {
                    self.intermediate(byte);
                    self.state = State::EscIntermediate;
                }
                0x30..=0x4F | 0x51..=0x57 | 0x59..=0x5A | 0x5C | 0x60..=0x6A | 0x6C..=0x7E => {
                    self.dispatch_esc(sink, byte);
                }
                0x50 => self.enter(State::DcsEnter),
                0x58 | 0x5E => self.enter(State::ConsumeSt),
                0x5B => self.enter(State::CsiEnter),
                0x5D => self.enter(State::OscString),
                0x5F => self.enter(State::ApcString),
                0x6B => self.enter(State::RenameString),
                _ => {}
            },
            State::EscIntermediate => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x20..=0x2F => self.intermediate(byte),
                0x30..=0x7E => self.dispatch_esc(sink, byte),
                _ => {}
            },
            State::CsiEnter => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x20..=0x2F => {
                    self.intermediate(byte);
                    self.state = State::CsiIntermediate;
                }
                0x30..=0x3B => {
                    self.parameter(byte);
                    self.state = State::CsiParameter;
                }
                0x3C..=0x3F => {
                    self.intermediate(byte);
                    self.state = State::CsiParameter;
                }
                0x40..=0x7E => self.dispatch_csi(sink, byte),
                _ => {}
            },
            State::CsiParameter => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x20..=0x2F => {
                    self.intermediate(byte);
                    self.state = State::CsiIntermediate;
                }
                0x30..=0x3B => self.parameter(byte),
                0x3C..=0x3F => self.state = State::CsiIgnore,
                0x40..=0x7E => self.dispatch_csi(sink, byte),
                _ => {}
            },
            State::CsiIntermediate => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x20..=0x2F => self.intermediate(byte),
                0x30..=0x3F => self.state = State::CsiIgnore,
                0x40..=0x7E => self.dispatch_csi(sink, byte),
                _ => {}
            },
            State::CsiIgnore => match byte {
                _ if is_c0(byte) => self.execute(sink, byte),
                0x40..=0x7E => self.enter_ground(),
                _ => {}
            },
            State::DcsEnter => match byte {
                0x20..=0x2F => {
                    self.intermediate(byte);
                    self.state = State::DcsIntermediate;
                }
                0x30..=0x39 | 0x3B => {
                    self.parameter(byte);
                    self.state = State::DcsParameter;
                }
                0x3A => self.state = State::DcsIgnore,
                0x3C..=0x3F => {
                    self.intermediate(byte);
                    self.state = State::DcsParameter;
                }
                0x40..=0x7E => self.dcs_final(byte),
                _ => {}
            },
            State::DcsParameter => match byte {
                0x20..=0x2F => {
                    self.intermediate(byte);
                    self.state = State::DcsIntermediate;
                }
                0x30..=0x39 | 0x3B => self.parameter(byte),
                0x3A..=0x3F => self.state = State::DcsIgnore,
                0x40..=0x7E => self.dcs_final(byte),
                _ => {}
            },
            State::DcsIntermediate => match byte {
                0x20..=0x2F => self.intermediate(byte),
                0x30..=0x3F => self.state = State::DcsIgnore,
                0x40..=0x7E => self.dcs_final(byte),
                _ => {}
            },
            // Both leave only through CAN, SUB or ESC, from anywhere.
            State::DcsIgnore | State::ConsumeSt => {}
            State::DcsHandler => match byte {
                ESC => self.state = State::DcsEscape,
                _ => self.collect(byte),
            },
            State::DcsEscape => match byte {
                ST => self.dispatch_dcs(sink, End::St),
                _ => {
                    self.state = State::DcsHandler;
                    self.collect(byte);
                }
            },
            State::OscString => match byte {
                BEL => {
                    self.dispatch_string(sink, Sequence::Osc, End::Bel);
                    self.enter_ground();
                }
                0x00..=0x06 | 0x08..=0x17 | 0x19 | 0x1C..=0x1F => {}
                _ => self.collect(byte),
            },
            State::ApcString | State::RenameString => match byte {
                _ if is_c0(byte) => {}
                _ => self.collect(byte),
            },
        }
    }

    /// Prints what the call to `advance` ended with.
    pub(super) fn print_pending(&mut self, sink: &mut impl Sink) {
        if !self.cluster.text().is_empty() {
            sink.action(Action::Print(self.cluster.text()));
            self.cluster.clear();
        }
    }

    fn print(&mut self, c: char, sink: &mut impl Sink) {
        if !self.cluster.extend(c) {
            self.print_pending(sink);
            self.cluster.extend(c);
        }
    }

    fn execute(&mut self, sink: &mut impl Sink, byte: u8) {
        self.print_pending(sink);
        sink.action(Action::Execute(byte));
    }

    /// The bytes of one scalar value, from the second on.
    fn multibyte(&mut self, byte: u8, sink: &mut impl Sink) {
        loop {
            match self.utf8.push(byte) {
                Decoded::Need => return,
                Decoded::Char(c) => {
                    self.print(c, sink);
                    return;
                }
                Decoded::Bad => {
                    self.print('\u{FFFD}', sink);
                    return;
                }
                // The bytes held were not UTF-8; the byte starts over.
                Decoded::Broken => self.print('\u{FFFD}', sink),
            }
        }
    }

    fn enter(&mut self, state: State) {
        self.state = state;
        if matches!(
            state,
            State::EscEnter
                | State::CsiEnter
                | State::DcsEnter
                | State::OscString
                | State::ApcString
                | State::RenameString
                | State::ConsumeSt
        ) {
            self.clear();
        }
    }

    /// Back to the ground state, releasing a string buffer that grew large.
    pub(super) fn enter_ground(&mut self) {
        self.state = State::Ground;
        self.clear();
        if self.string.capacity() > BIG_STRING {
            self.string = Vec::new();
        }
    }

    /// Clears what the previous sequence collected, as tmux does on entering
    /// a sequence.
    fn clear(&mut self) {
        self.intermediates = [0; MAX_INTERMEDIATES];
        self.intermediate_count = 0;
        self.params = ParamBuffer::default();
        self.string.clear();
        self.final_byte = 0;
        self.limit = None;
    }

    fn intermediate(&mut self, byte: u8) {
        if usize::from(self.intermediate_count) < MAX_INTERMEDIATES {
            self.intermediates[usize::from(self.intermediate_count)] = byte;
            self.intermediate_count += 1;
        } else {
            self.limit = self.limit.or(Some(Limit::Intermediates));
        }
    }

    fn intermediates(&self) -> &[u8] {
        &self.intermediates[..usize::from(self.intermediate_count)]
    }

    fn parameter(&mut self, byte: u8) {
        if self.limit.is_some() {
            return;
        }
        self.limit = match byte {
            b'0'..=b'9' => self.params.digit(byte - b'0'),
            b':' => self.params.colon(),
            _ => self.params.semicolon(),
        };
    }

    fn collect(&mut self, byte: u8) {
        if self.limit.is_some() {
            return;
        }
        let len = self.string.len();
        if len == MAX_STRING_BYTES {
            self.limit = Some(Limit::String);
            return;
        }
        if len == self.string.capacity() {
            // A saved string can have any capacity up to the cap.
            let capacity = (2 * len).clamp(8, MAX_STRING_BYTES);
            self.string.reserve_exact(capacity - len);
        }
        self.string.push(byte);
    }

    fn dcs_final(&mut self, byte: u8) {
        if self.limit.is_none() {
            self.params.finish();
        }
        self.final_byte = byte;
        self.state = State::DcsHandler;
    }

    /// Ends an OSC, APC or rename string that CAN, SUB or ESC cut short.
    fn leave_string(&self, sink: &mut impl Sink, end: End) {
        match self.state {
            State::OscString => self.dispatch_string(sink, Sequence::Osc, end),
            State::ApcString => self.dispatch_string(sink, Sequence::Apc, end),
            State::RenameString => self.dispatch_string(sink, Sequence::Rename, end),
            _ => {}
        }
    }

    fn dispatch_esc(&mut self, sink: &mut impl Sink, byte: u8) {
        match self.limit {
            Some(limit) => sink.action(Action::Dropped {
                sequence: Sequence::Esc,
                limit,
            }),
            None => sink.action(Action::Esc {
                intermediates: self.intermediates(),
                byte,
            }),
        }
        self.enter_ground();
    }

    fn dispatch_csi(&mut self, sink: &mut impl Sink, byte: u8) {
        match self.limit {
            Some(limit) => sink.action(Action::Dropped {
                sequence: Sequence::Csi,
                limit,
            }),
            None => {
                self.params.finish();
                sink.action(Action::Csi {
                    params: self.params.view(),
                    intermediates: self.intermediates(),
                    byte,
                });
            }
        }
        self.enter_ground();
    }

    fn dispatch_dcs(&mut self, sink: &mut impl Sink, end: End) {
        match self.limit {
            Some(limit) => sink.action(Action::Dropped {
                sequence: Sequence::Dcs,
                limit,
            }),
            None => sink.action(Action::Dcs {
                params: self.params.view(),
                intermediates: self.intermediates(),
                byte: self.final_byte,
                text: self.string.as_slice(),
                end,
            }),
        }
        self.enter_ground();
    }

    fn dispatch_string(&self, sink: &mut impl Sink, sequence: Sequence, end: End) {
        match self.limit {
            Some(limit) => sink.action(Action::Dropped { sequence, limit }),
            None => {
                let text = self.string.as_slice();
                match sequence {
                    Sequence::Osc => sink.action(Action::Osc { text, end }),
                    Sequence::Apc => sink.action(Action::Apc { text, end }),
                    Sequence::Rename => sink.action(Action::Rename { text, end }),
                    Sequence::Esc | Sequence::Csi | Sequence::Dcs => {}
                }
            }
        }
    }
}
