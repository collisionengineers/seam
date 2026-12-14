//! Synthetic recordings for the seventeen named cases, made in Rust from the
//! escape sequences each program is known to emit. They stand in for tmux's
//! `bench/recordings` (package 12/M14 brings those), which this repository
//! does not have yet; nobody captured these, and no byte of them comes from a
//! real program's output.
//!
//! Each recording is a session of frames at the case's size, ended by the
//! sequences the program writes on exit. A frame moves the cursor, sets
//! colours and writes text drawn from the program's own alphabet: box drawing
//! and blocks for btop, CJK and emoji for neovim and vim, right-to-left marks
//! for emacs, numbers for top. The structure is the same for all; what differs
//! is the catalogue of sequences, listed at each function.

// All of it is test code, helpers included; clippy.toml only excuses `#[test]`.
// A random number cut short is a random number.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
// Each test binary uses a part of it.
#![allow(dead_code)]

use super::Random;

/// The seventeen cases: (program, columns, rows), in the plan's order.
pub const CASES: &[(&str, u16, u16)] = &[
    ("btop", 120, 40),
    ("btop", 240, 240),
    ("fzf", 120, 40),
    ("fzf", 240, 240),
    ("less", 120, 40),
    ("less", 240, 240),
    ("neovim", 120, 40),
    ("neovim", 240, 240),
    ("emacs", 120, 40),
    ("emacs", 240, 240),
    ("emacs", 60, 60),
    ("top", 120, 40),
    ("top", 240, 240),
    ("top", 60, 60),
    ("vim", 120, 40),
    ("vim", 240, 240),
    ("vim", 60, 60),
];

const ESC: u8 = 0x1B;

/// `CSI` with parameters and a final byte.
pub fn csi(out: &mut Vec<u8>, params: &str, intermediates: &str, final_byte: u8) {
    out.push(ESC);
    out.push(b'[');
    out.extend_from_slice(params.as_bytes());
    out.extend_from_slice(intermediates.as_bytes());
    out.push(final_byte);
}

/// `CSI` with a final byte only.
fn csi0(out: &mut Vec<u8>, final_byte: u8) {
    csi(out, "", "", final_byte);
}

/// `CSI row;col H`.
fn cup(out: &mut Vec<u8>, row: u16, col: u16) {
    csi(out, &format!("{row};{col}"), "", b'H');
}

/// `ESC` with a final byte.
fn esc(out: &mut Vec<u8>, intermediates: &str, final_byte: u8) {
    out.push(ESC);
    out.extend_from_slice(intermediates.as_bytes());
    out.push(final_byte);
}

/// An SGR with the given parameters.
fn sgr(out: &mut Vec<u8>, params: &str) {
    csi(out, params, "", b'm');
}

/// An indexed colour.
fn indexed(out: &mut Vec<u8>, ground: u8, colour: u8) {
    sgr(out, &format!("{ground};5;{colour}"));
}

/// An RGB colour.
fn rgb(out: &mut Vec<u8>, ground: u8, colour: [u8; 3]) {
    sgr(
        out,
        &format!("{ground};2;{};{};{}", colour[0], colour[1], colour[2]),
    );
}

fn reset_style(out: &mut Vec<u8>) {
    sgr(out, "0");
}

/// An OSC ended by BEL.
fn osc_bel(out: &mut Vec<u8>, text: &str) {
    esc(out, "", b']');
    out.extend_from_slice(text.as_bytes());
    out.push(0x07);
}

/// An OSC ended by ST.
fn osc_st(out: &mut Vec<u8>, text: &str) {
    esc(out, "", b']');
    out.extend_from_slice(text.as_bytes());
    esc(out, "", b'\\');
}

/// A DCS ended by ST.
fn dcs_st(out: &mut Vec<u8>, data: &[u8]) {
    esc(out, "", b'P');
    out.extend_from_slice(data);
    esc(out, "", b'\\');
}

fn text(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
}

