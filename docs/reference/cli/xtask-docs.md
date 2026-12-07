# Build the documentation

Run `cargo xtask setup` in a fresh worktree to install the pinned mdBook tool. From the workspace run
`cargo xtask docs`, then open `target/book/html/index.html`.

Add every chapter to `docs/SUMMARY.md`. The build checks that the table of contents includes every
page and that internal links reach their targets.

## Command reference

```text
cargo xtask <task>
{{#include ../../../xtask/src/docs-help.txt}}
```
