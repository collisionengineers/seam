//! The grid's public behavior, checked independently of its layout.

use std::num::NonZeroU32;

use proptest::prelude::*;
use seam_vt::grid::{Colour, Grid, Style};

const PLAIN: Style = Style {
    attrs: 0,
    fg: Colour::Default,
    bg: Colour::Default,
    ul: Colour::Default,
    link: None,
};

proptest! {
    #[test]
    fn puts_respect_bounds_and_wide_pairs(
        cols in 0..16u16,
        rows in 0..8u16,
        puts in prop::collection::vec(
            (0..10u16, 0..18u16, prop_oneof![
                Just("a"), Just("界"), Just("👩‍💻"), Just("\u{301}"), Just(" "),
            ]), 0..130,
        ),
    ) {
        let mut grid = Grid::new(cols, rows, 2);
        let mut expected = vec![vec![None; usize::from(cols)]; usize::from(rows)];
        for (row, col, glyph) in puts {
            let frame = grid.frame();
            let changed = grid.put(row, col, glyph, PLAIN);
            let end = grid.retained().end;

            if row >= rows || col >= cols || (matches!(glyph, "界" | "👩‍💻") && col + 1 == cols) {
                prop_assert!(!changed);
                prop_assert_eq!(grid.frame(), frame);
            } else if glyph != "\u{301}" {
                // A plain independent per-column model. A wide continuation is
                // represented by an empty string and an unused slot by None.
                let cells = &mut expected[usize::from(row)];
                let start = usize::from(col);
                let width = if matches!(glyph, "界" | "👩‍💻") { 2 } else { 1 };
                for index in start..start + width {
                    if cells[index].as_deref() == Some("") {
                        cells[index - 1] = None;
                    } else if cells.get(index + 1).and_then(Option::as_deref) == Some("") {
                        cells[index + 1] = None;
                    }
                    cells[index] = None;
                }
                cells[start] = Some(String::from(glyph));
                if width == 2 {
                    cells[start + 1] = Some(String::new());
                }
            } else {
                let cells = &mut expected[usize::from(row)];
                let mut col = usize::from(col);
                if cells[col].as_deref() == Some("") {
                    col -= 1;
                }
                if let Some(base) = &mut cells[col] {
                    base.push('\u{301}');
                    prop_assert!(changed);
                } else {
                    prop_assert!(!changed);
                }
            }

            prop_assert_eq!(grid.frame(), frame + u64::from(changed));
            prop_assert_eq!(end, u64::from(rows));
            for (row, cells) in (0..rows).zip(&expected) {
                let line = grid.visible(row).unwrap();
                let used = cells.iter().rposition(Option::is_some).map_or(0, |index| index + 1);
                prop_assert_eq!(usize::from(line.used()), used);
                prop_assert_eq!(line.cells().len(), used);
                prop_assert!(line.used() <= cols);
                for (entry, expected) in line.cells().iter().zip(cells) {
                    prop_assert_eq!(entry.is_continuation(), expected.as_deref() == Some(""));
                }
                let expected: String = cells[..used].iter()
                    .map(|cell| cell.as_deref().unwrap_or(" ")).collect();
                prop_assert_eq!(grid.text(u64::from(row)..u64::from(row) + 1), expected);
            }
            prop_assert!(grid.visible(rows).is_none());
            prop_assert!(grid.line(end).is_none());
        }
    }

    #[test]
    fn history_keeps_latest_rows_at_their_absolute_numbers(
        rows in 1..10u16,
        initial_limit in 0..20usize,
        operations in prop::collection::vec((0..3u8, 0..24usize, 0..=25u8), 1..100),
    ) {
        let mut grid = Grid::new(1, rows, initial_limit);
        let mut all_rows = vec![None; usize::from(rows)];
        let mut limit = initial_limit;
        let mut evicted = 0;
        let mut frame = 0;
        for (op, value, byte) in operations {
            match op {
                0 => {
                    let row = u16::try_from(value % usize::from(rows)).unwrap();
                    let glyph = char::from(b'a' + byte);
                    let index = all_rows.len() - usize::from(rows) + usize::from(row);
                    let expected_changed = all_rows[index] != Some(glyph);
                    all_rows[index] = Some(glyph);
                    prop_assert_eq!(grid.put(row, 0, glyph.encode_utf8(&mut [0; 4]), PLAIN), expected_changed);
                    frame += u64::from(expected_changed);
                }
                1 => {
                    prop_assert_eq!(grid.scroll(0..rows, i32::try_from(value).unwrap()), value != 0);
                    all_rows.extend(std::iter::repeat_n(None, value.min(usize::from(rows))));
                    frame += u64::from(value != 0);
                }
                _ => {
                    prop_assert_eq!(grid.trim(value), value != limit);
                    frame += u64::from(value != limit);
                    limit = value;
                }
            }

            let visible = all_rows.len() - usize::from(rows);
            evicted = evicted.max(visible.saturating_sub(limit));
            let start = u64::try_from(evicted).unwrap();
            let end = u64::try_from(all_rows.len()).unwrap();
            prop_assert_eq!(grid.base(), start);
            prop_assert_eq!(grid.retained(), start..end);
            prop_assert_eq!(grid.frame(), frame);
            prop_assert_eq!(grid.hlimit(), limit);
            prop_assert_eq!(grid.hsize(), visible - evicted);
            prop_assert!(grid.hsize() <= limit);
            if start > 0 {
                prop_assert!(grid.line(start - 1).is_none());
            }
            let expected = all_rows[evicted..].iter()
                .map(|glyph| glyph.map_or_else(String::new, |glyph| glyph.to_string()))
                .collect::<Vec<_>>().join("\n");
            prop_assert_eq!(grid.text(0..u64::MAX), expected);
        }
    }
}

