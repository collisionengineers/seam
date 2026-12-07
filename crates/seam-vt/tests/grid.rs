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
                    let fits = base.len() + '\u{301}'.len_utf8() <= 31;
                    if fits {
                        base.push('\u{301}');
                    }
                    prop_assert_eq!(changed, fits);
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
        if number % 8 == 6 {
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
fn rejects_controls_and_width_changing_suffixes() {
    let mut grid = Grid::new(3, 1, 0);
    assert!(grid.put(0, 2, "❤", PLAIN));
    let frame = grid.frame();
    assert!(!grid.put(0, 2, "\u{fe0f}", PLAIN));
    assert!(!grid.put(0, 0, "\n", PLAIN));
    assert!(!grid.put(0, 0, "", PLAIN));
    assert_eq!(grid.text(0..1), "  ❤");
    assert_eq!(grid.frame(), frame);
    assert!(grid.put(0, 0, "❤", PLAIN));
    assert!(!grid.put(0, 0, "\u{fe0f}", PLAIN));
    assert_eq!(grid.text(0..1), "❤ ❤");
    // A complete wide cluster still fits as a single write.
    assert!(grid.put(0, 0, "❤️", PLAIN));
    assert!(grid.visible(0).unwrap().cells()[1].is_continuation());
    assert_eq!(grid.text(0..1), "❤️❤");
}

#[test]
fn combining_marks_stop_at_the_cell_limit() {
    use std::time::{Duration, Instant};

    let mut grid = Grid::new(80, 1, 0);
    let mark = "\u{301}";
    assert!(grid.put(0, 0, "e", PLAIN));
    let start = Instant::now();
    for n in 0..60_000 {
        assert_eq!(grid.put(0, 0, mark, PLAIN), n < 15);
    }
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(grid.frame(), 16);
    let expected = format!("e{}", mark.repeat(15));
    assert_eq!(grid.text(0..1), expected);
    assert_eq!(
        grid.visible(0).unwrap().extended()[0].text.as_deref(),
        Some(expected.as_str())
    );
}

#[test]
fn put_drops_overlong_clusters_and_suffixes() {
    use std::time::{Duration, Instant};

    let mut grid = Grid::new(2, 1, 0);
    let marks = "\u{301}".repeat(2_000_000);
    let cluster = format!("e{marks}");
    let at_cap = format!("e{}", "\u{301}".repeat(15));
    assert!(grid.put(0, 0, &at_cap, PLAIN));
    let frame = grid.frame();
    let start = Instant::now();
    assert!(!grid.put(0, 0, &cluster, PLAIN));
    assert!(!grid.put(0, 0, &marks, PLAIN));
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(grid.frame(), frame);
    assert_eq!(grid.text(0..1), at_cap);
}

#[test]
fn width_changing_suffix_preserves_a_neighbour() {
    let mut grid = Grid::new(4, 1, 0);
    assert!(grid.put(0, 0, "❤", PLAIN));
    assert!(grid.put(0, 1, "x", PLAIN));
    let frame = grid.frame();
    assert!(!grid.put(0, 0, "\u{fe0f}", PLAIN));
    assert_eq!(grid.text(0..1), "❤x");
    assert_eq!(grid.frame(), frame);
}

#[test]
fn spilled_style_masks_attributes_before_comparing() {
    let mut grid = Grid::new(1, 1, 0);
    let style = Style {
        fg: Colour::Rgb([1, 2, 3]),
        attrs: u16::MAX,
        ..PLAIN
    };
    assert!(grid.put(0, 0, "a", style));
    assert_eq!(grid.visible(0).unwrap().style(0).attrs, 0x1fff);
    let frame = grid.frame();
    assert!(!grid.put(0, 0, "a", style));
    assert_eq!(grid.frame(), frame);
}

#[test]
fn history_keeps_newlines_at_page_seams() {
    let mut grid = Grid::new(2, 2, 500);
    let mut expected = Vec::new();
    for byte in (b'a'..=b'z').cycle().take(200) {
        let glyph = char::from(byte).to_string();
        assert!(grid.put(0, 0, &glyph, PLAIN));
        expected.push(glyph);
        assert!(grid.scroll(0..2, 1));
    }
    assert_eq!(grid.text(0..200), expected.join("\n"));
}

#[test]
fn history_archives_at_a_full_64_row_chunk_past_the_hot_screenful() {
    use std::borrow::Cow;

    let mut grid = Grid::new(2, 3, 500);
    for _ in 0..66 {
        assert!(grid.scroll(0..3, 1));
    }
    assert!(matches!(grid.line(0), Some(Cow::Borrowed(_))));
    assert!(grid.scroll(0..3, 1));
    assert!(matches!(grid.line(63), Some(Cow::Owned(_))));
    assert!(matches!(grid.line(64), Some(Cow::Borrowed(_))));
    assert_eq!(grid.text(63..66), "\n\n");
    assert_eq!(grid.lines(63..66).collect::<Vec<_>>().len(), 3);
    assert!(grid.trim(62));
    assert_eq!(grid.base(), 5);
    assert!(grid.line(4).is_none());
    assert_eq!(grid.text(0..68).matches('\n').count(), 62);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn cold_history_matches_saved_rows_and_ranges(
        rows in 2..5u16,
        seeds in prop::collection::vec(any::<u8>(), 1..20),
        operations in prop::collection::vec((any::<bool>(), any::<u8>(), 0..300usize), 10..45),
    ) {
        use std::borrow::Cow;
        use seam_vt::grid::Line;

        let mut grid = Grid::new(8, rows, 400);
        let mut limit = 400;
        let mut base = 0;
        let mut history = std::collections::VecDeque::new();
        let mut frame = 0;
        let blank = (Line::default(), String::new());
        let warmup = seeds.iter().copied().cycle().take(196).map(|seed| (false, seed, 1));
        let regrow = [(true, 0, 180), (true, 0, 400)].into_iter()
            .chain(seeds.iter().copied().cycle().take(70).map(|seed| (false, seed, 1)));
        for (step, (trim, seed, value)) in warmup.chain(regrow).chain(operations).enumerate() {
            if trim {
                prop_assert_eq!(grid.trim(value), value != limit);
                frame += u64::from(value != limit);
                limit = value;
            } else {
                let glyph = ["界", "e\u{301}", "👩‍💻", " ", "❤"][usize::from(seed) % 5];
                let style = Style {
                    fg: Colour::Rgb([seed, 11, 22]),
                    bg: Colour::Indexed(seed),
                    ul: Colour::Rgb([33, seed, 44]),
                    link: NonZeroU32::new(u32::from(seed)),
                    attrs: u16::from(seed),
                };
                let wrapped = seed % 5 == 0;
                prop_assert!(grid.put(0, 1, glyph, style));
                prop_assert_eq!(grid.set_wrapped(0, wrapped), wrapped);
                let line = grid.visible(0).unwrap();
                prop_assert_eq!(line.style(1), style);
                prop_assert_eq!(line.wrapped(), wrapped);
                prop_assert!(line.used() <= grid.cols());
                history.push_back((line.clone(), format!(" {glyph}")));
                let shift = u16::try_from(value).unwrap().clamp(1, rows);
                history.extend(std::iter::repeat_n(blank.clone(), usize::from(shift - 1)));
                prop_assert!(grid.scroll(0..rows, i32::from(shift)));
                frame += 2 + u64::from(wrapped);
            }

            let discarded = history.len().saturating_sub(limit);
            history.drain(..discarded);
            base += u64::try_from(discarded).unwrap();
            let end = base + u64::try_from(history.len()).unwrap() + u64::from(rows);
            prop_assert_eq!(grid.base(), base);
            prop_assert_eq!(grid.hsize(), history.len());
            prop_assert_eq!(grid.hlimit(), limit);
            prop_assert_eq!(grid.retained(), base..end);
            prop_assert_eq!(grid.frame(), frame);
            if step == 195 || step == 267 {
                let cold = grid.line(base);
                prop_assert!(matches!(cold, Some(Cow::Owned(_))));
                let cold = cold.unwrap();
                prop_assert_eq!(cold.as_ref(), &history[0].0);
            }
            if step < 195 {
                continue;
            }

            let expected: Vec<_> = history.iter().chain(std::iter::repeat_n(&blank, usize::from(rows))).collect();
            let actual: Vec<_> = grid.lines(0..u64::MAX).collect();
            prop_assert!(actual.iter().map(Cow::as_ref).eq(expected.iter().map(|entry| &entry.0)));
            let span = u64::from(seed) * 2 + 1;
            let from = base.saturating_sub(4) + u64::try_from(value).unwrap() / 2;
            for range in [0..u64::MAX, from..from + span] {
                let start = usize::try_from(range.start.clamp(base, end) - base).unwrap();
                let stop = usize::try_from(range.end.clamp(base, end) - base).unwrap();
                let slice = &expected[start..stop];
                let mut text = String::new();
                for (index, (line, contents)) in slice.iter().enumerate() {
                    text.push_str(contents);
                    if index + 1 < slice.len() && !line.wrapped() {
                        text.push('\n');
                    }
                }
                prop_assert_eq!(grid.text(range.clone()), text);
                prop_assert!(grid.lines(range).map(Cow::into_owned).eq(slice.iter().map(|entry| entry.0.clone())));
            }
        }
    }
}
