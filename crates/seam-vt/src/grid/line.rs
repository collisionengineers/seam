use std::path::PathBuf;
use std::time::Instant;

use unicode_width::UnicodeWidthStr;

use super::{CellEntry, ExtCell, MAX_CLUSTER_BYTES, Style};

/// A shell integration mark stored with a grid line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Absolute line number at the time of the mark.
    pub line: u64,
    /// Column at the time of the mark.
    pub col: u16,
    /// Kind of shell boundary.
    pub kind: MarkKind,
    /// Time supplied by the caller.
    pub t: Instant,
    /// Raw byte offset.
    pub offset: u64,
    /// Command text, when the shell reported it.
    pub cmd: Option<String>,
    /// Working directory, when the shell reported it.
    pub cwd: Option<PathBuf>,
    /// Additional key-value pairs reported by the shell.
    pub extra: Vec<(String, String)>,
}

/// The boundary a shell reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// Start of the prompt.
    PromptStart,
    /// End of the prompt.
    PromptEnd,
    /// Start of the command's output.
    CommandStart,
    /// End of the command's output.
    CommandEnd {
        /// The exit status, if present.
        exit: Option<i32>,
    },
}

/// A physical grid row. The unwritten tail is implicit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub(super) cells: Vec<CellEntry>,
    pub(super) extd: Vec<ExtCell>,
    pub(super) used: u16,
    pub(super) wrapped: bool,
    pub(super) time: Option<Instant>,
    pub(super) mark: Option<Box<Mark>>,
}

impl Line {
    /// Columns through the last occupied slot, including wide continuations.
    #[must_use]
    pub const fn used(&self) -> u16 {
        self.used
    }

    /// Whether the terminal soft-wrapped into the next row.
    #[must_use]
    pub const fn wrapped(&self) -> bool {
        self.wrapped
    }

    /// The timestamp supplied by the caller, when present.
    #[must_use]
    pub const fn time(&self) -> Option<Instant> {
        self.time
    }

    /// The stored shell mark, when present.
    #[must_use]
    pub fn mark(&self) -> Option<&Mark> {
        self.mark.as_deref()
    }

    /// The stored prefix including internal blanks and wide continuations.
    /// The implicit tail consists of default blanks.
    #[must_use]
    pub fn cells(&self) -> &[CellEntry] {
        &self.cells
    }

    /// Extended entries in ascending column order.
    #[must_use]
    pub fn extended(&self) -> &[ExtCell] {
        &self.extd
    }

    /// Resolved style of an occupied slot. A continuation uses its base's
    /// style. Unwritten cells use the default style.
    #[must_use]
    pub fn style(&self, col: u16) -> Style {
        let col = self.anchor(col);
        let mut style = self.entry(col).inline_style();
        if let Some(ext) = self.extension(col) {
            style.fg = ext.fg;
            style.bg = ext.bg;
            style.ul = ext.ul;
            style.link = ext.link;
        }
        style
    }

    pub(super) fn entry(&self, col: u16) -> CellEntry {
        self.cells
            .get(usize::from(col))
            .copied()
            .unwrap_or(CellEntry::BLANK)
    }

    fn extension(&self, col: u16) -> Option<&ExtCell> {
        if !self.entry(col).is_extended() {
            return None;
        }
        let index = self.extd.binary_search_by_key(&col, |ext| ext.slot).ok()?;
        self.extd.get(index)
    }

    fn anchor(&self, col: u16) -> u16 {
        if self.entry(col).is_continuation() {
            col.saturating_sub(1)
        } else {
            col
        }
    }

    fn clear_glyph(&mut self, col: u16) {
        let anchor = self.anchor(col);
        let base = self.entry(anchor);
        if base.is_extended()
            && let Ok(index) = self.extd.binary_search_by_key(&anchor, |ext| ext.slot)
        {
            self.extd.remove(index);
        }
        if let Some(entry) = self.cells.get_mut(usize::from(anchor)) {
            *entry = CellEntry::BLANK;
        }
        if let Some(next) = self.cells.get_mut(usize::from(anchor) + 1)
            && next.is_continuation()
        {
            *next = CellEntry::BLANK;
        }
    }

    pub(super) fn combine(&mut self, col: u16, cols: u16, suffix: &str) -> bool {
        let anchor = self.anchor(col);
        let base = self.entry(anchor);
        if base == CellEntry::BLANK {
            return false;
        }
        let Some(scalar) = base.scalar() else {
            return false;
        };
        let mut scalar_bytes = [0; 4];
        let cluster = self.extension(anchor).and_then(|ext| ext.text.as_deref());
        let original = cluster.unwrap_or_else(|| scalar.encode_utf8(&mut scalar_bytes));
        let len = original.len() + suffix.len();
        if len > MAX_CLUSTER_BYTES {
            return false;
        }
        let mut text = String::with_capacity(len);
        text.push_str(original);
        text.push_str(suffix);
        let width = 1 + u16::from(self.entry(anchor + 1).is_continuation());
        if text.width() != usize::from(width) {
            return false;
        }
        self.put(anchor, cols, width, scalar, &text, self.style(anchor))
    }

    pub(super) fn put(
        &mut self,
        col: u16,
        cols: u16,
        width: u16,
        scalar: char,
        text: &str,
        style: Style,
    ) -> bool {
        let cluster = text.len() > scalar.len_utf8();
        let extended = ExtCell::required(style, cluster);
        let entry = CellEntry::new(scalar, style, extended);
        let wide = width == 2;
        if self.entry(col) == entry
            && self.entry(col + 1).is_continuation() == wide
            && (!extended
                || (self.style(col) == style
                    && self.extension(col).and_then(|ext| ext.text.as_deref())
                        == cluster.then_some(text)))
        {
            return false;
        }

        self.clear_glyph(col);
        if wide {
            self.clear_glyph(col + 1);
        }

        let end = col + width;
        let len = usize::from(end);
        if len > self.cells.capacity() {
            let capacity = (self.cells.capacity() * 2).max(len).max(4);
            self.cells
                .reserve_exact(capacity.min(usize::from(cols)) - self.cells.len());
        }
        if len > self.cells.len() {
            self.cells.resize(len, CellEntry::BLANK);
        }
        self.cells[usize::from(col)] = entry;
        if wide {
            self.cells[usize::from(col) + 1] = CellEntry::CONTINUATION;
        }
        if extended {
            if self.extd.len() == self.extd.capacity() {
                let capacity = (self.extd.capacity() * 2).max(4).min(usize::from(cols));
                self.extd.reserve_exact(capacity - self.extd.len());
            }
            let index = self.extd.partition_point(|ext| ext.slot < col);
            let cluster = cluster.then(|| Box::<str>::from(text));
            self.extd.insert(index, ExtCell::new(col, style, cluster));
        }

        while self.cells.last() == Some(&CellEntry::BLANK) {
            self.cells.pop();
        }
        self.used = if len == self.cells.len() {
            end
        } else {
            // The old prefix and the new glyph both fit in the u16 width.
            u16::try_from(self.cells.len()).unwrap_or(cols)
        };
        true
    }
}

pub(super) fn append_text<'a>(
    cells: impl Iterator<Item = CellEntry>,
    mut clusters: impl Iterator<Item = Option<&'a str>>,
    newline: bool,
    text: &mut String,
) {
    for entry in cells {
        let Some(scalar) = entry.scalar() else {
            continue;
        };
        if entry.is_extended()
            && let Some(cluster) = clusters.next().flatten()
        {
            text.push_str(cluster);
        } else {
            text.push(scalar);
        }
    }
    if newline {
        text.push('\n');
    }
}
