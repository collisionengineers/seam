//! The parser against the sequences it must know, each one written out, and
//! the properties that hold for any input: every cap, whole clusters, and the
//! same actions whatever the pieces, with the parser saved and restored in
//! between.

mod support;

use proptest::prelude::*;
use support::{Collector, Owned, Random, merged, parse, parse_in_pieces};
use unicode_segmentation::UnicodeSegmentation;

use seam_vt::parser::{
    Action, End, Limit, MAX_CLUSTER_BYTES, MAX_INTERMEDIATES, MAX_PARAM_BYTES, MAX_PARAMS,
    MAX_STRING_BYTES, Parser, Sequence, Sink,
};

fn csi(params: &[u16], intermediates: &[u8], byte: u8) -> Owned {
    Owned::Csi(
        params.iter().map(|value| vec![*value]).collect(),
        intermediates.to_vec(),
        byte,
    )
}

fn esc(intermediates: &[u8], byte: u8) -> Owned {
    Owned::Esc(intermediates.to_vec(), byte)
}

fn osc(text: &[u8], end: End) -> Owned {
    Owned::Osc(text.to_vec(), end)
}

fn print(text: &str) -> Owned {
    Owned::Print(text.to_owned())
}

fn one(parser: &mut Parser, bytes: &[u8]) -> Owned {
    let actions = parse(parser, bytes);
    assert_eq!(actions.len(), 1, "{actions:?}");
    let Some(action) = actions.into_iter().next() else {
        unreachable!("asserted above");
    };
    action
}

#[test]
fn text_controls_and_clusters() {
    let mut parser = Parser::new();
    assert_eq!(
        parse(&mut parser, b"ab\xe7\x95\x8c"),
        [print("a"), print("b"), print("界")]
    );
    assert_eq!(
        parse(&mut parser, "e\u{301}".as_bytes()),
        [print("e\u{301}")]
    );
    assert_eq!(parse(&mut parser, "\u{301}".as_bytes()), [print("\u{301}")]);
    assert_eq!(
        parse(&mut parser, "👩\u{200D}💻!".as_bytes()),
        [print("👩\u{200D}💻"), print("!")]
    );
    assert_eq!(
        parse(&mut parser, "\u{1100}\u{1161}\u{11A8}".as_bytes()),
        [print("\u{1100}\u{1161}\u{11A8}")]
    );
    assert_eq!(parse(&mut parser, "🇺🇸".as_bytes()), [print("🇺🇸")]);
    assert_eq!(
        parse(&mut parser, "\u{600}1".as_bytes()),
        [print("\u{600}1")]
    );

    assert_eq!(
        parse(&mut parser, b"\x00\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x1f"),
        [
            0x00, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x1F
        ]
        .map(Owned::Execute)
        .to_vec()
    );
    // DEL is ignored; CAN and SUB are executed, from anywhere.
    assert_eq!(parse(&mut parser, b"\x7f"), []);
    assert_eq!(
        parse(&mut parser, b"\x18\x1a"),
        [Owned::Execute(0x18), Owned::Execute(0x1A)]
    );
    // Text is printed before the control that follows it.
    assert_eq!(
        parse(&mut parser, b"x\r\n"),
        [print("x"), Owned::Execute(b'\r'), Owned::Execute(b'\n')]
    );
}

