# 02 · Repository, toolchain and how we build

What the repository looks like on day one, what must be on the machine, and the rules every change follows. This is milestone M0 in the [roadmap](04-roadmap.md).

## Where the code lives

**Its own git repository**, not a folder of tmux-controller. The plans were written in a folder `tmc-harness/` inside the tmux-controller checkout. On 2026-12-06 that folder became this repository: `seam`, private, in the same organisation, checked out beside tmux-controller. tmux-controller keeps running from `~/tmc-stable` and is not touched.

The reference repos are study material and are **not committed**. `references/` is ignored by git. `xtask refs` fetches each one at the pinned version in `references.toml`:

| Reference | Version studied | Licence |
|---|---|---|
| tmux | development tree after 3.8 (`configure.ac` says `next-3.9`, `CHANGES` opens with 3.7c to 3.8; protocol 8) | ISC |
| OpenSSH portable | 10.6p2 | BSD-style |
| Tailscale | 1.107.0 | BSD-3-Clause |
| Codex | the tree as copied on 2026-12-05 | Apache-2.0 |
| pi | coding-agent 1.8.0 | check `references/pi` licence file at M0 |

The copies here have no `.git`, so a version label is all we know. M0 fetches each from upstream, records the commit, and notes any difference from the copy studied (by content hash). We write our own code. Where we port an algorithm or a table closely (for example escape-sequence handling from tmux), the file says so and `NOTICE` carries the original licence.

## Layout

```
seam/
├─ Cargo.toml              workspace: members, shared dependency versions, lints, profiles
├─ Cargo.lock              committed
├─ rust-toolchain.toml     pinned stable toolchain + components + targets
├─ rustfmt.toml  clippy.toml  deny.toml  .cargo/config.toml  .editorconfig
├─ AGENTS.md               rules for agents working in this repo (short; points into docs/)
├─ README.md  CHANGELOG.md  LICENSE  NOTICE
├─ references.toml         pinned versions of the reference repos
├─ crates/
│   ├─ seam-base/  seam-proto/  seam-sys/  seam-store/
│   ├─ seam-vt/  seam-mux/
│   ├─ seam-llm/  seam-agent/  seam-tools/  seam-safety/
│   ├─ seam-team/  seam-guest/  seam-ext/  seam-mcp/
│   ├─ seam-net/  seam-coord/  seam-ssh/
│   ├─ seam-node/  seam-client/  seam-tui/  seam-desktop/
│   └─ seam/                the binary
├─ xtask/                  developer tasks, in Rust (no make, no just, no shell scripts)
├─ assets/                 files compiled into the binary
│   ├─ profiles/           shipped profiles (lead, sublead, planner, reviewer, worker, explorer …)
│   ├─ skills/             built-in knowledge for agents (how to lead, delegate, use panes …)
│   ├─ workflows/          shipped workflows
│   ├─ prompts/            system prompt sections
│   ├─ shell/              shell integration snippets (bash, zsh, fish): a few lines of shell each; whether these are allowed under "all Rust" is the owner's call (05)
│   └─ themes/  keys/      default theme and key tables
├─ tests/                  workspace member package (`tests/Cargo.toml`) for whole-system suites
│   ├─ e2e/                whole-node tests: start a node, drive it through the protocol
│   ├─ interop/            against real tmux, OpenSSH, vendor CLIs (opt-in, need the programs)
│   ├─ corpus/             recorded terminal traces and model streams
│   └─ fakes/              fake model provider, fake guest CLI, fake sshd, fake relay
├─ benches/                workspace member package (`benches/Cargo.toml`) for performance tests with budgets
├─ fuzz/                   fuzz targets (`fuzz/Cargo.toml`: parser, protocol decoder, ssh packets, net packets)
├─ docs/                   the book (see 03-documentation)
├─ plans/                  these plans; each moves into docs/ as its area is built
└─ references/             (ignored) study material
```