fn spaces(out: &mut Vec<u8>, n: usize) {
    out.extend(std::iter::repeat_n(b' ', n));
}

/// Text with tabs and wide characters, as a file shown by `less` or `vim`.
fn source_line(random: &mut Random, cols: u16) -> String {
    let pieces = [
        "fn main() {",
        "\tlet 界 = 3;",
        "\tprintln!(\"{}\", 界);",
        "// TODO: café",
        "\t/* 👩‍💻 done */",
        "}",
        "\t# 日本語のコメント",
        "    x = 'é' + e\u{301};",
        "\tif (a == b) { return; }",
        "🇺🇸 flag",
        "\tconst 属性 = \"value\";",
    ];
    let mut line = String::new();
    while line.len() < usize::from(cols) {
        line.push_str(pieces[random.below(pieces.len())]);
        line.push(' ');
    }
    line
}

/// A frame: a few lines of the screen repainted, with the cursor moved
/// home at the end. `alphabet` is what the program writes as text; `style`
/// paints one cell's worth of colours before it.
fn frame(
    out: &mut Vec<u8>,
    random: &mut Random,
    cols: u16,
    rows: u16,
    lines: usize,
    alphabet: &dyn Fn(&mut Random) -> String,
    style: &dyn Fn(&mut Vec<u8>, &mut Random),
) {
    let wide = usize::from(cols);
    for _ in 0..lines {
        let row = u16::try_from(1 + random.below(usize::from(rows))).unwrap();
        cup(out, row, 1);
        style(out, random);
        let mut line = String::new();
        while line.len() < wide / 2 {
            line.push_str(&alphabet(random));
        }
        text(out, &line);
        csi0(out, b'K');
    }
    cup(out, 1, 1);
}

/// btop: alternate screen 1049, cursor hidden, mouse 1000/1002/1006,
/// synchronized output 2026, 256 and RGB colours, bold and dim, box drawing
/// and block elements, cursor addressing, `EL`, `ED`, DECSTBM.
pub fn btop(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1049", "", b'h');
    csi(&mut out, "?25", "", b'l');
    csi(&mut out, "?1000", "", b'h');
    csi(&mut out, "?1002", "", b'h');
    csi(&mut out, "?1006", "", b'h');
    csi(&mut out, "1;2", "", b'r');
    for _ in 0..30 {
        csi(&mut out, "?2026", "", b'h');
        csi0(&mut out, b'H');
        csi0(&mut out, b'J');
        frame(
            &mut out,
            random,
            cols,
            rows,
            usize::from(rows / 4),
            &|random| {
                const PIECES: [&str; 10] = [
                    "╭─╮",
                    "│░│▒▓",
                    "██▀▄",
                    "CPU [",
                    "]",
                    "mem%",
                    "⏻",
                    "°C",
                    "⡀⢀⣀",
                    "·",
                ];
                PIECES[random.below(PIECES.len())].to_owned()
            },
            &|out, random| {
                if random.one_in(3) {
                    rgb(out, 38, [u8::try_from(random.below(256)).unwrap(), 80, 160]);
                } else {
                    indexed(out, 38, u8::try_from(random.below(256)).unwrap());
                }
                if random.one_in(4) {
                    sgr(out, "1");
                } else if random.one_in(8) {
                    sgr(out, "2");
                }
            },
        );
        cup(&mut out, rows - 1, 1);
        sgr(&mut out, "38;5;202;1");
        text(&mut out, "esc to exit");
        csi(&mut out, "?2026", "", b'l');
    }
    reset_style(&mut out);
    csi(&mut out, "?1002", "", b'l');
    csi(&mut out, "?1000", "", b'l');
    csi(&mut out, "?25", "", b'h');
    csi(&mut out, "?1049", "", b'l');
    out
}