#[test]
fn escape_sequences() {
    let mut parser = Parser::new();
    assert_eq!(one(&mut parser, b"\x1b7"), esc(&[], b'7'));
    assert_eq!(one(&mut parser, b"\x1b8"), esc(&[], b'8'));
    assert_eq!(one(&mut parser, b"\x1b(B"), esc(b"(", b'B'));
    assert_eq!(one(&mut parser, b"\x1b)0"), esc(b")", b'0'));
    assert_eq!(one(&mut parser, b"\x1b#8"), esc(b"#", b'8'));
    assert_eq!(one(&mut parser, b"\x1b="), esc(&[], b'='));
    assert_eq!(one(&mut parser, b"\x1b>"), esc(&[], b'>'));
    assert_eq!(one(&mut parser, b"\x1bM"), esc(&[], b'M'));
    assert_eq!(one(&mut parser, b"\x1b\\"), esc(&[], b'\\'));
    assert_eq!(one(&mut parser, b"\x1b#3"), esc(b"#", b'3'));
    assert_eq!(
        parse(&mut parser, b"\x1b(B\x1b(B"),
        [esc(b"(", b'B'), esc(b"(", b'B')]
    );
    // A fourth intermediate drops the sequence, final byte or not.
    assert_eq!(
        one(&mut parser, b"\x1b()#%B"),
        Owned::Dropped(Sequence::Esc, Limit::Intermediates)
    );
    assert_eq!(parse(&mut parser, b"\x1b()#%"), []);
    assert_eq!(
        parse(&mut parser, b"B"),
        [Owned::Dropped(Sequence::Esc, Limit::Intermediates)]
    );
    // DEL and C1 bytes after ESC are ignored.
    assert_eq!(one(&mut parser, b"\x1b\x7f(B\x7f"), esc(b"(", b'B'));
    assert_eq!(one(&mut parser, b"\x1b\x80\x9f(B"), esc(b"(", b'B'));
    // C0 controls inside a sequence are executed, and the sequence goes on.
    assert_eq!(
        parse(&mut parser, b"\x1b(\x07B"),
        [Owned::Execute(0x07), esc(b"(", b'B')]
    );
    // ESC twice starts over.
    assert_eq!(parse(&mut parser, b"\x1b(\x1b(B"), [esc(b"(", b'B')]);
    // CAN and SUB cut a sequence, and nothing is dispatched.
    assert_eq!(parse(&mut parser, b"\x1b(\x18"), [Owned::Execute(0x18)]);
    assert_eq!(parse(&mut parser, b"\x1b(\x1a"), [Owned::Execute(0x1A)]);
    // SOS and PM are swallowed to ST.
    assert_eq!(
        parse(&mut parser, b"\x1bXanything\x07\x1b\\"),
        [esc(&[], b'\\')]
    );
    assert_eq!(
        parse(&mut parser, b"\x1b^anything\x1b\\"),
        [esc(&[], b'\\')]
    );
}

#[test]
fn control_sequences() {
    let mut parser = Parser::new();
    assert_eq!(one(&mut parser, b"\x1b[m"), csi(&[], &[], b'm'));
    assert_eq!(one(&mut parser, b"\x1b[31m"), csi(&[31], &[], b'm'));
    assert_eq!(one(&mut parser, b"\x1b[?25h"), csi(&[25], b"?", b'h'));
    assert_eq!(one(&mut parser, b"\x1b[>c"), csi(&[], b">", b'c'));
    assert_eq!(one(&mut parser, b"\x1b[?1;2c"), csi(&[1, 2], b"?", b'c'));
    assert_eq!(one(&mut parser, b"\x1b[H"), csi(&[], &[], b'H'));
    assert_eq!(one(&mut parser, b"\x1b[;5H"), csi(&[0, 5], &[], b'H'));
    assert_eq!(one(&mut parser, b"\x1b[5;H"), csi(&[5, 0], &[], b'H'));
    assert_eq!(
        one(&mut parser, b"\x1b[38;2;1:2:3m"),
        Owned::Csi(vec![vec![38], vec![2], vec![1, 2, 3]], vec![], b'm')
    );
    assert_eq!(
        one(&mut parser, b"\x1b[38:2:1:2:3m"),
        Owned::Csi(vec![vec![38, 2, 1, 2, 3]], vec![], b'm')
    );
    assert_eq!(one(&mut parser, b"\x1b[38;2$m"), csi(&[38, 2], b"$", b'm'));
    assert_eq!(one(&mut parser, b"\x1b[2 q"), csi(&[2], b" ", b'q'));
    assert_eq!(
        one(&mut parser, b"\x1b[?\"p"),
        Owned::Csi(vec![], b"?\"".to_vec(), b'p')
    );
    // Saturating; DEL ignored inside.
    assert_eq!(
        one(&mut parser, b"\x1b[999999999999;\x7f5H"),
        csi(&[u16::MAX, 5], &[], b'H')
    );
    // A second private marker after parameters ignores the sequence to its
    // end, silently.
    assert_eq!(parse(&mut parser, b"\x1b[1?2h"), []);
    assert_eq!(parse(&mut parser, b"\x1b[?1?2h"), []);
    assert_eq!(
        parse(&mut parser, b"\x1b[>2mh\x1b[3h"),
        [csi(&[2], b">", b'm'), print("h"), csi(&[3], &[], b'h')]
    );
}

