//! The seventeen named recordings parse without panic, in one call and in
//! pieces of any size with the parser saved and restored in between; the
//! actions are the same both ways, save where a cluster is cut by the end of
//! a piece, and every cap holds.
//!
//! The recordings are synthetic (`support/recordings.rs` says how they are
//! made and what they stand in for): the real tmux bench recordings arrive
//! with package 12/M14 and replay through this same test once they are in
//! `tests/corpus/term/`.

mod support;

use std::time::Instant;

use support::recordings::CASES;
use support::{Owned, Random, merged, parse, parse_in_pieces};
use unicode_segmentation::UnicodeSegmentation;

use seam_vt::parser::{Action, Parser, Sink};

/// Counts what a recording reached.
#[derive(Debug, Default)]
struct Reached {
    prints: usize,
    executes: usize,
    escs: usize,
    csis: usize,
    oscs: usize,
    dcss: usize,
    apcs: usize,
    renames: usize,
    subparams: usize,
    intermediates: usize,
    bel_ended: usize,
    multibyte: usize,
}

impl Sink for Reached {
    fn action(&mut self, action: Action<'_>) {
        match action {
            Action::Print(text) => {
                self.prints += 1;
                assert_eq!(
                    text.graphemes(true).count(),
                    1,
                    "{text:?} is not one cluster"
                );
                if !text.is_ascii() {
                    self.multibyte += 1;
                }
            }
            Action::Execute(_) => self.executes += 1,
            Action::Esc { intermediates, .. } => {
                self.escs += 1;
                self.intermediates += usize::from(!intermediates.is_empty());
            }
            Action::Csi {
                params,
                intermediates,
                ..
            } => {
                self.csis += 1;
                self.intermediates += usize::from(!intermediates.is_empty());
                self.subparams += usize::from(params.iter().any(|param| param.len() > 1));
            }
            Action::Osc { text: _, end } => {
                self.oscs += 1;
                self.bel_ended += usize::from(end == seam_vt::parser::End::Bel);
            }
            Action::Dcs { .. } => self.dcss += 1,
            Action::Apc { .. } => self.apcs += 1,
            Action::Rename { .. } => self.renames += 1,
            Action::Dropped { .. } => {}
        }
    }
}

impl Reached {
    /// The kinds of sequence the recording of `program` must have reached.
    fn missing(&self, program: &str) -> Vec<&'static str> {
        let mut missing = Vec::new();
        let mut need = |kind: &'static str, reached: bool| {
            if !reached {
                missing.push(kind);
            }
        };
        need("prints", self.prints > 1000);
        need("csis", self.csis > 100);
        need("multibyte", self.multibyte > 100);
        match program {
            "btop" => need("intermediates", self.intermediates > 0),
            "fzf" | "top" => need("executes", self.executes > 0),
            "less" => {
                need("executes", self.executes > 0);
                need("escs", self.escs > 0);
            }
            "neovim" => {
                need("intermediates", self.intermediates > 0);
                need("subparams", self.subparams > 0);
                need("oscs", self.oscs > 0);
                need("bel_ended", self.bel_ended > 0);
                need("dcss", self.dcss > 0);
            }
            "emacs" => {
                need("intermediates", self.intermediates > 0);
                need("subparams", self.subparams > 0);
                need("oscs", self.oscs > 0);
                need("bel_ended", self.bel_ended > 0);
                need("escs", self.escs > 0);
                need("executes", self.executes > 0);
            }
            "vim" => {
                need("intermediates", self.intermediates > 0);
                need("oscs", self.oscs > 0);
                need("bel_ended", self.bel_ended > 0);
                need("dcss", self.dcss > 0);
                need("escs", self.escs > 0);
                need("executes", self.executes > 0);
            }
            other => panic!("no recording for {other}"),
        }
        missing
    }
}

