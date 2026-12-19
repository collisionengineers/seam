//! What doctor, setup and check share: the repository, running programs and the
//! settings of this machine.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{config::Config, parse};

/// Under this much memory, builds have to be capped (plans/02).
const ROOMY_MEMORY_KIB: u64 = 16 * 1024 * 1024;

/// The cap on build jobs for such a machine.
pub const JOBS_CAP: u32 = 4;

/// The start of a new [`local_config`] file.
pub const LOCAL_HEADER: &str = "\
# Written by `cargo xtask setup` for this machine; not committed.
# Remove `mold.toml` from `include` if mold or clang is removed.
";

/// The root of the workspace.
pub fn root() -> PathBuf {
    // Cargo sets the variable for `cargo run`; the built-in value covers running
    // the program directly.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .unwrap_or_else(|| OsString::from(env!("CARGO_MANIFEST_DIR")));
    let mut dir = PathBuf::from(manifest);
    dir.pop();
    dir
}

/// The cargo that started us.
pub fn cargo() -> Command {
    let mut cargo = command(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")));
    // `cargo run` set this for xtask. Passed on, it makes cargo-machete take the
    // subcommand name for a folder to look in.
    cargo.env_remove("CARGO_PKG_NAME");
    cargo
}

/// A program, run from the root of the workspace.
pub fn command(program: impl Into<OsString>) -> Command {
    let mut command = Command::new(program.into());
    command.current_dir(root());
    command
}

/// Standard output of a command that ran and succeeded.
pub fn output(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Total memory in KiB, where it can be read (Linux).
pub fn memory_kib() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    parse::mem_total_kib(&meminfo)
}

/// Whether a machine with this much memory needs the cap on build jobs.
pub fn needs_jobs_cap(memory_kib: u64) -> bool {
    memory_kib < ROOMY_MEMORY_KIB
}

/// Whether an explicit Cargo value respects the configured cap.
pub fn within_jobs_cap(jobs: &str) -> bool {
    jobs.parse::<u32>()
        .is_ok_and(|jobs| (1..=JOBS_CAP).contains(&jobs))
}

/// Whether `.cargo/mold.toml` is meant for the machine xtask runs on.
pub fn mold_applies() -> bool {
    cfg!(all(target_os = "linux", target_arch = "x86_64"))
}

/// The per-machine settings file (see `.cargo/config.toml`).
pub fn local_config(workspace: &Path) -> PathBuf {
    workspace.join(".cargo/local.toml")
}

/// Whether this checkout links with mold.
pub fn mold_enabled() -> bool {
    std::fs::read_to_string(local_config(&root())).is_ok_and(|text| parse::includes_mold(&text))
}

pub const JOBS_ENV: &str = "CARGO_BUILD_JOBS";
pub const JOBS_ENV_FIX: &str = "export CARGO_BUILD_JOBS=4";

pub fn jobs_env() -> Option<String> {
    std::env::var_os(JOBS_ENV).map(|jobs| jobs.to_string_lossy().into_owned())
}

/// The cap on build jobs Cargo will use here, and where it is set.
pub fn jobs_cap(workspace: &Path) -> Result<Option<(String, String)>, String> {
    let local = read_jobs(&local_config(workspace))?;
    if let Some(jobs) = jobs_env() {
        return Ok(Some((jobs, JOBS_ENV.into())));
    }
    if local.is_some() {
        return Ok(local);
    }
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
    let Some(cargo_home) = cargo_home else {
        return Ok(None);
    };
    // Cargo prefers the legacy name if the account has both files.
    let legacy = cargo_home.join("config");
    read_jobs(&if legacy.is_file() {
        legacy
    } else {
        cargo_home.join("config.toml")
    })
}

fn read_jobs(path: &Path) -> Result<Option<(String, String)>, String> {
    let source = path.display().to_string();
    let jobs = match std::fs::read_to_string(path) {
        Ok(text) => Config::parse(&text).and_then(|config| config.jobs()),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => Err(error.to_string()),
    };
    jobs.map_err(|error| format!("{source}: {error}"))
        .map(|jobs| jobs.map(|jobs| (jobs, source)))
}

/// Whether setup can build a tool with bundled C sources.
pub fn has_c_compiler() -> bool {
    let compiler = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    output(command(compiler).arg("--version")).is_some()
        || (cfg!(windows)
            && command("cl.exe")
                .arg("/?")
                .output()
                .is_ok_and(|o| o.status.success()))
}
