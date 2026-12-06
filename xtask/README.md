# xtask

What it is for: the developer tasks, `cargo xtask doctor | setup | check` (`--help` lists them). Make,
`just` and shell scripts are not used in this repository.

Must never depend on: any other crate of this workspace, and, in what `doctor` needs, any crate with a
build script or a proc macro.

**Why:** `cargo bootstrap-doctor` has to run on a Linux machine that has nothing but rustup. It builds
`doctor` for musl and links it with the toolchain's `rust-lld`, but build scripts and proc macros are
always linked for the host, with the system's `cc`. A task that later needs such a crate makes it an
optional dependency behind a feature that the alias turns off. `tests/bare_machine.rs` fails if this
is broken.

Tests: beside the code in `src/`; `tests/bare_machine.rs` runs the bootstrap with no compiler on
`PATH`.