#[test]
fn control_sequence_caps() {
    let mut parser = Parser::new();
    // 24 parameters fit, 25 are dropped.
    let many = format!(
        "\x1b[{}H",
        (1..=24)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(";")
    );
    let expected: Vec<Vec<u16>> = (1..=24).map(|n| vec![n]).collect();
    assert_eq!(
        one(&mut parser, many.as_bytes()),
        Owned::Csi(expected, vec![], b'H')
    );
    let too_many = format!("\x1b[{}H", vec!["1"; 25].join(";"));
    assert_eq!(
        one(&mut parser, too_many.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::Params)
    );
    // 63 bytes of parameter text fit, 64 are dropped; a value saturates.
    let fits = format!("\x1b[{}H", "9".repeat(63));
    assert_eq!(
        one(&mut parser, fits.as_bytes()),
        csi(&[u16::MAX], &[], b'H')
    );
    let too_long = format!("\x1b[{}H", "9".repeat(64));
    assert_eq!(
        one(&mut parser, too_long.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::ParamBytes)
    );
    // With one digit in each subparameter, 32 fit in 63 bytes.
    let subs = format!("\x1b[{}m", "1".to_owned() + &":1".repeat(31));
    assert_eq!(
        one(&mut parser, subs.as_bytes()),
        Owned::Csi(vec![vec![1; 32]], vec![], b'm')
    );
    let subs = format!("\x1b[{}m", "1".to_owned() + &":1".repeat(32));
    assert_eq!(
        one(&mut parser, subs.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::ParamBytes)
    );
    // Four intermediates are dropped, wherever they come.
    assert_eq!(
        one(&mut parser, b"\x1b[$\"'(m"),
        Owned::Dropped(Sequence::Csi, Limit::Intermediates)
    );
    assert_eq!(
        one(&mut parser, b"\x1b[9$\"'(m"),
        Owned::Dropped(Sequence::Csi, Limit::Intermediates)
    );
    assert_eq!(
        one(&mut parser, b"\x1b[?$\"'m"),
        Owned::Dropped(Sequence::Csi, Limit::Intermediates)
    );
    // The first cap hit is the one reported.
    let both = format!("\x1b[{}$\"'(m", "9".repeat(64));
    assert_eq!(
        one(&mut parser, both.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::ParamBytes)
    );
}

#[test]
fn empty_subparameters_fit_the_full_parameter_text() {
    let mut parser = Parser::new();
    let at_limit = format!("\x1b[{}m", ":".repeat(MAX_PARAM_BYTES));
    assert_eq!(
        one(&mut parser, at_limit.as_bytes()),
        Owned::Csi(vec![vec![0; MAX_PARAM_BYTES + 1]], vec![], b'm')
    );
    let over_limit = format!("\x1b[{}m", ":".repeat(MAX_PARAM_BYTES + 1));
    assert_eq!(
        one(&mut parser, over_limit.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::ParamBytes)
    );
    let groups = format!(
        "\x1b[{}{}m",
        ";".repeat(MAX_PARAMS - 1),
        ":".repeat(MAX_PARAM_BYTES - (MAX_PARAMS - 1))
    );
    let mut expected = vec![vec![0]; MAX_PARAMS - 1];
    expected.push(vec![0; MAX_PARAM_BYTES - (MAX_PARAMS - 1) + 1]);
    assert_eq!(
        one(&mut parser, groups.as_bytes()),
        Owned::Csi(expected, vec![], b'm')
    );
}

