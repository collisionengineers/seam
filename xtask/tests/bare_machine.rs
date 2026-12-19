//! `cargo bootstrap-doctor` on a machine with nothing but rustup: `PATH` holds
//! only rustup's programs, so there is no compiler and no linker to be found, and
//! the build starts from an empty target directory.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> std::io::Result<Self> {
        let parent = Path::new(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(parent)?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        let path = parent.join(format!("bare-machine-{}-{stamp}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn doctor_builds_and_reports_without_a_linker() {
    let cargo_home = std::env::var_os("CARGO_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cargo"),
        PathBuf::from,
    );
    let scratch = Scratch::new().unwrap();
    let rustup_programs = scratch.0.join("bin");
    fs::create_dir(&rustup_programs).unwrap();
    for name in ["cargo", "rustc", "rustdoc", "rustup"] {
        symlink(
            cargo_home.join("bin").join(name),
            rustup_programs.join(name),
        )
        .unwrap();
    }
    // Rustup prepends CARGO_HOME/bin for subprocesses. Share only the already
    // downloaded registry, since Cargo resolves the workspace even offline.
    let registry = cargo_home.join("registry");
    if registry.is_dir() {
        symlink(registry, scratch.0.join("registry")).unwrap();
    }
    let target = scratch.0.join("target");
    let mut command = Command::new(rustup_programs.join("cargo"));
    command
        .args(["--offline", "bootstrap-doctor"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("PATH", &rustup_programs)
        .env("CARGO_HOME", &scratch.0)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_BUILD_BUILD_DIR", &target);
    // What the outer cargo or the caller set must not help or hinder the build.
    for name in [
        "CARGO",
        "CC",
        "CARGO_BUILD_TARGET",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_MAKEFLAGS",
        "MAKEFLAGS",
        "MFLAGS",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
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
        "sccache                    skipped (no C compiler for bundled zstd)",
        "build-essential",
    ] {
        assert!(report.contains(line), "no `{line}` in:\n{report}");
    }
}

#[test]
fn concurrent_bootstraps_share_only_the_tmp_parent() {
    let executable = std::env::current_exe().unwrap();
    let start = || {
        Command::new(&executable)
            .args([
                "--exact",
                "doctor_builds_and_reports_without_a_linker",
                "--nocapture",
            ])
            .spawn()
            .unwrap()
    };
    let mut first = start();
    let mut second = start();
    let first = first.wait().unwrap();
    let second = second.wait().unwrap();
    assert!(
        first.success() && second.success(),
        "statuses {first} and {second}"
    );
}
