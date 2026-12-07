//! Build admission and shared Cargo settings for the developer account on a host.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::system;

pub const SCOPE: &str =
    "Build admission applies to xtask build steps only. Bare cargo does not take this lock.";

pub struct Pool {
    dir: PathBuf,
}

impl Pool {
    pub fn machine() -> Result<Self, String> {
        Ok(Self {
            dir: home()?.join(".local/state/seam/xtask"),
        })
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
    pub fn acquire(&self, command: &str, exclusive: bool) -> Result<File, String> {
        let owner = format!(
            "{}PID {} · {} · {}",
            if exclusive {
                "exclusive measurement · "
            } else {
                ""
            },
            std::process::id(),
            command,
            system::root().display(),
        );
        let mut last_wait = String::new();
        loop {
            let wait = {
                let _gate = self.gate()?;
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
                        Err(TryLockError::WouldBlock) => {
                            let holder_path = path.with_extension("holder");
                            holders.push(io_at(&holder_path, fs::read_to_string(&holder_path))?);
                        }
                        Err(error) => return io_at(&path, Err(error.into())),
                    }
                }
                let measuring = holders
                    .iter()
                    .any(|holder| holder.starts_with("exclusive "));
                if !measuring && holders.len() < capacity && (!exclusive || holders.is_empty()) {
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
                let reason = if measuring {
                    "a capacity measurement needs exclusive use".to_owned()
                } else if exclusive {
                    "a capacity measurement needs an idle xtask pool".to_owned()
                } else {
                    format!("all {capacity} xtask build slots are occupied")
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
pub fn apply_jobs(command: &mut Command, memory_kib: Option<u64>) {
    if memory_kib.is_some_and(system::needs_jobs_cap) {
        let jobs = system::jobs_cap()
            .map(|(jobs, _)| jobs)
            .filter(|jobs| system::within_jobs_cap(jobs))
            .unwrap_or_else(|| system::JOBS_CAP.to_string());
        command.env("CARGO_BUILD_JOBS", jobs);
    }
}

/// Uses Cargo's shared intermediates and keeps final outputs in the worktree.
pub struct Cache {
    intermediate: PathBuf,
}

impl Cache {
    pub fn for_toolchain() -> Result<Self, String> {
        let rustc = std::env::var_os("RUSTC")
            .or_else(|| std::env::var_os("CARGO_BUILD_RUSTC"))
            .unwrap_or_else(|| "rustc".into());
        let version = system::output(system::command(rustc).arg("-vV"))
            .ok_or("could not identify the toolchain for the shared dependency build")?;
        let field = |prefix| {
            version
                .lines()
                .find_map(|line| line.strip_prefix(prefix))
                .filter(|value| {
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                })
        };
        let host = field("host: ").ok_or("rustc -vV did not report a host triple")?;
        let commit = field("commit-hash: ").ok_or("rustc -vV did not report a commit hash")?;
        let intermediate = home()?
            .join(".cache/seam/xtask/build")
            .join(format!("{host}-{commit}"));
        Ok(Self { intermediate })
    }

    pub fn apply(&self, command: &mut Command) {
        command
            .env("CARGO_BUILD_BUILD_DIR", &self.intermediate)
            .env("RUSTC_WRAPPER", "sccache")
            .env("CARGO_INCREMENTAL", "0");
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
        let _slot = pool.acquire(&name, false).unwrap();
        let mut command = fixture_command("jobs_fixture");
        command.env("SEAM_JOBS_MARKER", pool.dir.join(format!("{name}.entered")));
        apply_jobs(&mut command, Some(12 * 1024 * 1024));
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