#[test]
fn parameter_count_overflow_precedes_later_caps() {
    let mut parser = Parser::new();
    let open = "1;".repeat(MAX_PARAMS);
    for tail in ["$\"'(m", "2$\"'(m", "9999999999999999m"] {
        let csi = format!("\x1b[{open}{tail}");
        assert_eq!(
            one(&mut parser, csi.as_bytes()),
            Owned::Dropped(Sequence::Csi, Limit::Params)
        );
    }
    let closed = "1;".repeat(MAX_PARAMS - 1);
    let full = "1".repeat(MAX_PARAM_BYTES - closed.len());
    let tie = format!("\x1b[{closed}{full};m");
    assert_eq!(
        one(&mut parser, tie.as_bytes()),
        Owned::Dropped(Sequence::Csi, Limit::ParamBytes)
    );
    let long = format!("\x1bP{open}2q{}\x1b\\", "x".repeat(MAX_STRING_BYTES + 1));
    assert_eq!(
        one(&mut parser, long.as_bytes()),
        Owned::Dropped(Sequence::Dcs, Limit::Params)
    );
}

#[test]
fn parameter_values_saturate_individually() {
    assert_eq!(
        one(&mut Parser::new(), b"\x1b[65534:65535:65536::999999m"),
        Owned::Csi(
            vec![vec![65534, u16::MAX, u16::MAX, 0, u16::MAX]],
            vec![],
            b'm'
        )
    );
}

#[test]
fn strings() {
    let mut parser = Parser::new();
    assert_eq!(
        one(&mut parser, b"\x1b]0;title\x07"),
        osc(b"0;title", End::Bel)
    );
    assert_eq!(
        parse(&mut parser, b"\x1b]2;a\x1b\\"),
        [osc(b"2;a", End::St), esc(&[], b'\\')]
    );
    // C0 controls inside an OSC are dropped from it; DEL and C1 are data.
    assert_eq!(
        one(&mut parser, b"\x1b]52;c;ab\x08\x00\x1fcd\x7f\x9b\x07"),
        osc(b"52;c;abcd\x7f\x9b", End::Bel)
    );
    // ESC inside an OSC that is not ST ends the OSC and starts a sequence.
    assert_eq!(
        parse(&mut parser, b"\x1b]0;x\x1b[31m"),
        [osc(b"0;x", End::St), csi(&[31], &[], b'm')]
    );
    // CAN and SUB end it as cancelled, then are executed.
    assert_eq!(
        parse(&mut parser, b"\x1b]0;x\x18"),
        [osc(b"0;x", End::Cancel), Owned::Execute(0x18)]
    );
    assert_eq!(
        parse(&mut parser, b"\x1b]0;x\x1a"),
        [osc(b"0;x", End::Cancel), Owned::Execute(0x1A)]
    );
    // APC: as OSC, but BEL neither ends it nor is data.
    assert_eq!(
        parse(&mut parser, b"\x1b_SEAM;cwd=/tmp\x07\x1b\\"),
        [
            Owned::Apc(b"SEAM;cwd=/tmp".to_vec(), End::St),
            esc(&[], b'\\')
        ]
    );
    assert_eq!(
        parse(&mut parser, b"\x1b_x\x1b[31m"),
        [Owned::Apc(b"x".to_vec(), End::St), csi(&[31], &[], b'm')]
    );
    // tmux's rename.
    assert_eq!(
        parse(&mut parser, b"\x1bkwindow name\x1b\\"),
        [
            Owned::Rename(b"window name".to_vec(), End::St),
            esc(&[], b'\\')
        ]
    );
    assert_eq!(
        parse(&mut parser, b"\x1bk\x07\x1b\\"),
        [Owned::Rename(vec![], End::St), esc(&[], b'\\')]
    );
    // A DCS: parameters, intermediates, the final byte, then the string.
    assert_eq!(
        one(&mut parser, b"\x1bP1;2qdata\x1b\\"),
        Owned::Dcs(
            vec![vec![1], vec![2]],
            vec![],
            b'q',
            b"data".to_vec(),
            End::St
        )
    );
    assert_eq!(
        one(&mut parser, b"\x1bP$q\"p\x1b\\"),
        Owned::Dcs(vec![], b"$".to_vec(), b'q', b"\"p".to_vec(), End::St)
    );
    // Inside a DCS, CAN, SUB, BEL and C0 are data; ESC is dropped unless it
    // begins ST.
    assert_eq!(
        one(&mut parser, b"\x1bPq\x07\x18\x1a\x00\x1b[!\x1b\\"),
        Owned::Dcs(
            vec![],
            vec![],
            b'q',
            b"\x07\x18\x1a\x00[!".to_vec(),
            End::St
        )
    );
    // An ESC followed by ESC is data, and so is the backslash after it.
    assert_eq!(parse(&mut parser, b"\x1bPq\x1b\x1b\\"), []);
    assert_eq!(
        parse(&mut parser, b"\x1b\\"),
        [Owned::Dcs(
            vec![],
            vec![],
            b'q',
            b"\x1b\\".to_vec(),
            End::St
        )]
    );
    // CAN in the introducer drops it silently; a colon makes it ignored.
    assert_eq!(parse(&mut parser, b"\x1bP1;\x18"), [Owned::Execute(0x18)]);
    assert_eq!(parse(&mut parser, b"\x1bP:qdata\x1b\\"), [esc(&[], b'\\')]);
    assert_eq!(parse(&mut parser, b"\x1bP1:qdata\x1b\\"), [esc(&[], b'\\')]);
    // Caps: a DCS with too many parameters is dropped at its end.
    let long = format!("\x1bP{}qdata\x1b\\", vec!["1"; 25].join(";"));
    assert_eq!(
        one(&mut parser, long.as_bytes()),
        Owned::Dropped(Sequence::Dcs, Limit::Params)
    );
}

