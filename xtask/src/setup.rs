//! `cargo xtask setup`: what can be done for this user without sudo.

use std::io::ErrorKind;

use crate::build::{self, Admission, Pool};
use crate::config::Config;
use crate::doctor::{self, Item};
use crate::parse;
use crate::system::{self, JOBS_CAP, LOCAL_HEADER};
use crate::tools::{TOOLS, Tool, cache_install};

/// Writes this machine's settings, installs the missing cargo tools, and says
/// what is left to do by hand.
pub fn run() -> Result<(), String> {
    let pool = Pool::machine()?;
    pool.initialize()?;
    println!("{}", build::SCOPE);
    let memory = system::memory_kib();
    local_config(memory)?;
    let has_cc = system::has_c_compiler();
    for tool in TOOLS {
        match cache_install(tool, has_cc) {
            Ok(()) => install(tool, &pool, memory)?,
            Err(reason) => println!("{}: {reason}", tool.name),
        }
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
fn local_config(memory: Option<u64>) -> Result<(), String> {
    let path = system::local_config(&system::root());
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let before = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(failed(error)),
    };
    let mut text = before.clone().unwrap_or_else(|| LOCAL_HEADER.to_owned());
    let settings = |text: &mut String| {
        jobs(text, memory, system::jobs_env().as_deref())?;
        mold(text)
    };
    settings(&mut text).map_err(|error| format!("{}: {error}", path.display()))?;
    if text != before.as_deref().unwrap_or(LOCAL_HEADER) {
        std::fs::write(&path, text).map_err(failed)?;
        println!("wrote .cargo/local.toml");
    }
    Ok(())
}

fn mold(config: &mut String) -> Result<(), String> {
    if !system::mold_applies() {
        println!("mold: not used on this platform");
        return Ok(());
    }
    if parse::includes_mold(config) {
        println!("mold: already on");
        return Ok(());
    }
    let runs = |program| system::output(system::command(program).arg("--version")).is_some();
    if !(runs("mold") && runs("clang")) {
        println!(
            "mold: off, mold or clang is not here. Install both, then `cargo xtask setup` again."
        );
    } else if let Some(with) = Config::parse(config)?.with_mold()? {
        *config = with;
        println!("mold: turned on");
    } else {
        println!(
            "mold: off. .cargo/local.toml has its own `include`: add \"mold.toml\" to that array."
        );
    }
    Ok(())
}

fn jobs(config: &mut String, memory: Option<u64>, from_env: Option<&str>) -> Result<(), String> {
    let settings = Config::parse(config)?;
    let jobs = settings.jobs()?;
    if !memory.is_some_and(system::needs_jobs_cap) {
        return Ok(());
    }
    if let Some(value) = from_env.filter(|value| !system::within_jobs_cap(value)) {
        return Err(format!(
            "{}={value} overrides build.jobs below 16 GiB. Run `{}`, then rerun setup.",
            system::JOBS_ENV,
            system::JOBS_ENV_FIX,
        ));
    }
    if let Some(with) = settings.with_jobs_cap(JOBS_CAP)? {
        *config = with;
        println!("build jobs: under 16 GiB, capped at {JOBS_CAP}");
    } else if let Some(jobs) = jobs {
        println!("build jobs: capped at {jobs} already");
    }
    Ok(())
}

fn install(tool: &Tool, pool: &Pool, memory: Option<u64>) -> Result<(), String> {
    let Tool { name, version } = tool;
    if tool.is_installed() {
        println!("{name} {version}: already installed");
        return Ok(());
    }
    println!("{name} {version}: installing");
    let mut command = system::cargo();
    command
        .args(["install", "--locked", name, "--version"])
        .arg(format!("={version}"));
    if *name == "sccache" {
        command.arg("--no-default-features");
    }
    // Cargo install does not read the worktree's local config.
    build::apply_jobs(&mut command, &system::root(), memory);
    let _slot = pool.acquire(&format!("cargo install {name}"), Admission::Build)?;
    let started = std::time::Instant::now();
    let status = command
        .status()
        .map_err(|error| format!("cargo install {name}: {error}"))?;
    if !status.success() {
        return Err(format!("cargo install {name} {version} failed: {status}"));
    }
    println!(
        "{name} {version}: installed in {:.1}s",
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_names_the_environment_override_and_command_to_fix_it() {
        let mut config = "build.jobs = 2\n".to_owned();
        let before = config.clone();
        let error = jobs(&mut config, Some(12 * 1024 * 1024), Some("8")).unwrap_err();
        assert!(error.contains("CARGO_BUILD_JOBS=8"), "{error}");
        assert!(error.contains("export CARGO_BUILD_JOBS=4"), "{error}");
        assert_eq!(config, before);
        jobs(&mut config, Some(12 * 1024 * 1024), Some("4")).unwrap();
        assert_eq!(config, before);
    }

    #[test]
    fn setup_rejects_quoted_numeric_jobs_without_modifying_config() {
        let mut config = "include = [\"mold.toml\"]\nbuild.jobs = \"2\"\n".to_owned();
        let before = config.clone();
        let error = jobs(&mut config, Some(12 * 1024 * 1024), Some("4")).unwrap_err();
        assert!(error.contains("build.jobs must be an integer"), "{error}");
        assert_eq!(config, before);
    }

    #[test]
    fn setup_skips_only_the_compiler_cache_without_cc() {
        let skipped: Vec<_> = TOOLS
            .iter()
            .filter(|tool| cache_install(tool, false).is_err())
            .map(|tool| tool.name)
            .collect();
        assert_eq!(skipped, ["sccache"]);
        assert!(TOOLS.iter().all(|tool| cache_install(tool, true).is_ok()));
    }
}
