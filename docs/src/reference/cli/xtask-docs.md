# Build the documentation

Run `cargo xtask setup` in a fresh worktree to install the pinned mdBook tool. From the workspace run
`cargo xtask docs`, then open `target/book/html/index.html`.

Add every chapter to `docs/src/SUMMARY.md`. The build checks that the table of contents includes every
page and that internal links reach their targets.
The book uses the portable dialect in [What the book may contain](https://github.com/collisionengineers/seam/blob/main/plans/03-documentation.md#what-the-book-may-contain). The check enforces its rules for files, includes, links and resources.

## Command reference

```text
cargo xtask <task>
{{#include ../../../../xtask/src/docs-help.txt}}
```
