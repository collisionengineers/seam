//! Build admission and shared Cargo settings for the developer account on a host.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::thread;
use std::time::Duration;

use crate::system;

pub const SCOPE: &str =
    "Build admission applies to xtask build steps only. Bare cargo does not take this lock.";

pub struct Pool {
    dir: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Build,
    Exclusive,
}

impl Pool {
    pub fn machine() -> Result<Self, String> {
        Ok(Self {
            dir: home()?.join(".local/state/seam/xtask"),
        })
    }

    pub fn with_capacity(dir: PathBuf, capacity: usize) -> Result<Self, String> {
        io_at(&dir, fs::create_dir(&dir))?;
        let path = dir.join("build-slots");
        io_at(&path, fs::write(&path, capacity.to_string()))?;
        Ok(Self { dir })
    }

    pub fn initialize(&self) -> Result<(), String> {
        let gate = self.gate()?;
        let path = self.dir.join("build-slots");
        if !io_at(&path, path.try_exists())? {
            let pending = path.with_extension("new");
            io_at(&pending, fs::write(&pending, "1\n"))?;
            io_at(&path, fs::rename(&pending, &path))?;
        }
        let capacity = self.capacity()?;
        drop(gate);
        println!("xtask build slots: {capacity} ({})", path.display());
        Ok(())
    }

