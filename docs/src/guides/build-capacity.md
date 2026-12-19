# Build capacity

Run `cargo xtask setup` in a fresh worktree. It enables mold where available
and sets `build.jobs` in the ignored `.cargo/local.toml` to at most 4 when
`doctor` measures less than 16 GiB. Setup installs the pinned local-only
`sccache` when a C compiler is available for bundled zstd. Use
`cargo xtask doctor` to see the compiler cache and the effective jobs setting.
For `CARGO_BUILD_JOBS` over the cap, run `export CARGO_BUILD_JOBS=4`. Setup
preserves supported local configuration and reports entries that need manual editing.

The machine’s build account has one xtask pool. Setup creates
`~/.local/state/seam/xtask/build-slots` with a default of 1. After measuring,
put the recommended positive integer in that file. Every worktree under the
same account reads it before admission. A waiting step lists the holders’
PIDs, commands and worktrees where known. The operating system releases a
slot when its xtask process exits. Keep the lock files in place.

The lock applies to builds started by xtask, including the compile, test
and rustdoc steps of `xtask check` and tool installation in `xtask setup`.
Bare Cargo bypasses it, including the outer Cargo invocation that compiles
xtask itself. Follow the machine rule in `AGENTS.md` for direct
Cargo. A slot tracks the xtask process. Seam’s later command admission in
area 18 owns process-tree tracking and memory limits.

Each worktree has its own Cargo target and intermediate directories. This
lets admitted worktrees compile concurrently and keeps their integration-test
scratch directories (`CARGO_TARGET_TMPDIR`) separate. Worktrees reuse cacheable dependency compiles
through the same account-level sccache when compiler inputs match. When xtask
uses sccache for a step, it sets `CARGO_INCREMENTAL=0` because sccache does not
store incremental builds by default. After an edit, a cache miss recompiles
the crate in full. With the cache unavailable, Cargo keeps its normal
incremental settings.

## Measure on a quiet machine

For a smoke run, use `cargo xtask capacity --smoke`. Short stand-ins use the
same admitted build launcher, worktree layout and workload arguments. The
memory readings are synthetic.

For a real run, first prime the dependency downloads with a normal
`cargo xtask check`. When the host is quiet, run `cargo xtask capacity`
with the Cargo convention in `AGENTS.md`. The probe
holds the account’s xtask pool exclusively. Its own pool admits independent
copies of the current tracked workspace and local Cargo configuration.
Each invokes `cargo build --workspace --all-targets --locked --offline --quiet`,
which builds and links the workspace test targets.

For each concurrency, the cold run starts with an empty isolated sccache.
The warm run reuses that cache with fresh Cargo output directories. Both
rows report wall time, peak host memory in use and peak rise above the
round’s baseline, based on Linux `MemAvailable`, swap-out in MiB and the
percentage of wall time stalled on memory. The shared sccache daemon
reports aggregate hit rates over cacheable requests. The probe also reports
the warm hit rate for each later worktree from an individual replay with
fresh outputs, so concurrent requests cannot be counted against the wrong
worktree. Without sccache, both rounds run using Cargo alone and the hit
rate is unavailable.

The probe increases concurrency from one to the CPU count available to the
process. It reserves the larger of 1 GiB and a quarter of RAM, with an
additional 25% margin on projected build memory. It aborts its build groups
if available memory reaches the reserve, memory stalls exceed 5% of the
round's wall time, or swap-out exceeds 1% of RAM during that round. The stall
share is checked at the end and, while a round is running, only after at least
10 seconds. The reserve and swap limits apply immediately. Five
percent allows brief reclaim while detecting sustained memory stalls; one
percent allows incidental eviction of idle pages while stopping substantial
swap traffic. The `some` total in Linux memory pressure supplies stall time;
if the pressure file is absent, swap-out alone decides pressure. Swap pages
are converted using the host page size. The table shows `n/a` for unavailable
stall data. The recommendation is the highest concurrency whose cold and warm
rounds completed and each took no longer than that concurrency times its
corresponding single-build round. Run the measurement three times, retain all
three tables, and record the lowest recommendation in the toolchain plan,
section 02/B1.

If the first round stops under memory pressure before any build completes,
the command names the limit and reports no recommendation. This is a valid
measurement result: run it again when the machine is quieter. A stopped
single-build warm round also leaves no recommendation.

[Generated xtask reference](../reference/cli/xtask.md)
