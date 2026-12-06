//! Compression and syntax highlighting on one corpus, one core. Plain timing
//! loops, `rounds` times (median and best reported).
//!
//! * `lib-bench compress --corpus FILE [--rounds N]`: every compression
//!   library enabled at build time compresses and decompresses the file.
//!   Reported: MB/s of input, and the ratio (compressed / original).
//! * `lib-bench highlight --dir DIR [--rounds N]`: every highlighting engine
//!   enabled at build time highlights all `.rs` files under DIR. Reported:
//!   MB/s of source, and for syntect how many syntax definitions loaded (the
//!   pure-Rust regex backend keeps the ones whose patterns it can run).
//!
//! Output: `RESULT key=value ...` lines.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn pin(cpu: usize) {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        let rc = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        assert_eq!(rc, 0, "sched_setaffinity failed");
    }
}

fn mbs(bytes: usize, secs: f64) -> f64 {
    bytes as f64 / secs / 1e6
}

fn median(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[v.len() / 2], v[v.len() - 1])
}

/// Time `f` over `rounds`; print one RESULT line with the median and the best.
fn timed(what: &str, unit: &str, rounds: usize, mut f: impl FnMut() -> f64) {
    let mut v = Vec::new();
    for _ in 0..rounds {
        v.push(f());
    }
    let (m, best) = median(&mut v);
    println!("RESULT {what}={m:.0} best={best:.0}");
    println!("  {what:<34} {m:>10.0}  {unit}  (best {best:.0})");
}

// ---------- compression ----------

#[allow(unused_variables, unused_mut)]
fn compress(corpus: &Path, rounds: usize) {
    let data = std::fs::read(corpus).unwrap();
    let n = data.len();
    println!("RESULT corpus_bytes={n}");
    let mut ratios: Vec<String> = Vec::new();

    #[cfg(feature = "zstd")]
    for level in [1, 3, 19] {
        let out = zstd::bulk::compress(&data, level).unwrap();
        assert_eq!(zstd::bulk::decompress(&out, n).unwrap(), data, "zstd round trip");
        ratios.push(format!("zstd-{level}: ratio={:.4}", out.len() as f64 / n as f64));
        let out_c = out.clone();
        timed(&format!("compress[zstd-{level}]"), "MB/s of input; zstd (C)", rounds, || {
            let t = Instant::now();
            black_box(zstd::bulk::compress(&data, level).unwrap());
            mbs(n, t.elapsed().as_secs_f64())
        });
        timed(&format!("decompress[zstd-{level}]"), "MB/s of output; zstd (C)", rounds, || {
            let t = Instant::now();
            black_box(zstd::bulk::decompress(&out_c, n).unwrap());
            mbs(n, t.elapsed().as_secs_f64())
        });
    }

    #[cfg(feature = "ruzstd")]
    {
        use ruzstd::encoding::CompressionLevel;
        let out = ruzstd::encoding::compress_to_vec(&data[..], CompressionLevel::Fastest);
        let mut back = Vec::with_capacity(n);
        let mut dec = ruzstd::decoding::StreamingDecoder::new(&out[..]).unwrap();
        std::io::Read::read_to_end(&mut dec, &mut back).unwrap();
        assert_eq!(back, data, "ruzstd round trip");
        ratios.push(format!("ruzstd-fastest: ratio={:.4}", out.len() as f64 / n as f64));
        timed("compress[ruzstd-fastest]", "MB/s of input; ruzstd (Rust)", rounds, || {
            let t = Instant::now();
            black_box(ruzstd::encoding::compress_to_vec(&data[..], CompressionLevel::Fastest));
            mbs(n, t.elapsed().as_secs_f64())
        });
        timed("decompress[ruzstd-fastest]", "MB/s of output; ruzstd (Rust) reading its own frame", rounds, || {
            let t = Instant::now();
            let mut back = Vec::with_capacity(n);
            let mut dec = ruzstd::decoding::StreamingDecoder::new(&out[..]).unwrap();
            std::io::Read::read_to_end(&mut dec, &mut back).unwrap();
            mbs(n, t.elapsed().as_secs_f64())
        });
        // ruzstd decoding a frame made by the C zstd (level 3): the mix we
        // would have if files were written by zstd elsewhere and read by Rust.
        #[cfg(feature = "zstd")]
        {
            let z3 = zstd::bulk::compress(&data, 3).unwrap();
            timed("decompress[ruzstd-of-zstd-3]", "MB/s of output; ruzstd (Rust) reading a zstd-3 frame", rounds, || {
                let t = Instant::now();
                let mut back = Vec::with_capacity(n);
                let mut dec = ruzstd::decoding::StreamingDecoder::new(&z3[..]).unwrap();
                std::io::Read::read_to_end(&mut dec, &mut back).unwrap();
                mbs(n, t.elapsed().as_secs_f64())
            });
        }
    }

    #[cfg(feature = "lz4")]
    {
        use std::io::{Read, Write};
        let mut enc = lz4_flex::frame::FrameEncoder::new(Vec::new());
        enc.write_all(&data).unwrap();
        let out = enc.finish().unwrap();
        let mut back = Vec::with_capacity(n);
        lz4_flex::frame::FrameDecoder::new(&out[..]).read_to_end(&mut back).unwrap();
        assert_eq!(back, data, "lz4 round trip");
        ratios.push(format!("lz4_flex: ratio={:.4}", out.len() as f64 / n as f64));
        timed("compress[lz4_flex]", "MB/s of input; lz4_flex frame (Rust)", rounds, || {
            let t = Instant::now();
            let mut enc = lz4_flex::frame::FrameEncoder::new(Vec::new());
            enc.write_all(&data).unwrap();
            black_box(enc.finish().unwrap());
            mbs(n, t.elapsed().as_secs_f64())
        });
        timed("decompress[lz4_flex]", "MB/s of output; lz4_flex frame (Rust)", rounds, || {
            let t = Instant::now();
            let mut back = Vec::with_capacity(n);
            lz4_flex::frame::FrameDecoder::new(&out[..]).read_to_end(&mut back).unwrap();
            mbs(n, t.elapsed().as_secs_f64())
        });
    }

    for line in ratios {
        println!("RESULT ratio {line}");
    }
}

