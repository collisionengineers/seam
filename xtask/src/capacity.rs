//! Capacity probe. Real rounds use cold, separate Cargo directories and sample Linux memory.

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::build::{self, Pool};
use crate::system;

const GIB: u64 = 1024 * 1024;
const SAMPLE_INTERVAL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy)]
struct Memory {
    total: u64,
    available: u64,
    swap_out: u64,
}

impl Memory {
    fn read() -> Result<Self, String> {
        let read = |path| fs::read_to_string(path).map_err(|error| format!("{path}: {error}"));
        let meminfo = read("/proc/meminfo")?;
        let total = crate::parse::mem_total_kib(&meminfo).ok_or("missing MemTotal")?;
        let available = number(&meminfo, "MemAvailable:").ok_or("missing MemAvailable")?;
        let swap_out = number(&read("/proc/vmstat")?, "pswpout").ok_or("missing pswpout")?;
        Ok(Self {
            total,
            available,
            swap_out,
        })
    }

    fn fixture() -> Self {
        Self {
            total: 8 * GIB,
            available: 6 * GIB,
            swap_out: 0,
        }
    }

    fn reserve(self) -> u64 {
        (self.total / 4).max(GIB)
    }

    fn stop_reason(self, baseline: Self) -> Option<&'static str> {
        if self.swap_out > baseline.swap_out {
            Some("the host recorded swap-out")
        } else if self.available <= baseline.reserve() {
            Some("available memory reached the reserve")
        } else {
            None
        }
    }

    fn room_for(self, peak_per_build: u64, count: u64) -> bool {
        let projected = peak_per_build.saturating_mul(count);
        self.available
            > self
                .reserve()
                .saturating_add(projected.saturating_add(projected / 4))
    }
}

fn number(text: &str, key: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next()? == key).then_some(())?;
        words.next()?.parse().ok()
    })
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        let parent = system::root().join("target/xtask-capacity");
        fs::create_dir_all(&parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?;
        let path = parent.join(format!("{}-{}", std::process::id(), stamp.as_nanos()));
        fs::create_dir(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!(
                "{}: capacity scratch cleanup failed: {error}",
                self.0.display()
            );
        }
    }
}

struct ChildBuild {
    child: Child,
    running: bool,
}

impl ChildBuild {
    fn start(command: &mut Command) -> Result<Self, String> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            command.process_group(0);
        }
        let child = command
            .spawn()
            .map_err(|error| format!("start capacity build: {error}"))?;
        Ok(Self {
            child,
            running: true,
        })
    }

    fn poll(&mut self) -> Result<bool, String> {
        if self.running
            && let Some(status) = self.child.try_wait().map_err(|error| error.to_string())?
        {
            if !status.success() {
                return Err(format!("capacity build exited with {status}"));
            }
            self.running = false;
        }
        Ok(self.running)
    }
}