/// fzf: cursor hidden, focus 1004, bracketed paste 2004, mouse 1000/1006, RGB
/// and 256 colours, reverse, underline and strikethrough, cursor up and down,
/// erase line, `ED`, accented and CJK text, emoji and ZWJ sequences.
pub fn fzf(_cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1004", "", b'h');
    csi(&mut out, "?2004", "", b'h');
    csi(&mut out, "?1000", "", b'h');
    csi(&mut out, "?1006", "", b'h');
    csi(&mut out, "?25", "", b'l');
    csi0(&mut out, b'H');
    csi0(&mut out, b'J');
    for _ in 0..40 {
        cup(&mut out, 1, 1);
        sgr(&mut out, "1;38;5;110");
        text(&mut out, "> ");
        text(&mut out, "query");
        csi0(&mut out, b'K');
        for _ in 0..usize::from(rows.min(20)) {
            text(&mut out, "\r\n");
            if random.one_in(3) {
                sgr(&mut out, "7");
            } else if random.one_in(5) {
                sgr(&mut out, "4;9");
            } else {
                rgb(
                    &mut out,
                    38,
                    [u8::try_from(random.below(256)).unwrap(), 30, 30],
                );
            }
            text(&mut out, "  src/");
            text(
                &mut out,
                [
                    "café.rs",
                    "日本語",
                    "naïve.txt",
                    "👩‍💻.md",
                    "e\u{301}.h",
                    "🇯🇵",
                    "Γράφω",
                    "עברית",
                    "q́u̇",
                ][random.below(9)],
            );
            reset_style(&mut out);
            csi0(&mut out, b'K');
        }
        csi(&mut out, &format!("{}", rows.min(20)), "", b'A');
    }
    csi(&mut out, "?1006", "", b'l');
    csi(&mut out, "?1000", "", b'l');
    csi(&mut out, "?2004", "", b'l');
    csi(&mut out, "?1004", "", b'l');
    csi(&mut out, "?25", "", b'h');
    out
}

/// less: alternate screen 1049, application cursor keys, reverse for the
/// status line, tabs, UTF-8 text, `EL`, `ED`, `RI`, cursor addressing.
pub fn less(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1049", "", b'h');
    csi(&mut out, "?1", "", b'h');
    esc(&mut out, "", b'=');
    for _ in 0..20 {
        for _ in 0..usize::from(rows - 1) {
            text(&mut out, &source_line(random, cols));
            csi0(&mut out, b'K');
            text(&mut out, "\r\n");
        }
        sgr(&mut out, "7");
        text(&mut out, "file.rs");
        spaces(&mut out, usize::from(cols) / 2);
        text(&mut out, " lines 1-39/1200 ");
        reset_style(&mut out);
        csi0(&mut out, b'K');
        // Back one line, then the next page.
        csi(&mut out, "1", "", b'A');
        csi0(&mut out, b'M');
        csi0(&mut out, b'J');
    }
    esc(&mut out, "", b'>');
    csi(&mut out, "?1", "", b'l');
    csi(&mut out, "?1049", "", b'l');
    out
}

