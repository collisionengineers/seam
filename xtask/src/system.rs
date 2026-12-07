//! What doctor, setup and check share: the repository, running programs and the
//! settings of this machine.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use crate::parse;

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
pub fn local_config() -> PathBuf {
    root().join(".cargo").join("local.toml")
}

/// Whether this checkout links with mold.
pub fn mold_enabled() -> bool {
    std::fs::read_to_string(local_config()).is_ok_and(|text| parse::includes_mold(&text))
}

/// The cap on build jobs cargo will use here, and where it is set.
pub fn jobs_cap() -> Option<(String, String)> {
    if let Ok(jobs) = std::env::var("CARGO_BUILD_JOBS") {
        return Some((jobs, "CARGO_BUILD_JOBS".into()));
    }
    let user = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")))
        .map(|dir| dir.join("config.toml"));
    std::iter::once(local_config())
        .chain(user)
        .find_map(|path| {
            let jobs = parse::jobs(&std::fs::read_to_string(&path).ok()?)?;
            Some((jobs, path.display().to_string()))
        })
}