impl Drop for ChildBuild {
    fn drop(&mut self) {
        if !self.running {
            return;
        }
        // Use the host's signal utility directly. No shell and no per-build memory limit.
        #[cfg(target_os = "linux")]
        {
            let group = format!("-{}", self.child.id());
            let result = Command::new("/bin/kill")
                .args(["-KILL", "--", &group])
                .output();
            if !result.is_ok_and(|output| output.status.success()) {
                let _ = self.child.kill();
            }
        }
        #[cfg(not(target_os = "linux"))]
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Row {
    wall: Duration,
    peak_used: u64,
    peak_extra: u64,
    stop: Option<&'static str>,
}

fn round(
    count: usize,
    root: &Scratch,
    baseline: Memory,
    sample: fn() -> Result<Memory, String>,
    smoke: bool,
) -> Result<Row, String> {
    let path = root.0.join(count.to_string());
    fs::create_dir(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let round_dir = Scratch(path);
    let start = Instant::now();
    let mut children = Vec::new();
    let mut lowest = baseline.available;
    let mut stop = None;
    for index in 0..count {
        let target = round_dir.0.join(index.to_string());
        let mut command = if smoke {
            let exe = std::env::current_exe().map_err(|error| error.to_string())?;
            system::command(exe)
        } else {
            let mut cargo = system::cargo();
            cargo
                .args(["build", "--workspace", "--locked", "--offline", "--quiet"])
                .env_remove("CARGO_MAKEFLAGS")
                .env_remove("MAKEFLAGS")
                .env_remove("MFLAGS")
                .env("RUSTC_WRAPPER", "")
                .env("RUSTC_WORKSPACE_WRAPPER", "")
                .env("CARGO_INCREMENTAL", "0");
            cargo
        };
        if smoke {
            command.arg("__capacity-stand-in");
        }
        command
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_BUILD_BUILD_DIR", &target);
        build::apply_jobs(&mut command, Some(baseline.total));
        let now = sample()?;
        lowest = lowest.min(now.available);
        stop = now.stop_reason(baseline);
        if stop.is_some() {
            break;
        }
        children.push(ChildBuild::start(&mut command)?);
    }
    while stop.is_none() {
        let now = sample()?;
        lowest = lowest.min(now.available);
        stop = now.stop_reason(baseline);
        if stop.is_some() {
            break;
        }
        let mut running = false;
        for child in &mut children {
            running |= child.poll()?;
        }
        if !running {
            break;
        }
        thread::sleep(SAMPLE_INTERVAL);
    }
    // Reap the process groups before removing their output or releasing admission.
    drop(children);
    Ok(Row {
        wall: start.elapsed(),
        peak_used: baseline.total.saturating_sub(lowest),
        peak_extra: baseline.available - lowest,
        stop,
    })
}

pub fn run(smoke: bool) -> Result<(), String> {
    let sample: fn() -> Result<Memory, String> = if smoke {
        || Ok(Memory::fixture())
    } else {
        if !cfg!(target_os = "linux") || !std::path::Path::new("/bin/kill").is_file() {
            return Err("capacity measurement needs Linux memory statistics and /bin/kill".into());
        }
        Memory::read
    };
    let _slot = if smoke {
        println!("Smoke run: stand-in builds and synthetic memory readings.");
        None
    } else {
        println!("{}", build::SCOPE);
        println!(
            "Measuring cold workspace builds with fresh targets and the compiler wrapper off."
        );
        Some(Pool::machine()?.acquire("cargo xtask capacity", true)?)
    };
    let scratch = Scratch::new()?;
    let max = if smoke {
        3
    } else {
        thread::available_parallelism()
            .map_err(|error| error.to_string())?
            .get()
    };
    let initial = sample()?;
    println!(
        "Memory reserve: {} MiB. Parallelism ceiling: {max}.",
        initial.reserve() / 1024
    );
    println!(
        "{:>6}  {:>10}  {:>15}  {:>15}  Outcome",
        "Builds", "Wall (s)", "Peak used (MiB)", "Peak rise (MiB)"
    );
    let mut peak_per_build = 0;
    let mut recommended = 0;
    for count in 1..=max {
        let baseline = sample()?;
        let n = u64::try_from(count).map_err(|error| error.to_string())?;
        if baseline.swap_out > initial.swap_out || !baseline.room_for(peak_per_build, n) {
            println!(
                "{count:>6}  Stopped before launch: projected memory would use the reserve or the host has swapped."
            );
            break;
        }
        let row = round(count, &scratch, baseline, sample, smoke)?;
        println!(
            "{count:>6}  {:>10.3}  {:>15}  {:>15}  {}",
            row.wall.as_secs_f64(),
            row.peak_used.div_ceil(1024),
            row.peak_extra.div_ceil(1024),
            row.stop.unwrap_or("completed"),
        );
        if row.stop.is_some() {
            break;
        }
        peak_per_build = peak_per_build.max(row.peak_extra.div_ceil(n));
        recommended = count;
    }
    if recommended == 0 {
        return Err("no build round completed within the memory reserve".into());
    }
    println!("Recommended N: {recommended}");
    Ok(())
}

pub fn stand_in() -> Result<(), String> {
    let target = std::env::var_os("CARGO_TARGET_DIR").ok_or("stand-in target is missing")?;
    if std::env::var_os("CARGO_BUILD_BUILD_DIR").as_ref() != Some(&target) {
        return Err("stand-in build and target directories disagree".into());
    }
    fs::create_dir(target).map_err(|error| format!("stand-in target: {error}"))?;
    thread::sleep(Duration::from_millis(120));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_requires_reserve_and_margin() {
        let baseline = Memory::fixture();
        assert!(baseline.room_for(GIB, 3));
        assert!(!baseline.room_for(GIB, 4));
    }

    #[test]
    fn reserve_or_swap_out_stops_a_round() {
        let baseline = Memory::fixture();
        assert_eq!(baseline.stop_reason(baseline), None);
        assert!(
            Memory {
                available: baseline.reserve(),
                ..baseline
            }
            .stop_reason(baseline)
            .is_some()
        );
        assert!(
            Memory {
                swap_out: 1,
                ..baseline
            }
            .stop_reason(baseline)
            .is_some()
        );
    }
}
