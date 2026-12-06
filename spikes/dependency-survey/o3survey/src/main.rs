//! The dependency survey for O3 (issue #34): what is not Rust inside each
//! candidate, why, and what avoiding it costs. One binary, four commands:
//!
//! * `o3survey scan`   resolve every family's dependency tree and inspect
//!                      each crate's sources for C, C++ and assembly
//! * `o3survey build`  clean release build of every family with `-j 4`: time
//!                      and size, for glibc and (where it makes sense) static
//!                      musl; for the TLS backends also musl with no C toolchain
//! * `o3survey bench`  run the measurement binaries (TLS, QUIC, ssh,
//!                      primitives, compression, highlighting), with `uptime`
//! * `o3survey all`    the three above, into `results/<hostname>/`
//!
//! A "family" is one small crate under `families/` (or one of the bench
//! crates with one feature set) that stands for one line of the candidate
//! table in `plans/02-repo-and-toolchain.md`.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

mod bench;
mod build;
mod corpus;
mod machine;
mod scan;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

/// How a family is built.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Build {
    /// Resolved and inspected only.
    None,
    /// Clean release build for the host, time and size measured.
    Host,
    /// The same, plus a static musl build.
    HostAndMusl,
    /// The same, plus a musl build with no C compiler (does it still build?).
    HostAndMuslNoCc,
}

/// One line of the candidate table.
pub struct Family {
    pub name: &'static str,
    /// Directory of the crate, relative to the spike root.
    pub dir: &'static str,
    /// Cargo features (of the crate in `dir`); empty = default features.
    pub features: &'static [&'static str],
    /// Extra `RUSTFLAGS`.
    pub rustflags: &'static str,
    pub build: Build,
    /// The binary the build produces, when `build` is not `None`.
    pub bin: &'static str,
    pub group: &'static str,
}

macro_rules! fam {
    ($name:literal, $build:expr, $group:literal) => {
        Family {
            name: $name,
            dir: concat!("families/", $name),
            features: &[],
            rustflags: "",
            build: $build,
            bin: concat!("f-", $name),
            group: $group,
        }
    };
}

/// The families, in the order of the tables.
pub fn families() -> Vec<Family> {
    vec![
        fam!("base", Build::HostAndMusl, "runtime"),
        fam!("postcard", Build::HostAndMusl, "runtime"),
        fam!("rmp", Build::Host, "runtime"),
        fam!("schemars", Build::Host, "runtime"),
        fam!("redb", Build::HostAndMusl, "runtime"),
        fam!("fjall", Build::Host, "runtime"),
        fam!("tantivy", Build::Host, "runtime"),
        fam!("tantivy-pure", Build::HostAndMusl, "runtime"),
        fam!("vte", Build::Host, "runtime"),
        fam!("rustix-default", Build::HostAndMusl, "runtime"),
        fam!("rustix-libc", Build::Host, "runtime"),
        fam!("landlock-seccompiler", Build::HostAndMusl, "runtime"),
        fam!("portable-pty", Build::Host, "runtime"),
        fam!("http-hyper-rustls-ring", Build::Host, "runtime"),
        fam!("http-reqwest-default", Build::Host, "runtime"),
        fam!("http-reqwest-ring", Build::Host, "runtime"),
        // measurement binaries (sizes are still recorded; they carry several libraries each)
        tls("tls-ring", &["ring"]),
        tls("tls-aws-lc-rs", &["aws-lc-rs"]),
        tls("tls-rustcrypto", &["rustcrypto"]),
        tls("tls-rustcrypto-tls-only", &["rustcrypto-tls-only"]),
        Family { name: "prims", dir: "prims-bench", features: &["rc-fast"], rustflags: "", build: Build::Host, bin: "prims-bench", group: "bench" },
        Family { name: "prims-slow", dir: "prims-bench", features: &[], rustflags: "", build: Build::Host, bin: "prims-bench", group: "bench" },
        Family {
            name: "prims-native",
            dir: "prims-bench",
            features: &["rc-fast"],
            rustflags: "-C target-cpu=native",
            build: Build::Host,
            bin: "prims-bench",
            group: "bench",
        },
        Family {
            name: "prims-slow-native",
            dir: "prims-bench",
            features: &[],
            rustflags: "-C target-cpu=native",
            build: Build::Host,
            bin: "prims-bench",
            group: "bench",
        },
        Family { name: "keys-rustcrypto", dir: "families/keys-rustcrypto", features: &[], rustflags: "", build: Build::Host, bin: "f-keys-rustcrypto", group: "runtime" },
        Family { name: "ssh-ring", dir: "ssh-bench", features: &["ring"], rustflags: "", build: Build::HostAndMusl, bin: "ssh-bench", group: "bench" },
        Family { name: "ssh-aws-lc-rs", dir: "ssh-bench", features: &["aws-lc-rs"], rustflags: "", build: Build::Host, bin: "ssh-bench", group: "bench" },
        fam!("rmcp", Build::Host, "runtime"),
        fam!("gix", Build::Host, "runtime"),
        fam!("md-diff", Build::Host, "runtime"),
        fam!("highlight-onig", Build::HostAndMusl, "runtime"),
        fam!("highlight-fancy", Build::HostAndMusl, "runtime"),
        fam!("highlight-tree-sitter", Build::Host, "runtime"),
        fam!("compress-lz4", Build::HostAndMusl, "runtime"),
        fam!("compress-zstd", Build::HostAndMusl, "runtime"),
        fam!("compress-ruzstd", Build::HostAndMusl, "runtime"),
        fam!("tests", Build::Host, "tool"),
        Family { name: "lib-compress", dir: "lib-bench", features: &["zstd", "lz4", "ruzstd"], rustflags: "", build: Build::Host, bin: "lib-bench", group: "bench" },
        Family { name: "lib-highlight-onig", dir: "lib-bench", features: &["onig"], rustflags: "", build: Build::Host, bin: "lib-bench", group: "bench" },
        Family { name: "lib-highlight-fancy", dir: "lib-bench", features: &["fancy"], rustflags: "", build: Build::Host, bin: "lib-bench", group: "bench" },
        Family { name: "lib-highlight-ts", dir: "lib-bench", features: &["ts"], rustflags: "", build: Build::Host, bin: "lib-bench", group: "bench" },
        fam!("gui-egui", Build::Host, "gui"),
        fam!("gui-iced", Build::Host, "gui"),
        fam!("gui-gpui", Build::Host, "gui"),
        fam!("gui-gpui-kit", Build::Host, "gui"),
        fam!("ref-iroh", Build::None, "reference"),
        fam!("ref-boringtun", Build::None, "reference"),
        fam!("ref-alacritty", Build::None, "reference"),
        fam!("ref-ratatui", Build::None, "reference"),
        fam!("ref-vt100", Build::None, "reference"),
    ]
}

