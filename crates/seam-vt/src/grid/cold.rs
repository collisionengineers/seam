use std::collections::VecDeque;
use std::num::NonZeroU32;
use std::ops::{Add, Range};
use std::time::Instant;

use lz4_flex::block::{compress, decompress};

use super::line::append_text;
use super::{CellEntry, Colour, ExtCell, Line, Mark};

pub(super) const PAGE_ROWS: usize = 64;

const CELL_BYTES: usize = size_of::<CellEntry>();
const EXT_BYTES: usize = 17;
const TEXT_LEN_BYTE: usize = EXT_BYTES - 1;

#[derive(Clone, Copy, Debug, Default)]
struct RowSizes {
    cells: usize,
    extensions: usize,
    text: usize,
}

impl RowSizes {
    fn raw_len(self) -> usize {
        self.cells * CELL_BYTES + self.extensions * EXT_BYTES + self.text
    }
}

impl Add for RowSizes {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            cells: self.cells + other.cells,
            extensions: self.extensions + other.extensions,
            text: self.text + other.text,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ColdRow {
    pub(super) used: u16,
    extensions: u16,
    text_bytes: usize,
    wrapped: bool,
    annotation: Option<Box<RowAnnotation>>,
}

#[derive(Clone, Debug)]
struct RowAnnotation {
    time: Option<Instant>,
    mark: Option<Box<Mark>>,
}

impl ColdRow {
    fn sizes(&self) -> RowSizes {
        RowSizes {
            cells: usize::from(self.used),
            extensions: usize::from(self.extensions),
            text: self.text_bytes,
        }
    }

    fn restore(&self, payload: &Payload<'_>, start: RowSizes) -> Line {
        let end = start + self.sizes();
        let cells: Vec<_> = payload.cells(start.cells..end.cells).collect();
        let slots = (0..self.used)
            .zip(&cells)
            .filter_map(|(slot, cell)| cell.is_extended().then_some(slot));
        let texts = payload.texts(start.extensions..end.extensions, start.text);
        let extd = slots
            .zip(start.extensions..end.extensions)
            .zip(texts)
            .map(|((slot, index), text)| payload.extension(slot, index, text))
            .collect();
        Line {
            cells,
            extd,
            used: self.used,
            wrapped: self.wrapped,
            time: self.annotation.as_deref().and_then(|row| row.time),
            mark: self.annotation.as_deref().and_then(|row| row.mark.clone()),
        }
    }
}

/// Cell words and fixed extension fields are split into byte planes so LZ4
/// sees repeated attributes and channels even when glyphs and colours vary.
/// The extension slots are implicit in the cell flags. Cluster bytes follow.
#[derive(Clone, Debug)]
pub(super) struct ColdPage {
    pub(super) rows: VecDeque<ColdRow>,
    pub(super) packed: Box<[u8]>,
    sizes: RowSizes,
    first: RowSizes,
}

impl ColdPage {
    pub(super) fn new(hot: &mut VecDeque<Line>) -> Self {
        let mut rows: VecDeque<_> = hot
            .range(..PAGE_ROWS)
            .map(|line| ColdRow {
                used: line.used,
                // There is at most one extension per used column.
                extensions: u16::try_from(line.extd.len()).unwrap_or(line.used),
                text_bytes: line
                    .extd
                    .iter()
                    .filter_map(|ext| ext.text.as_deref())
                    .map(str::len)
                    .sum(),
                wrapped: line.wrapped,
                annotation: None,
            })
            .collect();
        let sizes = rows
            .iter()
            .map(ColdRow::sizes)
            .fold(RowSizes::default(), RowSizes::add);
        let mut raw = vec![0; sizes.raw_len()];
        let (cells, rest) = raw.split_at_mut(sizes.cells * CELL_BYTES);
        let (extensions, text) = rest.split_at_mut(sizes.extensions * EXT_BYTES);
        let mut offset = RowSizes::default();
        for (row, line) in rows.iter_mut().zip(hot.drain(..PAGE_ROWS)) {
            row.annotation = (line.time.is_some() || line.mark.is_some()).then(|| {
                Box::new(RowAnnotation {
                    time: line.time,
                    mark: line.mark,
                })
            });
            for (index, cell) in (offset.cells..).zip(line.cells) {
                write_word(cells, sizes.cells, index, cell.to_le_bytes());
            }
            for (index, ext) in (offset.extensions..).zip(line.extd) {
                let cluster = ext.text.as_deref().unwrap_or_default().as_bytes();
                text[offset.text..offset.text + cluster.len()].copy_from_slice(cluster);
                offset.text += cluster.len();
                write_word(
                    extensions,
                    sizes.extensions,
                    index,
                    extension_bytes(&ext, cluster.len()),
                );
            }
            offset.cells += usize::from(row.used);
            offset.extensions += usize::from(row.extensions);
        }
        Self {
            rows,
            packed: compress(&raw).into_boxed_slice(),
            sizes,
            first: RowSizes::default(),
        }
    }