/// neovim: alternate screen 1049, focus 1004, bracketed paste 2004, mouse
/// 1002/1006, synchronized output 2026, cursor styles `q`, RGB and underline
/// colours, curly underline with subparameters, wide and combining text, ZWJ
/// sequences, scroll regions, `SU`/`SD`, `ICH`/`DCH`/`ECH`/`IL`/`DL`, `HTS`,
/// OSC 52, OSC 11 query, XTVERSION, DECRQSS, kitty keyboard `u`.
pub fn neovim(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1049", "", b'h');
    csi(&mut out, "?1004", "", b'h');
    csi(&mut out, "?2004", "", b'h');
    csi(&mut out, "?1002", "", b'h');
    csi(&mut out, "?1006", "", b'h');
    csi(&mut out, "?", "", b'u');
    csi(&mut out, ">1", "", b'u');
    csi0(&mut out, b'H');
    for _ in 0..40 {
        csi(&mut out, "?2026", "", b'h');
        csi0(&mut out, b'H');
        csi(&mut out, "2", " ", b'q');
        csi(&mut out, "1;2", "", b'r');
        frame(
            &mut out,
            random,
            cols,
            rows,
            usize::from(rows / 3),
            &|random| {
                const PIECES: [&str; 12] = [
                    "local ",
                    "vim.keymap.set(",
                    "-- comment",
                    "界面",
                    "👩‍💻",
                    "é",
                    "e\u{301}",
                    "🇧🇷",
                    "ﬁ",
                    "\u{200D}x",
                    "λ",
                    "각",
                ];
                PIECES[random.below(PIECES.len())].to_owned()
            },
            &|out, random| match random.below(6) {
                0 => rgb(out, 38, [u8::try_from(random.below(256)).unwrap(), 200, 0]),
                1 => sgr(out, &format!("58;5;{}", random.below(256))),
                2 => sgr(out, "4:3"),
                3 => sgr(out, "1;2;3"),
                4 => sgr(out, "38:2:1:10:20:30"),
                _ => reset_style(out),
            },
        );
        cup(&mut out, 2, 1);
        csi(&mut out, "4", "", b'S');
        cup(&mut out, 10, 1);
        csi(&mut out, "3", "", b'T');
        csi(&mut out, "5", "", b'@');
        csi(&mut out, "2", "", b'P');
        csi(&mut out, "7", "", b'X');
        cup(&mut out, 5, 1);
        csi(&mut out, "2", "", b'L');
        csi(&mut out, "1", "", b'M');
        esc(&mut out, "", b'H');
        csi(&mut out, "3g", "", b'g');
        osc_bel(&mut out, "52;c;Y29weQ==");
        osc_st(&mut out, "11;?");
        csi(&mut out, ">0", "", b'q');
        dcs_st(&mut out, b"$q\"p");
        csi(&mut out, "?2026", "", b'l');
    }
    reset_style(&mut out);
    csi(&mut out, "?2026", "", b'l');
    csi(&mut out, "?1006", "", b'l');
    csi(&mut out, "?2004", "", b'l');
    csi(&mut out, "?1004", "", b'l');
    csi(&mut out, "?1049", "", b'l');
    csi(&mut out, ">1", "", b'u');
    out
}

/// emacs: OSC 0/2 titles, OSC 7 cwd, OSC 8 hyperlinks, OSC 52, charset
/// designations with `SO`/`SI` for box drawing, keypad modes, `DECSTBM`,
/// save/restore cursor, tab clears, `ICH`/`DCH`/`ECH`/`IL`/`DL`, RGB and
/// 256 colours, underlines, wide and combining text, right-to-left marks.
pub fn emacs(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    osc_bel(&mut out, "0;emacs@host");
    osc_st(&mut out, "7;file://host/home/u");
    csi(&mut out, "?12", "", b'h');
    esc(&mut out, "", b'=');
    esc(&mut out, "(", b'B');
    esc(&mut out, ")", b'0');
    csi(&mut out, "?7", "", b'h');
    for _ in 0..40 {
        osc_st(&mut out, "2;*scratch*  <u@host>");
        osc_st(&mut out, "8;;https://example.com/");
        text(&mut out, "link");
        osc_st(&mut out, "8;;");
        csi0(&mut out, b'H');
        csi(&mut out, "1;2", "", b'r');
        frame(
            &mut out,
            random,
            cols,
            rows,
            usize::from(rows / 3),
            &|random| {
                const PIECES: [&str; 12] = [
                    "(defun ",
                    "foo (x)",
                    ";; note",
                    "αβγ",
                    "שלום",
                    "مرحبا",
                    "\u{200F}",
                    "\u{200E}",
                    "界",
                    "e\u{301}",
                    "🙂",
                    "C-x C-s",
                ];
                PIECES[random.below(PIECES.len())].to_owned()
            },
            &|out, random| match random.below(6) {
                0 => rgb(out, 38, [u8::try_from(random.below(256)).unwrap(), 0, 120]),
                1 => indexed(out, 48, u8::try_from(random.below(256)).unwrap()),
                2 => sgr(out, "4"),
                3 => sgr(out, "1"),
                4 => sgr(out, "3;4:1"),
                _ => reset_style(out),
            },
        );
        // The mode line in the graphics charset.
        esc(&mut out, "", b'7');
        cup(&mut out, rows, 1);
        reset_style(&mut out);
        out.push(0x0E);
        text(&mut out, "-%-");
        out.push(0x0F);
        text(&mut out, " GNU Emacs ");
        csi0(&mut out, b'K');
        esc(&mut out, "", b'8');
        cup(&mut out, 3, 1);
        csi(&mut out, "4", "", b'@');
        csi(&mut out, "4", "", b'P');
        csi(&mut out, "6", "", b'X');
        csi(&mut out, "2", "", b'L');
        csi(&mut out, "2", "", b'M');
        csi0(&mut out, b'g');
        csi(&mut out, "8", " ", b'g');
        osc_bel(&mut out, "52;c;aGVsbG8=");
    }
    reset_style(&mut out);
    esc(&mut out, "(", b'B');
    esc(&mut out, ")", b'B');
    esc(&mut out, "", b'>');
    csi(&mut out, "?12", "", b'l');
    csi0(&mut out, b'J');
    out
}

