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
use line::append_text;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const MAX_CLUSTER_BYTES: usize = 31;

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

    /// Look up a retained row by its absolute number. A cold lookup decodes
    /// the whole page and returns the row owned. Use [`Grid::lines`] for a
    /// range of rows.
    #[must_use]
    pub fn line(&self, absolute: u64) -> Option<Cow<'_, Line>> {
        self.lines(absolute..absolute.saturating_add(1)).next()
    }

    /// Iterate over the retained rows in an absolute range, in order. Hot
    /// rows are borrowed. Cold rows are returned owned, decoding each page
    /// once and keeping at most one decoded page at a time.
    pub fn lines(&self, range: Range<u64>) -> impl Iterator<Item = Cow<'_, Line>> {
        let range = self.clip_range(range);
        let cold = self.cold_size();
        self.cold_ranges(range.clone())
            .flat_map(|(page, range)| page.lines(range).map(Cow::Owned))
            .chain(
                self.lines
                    .range(range.start.saturating_sub(cold)..range.end.saturating_sub(cold))
                    .map(Cow::Borrowed),
            )
    }

    /// Look up a visible row by its zero-based screen row.
    #[must_use]
    pub fn visible(&self, row: u16) -> Option<&Line> {
        self.lines.get(self.hot_history() + usize::from(row))
    }

    /// Store one glyph at a visible row and column. Supply a complete
    /// grapheme cluster when its scalars form a single glyph. A zero-width
    /// suffix extends the glyph covering the target column, preserving its
    /// style and width. An empty target ignores a suffix. The grid drops a
    /// suffix that would change the glyph width, even when there is room.
    ///
    /// A glyph can store at most 31 UTF-8 bytes, matching tmux 3.8 and
    /// bounding width measurement and storage. An overlong input or a suffix
    /// that would exceed the limit is dropped whole and leaves the grid intact.
    ///
    /// A wide glyph that would cross the margin is refused so the caller can
    /// apply its wrap policy. Replacing either half clears the whole old
    /// glyph. The return value reports whether anything changed.
    pub fn put(&mut self, row: u16, col: u16, text: &str, style: Style) -> bool {
        if row >= self.rows || col >= self.cols || self.frame == u64::MAX {
            return false;
        }
        if text.len() > MAX_CLUSTER_BYTES {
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
            let count = page.rows.len();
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
            page.rows.len() + (self.cold.len() - 1) * PAGE_ROWS
        })
    }

    fn cold_ranges(&self, range: Range<usize>) -> impl Iterator<Item = (&ColdPage, Range<usize>)> {
        let mut remaining = range.end.min(self.cold_size()).saturating_sub(range.start);
        let first = self.cold.front().map_or(0, |page| page.rows.len());
        let (skip, mut offset) = match range.start.checked_sub(first) {
            Some(rest) => (1 + rest / PAGE_ROWS, rest % PAGE_ROWS),
            None => (0, range.start),
        };
        self.cold.iter().skip(skip).map_while(move |page| {
            if remaining == 0 {
                return None;
            }
            let count = remaining.min(page.rows.len() - offset);
            let slice = offset..offset + count;
            remaining -= count;
            offset = 0;
            Some((page, slice))
        })
    }

    fn clip_range(&self, range: Range<u64>) -> Range<usize> {
        let retained = self.retained();
        let end = range.end.clamp(retained.start, retained.end);
        let start = range.start.clamp(retained.start, end);
        // The clipped range is within the number of allocated rows.
        usize::try_from(start - self.base).unwrap_or_default()
            ..usize::try_from(end - self.base).unwrap_or_default()
    }

    fn hot_history(&self) -> usize {
        self.hsize - self.cold_size()
    }

    fn archive(&mut self) {
        let old = self.hot_history().saturating_sub(usize::from(self.rows));
        for _ in 0..old / PAGE_ROWS {
            self.cold.push_back(ColdPage::new(&mut self.lines));
        }
    }

    /// Extract text for the intersection of an absolute range with the
    /// retained rows. Internal and explicitly written spaces are preserved.
    /// A soft-wrapped row joins the next selected row without a newline.
    #[must_use]
    pub fn text(&self, range: Range<u64>) -> String {
        let range = self.clip_range(range);
        let mut text = String::new();
        let mut remaining = range.len();
        let cold = self.cold_size();
        for (page, slice) in self.cold_ranges(range.clone()) {
            remaining -= slice.len();
            page.append_text(slice, remaining != 0, &mut text);
        }
        let hot = range.start.saturating_sub(cold)..range.end.saturating_sub(cold);
        for (row, line) in self.lines.range(hot).enumerate() {
            append_text(
                line.cells.iter().copied(),
                line.extd.iter().map(|ext| ext.text.as_deref()),
                !line.wrapped && row + 1 < remaining,
                &mut text,
            );
        }
        text
    }
}

#[cfg(test)]
mod memory;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_reads_decode_each_intersected_page_once() {
        let mut grid = Grid::new(3, 1, 200);
        for _ in 0..194 {
            assert!(grid.put(0, 0, "界", Style::default()));
            assert!(grid.scroll(0..1, 1));
        }
        assert!(grid.trim(172)); // Evict 22 rows of the first page.
        cold::PAGE_DECODES.set(0);
        let mut lines = grid.lines(50..195);
        assert_eq!(cold::PAGE_DECODES.get(), 0);
        assert_eq!(lines.next().unwrap().used(), 2);
        assert_eq!(cold::PAGE_DECODES.get(), 1);
        assert_eq!(lines.count(), 144);
        assert_eq!(cold::PAGE_DECODES.get(), 3);
        assert_eq!(grid.lines(193..u64::MAX).count(), 2);
        assert_eq!(
            grid.lines(std::ops::Range { start: 22, end: 10 }).count(),
            0
        );
        assert_eq!(grid.lines(u64::MAX..u64::MAX).count(), 0);
        assert_eq!(cold::PAGE_DECODES.get(), 3);
    }
}
