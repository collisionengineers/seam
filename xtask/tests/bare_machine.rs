//! `cargo bootstrap-doctor` on a machine with nothing but rustup: `PATH` holds
//! only rustup's programs, so there is no compiler and no linker to be found, and
//! the build starts from an empty target directory.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn doctor_builds_and_reports_without_a_linker() {
    let cargo_home = std::env::var_os("CARGO_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cargo"),
        PathBuf::from,
    );
    let rustup_programs = cargo_home.join("bin");
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare-machine");
    // Nothing to remove on the first run.
    let _ = std::fs::remove_dir_all(&target);

    let mut command = Command::new(rustup_programs.join("cargo"));
    command
        .args(["--offline", "bootstrap-doctor"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("PATH", &rustup_programs)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_BUILD_BUILD_DIR", &target);
    // What the outer cargo or the caller set must not help or hinder the build.
    for name in [
        "CARGO",
        "CARGO_BUILD_TARGET",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTDOC",
        "RUSTFLAGS",
    ] {
        command.env_remove(name);
    }
    let output = command.output().expect("rustup's cargo runs");

    let report = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    // 1 is doctor's own verdict; a build that fails exits with 101.
    assert_eq!(output.status.code(), Some(1), "{report}\n{errors}");
    for line in [
        "ok           rustup",
        "missing      C compiler (cc)",
        "missing      clang",
        "missing      git",
        "build-essential",
    ] {
        assert!(report.contains(line), "no `{line}` in:\n{report}");
    }
}
