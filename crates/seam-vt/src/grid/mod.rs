//! Packed terminal cells, visible rows and bounded scrollback.

mod cell;
mod cold;
mod line;

pub use cell::{CellEntry, Colour, ExtCell, Style};
pub use line::{Line, Mark, MarkKind};

use std::borrow::Cow;
use std::collections::VecDeque;
use std::ops::Range;

use cold::{ColdPage, PAGE_ROWS};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// A terminal grid containing retained history followed by the visible rows.
#[derive(Clone, Debug)]
pub struct Grid {
    cols: u16,
    rows: u16,
    lines: VecDeque<Line>,
    cold: VecDeque<ColdPage>,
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
            cold: VecDeque::new(),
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
        self.base..self.base + self.hsize as u64 + u64::from(self.rows)
    }

    /// Look up a retained row by its absolute number. A cold row is decoded
    /// from its page and returned owned.
    #[must_use]
    pub fn line(&self, absolute: u64) -> Option<Cow<'_, Line>> {
        let index = usize::try_from(absolute.checked_sub(self.base)?).ok()?;
        match index.checked_sub(self.cold_size()) {
            Some(hot) => self.lines.get(hot).map(Cow::Borrowed),
            None => {
                let (page, offset) = self.cold_line(index)?;
                page.line(offset).map(Cow::Owned)
            }
        }
    }

    /// Look up a visible row by its zero-based screen row.
    #[must_use]
    pub fn visible(&self, row: u16) -> Option<&Line> {
        self.lines.get(self.hot_history() + usize::from(row))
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
        let index = self.hot_history() + usize::from(row);
        let line = &mut self.lines[index];
        let changed = if width == 0 {
            line.combine(col, self.cols, text)
        } else {
            let style = Style {
                attrs: style.attrs & CellEntry::ATTR_MASK,
                ..style
            };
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
        let index = self.hot_history() + usize::from(row);
        let line = &mut self.lines[index];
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
            self.archive();
        } else {
            let history = self.hot_history();
            let start = history + usize::from(region.start);
            let end = history + usize::from(region.end);
            let exposed = if count > 0 {
                for index in start..end - shift {
                    self.lines.swap(index, index + shift);
                }
                end - shift..end
            } else {
                for index in (start + shift..end).rev() {
                    self.lines.swap(index, index - shift);
                }
                start..start + shift
            };
            for line in self.lines.range_mut(exposed) {
                *line = Line::default();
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
        let mut remaining = excess;
        while remaining != 0 {
            let Some(page) = self.cold.front_mut() else {
                self.lines.drain(..remaining);
                break;
            };
            let count = page.lines.len();
            if remaining < count {
                page.discard(remaining);
                break;
            }
            self.cold.pop_front();
            remaining -= count;
        }
        self.hsize -= excess;
        self.base += excess as u64;
    }

    fn cold_size(&self) -> usize {
        // Only the first page may have had rows trimmed.
        self.cold.front().map_or(0, |page| {
            page.lines.len() + (self.cold.len() - 1) * PAGE_ROWS
        })
    }

    fn cold_line(&self, index: usize) -> Option<(&ColdPage, usize)> {
        let first = self.cold.front()?;
        match index.checked_sub(first.lines.len()) {
            Some(rest) => Some((self.cold.get(1 + rest / PAGE_ROWS)?, rest % PAGE_ROWS)),
            None => Some((first, index)),
        }
    }

    fn hot_history(&self) -> usize {
        self.hsize - self.cold_size()
    }

    fn archive(&mut self) {
        let old = self.hot_history().saturating_sub(usize::from(self.rows));
        for _ in 0..old / PAGE_ROWS {
            self.cold
                .push_back(ColdPage::new(self.lines.drain(..PAGE_ROWS)));
        }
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
        if start >= end {
            return text;
        }
        // The clipped range is within the number of allocated rows.
        let mut index = usize::try_from(start - self.base).unwrap_or_default();
        let end = usize::try_from(end - self.base).unwrap_or_default();
        let cold = self.cold_size();
        while index < end.min(cold) {
            let Some((page, offset)) = self.cold_line(index) else {
                return text;
            };
            let count = (end - index).min(page.lines.len() - offset);
            index += count;
            page.append_text(offset..offset + count, index < end, &mut text);
        }
        let count = end - index;
        for (row, line) in self
            .lines
            .iter()
            .skip(index.saturating_sub(cold))
            .take(count)
            .enumerate()
        {
            line.append_text(line.cells.iter().copied(), row + 1 < count, &mut text);
        }
        text
    }
}

#[cfg(test)]
mod memory;
