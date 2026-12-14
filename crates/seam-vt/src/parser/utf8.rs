//! Incremental UTF-8 decoding, strict.

/// What a byte did to the sequence being decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decoded {
    /// The sequence needs more bytes.
    Need,
    /// A scalar value.
    Char(char),
    /// The bytes held were not UTF-8 and are dropped; the byte was not consumed
    /// and must be pushed again.
    Broken,
    /// The byte cannot start a sequence; it is dropped.
    Bad,
}

/// A scalar value in the making, following the WHATWG rule of one replacement
/// character per maximal invalid subpart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Utf8 {
    bytes: [u8; 4],
    /// The whole length of the sequence; zero when nothing is held.
    len: u8,
    /// Bytes held so far.
    held: u8,
    /// The range the next byte must be in.
    next: (u8, u8),
}

impl Utf8 {
    /// Drops a held sequence; whether there was one, in which case a replacement
    /// character is due.
    pub(super) fn cut(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        *self = Self::default();
        true
    }

    /// Feeds one byte of at least `0x80`.
    pub(super) fn push(&mut self, byte: u8) -> Decoded {
        if self.len == 0 {
            let (len, next): (u8, (u8, u8)) = match byte {
                0xC2..=0xDF => (2, (0x80, 0xBF)),
                0xE0 => (3, (0xA0, 0xBF)),
                0xE1..=0xEC | 0xEE..=0xEF => (3, (0x80, 0xBF)),
                0xED => (3, (0x80, 0x9F)),
                0xF0 => (4, (0x90, 0xBF)),
                0xF1..=0xF3 => (4, (0x80, 0xBF)),
                0xF4 => (4, (0x80, 0x8F)),
                _ => return Decoded::Bad,
            };
            self.bytes[0] = byte;
            self.len = len;
            self.held = 1;
            self.next = next;
            return Decoded::Need;
        }
        if !(self.next.0..=self.next.1).contains(&byte) {
            self.cut();
            return Decoded::Broken;
        }
        let held = usize::from(self.held);
        self.bytes[held] = byte;
        self.held += 1;
        self.next = (0x80, 0xBF);
        if usize::from(self.held) == usize::from(self.len) {
            let scalar = core::str::from_utf8(&self.bytes[..=held])
                .ok()
                .and_then(|text| text.chars().next());
            self.cut();
            return match scalar {
                Some(c) => Decoded::Char(c),
                None => Decoded::Bad,
            };
        }
        Decoded::Need
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decodes `bytes` as the parser does when a control follows them.
    fn decode(bytes: &[u8]) -> String {
        let mut utf8 = Utf8::default();
        let mut text = String::new();
        for &byte in bytes {
            if byte < 0x80 {
                if utf8.cut() {
                    text.push('\u{FFFD}');
                }
                text.push(char::from(byte));
                continue;
            }
            loop {
                match utf8.push(byte) {
                    Decoded::Need => break,
                    Decoded::Char(c) => {
                        text.push(c);
                        break;
                    }
                    Decoded::Broken => text.push('\u{FFFD}'),
                    Decoded::Bad => {
                        text.push('\u{FFFD}');
                        break;
                    }
                }
            }
        }
        if utf8.cut() {
            text.push('\u{FFFD}');
        }
        text
    }

    #[test]
    fn one_replacement_per_maximal_subpart() {
        assert_eq!(decode("a界b".as_bytes()), "a界b");
        assert_eq!(decode(&[0xE4, 0xB8]), "\u{FFFD}");
        assert_eq!(decode(&[0xE4, 0xB8, 0x80]), "一");
        assert_eq!(decode(&[0x80]), "\u{FFFD}");
        assert_eq!(decode(&[0xC0, 0x80]), "\u{FFFD}\u{FFFD}");
        assert_eq!(decode(&[0xED, 0xA0, 0x80]), "\u{FFFD}\u{FFFD}\u{FFFD}");
        assert_eq!(
            decode(&[0xF4, 0x90, 0x80, 0x80]),
            "\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}"
        );
        assert_eq!(decode(&[0xE1, 0x80, 0x41]), "\u{FFFD}A");
        assert_eq!(decode(&[0xF0, 0x9F, 0x92, 0xBB]), "💻");
    }

    #[test]
    fn cut_drops_what_is_held() {
        let mut utf8 = Utf8::default();
        assert_eq!(utf8.push(0xE4), Decoded::Need);
        assert!(utf8.cut());
        assert!(!utf8.cut());
        assert_eq!(utf8.push(0xB8), Decoded::Bad);
    }
}
