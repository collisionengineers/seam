# Seam

One Rust system that is an agent harness, a terminal multiplexer, a private mesh network and ssh, with a terminal client, a Windows desktop app and an Android app.

Nothing is built yet. Milestone M0 (foundations) started on 2026-12-06.

- **The plans:** start at [plans/README.md](plans/README.md).
- **The book:** start at [docs/src/index.md](docs/src/index.md).
- **How the work is run** (issues, pull requests, who reviews): [plans/06-build-process.md](plans/06-build-process.md).
- **What is decided and what comes back to the owner:** [plans/05-decisions.md](plans/05-decisions.md).

## Building

```
cargo xtask doctor   # checks the machine
cargo xtask setup    # installs the pinned cargo tools
cargo xtask check    # what CI runs
cargo xtask docs     # builds the book in target/book/html
```

`cargo xtask` has to be linked, so it needs a C compiler (`build-essential`). On a Linux x86-64
machine that has nothing but rustup yet, run `cargo bootstrap-doctor` first.
