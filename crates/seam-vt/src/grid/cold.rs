use std::collections::VecDeque;

use lz4_flex::block::{compress, decompress};

use super::{CellEntry, Line};

pub(super) const PAGE_ROWS: usize = 64;

/// Packed cell words compress together. Typed line metadata and the sparse
/// extended entries stay outside the block so trimming can drop them directly.
#[derive(Clone, Debug)]
pub(super) struct ColdPage {
    pub(super) lines: VecDeque<Line>,
    pub(super) packed: Box<[u8]>,
    raw_len: usize,
    first_byte: usize,
}

impl ColdPage {
    pub(super) fn new(rows: impl Iterator<Item = Line>) -> Self {
        let mut raw = Vec::new();
        let lines = rows
            .map(|mut line| {
                for cell in std::mem::take(&mut line.cells) {
                    raw.extend_from_slice(&cell.to_le_bytes());
                }
                line
            })
            .collect();
        Self {
            lines,
            packed: compress(&raw).into_boxed_slice(),
            raw_len: raw.len(),
            first_byte: 0,
        }
    }

    pub(super) fn discard(&mut self, count: usize) {
        for line in self.lines.drain(..count) {
            self.first_byte += packed_len(&line);
        }
    }

    pub(super) fn line(&self, index: usize) -> Option<Line> {
        let mut line = self.lines.get(index)?.clone();
        let raw = self.unpack()?;
        let start = self.byte_offset(index);
        line.cells = cells(raw.get(start..start + packed_len(&line))?).collect();
        Some(line)
    }

    pub(super) fn append_text(
        &self,
        range: std::ops::Range<usize>,
        trailing_newline: bool,
        text: &mut String,
    ) {
        let Some(raw) = self.unpack() else {
            return;
        };
        let mut start = self.byte_offset(range.start);
        let count = range.len();
        for (index, line) in self.lines.range(range).enumerate() {
            let end = start + packed_len(line);
            let Some(bytes) = raw.get(start..end) else {
                return;
            };
            line.append_text(cells(bytes), index + 1 < count || trailing_newline, text);
            start = end;
        }
    }

    fn unpack(&self) -> Option<Vec<u8>> {
        let raw = decompress(&self.packed, self.raw_len).ok()?;
        (raw.len() == self.raw_len).then_some(raw)
    }

    fn byte_offset(&self, index: usize) -> usize {
        self.first_byte + self.lines.range(..index).map(packed_len).sum::<usize>()
    }
}

fn packed_len(line: &Line) -> usize {
    usize::from(line.used) * size_of::<CellEntry>()
}

fn cells(bytes: &[u8]) -> impl Iterator<Item = CellEntry> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .copied()
        .map(CellEntry::from_le_bytes)
}
