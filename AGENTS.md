# Working in this repository

Seam is one Rust system: an agent harness, a terminal multiplexer, a private mesh network and ssh,
with a terminal client, a Windows desktop app and an Android app.
The plans are in [plans/](plans/README.md); [06 · How the build is run](plans/06-build-process.md) is binding.

## The unit of work

One work package is one issue and one pull request. The track's lead may put two or three adjacent
rows of one crate into one pull request when together they are at most three days; each row's done
test is kept and named individually.

1. Your track's lead assigns the issue. Do not start it while an issue it needs is open, unless the
   plan says it builds against an interface. A package bigger than three days of work is split first.
2. Work in your own worktree on a branch `area/package-short-name` (`11/s2-committer`).
3. Open a **draft** pull request early, with "Closes #n", what was built, how it was tested and what
   is knowingly left out.
4. The checks are green, locally and on GitHub, before any review is asked for. Nobody narrows
   `cargo xtask check` to a subset of crates. A red nightly stops its track until fixed.
5. Two reviews in parallel, one by a GLM model and one by a GPT model. Neither sees the other first.
   Each gets the diff, the issue, the plan section and the record of the checks, and no summary or
   suggested verdict from anyone. A track holds at most two green heads waiting for review. Each
   runs the tests in its own checkout of the same head and writes its findings on the pull request
   as review comments.
6. The author fixes or answers each finding.
7. Final review by Opus (Fable only if the owner names it), of one pull request at a time: the diff
   as it now stands, both reviews, how each finding was closed, and the package's own "done" test.
   It approves or sends it back. The branch contains the current `main` (by a rebase or by merging
   `main`) and is checked again before this review, never after approval: the first-round reviews
   keep the head they read, and a head that changes after the final approval voids it.
8. Only after that approval the track's lead squash-merges. Never the author, and never in a
   checkout that running agents use. Work that the lead itself wrote is merged by the lead after a GPT
   Astra or a Gemini Neon reviewer has read the exact head and approved it; that read is added to
   the reviews above and replaces none of them.

The state of review is a label: `review:glm`, `review:gpt`, `review:final`.

Rules that keep it honest:

- The author's model family is never one of its own first-round reviewers: a third family stands in,
  which the lead names (a Gemini model first, as for a blocked slot) when the author's family is one
  of the two named reviewer families. The final reviewer is never the model that wrote the work
  (Opus does not write what it finally reviews, nor Fable what it finally reviews).
- A blocked reviewer is replaced by a Gemini model. A GLM or GPT reviewer is blocked when its slot
  was started on the pull request twice and both attempts failed for a reason on the provider's
  side: a refusal by its safety filter, an outage or a usage limit. A slot that was never started,
  or is only unavailable, is not blocked. The stand-in fills that one slot, takes that slot's label
  (`review:glm` or `review:gpt`), and its review's first line says that it stands in, and for which
  reviewer. The pull request records the slot, the provider's message from each attempt, and the
  stand-in's model. The two reviews are of two different families, neither the author's: a Gemini
  model never stands in on a pull request, or a part of one, that a Gemini model wrote, and never
  fills both slots. When no such pair can be formed (a Gemini author with a blocked reviewer, or both
  reviewers blocked), the pull request waits and the owner is told.
- A pull request with authors of several families is reviewed part by part, and its description
  names the parts, who wrote each and who reviews each. Each part gets two reviews by two different
  families other than its author's. A Gemini model may fill one of those slots when it did not write
  that part, never both. When no such pair exists for a part, the pull request waits and the owner
  is told. The final review reads the whole.
- A reviewer reports and does not fix. A finding names a file and line and, if it claims a bug, the
  input that shows it. Reviewers check that a state-changing test would fail on a canned success and
  that a read-only test asserts output against stored state. They reject assertion-weak tests
  (`is_ok()`, `!is_empty()`, mock-only node servers used to close a package) and check that a
  runtime feature is driven through its public entry point.
- A finding is closed by a change, by a test that shows it does not apply, or by the lead's ruling
  with the reason written down. "Won't fix" without a reason is not an answer.
- At most two rounds between author and reviewer, then the lead rules. A ruling that changes a plan
  is written into the plan in the same pull request.
- A pull request that closes a gate is reviewed adversarially by both reviewers, and the owner is told.
- Something found while building becomes a new issue, not a silent fix in an unrelated pull request.
- A required check that was skipped, or ran no test, has not passed. Nobody waives a stub or an unmet "done"
  test as scaffolding: narrowing a package is the lead's ruling, written into the plan in the same
  pull request. Protected workflow gates expose no caller-supplied input or flag that bypasses a
  required check receipt or review step.
