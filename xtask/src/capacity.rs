//! Measure concurrent admitted builds with separate worktrees and an isolated compiler cache.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::build::{self, Admission, Cache, Pool};
use crate::system;

const GIB: u64 = 1024 * 1024;
const STALL_LIMIT_PERCENT: u128 = 5;
const SWAP_LIMIT_PERCENT: u128 = 1;
const STALL_OBSERVATION: Duration = Duration::from_secs(10);
const SAMPLE_INTERVAL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy)]
enum RoundStage {
    Running,
    Complete,
}

#[derive(Clone, Copy)]
struct Memory {
    total: u64,
    available: u64,
    swap_out: u64,
    stall_us: Option<u64>,
}

impl Memory {
    fn read() -> Result<Self, String> {
        let read = |path| fs::read_to_string(path).map_err(|error| format!("{path}: {error}"));
        let meminfo = read("/proc/meminfo")?;
        let total = crate::parse::mem_total_kib(&meminfo).ok_or("missing MemTotal")?;
        let available = number(&meminfo, "MemAvailable:").ok_or("missing MemAvailable")?;
        let swap_out = number(&read("/proc/vmstat")?, "pswpout").ok_or("missing pswpout")?;
        let stall_us = match fs::read_to_string("/proc/pressure/memory") {
            Ok(text) => Some(pressure_total(&text).ok_or("missing memory pressure some total")?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(format!("memory pressure: {error}")),
        };
        Ok(Self {
            total,
            available,
            swap_out,
            stall_us,
        })
    }

    fn fixture() -> Self {
        Self {
            total: 8 * GIB,
            available: 6 * GIB,
            swap_out: 0,
            stall_us: Some(0),
        }
    }

    fn reserve(self) -> u64 {
        (self.total / 4).max(GIB)
    }

    fn validate(self, baseline: Self) -> Result<(), String> {
        if self.swap_out < baseline.swap_out {
            return Err("swap-out counter decreased during the round".into());
        }
        if let Some(before) = baseline.stall_us {
            match self.stall_us {
                Some(now) if now >= before => {}
                _ => {
                    return Err(
                        "memory pressure counter disappeared or decreased during the round".into(),
                    );
                }
            }
        }
        Ok(())
    }

    fn stop_reason(
        self,
        baseline: Self,
        page_bytes: u64,
        elapsed: Duration,
        stage: RoundStage,
    ) -> Option<&'static str> {
        if self.available <= baseline.reserve() {
            Some("available memory reached the reserve")
        } else if self.swap_bytes(baseline, page_bytes) * 100
            > u128::from(baseline.total) * 1024 * SWAP_LIMIT_PERCENT
        {
            Some("swap-out exceeded 1% of RAM")
        } else if (matches!(stage, RoundStage::Complete) || elapsed >= STALL_OBSERVATION)
            && self.stall_micros(baseline).is_some_and(|stall| {
                u128::from(stall) * 1000 * 100 > elapsed.as_nanos() * STALL_LIMIT_PERCENT
            })
        {
            Some("memory stall exceeded 5% of wall time")
        } else {
            None
        }
    }

    fn swap_bytes(self, baseline: Self, page_bytes: u64) -> u128 {
        u128::from(self.swap_out.saturating_sub(baseline.swap_out)) * u128::from(page_bytes)
    }

