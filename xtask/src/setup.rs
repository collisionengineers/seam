//! `cargo xtask setup`: what can be done for this user without sudo.

use crate::doctor::{self, Status};
use crate::system::{self, TOOLS, Tool};

/// Installs the missing cargo tools, turns mold on, and says what is left to do
/// by hand.
pub fn run() -> Result<(), String> {
    mold()?;
    for tool in TOOLS {
        install(tool)?;
    }

    let missing: Vec<_> = doctor::items()?
        .into_iter()
        .filter(|item| item.status == Status::Missing)
        .collect();
    if !missing.is_empty() {
        println!("\nStill missing; setup does not install these:");
        for item in &missing {
            doctor::print(item);
        }
    }
    Ok(())
}

/// Writes `.cargo/local.toml` when mold and clang are both there.
fn mold() -> Result<(), String> {
    if !system::mold_applies() {
        println!("mold: not used on this platform");
        return Ok(());
    }
    if system::mold_enabled() {
        println!("mold: already on (.cargo/local.toml)");
        return Ok(());
    }
    let runs = |program| system::output(system::command(program).arg("--version")).is_some();
    if !(runs("mold") && runs("clang")) {
        println!(
            "mold: off, mold or clang is not here. Run `sudo apt-get install -y mold clang`, \
             then `cargo xtask setup` again."
        );
        return Ok(());
    }
    let path = system::local_config();
    if path.exists() {
        println!(
            "mold: off. {} exists and is left as it is; add `include = [\"mold.toml\"]` to it.",
            path.display()
        );
        return Ok(());
    }
    std::fs::write(&path, system::LOCAL_CONFIG)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    println!("mold: turned on, wrote .cargo/local.toml");
    Ok(())
}

fn install(tool: &Tool) -> Result<(), String> {
    let Tool { name, version } = tool;
    if tool.installed_version().as_deref() == Some(*version) {
        println!("{name} {version}: already installed");
        return Ok(());
    }
    println!("{name} {version}: installing");
    let status = system::cargo()
        .args(["install", "--locked", name, "--version"])
        .arg(format!("={version}"))
        .status()
        .map_err(|error| format!("cargo install {name}: {error}"))?;
    if !status.success() {
        return Err(format!("cargo install {name} {version} failed: {status}"));
    }
    println!("{name} {version}: installed");
    Ok(())
}
