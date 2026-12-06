use std::mem::{size_of, size_of_val};
use std::process::Command;

use super::cold::ColdPage;
use super::{CellEntry, ExtCell, Grid, Line, Style};

const COLS: u16 = 80;
const ROWS: u16 = 24;
const HISTORY: usize = 10_000;

impl Line {
    fn heap_bytes(&self) -> usize {
        assert!(self.mark.is_none());
        self.cells.capacity() * size_of::<CellEntry>()
            + self.extd.capacity() * size_of::<ExtCell>()
            + self
                .extd
                .iter()
                .filter_map(|ext| ext.text.as_deref())
                .map(str::len)
                .sum::<usize>()
    }
}

fn report(grid: &Grid, workload: &str, expected_used: usize) -> usize {
    assert_eq!(grid.hsize(), HISTORY);
    assert_eq!(grid.retained(), 23..10_047);
    let lines = grid
        .lines
        .iter()
        .chain(grid.cold.iter().flat_map(|page| &page.lines));
    let used = lines
        .clone()
        .map(|line| usize::from(line.used))
        .sum::<usize>();
    assert_eq!(used, expected_used);
    let heap = lines.map(Line::heap_bytes).sum::<usize>();
    let row_slots = grid.lines.capacity()
        + grid
            .cold
            .iter()
            .map(|page| page.lines.capacity())
            .sum::<usize>();
    let packed = grid
        .cold
        .iter()
        .map(|page| page.packed.len())
        .sum::<usize>();
    let total = size_of_val(grid)
        + row_slots * size_of::<Line>()
        + grid.cold.capacity() * size_of::<ColdPage>()
        + heap
        + packed;
    println!(
        "{workload}: {used} occupied cells, {row_slots} row slots × {} bytes, {heap} unpacked payload bytes, {packed} compressed bytes, {total} total bytes",
        size_of::<Line>()
    );
    total
}

#[test]
fn dense_history_footprint() {
    let mut grid = Grid::new(COLS, ROWS, HISTORY);
    let mut random = 1u32;
    for _ in 0..HISTORY + usize::from(ROWS) - 1 {
        for col in 0..COLS {
            // A reproducible full row of printable ASCII with no repeated fill.
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            let ch = char::from(b' ' + u8::try_from(random % 95).unwrap());
            grid.put(ROWS - 1, col, ch.encode_utf8(&mut [0; 4]), Style::default());
        }
        grid.scroll(0..ROWS, 1);
    }
    grid.put(ROWS - 1, 0, "x", Style::default());
    assert!(report(&grid, "dense ASCII", 801_841) < 4_000_000);
}

#[test]
#[ignore = "requires the base commit in a clone with Git history"]
fn shell_history_footprint() {
    // Actual shell output, without ANSI escapes or terminal control codes.
    // GitHub's default checkout is shallow, so this measurement is opt-in.
    let output = Command::new("git")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["grep", "-n", "--no-color", "^", "8409f3f", "--", "plans"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let raw = String::from_utf8(output.stdout).unwrap();
    let mut grid = Grid::new(COLS, ROWS, HISTORY);
    let mut physical = 0;
    'output: for line in raw.lines() {
        let mut col = 0;
        for ch in line.chars() {
            use unicode_width::UnicodeWidthChar;
            let Some(width) = ch.width() else {
                continue;
            };
            let width = u16::try_from(width).unwrap();
            if col + width > COLS {
                grid.scroll(0..ROWS, 1);
                physical += 1;
                if physical == HISTORY {
                    break 'output;
                }
                col = 0;
            }
            if width == 0 && col == 0 {
                continue;
            }
            let target = if width == 0 { col - 1 } else { col };
            grid.put(
                ROWS - 1,
                target,
                ch.encode_utf8(&mut [0; 4]),
                Style::default(),
            );
            col += width;
        }
        grid.scroll(0..ROWS, 1);
        physical += 1;
        if physical == HISTORY {
            break;
        }
    }
    assert_eq!(physical, HISTORY);
    for _ in 1..ROWS {
        grid.scroll(0..ROWS, 1);
    }
    assert!(report(&grid, "git grep", 674_133) < 4_000_000);
}
