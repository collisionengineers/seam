//! `cargo xtask fuzz`: the long run of the fuzz targets of the framing
//! (`crates/seam-proto/tests/fuzz.rs`). They are seeded random tests; running
//! coverage-guided ones needs cargo-fuzz and nightly (issue #45).

use crate::system;

/// How long one run is, unless told otherwise: package 10/P2's "done when".
pub const DEFAULT_SECONDS: u64 = 600;

const ARGS: &[&str] = &[
    "test",
    "--release",
    "--locked",
    "--package",
    "seam-proto",
    "--test",
    "fuzz",
    "--",
    "fuzz_long",
    "--exact",
    "--ignored",
    "--nocapture",
];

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

/// Fuzzes for `seconds`, from `seed` or from one the test picks and prints.
pub fn run(seconds: u64, seed: Option<u64>) -> Result<(), String> {
    let status = system::cargo()
        .args(ARGS)
        .envs(env(seconds, seed))
        .status()
        .map_err(|error| format!("cargo test: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("fuzzing failed; the output above names the case".into())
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
}
