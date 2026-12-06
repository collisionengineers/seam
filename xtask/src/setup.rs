//! `cargo xtask setup`: what can be done for this user without sudo.

use std::io::ErrorKind;

use crate::doctor::{self, Item};
use crate::parse;
use crate::system::{self, JOBS_CAP, LOCAL_HEADER};
use crate::tools::{TOOLS, Tool};

/// Writes this machine's settings, installs the missing cargo tools, and says
/// what is left to do by hand.
pub fn run() -> Result<(), String> {
    local_config()?;
    for tool in TOOLS {
        install(tool)?;
    }

    let left: Vec<Item> = doctor::items()?.into_iter().filter(Item::fails).collect();
    if !left.is_empty() {
        println!("\nStill to do; setup does not do these:");
        for item in &left {
            doctor::print(item);
        }
    }
    Ok(())
}

/// Brings `.cargo/local.toml` up to date: mold when mold and clang are here, the
/// cap on build jobs when memory is short. What the file already says is kept.
fn local_config() -> Result<(), String> {
    let path = system::local_config();
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let before = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(failed(error)),
    };
    let mut text = before.clone().unwrap_or_else(|| LOCAL_HEADER.to_owned());
    mold(&mut text);
    jobs(&mut text);
    if text != before.as_deref().unwrap_or(LOCAL_HEADER) {
        std::fs::write(&path, text).map_err(failed)?;
        println!("wrote .cargo/local.toml");
    }
    Ok(())
}

fn mold(config: &mut String) {
    if !system::mold_applies() {
        println!("mold: not used on this platform");
        return;
    }
    if parse::includes_mold(config) {
        println!("mold: already on");
        return;
    }
    let runs = |program| system::output(system::command(program).arg("--version")).is_some();
    if !(runs("mold") && runs("clang")) {
        println!(
            "mold: off, mold or clang is not here. Install both, then `cargo xtask setup` again."
        );
        return;
    }
    if let Some(with) = parse::with_mold(config) {
        *config = with;
        println!("mold: turned on");
    } else {
        println!(
            "mold: off. .cargo/local.toml has its own `include`: add \"mold.toml\" to that array."
        );
    }
}

fn jobs(config: &mut String) {
    if !system::memory_kib().is_some_and(system::needs_jobs_cap) {
        return;
    }
    if let Some(jobs) = parse::jobs(config) {
        println!("build jobs: capped at {jobs} already");
    } else if let Some(with) = parse::with_jobs_cap(config, JOBS_CAP) {
        *config = with;
        println!("build jobs: under 16 GB, capped at {JOBS_CAP}");
    } else {
        println!("build jobs: add `jobs = {JOBS_CAP}` to `build` in .cargo/local.toml");
    }
}

fn install(tool: &Tool) -> Result<(), String> {
    let Tool { name, version } = tool;
    if tool.installed_version().as_deref() == Some(*version) {
        println!("{name} {version}: already installed");
        return Ok(());
    }
    println!("{name} {version}: installing");
    let mut command = system::cargo();
    command
        .args(["install", "--locked", name, "--version"])
        .arg(format!("={version}"));
    // `cargo install` does not read the repository's settings, so the cap on build
    // jobs has to be handed to it.
    if system::memory_kib().is_some_and(system::needs_jobs_cap)
        && std::env::var_os("CARGO_BUILD_JOBS").is_none()
    {
        command.env("CARGO_BUILD_JOBS", JOBS_CAP.to_string());
    }
    let status = command
        .status()
        .map_err(|error| format!("cargo install {name}: {error}"))?;
    if !status.success() {
        return Err(format!("cargo install {name} {version} failed: {status}"));
    }
    println!("{name} {version}: installed");
    Ok(())
}