#[test]
fn utf8_is_strict_and_held_across_calls() {
    let mut parser = Parser::new();
    // A scalar value cut by the end of a read is held until the next call.
    assert_eq!(parse(&mut parser, b"\xe7\x95"), []);
    assert_eq!(parse(&mut parser, b"\x8c"), [print("界")]);
    assert_eq!(
        parse(&mut parser, "e\u{301}".as_bytes()),
        [print("e\u{301}")]
    );
    assert_eq!(parse(&mut parser, b"\xf0\x9f"), []);
    assert_eq!(parse(&mut parser, b"\x92\xbb"), [print("💻")]);
    // One replacement per maximal invalid subpart.
    assert_eq!(parse(&mut parser, b"\x80"), [print("\u{FFFD}")]);
    assert_eq!(
        parse(&mut parser, b"\xc0\x80"),
        [print("\u{FFFD}"), print("\u{FFFD}")]
    );
    assert_eq!(
        parse(&mut parser, b"\xed\xa0\x80"),
        vec![print("\u{FFFD}"); 3]
    );
    assert_eq!(
        parse(&mut parser, b"\xe7\x95 a"),
        [print("\u{FFFD}"), print(" "), print("a")]
    );
    assert_eq!(
        parse(&mut parser, b"\xf4\x90\x80\x80"),
        vec![print("\u{FFFD}"); 4]
    );
    assert_eq!(
        parse(&mut parser, b"\xf0\x9f\x92!"),
        [print("\u{FFFD}"), print("!")]
    );
    // A C1 byte is not a control: it is invalid UTF-8, as in tmux.
    assert_eq!(parse(&mut parser, b"\x9b"), [print("\u{FFFD}")]);
    assert_eq!(
        parse(&mut parser, b"\x9b31m"),
        [print("\u{FFFD}"), print("3"), print("1"), print("m")]
    );
    // A cut value is ended by a control or an escape with one replacement.
    assert_eq!(
        parse(&mut parser, b"\xe7\x95\r"),
        [print("\u{FFFD}"), Owned::Execute(b'\r')]
    );
    assert_eq!(
        parse(&mut parser, b"\xe7\x95\x1b[31m"),
        [print("\u{FFFD}"), csi(&[31], &[], b'm')]
    );
    // A replacement is a cluster of its own unless a mark follows it.
    assert_eq!(
        parse(&mut parser, b"\xe7\x95\xcc\x81"),
        [print("\u{FFFD}\u{301}")]
    );
}

