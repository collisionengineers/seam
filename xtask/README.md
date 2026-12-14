# xtask

What it is for: the developer tasks, `cargo xtask doctor | setup | check | docs | schema | fuzz` (`--help` lists them).
Make, `just` and shell scripts are not used in this repository.

`cargo xtask schema [--check]` writes the protocol's JSON Schemas and reference pages (`docs/src/reference/protocol/`) or, with `--check`, fails if they are stale; `cargo xtask check` runs the check. The comparison is also a test of `seam-proto` (`tests/generated.rs`), because the Windows and musl jobs do not run xtask.

`cargo xtask fuzz [--target NAME] [--seconds N] [--seed N]` runs each fuzz target for N seconds,
600 if not told, in a release build that keeps overflow checks and debug assertions. The targets
are `proto` (`crates/seam-proto/tests/fuzz.rs`) and `vt_parser`
(`crates/seam-vt/tests/fuzz.rs`). It
prints the seed it starts from, and a failing case prints `SEAM_FUZZ_CASE=<seed>`, which runs that
case alone. The targets are seeded, structure-aware random tests, not coverage-guided ones: those
need cargo-fuzz and a nightly toolchain, which `setup` does not install yet
([#45](https://github.com/collisionengineers/seam/issues/45)).

Must never depend on: any other crate of this workspace but `seam-proto`, which only `schema` uses and only behind the `book` feature that the bootstrap turns off, and, in what `doctor` needs, any crate with a
build script or a proc macro.

**Why:** `cargo bootstrap-doctor` has to run on a Linux machine that has nothing but rustup. It builds
`doctor` for musl and links it with the toolchain's `rust-lld`, but build scripts and proc macros are
always linked for the host, with the system's `cc`. A task that later needs such a crate makes it an
optional dependency behind a feature that the alias turns off. `tests/bare_machine.rs` fails if this
is broken.

Tests: beside the code in `src/`; `tests/bare_machine.rs` runs the bootstrap with no compiler on
`PATH`.

`cargo xtask check` scans first-party Rust for the [area 24 portability rules](../plans/areas/24-windows.md#what-version-1-must-do-so-this-stays-cheap),
including source behind platform `cfg`s. It follows modules from Cargo's build targets and skips
test-only items and test and benchmark targets. The scanner's parser dependencies are for tests;
`doctor` and `setup` still build without them.

Cargo workspace membership identifies the first-party crates. The scan checks direct dependencies
of portable crates against the approved list and follows imports across target-specific Cargo
dependencies and Rust modules. It reports constructs it cannot follow, including glob imports,
`extern crate`, out-of-package module paths and `include!`.

The check prints each entry in [the exception file](../.cargo/portability-exceptions.txt). Each
entry includes a date, issue and reason. An API exception identifies the exact API and file.
Use `@N` after the API to account for exactly N occurrences. The scanner checks workspace macro
definitions and calls across crates and checks paths and literals in attributes. Exceptions for
unknown dependency macros, including attribute macros and derives, name the macro and file.
An unscanned workspace member needs an entry naming the package and its manifest.
Build the book with `cargo xtask docs` after setup. Open `target/book/html/index.html`. The full
`cargo xtask check` builds it too.
The check enforces the portable dialect in [What the book may contain](../plans/03-documentation.md#what-the-book-may-contain), including its rules for files, includes, links and resources.
