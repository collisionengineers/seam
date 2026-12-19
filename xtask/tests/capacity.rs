//! Exercise the capacity CLI with concurrent stand-ins and no real workspace builds.

use std::path::Path;
use std::process::Command;

#[test]
fn admitted_stand_ins_compile_concurrently_with_separate_outputs() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["capacity", "--smoke"])
        .current_dir(workspace)
        // The admitted launcher must discard inherited shared Cargo directories.
        .env("CARGO_TARGET_DIR", workspace.join("unused-shared-output"))
        .env(
            "CARGO_BUILD_BUILD_DIR",
            workspace.join("unused-shared-output"),
        )
        .env("CARGO_BUILD_JOBS", "99")
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{report}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for count in 1..=3 {
        for phase in ["cold", "warm"] {
            assert!(
                report.lines().any(|line| {
                    let mut words = line.split_whitespace();
                    words.next().and_then(|word| word.parse::<usize>().ok()) == Some(count)
                        && words.next() == Some(phase)
                        && line.ends_with("completed")
                }),
                "missing {count} {phase} row in {report}"
            );
        }
    }
    assert!(report.contains("Recommended N:"), "{report}");
    assert!(
        report.contains("Swap out (MiB)") && report.contains("Stall (%)"),
        "{report}"
    );
}