#[test]
fn the_order_of_text_and_sequences() {
    let mut parser = Parser::new();
    // Text before a sequence is printed before the sequence is applied.
    assert_eq!(
        parse(&mut parser, b"ab\x1b[31mcd"),
        [
            print("a"),
            print("b"),
            csi(&[31], &[], b'm'),
            print("c"),
            print("d")
        ]
    );
    assert_eq!(
        parse(&mut parser, "e\u{301}\x1b[0m".as_bytes()),
        [print("e\u{301}"), csi(&[0], &[], b'm')]
    );
}

#[test]
fn reset_and_ground() {
    let mut parser = Parser::new();
    assert!(parser.is_in_ground());
    parse(&mut parser, b"\x1b[31");
    assert!(!parser.is_in_ground());
    parser.reset();
    assert!(parser.is_in_ground());
    // The "31" is gone with the sequence: what follows is text.
    assert_eq!(parse(&mut parser, b"m"), [print("m")]);
    // A cut scalar value is dropped by reset too.
    parse(&mut parser, b"\xe7\x95");
    parser.reset();
    assert_eq!(parse(&mut parser, b"\x8c"), [print("\u{FFFD}")]);
    // Without a reset the pieces join.
    parse(&mut parser, b"\xe7\x95");
    assert_eq!(parse(&mut parser, b"\x8c"), [print("界")]);
}

#[test]
fn dcs_data_can_be_abandoned_by_reset() {
    let mut parser = Parser::new();
    assert_eq!(parse(&mut parser, b"\x1bPq\x18\x1a\x1b\x1b\\"), []);
    assert!(!parser.is_in_ground());
    parser.reset();
    assert!(parser.is_in_ground());
    assert_eq!(parse(&mut parser, b"m"), [print("m")]);
}

#[test]
fn ordinary_c0_controls_inside_strings_and_dcs_introducers() {
    let mut parser = Parser::new();
    assert_eq!(
        parse(&mut parser, b"\x1bP\x08?1\x08$\x08q\x08\x1b\\"),
        [Owned::Dcs(
            vec![vec![1]],
            b"?$".to_vec(),
            b'q',
            b"\x08".to_vec(),
            End::St
        )]
    );
    assert_eq!(
        parse(
            &mut parser,
            b"\x1bP:\x08\x1b\\\x1bX\x08\x1b\\\x1b^\x08\x1b\\"
        ),
        [esc(&[], b'\\'), esc(&[], b'\\'), esc(&[], b'\\')]
    );
}

#[test]
fn saved_equality_ignores_inactive_bytes() {
    let mut parser = Parser::new();
    let ground = parser.save();
    for bytes in [
        "界\x1b[?25h".as_bytes(),
        b"\x1b[12$\"'(m",
        b"\x1bPqabc\x1b\\",
    ] {
        parse(&mut parser, bytes);
        assert_eq!(parser.save(), ground);
    }
    parse(&mut parser, b"\x1b[?25");
    assert_ne!(parser.save(), ground);
    parser.reset();
    assert_eq!(parser.save(), ground);

    parse(&mut parser, "💻".as_bytes());
    parse(&mut parser, b"\xe7\x95");
    let with_history = parser.save();
    parser.reset();
    assert_eq!(parser.save(), ground);
    parse(&mut parser, b"\xe7\x95");
    assert_eq!(parser.save(), with_history);
    assert_ne!(parser.save(), ground);
}