- A pull request that fixes a bug or a failed gate adds a test that fails before the fix and passes
  on it: `cargo xtask check` runs it on the present head, the author shows it failing on the prior
  head in the pull request, and the final reviewer runs that proof again.
- A pull request that adds a command, a setting or a protocol method without its page and its
  generated reference does not pass the checks.

## Commands

| Command | What it does |
|---|---|
| `cargo xtask doctor` | checks the machine and names the command that fixes each missing thing |
| `cargo xtask setup` | installs the pinned cargo tools and turns on mold; never uses sudo |
| `cargo xtask check` | what CI runs; `--fast` skips the documentation build and cargo-deny |
| `cargo xtask fuzz` | runs each fuzz target for 600 s (`--seconds`, `--seed`, `--target`) |
| `cargo xtask capacity` | measures concurrent workspace builds on an idle machine. `--smoke` uses stand-ins |
| `cargo bootstrap-doctor` | `doctor` on a Linux x86-64 machine that has no C compiler yet |

In a fresh worktree, run `cargo xtask setup` first. Every `cargo xtask` run is `--locked`: after
changing dependencies, update `Cargo.lock` (`cargo check`) and commit it.

## The machine is shared
**Awaiting #35 measurements on both machines.**

While the [#35](https://github.com/collisionengineers/seam/issues/35) measurements are pending,
run every Cargo command as `flock /tmp/seam-cargo.lock env CARGO_BUILD_JOBS=4 cargo ...`.
A bare Cargo command bypasses xtask build admission.

## Rules for code

From [02](plans/02-repo-and-toolchain.md#rules-for-code), which also says how to test.

- **All Rust.** No shell scripts, make, Python or JavaScript. Developer tasks are `cargo xtask …`.
- Lints are set once, in the workspace `Cargo.toml`. `unsafe_code` is denied everywhere except
  `seam-sys`, where each `unsafe` block has a `// SAFETY:` comment.
- No `unwrap` or `expect` outside tests and `xtask`. No lock held across an `await`.
- Public items of library crates are documented. Public protocol types derive the schema, and their
  doc comment is the reference documentation.
- One error type per crate, `thiserror` style; protocol errors have stable codes. `anyhow`-style
  catch-alls only in the binary and `xtask`.
- No blocking in async code; file and process work goes through `seam-sys`.
- A panic is a bug. `clippy::todo` and `clippy::unimplemented` are workspace lints, and unexplained
  crate-wide `#![allow(dead_code)]`, `#![allow(unused_*)]` or `#![allow(missing_docs)]` in non-test
  crates fail `cargo xtask check`.
- No caller-supplied caller-identity or self-approval field in a protocol or MCP input schema. No
  committed file carries an absolute home-directory path with a user name. Only `seam-store` writes
  the journal and store files, and production crates never substitute an in-memory audit store for
  the durable audit.
- Every `.rs` file belongs to a compiled workspace member, and an `#[ignore]` names its issue
  (`#[ignore = "issue #N: <reason>"]`). No hand-crafted `.git/` fixtures in tests.
- `rustfmt` decides formatting.
- A crate is created when its track starts. Each has a `README.md`: what it is for, what it must
  never depend on, where its tests are.
- No test in the default run needs a network, a login or a paid model.

## Dependencies

[Policy](plans/02-repo-and-toolchain.md#dependencies):

- Pure Rust first. A crate with C or C++ inside needs a line in `deny.toml` and a reason in
  [05](plans/05-decisions.md). The node binary must build for musl as one static file.
- Few and well kept. Name each new one in the pull request: what it is for or replaces, and what it
  costs in build time and size.
- Pin versions in the workspace `Cargo.toml`; check the current one on crates.io. Commit `Cargo.lock`.
- We write the parts that are the product, but no cryptographic primitives, QUIC stack, TLS, async
  runtime or GPU text renderer.
- `references/` (not in git) is study material: never copy code from it, build it or run it. Where an
  algorithm or table is ported closely, the file says so and `NOTICE` carries the licence.

## Outward actions

You may push your branch and open pull requests in this repository. You may not merge your own work
(the lead's own work is the one exception, as step 8 of the unit of work says),
publish releases, change repository settings, add secrets or collaborators, or touch other
repositories: those are the owner's.
