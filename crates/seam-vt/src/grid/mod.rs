//! Packed terminal cells, visible rows and bounded scrollback.

mod cell;
mod line;

pub use cell::{CellEntry, Colour, ExtCell, Style};
pub use line::{Line, Mark, MarkKind};

use std::collections::VecDeque;
use std::ops::Range;

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// A terminal grid containing retained history followed by the visible rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    cols: u16,
    rows: u16,
    lines: VecDeque<Line>,
    hsize: usize,
    hlimit: usize,
    base: u64,
    frame: u64,
}

impl Grid {
    /// Make a blank grid. History grows on upward full-screen scrolls.
    #[must_use]
    pub fn new(cols: u16, rows: u16, hlimit: usize) -> Self {
        Self {
            cols,
            rows,
            lines: VecDeque::from(vec![Line::default(); usize::from(rows)]),
            hsize: 0,
            hlimit,
            base: 0,
            frame: 0,
        }
    }

    /// Columns in each row.
    #[must_use]
    pub const fn cols(&self) -> u16 {
        self.cols
    }

    /// Visible rows.
    #[must_use]
    pub const fn rows(&self) -> u16 {
        self.rows
    }

    /// Current history length in rows.
    #[must_use]
    pub const fn hsize(&self) -> usize {
        self.hsize
    }

    /// Maximum history length in rows.
    #[must_use]
    pub const fn hlimit(&self) -> usize {
        self.hlimit
    }

    /// Absolute number of the first retained row.
    #[must_use]
    pub const fn base(&self) -> u64 {
        self.base
    }

    /// Revision of the grid, initially zero.
    #[must_use]
    pub const fn frame(&self) -> u64 {
        self.frame
    }

    /// Absolute line numbers currently retained, including the visible rows.
    #[must_use]
    pub fn retained(&self) -> Range<u64> {
        self.base..self.base + self.lines.len() as u64
    }

    /// Look up a retained row by its absolute number.
    #[must_use]
    pub fn line(&self, absolute: u64) -> Option<&Line> {
        let index = usize::try_from(absolute.checked_sub(self.base)?).ok()?;
        self.lines.get(index)
    }

    /// Look up a visible row by its zero-based screen row.
    #[must_use]
    pub fn visible(&self, row: u16) -> Option<&Line> {
        self.lines.get(self.hsize + usize::from(row))
    }

    /// Store one glyph at a visible row and column. Supply a complete
    /// grapheme cluster when its scalars form a single glyph. A zero-width
    /// suffix extends the glyph covering the target column, preserving its
    /// style. An empty target ignores a suffix.
    ///
    /// A wide glyph that would cross the margin is refused so the caller can
    /// apply its wrap policy. Replacing either half clears the whole old
    /// glyph. The return value reports whether anything changed.
    pub fn put(&mut self, row: u16, col: u16, text: &str, style: Style) -> bool {
        if row >= self.rows || col >= self.cols || self.frame == u64::MAX {
            return false;
        }
        let mut chars = text.chars();
        let Some(scalar) = chars.next() else {
            return false;
        };
        let width = if chars.as_str().is_empty() {
            scalar.width()
        } else if text.chars().any(char::is_control) {
            None
        } else {
            Some(text.width())
        };
        let Some(width @ 0..=2) = width else {
            return false;
        };
        let Ok(width) = u16::try_from(width) else {
            return false;
        };
        if width > self.cols - col {
            return false;
        }
        let line = &mut self.lines[self.hsize + usize::from(row)];
        let changed = if width == 0 {
            line.combine(col, self.cols, text)
        } else {
            line.put(col, self.cols, width, scalar, text, style)
        };
        self.frame += u64::from(changed);
        changed
    }

    /// Set the soft-wrap flag of a visible row. Reports whether it changed.
    pub fn set_wrapped(&mut self, row: u16, wrapped: bool) -> bool {
        if row >= self.rows || self.frame == u64::MAX {
            return false;
        }
        let line = &mut self.lines[self.hsize + usize::from(row)];
        if line.wrapped == wrapped {
            return false;
        }
        line.wrapped = wrapped;
        self.frame += 1;
        true
    }

    /// Scroll a half-open range of visible rows. Positive counts move rows
    /// up, negative counts move them down, and the count is capped by the
    /// region height. Exposed rows become blank. Upward full-screen scroll
    /// alone feeds history. A valid, nonempty scroll advances the frame.
    pub fn scroll(&mut self, region: Range<u16>, count: i32) -> bool {
        if region.start >= region.end
            || region.end > self.rows
            || count == 0
            || self.frame == u64::MAX
        {
            return false;
        }
        let height = region.end - region.start;
        let shift = usize::try_from(count.unsigned_abs().min(u32::from(height)))
            .unwrap_or(usize::from(height));
        if count > 0 && region == (0..self.rows) {
            if self.retained().end.checked_add(shift as u64).is_none() {
                return false;
            }
            self.hsize += shift;
            self.discard_over_limit();
            self.lines
                .extend(std::iter::repeat_with(Line::default).take(shift));
        } else {
            let start = self.hsize + usize::from(region.start);
            let end = self.hsize + usize::from(region.end);
            if count > 0 {
                for index in start..end - shift {
                    self.lines.swap(index, index + shift);
                }
                for index in end - shift..end {
                    self.lines[index] = Line::default();
                }
            } else {
                for index in (start + shift..end).rev() {
                    self.lines.swap(index, index - shift);
                }
                for index in start..start + shift {
                    self.lines[index] = Line::default();
                }
            }
        }
        self.frame += 1;
        true
    }

    /// Change the history limit and discard the oldest rows if needed.
    /// Retained rows keep their absolute numbers.
    pub fn trim(&mut self, hlimit: usize) -> bool {
        if self.hlimit == hlimit || self.frame == u64::MAX {
            return false;
        }
        self.hlimit = hlimit;
        self.discard_over_limit();
        self.frame += 1;
        true
    }

    fn discard_over_limit(&mut self) {
        let excess = self.hsize.saturating_sub(self.hlimit);
        self.lines.drain(..excess);
        self.hsize -= excess;
        self.base += excess as u64;
    }

    /// Extract text for the intersection of an absolute range with the
    /// retained rows. Internal and explicitly written spaces are preserved.
    /// A soft-wrapped row joins the next selected row without a newline.
    #[must_use]
    pub fn text(&self, range: Range<u64>) -> String {
        let retained = self.retained();
        let start = range.start.max(retained.start);
        let end = range.end.min(retained.end);
        let mut text = String::new();
        for absolute in start..end {
            if let Some(line) = self.line(absolute) {
                line.append_text(&mut text);
                if !line.wrapped && absolute + 1 < end {
                    text.push('\n');
                }
            }
        }
        text
    }
}

#[cfg(test)]
mod memory;