Crate contents and dependency rules are in [01-architecture](01-architecture.md#the-crates). Each crate has a `README.md` saying what it is for, what it must never depend on, and where its tests are.

## What must be on the machine

Checked on this machine (Ubuntu 26.04 under WSL2, x86-64, 8 cores, 12 GB memory, 395 GB free) on 2026-12-05.

| Need | State here | M0 action |
|---|---|---|
| `rustup` with a pinned stable toolchain, `rustfmt`, `clippy`, `rust-src`, `rust-analyzer`, `llvm-tools` | **missing** (no `rustc`, `cargo`, `rustup`) | install rustup for this user; the toolchain comes from `rust-toolchain.toml` |
| a nightly toolchain | missing | install beside stable, used only for fuzzing and `cargo udeps` |
| target `x86_64-unknown-linux-musl` (static node binary) | missing | `rustup target add`; needs `musl-tools` |
| target `x86_64-pc-windows-msvc` (desktop app) | missing | build on the Windows machine (cealex, reachable over ssh) through CI, and locally with `cargo-xwin`; decide at M0 which is the release path |
| C compiler and `make` (for the few `-sys` crates we allow) | gcc present | none |
| `pkg-config` | present | none |
| fast linker (`mold`), `clang` | missing | install; `.cargo/config.toml` uses mold for dev builds |
| `cmake` | missing | only if we choose the aws-lc crypto backend ([05](05-decisions.md)); otherwise not needed |
| `git` 2.53 | present | none |
| GUI build libraries for the desktop app on Linux (X11/Wayland, xkbcommon, Vulkan or GL headers) | not checked | install when the desktop track starts; the app's target is Windows, Linux builds are for development |
| kernel features for the sandbox: user namespaces, Landlock, seccomp, cgroup v2 | user namespaces on, cgroup v2 mounted, `bwrap` present, systemd user session running. The Landlock line was not readable from here | `seam doctor` checks all four at run time; M0 writes the check |
| `/dev/net/tun` | present | used only by the later IP mode of the mesh |
| programs for interop tests: `tmux` 3.8, `ssh`/`sshd`, `tailscale`, the vendor CLIs | all present | none |
| for the opt-in artifact browser test (`32/A3d`, [area 32](areas/32-artifacts.md)): Chromium, Firefox and WebKit, each with its WebDriver | not checked | none for the default run; `xtask doctor` lists them as optional, with the command that installs each, and the test is skipped, and says so, when one is missing |

Cargo tools, installed by `xtask setup` at pinned versions: `cargo-nextest` (test runner), `cargo-deny` (licences, advisories, banned crates), `cargo-insta` (snapshot tests), `cargo-llvm-cov` (coverage), `cargo-machete` (unused dependencies), `cargo-fuzz`, `cargo-xwin`, `sccache`, `mdbook`, `hyperfine`, `samply`. The optional developer tool `sccache` compiles bundled zstd C code, so setup installs it only where a C compiler is available. Seam binaries do not link it.

**Nothing in this table is installed by the planning work.** Installing is the first step of M0 and is the owner's go-ahead ([05](05-decisions.md#for-the-owner)).

One step is by hand: installing rustup (`xtask` needs cargo to exist). After that `xtask setup` installs what is missing and prints what it did. `xtask doctor` checks the machine against this table and fails with the exact command to run. Both are written in M0 and both are how a second developer machine (or an agent's fresh worktree) gets ready.

### Memory on this machine

12 GB with several agents running is tight for Rust release builds with link-time optimisation. Rules: dev builds use mold, `debug = "line-tables-only"` and split debug info; `[profile.release]` uses thin LTO and `codegen-units = 16`; a `dist` profile (fat LTO, one codegen unit, stripped) is built only for releases and only one at a time; `sccache` is used where installed; cargo `jobs` is capped in the ignored `.cargo/local.toml` when `xtask doctor` sees less than 16 GB. Heavy builds can go to another node once the mesh exists. Until then a build lock in `xtask` limits how many `xtask` builds run at once (the number is measured in M0: [04](04-roadmap.md), "Build capacity"; what the lock does and does not admit is in [Build capacity](#build-capacity-02b1)), worktrees share cached dependency compiles through `sccache`, and the jobs cap follows the machine's memory; a memory limit on one runaway link step is the control group of `17/F7` on Seam's own commands from M2, not part of the `xtask` lock.

### The packages of this file

`02/B1` is defined in [areas/18](areas/18-orchestration.md) and described below. `02/B2` to `02/B11` are defined, with milestone, needs and check, in the second table of [areas/36](areas/36-qualification-release-support.md#work-packages), because `cargo xtask check` reads package rows from the area files: the dependency survey (`B2`, #34), pinned reference sources (`B3`, #36), the plan overview (`B4`, #38), the static musl build on every pull request (`B5`, #42), an owner and a check for every pinned cargo tool (`B6`, #45), the setup guide matched to those tools (`B7`, #44), the inventory of test targets and the checks against hollow code (`B8`), the package checker's later rules (`B9`), checks pinned on the trusted base (`B10`) and the neutral review brief (`B11`). `02/S2` is in [areas/31](areas/31-work-and-context.md).

### Build capacity (02/B1)
**Awaiting capacity measurements on WSL and the `rowan` Linux machine.**

`02/B1` is issue [#35](https://github.com/collisionengineers/seam/issues/35) and is M0 work. It is narrowed to what `xtask` can do without `seam-sys`:

- **The lock.** `xtask` takes it before a build step, so that only the configured number of `xtask` builds run at once under the machine’s build account. Every worktree uses the same account-level `~/.local/state/seam/xtask/build-slots` file. The default is one slot. A queued build names the available holder PIDs, steps and worktrees, and says why it waits.
- **The cache.** Each worktree keeps its own Cargo target and intermediate directories. Cargo holds an exclusive lock on a build directory during compilation, so worktree-local directories allow admitted builds to compile concurrently and give tests separate scratch space. The optional compiler cache, `sccache`, shares cacheable dependency compiles across worktrees when the toolchain, flags, features and other compiler inputs match. Cache-enabled steps use `CARGO_INCREMENTAL=0` because sccache cannot store incremental builds by default. A cache miss after an edit rebuilds the crate in full.
- **The jobs cap.** Cargo `jobs`, written into the ignored per-machine `.cargo/local.toml` from the memory that `cargo xtask doctor` measures (capped when it sees less than 16 GB), because the committed file is the same on every machine. B1 sets no memory limit: Cargo has no such setting. A memory limit on a build is the control-group limit of `17/F7` on the agent's own commands, applied by `18/W3c` (M2); until then the jobs cap and the machine rule of `AGENTS.md` are what protect memory.
- **The measurements.** How many `xtask` builds each machine carries with the workspace as it then is, written here and into `AGENTS.md`, using [the capacity command](../docs/src/guides/build-capacity.md). Each round reports swap-out and the memory stall share; it stops at the memory reserve, above 5% stalled wall time, or above 1% of RAM swapped out. When memory pressure statistics are unavailable, swap-out alone decides pressure. The recommendation is the highest count whose cold and warm rounds completed and each took at most that count times its corresponding single-build round.

**What it does not do, plainly.** The lock admits only build steps that `xtask` starts. A bare `cargo test` or `cargo check` bypasses it, as does the outer Cargo invocation that compiles or locates `xtask`. Environment variables or a compiler wrapper alone do not prove that every direct Cargo process was admitted. Until `18/W3a`, direct Cargo stays under the machine rule of `AGENTS.md` (at most four build jobs and one Cargo command at a time, until #35 measures a better number); that is a rule agents follow, not a control. What admits direct Cargo is, inside a `shell` call of Seam's own agent, the slot of `18/W3a` (M2) and, for a process outside Seam, nothing: a launcher or jobserver that wraps direct Cargo may be measured in #35 and adopted only with a test that shows every process admitted. The pool of target directories, the one-slot-per-command rule and the byte budgets are W3a and W3b in [area 18](areas/18-orchestration.md#command-scoped-build-slots), not B1.

**Needs:** the workspace skeleton and toolchain (#1, merged as #40); #35 is this package, not a need of it. **Size:** 2–3 days.

**Done when:** two `xtask` fixture processes contend and only the configured capacity enters; process death releases the lock; the child sees the job cap; and a bare-Cargo fixture is reported as outside the wrapper and is not counted as admitted. The measurements on the physical machines are recorded separately from that fixture.

## Dependencies

Policy:

1. **Pure Rust first.** A crate with C or C++ inside needs a line in `deny.toml` and a reason in [05-decisions](05-decisions.md). The node binary must build for musl as one static file.
2. **Few and well kept.** Every new dependency is named in the pull request with what it replaces and what it costs in build time and size. `cargo-deny` and `cargo-machete` run in CI.
3. **We write the parts that are the product** (emulator, multiplexer, protocol, agent loop, path layer, ssh protocol). We do not write cryptographic primitives, a QUIC stack, TLS, an async runtime, or a GPU text renderer.
4. **Versions are pinned in the workspace `Cargo.toml`** and updated on purpose, not by drift.

Candidates, with the version current on crates.io on 2026-12-05. Each is confirmed or replaced in the area's first spike; none is settled by this table.

| Use | Candidate | Notes |
|---|---|---|
| async runtime | `tokio` 1.54 | one runtime for the node; current-thread where a crate allows |
| serialisation | `serde` 1.0, `serde_json`, `postcard` 1.2 (binary form) | binary form is a spike: postcard against MessagePack (`rmp-serde`) |
| schema | `schemars` 1.2 | protocol and config schemas, generated |
| command line | `clap` 4.6 | also generates the command reference |
| embedded index | `redb` 5.0 | pure Rust; `fjall` 3.1 is the alternative. Not SQLite (C) |
| search index | `tantivy` 0.27 | later, for search across transcripts and scrollback |
| escape parser | `vte` 0.15 for the state machine at first; our own grid and screen | decide in the emulator spike whether to keep `vte` |
| PTY and Linux calls | `rustix` 1.1 | our own PTY code in `seam-sys`; `portable-pty` 0.9 only as a reference |
| sandbox | `landlock` 0.4, `seccompiler` 0.5 | namespaces by our own code over `rustix` |
| HTTP client | `hyper` 1.13 + `rustls` 0.23, or `reqwest` 0.13 | model providers; streaming responses are parsed by our code |
| TLS and QUIC | `rustls` 0.23, `quinn` 0.11 | crypto backend is a decision: `ring` 0.17, `aws-lc-rs` 1.19 (C), or the pure-Rust provider (`rustls-rustcrypto`, still a pre-release) |
| keys and ciphers | `ed25519-dalek` 3, `x25519-dalek` 3, `chacha20poly1305` 0.11, `ml-kem` 0.3, `ssh-key` 0.7 | RustCrypto family, pure Rust |
| MCP | initial candidate: our own client and server with `rmcp` as reference. Also measure `rmcp` behind our own interface | `29/MC1` compares both candidates on both eras, measures dependency and control costs under O3 and records the decision. [MCP SDK study](research/mcp.md#for-seam) |
| git | the `git` program behind a trait at first; `gix` 0.91 evaluated later | |
| markdown, diff, highlight | `pulldown-cmark` 0.13, `similar` 3.2, `syntect` 5.3 or `tree-sitter` 0.27 | shared by both clients through `seam-client` |
| compression | `lz4_flex` 0.14 (recordings, pure Rust), `ruzstd` or `zstd` | `zstd` is C; prefer lz4 unless size matters |
| desktop | one of `gpui` 0.2 + `gpui-component` 0.12, `iced` 0.14, `egui` 0.38; all on `wgpu` 31 / `cosmic-text` 0.19 | chosen by a spike ([areas/22](areas/22-desktop-app.md)) |
| tests | `insta` 1.49, `proptest` 1.12, `criterion` 0.8 | |
| logging | `tracing` 0.1 | structured; the node's own log is one of its event streams |

Reference implementations we read but do not depend on: `russh` 0.66 (ssh), `iroh` 1.6 (path layer on QUIC), `boringtun` 0.7 (WireGuard), `alacritty_terminal` 0.26 and `vt100` 0.18 (emulators), `ratatui` 0.30 (terminal widgets).

## Rules for code

- **Lints** are set once in the workspace: `unsafe_code = "deny"` everywhere except `seam-sys` (where each `unsafe` block has a `// SAFETY:` comment), `clippy::all` and a chosen set of `clippy::pedantic`, `clippy::todo` and `clippy::unimplemented` (workspace lints verified by `02/B8`), `missing_docs` on public items of library crates, no `unwrap` or `expect` outside tests and `xtask`, no holding a lock across an `await`. Unexplained crate-wide `#![allow(dead_code)]`, `#![allow(unused_*)]` or `#![allow(missing_docs)]` in non-test crates fail `cargo xtask check` (`02/B8`). Unimplemented platform or conditional branches either do not exist until their package lands or return a typed `Unsupported` error tested as a refusal.
- **Errors**: one error type per crate with `thiserror`-style enums; protocol errors have stable codes. `anyhow`-style catch-alls only in the binary and `xtask`.
- **No blocking in async code**; file and process work goes through `seam-sys`. Only `seam-store` (through `seam-sys`, `11/S14`) opens journal or store files for writing; direct filesystem writes to store paths outside `seam-store` fail the crate-boundary check (`11/S14`). Production crates never substitute a separate in-memory audit store for the durable audit path: losing audit durability fails closed on the guarded operation (`11/S24`), and keeping fake audit stores out of production crates is checked in review.
- **Principal-derived authority in schemas**: schema checks in `cargo xtask check` (`03/X2`) reject any protocol or MCP tool input schema that accepts a caller-supplied caller-identity or self-approval field (such as `authority`, `caller_principal` or `approved_by`); caller identity comes only from the authenticated transport or thread (`17/F5` enforces this at runtime), while fields naming a subject or target use explicit target or signed-delegation field names.
- **No host paths or evaluation leaks in production surfaces**: `cargo xtask check` (`02/B8`) scans the repository and rejects committed files that carry an absolute home-directory path with a user name. Keeping demonstration or benchmark prompt literals out of production crates is a review rule; the machine-enforced part is that no repository test fixture may equal a registered evaluation task (`36/Q6`).
- **Panics** are bugs. Each agent, pane, connection and link runs in a task whose panic is caught, logged and turned into an event; the node keeps running.
- **Formatting** by `rustfmt`, checked in CI.
- **Every public protocol type** derives the schema and has a doc comment; the doc comment is the reference documentation.

## Tests

| Kind | Where | What |
|---|---|---|
| unit | beside the code | pure logic; the emulator, layouts, rules, the loop with a fake model |
| snapshot | `insta` | rendered screens of the terminal client, protocol messages, schema files |
| property | `proptest` | emulator invariants, layout arithmetic, protocol round trips, log replay |
| corpus | `tests/corpus` | recorded terminal traces (ported from tmux's `bench/`: neovim, vim, emacs, btop, fzf, less, top; plus our own of each vendor CLI) replayed through the emulator and compared with stored grids; recorded model streams replayed through the loop |
| differential | `tests/interop` | the same trace through tmux and through `seam-vt`, grids compared cell by cell |
| end to end | `tests/e2e` | a real node in a temp folder, driven over the protocol: attach, split, spawn, send, approve, restart in place |
| interop | `tests/interop` | our ssh against OpenSSH both ways; our MCP against real clients; each guest adapter against the real CLI (opt-in, needs logins); the artifact preview against Chromium, Firefox and WebKit (opt-in, needs the browsers and their WebDriver, [area 32](areas/32-artifacts.md)) |
| network | `tests/e2e/net` | several nodes in network namespaces with simulated NATs, loss and delay; relay fallback and upgrade to direct |
| fuzz | `fuzz/` | every decoder that reads bytes from outside: escape parser, protocol, ssh, net packets, config |
| performance | `benches/` | the budgets below, run in CI on one fixed machine and compared with the last release |

The fake model provider (pi's idea) is built in M0. No test in the default run needs a network, a login or a paid model.

Rules that keep tests honest (each rule names the package that enforces it or states that review checks it):

- **No orphaned test files or hidden suites (`02/B8`).** Every `.rs` source, test and benchmark file under `crates/`, `xtask/`, `tests/` and `benches/` belongs to a compiled workspace member in `Cargo.toml` (`tests/` and `benches/` are workspace member packages with `tests/Cargo.toml` and `benches/Cargo.toml` once created; fuzz targets live in `fuzz/Cargo.toml`). `cargo xtask check` (`02/B8`) compares discovered targets and cases against the registered inventory and fails on unowned `.rs` files, unregistered integration suites, empty required test runs, or any `#[ignore]` attribute that does not use the form `#[ignore = "issue #N: <reason>"]` (or `#[ignore = "ticket <id>: <reason>"]` after the M4 cutover under N15).
- **Pinned checks and explicit skips (`02/B10`, `36/Q1`).** Required check definitions and success conditions are pinned on the trusted base; an author cannot override or narrow `cargo xtask check` to a subset of crates, and a `Skipped` or zero-test required check never counts as `Pass`.
- **Observable assertions and real-node closure.** A public handler or command that changes state has a test that asserts the stored value it changed after a re-read or restart; a read-only handler, command or projection has a test that asserts its output against known stored state, and refusal paths assert that stored state stays unchanged. Automated negative controls enforce this for registered scenarios (`36/Q1`) and live command or method registrations (`02/B8`, `03/X2`); assertion strength on individual Rust tests is checked in review ([06](06-build-process.md)). The rule of the real node is for behaviour that a node serves: the closure test of a package that adds or changes a handler, a command that talks to the node, a projection or a client flow runs against a real `seam-node` and `seam-store` (on Linux in a temporary directory or over a local socket, and on Windows and Android over a real connection to a Linux node, faking only external models, GitHub and vendor CLIs, never a mock node server). It applies from `11/S1`, which creates the node. A package below the node (a library crate, `xtask`, the documentation tools, and the `seam` binary and the protocol packages that `11/S1` itself needs) closes on tests of its own public entry points, and the foundations are checked together on a real node by `36/Q2`. Unit and view-model tests inside a client crate may run pure or against the scripted fake node of `10/P7`, so client crates never depend on node crates ([01](01-architecture.md#the-crates)).
- **Real Git repositories (`02/B8`, `18/W1b`, `30/H11`).** Git and worktree tests run against real `git init` repositories verified with `git status`, `git rev-parse` and `git fsck`, never hand-crafted `.git/` fixtures. `cargo xtask check` (`02/B8`) rejects committed or test-constructed fake `.git/` fixtures; verifying real Git commands on worktree and checkpoint flows is built in `18/W1b` and `30/H11` and checked in review.
- **Real entry points in benchmarks (`36/Q3`, `36/Q25`, `36/Q28`).** Every target in `benches/` calls the real crate entry point on a non-empty fixture and asserts correctness outside the timed loop.

## Performance budgets

These are **targets to be measured, not facts**. Each is measured in the milestone named on a fixed host (this machine at 8 cores and 12 GB, and nightly on `rowan` and `cealex-may25` as separate per-host baselines, `36/Q25`, `36/Q28`), unloaded, with the workload stated; after that CI holds each host's measured figure (median and 99th percentile) and a change that breaks it needs a reason in the pull request. An incomparable machine establishes its own baseline rather than comparing across hardware. A target that turns out wrong is corrected in this table with the measurement beside it.

| What | Workload | Target | Measured in |
|---|---|---|---|
| node memory, idle | no panes, no agents, no links; resident and proportional set size | under 15 MB | M1 |
| one more idle agent | marginal heap for a thread with 200 items loaded; its child processes counted separately | under 1 MB | M2 |
| one terminal pane | 80 columns, 10 000 lines of ordinary shell output, old history lines compressed | under 3 MB (an uncompressed grid is about 5 bytes a cell, so 4 MB before overhead: compression is what makes this possible) | M1 |
| attach | `seam` to a running node on the same machine, warm file cache, one 200×50 pane: first full frame | under 30 ms median | M1 |
| cold start | start node, create session, first frame; warm file cache, empty state | under 150 ms median | M1 |
| key to echo | added by Seam between key press and the echoed cell, local, unloaded | under 2 ms median, under 10 ms at the 99th percentile | M1 |
| emulator throughput | the tmux bench traces, same sizes, grids compared for correctness first | at least tmux's | M1 |
| idle behaviour | node with no links and nothing due | no periodic polling: zero wakeups. With links up: only keep-alives, coalesced, counted per minute and reported | M1, M5 |
| turn end to lead's wake | one node; measured twice: with the journal sync on this machine's disk, and with the sync stubbed out | under 5 ms median for the part without the sync; the sync's own time is reported beside it and has no target (it belongs to the disk) | M3 |
| node binary | static, stripped, all version 1 features | under 25 MB (to be revisited when QUIC, TLS and ssh are in) | M5 |
| build | clean dev build of the workspace without the desktop app | under 4 minutes; rebuild after a one-crate change under 10 s | every milestone |

## Continuous integration

On every pull request: package tables and roadmap milestone lists ([plan format](README.md#package-tables-and-milestone-lists), `02/B9`), format, lints, `cargo-deny`, target/inventory and hollow-check rules (`02/B8`), pinned checks (`02/B10`), build for Linux glibc and musl (`02/B5`), build of the client crates for Windows, unit + snapshot + property + corpus + end-to-end tests, schema and generated docs are up to date (`xtask check-generated`, `03/X2`), docs build. Nightly (on `rowan` and `cealex-may25`, off the pull-request critical path): fuzzing for a fixed time, the browser matrix (`32/A3d`), the soak suite (`36/Q8`), interop tests on a machine with the programs and logins (`36/Q11`), the network suite, the fixed-machine performance run (`36/Q25`, `36/Q28`), Windows desktop build on the Windows machine. A red nightly stops the affected track until fixed ([06](06-build-process.md)).

Releases are built by `xtask dist` (`36/Q14`, `36/Q15a`, `36/Q15`, `36/Q26`): static musl node binary and Linux packages (`36/Q15a` builds the tarball, `.deb`, `.rpm` and SBOM; `36/Q15` independently rebuilds and verifies them), Windows desktop installer, Android package, signed manifest, checksums and changelog. Before the mesh exists or on a standalone Linux node, a verified signed artifact is installed locally by `seam self-update` (`36/Q27`); once the mesh exists, `seam node update` (`20/N15`) distributes the same signed artifact across nodes. An unsigned build copied by hand is a development path only.

## Branches and reviews

`main` is always green. Work happens on branches in worktrees, one per agent, one pull request per work package (except where the track's lead combines two or three adjacent rows of one crate totalling at most three days with each row's done test kept and named individually, [06](06-build-process.md)). The owner's rule (O15): a GLM model and a GPT model review every pull request, and Opus is the final reviewer before the merge unless the owner names Fable. Issues, labels, the steps from issue to merge and the machines are in [06](06-build-process.md). Merges are done away from the main checkout (see the existing lesson in tmux-controller: never merge in a checkout that running agents use).