    fn capacity(&self) -> Result<usize, String> {
        let path = self.dir.join("build-slots");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(1),
            Err(error) => return io_at(&path, Err(error)),
        };
        text.trim()
            .parse::<std::num::NonZeroUsize>()
            .map(std::num::NonZeroUsize::get)
            .map_err(|_| format!("{} must contain one positive integer", path.display()))
    }

    fn gate(&self) -> Result<File, String> {
        io_at(&self.dir, fs::create_dir_all(&self.dir))?;
        let path = self.dir.join("admission.lock");
        let file = open_lock(&path)?;
        io_at(&path, file.lock())?;
        Ok(file)
    }

    /// Hold the returned file open until the build step completes.
    pub fn acquire(&self, command: &str, admission: Admission) -> Result<File, String> {
        let owner = format!(
            "PID {} · {} · {}",
            std::process::id(),
            command,
            system::root().display(),
        );
        let mut last_wait = String::new();
        loop {
            let wait = {
                let _gate = self.gate()?;
                let measurement = self.dir.join("measurement.lock");
                let capacity = self.capacity()?;
                let mut holders = Vec::new();
                let mut vacant = None;
                let mut next = 0;
                for entry in io_at(&self.dir, fs::read_dir(&self.dir))? {
                    let path = io_at(&self.dir, entry)?.path();
                    let Some(index) = slot_index(&path) else {
                        continue;
                    };
                    next = next.max(index + 1);
                    let file = open_lock(&path)?;
                    match file.try_lock() {
                        Ok(()) if vacant.is_none() => vacant = Some((path, file)),
                        Ok(()) => {}
                        Err(TryLockError::WouldBlock) => holders.push(holder(&path)),
                        Err(error) => return io_at(&path, Err(error.into())),
                    }
                }
                let measured = open_lock(&measurement)?;
                let reason = match measured.try_lock() {
                    Err(TryLockError::WouldBlock) => {
                        holders.push(holder(&measurement));
                        "a capacity measurement needs exclusive use".to_owned()
                    }
                    Err(error) => return io_at(&measurement, Err(error.into())),
                    Ok(()) if admission == Admission::Exclusive => {
                        if holders.is_empty() {
                            let path = measurement.with_extension("holder");
                            io_at(&path, fs::write(&path, &owner))?;
                            return Ok(measured);
                        }
                        "a capacity measurement needs an idle xtask pool".to_owned()
                    }
                    Ok(()) if holders.len() >= capacity => {
                        format!("all {capacity} xtask build slots are occupied")
                    }
                    Ok(()) => {
                        let (path, file) = if let Some(slot) = vacant {
                            slot
                        } else {
                            let path = self.dir.join(format!("slot-{next}.lock"));
                            let file = open_lock(&path)?;
                            io_at(&path, file.lock())?;
                            (path, file)
                        };
                        let holder_path = path.with_extension("holder");
                        io_at(&holder_path, fs::write(&holder_path, &owner))?;
                        return Ok(file);
                    }
                };
                holders.sort_unstable();
                format!(
                    "{command} waiting: {reason}\n  {}\n{SCOPE}",
                    holders.join("\n  ")
                )
            };
            if wait != last_wait {
                eprintln!("{wait}");
                last_wait = wait;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

fn holder(path: &Path) -> String {
    fs::read_to_string(path.with_extension("holder"))
        .ok()
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| format!("holder unknown · {} is locked", path.display()))
}

fn slot_index(path: &Path) -> Option<u32> {
    path.file_name()?
        .to_str()?
        .strip_prefix("slot-")?
        .strip_suffix(".lock")?
        .parse::<u32>()
        .ok()
        .filter(|&index| index < u32::MAX)
}

fn open_lock(path: &Path) -> Result<File, String> {
    io_at(
        path,
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path),
    )
}

fn io_at<T>(path: &Path, result: io::Result<T>) -> Result<T, String> {
    result.map_err(|error| format!("{}: {error}", path.display()))
}

fn home() -> Result<PathBuf, String> {
    std::env::home_dir().ok_or_else(|| "could not find the build account's home directory".into())
}

/// Limits the parallelism of Cargo children even when Cargo ignores the local
/// file (install) or the caller has requested more jobs than the cap.
pub fn apply_jobs(command: &mut Command, workspace: &Path, memory_kib: Option<u64>) {
    if memory_kib.is_some_and(system::needs_jobs_cap) {
        let jobs = system::jobs_cap(workspace)
            .ok()
            .flatten()
            .map(|(jobs, _)| jobs)
            .filter(|jobs| system::within_jobs_cap(jobs))
            .unwrap_or_else(|| system::JOBS_CAP.to_string());
        command.env("CARGO_BUILD_JOBS", jobs);
    }
}

/// The compiler cache is optional and independent of the worktree's Cargo outputs.
#[derive(Clone, Copy)]
pub enum Cache {
    Off,
    Sccache,
}

impl Cache {
    pub fn detect() -> Self {
        if crate::tools::SCCACHE.is_installed() {
            Self::Sccache
        } else {
            Self::Off
        }
    }

    fn apply(self, command: &mut Command, workspace: &Path) {
        if let Self::Sccache = self {
            command
                .env("RUSTC_WRAPPER", "sccache")
                .env("CARGO_INCREMENTAL", "0")
                .env_remove("CARGO_BUILD_INCREMENTAL")
                .env("SCCACHE_IGNORE_SERVER_IO_ERROR", "1")
                .env("SCCACHE_CLIENT_SIDE", "1")
                .env("SCCACHE_BASEDIRS", workspace)
                // These may be embedded by env! and must retain their real paths.
                .env(
                    "SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS",
                    "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,CARGO_TARGET_TMPDIR,OUT_DIR",
                );
        }
    }
}

/// Launch a Cargo build step under admission, with worktree-local Cargo output
/// and the same job and compiler-cache settings for checks and measurements.
pub fn start(
    pool: &Pool,
    line: &str,
    command: &mut Command,
    workspace: &Path,
    memory: Option<u64>,
    cache: Cache,
    cancellable: bool,
) -> Result<Running, String> {
    let slot = pool.acquire(line, Admission::Build)?;
    command.current_dir(workspace);
    // The outer cargo run is still alive. Give each Cargo step its own jobserver.
    for name in [
        "CARGO_MAKEFLAGS",
        "MAKEFLAGS",
        "MFLAGS",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_BUILD_DIR",
    ] {
        command.env_remove(name);
    }
    apply_jobs(command, workspace, memory);
    cache.apply(command, workspace);

    if cancellable {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            command.process_group(0);
        }
    }
    let child = command
        .spawn()
        .map_err(|error| format!("{line}: {error}"))?;
    Ok(Running {
        child,
        _slot: slot,
        running: true,
        cancellable,
    })
}

pub struct Running {
    child: Child,
    _slot: File,
    running: bool,
    cancellable: bool,
}