/// top: alternate screen 1049, reverse for headers, bold, cursor addressing,
/// `CUU`, `EL`, `ED`, plain numbers and bars, CJK in some command names,
/// cursor hidden and shown.
pub fn top(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1049", "", b'h');
    csi(&mut out, "?25", "", b'l');
    for _ in 0..30 {
        cup(&mut out, 1, 1);
        sgr(&mut out, "7");
        text(
            &mut out,
            "top - 03:14:15 up  2:10,  3 users,  load average: 0.42, 0.31, 0.29",
        );
        spaces(&mut out, usize::from(cols) / 3);
        text(&mut out, "Tasks: 187 total");
        csi0(&mut out, b'K');
        reset_style(&mut out);
        text(&mut out, "\r\n");
        text(&mut out, "%Cpu(s):  4.2 us,  1.1 sy,  0.0 ni, 94.7 id");
        csi0(&mut out, b'K');
        text(&mut out, "\r\n");
        sgr(&mut out, "1");
        text(
            &mut out,
            "  PID USER      PR  NI    VIRT    RES  %CPU  %MEM     TIME+ COMMAND",
        );
        csi0(&mut out, b'K');
        reset_style(&mut out);
        for _ in 0..usize::from(rows - 6) {
            text(&mut out, "\r\n");
            text(
                &mut out,
                &format!(
                    "{:>6} {:<9} 20   0 {:>8.1}g {:>6.1}m {:>5.1} {:>5.1} {:>8.2} ",
                    random.below(99999),
                    "user",
                    1.0 + random.below(2000) as f64 / 100.0,
                    1.0 + random.below(900) as f64,
                    random.below(1000) as f64 / 10.0,
                    random.below(100) as f64 / 10.0,
                    random.below(10000) as f64 / 100.0
                ),
            );
            text(
                &mut out,
                ["bash", "node", "日本語", "cargo", "🔥", "Xorg", "pi"][random.below(7)],
            );
            csi0(&mut out, b'K');
        }
        csi(&mut out, &format!("{}", rows - 1), "", b'A');
        csi(&mut out, "1", "", b'B');
        csi(&mut out, "1", "", b'A');
    }
    reset_style(&mut out);
    csi(&mut out, "?25", "", b'h');
    csi(&mut out, "?1049", "", b'l');
    out
}

