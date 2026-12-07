# Build capacity

Run `cargo xtask setup` in a fresh worktree. It installs the pinned local-only
`sccache`, enables mold where available, and sets `build.jobs` in the ignored
`.cargo/local.toml` to at most 4 when `doctor` measures less than 16 GiB. Use
`cargo xtask doctor` to see the memory and effective jobs setting.

The machine’s build account has one xtask pool. Setup creates
`~/.local/state/seam/xtask/build-slots` with a default of 1. After measuring,
put the recommended positive integer in that file. Every worktree under the
same account reads it before admission. A waiting step lists the holders’
PIDs, commands and worktrees. The operating system releases a slot when its
xtask process exits. Leave the lock files in place so all processes keep
locking the same files.

The lock applies to builds started by xtask, including the compile, test
and rustdoc steps of `xtask check` and tool installation in `xtask setup`.
Bare Cargo bypasses it, including the outer Cargo invocation that compiles
xtask itself. Follow the machine rule in [AGENTS.md](../../AGENTS.md) for direct
Cargo. A slot tracks the xtask process. Seam’s later command admission in
area 18 owns process-tree tracking and memory limits.

`xtask check` uses `sccache` and shares Cargo’s intermediate directory at
`~/.cache/seam/xtask/build/<rustc-host>-<rustc-commit>`. Cargo coordinates
access to the shared intermediates and rebuilds artifacts when their inputs
change. Worktrees retain separate final artifacts. The shared intermediate
directory can make Cargo wait for its own lock even after xtask admits a step.

## Measure on a quiet machine

For a smoke run, use `cargo xtask capacity --smoke`. It launches short stand-ins
in distinct output directories and prints a table with synthetic memory data.

For a real run, first prime the dependency downloads with a normal
`cargo xtask check`. When the host is quiet, run `cargo xtask capacity`
with the Cargo convention in [AGENTS.md](../../AGENTS.md). The measurement
takes the xtask pool exclusively and runs offline builds of the current
workspace. Each build gets separate, empty target and intermediate
directories. The compiler wrapper and incremental compilation are off,
so each result measures cold compilation. The command increases concurrency
from one up to the CPU count available to the process. Its recommendation
is the highest concurrency that completed within the reserve.

The table reports elapsed time, peak host memory in use and the peak increase
over the start of the round, derived from Linux `MemAvailable`. It keeps at
least the larger of 1 GiB or a quarter of RAM in reserve, with another 25%
margin on projected demand. It samples memory and swap-outs during a round
and aborts its build groups at the reserve or on detected swap-out. These
checks guide the probe on a quiet host. Host activity between samples can
affect the results. Record the tables for both hosts in the [toolchain plan](../../plans/02-repo-and-toolchain.md#build-capacity-02b1).

[Generated xtask reference](../reference/xtask.md)