#[test]
fn extensions_are_sorted_and_removed_when_either_half_is_overwritten() {
    let mut grid = Grid::new(6, 1, 0);
    let style = Style {
        fg: Colour::Rgb([12, 34, 56]),
        bg: Colour::Indexed(255),
        ul: Colour::Indexed(4),
        link: NonZeroU32::new(7),
        attrs: 0x1fff,
    };
    assert!(grid.put(0, 4, "界", style));
    assert!(grid.put(0, 1, "👩‍💻", style));
    assert!(!grid.put(0, 1, "👩‍💻", style));
    let line = grid.visible(0).unwrap();
    assert_eq!(line.style(1), style);
    assert_eq!(line.style(2), style);
    assert_eq!(
        line.extended()
            .iter()
            .map(|ext| ext.slot)
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(line.extended()[0].text.as_deref(), Some("👩‍💻"));
    assert_eq!(line.extended()[1].text, None);
    assert_eq!(line.cells()[1].scalar(), Some('👩'));

    let frame = grid.frame();
    assert!(!grid.put(0, 5, "界", PLAIN));
    assert_eq!(grid.frame(), frame);
    assert_eq!(grid.text(0..1), " 👩‍💻 界");

    // The new glyph overlaps the right half of the first and the left half of the second.
    assert!(grid.put(0, 3, "界", style));
    assert!(grid.put(0, 2, "界", PLAIN));
    let line = grid.visible(0).unwrap();
    assert!(line.extended().is_empty());
    assert_eq!(line.used(), 4);
    assert_eq!(grid.text(0..1), "  界");

    // A narrow glyph overwrites a wide base or continuation.
    assert!(grid.put(0, 2, "界", style));
    assert!(grid.put(0, 3, "x", PLAIN));
    assert_eq!(grid.text(0..1), "   x");
    assert!(grid.visible(0).unwrap().extended().is_empty());
    assert!(grid.put(0, 2, "界", style));
    assert!(grid.put(0, 2, "x", PLAIN));
    assert_eq!(grid.text(0..1), "  x");
    assert!(grid.visible(0).unwrap().extended().is_empty());
}

#[test]
fn combining_uses_the_owning_glyph_and_preserves_its_style() {
    let mut grid = Grid::new(4, 1, 0);
    let style = Style {
        fg: Colour::Rgb([1, 2, 3]),
        ..PLAIN
    };
    assert!(!grid.put(0, 0, "\u{301}", style));
    assert!(grid.put(0, 2, "界", style));
    assert!(!grid.put(0, 1, "\u{301}", PLAIN));
    assert!(grid.put(0, 3, "\u{301}", PLAIN));
    assert!(grid.put(0, 2, "\u{302}", PLAIN));
    let line = grid.visible(0).unwrap();
    assert_eq!(line.style(2), style);
    assert_eq!(line.extended()[0].text.as_deref(), Some("界\u{301}\u{302}"));
    assert_eq!(line.extended()[0].slot, 2);
    assert_eq!(line.used(), 4);
    assert!(grid.put(0, 0, " ", PLAIN));
    assert!(grid.put(0, 0, "\u{301}", PLAIN));
    assert_eq!(grid.text(0..1), " \u{301} 界\u{301}\u{302}");
}

#[test]
fn wrap_flags_and_regional_scrolls_move_with_the_rows() {
    let mut grid = Grid::new(2, 4, 4);
    for (row, glyph) in (0..4).zip(["a", "b", "c", "d"]) {
        assert!(grid.put(row, 0, glyph, PLAIN));
    }
    assert!(grid.set_wrapped(1, true));
    let frame = grid.frame();
    assert!(!grid.set_wrapped(1, true));
    assert!(!grid.set_wrapped(4, true));
    assert!(!grid.scroll(1..5, 1));
    assert!(!grid.scroll(1..1, -1));
    assert_eq!(grid.frame(), frame);
    assert_eq!(grid.text(0..4), "a\nbc\nd");

    assert!(grid.scroll(1..3, -1));
    assert_eq!(grid.text(0..4), "a\n\nbd");
    assert!(grid.visible(2).unwrap().wrapped());
    assert!(grid.scroll(1..4, 1));
    assert_eq!(grid.text(0..4), "a\nbd\n");
    assert_eq!(grid.hsize(), 0);
    assert_eq!(grid.base(), 0);
    assert_eq!(grid.frame(), frame + 2);
    assert!(grid.scroll(0..4, i32::MIN));
    assert_eq!(grid.text(0..4), "\n\n\n");
    assert_eq!(grid.hsize(), 0);
}

#[test]
fn cold_pages_preserve_the_grid_across_partial_and_whole_page_trims() {
    use std::borrow::Cow;

    let mut grid = Grid::new(8, 2, 220);
    let mut expected = Vec::new();
    for number in 0..200 {
        let style = Style {
            fg: Colour::Indexed(u8::try_from(number).unwrap()),
            bg: Colour::Rgb([1, 2, 3]),
            ul: Colour::Indexed(16),
            link: NonZeroU32::new(5),
            attrs: 1 << 12,
        };
        let glyph = if number % 2 == 0 {
            "👩‍💻"
        } else {
            "e\u{301}"
        };
        assert!(grid.put(0, 1, glyph, style));
        assert!(grid.put(0, 5, " ", PLAIN));
        if number % 8 == 7 {
            assert!(grid.set_wrapped(0, true));
        }
        expected.push((
            grid.visible(0).unwrap().clone(),
            grid.text(number..number + 1),
        ));
        assert!(grid.scroll(0..2, 1));
    }
    let extract = |from: usize, to: usize| {
        let mut text = String::new();
        for (row, (line, contents)) in expected[from..to].iter().enumerate() {
            text.push_str(contents);
            if row + 1 < to - from && !line.wrapped() {
                text.push('\n');
            }
        }
        text
    };
    assert!(matches!(grid.line(0), Some(Cow::Owned(_))));
    assert!(matches!(grid.line(199), Some(Cow::Borrowed(_))));
    assert_eq!(grid.text(61..196), extract(61, 196));

    for base in [1, 63, 64, 70, 129, 192, 199, 200] {
        assert!(grid.trim(200 - base));
        assert_eq!(grid.hsize(), 200 - base);
        assert_eq!(grid.base(), u64::try_from(base).unwrap());
        assert!(grid.line(grid.base() - 1).is_none());
        for (absolute, (line, _)) in expected.iter().enumerate().skip(base) {
            assert_eq!(
                grid.line(u64::try_from(absolute).unwrap())
                    .unwrap()
                    .as_ref(),
                line
            );
        }
        assert_eq!(grid.text(0..200), extract(base, 200));
    }
}

#[test]
fn packed_fields_round_trip_without_spilling() {
    use seam_vt::grid::CellEntry;

    assert_eq!(size_of::<CellEntry>(), 8);
    let mut grid = Grid::new(1, 1, 0);
    for fg in 0..=255 {
        let style = Style {
            fg: Colour::Indexed(fg),
            bg: Colour::Indexed(255 - fg),
            attrs: u16::from(fg) | 0x1f00,
            ..PLAIN
        };
        assert!(grid.put(0, 0, "𐀀", style));
        let line = grid.visible(0).unwrap();
        assert_eq!(line.style(0), style);
        assert_eq!(line.cells()[0].scalar(), Some('𐀀'));
        assert!(!line.cells()[0].is_extended());
        assert!(line.extended().is_empty());
    }
    assert!(grid.put(0, 0, "x", PLAIN));
    assert_eq!(grid.visible(0).unwrap().style(0), PLAIN);
}

#[test]
fn rejects_controls_and_a_width_changing_suffix_at_the_margin() {
    let mut grid = Grid::new(3, 1, 0);
    assert!(grid.put(0, 2, "❤", PLAIN));
    let frame = grid.frame();
    assert!(!grid.put(0, 2, "\u{fe0f}", PLAIN));
    assert!(!grid.put(0, 0, "\n", PLAIN));
    assert!(!grid.put(0, 0, "", PLAIN));
    assert_eq!(grid.text(0..1), "  ❤");
    assert_eq!(grid.frame(), frame);
    assert!(grid.put(0, 0, "❤", PLAIN));
    assert!(grid.put(0, 0, "\u{fe0f}", PLAIN));
    assert!(grid.visible(0).unwrap().cells()[1].is_continuation());
    assert_eq!(grid.text(0..1), "❤️❤");
}