// Whatever the bytes, nothing is handed over beyond a cap, no print is more
// than one cluster, and the pieces the bytes come in change nothing but where
// a cluster is cut.
proptest! {
    #[test]
    fn any_bytes_keep_the_caps_and_their_meaning(
        bytes in prop::collection::vec(any::<u8>(), 0..3000),
        seed in any::<u64>(),
        piece in 1usize..40,
    ) {
        let mut random = Random(seed);
        let whole = parse(&mut Parser::new(), &bytes);
        let split = parse_in_pieces(&mut Parser::new(), &bytes, piece, &mut random);
        prop_assert_eq!(merged(split), merged(whole));
        let mut collector = Collector::default();
        Parser::new().advance(&bytes, &mut collector);
        for action in &collector.actions {
            match action {
                Owned::Print(text) => {
                    prop_assert!(text.len() <= MAX_CLUSTER_BYTES);
                    prop_assert!(text.graphemes(true).count() == 1, "{text}");
                }
                Owned::Csi(params, intermediates, _) => {
                    prop_assert!(params.len() <= MAX_PARAMS, "{params:?}");
                    prop_assert!(intermediates.len() <= MAX_INTERMEDIATES);
                    prop_assert!(params.iter().map(Vec::len).sum::<usize>() <= seam_vt::parser::MAX_SUBPARAMS);
                }
                Owned::Dcs(params, intermediates, _, text, _) => {
                    prop_assert!(params.len() <= MAX_PARAMS, "{params:?}");
                    prop_assert!(intermediates.len() <= MAX_INTERMEDIATES);
                    prop_assert!(text.len() <= MAX_STRING_BYTES);
                }
                Owned::Osc(text, _) | Owned::Apc(text, _) | Owned::Rename(text, _) => {
                    prop_assert!(text.len() <= MAX_STRING_BYTES);
                }
                Owned::Esc(intermediates, _) => prop_assert!(intermediates.len() <= MAX_INTERMEDIATES),
                Owned::Execute(_) | Owned::Dropped(..) => {}
            }
        }
    }

    #[test]
    fn text_prints_as_whole_clusters(
        scalars in prop::collection::vec(
            prop_oneof![
                "[a-zA-Z0-9 ]",
                "[\\u{300}-\\u{36F}]",
                "\\p{Han}", "\\p{Hiragana}", "\\p{Hangul}",
                "\\p{Emoji}", "\\u{200D}", "\\u{FE0F}", "\\p{Hebrew}", "\\p{Arabic}", "[éñçλ]"
            ],
            0..300,
        ),
        piece in 1usize..20,
        seed in any::<u64>(),
    ) {
        let text: String = scalars.concat();
        let printed = |actions: Vec<Owned>| -> String {
            actions.into_iter().map(|action| match action {
                Owned::Print(text) => text,
                other => panic!("{other:?}"),
            }).collect()
        };
        let whole = parse(&mut Parser::new(), text.as_bytes());
        prop_assert_eq!(printed(whole.clone()), text.as_str());
        for action in &whole {
            let Owned::Print(text) = action else { unreachable!() };
            prop_assert!(text.graphemes(true).count() == 1, "{text}");
        }
        let mut random = Random(seed);
        let split = parse_in_pieces(&mut Parser::new(), text.as_bytes(), piece, &mut random);
        prop_assert_eq!(printed(split), text.as_str());
    }
}

/// Records the kind of each action, in order.
#[derive(Default)]
struct Kinds(Vec<String>);

impl Sink for Kinds {
    fn action(&mut self, action: Action<'_>) {
        let kind = match action {
            Action::Print(_) => "print",
            Action::Execute(_) => "execute",
            Action::Esc { .. } => "esc",
            Action::Csi { .. } => "csi",
            Action::Osc { .. } => "osc",
            Action::Dcs { .. } => "dcs",
            Action::Apc { .. } => "apc",
            Action::Rename { .. } => "rename",
            Action::Dropped { .. } => "dropped",
        };
        self.0.push(kind.to_owned());
    }
}

#[test]
fn the_caps_are_the_documented_ones() {
    assert_eq!(
        (MAX_PARAMS, MAX_PARAM_BYTES, MAX_INTERMEDIATES),
        (24, 63, 3)
    );
    assert_eq!(MAX_STRING_BYTES, 1 << 20);
    let mut kinds = Kinds::default();
    Parser::new().advance(b"\x1b]0;\x07\x1bPq\x1b\\", &mut kinds);
    assert_eq!(kinds.0, ["osc", "dcs"]);
}