    pub(super) fn discard(&mut self, count: usize) {
        for row in self.rows.drain(..count) {
            self.first = self.first + row.sizes();
        }
    }

    #[cfg(test)]
    pub(super) fn retained_extensions(&self) -> (usize, usize) {
        let sizes = self.rows.iter().fold(RowSizes::default(), |sizes, row| {
            assert!(row.annotation.is_none());
            sizes + row.sizes()
        });
        (sizes.extensions, sizes.text)
    }

    pub(super) fn lines(&self, range: Range<usize>) -> impl Iterator<Item = Line> + '_ {
        let raw = self.unpack();
        self.offsets(range).map_while(move |(row, offset)| {
            Some(row.restore(&self.payload(raw.as_deref()?), offset))
        })
    }

    pub(super) fn append_text(
        &self,
        range: Range<usize>,
        trailing_newline: bool,
        text: &mut String,
    ) {
        let Some(raw) = self.unpack() else {
            return;
        };
        let payload = self.payload(&raw);
        let count = range.len();
        for (index, (row, start)) in self.offsets(range).enumerate() {
            let end = start + row.sizes();
            append_text(
                payload.cells(start.cells..end.cells),
                payload.texts(start.extensions..end.extensions, start.text),
                !row.wrapped && (index + 1 < count || trailing_newline),
                text,
            );
        }
    }

    fn offsets(&self, range: Range<usize>) -> impl Iterator<Item = (&ColdRow, RowSizes)> {
        let first = self
            .rows
            .range(..range.start)
            .map(ColdRow::sizes)
            .fold(self.first, RowSizes::add);
        self.rows.range(range).scan(first, |offset, row| {
            let start = *offset;
            *offset = start + row.sizes();
            Some((row, start))
        })
    }

    fn unpack(&self) -> Option<Vec<u8>> {
        #[cfg(test)]
        PAGE_DECODES.set(PAGE_DECODES.get() + 1);
        let raw_len = self.sizes.raw_len();
        let raw = decompress(&self.packed, raw_len).ok()?;
        (raw.len() == raw_len).then_some(raw)
    }

    fn payload<'a>(&self, raw: &'a [u8]) -> Payload<'a> {
        let (cells, rest) = raw.split_at(self.sizes.cells * CELL_BYTES);
        let (extensions, text) = rest.split_at(self.sizes.extensions * EXT_BYTES);
        Payload {
            cells,
            extensions,
            text,
            sizes: self.sizes,
        }
    }
}

struct Payload<'a> {
    cells: &'a [u8],
    extensions: &'a [u8],
    text: &'a [u8],
    sizes: RowSizes,
}

impl<'a> Payload<'a> {
    fn cells(&self, range: Range<usize>) -> impl Iterator<Item = CellEntry> {
        range.map(|index| CellEntry::from_le_bytes(read_word(self.cells, self.sizes.cells, index)))
    }

