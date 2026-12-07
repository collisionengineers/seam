use std::mem::{size_of, size_of_val};

use unicode_width::UnicodeWidthChar;

use super::cold::{ColdPage, ColdRow};
use super::{CellEntry, Colour, ExtCell, Grid, Line, Style};

const COLS: u16 = 80;
const ROWS: u16 = 24;
const HISTORY: usize = 10_000;

fn report(grid: &Grid, workload: &str, expected_used: usize) -> usize {
    assert_eq!(grid.hsize(), HISTORY);
    assert_eq!(grid.retained(), 23..10_047);
    let hot_used: usize = grid.lines.iter().map(|line| usize::from(line.used)).sum();
    let cold_used: usize = grid
        .cold
        .iter()
        .flat_map(|page| &page.rows)
        .map(|row| usize::from(row.used))
        .sum();
    assert_eq!(hot_used + cold_used, expected_used);

    let mut heap = 0;
    let mut extensions = 0;
    let mut text = 0;
    for line in &grid.lines {
        assert!(line.mark.is_none());
        let cluster_bytes: usize = line
            .extd
            .iter()
            .filter_map(|ext| ext.text.as_deref())
            .map(str::len)
            .sum();
        extensions += line.extd.len();
        text += cluster_bytes;
        heap += line.cells.capacity() * size_of::<CellEntry>()
            + line.extd.capacity() * size_of::<ExtCell>()
            + cluster_bytes;
    }
    for page in &grid.cold {
        let (count, bytes) = page.retained_extensions();
        extensions += count;
        text += bytes;
    }

    let hot_slots = grid.lines.capacity();
    let cold_slots: usize = grid.cold.iter().map(|page| page.rows.capacity()).sum();
    let packed: usize = grid.cold.iter().map(|page| page.packed.len()).sum();
    let metadata = size_of_val(grid)
        + hot_slots * size_of::<Line>()
        + cold_slots * size_of::<ColdRow>()
        + grid.cold.capacity() * size_of::<ColdPage>();
    let total = metadata + heap + packed;
    let uncompressed_min = size_of_val(grid)
        + (HISTORY + usize::from(ROWS)) * size_of::<Line>()
        + expected_used * size_of::<CellEntry>()
        + extensions * size_of::<ExtCell>()
        + text;
    println!(
        "{workload}: {expected_used} used cells, {extensions} extensions, {metadata} metadata bytes, {heap} hot payload bytes, {packed} compressed bytes, {total} total bytes (uncompressed floor {uncompressed_min})"
    );
    total
}

struct Random(u32);

impl Random {
    fn next(&mut self) -> [u8; 4] {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0.to_le_bytes()
    }
}

fn fill_dense(cols: u16, style: impl Fn(&mut Random) -> Style) -> Grid {
    let mut grid = Grid::new(COLS, ROWS, HISTORY);
    let mut glyphs = Random(1);
    let mut styles = Random(2);
    for _ in 0..HISTORY + usize::from(ROWS) - 1 {
        for col in 0..cols {
            let ch =
                char::from(b' ' + u8::try_from(u32::from_le_bytes(glyphs.next()) % 95).unwrap());
            grid.put(
                ROWS - 1,
                col,
                ch.encode_utf8(&mut [0; 4]),
                style(&mut styles),
            );
        }
        grid.scroll(0..ROWS, 1);
    }
    grid.put(ROWS - 1, 0, "x", Style::default());
    grid
}

#[test]
fn dense_history_footprint() {
    let grid = fill_dense(COLS, |_| Style::default());
    assert!(report(&grid, "dense ASCII", 801_841) < 4_000_000);
}

#[test]
fn indexed_history_footprint() {
    let grid = fill_dense(COLS, |random| Style {
        fg: Colour::Indexed(random.next()[0]),
        ..Style::default()
    });
    assert!(report(&grid, "varying indexed foreground", 801_841) < 4_000_000);
}

#[test]
fn rgb_foreground_history_footprint() {
    let grid = fill_dense(COLS, |random| {
        let [red, green, blue, _] = random.next();
        Style {
            fg: Colour::Rgb([red, green, blue]),
            ..Style::default()
        }
    });
    assert!(report(&grid, "varying RGB foreground", 801_841) < 4_000_000);
}

#[test]
fn rgb_background_history_footprint() {
    let grid = fill_dense(COLS, |_| Style {
        bg: Colour::Rgb([29, 31, 42]),
        ..Style::default()
    });
    assert!(report(&grid, "constant RGB background", 801_841) < 4_000_000);
}

#[test]
fn half_width_rgb_history_footprint() {
    let grid = fill_dense(COLS / 2, |_| Style {
        fg: Colour::Rgb([245, 91, 90]),
        ..Style::default()
    });
    assert!(report(&grid, "40 columns with constant RGB foreground", 400_921) < 4_000_000);
}

#[test]
fn rgb_both_channels_history_footprint() {
    let grid = fill_dense(COLS, |random| {
        let [fr, fg, fb, _] = random.next();
        let [br, bg, bb, _] = random.next();
        Style {
            fg: Colour::Rgb([fr, fg, fb]),
            bg: Colour::Rgb([br, bg, bb]),
            ..Style::default()
        }
    });
    // Random RGB on both channels consumes six bytes per cell before text.
    assert!(report(&grid, "varying RGB foreground and background", 801_841) < 6_500_000);
}

#[test]
fn shell_history_footprint() {
    // Hand-made shell rows at the grid boundary. Prefixes stand for styles
    // applied by the program, before the parser and Screen are available.
    let fixture = include_str!("../../tests/fixtures/shell-history.txt");
    let mut grid = Grid::new(COLS, ROWS, HISTORY);
    let mut used = 0;
    for (row, line) in fixture.lines().cycle().take(HISTORY).enumerate() {
        let (kind, text) = line.split_once('|').unwrap();
        let style = Style {
            fg: match kind {
                "prompt" => Colour::Rgb([144, 205, 244]),
                "progress" => Colour::Indexed(2),
                "warning" => Colour::Indexed(3),
                "listing" => Colour::Rgb([132, 170, 253]),
                "error" => Colour::Rgb([245, 91, 90]),
                "plain" => Colour::Default,
                _ => panic!("unknown fixture style {kind}"),
            },
            ..Style::default()
        };
        let text = text.replace("{run}", &format!("{row:04}"));
        let mut col = 0;
        for ch in text.chars() {
            let width = u16::try_from(ch.width().unwrap()).unwrap();
            assert!(width > 0 && col + width <= COLS, "{text}");
            assert!(grid.put(ROWS - 1, col, ch.encode_utf8(&mut [0; 4]), style));
            col += width;
        }
        used += usize::from(col);
        grid.scroll(0..ROWS, 1);
    }
    for _ in 1..ROWS {
        grid.scroll(0..ROWS, 1);
    }
    assert_eq!(used, 423_908);
    assert!(report(&grid, "styled shell fixture", 423_908) < 3_000_000);
}
