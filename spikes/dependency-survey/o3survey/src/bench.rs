//! `o3survey bench`: builds the corpora and the test certificate, runs the
//! measurement binaries that `build` left in `target/fam/<family>/`, saves
//! their output under `results/<host>/raw/` (with `uptime` and the exact
//! command line) and writes `bench.md`.
//!
//! Every binary pins itself to one core (`--cpu`), so the numbers are
//! "per core". Client and server share that core in the TLS, QUIC and ssh
//! measurements. Plain timing loops, three rounds; the median and the best.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{must, uptime, Ctx, Family};

/// Where a family's host binary is after `build`.
fn bin(ctx: &Ctx, family: &str, name: &str) -> PathBuf {
    ctx.target(family).join("x86_64-unknown-linux-gnu").join("release").join(name)
}

struct Run {
    family: &'static str,
    key: String,
    args: Vec<String>,
}

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.into())
}

pub fn run_all(ctx: &Ctx, fams: &[Family]) {
    let corpus = crate::corpus::make(ctx);
    let raw_dir = ctx.results.join("raw");
    std::fs::create_dir_all(&raw_dir).unwrap();

    // A throwaway self-signed Ed25519 certificate, as a non-CA leaf so that
    // rustls's verifier accepts it as its own trust anchor.
    let o3 = ctx.root.join("target").join("o3");
    std::fs::create_dir_all(&o3).unwrap();
    let (cert, key) = (o3.join("cert.pem"), o3.join("key.pem"));
    if !cert.exists() {
        must(
            &o3,
            "openssl",
            &[
                "req", "-x509", "-newkey", "ed25519", "-nodes", "-keyout", "key.pem", "-out", "cert.pem", "-days", "3650", "-subj",
                "/CN=localhost", "-addext", "subjectAltName=DNS:localhost", "-addext", "basicConstraints=critical,CA:FALSE",
            ],
        );
    }
    let s = |p: &Path| p.to_str().unwrap().to_string();

    let cpu = env_or("O3_CPU", "2");
    let rounds = env_or("O3_ROUNDS", "3");
    let handshakes = env_or("O3_HANDSHAKES", "2000");
    let bytes = env_or("O3_BYTES", &(2u64 << 30).to_string());
    let connects = env_or("O3_CONNECTS", "500");

    let mut runs: Vec<Run> = Vec::new();
    for p in ["ring", "aws-lc-rs", "rustcrypto"] {
        runs.push(Run {
            family: Box::leak(format!("tls-{p}").into_boxed_str()),
            key: format!("tls-{p}"),
            args: vec![
                "--cert".into(), s(&cert), "--key".into(), s(&key), "--cpu".into(), cpu.clone(), "--rounds".into(), rounds.clone(),
                "--handshakes".into(), handshakes.clone(), "--bytes".into(), bytes.clone(),
            ],
        });
    }
    for p in ["prims", "prims-slow", "prims-native", "prims-slow-native"] {
        runs.push(Run { family: Box::leak(p.to_string().into_boxed_str()), key: p.to_string(), args: vec![cpu.clone()] });
    }
    for p in ["ring", "aws-lc-rs"] {
        for c in ["chacha20-poly1305@openssh.com", "aes128-gcm@openssh.com", "aes256-gcm@openssh.com"] {
            runs.push(Run {
                family: Box::leak(format!("ssh-{p}").into_boxed_str()),
                key: format!("ssh-{p}-{c}"),
                args: vec![
                    "--cpu".into(), cpu.clone(), "--rounds".into(), rounds.clone(), "--connects".into(), connects.clone(), "--bytes".into(),
                    "536870912".into(), "--cipher".into(), c.into(),
                ],
            });
        }
    }
    for c in ["code", "scrollback"] {
        runs.push(Run {
            family: "lib-compress",
            key: format!("compress-{c}"),
            args: vec!["compress".into(), "--corpus".into(), s(&corpus.join(format!("{c}.bin"))), "--cpu".into(), cpu.clone(), "--rounds".into(), rounds.clone()],
        });
    }
    for h in ["onig", "fancy", "ts"] {
        runs.push(Run {
            family: Box::leak(format!("lib-highlight-{h}").into_boxed_str()),
            key: format!("highlight-{h}"),
            args: vec!["highlight".into(), "--dir".into(), s(&corpus.join("src")), "--cpu".into(), cpu.clone(), "--rounds".into(), rounds.clone()],
        });
    }

    let mut outputs: Vec<(String, String)> = Vec::new();
    for r in &runs {
        let Some(fam) = fams.iter().find(|f| f.name == r.family) else {
            eprintln!("  {}: unknown family", r.key);
            continue;
        };
        let b = bin(ctx, r.family, fam.bin);
        if !b.exists() {
            eprintln!("  {}: binary missing ({}); run `o3survey build` first", r.key, b.display());
            continue;
        }
        let args: Vec<&str> = r.args.iter().map(String::as_str).collect();
        println!("running {} …", r.key);
        let before = uptime();
        let out = std::process::Command::new(&b).args(&args).output().expect("run bench binary");
        let text = format!(
            "$ {} {}\nuptime before: {}\nuptime after:  {}\n{}\n{}",
            b.display(),
            args.join(" "),
            before,
            uptime(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::write(raw_dir.join(format!("{}.txt", r.key)), &text).unwrap();
        outputs.push((r.key.clone(), text));
    }

    let md = report(ctx, &outputs, &corpus);
    std::fs::write(ctx.results.join("bench.md"), md).unwrap();
    println!("wrote {}", ctx.results.join("bench.md").display());
}

/// Every numeric RESULT line of one run: key → (value, attributes).
type Parsed = BTreeMap<String, Vec<(String, f64, Vec<(String, String)>)>>;

fn parse(text: &str) -> Vec<(String, f64, Vec<(String, String)>)> {
    text.lines()
        .filter(|l| l.starts_with("RESULT "))
        .filter_map(|l| {
            let mut parts = l[7..].split(' ');
            let (k, v) = parts.next()?.split_once('=')?;
            let v = v.parse::<f64>().ok()?;
            let attrs = parts.filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_string(), v.trim_matches('"').to_string())).collect();
            Some((k.to_string(), v, attrs))
        })
        .collect()
}

