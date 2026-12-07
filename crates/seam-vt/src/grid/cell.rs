use std::num::NonZeroU32;

/// A terminal colour. Palette indices 0–15 are the basic colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colour {
    /// The terminal's default colour for this channel.
    #[default]
    Default,
    /// One of the 256 palette entries.
    Indexed(u8),
    /// Red, green and blue components in that order.
    Rgb([u8; 3]),
}

impl Colour {
    const fn inline(self) -> u16 {
        match self {
            Self::Default | Self::Rgb(_) => 0,
            Self::Indexed(index) => index as u16 + 1,
        }
    }

    fn from_inline(bits: u64) -> Self {
        match bits
            .checked_sub(1)
            .and_then(|index| u8::try_from(index).ok())
        {
            Some(index) => Self::Indexed(index),
            None => Self::Default,
        }
    }
}

/// The presentation of a glyph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// Foreground colour.
    pub fg: Colour,
    /// Background colour.
    pub bg: Colour,
    /// Underline colour.
    pub ul: Colour,
    /// Hyperlink ID in the screen's hyperlink table.
    pub link: Option<NonZeroU32>,
    /// Attribute bits 0–12. The grid masks off higher bits.
    pub attrs: u16,
}

/// One packed 64-bit cell. Low to high, the fields are 21 bits for the
/// scalar, 15 flag bits and 14 bits per inline colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct CellEntry(u64);

impl CellEntry {
    const CH_MASK: u64 = (1 << 21) - 1;
    pub(super) const ATTR_MASK: u16 = (1 << 13) - 1;
    const COLOUR_MASK: u64 = (1 << 14) - 1;
    const WIDE_CONT: u64 = 1 << 34;
    const EXTENDED: u64 = 1 << 35;

    pub(super) const BLANK: Self = Self(0);
    pub(super) const CONTINUATION: Self = Self(Self::WIDE_CONT);

    pub(super) const fn to_le_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    pub(super) const fn from_le_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }

    pub(super) fn new(ch: char, style: Style, extended: bool) -> Self {
        Self(
            u64::from(ch)
                | (u64::from(style.attrs & Self::ATTR_MASK) << 21)
                | (u64::from(style.fg.inline()) << 36)
                | (u64::from(style.bg.inline()) << 50)
                | if extended { Self::EXTENDED } else { 0 },
        )
    }

    /// The base scalar, or a space for an unwritten cell. A wide continuation
    /// has no scalar of its own.
    #[must_use]
    pub fn scalar(self) -> Option<char> {
        if self.is_continuation() {
            return None;
        }
        if self == Self::BLANK {
            return Some(' ');
        }
        u32::try_from(self.0 & Self::CH_MASK)
            .ok()
            .and_then(char::from_u32)
    }

    /// Whether this cell is the second half of a wide glyph.
    #[must_use]
    pub const fn is_continuation(self) -> bool {
        self.0 & Self::WIDE_CONT != 0
    }

    /// Whether this slot has an entry in its line's extended array.
    #[must_use]
    pub const fn is_extended(self) -> bool {
        self.0 & Self::EXTENDED != 0
    }

    pub(super) fn inline_style(self) -> Style {
        let attrs = (self.0 >> 21) & u64::from(Self::ATTR_MASK);
        Style {
            attrs: u16::try_from(attrs).unwrap_or_default(),
            fg: Colour::from_inline((self.0 >> 36) & Self::COLOUR_MASK),
            bg: Colour::from_inline((self.0 >> 50) & Self::COLOUR_MASK),
            ..Style::default()
        }
    }
}

/// A cell's overflow data, stored in the line in ascending slot order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtCell {
    /// Column occupied by the glyph's base.
    pub slot: u16,
    /// Foreground colour.
    pub fg: Colour,
    /// Background colour.
    pub bg: Colour,
    /// Underline colour.
    pub ul: Colour,
    /// Hyperlink ID.
    pub link: Option<NonZeroU32>,
    /// The full glyph text, including the inline base scalar, for a cluster.
    /// The grid keeps at most 31 UTF-8 bytes, matching tmux 3.8 and bounding
    /// storage and the work of measuring a cluster after each suffix.
    pub text: Option<Box<str>>,
}

impl ExtCell {
    pub(super) const fn required(style: Style, cluster: bool) -> bool {
        cluster
            || matches!(style.fg, Colour::Rgb(_))
            || matches!(style.bg, Colour::Rgb(_))
            || !matches!(style.ul, Colour::Default)
            || style.link.is_some()
    }

    pub(super) fn new(slot: u16, style: Style, text: Option<Box<str>>) -> Self {
        Self {
            slot,
            fg: style.fg,
            bg: style.bg,
            ul: style.ul,
            link: style.link,
            text,
        }
    }
}
