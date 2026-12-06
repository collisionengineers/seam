//! The corpora the compression and highlighting benches run on. Both are
//! built from files that exist on every machine with the same toolchain and
//! the same `Cargo.lock`, so two machines measure the same bytes.
//!
//! * `code.bin`: 32 MiB of Rust source, being the first `.rs` files of the
//!   standard library sources (`rust-src`, in path order): the kind of text a
//!   terminal shows when a project is being worked on.
//! * `scrollback.bin`: 32 MiB of synthetic terminal output made with a fixed
//!   seed: timestamps, log lines with numbers, compiler-style messages, some
//!   ANSI escape sequences, and lines of code between them.
//! * `src/`: 800 Rust files of the same sources, for the highlighting bench.

use std::path::{Path, PathBuf};

use crate::Ctx;

/// A tiny deterministic generator (xorshift), so the scrollback corpus is the
/// same bytes everywhere.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

pub const SIZE: usize = 32 << 20;

fn rust_sources() -> Vec<PathBuf> {
    // rust-src first; the registry otherwise.
    let sysroot = std::process::Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let lib = Path::new(&sysroot).join("lib/rustlib/src/rust/library");
    let root = if lib.is_dir() {
        lib
    } else {
        let home = std::env::var("CARGO_HOME").unwrap_or_else(|_| format!("{}/.cargo", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(home).join("registry/src")
    };
    let mut v = Vec::new();
    fn walk(d: &Path, v: &mut Vec<PathBuf>, depth: usize) {
        if depth > 12 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(d) else { return };
        let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n == "target" || n == ".git") {
                    continue;
                }
                walk(&p, v, depth + 1);
            } else if p.extension().is_some_and(|e| e == "rs") {
                v.push(p);
            }
        }
    }
    walk(&root, &mut v, 0);
    v
}

pub fn make(ctx: &Ctx) -> PathBuf {
    let dir = ctx.root.join("target").join("o3").join("corpus");
    if dir.join("code.bin").exists() && dir.join("scrollback.bin").exists() && dir.join("src").is_dir() {
        return dir;
    }
    std::fs::create_dir_all(dir.join("src")).unwrap();
    println!("building corpora in {} …", dir.display());
    let files = rust_sources();
    assert!(!files.is_empty(), "no Rust sources found for the corpus");

    let mut code = Vec::with_capacity(SIZE + (1 << 20));
    let mut used = Vec::new();
    for p in &files {
        let b = std::fs::read(p).unwrap_or_default();
        code.extend_from_slice(format!("// {}\n", p.display()).into_bytes().as_slice());
        code.extend_from_slice(&b);
        used.push(p.clone());
        if code.len() >= SIZE {
            break;
        }
    }
    code.truncate(SIZE);
    std::fs::write(dir.join("code.bin"), &code).unwrap();
    let base = files[0].parent().unwrap().parent().unwrap().parent().unwrap();
    for p in used.iter().take(800) {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let rel = p.parent().unwrap().strip_prefix(base).unwrap_or(p.parent().unwrap());
        let to = dir.join("src").join(rel);
        std::fs::create_dir_all(&to).unwrap();
        std::fs::copy(p, to.join(name)).unwrap();
    }

    let mut g = Lcg(0x9E37_79B9_7F4A_7C15);
    let words = ["worker", "task", "frame", "handshake", "journal", "pane", "mesh", "relay", "socket", "buffer", "session", "commit", "stream", "packet", "thread", "channel"];
    let mut sb = Vec::with_capacity(SIZE + (1 << 20));
    let w = |g: &mut Lcg| words[g.below(words.len() as u64) as usize];
    while sb.len() < SIZE {
        let kind = g.below(100);
        let t = 1_700_000_000u64 + g.below(100_000);
        let (h, m, s) = ((t / 3600) % 24, (t / 60) % 60, t % 60);
        match kind {
            0..=39 => sb.extend_from_slice(
                format!(
                    "2026-12-05T{h:02}:{m:02}:{s:02}.{:#05} INFO  [{}-{}] {} {} finished in {}.{:#03} ms ({} bytes, {} items)\n",
                    g.below(100_000), w(&mut g), g.below(9), ["handled", "skipped", "cached", "retried", "merged"][g.below(5) as usize], w(&mut g), g.below(50_000), g.below(1000), g.below(1_000_000), g.below(500)
                )
                .into_bytes()
                .as_slice(),
            ),
            40..=59 => sb.extend_from_slice(
                format!(
                    "   Compiling {} v{}.{:#02}.{} ({}{})\n",
                    ["seam", "seam-vt", "seam-store", "tokio", "serde_json", "anyhow"][g.below(6) as usize],
                    g.below(9),
                    g.below(90),
                    g.below(30),
                    "~/seam/",
                    ["crates/seam-vt", "crates/seam-store", "crates/seam"][g.below(3) as usize]
                )
                .into_bytes()
                .as_slice(),
            ),
            60..=74 => sb.extend_from_slice(
                format!(
                    "error[E{:04}]: mismatched types\n   --> crates/seam/src/{}.rs:{}:{}\n   |     let n: u32 = \"x\";\n   |             ---   ^^^ expected `u32`, found `&str`\n   |\n   = note: expected type `u32`\n              found type `&str`\n",
                    1000 + g.below(800), w(&mut g), 1 + g.below(2000), 1 + g.below(80)
                )
                .into_bytes()
                .as_slice(),
            ),
            75..=89 => sb.extend_from_slice(format!("    let {} = {}::{}({});\n", w(&mut g), ["seam", "std", "tokio", "rustls"][g.below(4) as usize], w(&mut g), g.below(1024)).into_bytes().as_slice()),
            _ => sb.extend_from_slice(
                format!(
                    "\x1b[{};{}H\x1b[2J\x1b[1;34mseam\x1b[0m ▸ {} ▸ {}   \x1b[7m 1:node \x1b[27m\n\r{:#06x}  {} {}\n",
                    1 + g.below(50), 1 + g.below(200), w(&mut g), w(&mut g), g.below(0xffff), g.next(), g.next()
                )
                .into_bytes()
                .as_slice(),
            ),
        }
    }
    sb.truncate(SIZE);
    std::fs::write(dir.join("scrollback.bin"), &sb).unwrap();
    std::fs::write(dir.join("README.txt"), format!("corpus made from {} Rust source files under {}; {}\n", used.len(), files[0].display(), rustc_version())).unwrap();
    dir
}

fn rustc_version() -> String {
    std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn info(corpus: &Path) -> String {
    let n = std::fs::read_dir(corpus.join("src")).map(|d| d.count()).unwrap_or(0);
    let readme = std::fs::read_to_string(corpus.join("README.txt")).unwrap_or_default();
    format!("Corpora: `code.bin` and `scrollback.bin` ({} MiB each) and {n} files in `src/`. {}", SIZE >> 20, readme.trim())
}
