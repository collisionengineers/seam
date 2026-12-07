//! Measure concurrent admitted builds with separate worktrees and an isolated compiler cache.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::build::{self, Admission, Cache, Pool};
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
}

struct Probe {
    sample: fn() -> Result<Memory, String>,
    stand_in: Option<PathBuf>,
    cache: Cache,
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
            lowest = lowest.min(now.available);
            stop = now.stop_reason(baseline);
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
            lowest = lowest.min(now.available);
            stop = now.stop_reason(baseline);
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
        drop(children);
        Ok(Row {
            wall: start.elapsed(),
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
        "{:>6}  {:>6}  {:>10}  {:>15}  {:>15}  Outcome",
        "Builds", "Cache", "Wall (s)", "Peak used (MiB)", "Peak rise (MiB)"
    );
    let mut peak_per_build = 0;
    let mut recommended = 0;
    for count in 1..=max {
        let baseline = (probe.sample)()?;
        let n = u64::try_from(count).map_err(|error| error.to_string())?;
        if baseline.swap_out > initial.swap_out || !baseline.room_for(peak_per_build, n) {
            println!(
                "{count:>6}  Stopped before launch: projected memory would use the reserve or the host has swapped."
            );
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
        for phase in ["cold", "warm"] {
            let baseline = (probe.sample)()?;
            if baseline.swap_out > initial.swap_out {
                println!(
                    "{count:>6}  {phase:>6}  Stopped before launch: the host recorded swap-out"
                );
                stopped = true;
                break;
            }
            let row = probe.round(&pool, &workspaces, cache.as_ref(), baseline)?;
            println!(
                "{count:>6}  {phase:>6}  {:>10.3}  {:>15}  {:>15}  {}",
                row.wall.as_secs_f64(),
                row.peak_used.div_ceil(1024),
                row.peak_extra.div_ceil(1024),
                row.stop.unwrap_or("completed"),
            );
            if row.stop.is_some() {
                stopped = true;
                break;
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

        recommended = count;
        // The shared daemon exposes only aggregate counters. Replay worktrees
        // separately with the same warmed cache and clean outputs to attribute hits.
        if let Some(cache) = &cache {
            for (index, workspace) in workspaces.iter().enumerate().skip(1) {
                let baseline = (probe.sample)()?;
                if baseline.swap_out > initial.swap_out {
                    println!("        warm worktree replay stopped: the host recorded swap-out");
                    stopped = true;
                    break;
                }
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
        return Err("no build round completed within the memory reserve".into());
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