/// vim: alternate screen 1049, application cursor keys, keypad, DECSTBM for
/// splits, `IL`/`DL`/`ICH`/`DCH`/`ECH`/`SU`/`SD`, tab clears and sets,
/// charset designations with `SO`/`SI`, save/restore cursor, `RI`, `HTS`,
/// RGB and 256 colours, wide and combining text, mouse 1002/1006, bracketed
/// paste 2004, OSC 52, XTVERSION, DECRQSS.
pub fn vim(cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    csi(&mut out, "?1049", "", b'h');
    csi(&mut out, "?1", "", b'h');
    esc(&mut out, "", b'=');
    csi(&mut out, "?1002", "", b'h');
    csi(&mut out, "?1006", "", b'h');
    csi(&mut out, "?2004", "", b'h');
    csi(&mut out, "?25", "", b'l');
    csi0(&mut out, b'H');
    csi0(&mut out, b'J');
    for _ in 0..40 {
        cup(&mut out, 1, 1);
        csi(&mut out, "3g", "", b'g');
        cup(&mut out, 1, 9);
        esc(&mut out, "", b'H');
        csi(&mut out, &format!("1;{}", rows - 2), "", b'r');
        frame(
            &mut out,
            random,
            cols,
            rows - 2,
            usize::from(rows / 4),
            &|random| source_line(random, cols / 3),
            &|out, random| match random.below(8) {
                0 => rgb(out, 38, [u8::try_from(random.below(256)).unwrap(), 120, 0]),
                1 => indexed(out, 38, u8::try_from(random.below(256)).unwrap()),
                2 => sgr(out, "1"),
                3 => sgr(out, "4"),
                4 => sgr(out, "7"),
                5 => sgr(out, "1;38;5;208;48;5;17"),
                6 => sgr(out, "3;9"),
                _ => reset_style(out),
            },
        );
        cup(&mut out, 2, 1);
        csi(&mut out, "3", "", b'L');
        cup(&mut out, 8, 1);
        csi(&mut out, "2", "", b'M');
        cup(&mut out, 12, 4);
        csi(&mut out, "3", "", b'@');
        csi(&mut out, "5", "", b'P');
        csi(&mut out, "9", "", b'X');
        cup(&mut out, 1, 1);
        csi(&mut out, "2", "", b'S');
        csi(&mut out, "2", "", b'T');
        esc(&mut out, "", b'M');
        esc(&mut out, "", b'7');
        cup(&mut out, rows - 1, 1);
        reset_style(&mut out);
        text(&mut out, "  1,1           Top");
        spaces(&mut out, usize::from(cols) / 2);
        text(
            &mut out,
            [
                "[utf-8] unix",
                "[utf-8] unix  42,1  Bot",
                "-- INSERT --",
                "press ENTER",
            ][random.below(4)],
        );
        csi0(&mut out, b'K');
        sgr(&mut out, "1;7");
        text(&mut out, "  Normal  ");
        reset_style(&mut out);
        esc(&mut out, "", b'8');
        // The ruler in the alternate charset once.
        out.push(0x0E);
        text(&mut out, "qwq");
        out.push(0x0F);
        osc_bel(&mut out, "52;+;dmlt");
        csi(&mut out, ">0", "", b'q');
        dcs_st(&mut out, b"$q\"p");
    }
    reset_style(&mut out);
    csi(&mut out, "?2004", "", b'l');
    csi(&mut out, "?1006", "", b'l');
    csi(&mut out, "?1002", "", b'l');
    csi(&mut out, "?25", "", b'h');
    csi(&mut out, "?1049", "", b'l');
    csi(&mut out, "?1", "", b'l');
    out
}

/// The recording of one named case.
pub fn recording(program: &str, cols: u16, rows: u16, random: &mut Random) -> Vec<u8> {
    match program {
        "btop" => btop(cols, rows, random),
        "fzf" => fzf(cols, rows, random),
        "less" => less(cols, rows, random),
        "neovim" => neovim(cols, rows, random),
        "emacs" => emacs(cols, rows, random),
        "top" => top(cols, rows, random),
        "vim" => vim(cols, rows, random),
        other => panic!("no recording for {other}"),
    }
}
