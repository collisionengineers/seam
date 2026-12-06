//! The machine a measurement was taken on.

use std::collections::BTreeSet;
use std::process::Command;

use crate::{hostname, Ctx};

fn sysctl(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn cmd(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn has(cmd: &str) -> &'static str {
    let ok = Command::new("sh").args(["-c", &format!("command -v {cmd} >/dev/null 2>&1")]).status().map(|s| s.success()).unwrap_or(false);
    if ok { "present" } else { "MISSING" }
}

fn cpu_model() -> String {
    sysctl("/proc/cpuinfo")
        .and_then(|s| s.lines().find(|l| l.starts_with("model name")).map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string()))
        .unwrap_or_default()
}

pub fn one_line() -> String {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    let os = sysctl("/etc/os-release")
        .and_then(|s| s.lines().find(|l| l.starts_with("PRETTY_NAME=")).map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string()))
        .unwrap_or_default();
    let kernel = cmd("uname", &["-r"]);
    format!("{} ({threads} threads), {os}, kernel {kernel}, {}", cpu_model(), cmd("rustc", &["--version"]))
}

pub fn write(ctx: &Ctx) {
    let mut md = String::new();
    md.push_str(&format!("# `{}`\n\n", hostname()));
    md.push_str(&format!("Measured on {}. `uptime` when this was written: {}.\n\n", cmd("date", &["-Iseconds"]), crate::uptime()));
    let cpuinfo = sysctl("/proc/cpuinfo").unwrap_or_default();
    let cores = cpuinfo.lines().filter(|l| l.starts_with("core id")).map(str::to_string).collect::<BTreeSet<_>>().len();
    let threads = cpuinfo.lines().filter(|l| l.starts_with("processor")).count();
    md.push_str("| what | value |\n|---|---|\n");
    md.push_str(&format!(
        "| computer | {} |\n",
        sysctl("/sys/devices/virtual/dmi/id/product_name").or_else(|| sysctl("/sys/devices/virtual/dmi/id/board_name")).unwrap_or_else(|| "unknown".into())
    ));
    md.push_str(&format!("| CPU | {} |\n", cpu_model()));
    md.push_str(&format!("| cores / threads | {cores} / {threads} |\n"));
    let of_interest = ["aes", "vaes", "pclmulqdq", "avx2", "avx512f", "sha_ni", "adx"];
    let have: Vec<&str> = of_interest.iter().copied().filter(|f| cpuinfo.contains(&format!(" {f} "))).collect();
    md.push_str(&format!("| CPU instructions of interest | {} |\n", have.join(", ")));
    md.push_str(&format!(
        "| CPU frequency driver / governor / EPP | {} / {} / {} |\n",
        sysctl("/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver").unwrap_or_else(|| "-".into()),
        sysctl("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor").unwrap_or_else(|| "-".into()),
        sysctl("/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference").unwrap_or_else(|| "-".into())
    ));
    md.push_str(&format!("| memory | {} |\n", cmd("sh", &["-c", "free -h | awk '/Mem:/ {print $2}'"])));
    md.push_str(&format!(
        "| OS | {}; kernel {} |\n",
        sysctl("/etc/os-release")
            .and_then(|s| s.lines().find(|l| l.starts_with("PRETTY_NAME=")).map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string()))
            .unwrap_or_default(),
        cmd("uname", &["-r"])
    ));
    md.push_str(&format!(
        "| toolchain | {}; {} |\n",
        cmd("rustc", &["--version", "--verbose"]).lines().find(|l| l.starts_with("release:")).map(|l| l.trim_start_matches("release: ").to_string()).unwrap_or_default(),
        cmd("rustc", &["-vV"]).lines().find(|l| l.starts_with("host:")).map(|l| l.trim_start_matches("host: ").to_string()).unwrap_or_default()
    ));
    md.push_str(&format!("| targets installed | {} |\n", cmd("rustup", &["target", "list", "--installed"]).replace('\n', ", ")));
    md.push_str("| build flags | `--release`, `-j 4`; nothing else. musl binaries are linked with rustc's own `rust-lld` |\n");
    md.push_str("| build tools | |\n");
    for t in ["gcc", "clang", "mold", "cmake", "pkg-config", "perl", "nasm", "musl-gcc", "bindgen", "make"] {
        md.push_str(&format!("| {t} | {} |\n", has(t)));
    }
    md.push_str("| system libraries (pkg-config) | |\n");
    for p in ["xkbcommon", "wayland-client", "x11", "xcb", "fontconfig", "freetype2", "libudev", "egl", "gl"] {
        md.push_str(&format!("| {p} | {} |\n", cmd("pkg-config", &["--modversion", p])));
    }
    std::fs::write(ctx.results.join("machine.md"), md).unwrap();
    println!("wrote {}", ctx.results.join("machine.md").display());
}
