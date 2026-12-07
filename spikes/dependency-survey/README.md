# The dependency survey (O3, issue #34)

The code that produced every number in [`docs/decisions/0001-dependency-survey.md`](../../docs/decisions/0001-dependency-survey.md): what is not Rust inside each candidate dependency of the plan ([02, "Dependencies"](../../plans/02-repo-and-toolchain.md#dependencies)), why it is there, and what avoiding it costs. It feeds the owner's decision O3 ([05](../../plans/05-decisions.md#o3-what-the-survey-has-to-show)).

Its own cargo workspace, not a member of the main one.

| Path | What |
|---|---|
| `o3survey/` | one binary: `scan`, `build`, `bench`, `machine`, `all` |
| `families/<name>/` | one tiny program per line of the candidate table, each using its library in the simplest real way |
| `crypto-bench/` | TLS 1.3, resumption and QUIC with one rustls provider per feature (`ring`, `aws-lc-rs`, `rustcrypto`, `rustcrypto-tls-only`) |
| `prims-bench/` | the primitives behind them through `ring`, `aws-lc-rs` and the RustCrypto crates |
| `ssh-bench/` | russh client and server in one process (its own workspace: russh 0.66 pins `ssh-key` to a release candidate) |
| `lib-bench/` | compression and syntax highlighting on the corpora |
| `results/<hostname>/` | what a run produced on that machine: `machine.md`, `scan.md`, `scan.json`, `build.md`, `build.json`, `bench.md`, `raw/*.txt` |

## Reproduce

```
cd spikes/dependency-survey
cargo run --release -p o3survey -- all      # machine, scan, build, bench → results/<hostname>/
```

Prerequisites: `rustup` with a stable toolchain and the `x86_64-unknown-linux-musl` target, `gcc`, `perl`, `musl-tools`, `/usr/bin/time`, `openssl` (for the throwaway test certificate). `cmake` is present on `rowan`; whether `aws-lc-rs` needs it is one of the things the build step records. The GUI families need the development headers of `xkbcommon`, `wayland-client`, `x11`, `xcb`, `fontconfig`, `egl`; a missing one shows as a failed build. `all` takes about an hour on an 8-thread machine; `scan` alone takes under a minute. `O3_CPU=n` picks the core the benches pin to (default 2); `O3_ONLY=a,b` restricts `scan` and `build` to some families.

## How it measures

- **Scan.** For each family the dependency tree is resolved with `cargo tree -p … -e normal,build` (so the family's own features apply; `cargo metadata` would unify the features of the whole workspace), and every crate's sources are read: C, C++ and assembly files and lines, build scripts and the tools they call, `#[link]` names, `extern "C"` blocks, `asm!`, `core::arch` intrinsics. A crate is *compiled C/C++/asm* when it ships such sources and has a build script; *system library bindings* when it links a library of the platform other than libc; *libc declarations* when it declares the platform's C functions; *inline asm*; *pure* (optionally *with SIMD intrinsics*). Proc-macro crates run at build time only and are listed separately. Counts are over all sources, including code for other platforms that is compiled out on Linux; the classes are what matters.
- **Build.** Each family is built alone into an empty target directory after `cargo fetch`, with `-j 4`, one cargo command at a time: wall time (with the 1-minute load average beside it) and the size of the stripped binary of the family's small program, which is a floor for what the library adds to a real program. The musl build is the static node-binary case; it is linked with rustc's own `rust-lld`, and for the TLS backends it is repeated with `CC` pointed at a file that does not exist, to see whether a C compiler is needed.
- **Bench.** Every binary pins itself to one core. In the TLS, QUIC and ssh rows client and server share that core, so one handshake includes both sides and one MB/s includes encrypting and decrypting. Plain timing loops (`std::time::Instant`) over a fixed count, three rounds; medians are reported, the best in brackets. The `pipe-exchange` row is the same exchange with no TLS at all: the floor to subtract. `uptime` is recorded before and after each run in `raw/`.
- **Corpora.** 32 MiB of Rust standard-library sources (the code a terminal shows) and 32 MiB of synthetic scrollback made with a fixed seed, so two machines measure the same bytes; the toolchain version is recorded.