    fn stall_micros(self, baseline: Self) -> Option<u64> {
        Some(self.stall_us?.saturating_sub(baseline.stall_us?))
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

fn pressure_total(text: &str) -> Option<u64> {
    let line = text
        .lines()
        .find(|line| line.split_whitespace().next() == Some("some"))?;
    line.split_whitespace()
        .find_map(|part| part.strip_prefix("total=")?.parse().ok())
}

fn page_bytes() -> Result<u64, String> {
    system::output(system::command("getconf").arg("PAGESIZE"))
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|size| *size > 0)
        .ok_or_else(|| "getconf PAGESIZE did not report a positive page size".into())
}

fn worthwhile(wall: Duration, single: Duration, count: usize) -> bool {
    wall.as_nanos() <= single.as_nanos().saturating_mul(count as u128)
}

fn first_round_message(reason: &str) -> String {
    format!(
        "No recommendation: {reason}; the machine was under memory pressure before any build completed. Run the measurement again when the machine is quieter."
    )
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        let parent = std::env::temp_dir();
        fs::create_dir_all(&parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?;
        let path = parent.join(format!(
            "seam-capacity-{}-{}",
            std::process::id(),
            stamp.as_nanos()
        ));
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt as _;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        at(&path, builder.create(&path))?;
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

const ARGS: &[&str] = &[
    "build",
    "--workspace",
    "--all-targets",
    "--locked",
    "--offline",
    "--quiet",
];

fn at<T>(path: &Path, result: std::io::Result<T>) -> Result<T, String> {
    result.map_err(|error| format!("{}: {error}", path.display()))
}

struct Sources {
    root: PathBuf,
    files: Vec<PathBuf>,
}

impl Sources {
    fn current() -> Result<Self, String> {
        let root = system::root();
        let output = Command::new("git")
            .current_dir(&root)
            .args(["ls-files", "--cached", "-z"])
            .output()
            .map_err(|error| format!("list workspace files: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "list workspace files: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let names = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
        let mut files: Vec<PathBuf> = names.split_terminator('\0').map(PathBuf::from).collect();
        if system::local_config(&root).is_file() {
            files.push(".cargo/local.toml".into());
        }
        Ok(Self { root, files })
    }

    fn copy_to(&self, workspace: &Path) -> Result<(), String> {
        at(workspace, fs::create_dir(workspace))?;
        for file in &self.files {
            let from = self.root.join(file);
            let to = workspace.join(file);
            if let Some(parent) = to.parent() {
                at(parent, fs::create_dir_all(parent))?;
            }
            at(&from, fs::copy(&from, &to))?;
        }
        Ok(())
    }
}

// One private sccache daemon and disk cache per row. Concurrent worktrees talk
// to the same daemon, as admitted builds on the account do.
struct ProbeCache {
    dir: PathBuf,
}

impl ProbeCache {
    fn new(dir: PathBuf) -> Result<Self, String> {
        at(&dir, fs::create_dir(&dir))?;
        let config = dir.join("conf");
        at(&config, fs::write(&config, ""))?;
        Ok(Self { dir })
    }

    fn apply(&self, command: &mut Command) {
        command
            .env("SCCACHE_DIR", self.dir.join("entries"))
            .env("SCCACHE_CONF", self.dir.join("conf"))
            .env("SCCACHE_SERVER_UDS", self.dir.join("socket"))
            .env("SCCACHE_IDLE_TIMEOUT", "600")
            .env_remove("SCCACHE_RECACHE")
            .env_remove("SCCACHE_NO_CACHE")
            .env_remove("SCCACHE_NO_DAEMON")
            .env_remove("SCCACHE_LOG")
            .env_remove("SCCACHE_ERROR_LOG");
    }

    fn stats(&self, arg: &str) -> Result<String, String> {
        let mut command = system::command("sccache");
        self.apply(&mut command);
        system::output(command.arg(arg)).ok_or_else(|| format!("sccache {arg} failed"))
    }

    fn rate(&self) -> Result<String, String> {
        parse_rate(&self.stats("--show-stats")?)
    }
}

impl Drop for ProbeCache {
    fn drop(&mut self) {
        if self.dir.join("socket").exists() {
            let mut command = system::command("sccache");
            self.apply(&mut command);
            let _ = command.arg("--stop-server").stdout(Stdio::null()).status();
        }
    }
}

fn parse_rate(stats: &str) -> Result<String, String> {
    let count = |label: &str| {
        stats
            .lines()
            .find_map(|line| line.strip_prefix(label)?.trim().parse::<u64>().ok())
            .ok_or_else(|| format!("sccache stats did not report {label}"))
    };
    let hits = count("Cache hits")?;
    let total = hits.saturating_add(count("Cache misses")?);
    if total == 0 {
        return Ok("n/a (0 cacheable requests)".into());
    }
    // Report a percentage to one decimal place without converting counters to floats.
    let tenths = (u128::from(hits) * 1000 + u128::from(total) / 2) / u128::from(total);
    Ok(format!("{}.{}% ({hits}/{total})", tenths / 10, tenths % 10))
}

struct Row {
    wall: Duration,
    peak_used: u64,
    peak_extra: u64,
    stop: Option<&'static str>,
    swap_bytes: u128,
    stall_us: Option<u64>,
}

struct Probe {
    sample: fn() -> Result<Memory, String>,
    stand_in: Option<PathBuf>,
    cache: Cache,
    page_bytes: u64,
}

impl Probe {
    fn round(
        &self,
        pool: &Pool,
        workspaces: &[PathBuf],
        cache: Option<&ProbeCache>,
        baseline: Memory,
    ) -> Result<Row, String> {
        let start = Instant::now();
        let mut children = Vec::new();
        let mut lowest = baseline.available;
        let mut stop = None;
        let mut latest = baseline;
        let mut wall = Duration::ZERO;
        for workspace in workspaces {
            let mut command = if let Some(exe) = &self.stand_in {
                let mut command = system::command(exe);
                command
                    .arg("__capacity-stand-in")
                    .env("SEAM_CAPACITY_STAND_INS", workspaces.len().to_string());
                command
            } else {
                system::cargo()
            };
            command.args(ARGS);
            if let Some(cache) = cache {
                cache.apply(&mut command);
            }
            let now = (self.sample)()?;
            now.validate(baseline)?;
            lowest = lowest.min(now.available);
            latest = now;
            wall = start.elapsed();
            stop = now.stop_reason(baseline, self.page_bytes, wall, RoundStage::Running);
            if stop.is_some() {
                break;
            }
            children.push(build::start(
                pool,
                "capacity workspace build",
                &mut command,
                workspace,
                Some(baseline.total),
                self.cache,
                true,
            )?);
        }
        while stop.is_none() {
            let now = (self.sample)()?;
            now.validate(baseline)?;
            lowest = lowest.min(now.available);
            latest = now;
            wall = start.elapsed();
            stop = now.stop_reason(baseline, self.page_bytes, wall, RoundStage::Running);
            if stop.is_some() {
                break;
            }
            let mut running = false;
            for child in &mut children {
                running |= child
                    .poll()
                    .map_err(|error| format!("capacity workspace build: {error}"))?;
            }
            if !running {
                break;
            }
            thread::sleep(SAMPLE_INTERVAL);
        }
        if stop.is_none() {
            let now = (self.sample)()?;
            now.validate(baseline)?;
            lowest = lowest.min(now.available);
            latest = now;
            wall = start.elapsed();
            stop = now.stop_reason(baseline, self.page_bytes, wall, RoundStage::Complete);
        }
        drop(children);
        Ok(Row {
            wall,
            swap_bytes: latest.swap_bytes(baseline, self.page_bytes),
            stall_us: latest.stall_micros(baseline),
            peak_used: baseline.total.saturating_sub(lowest),
            peak_extra: baseline.available - lowest,
            stop,
        })
    }
}

fn clear_target(workspace: &Path) -> Result<(), String> {
    let target = workspace.join("target");
    at(&target, fs::remove_dir_all(&target))
}

pub fn run(smoke: bool) -> Result<(), String> {
    let (probe, max) = if smoke {
        println!("Smoke run: stand-in builds and synthetic memory readings.");
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        (
            Probe {
                sample: || Ok(Memory::fixture()),
                stand_in: Some(exe),
                page_bytes: 4096,
                cache: if cfg!(target_os = "linux") {
                    Cache::detect()
                } else {
                    Cache::Off
                },
            },
            3,
        )
    } else {
        if !cfg!(target_os = "linux") || !Path::new("/bin/kill").is_file() {
            return Err("capacity measurement needs Linux memory statistics and /bin/kill".into());
        }
        println!("{}", build::SCOPE);
        let max = thread::available_parallelism()
            .map_err(|error| error.to_string())?
            .get();
        (
            Probe {
                sample: Memory::read,
                stand_in: None,
                page_bytes: page_bytes()?,
                cache: Cache::detect(),
            },
            max,
        )
    };
    let scratch = Scratch::new()?;
    let sources = Sources::current()?;
    let machine = if smoke {
        Pool::with_capacity(scratch.0.join("machine"), 1)?
    } else {
        Pool::machine()?
    };
    let _exclusive = machine.acquire("cargo xtask capacity", Admission::Exclusive)?;

    let initial = (probe.sample)()?;
    println!(
        "Memory reserve: {} MiB. Parallelism ceiling: {max}.",
        initial.reserve() / 1024
    );
    println!(
        "{:>6}  {:>6}  {:>10}  {:>15}  {:>15}  {:>13}  {:>10}  Outcome",
        "Builds",
        "Cache",
        "Wall (s)",
        "Peak used (MiB)",
        "Peak rise (MiB)",
        "Swap out (MiB)",
        "Stall (%)"
    );
    let mut peak_per_build = 0;
    let mut recommended = 0;
    let mut single = [Duration::ZERO; 2];
    for count in 1..=max {
        let baseline = (probe.sample)()?;
        let n = u64::try_from(count).map_err(|error| error.to_string())?;
        if !baseline.room_for(peak_per_build, n) {
            if count == 1 {
                println!(
                    "{}",
                    first_round_message("available memory reached the reserve")
                );
                return Ok(());
            }
            println!("{count:>6}  Stopped before launch: projected memory would use the reserve.");
            break;
        }
        let dir = scratch.0.join(count.to_string());
        at(&dir, fs::create_dir(&dir))?;
        let round = Scratch(dir);
        let pool = Pool::with_capacity(round.0.join("pool"), count)?;
        let workspaces = (1..=count)
            .map(|index| {
                let workspace = round.0.join(format!("worktree-{index}"));
                sources.copy_to(&workspace)?;
                Ok(workspace)
            })
            .collect::<Result<Vec<_>, String>>()?;
        let cache = match probe.cache {
            Cache::Sccache => Some(ProbeCache::new(round.0.join("cache"))?),
            Cache::Off => None,
        };

        let mut stopped = false;
        let mut worthwhile_count = true;
        for (phase_index, phase) in ["cold", "warm"].into_iter().enumerate() {
            let baseline = (probe.sample)()?;
            let row = probe.round(&pool, &workspaces, cache.as_ref(), baseline)?;
            let stall = row.stall_us.map_or_else(
                || "n/a".into(),
                |us| {
                    format!(
                        "{:.2}",
                        Duration::from_micros(us).as_secs_f64() * 100.0 / row.wall.as_secs_f64()
                    )
                },
            );
            println!(
                "{count:>6}  {phase:>6}  {:>10.3}  {:>15}  {:>15}  {:>13.2}  {:>10}  {}",
                row.wall.as_secs_f64(),
                row.peak_used.div_ceil(1024),
                row.peak_extra.div_ceil(1024),
                row.swap_bytes as f64 / (1024.0 * 1024.0),
                stall,
                row.stop.unwrap_or("completed"),
            );
            if let Some(reason) = row.stop {
                if count == 1 {
                    if phase_index == 0 {
                        println!("{}", first_round_message(reason));
                    } else {
                        println!(
                            "No recommendation: {reason}; both single-build rounds must complete. Run the measurement again when the machine is quieter."
                        );
                    }
                    return Ok(());
                }
                stopped = true;
                break;
            }
            if count == 1 {
                single[phase_index] = row.wall;
            } else if !worthwhile(row.wall, single[phase_index], count) {
                worthwhile_count = false;
                println!("        {phase} exceeds {count} times the single-build wall time");
            }
            peak_per_build = peak_per_build.max(row.peak_extra.div_ceil(n));
            if let Some(cache) = &cache {
                println!("        {phase} aggregate cache hits: {}", cache.rate()?);
                cache.stats("--zero-stats")?;
            } else {
                println!("        {phase} cache hits: n/a (sccache unavailable)");
            }
            for workspace in &workspaces {
                clear_target(workspace)?;
            }
        }
        if stopped {
            break;
        }

        if worthwhile_count {
            recommended = count;
        }
        // The shared daemon exposes only aggregate counters. Replay worktrees
        // separately with the same warmed cache and clean outputs to attribute hits.
        if let Some(cache) = &cache {
            for (index, workspace) in workspaces.iter().enumerate().skip(1) {
                let baseline = (probe.sample)()?;
                let row = probe.round(
                    &pool,
                    std::slice::from_ref(workspace),
                    Some(cache),
                    baseline,
                )?;
                if let Some(reason) = row.stop {
                    println!("        warm worktree replay stopped: {reason}");
                    stopped = true;
                    break;
                }
                println!(
                    "        warm worktree {} cache hits: {}",
                    index + 1,
                    cache.rate()?
                );
                clear_target(workspace)?;
                cache.stats("--zero-stats")?;
            }
        }
        if stopped {
            break;
        }
    }
    if recommended == 0 {
        return Err("no single-build measurement completed".into());
    }
    println!("Recommended N: {recommended}");
    Ok(())
}

pub fn stand_in(args: &[&str]) -> Result<(), String> {
    if args != ARGS || !args.contains(&"--all-targets") {
        return Err(format!(
            "stand-in expected the all-target workspace build, got {args:?}"
        ));
    }
    for name in [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_BUILD_DIR",
    ] {
        if std::env::var_os(name).is_some() {
            return Err(format!("stand-in inherited {name}"));
        }
    }
    if !system::jobs_env().is_some_and(|jobs| system::within_jobs_cap(&jobs)) {
        return Err("stand-in did not receive the job cap".into());
    }
    let count: usize = std::env::var("SEAM_CAPACITY_STAND_INS")
        .map_err(|error| error.to_string())?
        .parse::<usize>()
        .map_err(|error| error.to_string())?;
    let workspace = std::env::current_dir().map_err(|error| error.to_string())?;
    let parent = workspace
        .parent()
        .ok_or("stand-in worktree has no parent")?;
    let target = workspace.join("target");
    at(&target, fs::create_dir(&target))?;
    let marker = target.join("compiling");
    at(
        &marker,
        fs::write(&marker, workspace.as_os_str().as_encoded_bytes()),
    )?;
    let deadline = Instant::now() + Duration::from_secs(5);
    // Leave the evidence in each output directory until the entire round ends.
    // For multi-build rounds every worktree must enter before any can finish.
    loop {
        let entered = at(parent, fs::read_dir(parent))?
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("target/compiling").is_file())
            .count();
        if entered == count {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "only {entered}/{count} stand-ins compiled concurrently"
            ));
        }
        thread::sleep(SAMPLE_INTERVAL);
    }
    if at(&marker, fs::read(&marker))? != workspace.as_os_str().as_encoded_bytes() {
        return Err("another stand-in changed this worktree's files".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_rate_uses_cacheable_requests_and_ignores_language_breakdowns() {
        let stats = "Cache hits (Rust)    1\nCache hits      3\nCache misses    5\n";
        assert_eq!(parse_rate(stats).unwrap(), "37.5% (3/8)");
        assert_eq!(
            parse_rate("Cache hits          0\nCache misses        0\n").unwrap(),
            "n/a (0 cacheable requests)"
        );
    }

    #[test]
    fn projection_requires_reserve_and_margin() {
        let baseline = Memory::fixture();
        assert!(baseline.room_for(GIB, 3));
        assert!(!baseline.room_for(GIB, 4));
    }

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn no_swap_or_stall_continues() {
        let base = Memory::fixture();
        assert_eq!(
            base.stop_reason(base, 4096, SECOND, RoundStage::Complete),
            None
        );
        assert_eq!(
            Memory {
                available: base.reserve(),
                ..base
            }
            .stop_reason(base, 4096, SECOND, RoundStage::Complete),
            Some("available memory reached the reserve")
        );
    }

    #[test]
    fn small_swap_without_stall_continues() {
        let base = Memory::fixture();
        assert_eq!(
            Memory {
                swap_out: 700,
                ..base
            }
            .stop_reason(base, 4096, SECOND, RoundStage::Complete),
            None
        );
    }

    #[test]
    fn stall_over_limit_stops_at_boundary() {
        let base = Memory::fixture();
        assert_eq!(
            Memory {
                stall_us: Some(50_000),
                ..base
            }
            .stop_reason(base, 4096, SECOND, RoundStage::Complete),
            None
        );
        assert_eq!(
            Memory {
                stall_us: Some(50_001),
                ..base
            }
            .stop_reason(base, 4096, SECOND, RoundStage::Complete),
            Some("memory stall exceeded 5% of wall time")
        );
    }

    #[test]
    fn live_stall_waits_ten_seconds_but_short_rounds_are_judged_at_the_end() {
        let base = Memory::fixture();
        let early = Memory {
            stall_us: Some(540_000),
            ..base
        };
        assert_eq!(
            early.stop_reason(base, 4096, Duration::from_secs(9), RoundStage::Running),
            None
        );
        assert_eq!(
            early.stop_reason(base, 4096, Duration::from_secs(9), RoundStage::Complete),
            Some("memory stall exceeded 5% of wall time")
        );
        let later = Memory {
            stall_us: Some(600_000),
            ..base
        };
        assert_eq!(
            later.stop_reason(base, 4096, Duration::from_secs(10), RoundStage::Running),
            Some("memory stall exceeded 5% of wall time")
        );
        let swap = Memory {
            swap_out: base.total / 4,
            ..base
        };
        assert_eq!(
            swap.stop_reason(base, 4096, SECOND, RoundStage::Running),
            Some("swap-out exceeded 1% of RAM")
        );
    }

    #[test]
    fn first_round_message_names_each_stop_cause() {
        let base = Memory::fixture();
        let cases = [
            (
                Memory {
                    available: base.reserve(),
                    ..base
                },
                "available memory reached the reserve",
            ),
            (
                Memory {
                    swap_out: base.total / 4,
                    ..base
                },
                "swap-out exceeded 1% of RAM",
            ),
            (
                Memory {
                    stall_us: Some(50_001),
                    ..base
                },
                "memory stall exceeded 5% of wall time",
            ),
        ];
        for (sample, cause) in cases {
            let reason = sample
                .stop_reason(base, 4096, SECOND, RoundStage::Complete)
                .unwrap();
            assert_eq!(reason, cause);
            assert_eq!(
                first_round_message(reason),
                format!(
                    "No recommendation: {cause}; the machine was under memory pressure before any build completed. Run the measurement again when the machine is quieter."
                )
            );
        }
    }

    #[test]
    fn swap_over_limit_stops_at_boundary() {
        let base = Memory {
            total: 8_000_000,
            ..Memory::fixture()
        };
        // Choose a page size that makes 1% of the fixture RAM an exact page count.
        let page_bytes = 1024;
        let limit = base.total / 100;
        assert_eq!(
            Memory {
                swap_out: limit,
                ..base
            }
            .stop_reason(base, page_bytes, SECOND, RoundStage::Complete),
            None
        );
        assert_eq!(
            Memory {
                swap_out: limit + 1,
                ..base
            }
            .stop_reason(base, page_bytes, SECOND, RoundStage::Complete),
            Some("swap-out exceeded 1% of RAM")
        );
    }

    #[test]
    fn missing_pressure_file_falls_back_to_swap() {
        let base = Memory {
            stall_us: None,
            ..Memory::fixture()
        };
        assert_eq!(
            base.stop_reason(base, 4096, SECOND, RoundStage::Complete),
            None
        );
        assert_eq!(
            Memory {
                swap_out: base.total / 4,
                ..base
            }
            .stop_reason(base, 4096, SECOND, RoundStage::Complete),
            Some("swap-out exceeded 1% of RAM")
        );
    }

    #[test]
    fn parses_some_total_without_confusing_full_or_averages() {
        assert_eq!(
            pressure_total("some avg10=0.00 avg60=0.01 total=15000\nfull avg10=1.00 total=42\n"),
            Some(15000)
        );
        assert_eq!(pressure_total("full total=42\n"), None);
    }

    #[test]
    fn concurrency_must_not_be_slower_than_sequential_builds() {
        let one = Duration::from_secs(10);
        assert!(worthwhile(Duration::from_secs(20), one, 2));
        assert!(!worthwhile(
            Duration::from_secs(20) + Duration::from_nanos(1),
            one,
            2
        ));
        assert!(worthwhile(Duration::from_secs(25), one, 3));
    }
}
