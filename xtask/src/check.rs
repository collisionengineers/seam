//! `cargo xtask check`: what CI runs.

use crate::build::{self, Cache, Pool};
use crate::system;
use crate::tools::TOOLS;

/// One cargo command, with an environment variable it needs.
struct Step {
    args: &'static [&'static str],
    env: Option<(&'static str, &'static str)>,
}

const fn step(args: &'static [&'static str]) -> Step {
    Step { args, env: None }
}

/// The commands in the order they run. `fast` leaves out the documentation build
/// and cargo-deny.
fn steps(fast: bool, nextest: bool) -> Vec<Step> {
    let tests: &[&str] = if nextest {
        &["nextest", "run", "--workspace", "--locked"]
    } else {
        // Documentation tests have their own step.
        &["test", "--workspace", "--all-targets", "--locked"]
    };
    let mut steps = vec![
        step(&["fmt", "--all", "--check"]),
        step(&[
            "test",
            "--locked",
            "-p",
            "xtask",
            "--test",
            "portability",
            "--",
            "workspace_portability",
            "--exact",
            "--include-ignored",
            "--nocapture",
        ]),
        // Unused dependencies. Quick, so `--fast` keeps it.
        step(&["machete"]),
        step(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
        step(tests),
        step(&["test", "--doc", "--workspace", "--locked"]),
    ];
    if !fast {
        steps.push(Step {
            args: &["doc", "--workspace", "--no-deps", "--locked"],
            env: Some(("RUSTDOCFLAGS", "-D warnings")),
        });
        steps.push(step(&["deny", "--locked", "check"]));
    }
    steps
}

/// Runs the steps, stopping at the first failure.
pub fn run(fast: bool) -> Result<(), String> {
    println!("==> plan packages");
    crate::plans::check(&system::root())?;
    let nextest = TOOLS
        .iter()
        .find(|tool| tool.name == "cargo-nextest")
        .is_some_and(|tool| tool.installed_version().is_some());
    if !nextest {
        println!(
            "cargo-nextest is not installed: running the tests with `cargo test`. \
             `cargo xtask setup` installs it."
        );
    }
    let sccache = TOOLS.iter().find(|tool| tool.name == "sccache");
    if !sccache.is_some_and(|tool| tool.installed_version().as_deref() == Some(tool.version)) {
        return Err("the pinned sccache is missing; run `cargo xtask setup`".into());
    }
    let pool = Pool::machine()?;
    let cache = Cache::for_toolchain()?;
    let memory = system::memory_kib();
    println!("{}", build::SCOPE);
    for Step { args, env } in steps(fast, nextest) {
        let line = format!("cargo {}", args.join(" "));
        println!("\n==> {line}");
        let mut command = system::cargo();
        command.args(args);
        if let Some((key, value)) = env {
            command.env(key, value);
        }
        let _slot = if matches!(args[0], "clippy" | "nextest" | "test" | "doc") {
            let slot = pool.acquire(&line, false)?;
            cache.apply(&mut command);
            build::apply_jobs(&mut command, memory);
            Some(slot)
        } else {
            None
        };
        let status = command
            .status()
            .map_err(|error| format!("{line}: {error}"))?;
        if !status.success() {
            return Err(format!("check failed at `{line}`"));
        }
        if args[0] == "doc" {
            crate::docs::run()?;
        }
    }
    println!("\nAll checks passed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(fast: bool, nextest: bool) -> Vec<String> {
        steps(fast, nextest)
            .iter()
            .map(|step| step.args[..step.args.len().min(2)].join(" "))
            .collect()
    }

    #[test]
    fn the_order_of_the_full_check() {
        assert_eq!(
            names(false, true),
            [
                "fmt --all",
                "test --locked",
                "machete",
                "clippy --workspace",
                "nextest run",
                "test --doc",
                "doc --workspace",
                "deny --locked",
            ]
        );
    }

    #[test]
    fn fast_leaves_out_the_documentation_and_deny() {
        assert_eq!(
            names(true, false),
            [
                "fmt --all",
                "test --locked",
                "machete",
                "clippy --workspace",
                "test --workspace",
                "test --doc",
            ]
        );
    }
}