impl Running {
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        let status = self.child.wait()?;
        self.running = false;
        Ok(status)
    }

    pub fn poll(&mut self) -> io::Result<bool> {
        if self.running
            && let Some(status) = self.child.try_wait()?
        {
            if !status.success() {
                return Err(io::Error::other(format!("build exited with {status}")));
            }
            self.running = false;
        }
        Ok(self.running)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.running {
            return;
        }
        if self.cancellable {
            #[cfg(target_os = "linux")]
            {
                let group = format!("-{}", self.child.id());
                let killed = Command::new("/bin/kill")
                    .args(["-KILL", "--", &group])
                    .output()
                    .is_ok_and(|output| output.status.success());
                if killed {
                    let _ = self.child.wait();
                    return;
                }
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;
    use std::process::{Child, Stdio};
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use super::*;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir()
                .join(format!("seam-build-test-{}-{stamp}", std::process::id()));
            fs::create_dir(&path).unwrap();
            fs::write(path.join("build-slots"), "3\n").unwrap();
            Self(path)
        }

        fn start(&self, name: &str) -> Process {
            let log = File::create(self.0.join(format!("{name}.stderr"))).unwrap();
            Process(
                fixture_command("admitted_fixture")
                    .env("SEAM_ADMISSION_FIXTURE", &self.0)
                    .env("SEAM_ADMISSION_NAME", name)
                    .env("CARGO_BUILD_JOBS", "99")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(log)
                    .spawn()
                    .unwrap(),
            )
        }

        fn marker(&self, name: &str) -> PathBuf {
            self.0.join(format!("{name}.entered"))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Process(Child);

    impl Drop for Process {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn fixture_command(test: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", &format!("build::tests::{test}"), "--nocapture"]);
        command
    }

    fn wait_for(mut ready: impl FnMut() -> bool) {
        let until = Instant::now() + Duration::from_secs(10);
        while !ready() {
            assert!(Instant::now() < until, "timed out waiting for the fixture");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn admitted_fixture() {
        let Some(dir) = std::env::var_os("SEAM_ADMISSION_FIXTURE") else {
            return;
        };
        let name = std::env::var("SEAM_ADMISSION_NAME").unwrap();
        let pool = Pool {
            dir: PathBuf::from(dir),
        };
        let _slot = pool.acquire(&name, Admission::Build).unwrap();
        let mut command = fixture_command("jobs_fixture");
        command.env("SEAM_JOBS_MARKER", pool.dir.join(format!("{name}.entered")));
        apply_jobs(&mut command, &system::root(), Some(12 * 1024 * 1024));
        assert!(command.status().unwrap().success());
        let _ = std::io::stdin().read(&mut [0]).unwrap();
    }

    #[test]
    fn jobs_fixture() {
        if let Some(marker) = std::env::var_os("SEAM_JOBS_MARKER") {
            fs::write(marker, std::env::var("CARGO_BUILD_JOBS").unwrap()).unwrap();
        }
    }

    fn fill(fixture: &Fixture) -> [Process; 3] {
        [
            "first xtask build",
            "second xtask build",
            "third xtask build",
        ]
        .map(|name| {
            let process = fixture.start(name);
            let marker = fixture.marker(name);
            wait_for(|| fs::read_to_string(&marker).is_ok_and(|text| text == "4"));
            process
        })
    }

    fn waiting(fixture: &Fixture) -> (Process, PathBuf, String) {
        let fourth = fixture.start("fourth xtask build");
        let log = fixture.0.join("fourth xtask build.stderr");
        wait_for(|| fs::read_to_string(&log).is_ok_and(|text| text.contains(SCOPE)));
        let marker = fixture.marker("fourth xtask build");
        assert!(!marker.exists());
        (fourth, marker, fs::read_to_string(log).unwrap())
    }

    #[test]
    fn fourth_build_names_holders_and_enters_after_process_death() {
        let fixture = Fixture::new();
        let [mut first, _second, _third] = fill(&fixture);
        let (_fourth, marker, report) = waiting(&fixture);
        assert!(
            report.contains("fourth xtask build waiting: all 3 xtask build slots are occupied")
        );
        for name in [
            "first xtask build",
            "second xtask build",
            "third xtask build",
        ] {
            assert!(report.contains(name), "{report}");
        }
        first.0.kill().unwrap();
        first.0.wait().unwrap();
        wait_for(|| fs::read_to_string(&marker).is_ok_and(|text| text == "4"));
    }

    #[test]
    fn a_foreign_lock_without_a_holder_makes_the_waiter_wait() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("build-slots"), "1\n").unwrap();
        let foreign = open_lock(&fixture.0.join("slot-0.lock")).unwrap();
        foreign.lock().unwrap();
        let _waiter = fixture.start("waiting xtask build");
        let log = fixture.0.join("waiting xtask build.stderr");
        wait_for(|| {
            fs::read_to_string(&log)
                .is_ok_and(|text| text.contains("holder unknown") && text.contains("slot-0.lock"))
        });
        let marker = fixture.marker("waiting xtask build");
        assert!(!marker.exists());
        drop(foreign);
        wait_for(|| fs::read_to_string(&marker).is_ok_and(|text| text == "4"));
    }

    #[test]
    fn admitted_worktrees_compile_and_keep_their_intermediates_separate() {
        let fixture = Fixture::new();
        let pool = Pool {
            dir: fixture.0.clone(),
        };
        let roots = ["a", "b"].map(|name| fixture.0.join(name));
        let shared = fixture.0.join("shared-output");
        for workspace in &roots {
            fs::create_dir_all(workspace.join("src")).unwrap();
            fs::write(
                workspace.join("Cargo.toml"),
                "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
            )
            .unwrap();
            fs::write(
                workspace.join("Cargo.lock"),
                "version = 4\n[[package]]\nname = \"fixture\"\nversion = \"0.0.0\"\n",
            )
            .unwrap();
            fs::write(workspace.join("src/lib.rs"), "pub fn hello() {}\n").unwrap();
            fs::write(
                workspace.join("build.rs"),
                r#"
use std::{env, fs, path::PathBuf, thread, time::{Duration, Instant}};
fn main() {
    let workspace = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let target = workspace.join("target");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    assert!(out.starts_with(&target), "OUT_DIR outside {target:?}: {out:?}");
    let marker = target.join("compiling");
    let name = workspace.file_name().unwrap().to_str().unwrap();
    let other = if name == "a" { "b" } else { "a" };
    let peer = workspace.parent().unwrap().join(other).join("target/compiling");
    fs::write(&marker, name).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    while !fs::read_to_string(&peer).is_ok_and(|text| text == other) {
        assert!(Instant::now() < until, "the other worktree never reached compilation");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(fs::read_to_string(marker).unwrap(), name);
}
"#,
            )
            .unwrap();
        }
        let builds = roots.map(|workspace| {
            let mut command = system::cargo();
            command
                .args(["build", "--locked", "--offline", "--quiet"])
                .env("CARGO_BUILD_BUILD_DIR", &shared)
                .env("CARGO_TARGET_DIR", &shared)
                .env("RUSTC_WRAPPER", "")
                .env("RUSTC_WORKSPACE_WRAPPER", "");
            start(
                &pool,
                "fixture build",
                &mut command,
                &workspace,
                Some(1024),
                Cache::Off,
                true,
            )
            .unwrap()
        });
        for mut build in builds {
            assert!(build.wait().unwrap().success());
        }
        assert!(!shared.exists());
    }

    #[test]
    fn incremental_is_disabled_only_with_the_cache() {
        let workspace = system::root();
        let mut cached = system::cargo();
        Cache::Sccache.apply(&mut cached, &workspace);
        let cached_env: Vec<_> = cached.get_envs().collect();
        assert!(cached_env.iter().any(|(key, value)| {
            *key == "CARGO_INCREMENTAL" && value.is_some_and(|value| value == "0")
        }));
        assert!(cached_env.iter().any(|(key, value)| {
            *key == "RUSTC_WRAPPER" && value.is_some_and(|value| value == "sccache")
        }));
        let mut uncached = system::cargo();
        Cache::Off.apply(&mut uncached, &workspace);
        assert!(
            !uncached
                .get_envs()
                .any(|(key, _)| { key == "CARGO_INCREMENTAL" || key == "RUSTC_WRAPPER" })
        );
    }

    #[test]
    fn bare_cargo_does_not_take_a_slot() {
        let fixture = Fixture::new();
        let _holders = fill(&fixture);
        let (_fourth, marker, report) = waiting(&fixture);
        assert!(report.contains("Bare cargo does not take this lock."));
        // A real bare Cargo check with no enabled targets finishes while the pool is full.
        let bare = fixture.0.join("bare");
        fs::create_dir(&bare).unwrap();
        fs::write(
            bare.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
             [features]\nemit = []\n[[bin]]\nname = \"fixture\"\npath = \"main.rs\"\nrequired-features = [\"emit\"]\n",
        ).unwrap();
        fs::write(
            bare.join("main.rs"),
            "compile_error!(\"this fixture must not compile\");\n",
        )
        .unwrap();
        fs::write(
            bare.join("Cargo.lock"),
            "version = 4\n[[package]]\nname = \"fixture\"\nversion = \"0.0.0\"\n",
        )
        .unwrap();
        let output = system::cargo()
            .current_dir(&bare)
            .args(["check", "--locked", "--offline"])
            .env("CARGO_TARGET_DIR", bare.join("target"))
            .env("CARGO_BUILD_BUILD_DIR", bare.join("target"))
            .env("RUSTC_WRAPPER", "")
            .env("RUSTC_WORKSPACE_WRAPPER", "")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!marker.exists());
        assert_eq!(
            fs::read_dir(&fixture.0)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| slot_index(&entry.path()).is_some())
                .count(),
            3
        );
    }
}