// ---------- highlighting ----------

const COMMON: &[&str] = &[
    "rs", "py", "js", "ts", "go", "c", "h", "cpp", "hpp", "cs", "java", "kt", "rb", "php", "swift", "sh", "bash", "zsh", "ps1", "json", "yaml",
    "yml", "toml", "xml", "html", "css", "scss", "sql", "md", "haskell", "ex", "erl", "lua", "nim", "zig", "scala", "dockerfile", "makefile", "cmake",
    "nix",
];

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, v: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, v);
            } else if p.extension().is_some_and(|e| e == "rs") {
                v.push(p);
            }
        }
    }
    let mut v = Vec::new();
    walk(dir, &mut v);
    v
}

#[allow(unused_variables)]
fn highlight(dir: &Path, rounds: usize) {
    let files = rust_files(dir);
    let sources: Vec<String> = files.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect();
    let bytes: usize = sources.iter().map(String::len).sum();
    let lines: usize = sources.iter().map(|s| s.lines().count()).sum();
    println!("RESULT files={} bytes={bytes} lines={lines}", files.len());

    #[cfg(any(feature = "onig", feature = "fancy"))]
    {
        let t = Instant::now();
        let ss = syntect::parsing::SyntaxSet::load_defaults_newlines();
        let load = t.elapsed().as_secs_f64();
        let missing: Vec<&str> = COMMON.iter().copied().filter(|ext| ss.find_syntax_by_extension(ext).is_none()).collect();
        let backend = if cfg!(feature = "onig") { "onig (C)" } else { "fancy-regex (Rust)" };
        let n_syntax = ss.syntaxes().len();
        println!("RESULT syntect-backend={backend:?} syntaxes={n_syntax} missing={missing:?} load_secs={load:.3}");
        let theme = &syntect::highlighting::ThemeSet::load_defaults().themes["InspiredGitHub"];
        let label = backend.replace(['(', ')'], "");
        timed(&format!("highlight[syntect-{label}]"), "MB/s of Rust source; every line highlighted with the InspiredGitHub theme", rounds, || {
            let t = Instant::now();
            let mut out = 0usize;
            for src in &sources {
                let syntax = ss.find_syntax_by_extension("rs").unwrap();
                let mut h = syntect::easy::HighlightLines::new(syntax, theme);
                for line in src.lines() {
                    out += h.highlight_line(line, &ss).unwrap().len();
                }
            }
            black_box(out);
            mbs(bytes, t.elapsed().as_secs_f64())
        });
    }

    #[cfg(feature = "ts")]
    {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut cfg = tree_sitter_highlight::HighlightConfiguration::new(
            tree_sitter_rust::LANGUAGE.into(),
            "rust",
            tree_sitter_rust::HIGHLIGHTS_QUERY,
            tree_sitter_rust::INJECTIONS_QUERY,
            "",
        )
        .unwrap();
        // The capture names of tree-sitter-rust's highlights.scm.
        cfg.configure(&[
            "attribute", "comment", "comment.documentation", "constant", "constant.builtin", "constructor", "escape", "function", "function.macro",
            "function.method", "keyword", "label", "operator", "property", "punctuation.bracket", "punctuation.delimiter", "string", "type",
            "type.builtin", "variable.builtin", "variable.parameter",
        ]);
        let srcs: Vec<&[u8]> = sources.iter().map(String::as_bytes).collect();
        timed(
            "parse[tree-sitter-rust]",
            "MB/s of Rust source; parse only; tree-sitter 0.27 runtime + tree-sitter-rust (C)",
            rounds,
            || {
                let t = Instant::now();
                let mut n = 0usize;
                for s in &srcs {
                    n += parser.parse(s, None).unwrap().root_node().child_count() as usize;
                }
                black_box(n);
                mbs(bytes, t.elapsed().as_secs_f64())
            },
        );
        timed("highlight[tree-sitter-rust]", "MB/s of Rust source; parse + highlights query", rounds, || {
            let t = Instant::now();
            let mut hl = tree_sitter_highlight::Highlighter::new();
            let mut n = 0usize;
            for s in &srcs {
                for ev in hl.highlight(&cfg, s, None, None, |_| None).unwrap() {
                    if let tree_sitter_highlight::HighlightEvent::HighlightStart(_) = ev.unwrap() {
                        n += 1;
                    }
                }
            }
            black_box(n);
            mbs(bytes, t.elapsed().as_secs_f64())
        });
    }
}

fn main() {
    let mut cpu = 2usize;
    let mut rounds = 3usize;
    let mut mode = String::new();
    let mut path = PathBuf::new();
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "compress" | "highlight" => mode = arg,
            "--corpus" | "--dir" => path = PathBuf::from(it.next().expect("path")),
            "--rounds" => rounds = it.next().unwrap().parse().unwrap(),
            "--cpu" => cpu = it.next().unwrap().parse().unwrap(),
            other => panic!("unknown argument {other}"),
        }
    }
    pin(cpu);
    match mode.as_str() {
        "compress" => compress(&path, rounds),
        "highlight" => highlight(&path, rounds),
        other => panic!("mode must be compress or highlight, not {other:?}"),
    }
}
