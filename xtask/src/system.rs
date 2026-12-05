//! What doctor, setup and check share: the repository, running programs, the
//! pinned cargo tools and the mold switch.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use crate::parse;

/// A cargo tool `cargo xtask setup` installs.
pub struct Tool {
    /// Crate and program name, `cargo-<subcommand>`.
    pub name: &'static str,
    /// The exact version installed.
    pub version: &'static str,
}

/// The pinned cargo tools, checked on crates.io on 2026-12-05. The rest of the
/// list in plans/02 is added by the issue that first needs each one.
pub const TOOLS: &[Tool] = &[
    Tool {
        name: "cargo-nextest",
        version: "0.9.152",
    },
    Tool {
        name: "cargo-deny",
        version: "0.22.3",
    },
];

impl Tool {
    /// The name cargo knows it by: `nextest` for `cargo-nextest`.
    pub fn subcommand(&self) -> &'static str {
        self.name.trim_start_matches("cargo-")
    }

    /// The version installed now, if any.
    pub fn installed_version(&self) -> Option<String> {
        let text = output(cargo().args([self.subcommand(), "--version"]))?;
        parse::tool_version(&text).map(str::to_owned)
    }
}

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
    command(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")))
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

/// Whether `.cargo/mold.toml` is meant for the machine xtask runs on.
pub fn mold_applies() -> bool {
    cfg!(all(target_os = "linux", target_arch = "x86_64"))
}

/// The per-machine file that turns mold on (see `.cargo/config.toml`).
pub fn local_config() -> PathBuf {
    root().join(".cargo").join("local.toml")
}

/// What setup writes into [`local_config`].
pub const LOCAL_CONFIG: &str = "\
# Written by `cargo xtask setup`; not committed. Delete this file if mold or clang
# is removed from this machine.
include = [\"mold.toml\"]
";

/// Whether this checkout links with mold.
pub fn mold_enabled() -> bool {
    std::fs::read_to_string(local_config()).is_ok_and(|text| parse::includes_mold(&text))
}
