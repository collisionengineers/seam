//! `o3survey build`: a clean release build of every family with `-j 4`, timed,
//! and the size of the binary it produces (stripped), for the host and, where
//! the family can be built that way, as a static musl binary. For the TLS
//! backends, the musl build is repeated with no C compiler available, to see
//! whether the backend needs one.
//!
//! Output: `build.md` and `build.json`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::{loadavg, must, run, uptime, Build, Ctx, Family};

const HOST: &str = "x86_64-unknown-linux-gnu";
const MUSL: &str = "x86_64-unknown-linux-musl";

pub fn pkg_name(dir: &Path) -> String {
    let t = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    let in_pkg = t.split("[package]").nth(1).unwrap_or("");
    in_pkg
        .lines()
        .find(|l| l.trim_start().starts_with("name"))
        .and_then(|l| l.split('"').nth(1).map(str::to_string))
        .unwrap_or_default()
}

struct Measured {
    family: String,
    crates: usize,
    wall_s: f64,
    user_s: f64,
    sys_s: f64,
    max_rss_mib: f64,
    load: f32,
    ok: bool,
    error: String,
    /// (stripped bytes, `file` says static?, shared libraries)
    host: Option<(u64, bool, Vec<String>)>,
    musl: Option<(u64, bool, Vec<String>)>,
    /// musl with no C compiler: built, or the first error line
    no_cc: Option<Result<u64, String>>,
}

/// Build `pkg` with `features` for `target` into a fresh `target_dir`, with
/// `-j 4`. `no_cc` hides the C compiler and links with rust-lld.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn build_once(dir: &Path, target_dir: &Path, pkg: &str, features: &str, target: &str, rustflags: &str, no_cc: bool) -> (f64, f64, f64, f64, bool, String, PathBuf) {
    let _ = std::fs::remove_dir_all(target_dir);
    let mut args: Vec<String> = vec!["build".into(), "--release".into(), "-j".into(), "4".into(), "-p".into(), pkg.into(), "--target".into(), target.into()];
    if !features.is_empty() {
        args.push("--features".into());
        args.push(features.into());
    }
    // musl targets ship their own C runtime objects, so rustc's rust-lld can
    // link them without a C compiler; the host build uses the default linker.
    let musl = target == MUSL;
    let flags = [Some(rustflags), if musl { Some("-C linker=rust-lld") } else { None }]
        .into_iter()
        .flatten()
        .filter(|f| !f.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let has_time = Path::new("/usr/bin/time").exists();
    let t = Instant::now();
    let out = std::process::Command::new(if has_time { "/usr/bin/time" } else { "cargo" })
        .args(if has_time { vec!["-f", "%e %U %S %M", "cargo"] } else { vec![] })
        .args(&args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target_dir)
        .env("RUSTFLAGS", &flags)
        .env_if(no_cc, "CC", "/nonexistent-cc")
        .env_if(no_cc, "AR", "/nonexistent-ar")
        .output()
        .expect("cargo build");
    let wall = t.elapsed().as_secs_f64();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let last = stderr.lines().rev().find(|l| l.split(' ').count() == 4 && l.split(' ').all(|p| p.parse::<f64>().is_ok()));
    let (mut user, mut sys, mut rss) = (0.0, 0.0, 0.0);
    if let Some(l) = last {
        let v: Vec<f64> = l.split(' ').filter_map(|p| p.parse().ok()).collect();
        if v.len() == 4 {
            user = v[1];
            sys = v[2];
            rss = v[3] / 1024.0;
        }
    }
    let bin = target_dir.join(target).join("release").join(pkg.replace('_', "-"));
    let err = if out.status.success() {
        String::new()
    } else {
        // the first `error` line and the two lines after it
        let mut lines = stderr.lines().skip_while(|l| !l.starts_with("error"));
        let mut v: Vec<&str> = Vec::new();
        for _ in 0..3 {
            if let Some(l) = lines.next() {
                v.push(l);
            }
        }
        v.join(" / ").replace('|', "/")
    };
    (wall, user, sys, rss, out.status.success(), err, bin)
}

trait EnvIf {
    fn env_if(&mut self, cond: bool, k: &str, v: &str) -> &mut Self;
}
impl EnvIf for std::process::Command {
    fn env_if(&mut self, cond: bool, k: &str, v: &str) -> &mut Self {
        if cond {
            self.env(k, v);
        }
        self
    }
}

fn stripped(path: &Path) -> (u64, bool, Vec<String>) {
    if !path.exists() {
        return (0, false, vec!["(no binary)".into()]);
    }
    let tmp = path.with_extension("stripped");
    std::fs::copy(path, &tmp).unwrap();
    let _ = run(path.parent().unwrap(), "strip", &[tmp.to_str().unwrap()]);
    let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    let file = run(path.parent().unwrap(), "file", &["-b", tmp.to_str().unwrap()]).1;
    let statik = file.contains("statically linked") || file.contains("static-pie linked");
    let ldd = run(path.parent().unwrap(), "ldd", &[tmp.to_str().unwrap()]).1;
    let libs: Vec<String> = ldd
        .lines()
        .filter_map(|l| l.trim().split(' ').next().map(str::to_string))
        .filter(|n| !n.is_empty() && n != "statically" && n != "not" && !n.starts_with("linux-vdso") && !n.starts_with("ld-linux"))
        .collect();
    let _ = std::fs::remove_file(&tmp);
    (size, statik, libs)
}

fn mib(b: u64) -> String {
    format!("{:.2}", b as f64 / 1048576.0)
}

