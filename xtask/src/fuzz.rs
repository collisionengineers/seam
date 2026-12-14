//! `cargo xtask fuzz`: the long run of the fuzz targets. They are seeded,
//! structure-aware random tests in `tests/fuzz.rs` of their crate; running
//! coverage-guided ones needs cargo-fuzz and a nightly toolchain (issue #45).

use crate::system;

/// How long one target runs, unless told otherwise: the "done when" of the
/// packages that have a target (10/P2, 12/M2).
pub const DEFAULT_SECONDS: u64 = 600;

/// A fuzz target: the integration test of a crate that holds it.
#[derive(Debug)]
struct Target {
    name: &'static str,
    package: &'static str,
    test: &'static str,
}

/// The targets, in the order they run.
const TARGETS: &[Target] = &[
    Target {
        name: "proto",
        package: "seam-proto",
        test: "fuzz",
    },
    Target {
        name: "vt_parser",
        package: "seam-vt",
        test: "fuzz",
    },
];

fn find(name: &str) -> Result<&'static Target, String> {
    TARGETS
        .iter()
        .find(|target| target.name == name)
        .ok_or_else(|| {
            format!(
                "no fuzz target named `{name}`; the targets are {}",
                TARGETS
                    .iter()
                    .map(|target| target.name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

/// What the test reads, and what keeps the checks of a debug build in the
/// release build.
fn env(seconds: u64, seed: Option<u64>) -> Vec<(&'static str, String)> {
    let mut env = vec![
        ("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", "true".to_owned()),
        ("CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS", "true".to_owned()),
        ("SEAM_FUZZ_SECONDS", seconds.to_string()),
    ];
    if let Some(seed) = seed {
        env.push(("SEAM_FUZZ_SEED", seed.to_string()));
    }
    env
}

/// Fuzzes each target (or the one named) for `seconds`, from `seed` or from
/// one the test picks and prints.
pub fn run(target: Option<&str>, seconds: u64, seed: Option<u64>) -> Result<(), String> {
    match target {
        Some(name) => run_one(find(name)?, seconds, seed),
        None => TARGETS
            .iter()
            .try_for_each(|target| run_one(target, seconds, seed)),
    }
}

fn run_one(target: &Target, seconds: u64, seed: Option<u64>) -> Result<(), String> {
    let args = [
        "test",
        "--release",
        "--locked",
        "--package",
        target.package,
        "--test",
        target.test,
        "--",
        "fuzz_long",
        "--exact",
        "--ignored",
        "--nocapture",
    ];
    println!("==> fuzz target {} for {seconds} s", target.name);
    let status = system::cargo()
        .args(args)
        .envs(env(seconds, seed))
        .status()
        .map_err(|error| format!("cargo {}: {error}", args.join(" ")))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "fuzzing {} failed; the output above names the case",
            target.name
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_of_a_run() {
        let value = |seed, name| {
            env(7, seed)
                .into_iter()
                .find_map(|(key, value)| (key == name).then_some(value))
        };
        assert_eq!(value(None, "SEAM_FUZZ_SECONDS").as_deref(), Some("7"));
        assert_eq!(value(None, "SEAM_FUZZ_SEED"), None);
        assert_eq!(value(Some(9), "SEAM_FUZZ_SEED").as_deref(), Some("9"));
        let checks = value(None, "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS");
        assert_eq!(checks.as_deref(), Some("true"));
    }

    #[test]
    fn the_targets_are_named() {
        assert_eq!(find("proto").map(|target| target.package), Ok("seam-proto"));
        assert_eq!(
            find("vt_parser").map(|target| target.package),
            Ok("seam-vt")
        );
        let unknown = find("missing").unwrap_err();
        assert!(
            unknown.contains("`missing`")
                && unknown.contains("proto")
                && unknown.contains("vt_parser"),
            "{unknown}"
        );
    }
}