fn tls(name: &'static str, features: &'static [&'static str]) -> Family {
    Family { name, dir: "crypto-bench", features, rustflags: "", build: Build::HostAndMuslNoCc, bin: "crypto-bench", group: "bench" }
}

/// Everything the commands need to find their way around.
pub struct Ctx {
    /// `spikes/dependency-survey`
    pub root: PathBuf,
    /// `results/<hostname>` beside the workspace
    pub results: PathBuf,
}

impl Ctx {
    pub fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
        let host = hostname();
        let results = root.join("results").join(host);
        std::fs::create_dir_all(&results).unwrap();
        Self { root, results }
    }

    pub fn target(&self, family: &str) -> PathBuf {
        self.root.join("target").join("fam").join(family)
    }
}

pub fn hostname() -> String {
    let s = Command::new("hostname").output().expect("hostname").stdout;
    String::from_utf8_lossy(&s).trim().to_ascii_lowercase()
}

/// Run a command in `dir` and return (status, stdout, stderr) as text.
pub fn run(dir: &Path, cmd: &str, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(cmd).args(args).current_dir(dir).output().expect(cmd);
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Run a command, print its command line, and fail loudly if it fails.
pub fn must(dir: &Path, cmd: &str, args: &[&str]) -> String {
    let t = Instant::now();
    let (ok, out, err) = run(dir, cmd, args);
    println!("  $ {cmd} {}  ({:.1} s)", args.join(" "), t.elapsed().as_secs_f64());
    if !ok {
        eprintln!("command failed in {}:\n  $ {cmd} {}\n{err}", dir.display(), args.join(" "));
        std::process::exit(1);
    }
    out
}

/// The 1-minute load average, for the record beside every timing.
pub fn loadavg() -> f32 {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split(' ').next().and_then(|v| v.parse().ok()))
        .unwrap_or(0.0)
}

/// `uptime` as a line, for the record beside every timing.
pub fn uptime() -> String {
    run(Path::new("/"), "uptime", &[]).1.trim().to_string()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ctx = Ctx::new();
    let mut fams = families();
    // O3_ONLY=name1,name2 restricts a run to some families (for iteration)
    if let Ok(only) = std::env::var("O3_ONLY") {
        let only: Vec<&str> = only.split(',').collect();
        fams.retain(|f| only.contains(&f.name));
    }
    match args.first().map(String::as_str) {
        Some("scan") => scan::run(&ctx, &fams),
        Some("build") => build::run_all(&ctx, &fams),
        Some("bench") => bench::run_all(&ctx, &fams),
        Some("machine") => machine::write(&ctx),
        Some("all") | None => {
            machine::write(&ctx);
            scan::run(&ctx, &fams);
            build::run_all(&ctx, &fams);
            bench::run_all(&ctx, &fams);
        }
        Some(other) => panic!("unknown command {other}: use scan, build, bench, machine or all"),
    }
    println!("results: {}", ctx.results.display());
}