pub fn run_all(ctx: &Ctx, fams: &[Family]) {
    // Everything is fetched once, so that build times do not include downloads.
    must(&ctx.root, "cargo", &["fetch", "--locked"]);
    fetch_ssh(&ctx.root);
    let scan: serde_json::Value = std::fs::read_to_string(ctx.results.join("scan.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();

    let mut results = Vec::new();
    for fam in fams.iter().filter(|f| f.build != Build::None) {
        let dir = ctx.root.join(fam.dir);
        let pkg = pkg_name(&dir);
        let features = fam.features.join(",");
        let crates = scan[fam.name].as_array().map(Vec::len).unwrap_or(0);
        println!("building {} ({} crates) …", fam.name, crates);
        let target_dir = ctx.target(fam.name);
        let load = loadavg();
        let (wall, user, sys, rss, ok, error, bin) = build_once(&dir, &target_dir, &pkg, &features, HOST, fam.rustflags, false);
        let mut m = Measured {
            family: fam.name.to_string(),
            crates,
            wall_s: wall,
            user_s: user,
            sys_s: sys,
            max_rss_mib: rss,
            load,
            ok,
            error,
            host: None,
            musl: None,
            no_cc: None,
        };
        if ok {
            m.host = Some(stripped(&bin));
        } else {
            println!("  FAILED: {}", m.error.lines().next().unwrap_or(""));
        }
        if ok && matches!(fam.build, Build::HostAndMusl | Build::HostAndMuslNoCc) {
            let (_, _, _, _, ok, error, bin) = build_once(&dir, &target_dir, &pkg, &features, MUSL, fam.rustflags, false);
            m.musl = Some(if ok { stripped(&bin) } else { (0, false, vec![format!("build failed: {error}")]) });
        }
        if ok && fam.build == Build::HostAndMuslNoCc {
            let (_, _, _, _, ok, error, bin) = build_once(&dir, &target_dir, &pkg, &features, MUSL, fam.rustflags, true);
            m.no_cc = Some(if ok { Ok(stripped(&bin).0) } else { Err(error) });
        }
        // Keep the disk sane: only the measurement binaries (group "bench")
        // are needed by `bench`; every other family's target directory can go.
        if fam.group != "bench" {
            let _ = std::fs::remove_dir_all(&target_dir);
        }
        results.push(m);
    }

    let mut md = String::new();
    md.push_str("# Clean release builds with `-j 4`: time and size\n\n");
    md.push_str(&format!(
        "On `{}`. Each family is built alone into an empty target directory after `cargo fetch`, with `-j 4`, one cargo command at a time. Wall time includes compiling every crate of the family's tree. Size is the stripped binary of the family's small program (the musl one is linked with rustc's own `rust-lld`). The 1-minute load average before the build is shown, because other agents build on this machine too (`uptime` when the run ended: {}). Produced by `cargo run --release -p o3survey -- build`.\n\n",
        crate::hostname(),
        uptime()
    ));
    md.push_str("| family | crates | build wall s (load) | user s | stripped size (glibc) | shared libraries | static musl size | musl with no C compiler |\n|---|---:|---:|---:|---:|---|---:|---|\n");
    let mut json = Vec::new();
    for m in &results {
        let (hs, hstatic, hlibs) = m.host.clone().unwrap_or((0, false, vec![]));
        let (ms, mstatic, mlibs) = m.musl.clone().unwrap_or((0, false, vec![]));
        let no_cc = match &m.no_cc {
            None => "–".to_string(),
            Some(Ok(b)) => format!("builds, {} MiB", mib(*b)),
            Some(Err(e)) => format!("fails: `{}`", e.lines().next().unwrap_or("")),
        };
        if !m.ok {
            md.push_str(&format!("| {} | {} | – | – | build failed: `{}` | – | – | – |\n", m.family, m.crates, m.error.lines().next().unwrap_or("")));
        } else {
            md.push_str(&format!(
                "| {} | {} | {:.1} ({:.1}) | {:.1} | {} MiB | {} | {} | {} |\n",
                m.family,
                m.crates,
                m.wall_s,
                m.load,
                m.user_s,
                mib(hs),
                if hstatic { "none (static)".to_string() } else { hlibs.join(", ") },
                if m.musl.is_some() { format!("{} MiB{}", mib(ms), if mstatic { "" } else { " (not static)" }) } else { "–".into() },
                no_cc,
            ));
            let _ = mlibs;
        }
        json.push(serde_json::json!({"family": m.family, "crates": m.crates, "wall_s": m.wall_s, "user_s": m.user_s, "sys_s": m.sys_s, "max_rss_mib": m.max_rss_mib, "load": m.load, "ok": m.ok, "error": m.error, "host_stripped_bytes": hs, "host_static": hstatic, "host_libs": hlibs, "musl_stripped_bytes": ms, "musl_static": mstatic, "musl_libs": mlibs, "no_cc": m.no_cc.as_ref().map(|r| match r { Ok(b) => format!("builds, {b} bytes"), Err(e) => format!("fails: {e}") })}));
    }
    std::fs::write(ctx.results.join("build.md"), md).unwrap();
    std::fs::write(ctx.results.join("build.json"), serde_json::Value::Array(json).to_string()).unwrap();
    println!("wrote {}", ctx.results.join("build.md").display());
}

/// ssh-bench is its own workspace: fetch it too.
fn fetch_ssh(root: &Path) {
    must(&root.join("ssh-bench"), "cargo", &["fetch", "--locked"]);
}