fn get<'a>(p: &'a Parsed, run: &str, key: &str) -> Option<(f64, &'a [(String, String)])> {
    p.get(run)?.iter().rev().find(|(k, _, _)| k == key).map(|(_, v, a)| (*v, a.as_slice()))
}

fn attr(a: &[(String, String)], k: &str) -> String {
    a.iter().find(|(k2, _)| k2 == k).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn fmt(v: Option<(f64, &[(String, String)])>, decimals: usize, best: bool) -> String {
    match v {
        Some((v, a)) => {
            let b = attr(a, "best");
            if best && !b.is_empty() { format!("{v:.decimals$} (best {b})") } else { format!("{v:.decimals$}") }
        }
        None => "–".into(),
    }
}

fn raw(outputs: &[(String, String)], run: &str, prefix: &str) -> Vec<String> {
    outputs
        .iter()
        .find(|(k, _)| k == run)
        .map(|(_, t)| t.lines().filter(|l| l.starts_with(prefix)).map(|l| l[prefix.len()..].trim().to_string()).collect())
        .unwrap_or_default()
}

fn report(ctx: &Ctx, outputs: &[(String, String)], corpus: &Path) -> String {
    let p: Parsed = outputs.iter().map(|(k, t)| (k.clone(), parse(t))).collect();
    let g = |run: &str, key: &str| get(&p, run, key);
    let ci = crate::corpus::info(corpus);
    let mut md = String::new();
    md.push_str("# Measurements\n\n");
    md.push_str(&format!(
        "On `{}`. {}. Plain timing loops, three rounds; medians, the best round in brackets. One core throughout ({}); in the TLS, QUIC and ssh rows client and server share that core, so one handshake's cost includes both sides and one MB/s includes encrypting and decrypting. Raw outputs with the exact command lines and `uptime` are in `raw/`. Produced by `cargo run --release -p o3survey -- bench`.\n\n",
        crate::hostname(),
        ci,
        crate::machine::one_line()
    ));

    md.push_str("## TLS 1.3 and QUIC through rustls 0.23 and quinn 0.11, per crypto provider\n\n");
    let tls = ["tls-ring", "tls-aws-lc-rs", "tls-rustcrypto"];
    md.push_str("| measurement | ring (assembly + C) | aws-lc-rs (C + assembly) | rustls-rustcrypto (Rust) |\n|---|---:|---:|---:|\n");
    for (label, key, d) in [
        ("bare pipe: exchanges/s, no TLS (the floor to subtract)", "pipe-exchange-median", 0),
        ("TLS handshakes/s, AES-256-GCM", "tls-handshake-median[TLS13_AES_256_GCM_SHA384]", 0),
        ("TLS handshakes/s, AES-128-GCM", "tls-handshake-median[TLS13_AES_128_GCM_SHA256]", 0),
        ("TLS handshakes/s, ChaCha20-Poly1305", "tls-handshake-median[TLS13_CHACHA20_POLY1305_SHA256]", 0),
        ("resumed handshakes/s, AES-256-GCM", "tls-resume-median[TLS13_AES_256_GCM_SHA384]", 0),
        ("resumed handshakes/s, AES-128-GCM", "tls-resume-median[TLS13_AES_128_GCM_SHA256]", 0),
        ("resumed handshakes/s, ChaCha20-Poly1305", "tls-resume-median[TLS13_CHACHA20_POLY1305_SHA256]", 0),
        ("TLS MB/s, AES-256-GCM, 16 KiB records", "tls-throughput-median[TLS13_AES_256_GCM_SHA384,16384]", 0),
        ("TLS MB/s, AES-128-GCM, 16 KiB records", "tls-throughput-median[TLS13_AES_128_GCM_SHA256,16384]", 0),
        ("TLS MB/s, ChaCha20-Poly1305, 16 KiB records", "tls-throughput-median[TLS13_CHACHA20_POLY1305_SHA256,16384]", 0),
        ("TLS MB/s, AES-256-GCM, 1 KiB records", "tls-throughput-median[TLS13_AES_256_GCM_SHA384,1024]", 0),
        ("TLS MB/s, AES-128-GCM, 1 KiB records", "tls-throughput-median[TLS13_AES_128_GCM_SHA256,1024]", 0),
        ("TLS MB/s, ChaCha20-Poly1305, 1 KiB records", "tls-throughput-median[TLS13_CHACHA20_POLY1305_SHA256,1024]", 0),
    ] {
        md.push_str(&format!("| {label} | {} | {} | {} |\n", fmt(g(tls[0], key), d, true), fmt(g(tls[1], key), d, true), fmt(g(tls[2], key), d, true)));
    }
    md.push_str("| QUIC connects/s (connect only, new client endpoint each time) | ");
    for run in tls {
        let v = g(run, "quic-connect").map(|(v, _)| format!("{v:.0}")).unwrap_or_else(|| "not possible: quinn-proto 0.11 accepts only ring or aws-lc-rs suites".into());
        md.push_str(&format!("{v} | "));
    }
    md.push_str("\n| QUIC exchanges/s (connect + 1 byte each way + close) | ");
    for run in tls {
        md.push_str(&format!("{} | ", fmt(g(run, "quic-exchange"), 0, false)));
    }
    md.push_str("\n| QUIC MB/s (one stream, 16 KiB writes, UDP loopback) | ");
    for run in tls {
        md.push_str(&format!("{} | ", fmt(g(run, "quic-throughput"), 0, false)));
    }
    md.push('\n');

    md.push_str("\n## The primitives behind them, one operation at a time (one core)\n\n");
    md.push_str("`prims` is the RustCrypto generation rustls-rustcrypto uses with the dalek crates' precomputed tables; `prims-slow` without them; `-native` is the same binary built with `-C target-cpu=native`. The RustCrypto cipher crates have no feature to switch their SIMD paths off (they are always compiled in and picked at run time), so there is no \"without intrinsics\" column for the ciphers.\n\n");
    md.push_str("| operation | ring | aws-lc-rs | RustCrypto | RustCrypto, no tables | RustCrypto, native | RustCrypto, no tables, native |\n|---|---:|---:|---:|---:|---:|---:|\n");
    for (label, key, unit, d) in [
        ("X25519: two key pairs, two public keys, one shared secret", "x25519", "per second", 0),
        ("Ed25519 sign, 32-byte message", "ed25519-sign", "per second", 0),
        ("Ed25519 verify", "ed25519-verify", "per second", 0),
        ("AES-128-GCM seal, 16 KiB record", "aes128gcm-seal", "MB/s", 0),
        ("AES-256-GCM seal, 16 KiB record", "aes256gcm-seal", "MB/s", 0),
        ("ChaCha20-Poly1305 seal, 16 KiB record", "chacha20poly1305-seal", "MB/s", 0),
        ("AES-128-GCM open, 16 KiB record", "aes128gcm-open", "MB/s", 0),
        ("AES-256-GCM open, 16 KiB record", "aes256gcm-open", "MB/s", 0),
        ("ChaCha20-Poly1305 open, 16 KiB record", "chacha20poly1305-open", "MB/s", 0),
        ("ML-KEM-768 key generation", "mlkem768-keygen", "per second", 0),
        ("ML-KEM-768 encapsulation", "mlkem768-encaps", "per second", 0),
        ("ML-KEM-768 decapsulation", "mlkem768-decaps", "per second", 0),
    ] {
        let cell = |run: &str, b: &str| g(run, &format!("{key}[{b}]")).map(|(v, a)| format!("{v:.d$} (best {})", attr(a, "best"))).unwrap_or_else(|| "–".into());
        md.push_str(&format!(
            "| {label} ({unit}) | {} | {} | {} | {} | {} | {} |\n",
            cell("prims", "ring"),
            cell("prims", "aws-lc-rs"),
            cell("prims", " rustcrypto"),
            cell("prims-slow", " rustcrypto"),
            cell("prims-native", " rustcrypto"),
            cell("prims-slow-native", " rustcrypto")
        ));
    }

    md.push_str("\n## ssh through russh 0.66 (client and server in one process, in-memory stream)\n\n");
    let ssh = [
        "ssh-ring-chacha20-poly1305@openssh.com",
        "ssh-ring-aes128-gcm@openssh.com",
        "ssh-ring-aes256-gcm@openssh.com",
        "ssh-aws-lc-rs-chacha20-poly1305@openssh.com",
        "ssh-aws-lc-rs-aes128-gcm@openssh.com",
        "ssh-aws-lc-rs-aes256-gcm@openssh.com",
    ];
    md.push_str("| measurement | ring, chacha20-poly1305 | ring, aes128-gcm | ring, aes256-gcm | aws-lc-rs, chacha20-poly1305 | aws-lc-rs, aes128-gcm | aws-lc-rs, aes256-gcm |\n|---|---:|---:|---:|---:|---:|---:|\n");
    md.push_str(&format!("| connects/s (key exchange + auth none + channel open/close) | {} |\n", ssh.iter().map(|r| fmt(g(r, "ssh-connect-median"), 0, true)).collect::<Vec<_>>().join(" | ")));
    md.push_str(&format!("| MB/s, server → client, 32 KiB writes | {} |\n", ssh.iter().map(|r| fmt(g(r, "ssh-throughput-median"), 0, true)).collect::<Vec<_>>().join(" | ")));

    md.push_str("\n## Compression\n\n");
    md.push_str("MB/s of input to compress and of output to decompress. Ratio is compressed size / original size.\n\n");
    md.push_str("| measurement | zstd 0.14 (C) | ruzstd 0.9 (Rust) | lz4_flex 0.14 (Rust) |\n|---|---:|---:|---:|\n");
    for (label, c) in [("code corpus", "compress-code"), ("scrollback corpus", "compress-scrollback")] {
        let three = |key: &str, ks: &[&str]| -> String {
            ks.iter().map(|k| fmt(g(c, &format!("{key}[{k}]")), 0, false)).collect::<Vec<_>>().join(" | ")
        };
        md.push_str(&format!("| {label}: compress MB/s | {} | {} | {} |\n", three("compress", &["zstd-1", "zstd-3", "zstd-19"]), three("compress", &["ruzstd-fastest"]), three("compress", &["lz4_flex"])));
        md.push_str(&format!("| {label}: decompress MB/s | {} | {} | {} |\n", three("decompress", &["zstd-3"]), three("decompress", &["ruzstd-of-zstd-3"]), three("decompress", &["lz4_flex"])));
        let ratios = raw(outputs, c, "RESULT ratio ");
        let pick = |w: &str| ratios.iter().filter(|r| r.starts_with(w)).cloned().collect::<Vec<_>>().join(", ");
        md.push_str(&format!("| {label}: ratio | {} | {} | {} |\n", pick("zstd-3"), pick("ruzstd"), pick("lz4")));
    }

    md.push_str("\n## Syntax highlighting\n\n");
    md.push_str("MB/s of source while highlighting every line of the 800 Rust files of the `src` corpus.\n\n");
    md.push_str("| engine | MB/s | definitions loaded |\n|---|---:|---|\n");
    for (run, label) in [
        ("highlight-onig", "syntect 5.3 with onig (C)"),
        ("highlight-fancy", "syntect 5.3 with fancy-regex (Rust)"),
        ("highlight-ts", "tree-sitter 0.27 + tree-sitter-rust 0.24 (C)"),
    ] {
        let o = p.get(run);
        let speed = o
            .map(|o| {
                o.iter()
                    .filter(|(k, _, _)| k.starts_with("highlight[") || k.starts_with("parse["))
                    .map(|(k, v, _)| format!("{} = {v:.0}", k.trim_start_matches("highlight[").trim_start_matches("parse[").trim_end_matches(']')))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let backend = raw(outputs, run, "RESULT syntect-backend").first().cloned().unwrap_or_default();
        md.push_str(&format!("| {label} | {speed} | {backend} |\n"));
    }
    let _ = ctx;
    md
}