#[test]
fn the_seventeen_recordings_parse() {
    let started = Instant::now();
    let mut bytes = 0;
    for &(program, cols, rows) in CASES {
        let mut random = Random(u64::from(cols) * 1000 + u64::from(rows));
        let recording = support::recordings::recording(program, cols, rows, &mut random);
        eprintln!("{program} {cols}x{rows}: {} bytes", recording.len());
        bytes += recording.len();
        assert!(recording.len() > 20_000, "{program} {cols}x{rows} is small");

        // In one call: no panic, every cluster whole, every cap kept.
        let mut parser = Parser::new();
        let mut reached = Reached::default();
        parser.advance(&recording, &mut reached);
        assert!(
            parser.is_in_ground(),
            "{program} {cols}x{rows} ended mid-sequence"
        );
        assert!(
            reached.missing(program).is_empty(),
            "{program} {cols}x{rows} did not reach {:?}: {reached:?}",
            reached.missing(program)
        );

        // In pieces, saved and restored between them: the same actions, save
        // that a cluster cut by the end of a piece is two prints. Byte by
        // byte over a window in the middle, where the sequences are dense;
        // larger pieces over the whole.
        let window = random_window(&recording, &mut random, 8192);
        for (piece, bytes) in [
            (1usize, &window[..]),
            (3, &recording[..8192.min(recording.len())]),
            (7, &window[..]),
            (64, &recording[..]),
        ] {
            let expected = merged(parse(&mut Parser::new(), bytes));
            let mut split = Parser::new();
            let mut random = Random(piece as u64);
            let got = parse_in_pieces(&mut split, bytes, piece, &mut random);
            assert_eq!(
                merged(got),
                expected,
                "{program} {cols}x{rows} in pieces of about {piece}"
            );
        }
    }
    println!("{} bytes in {:?}", bytes, started.elapsed());
}

/// `len` bytes from somewhere inside `bytes`.
fn random_window(bytes: &[u8], random: &mut Random, len: usize) -> Vec<u8> {
    if bytes.len() <= len {
        return bytes.to_vec();
    }
    let start = random.below(bytes.len() - len);
    bytes[start..start + len].to_vec()
}

/// A cut cluster arrives as two actions, the second starting with a
/// zero-width scalar; nothing is lost.
#[test]
fn a_cluster_cut_by_the_end_of_a_read_is_two_actions() {
    let mut parser = Parser::new();
    assert_eq!(
        parse(&mut parser, "e".as_bytes()),
        [Owned::Print("e".into())]
    );
    assert_eq!(
        parse(&mut parser, "\u{301}x".as_bytes()),
        [Owned::Print("\u{301}".into()), Owned::Print("x".into())]
    );
    assert_eq!(
        parse(&mut parser, "e\u{301}".as_bytes()),
        [Owned::Print("e\u{301}".into())]
    );
}

/// A cluster longer than the grid's 31 bytes is handed over whole, up to the
/// parser's own cap; beyond that it is cut.
#[test]
fn long_clusters_arrive_whole() {
    let family = "👨\u{200D}👩\u{200D}👧\u{200D}👦"; // 25 bytes
    assert_eq!(family.len(), 25);
    let longer = format!("{family}\u{200D}👶"); // 32 bytes: over the grid's cap
    assert_eq!(longer.len(), 32);
    let mut parser = Parser::new();
    assert_eq!(
        parse(&mut parser, longer.as_bytes()),
        [Owned::Print(longer)]
    );
    let marks = format!("x{}", "\u{301}".repeat(40));
    let parts = parse(&mut parser, marks.as_bytes());
    assert_eq!(parts.len(), 2);
    let Owned::Print(first) = &parts[0] else {
        panic!("not a print")
    };
    assert_eq!(first.len(), seam_vt::parser::MAX_CLUSTER_BYTES - 1);
    let joined: String = parts
        .iter()
        .map(|part| match part {
            Owned::Print(text) => text.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(joined, marks);
}