    fn texts(
        &self,
        range: Range<usize>,
        mut offset: usize,
    ) -> impl Iterator<Item = Option<&'a str>> {
        range.map(move |index| {
            let len = usize::from(self.extensions[TEXT_LEN_BYTE * self.sizes.extensions + index]);
            let bytes = &self.text[offset..offset + len];
            offset += len;
            (!bytes.is_empty())
                .then(|| str::from_utf8(bytes).ok())
                .flatten()
        })
    }

    fn extension(&self, slot: u16, index: usize, text: Option<&str>) -> ExtCell {
        let bytes: [u8; EXT_BYTES] = read_word(self.extensions, self.sizes.extensions, index);
        let (fg, rest) = bytes.split_at(4);
        let (bg, rest) = rest.split_at(4);
        let (ul, rest) = rest.split_at(4);
        let link = u32::from_le_bytes(rest.first_chunk().copied().unwrap_or_default());
        ExtCell {
            slot,
            fg: decode_colour(fg),
            bg: decode_colour(bg),
            ul: decode_colour(ul),
            link: NonZeroU32::new(link),
            text: text.map(Box::from),
        }
    }
}

fn write_word<const N: usize>(planes: &mut [u8], stride: usize, index: usize, word: [u8; N]) {
    for (plane, byte) in word.into_iter().enumerate() {
        planes[plane * stride + index] = byte;
    }
}

fn read_word<const N: usize>(planes: &[u8], stride: usize, index: usize) -> [u8; N] {
    std::array::from_fn(|plane| planes[plane * stride + index])
}

fn extension_bytes(ext: &ExtCell, text_len: usize) -> [u8; EXT_BYTES] {
    let mut bytes = [0; EXT_BYTES];
    bytes[..4].copy_from_slice(&encode_colour(ext.fg));
    bytes[4..8].copy_from_slice(&encode_colour(ext.bg));
    bytes[8..12].copy_from_slice(&encode_colour(ext.ul));
    bytes[12..TEXT_LEN_BYTE].copy_from_slice(&ext.link.map_or(0, NonZeroU32::get).to_le_bytes());
    // The grid caps cluster text at 31 bytes.
    bytes[TEXT_LEN_BYTE] = u8::try_from(text_len).unwrap_or_default();
    bytes
}

fn encode_colour(colour: Colour) -> [u8; 4] {
    match colour {
        Colour::Default => [0, 0, 0, 0],
        Colour::Indexed(index) => [1, index, 0, 0],
        Colour::Rgb([red, green, blue]) => [2, red, green, blue],
    }
}

fn decode_colour(bytes: &[u8]) -> Colour {
    match bytes {
        [1, index, ..] => Colour::Indexed(*index),
        [2, red, green, blue] => Colour::Rgb([*red, *green, *blue]),
        _ => Colour::Default,
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static PAGE_DECODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{MarkKind, Style};

    #[test]
    fn mixed_page_uses_compact_rows_and_keeps_offsets_after_trim() {
        let style = Style {
            fg: Colour::Rgb([1, 2, 3]),
            ..Style::default()
        };
        let mut first = Line::default();
        assert!(first.put(0, 4, 1, 'e', "e\u{301}", style));
        let now = Instant::now();
        let mut second = Line {
            time: Some(now),
            mark: Some(Box::new(Mark {
                line: 1,
                col: 1,
                kind: MarkKind::PromptStart,
                t: now,
                offset: 9,
                cmd: None,
                cwd: None,
                extra: Vec::new(),
            })),
            ..Line::default()
        };
        assert!(second.put(1, 4, 2, '界', "界", style));

        let mut lines = VecDeque::from(vec![Line::default(); PAGE_ROWS]);
        lines[0] = first;
        lines[1] = second.clone();
        let mut page = ColdPage::new(&mut lines);
        assert!(lines.is_empty());
        assert!(size_of::<ColdRow>() < size_of::<Line>());
        let raw = page.unpack().unwrap();
        assert_eq!(raw.len(), 4 * CELL_BYTES + 2 * EXT_BYTES + "e\u{301}".len());

        page.discard(1);
        assert_eq!(page.unpack().unwrap(), raw);
        assert_eq!(
            page.lines(0..2).collect::<Vec<_>>(),
            [second, Line::default()]
        );
    }
}
