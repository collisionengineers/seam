# 07 · Completion: every package, in order

**What this is.** The owner asked for the tasks "until full completion of the seam project", with what is done marked ([BRIEF](BRIEF.md) 38). This file is that list: every work package of every area, grouped by milestone and ordered by what it needs, with its state on GitHub. It is made from the package tables in [areas/](areas/) and the package index in [04](04-roadmap.md#package-index), which stay the source: a package is changed there, and this file is made again. The state column is from GitHub on 2026-12-14.

**How it was made.** Three planners (`astra`, `carbon`, `glm`) examined mcode and Scafforge, each proposed a completion plan, and they argued two rounds. The lead ruled on what stayed open ([tasks/completion-4.md](tasks/completion-4.md), decisions 42 to 59 in [05](05-decisions.md#decided-in-this-plan)). The result adds five areas ([33](areas/33-missions-and-evidence.md) missions and evidence, [34](areas/34-context-and-memory.md) context and memory, [35](areas/35-project-secrets.md) project secrets, [36](areas/36-qualification-release-support.md) qualification, release and support, [37](areas/37-editor-bridge.md) the editor bridge) and 176 packages (173 in the planners' final list and three added in review: `11/S2e`, `32/A1c`, `36/Q15a`), and changes 171 of the 477 that were there at the head of [#71](https://github.com/collisionengineers/seam/pull/71) (a row counts when any cell of the same ID differs). The rows are in [research/completion-final-list.md](research/completion-final-list.md); the check of the 78 rows that the final list replaced, against the rows they replaced, is in [reviews/completion-row-check.md](reviews/completion-row-check.md).

## What complete means

**Version 1 is complete at the end of M7**, by one decision: `36/Q20`. A person on clean machines installs Seam and does the journeys of every milestone, and the release is what the plans say it is. That is 616 packages. **M8 is depth after version 1** (37 packages, the full node on Windows among them), and `36/Q22` qualifies what M8 turns on. Publishing is the owner's.

A milestone is finished by its exit check in [04](04-roadmap.md#milestones), not by its last package: each has one exit decision, and a week of real use where the roadmap asks for one. The three gates stay where they were: G1 (commit) in M0, G2 (link) in M0 to M1, G3 (confinement) in M2 before the first real tool. None has passed.

## Where the build stands

| Milestone | Packages | Merged | In review | Issue open | Not started |
|---|---|---|---|---|---|
| M0 | 60 | 12 | 3 | 35 | 10 |
| M1 | 46 | 0 | 0 | 2 | 44 |
| M2 | 98 | 0 | 0 | 1 | 97 |
| M3a | 93 | 0 | 0 | 0 | 93 |
| M3b | 51 | 0 | 0 | 0 | 51 |
| M4 | 119 | 0 | 0 | 0 | 119 |
| M5a | 11 | 0 | 0 | 0 | 11 |
| M5b | 20 | 0 | 0 | 0 | 20 |
| M5c | 2 | 0 | 0 | 0 | 2 |
| M5 | 39 | 0 | 0 | 0 | 39 |
| M6 | 47 | 0 | 0 | 0 | 47 |
| M7 | 30 | 0 | 0 | 0 | 30 |
| M8 | 37 | 0 | 0 | 0 | 37 |
| **All** | **653** | **12** | **3** | **38** | **600** |

- **Merged:** `03/X1`, `10/P1`, `10/P2`, `11/S2`, `11/S2a`, `11/S2b`, `12/M1`, `12/M2`, `14/A1`, `15/L1`, `17/F1`, `24/W0`, the workspace skeleton (#40), the plan checker (#71) and the `serde_json` bump (#87), which are no package rows.
- **In review:** pull requests #70, #103, #104. They are taken up first when the build goes on ([05](05-decisions.md#answered-on-2026-12-14) N43).
- **Not yet opened:** everything else. A package this plan adds or changes gets its issue after this plan's pull request is merged; the issues that exist already keep their numbers, and the final list says which package each belongs to.
- **Not counted here:** `32/A6` is unscheduled until the owner decides N29, and has no row.
- **Notes:** an issue shown as `(notes #n)` holds a reviewer's notes for that package. It is not the package's own issue and does not count as one.

## How long

The owner's word is that the calendar cuts nothing: "years is fine" (N42). These are scenarios, not promises, and they are estimated again after ten more merges.

| Pace | Through M7 (604 packages left) | Through M8 (641 left) |
|---|---|---|
| Six authors at once and three reviewed merges a day, every day (`astra`'s floor per milestone: the longest chain, the author-days and the merges, plus a fifth for overhead and the weeks of use) | about a year | a month more |
| The same at five days a week | about 16 months | about 17 months |
| The pace so far: 12 merged packages in the 9 days since 2026-12-05 | about 1.2 years | about 1.3 years |

What holds the pace down is known: one cargo command at a time on each of two machines until #35 measures more (`02/B1`), one final reviewer (N45), and pull requests that wait. [06](06-build-process.md) now sends reviews out as soon as checks are green and keeps at most two green heads waiting per track; N45 and N46 ask the owner for a second final reviewer and a third machine.

## The order

Inside a milestone, **Step** is the earliest point at which a package can start: step 1 needs nothing from its own milestone, and a package is one step after the latest thing it needs there. Packages on the same step can be built side by side. It is an order of dependence, not a schedule: [06](06-build-process.md) and the track leads decide who builds what and when, and M2 runs beside M1 as [04](04-roadmap.md#tracks) shows. `M5` holds the mesh work that is due by the end of M5 and tied to none of its three parts. "(interface)" marks a need for another package's interface only.

### M0 · Foundations · 60 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `02/B1` | Issue #35, defined in 02: the `xtask` wrapper lock, cache setup and the jobs cap, and the written statement that direct Cargo is not admitted. | — | in review #70 |
| 1 | `02/B2` | Survey native dependencies and cost across all candidate stacks for O3 (#34) | — | issue #34 |
| 1 | `02/B3` | Fetch pinned sources and verify revisions with `cargo xtask refs` (#36) | — | issue #36 |
| 1 | `02/B6` | Assign every pinned cargo tool in 02 its owner issue and installation check (#45) | — | issue #45 |
| 1 | `03/X1` | Build the book skeleton, `cargo xtask docs` and CI as specified in 03 | — | **merged** #76 |
| 1 | `03/X3` | Run documentation examples in an isolated temporary home and parse illustration blocks | — | issue #4 |
| 1 | `03/X5` | Create the decision record template under `docs/src/decisions/` and record settled choices from 05 | — | issue #6 |
| 1 | `03/X6` | Provide repository instructions in `AGENTS.md` and the crate README template | — | issue #7 |
| 1 | `03/X7` | Seed `docs/parity.md` from section 3 of the tmc study with owner area, milestone and deterministic test per row | — | issue #8 |
| 1 | `10/P1` | Base types: IDs, addresses, cursors, error enum, `hello` | — | **merged** #46 |
| 1 | `11/S2` | Journal format and the committer: checksummed records, segments, proposals with expected revisions checked against staged state, sequence numbers… | — | **merged** #47 |
| 1 | `19/G20` | Create `seam-guest` and its README for the shared manifest types… | — |  |
| 1 | `24/W0` | Portability rules enforced: a lint that our crates above `seam-sys` use no OS API (with a listed exception file), and Windows CI for each portable… | — | **merged** #75 |
| 2 | `02/B7` | Match 02’s setup and repair guide to the actual pinned tools (#44) | `02/B6` | issue #44 |
| 2 | `02/B8` | Verify test target discovery and reject orphan sources, hidden suites and stub handlers in CI | `02/B6` |  |
| 2 | `02/B9` | Extend the merged package checker with an independent inventory of areas, build and documentation IDs, table coverage and mirror checks | `03/X1` |  |
| 2 | `03/X8` | Publish the measured build capacity, command limits and troubleshooting guide (#80) | `02/B1`, `03/X1` | issue #80 |
| 2 | `03/X9` | Pin mdBook for clean local and CI documentation builds (#81) | `03/X1` | issue #81 |
| 2 | `10/P2` | Framing on a byte stream with stream multiplexing and credit flow control | `10/P1` | **merged** #58 |
| 2 | `10/P6` | Schema and reference generation, `xtask schema`, stale check | `10/P1` | issue #14 |
| 2 | `11/S2a` | Durability: group commit, sync before answer, torn-tail cut, the `store_fault` stop on a failed write or sync, blob write order, read-only start on… | `11/S2` | **merged** #96, #59 |
| 2 | `11/S2b` | Idempotency keys: scope, fingerprint, stored result, retention, rebuilt before the first write is accepted… | `11/S2` | **merged** #57 |
| 2 | `11/S16` | Bound committer admission by queued bytes and count (#55) | `11/S2` | issue #55 |
| 2 | `12/M1` | `seam-vt::grid`: `CellEntry`, `ExtCell`, `Line`, `Grid` with put, scroll, trim, text extraction, absolute line numbers, `frame` | `10/P1` | **merged** #94, #56 |
| 2 | `14/A1` | Item and thread types, tree operations (append, branch, fork by reference, active branch), journal trait | `10/P1` | **merged** #60 |
| 2 | `15/L1` | Types: `Request`, `Message`, `Block`, `StreamEvent`, `Usage`, `StopReason`, `ApiError`, `ModelRef`; serde and schema derives | `10/P1` | **merged** #73 |
| 2 | `17/F1` | Create `seam-safety` and its README… | `10/P1` | **merged** #51 |
| 2 | `24/W11` | Use portable path types at the journal boundary (#77) | `24/W0`, `11/S2`, `10/P1` | issue #77 |
| 2 | `24/W12` | Confine the host-tool build exception to its declared targets (#78) | `24/W0` | issue #78 |
| 3 | `02/B4` | Generate the plan overview with `cargo xtask overview` from the package checker’s graph (#38) | `02/B9` | issue #38 |
| 3 | `02/B10` | Pin task, executable, argv, fixtures and observable outcome outside the candidate | `02/B8`, `02/B9` |  |
| 3 | `03/X2` | Generate CLI, protocol, config, tool, action and command references… | `10/P6`, `03/X1` | issue #3 |
| 3 | `10/P3` | Request/response/notification dispatch, both directions, ordering rule 4, `requires`, limits, the per-connection write scheduler; the idempotency and… | `10/P2` | in review #103 |
| 3 | `10/P5` | Create `seam-sys` and its README… | `10/P2` | issue #13 |
| 3 | `11/S5` | Projections (`redb`) and snapshots anchored to a journal sequence… | `11/S2b` | issue #24 |
| 3 | `11/S17` | Use a typed CommitResult at the durable commit boundary (#83) | `11/S2b` | issue #83 |
| 3 | `12/M2` | `seam-vt::parser`: `Action` enum, state machine (vte or own), UTF-8 with wide and combining, param list of 24, OSC/DCS/APC string collection… | `12/M1` | **merged** #82 |
| 3 | `15/L2` | The fake provider: scripts, timing, errors, usage; fixtures for areas 14, 17, 18 and the clients | `15/L1` | in review #104 |
| 3 | `17/F13` | Resolve the conflicting safety rules in the plan (#74) | `17/F1` | issue #74 |
| 3 | `20/N0` | Create `seam-net` and its README… | `10/P2` | issue #37 |
| 3 | `36/Q1` | Register runnable scenarios with independent observers and automate negative controls for skips and false success | `02/B8`, `03/X7` |  |
| 4 | `02/B11` | Generate neutral review briefs and a queue of eligible current heads as soon as local and hosted checks pass | `02/B10` |  |
| 4 | `03/X4` | Create the `seam` binary crate and its README… | `03/X1`, `03/X2` | issue #5 |
| 4 | `10/P3a` | Idempotency and `expect` wired to the journal | `10/P3`, `11/S2b`, `11/S5` |  |
| 4 | `10/P4` | Attach machinery: barrier snapshot, per-subscription bounded queue, cursor with incarnation, filters, paged snapshots, reserved control room, `resync` | `10/P3`, `11/S2` | issue #12 |
| 4 | `10/P7` | Test client, scripted fake node and independently replayable transcript for first TUI and extension tests | `10/P3` | issue #15 |
| 4 | `11/S2c` | Incarnation and attempts: `state/incarnation`, attempt ids in `started` records and in the child's environment, the library operation for restoring a… | `11/S2`, `10/P5` | issue #20 |
| 4 | `11/S18` | Validate raw payloads before recording or projecting them (#84) | `11/S17` | issue #84 |
| 4 | `14/A2` | The loop against the fake provider, streaming, tool batches, both queues, interrupt, dispositions | `14/A1`, `15/L2` | issue #28 |
| 5 | `11/S1` | Create `seam-node` and its README… | `10/P5`, `03/X4` | issue #16 |
| 5 | `14/A4` | Versioned tool and broker interfaces in seam-agent with typed outputs, exposure and effect classes… | `14/A2` | issue #29 |
| 5 | `36/Q3` | Measure occupied minutes by host, test and review stage per accepted head | `02/B1`, `02/B11` |  |
| 6 | `02/B5` | Build the Linux musl node on each pull request and check static linkage and startup (#42) | `11/S1` | issue #42 |
| 6 | `11/S2e` | Wire `seam store repair` and `seam store restore` to the store libraries under the exclusive home lock | `03/X4`, `03/X2`, `11/S1`, `11/S2a`, `11/S2c` |  |
| 6 | `11/S3` | Bus and supervisor: seq, bounded subscribers, panic capture, named tasks | `11/S2`, `11/S1` | issue #22 |
| 6 | `11/S14` | Move the store’s filesystem operations into seam-sys (#52) | `11/S2a`, `10/P5`, `11/S1` | issue #52 |
| 6 | `11/S15` | Separate the configured node display name from stable identity (#54) | `11/S1` | issue #54 |
| 7 | `11/S2d` | At G1 test input acceptance, turn end with mail and wake, task claim and approval answer across S2 through S2c… | `11/S2a`, `11/S2b`, `11/S2c`, `11/S14`, `11/S15`, `11/S16`, `11/S17`, `11/S18` | issue #21 (notes #100) |
| 7 | `11/S4` | The front: connections, identity from socket peer, permissions, attach plumbing from `10/P4` | `11/S3`, `10/P4` | issue #23 |
| 8 | `36/Q2` | Drive seeded protocol, crash and reconnect faults and minimize reproducible failures | `10/P7`, `10/P3a`, `11/S5`, `11/S2d`, `11/S14`, `11/S15`, `11/S16`, `11/S17`, `11/S18`, `11/S4` |  |

### M1 · Multiplexer and terminal client · 46 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `11/S7` | Store typed node keys and credential handles behind a protected backend with disjoint namespaces | `11/S1`, `11/S2a` |  |
| 1 | `11/S8` | Node log, metrics and offline `seam doctor` with the machine checks from 02 and store checks | `11/S3` |  |
| 1 | `11/S9` | systemd user service: `seam node install` | `11/S1` |  |
| 1 | `11/S10` | Snapshot traits and the CI registration check… | `11/S2` |  |
| 1 | `12/M3` | `seam-vt::screen` part 1: cursor, SGR full, EL/ED/ICH/DCH/IL/DL/ECH/SU/SD, DECSTBM, origin, autowrap, reverse index, tabs, charset graphics | `12/M2` | (notes #92) |
| 1 | `12/M5` | `seam-vt::keys`: `Encoder` (all tables, application modes, bracketed paste, focus, three mouse encodings) and `Decoder`… | `12/M2` |  |
| 1 | `13/T1` | Create `seam-client` and its README… | `10/P3`, `10/P4`, `10/P5` |  |
| 1 | `19/G1` | Implement pure plan/effect types, LF-framed fake structured driver, fake terminal transcript and capability manifest. | `10/P1`, `12/M1`, `19/G20` |  |
| 1 | `22/D0` | Toolkit spike (starts in M1), one small app per candidate, each its own package of one to three days: D0a `gpui`, D0b `iced`, D0c `egui`… | `10/P7` |  |
| 2 | `12/M4` | `seam-vt::screen` part 2: alternate screen 47/1047/1049 and 1048, save/restore, title and icon, OSC 8 links, OSC 7 cwd, private modes… | `12/M3`, `11/S10` |  |
| 2 | `12/M7` | Create `seam-mux` and its README… | `12/M3`, `11/S2`, `10/P5` |  |
| 2 | `13/T3` | Create `seam-tui` and its README… | `12/M5`, `11/S1` |  |
| 2 | `23/V1` | View-model framework in `seam-client`: subscription → model → change set; snapshot tests | `10/P4`, `13/T1` |  |
| 2 | `26/U1` | The action registry: compiled-in defaults, shared names, typed arguments, scopes and node dispatch eligibility; bindings resolve to actions… | `13/T1`, `03/X2`, `10/P6` |  |
| 3 | `11/S11` | Holder spike (M1): `seam hold` as sole PTY reader, offsets, ring, input and resize path, exits; measure the cost per byte against the direct path | `12/M7`, `03/X4` |  |
| 3 | `12/M6` | `seam-vt::diff` and `reflow`: `GridOp` coding, grid-to-grid diff, rewrap on resize; the wire-form measurement | `12/M4` |  |
| 3 | `12/M8` | sessions, windows, `LayoutTree`, floating panes, z-order, modal, zoom, presets, `arrange` with chrome as a pure function in `seam-base`, JSON save… | `12/M7`, `10/P3` |  |
| 3 | `12/M11` | Capture command panes, `pane/open { kind: Command }`, offsets, status, stable block ID, authenticated launch and input provenance, proof class and… | `12/M7` |  |
| 3 | `12/M14` | Create the `tests` workspace member (`tests/Cargo.toml`) and its README… | `12/M4`, `12/M7` | (notes #92) |
| 3 | `12/M16` | Limit terminal history bytes independently of line count (#72) | `12/M4` | issue #72 |
| 3 | `12/M17` | Carry portable working directories through pane creation (#79) | `12/M7`, `24/W11` | issue #79 |
| 3 | `26/U5` | Key presets `simple` and `tmux`; first-run choice; pass-through; all direct keys optional | `26/U1`, `13/T3` |  |
| 4 | `12/M7a` | Holder implementation of the same `PtySource` after the holder spike | `12/M7`, `11/S11` |  |
| 4 | `12/M10` | Display: `grid/open { rate, detail }`, `snapshot`, `frame`, `ack`, `behind`, snapshot threshold, `grid/history`, `grid/raw`, `grid/set-rate`; Side… | `12/M6`, `10/P4`, `17/F1`, `12/M7` |  |
| 4 | `23/V2` | Status line and border models; presence in the node (who is attached, focused object) | `23/V1`, `12/M8`, `11/S1` |  |
| 5 | `11/S12a` | Planned holder hand-back: save screen state at the quiesced offset, replay the holder ring after attach, mark gaps and request repaint | `11/S10`, `12/M7a`, `12/M4`, `11/S1` |  |
| 5 | `12/M13` | the record and state at an offset: `RecEvent` stream into `seam-store` blocks, `Gap`, `recording: off`, size limit, asciinema export, saved state… | `12/M7`, `12/M7a`, `11/S2`, `11/S10` |  |
| 5 | `12/M15` | Create the `benches` workspace member (`benches/Cargo.toml`) and its README… | `12/M7`, `12/M7a`, `12/M10`, `12/M14` |  |
| 5 | `13/T2` | `PaneGrid`: apply `grid/snapshot` and `grid/frame` by the epoch and base-frame rule, viewport, paged history cache, clip and letterbox views, the… | `13/T1`, `12/M10` |  |
| 5 | `19/G2` | Add revision-guarded input and evidence recognizers. | `19/G1`, `12/M5`, `12/M10` |  |
| 6 | `12/M12` | `pane/read` (grid and recording, by lines or bytes, `complete: false`, gaps), `pane/search`, `pane/wait` (all conditions) | `12/M10`, `12/M11`, `12/M13` |  |
| 6 | `13/T4` | `Compositor` core and chrome: placements from `seam_base::arrange`, rows and hit rectangles reserved for the tab bar and the hints line… | `13/T2`, `13/T3`, `12/M8`, `23/V2` |  |
| 7 | `12/M9` | size lease and resizer: `client/resize`, `window/lease`, `window/resize`, default holder, coalesced PTY resizes, reflow before resize; the shared… | `12/M6`, `12/M8`, `10/P4`, `13/T4` |  |
| 7 | `13/T13a` | Headless mode: the compositor and `CellWriter` over an in-memory connection and a virtual terminal; key and mouse sequences in, frames and hit… | `13/T4` |  |
| 8 | `13/T5` | Keys and mouse: the registry's bindings with the two default presets compiled in, `InputRouter`, prefix handling and pass-through, optional direct… | `13/T4`, `26/U1`, `26/U5`, `12/M9` |  |
| 8 | `26/U3` | Tab bar, title buttons, hints line and local session overview on the terminal client’s compositor | `13/T4`, `23/V2`, `13/T13a` |  |
| 9 | `13/T6` | Terminal pane input path: `pane/input`, `client/resize`, `window/lease` and `window/resize` as holder, per-client zoom, `pane/input-lease`… | `13/T5`, `12/M9`, `12/M10`, `12/M11`, `23/V2` |  |
| 9 | `13/T8` | Build menus and a live-preview picker from the list panel… | `13/T5`, `26/U1`, `13/T13a`, `03/X4` |  |
| 9 | `26/U4` | Mouse input in the terminal client, including focus, border drag, wheel history, selection, menus and the fallback for terminals that keep the right… | `13/T5`, `12/M8`, `13/T13a` |  |
| 10 | `11/S13` | Planned upgrade through the holder with `seam node restart` | `11/S12a`, `13/T1`, `13/T6`, `11/S4` |  |
| 10 | `13/T7` | Copy mode and search: paging, cursor, selection by char, word and line, search through `pane/search`, copy on release, yank with OSC 52, follow | `13/T6`, `12/M12` |  |
| 10 | `26/U2` | Build the menu panel with groups, keys, search and mouse support… | `26/U1`, `13/T8`, `13/T13a` |  |
| 11 | `13/T16` | Discover or start one node, attach two terminals, detach and resume after restart | `13/T7`, `13/T8`, `26/U2`, `26/U3`, `26/U4`, `12/M12`, `11/S13`, `11/S1`, `11/S4`, `11/S8`, `10/P7`, `12/M14` |  |
| 11 | `26/U16` | M1 usability pass and its task-list format, reused by U16a to U16e: the owner, and a person who has not seen it, each do a list of ten tasks without… | `26/U2`, `26/U3`, `26/U4`, `26/U5`, `13/T13a` |  |
| 12 | `36/Q4` | Install and remove a staged Linux build from a clean home preserving user state | `02/B5`, `13/T16`, `11/S9`, `11/S13` |  |
| 13 | `36/Q25` | Verify the joined multiplexer and compare timing, memory and idle behaviour on a fixed host | `36/Q3`, `36/Q4`, `12/M15`, `26/U16`, `10/P7`, `11/S2d`, `36/Q1`, `36/Q2` |  |

### M2 · The native agent · 98 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `11/S12` | Crash take-back through the holder, built on S12a: recover the latest committed screen state after an unplanned exit and reconcile late process exits | `11/S12a` |  |
| 1 | `14/A3` | Commit rules and recovery, intent/effect/outcome with attempt ids, each parallel outcome committed as it happens, show-after-commit, unknown outcome… | `14/A2`, `11/S2d`, `11/S2c` |  |
| 1 | `14/A6` | Build typed context groups for sections, files, skills, attachments and `system_change` with source revision, origin, priority and permitted readers | `14/A2`, `14/A1` |  |
| 1 | `14/A8` | Hook points with deadlines and failure policy; hooks before the final safety check | `14/A4` |  |
| 1 | `14/A9` | Thread protocol surface: `thread/*`, `turn/*`, `draft/save`, attach with filters, held input | `14/A2`, `10/P4`, `11/S1` |  |
| 1 | `15/L3` | `Transport` trait, `Http` over `hyper` + `rustls`, SSE reader (comments, multi-line data, `event:`), JSON streaming decoder, `Recording` and… | `15/L1` |  |
| 1 | `15/L4` | Usage and cost, `Family::usage` per family on fixture JSON, `Prices`, sums per turn, cache breakpoints policy, the reservation requests and… | `15/L1` |  |
| 1 | `16/C1` | Create `seam-config` and its README… | `10/P3`, `11/S1`, `03/X4`, `03/X2` |  |
| 1 | `17/F2` | Command parser and rule engine (ported cases from tmc's bash rules and Codex's exec policy tests) | `17/F1` |  |
| 1 | `17/F3` | Broker, node implementation of the interface from areas/14 A4… | `17/F1`, `14/A4`, `11/S1` |  |
| 1 | `17/F6` | Baseline sandbox (M2): Landlock, seccomp, namespaces where available, network `none`/`all`, profile from capabilities, the probe… | `17/F1`, `10/P5` |  |
| 1 | `20/N1a` | Local device identity, protected key storage and fingerprints for Windows and the Linux node | `11/S7`, `20/N0` |  |
| 1 | `22/D1` | `seam-client` on Windows: reuses the connection, reconnect and mirrors of `13/T1`; builds and runs its tests on Windows in CI | `13/T1`, `10/P4` |  |
| 1 | `29/MC1` | Create `seam-mcp` and its README for the comparison interface… | — |  |
| 1 | `35/S1` | Isolate locked project custody and private unlock in a helper separate from node credentials, including on headless hosts | `11/S7` |  |
| 1 | `35/S9` | Match registered raw, escaped and encoded values across chunks or suppress unsupported output | `11/S7`, `17/F1` |  |
| 2 | `11/S6` | Recovery scan with the table above as test cases | `11/S5`, `12/M13`, `14/A3` |  |
| 2 | `14/A13` | Broker-issued execution receipt and parent links | `14/A3`, `14/A4`, `17/F3`, `14/A8` |  |
| 2 | `15/L5` | Schedule requests by deadlines, retry policy, header-based limits and ageing… | `15/L1`, `15/L4` |  |
| 2 | `15/L6` | `AnthropicMessages`: messages, tools, adaptive and budget thinking with signatures, `cache_control`, `betas`, usage with 1-hour cache… | `15/L3`, `15/L4` |  |
| 2 | `15/L7` | `OpenAiResponses`: items, function calls with argument deltas, reasoning items and summaries, `prompt_cache_key`, usage | `15/L3`, `15/L4` |  |
| 2 | `15/L9` | Registry: `assets/models/models.toml` (versioned by date), user `models.toml`, merge, alias resolution, capability queries… | `15/L1`, `16/C1` |  |
| 2 | `16/C3` | Live reload: watcher, merge, diff, `settings/changed` with classes, `settings/update`, `settings/reload` and the "needs restart" report in… | `16/C1`, `11/S3`, `11/S8` |  |
| 2 | `17/F4` | Modes as rule sets; profile field; `on_ask`; old mode names mapped; mode shown in pane and status | `17/F2` |  |
| 2 | `17/F5` | Bind approvals to the operation hash, authenticated actor and revision… | `17/F3`, `11/S2d`, `10/P4`, `11/S2c` |  |
| 2 | `17/F7` | cgroups: per-agent group, limits, usage, freeze and kill tree; the process-tree control that `18/W3a` uses to hold and release a build slot and that… | `17/F6` |  |
| 2 | `17/F10` | Project trust, audit log, `seam audit` (M2, before `16/C2`) | `17/F3` |  |
| 2 | `20/N2a` | One-node device authority: local grants, atomic enrollment, rotation and live revocation | `20/N1a`, `11/S2b` |  |
| 2 | `26/U13` | Settings view, key editor with conflict check, theme preview | `16/C1`, `26/U1`, `13/T3` |  |
| 2 | `34/C1` | Compile typed request groups deterministically for ordinary, streaming, compaction and standalone paths | `14/A6`, `15/L1`, `15/L2` |  |
| 2 | `35/S2` | Store encrypted project entries with random immutable versions, a human-selected class and atomic replacement | `35/S1`, `11/S2b`, `35/S9` |  |
| 2 | `35/S11` | Filter before tools, hooks and journal… | `35/S9`, `14/A6`, `14/A8`, `15/L3` |  |
| 3 | `10/P5a` | Direct TCP with TLS and local device grants from `20/N2a`; listening is off by default and binds to loopback unless configured | `10/P5`, `20/N2a` |  |
| 3 | `11/S24` | Authenticated status and bounded audit observations | `17/F10`, `11/S5`, `35/S9` |  |
| 3 | `14/A19` | Bound repeated failure across steering and oscillation… | `14/A13`, `14/A3`, `14/A9`, `17/F5`, `17/F7` |  |
| 3 | `15/L8` | `OpenAiChat` with `Quirks`: tool-call deltas, `stream_options.include_usage` when `stream_usage`, every `reasoning_param`, `reasoning_fields`… | `15/L3`, `15/L4`, `15/L9` |  |
| 3 | `15/L11` | Credentials: route credential options and resolution, handles from the node's secret store, standalone credential resolution… | `15/L9`, `11/S7` |  |
| 3 | `15/L14` | Budgets and wakeups: memory per in-flight stream, idle timers, adapter overhead | `15/L5`, `12/M15` |  |
| 3 | `17/F12` | Probe Ubuntu 24.04 AppArmor (#41) and WSL2 with stock controls | `17/F6`, `17/F7` | issue #41 |
| 3 | `35/S3` | Provide person-only local set, list, rotate, remove and lock through private input | `35/S2`, `17/F5`, `13/T4`, `03/X4` |  |
| 3 | `35/S4` | Enforce one path, identity and content policy across all modes… | `17/F3`, `16/C1`, `17/F2`, `17/F4` |  |
| 3 | `35/S7` | Bind a private use grant to class, version, person, operation, inputs, destination, attempt and count | `35/S2`, `17/F5`, `17/F3` |  |
| 4 | `11/S8a` | Preview and export an explicitly selected incident bundle with `seam doctor --bundle` | `11/S8`, `11/S3`, `11/S24`, `35/S11`, `03/X4` |  |
| 4 | `15/L10` | Thinking levels: maps, `clamp`, per-family translation, errors on unmapped levels | `15/L6`, `15/L7`, `15/L8` |  |
| 4 | `15/L13` | `GoogleGemini`: SSE stream, function declarations, thought signatures, usage and Vertex variant | `15/L6`, `15/L7`, `15/L8` |  |
| 4 | `20/N5a` | One-node pairing on a reachable address over `10/P5a`… | `20/N2a`, `10/P5a`, `13/T1`, `03/X4` |  |
| 4 | `35/S5` | Preview and import literal dotenv entries privately with an idempotent migration and Git-history report | `35/S3`, `35/S4` |  |
| 4 | `35/S6` | Enforce the live command root and descriptor boundary without copying a clean project | `35/S4`, `17/F6`, `17/F7` |  |
| 4 | `35/S9a` | Release only a bounded status or independently verified result from a strict operation | `35/S7`, `35/S9` |  |
| 4 | `35/S22` | Custodian recovery and audited loss of the unlock source | `35/S2`, `35/S3`, `11/S2c` |  |
| 5 | `15/L12` | Replay tooling, `seam llm replay`, redaction, the committed corpus per family with synthetic prompts | `15/L6`, `15/L7`, `15/L8`, `15/L13`, `35/S11`, `03/X4`, `12/M14` |  |
| 5 | `22/D5` | Create `seam-desktop` and its README for the pairing preview… | `22/D1`, `10/P5a`, `20/N1a`, `20/N2a`, `20/N5a` |  |
| 5 | `35/S23` | Before the first model request or tool, offer exclusion or refusal for unmanaged secrets… | `35/S4`, `35/S6`, `35/S11`, `17/F10`, `13/T1`, `23/V1` |  |
| 6 | `16/C2` | Trust, `trust.toml`, `workspace/trust(s)`, project-layer gating, the notice in threads, the audit entry | `16/C1`, `17/F10`, `14/A6`, `35/S4`, `35/S23` |  |
| 6 | `17/F11` | Adversarial review of the baseline path by a model from another family, then a fix round | `17/F1`, `17/F2`, `17/F3`, `17/F4`, `17/F5`, `17/F6`, `17/F7`, `17/F12`, `17/F13`, `35/S6`, `35/S9`, `35/S23` |  |
| 6 | `34/C2` | Recheck grants, route and encoded size after the last hook… | `34/C1`, `35/S11`, `14/A8`, `35/S23`, `15/L1`, `15/L2` |  |
| 7 | `14/A4a` | Create `seam-tools` and its README for `read`, `write`, `edit` and `search` on the real broker | `14/A4`, `17/F3`, `17/F11`, `35/S11`, `35/S23` |  |
| 7 | `14/A7` | Compaction with parts by origin class, instruction budget, `context_full`, overflow recovery | `14/A6`, `34/C2` |  |
| 7 | `15/L26` | Check required capabilities and data policy before a route change or fallback | `15/L9`, `15/L10`, `15/L13`, `15/L5`, `34/C2` |  |
| 7 | `16/C4` | Profiles, skills, prompt templates, commands, keys, themes, layouts: discovery, frontmatter parsing, `.gitignore` awareness, merge, trust gating… | `16/C2` |  |
| 7 | `16/C5` | Context files: discovery up the tree, caps, `thread/context-sources` | `16/C2`, `14/A6` |  |
| 7 | `19/G21` | Versioned discovery harness for the early guest probes | `19/G2`, `17/F11`, `19/G20`, `12/M7`, `12/M11`, `11/S12` |  |
| 7 | `35/S8` | Use protected values only inside the node on its own authenticated connection to a fixed destination and operation | `35/S6`, `35/S7`, `12/M11`, `35/S9a`, `17/F11` |  |
| 8 | `14/A10` | Run `seam exec` in text and JSON modes through the shared request compiler and execution receipt path | `14/A4a`, `17/F6`, `14/A13`, `34/C2`, `35/S11`, `15/L6`, `15/L11`, `15/L5` |  |
| 8 | `14/A12` | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with no task) on 17's approval of kind… | `14/A4`, `14/A9`, `17/F5`, `23/V1`, `14/A4a` |  |
| 8 | `14/A14` | Require a current preimage and unambiguous edit range… | `14/A4a`, `14/A13` |  |
| 8 | `16/C6` | Hook contract, the five points and the notification list, hooks first and safety last, composition rules, deadlines, failure policy, command hooks… | `14/A8`, `16/C4`, `17/F2`, `17/F11`, `35/S6`, `35/S11` |  |
| 8 | `16/C7` | Keys, themes and the status format as data for the clients: `settings/read` for `keys`, `theme`, `status`; `seam bind \| unbind \| list-keys`… | `16/C4`, `13/T5` |  |
| 8 | `19/G9a` | Run the early pi discovery probe against its original TUI and record RPC evidence separately | `19/G2`, `17/F6`, `19/G21`, `12/M7`, `12/M11`, `11/S12` |  |
| 8 | `19/G22` | Record early Claude and Codex bridge limits using installed versions | `19/G21` |  |
| 8 | `19/G23` | Probe installed agy and independently probe opencode 1.x and 2.x in their original TUIs | `19/G21` |  |
| 8 | `35/S10` | Filter holder replay and PTY output before grid, title, recording, export and tool publication | `35/S9`, `12/M13`, `12/M10`, `11/S12`, `12/M12`, `13/T1`, `11/S4`, `35/S8` |  |
| 9 | `13/T12` | Themes; the settings list, key editor with conflict check and theme preview of 26/U13 drawn here | `16/C7`, `26/U13` |  |
| 9 | `14/A5` | `shell` and `pane` tools on the multiplexer, inside the baseline sandbox… | `14/A4a`, `12/M7`, `12/M11`, `12/M12`, `17/F6`, `35/S10` |  |
| 9 | `23/V3` | "Needs you" list in the node with the five kinds, clear rules and urgency, filtered per person; a question entry counts `n/m` answered per `ask`… | `17/F5`, `14/A9`, `14/A12` |  |
| 10 | `11/S21` | Join attach on pane, inbox, grants and attempt after a drain or crash | `14/A9`, `17/F5`, `23/V3`, `11/S6`, `11/S12`, `13/T16` |  |
| 10 | `13/T14` | Budgets: attach path, redraw cost, input latency, idle check | `13/T12`, `13/T13a`, `12/M15` |  |
| 10 | `14/A16` | Result windows with a bounded continuation read | `14/A13`, `14/A5` |  |
| 10 | `18/W3a` | Per-`shell`-command Cargo slot admission, holder identity and crash recovery, and the capacity status record. | `02/B1`, `14/A5`, `17/F3`, `17/F6`, `17/F7`, `11/S2c`, `11/S2d` |  |
| 10 | `23/V6` | Command-block navigation and the two-way link to tool calls | `12/M7`, `12/M11`, `14/A5` |  |
| 11 | `13/T9` | Transcript model, drawing and interaction handlers tested through the headless driver in `26/U9`… | `14/A9`, `13/T4`, `17/F5`, `23/V3`, `23/V6` |  |
| 11 | `18/W0` | The Git-isolation spike (may finish at the start of M3a) (Git execution and isolation): boundaries, clone fallback and their disk cost; it also names… | `18/W3a`, `17/F3`, `17/F6`, `17/F7`, `16/C2` |  |
| 11 | `18/W3c` | Controlled environment of an admitted build command, idle eviction, the memory limit of the agent's control group, and `seam host capacity`. | `18/W3a`, `17/F6`, `17/F7` |  |
| 12 | `13/T10` | Composer machinery: the editor, drafts per person (conflict keeps the rejected copy; a submit clears the revision), submission calls… | `13/T9`, `14/A9`, `16/C1`, `16/C4`, `16/C6` |  |
| 12 | `26/U9` | Transcript interaction: fold and unfold, open file, show a command's pane, copy, edit and resend, fork from here; approval cards with buttons and keys | `13/T9`, `13/T13a`, `17/F5` |  |
| 12 | `35/S12` | Approve a named secret use in the terminal with class, actor, target, manifest, lifetime and output policy | `35/S8`, `35/S10`, `35/S11`, `14/A4`, `13/T9`, `17/F11`, `35/S23`, `35/S5`, `14/A5`, `14/A10`, `35/S9a` |  |
| 13 | `13/T17` | Share request preparation in the resident and standalone paths… | `13/T10`, `14/A10`, `11/S21`, `14/A12`, `14/A7`, `14/A19`, `18/W3a`, `13/T8`, `15/L9` |  |
| 13 | `26/U6` | Composer behavior including the key table, steering and follow-up queue display, modes with Shift+Tab, history and its search, `$EDITOR` and… | `13/T10`, `14/A9`, `13/T13a` |  |
| 13 | `26/U8` | Resolve `@` mentions on the node and return chips with sizes… | `14/A6`, `14/A9`, `12/M12`, `13/T10`, `13/T13a` |  |
| 13 | `35/S13` | Rotate and revoke at M2, cancel owned uses, reconcile late effects, audit without values | `35/S12`, `11/S6`, `17/F10`, `11/S24`, `35/S22` |  |
| 14 | `34/C3` | Explain omissions and prefix changes through a viewer-scoped `seam context explain` and reproduce authorized selections | `34/C2`, `13/T10`, `15/L26`, `15/L6`, `15/L7`, `15/L8`, `15/L9`, `14/A7`, `14/A10`, `13/T17`, `11/S5`, `10/P6`, `03/X2`, `15/L3`, `14/A8` |  |
| 14 | `35/S25` | Direct use of one person-declared disposable fixture by one approved command… | `35/S9`, `35/S13`, `14/A5`, `18/W3a` |  |
| 15 | `26/U7` | Register M2 `/` commands over the composer, including the M1 screen and program actions… | `26/U1`, `16/C4`, `13/T10`, `13/T13a`, `13/T8`, `13/T12`, `15/L9`, `14/A7`, `16/C5`, `34/C3`, `15/L10`, `11/S8`, `17/F4`, `23/V3`, `16/C7`, `26/U13`, `14/A9` |  |
| 15 | `36/Q6` | Build an independent coding corpus with held-out tasks, refusal controls and external oracles | `13/T17`, `10/P7`, `14/A14`, `36/Q1`, `11/S2d`, `34/C3` |  |
| 16 | `14/A11` | Establish the opt-in two-provider coding baseline with repeated held-out trials and independent oracles | `14/A5`, `15/L3`, `15/L6`, `15/L7`, `36/Q6`, `15/L11`, `15/L12`, `16/C6`, `34/C2`, `15/L26`, `35/S25`, `12/M14` |  |
| 16 | `26/U15` | Terminal agent first run, hints, `/help` and tmux aliases… | `26/U7`, `13/T13a`, `26/U5`, `26/U3` |  |
| 17 | `26/U17` | Check registrations, offline completion, preview, JSON output or interactive exception | `26/U7`, `26/U8`, `03/X2`, `26/U15`, `13/T13a` |  |
| 18 | `26/U16a` | Run the M2 native-agent usability pass under U16, including production two-client recovery and the week of real use | `26/U16`, `26/U6`, `26/U7`, `26/U8`, `26/U9`, `26/U13`, `26/U15`, `36/Q25`, `14/A11`, `11/S21`, `35/S13`, `18/W3c`, `26/U17` |  |

### M3a · Native teams, boards, artifacts and worktrees · 93 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `15/L25` | Image wire encoding for `Block::Image` per family: L6, L7, L8 (with tool-result lowering into an adjacent user item of data origin), L13 when… | `15/L4`, `15/L6`, `15/L7`, `15/L8`, `15/L9` |  |
| 1 | `17/F9` | Budgets by reservation in one subtree ledger; the budget approval… | `17/F5`, `15/L4`, `15/L5` |  |
| 1 | `18/W3b` | Enforced target and cache budgets, the quota capability probe, `bounded` only on a host set up for builds, pressure eviction. | `18/W3a`, `18/W3c`, `17/F6` |  |
| 1 | `23/V7` | Pane recording budget including checkpoints, read-only per-pane replay, asciicast export | `12/M13`, `12/M4`, `13/T1` |  |
| 1 | `23/V8` | Notification rules, per-person acknowledgement, delivery to attached clients, kept for later when none is | `23/V3` |  |
| 1 | `26/U4a` | Drag a title to move a pane with drop zones; drag tabs (M3) | `26/U4`, `12/M8` |  |
| 1 | `27/K1a` | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read… | `11/S2a`, `17/F3`, `14/A4`, `35/S4`, `35/S9`, `14/A4a` |  |
| 1 | `27/K7` | Reading a teammate's pane and thread: grants, tool surface, the one-time grant (M3) | `14/A5`, `14/A9` |  |
| 1 | `31/A1` | Creates `seam-team` and its README… | `11/S2d`, `11/S5`, `10/P4`, `17/F3` |  |
| 1 | `35/S6a` | Construct an opt-in filtered project view once per lease from allowed file identities | `35/S4`, `17/F3`, `35/S6`, `18/W3a` |  |
| 2 | `15/L5a` | Wire the production per-attempt reservation ledger into the scheduler | `15/L5`, `17/F9` |  |
| 2 | `18/T1` | Team creation, membership, reducers and scoped lookup. | `10/P1`, `11/S2d`, `31/A1` |  |
| 2 | `31/A3` | Posts: board thread and ticket threads; mentions as follow-up, with the local wake limit; read cursors; attachments on posts and tickets; pin… | `31/A1`, `27/K1a`, `14/A9` |  |
| 2 | `31/A9` | `attachment_read` returns an image block to image-capable models, otherwise metadata, a path and the reason; one helper shared with `14/A4a`'s `read` | `27/K1a`, `15/L25`, `14/A6`, `14/A4a` |  |
| 2 | `32/A1c` | Define `Artifact`, `Version`, `QuestionSet`, `ArtifactId`, `Attachment.kind::Artifact` and the schemas and generated reference for `artifact_publish`… | `10/P1`, `10/P6`, `03/X2`, `14/A12`, `27/K1a`, `11/S2a` |  |
| 2 | `35/S6b` | Return protected snapshot edits with preimage checks and refusal of excluded files | `35/S6`, `14/A13`, `35/S6a` |  |
| 3 | `15/L27` | Keep an uncertain reservation on restart… | `15/L5a`, `15/L26`, `11/S6` |  |
| 3 | `18/T2` | Profile resolution and limits on tree mutations. | `18/T1`, `16/C4`, `17/F4` |  |
| 3 | `18/W1a` | The durable lease record and the read-only inventory with external Git facts and discovered output sizes; `worktree list` and `show`. | `18/T1`, `11/S2d`, `11/S5`, `17/F3`, `03/X4` |  |
| 3 | `31/A2` | `seam board` and `seam task` commands; native `task_*` (new fields) and `post`, in `seam-team` | `31/A1`, `31/A3`, `14/A12` |  |
| 3 | `31/A4` | `ask` on boards: `task`, `audience` and `attach`; answer posted on the ticket, cancel on close, relabel on reassign, the two badges per set | `31/A3`, `14/A12`, `17/F5`, `27/K1a` |  |
| 3 | `31/B2` | Board search: substring over the projection | `31/A1`, `31/A3` |  |
| 3 | `32/A1a` | Admit content before calling the `32/A1c` writer… | `10/P1`, `14/A12`, `27/K1a`, `11/S2a`, `17/F3`, `35/S4`, `35/S9`, `32/A1c`, `10/P6`, `03/X2`, `31/A1`, `35/S11`, `14/A4a` |  |
| 4 | `16/C16` | Preview `seam init` and `/init` as data with explicit trust and sensitive-file choices | `16/C4`, `31/A2`, `35/S5`, `31/A1`, `26/U7`, `13/T13a` |  |
| 4 | `18/T3` | Lifecycle and local placement port, reusing 12’s layouts and 14’s thread/fork | `18/T2`, `12/M8`, `14/A1`, `14/A2`, `14/A9`, `31/A1` |  |
| 4 | `31/A5` | Badges and `next`; start-up reconciliation to `interrupted`; quiet that respects `waiting_*`; "needs you" entries with board and ticket, `finished`… | `31/A1`, `31/A4`, `23/V3`, `14/A3` |  |
| 4 | `31/A6` | Build scoped work cards and folder board lines for agents… | `31/A1`, `31/A2`, `31/A3`, `31/A4`, `14/A6`, `34/C2` |  |
| 4 | `31/B3` | Questions: "lead first" with a timeout, where the node forwards the same approval (same id) to the lead and then also to the people; one question… | `31/A4` |  |
| 4 | `32/A1b` | Read, withdraw and delete: the text fallback, `artifact/list`, `artifact/read` (files by range) and `artifact/delete` (their schemas and reference)… | `32/A1a`, `23/V3`, `14/A12`, `26/U8` |  |
| 4 | `33/M1` | Define optional outcomes, non-goals, owners, checks and limits… | `10/P3a`, `31/A1`, `17/F5`, `31/A4`, `10/P6`, `03/X2` |  |
| 5 | `16/C17` | Apply selected setup files by verified identity and preimage… | `16/C16`, `14/A4a`, `17/F5` |  |
| 5 | `18/T4` | Local mail proposals, receipts and ordinary/urgent queues. | `18/T3`, `11/S2d` |  |
| 5 | `18/W1b` | Brokered creation and reuse, `spawn --worktree auto\|BRANCH`, the repo-relative working folder, trusted setup links | `18/W1a`, `18/W0`, `18/T3`, `11/S2c`, `17/F3`, `17/F6`, `17/F7`, `16/C2`, `35/S6`, `31/A1` |  |
| 5 | `26/U11` | Automatic layout with smart split, `/layout` with preview, team layout rules as data and handling for a screen that is too small | `12/M8`, `18/T3`, `26/U7`, `31/A1` |  |
| 5 | `31/A7` | Terminal `/tasks` pane and ticket pane with its thread, with keys for create, assign, claim, accept… | `31/A1`, `31/A4`, `31/A5`, `23/V1`, `13/T4`, `13/T13a`, `26/U9` |  |
| 5 | `32/A3b` | Create `seam-preview` and its README for read-only previews… | `32/A1b`, `15/L3` |  |
| 6 | `16/C18` | Bind one board and optional first ticket idempotently… | `16/C17`, `11/S2b`, `31/A2`, `31/A5` |  |
| 6 | `18/T5` | Wait, requester routes, nested roll-up, lead wake and scoped observers. | `18/T4` |  |
| 6 | `18/T6` | Board and assignment notifications on the board's claim and state storage (`31/A1` owns it; `31/B1` adapts the legacy calls and amends this row)… | `18/T4`, `31/A1`, `31/A2` |  |
| 6 | `18/W1c` | Recovery of a creation after a crash, and the explicit acceptance of a weaker isolation profile. | `18/W1b`, `18/W0`, `11/S2c`, `17/F7` |  |
| 6 | `26/U8a` | Add local agent and board-task mention resolvers | `26/U8`, `18/T4`, `31/A1` |  |
| 6 | `27/K1` | Mail attachments: the message and its attachments committed as one record… | `27/K1a`, `18/T4` |  |
| 6 | `27/K6` | Record overlapping edits per worktree and show access-checked diffs while claims are current | `14/A4a`, `14/A14`, `18/W1b`, `31/A2`, `31/A1` |  |
| 6 | `27/K13` | Message kinds, receipts that say how a message landed, the wake budget, parked subagents revived by a message (M3) | `18/T4`, `17/F9` |  |
| 6 | `31/A8` | Board thread pane; `/task add`, `/task idea`, `/post`, `/attach` (template with brief); the "since I last looked" filter and its Markdown copy | `31/A3`, `31/A7`, `26/U7`, `23/V2` |  |
| 6 | `31/B5` | Per-label counts and the label view | `31/A1`, `31/A7` |  |
| 6 | `32/A3d` | The opt-in browser test: the WebDriver client, the hostile fixture, the results record, the prerequisites row in 02 and the optional `doctor` line… | `32/A3b`, `12/M14` |  |
| 6 | `33/M3` | Pin the success predicate, required observations and full input manifest independently of the candidate | `33/M1`, `18/W1b`, `14/A13`, `02/B10`, `35/S2`, `35/S7` |  |
| 6 | `35/S15a` | Qualify the opt-in filtered lease against Git history and linked object stores | `35/S6a`, `18/W0`, `35/S6b`, `18/W1b`, `31/A1` |  |
| 7 | `18/T7` | Scoped approval router and tree budget allocation. | `18/T2`, `18/T5`, `17/F5`, `17/F9` |  |
| 7 | `18/W2c` | Preservation evidence that survives the removal: ancestry from a surviving designated ref, artifact receipts, export of an isolated clone's unique… | `18/W1a`, `17/F3`, `27/K1`, `11/S2c` |  |
| 7 | `27/K2` | `attach` on `send` and `spawn`; forward; addresses for node objects with the rights check on every read… | `27/K1` |  |
| 7 | `27/K3` | The recipient-can-read check for mentioned paths, against the recipient's effective worktree and shared-folder grants, with "attach instead" (M3) | `27/K1` |  |
| 7 | `31/A10` | First-slice scenario suite: the sentences of "What the operator gets" end to end on one node; counted tracking calls; under 1 s board read with no… | `31/A1`, `31/A2`, `31/A3`, `31/A4`, `31/A5`, `31/A6`, `31/A7`, `31/A8`, `31/A9` |  |
| 7 | `31/B1` | Teams on boards, amends `18/T6`: a team created on a board, or without `--board`… | `31/A1`, `31/A2`, `18/T1`, `18/T6` |  |
| 7 | `32/A2a` | What the artifact adds to `14/A12`: the stale rule (nothing accepted against a withdrawn `ask`), revival of a parked asker through `27/K13`, the… | `32/A1a`, `14/A12`, `27/K13`, `18/T4` |  |
| 8 | `18/T8` | Headless jobs, swarms and views | `18/T4`, `18/T7`, `14/A2`, `18/W3a`, `14/A3`, `31/A1` |  |
| 8 | `18/W2a` | The safety evaluation, local release, `cleanup --preview` and `--apply`, the single removal gate, recovery of an interrupted removal, and the… | `18/W1a`, `18/W1b`, `18/W2c`, `11/S2c`, `17/F3`, `17/F7`, `18/T1`, `23/V3` |  |
| 8 | `27/K8` | Chips, previews and actions for attachments in the terminal client; desktop and drop-to-send are K8a | `27/K2`, `26/U8` |  |
| 8 | `32/A2b` | Versions: the life of a version's `ask`, what makes a question unchanged, the offers on a new version, the *unsent* mark, *answers waiting* and its… | `32/A2a`, `32/A1b` |  |
| 8 | `32/A3a` | The card, the question panel, *Paste answers*, Save and send, the composer hook that absorbs an answers block; the offers of a new version; one… | `13/T9`, `13/T10`, `13/T13a`, `26/U9`, `32/A1b`, `32/A2a`, `14/A8`, `16/C6`, `26/U1` |  |
| 8 | `35/S14` | Attenuate use grants down the team and share the remaining count across siblings | `35/S13`, `18/T7`, `27/K13`, `35/S25`, `31/A1` |  |
| 9 | `18/T22` | Admit jobs and builds fairly… | `18/T8`, `15/L27`, `18/W3a`, `18/W3b`, `31/A1` |  |
| 9 | `18/T23` | Typed child result with sections, references and repair allowance | `18/T8`, `14/A13`, `27/K2`, `31/A1` |  |
| 9 | `18/W2b` | Reap disposable review checkouts on verdict, cancellation and shutdown… | `18/W1b`, `18/W2a`, `18/W2c`, `27/K1`, `18/T3`, `23/V3`, `18/W1c`, `31/A1` |  |
| 9 | `23/V5` | Usage projection and view, with reported/estimated/missing | `15/L4`, `15/L8`, `15/L27`, `18/T8`, `23/V1`, `31/A1` |  |
| 9 | `27/K5` | Team shared folder: creation, role rights, sandbox mount, archive (M3) | `18/T2`, `18/W2a` |  |
| 9 | `31/B4` | `task_claim {worktree: auto}`: reserve the `18/W1b` lease (`creating`), then claim… | `31/A2`, `18/W1b`, `18/W1c`, `18/W2a` |  |
| 9 | `32/A3c` | The artifacts list: `seam artifacts` and the menu entry, the first screen of a client paired with the artifacts grant (M3a, 1 to 2 days) | `32/A1b`, `32/A3a` |  |
| 10 | `18/W2e` | Re-evaluation of retained author trees on events, and `worktree show --history`. | `18/W2a`, `18/W2b`, `18/W2c`, `18/T3` |  |
| 10 | `23/V4` | Show team tree, mail, job and run states and the build slot queue… | `23/V1`, `18/T1`, `18/T6`, `18/T8`, `31/B1`, `18/T23`, `18/W3a` |  |
| 10 | `27/K4` | Branch attachments, read-only checkout as a worktree lease, review request and verdict objects, the optional private round barrier and the retention… | `27/K1`, `18/W1b`, `18/W2b` |  |
| 10 | `32/A4` | The M3a scenario: the exit check and walk-throughs 1 and 3 end to end on one node, with no team and no board (M3a, 1 to 2 days) | `32/A1a`, `32/A1b`, `32/A2a`, `32/A2b`, `32/A3a`, `32/A3b`, `32/A3c` |  |
| 10 | `35/S15` | Exercise content policy at board, mail, shared files, image send and artifact admission | `35/S9`, `27/K5`, `27/K2`, `31/A3`, `32/A1a`, `31/A9`, `35/S4`, `35/S6`, `15/L25` |  |
| 11 | `18/W2d` | Authorised discard, output purge, and refusal of adoption without a handoff record (test with a fixture of `25/X6`'s record). | `18/W2a`, `18/W2c`, `18/W2e`, `18/W3a`, `18/W3c`, `17/F5` |  |
| 11 | `26/U10` | The overview: tree on one node, state, "needs you" on top, filter, live preview, actions | `26/U3`, `13/T4`, `23/V4`, `12/M10`, `17/F5` |  |
| 11 | `27/K11` | Seven collaboration scenarios as scripted tests, part of M3a's exit (M3a) | `27/K2`, `27/K3`, `27/K4`, `27/K5`, `27/K6`, `27/K7`, `27/K13` |  |
| 11 | `33/M4` | Run a check in a disposable writable tree with an independent observer and preserved subject | `33/M3`, `18/W2b`, `18/W3c`, `35/S15`, `14/A16`, `10/P6`, `03/X2` |  |
| 12 | `18/W5` | The `/worktrees` view over the local inventory over W1a and W2a: details, preview and authorised actions, no separate dashboard engine. | `18/W1a`, `18/W2a`, `18/W2d`, `18/T1`, `23/V1`, `23/V3`, `13/T13a` |  |
| 12 | `33/M5` | Reduce existing execution receipts into typed observations and evaluate each required check | `33/M4`, `11/S5` |  |
| 13 | `26/U16b` | M3a team and board usability pass, using U16's procedure | `26/U16`, `26/U8a`, `26/U10`, `26/U11`, `31/A10`, `18/W5`, `32/A4` |  |
| 13 | `31/A11` | Link optional verification receipts, stale status and reverify actions to the work card | `31/A5`, `33/M5`, `31/A6`, `23/V1` |  |
| 13 | `34/C6` | Propose typed lesson posts on the board with source revisions and links to supporting and contrary observations | `31/A3`, `33/M5` |  |
| 14 | `16/C19` | Run an explicitly approved project baseline and attach its evidence to the setup | `16/C18`, `33/M5`, `31/A11` |  |
| 14 | `34/C4` | Rebuild the current ticket, corrections and latest permitted failure on resume | `31/A6`, `27/K2`, `14/A7`, `14/A13`, `18/W1b`, `31/A11`, `33/M5` |  |
| 15 | `34/C5` | Rebuild the permitted prefix for each fork or handoff… | `34/C4`, `18/T3`, `27/K3`, `27/K4` |  |
| 16 | `18/T25` | Rehearse the seven roles on contested work, blind review and one revival | `18/T22`, `18/T23`, `31/B1`, `27/K4`, `35/S14`, `34/C5` |  |
| 16 | `33/M6` | Seal neutral review inputs and bind each independent verdict to its assigned principal and subject | `27/K4`, `34/C5`, `33/M3`, `27/K13`, `02/B11` |  |
| 16 | `34/C9` | Invalidate dependent summaries and cached groups on source withdrawal or revision | `11/S5`, `34/C4`, `34/C5`, `10/P6`, `03/X2` |  |
| 17 | `34/C7` | Review, pin, correct, expire and withdraw a scoped lesson through the existing post lifecycle | `34/C6`, `34/C9`, `31/A8`, `13/T4` |  |
| 17 | `36/Q9` | Compare one isolated worker with the same in-process workload | `18/T25`, `18/W3b`, `17/F11` |  |
| 18 | `34/C8` | Rank permitted task, path, symbol and explicit references deterministically over the board search projection | `34/C7`, `31/B2`, `10/P6`, `03/X2` |  |
| 19 | `36/Q8` | Run 50 agents under faults and compare recovery and cost to an independent fold | `18/T25`, `31/A10`, `32/A4`, `27/K11`, `23/V5`, `26/U16a`, `18/W3b`, `26/U16b`, `35/S15a`, `34/C8`, `36/Q9` |  |

### M3b · The agent's reach: MCP, logins, extensions, undo · 51 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `15/L15` | Per-model catalogue routes, validation and custom host rows | `15/L6`, `15/L7`, `15/L8`, `15/L9` |  |
| 1 | `15/L18` | Host-bound login records and node-owned scoped transport handles | `15/L11`, `11/S7`, `17/F3` |  |
| 1 | `16/C8` | Create `seam-ext` and its README… | `16/C6`, `10/P5`, `10/P7`, `17/F5`, `17/F6`, `13/T9` |  |
| 1 | `29/MC8a` | Shared legacy codecs and schema bounds | `29/MC1` |  |
| 1 | `29/MC8c` | Shared modern codecs and negotiation | `29/MC1` |  |
| 1 | `30/H1` | Spike before-image latency, storage and retention | `11/S2a`, `17/F3`, `17/F6`, `14/A4a` |  |
| 1 | `30/H8` | Paged read-only native thread history | `10/P4`, `11/S5`, `14/A1`, `27/K1`, `13/T3` |  |
| 1 | `34/C10` | Resolve symbols and dependencies on demand through the broker using existing project indexes or literal search | `34/C8`, `17/F3`, `14/A4a`, `18/W1b`, `10/P6`, `03/X2` |  |
| 2 | `15/L15a` | Catalogue provenance and last-known-good refresh | `15/L15`, `17/F3` |  |
| 2 | `15/L16` | Azure and AWS Mantle endpoint and credential variants, shared signing | `15/L15`, `15/L18`, `17/F3` |  |
| 2 | `15/L17` | PKCE browser callback and pasted-code grant | `15/L18`, `17/F3`, `17/F5` |  |
| 2 | `15/L17a` | Device-code grant and polling | `15/L18`, `17/F3` |  |
| 2 | `15/L18a` | Refresh intent, rotation and recovery | `15/L18`, `11/S2` |  |
| 2 | `15/L20` | Published per-account usage and quota readers and scheduler signals, on the production reservation wiring of L5a | `15/L5a`, `15/L18`, `17/F3`, `23/V5` |  |
| 2 | `16/C9` | Create `seam-ext-sdk` and its README… | `16/C8` |  |
| 2 | `29/MC8` | Client stdio, modern probe and legacy fallback | `29/MC8a`, `29/MC8c`, `14/A4`, `16/C4`, `17/F2`, `17/F3`, `17/F6`, `17/F7` |  |
| 2 | `30/H2` | Scoped before-image refs, reservation and expiry | `30/H1`, `11/S2a`, `17/F3`, `17/F6`, `35/S4`, `35/S9` |  |
| 3 | `15/L15b` | Runtime model discovery from compatible or gateway lists | `15/L15a`, `17/F3` |  |
| 3 | `15/L17b` | Login commands for key entry, status and revoke | `15/L11`, `15/L17`, `15/L17a`, `17/F3` |  |
| 3 | `15/L18b` | Cross-process coalescing and two-node custody | `15/L18a` |  |
| 3 | `16/C10` | The one-turn experiment (04 spike): a model is asked for "block `rm -rf` and add a `greet` tool" with only `seam ext new` output and the skill text | `16/C9` |  |
| 3 | `16/C13` | Budgets: settings load and reload time, SDK size, extension call latency | `16/C9`, `12/M15` |  |
| 3 | `29/MC8b` | Client legacy Streamable HTTP and old SSE fallback | `29/MC8`, `17/F3` |  |
| 3 | `30/H3` | Before- and after-image hooks for normal file tools | `30/H2`, `14/A3`, `14/A4a`, `17/F3`, `17/F6`, `14/A10` |  |
| 3 | `30/H33` | Scoped history purge and recovery fences | `30/H2`, `17/F3`, `17/F6` |  |
| 4 | `15/L15c` | Local Ollama and LM Studio discovery readers | `15/L15b` |  |
| 4 | `15/L22` | Qualify OpenRouter's advertised PKCE key mint | `15/L15`, `15/L17b`, `17/F3` |  |
| 4 | `29/MC8d` | Client modern HTTP and request routing | `29/MC8b`, `29/MC8c`, `17/F3` |  |
| 4 | `30/H4` | Build inverse preview, classes and conflict checks | `30/H3`, `17/F3`, `17/F6` |  |
| 5 | `14/A17` | Direct, deferred and hidden tool selection under a schema budget | `14/A4`, `14/A6`, `16/C4`, `34/C2`, `29/MC8d`, `14/A4a` |  |
| 5 | `29/MC8g` | Client progress, legacy ping and logging | `29/MC8d` |  |
| 5 | `29/MC11` | HTTP OAuth discovery and authorization code by era | `29/MC8d`, `15/L17`, `15/L18a`, `17/F3` |  |
| 5 | `30/H5` | Apply checked inverse and recover interrupted apply | `30/H4`, `11/S2b`, `17/F3`, `17/F5`, `17/F6` |  |
| 6 | `29/MC8e` | Client catalogue reads and brokered tools | `29/MC8d`, `14/A4`, `17/F3`, `14/A17` |  |
| 6 | `29/MC11a` | OAuth registration order and CIMD publication | `29/MC11`, `17/F3` |  |
| 6 | `29/MC11c` | OAuth client-credentials extension | `29/MC11`, `17/F3` |  |
| 6 | `29/MC11d` | Enterprise-managed authorization extension | `29/MC11`, `17/F3` |  |
| 6 | `30/H6` | Native undo action and coverage labels | `30/H5`, `30/H33`, `26/U1`, `26/U9` |  |
| 7 | `16/C11` | MCP profile handoff to guest launch configuration and the completed command and mention pickers | `16/C4`, `29/MC8e`, `26/U7`, `26/U8` |  |
| 7 | `29/MC8f` | Client subscriptions, caching and refresh | `29/MC8e` |  |
| 7 | `29/MC8h` | Optional roots and sampling for old servers, conditional on 05 N10 | `29/MC8e`, `17/F3` |  |
| 7 | `29/MC9` | Client forms and links in the terminal inbox | `29/MC8e`, `17/F5`, `26/U9` |  |
| 7 | `29/MC11b` | Headless/client login command | `29/MC11a`, `15/L17b`, `17/F3` |  |
| 7 | `35/S16` | Protect history and extensions… | `35/S15`, `16/C8`, `29/MC8e`, `30/H3`, `29/MC8`, `29/MC11`, `30/H2`, `30/H5`, `35/S8`, `35/S9a` |  |
| 8 | `26/U16c` | M3b short usability pass, using U16's procedure | `26/U16`, `16/C11`, `30/H8` |  |
| 8 | `29/MC10` | Client tasks and one durable completion wake | `29/MC9`, `11/S2` |  |
| 8 | `29/MC16` | Consume Events poll/push under a wake policy | `29/MC8f`, `29/MC11`, `27/K13`, `17/F3` |  |
| 8 | `34/C11` | Export a redacted versioned thread and import it as a read-only archive | `30/H8`, `35/S16`, `34/C9`, `26/U7`, `13/T13a`, `10/P6`, `03/X2` |  |
| 9 | `29/MC10a` | Client-side 2025-11-25 task augmentation… | `29/MC10`, `17/F3`, `29/MC8h` |  |
| 9 | `34/C12` | Forget and rebuild across retained context | `30/H33`, `34/C9`, `34/C11` |  |
| 10 | `36/Q10` | Repeat profiles, skills, routes and extension checks against the same dated workload | `16/C10`, `16/C11`, `15/L20`, `15/L22`, `36/Q8`, `26/U16c`, `36/Q6`, `34/C10`, `34/C12` |  |

### M4 · Guests and cutover · 119 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `02/S2` | `cargo xtask tasks-import`, validate the package tables and milestone lists, then import through the board protocol, keyed by package id and… | `31/A2`, `02/B9` |  |
| 1 | `15/L19` | Per-provider subscription switches and qualification rules | `15/L17b`, `15/L18a` |  |
| 1 | `17/F8` | Full sandbox (M4): network allow-list through the node's proxy with its own name resolution | `17/F6` |  |
| 1 | `18/T9` | YAML/JSON discovery, templates, validation and trust. | `18/T2`, `16/C2`, `16/C4` |  |
| 1 | `18/T13` | Survey, resource/load snapshots and 11’s doctor integration | `18/T3`, `17/F7`, `11/S8`, `31/A1` |  |
| 1 | `18/T14a` | Profile and skill catalogue administration over 16’s config loader. | `18/T2`, `16/C4` |  |
| 1 | `19/G3` | Legacy role manifests, seat fixtures and plugin operation mapping for 29. | `19/G1`, `16/C11`, `18/T1`, `18/T4`, `18/T6` |  |
| 1 | `25/X1` | Freeze invocation, scope and response fixtures, roots and origin IDs. | `10/P6`, `03/X4` |  |
| 1 | `28/R0` | Create `seam-mobile` and its README… | `22/D0` |  |
| 1 | `29/MC2` | Legacy server stdio and lifecycle | `29/MC8a`, `17/F3`, `03/X4` |  |
| 1 | `29/MC15` | Client App discovery and standard text fallback | `29/MC8e`, `13/T3` |  |
| 1 | `31/B7` | `board/export` to Markdown on demand (N20) | `31/A1`, `31/A3` |  |
| 1 | `31/S1a` | GitHub link facts: read-only, explicit links only, head SHA and time observed, the "on old head" staleness… | `31/A1`, `31/A5` |  |
| 1 | `36/Q13` | Recover after interrupted state upgrade… | `35/S13`, `35/S22`, `11/S6`, `11/S21`, `34/C9`, `11/S2e` |  |
| 2 | `15/L23` | Public SIWC registration and custody behind N6 | `15/L17b`, `15/L18a`, `15/L19`, `17/F3` |  |
| 2 | `18/T10` | Run durable steps, loops and outputs with bounded rework and a next action… | `18/T8`, `18/T9`, `33/M5` |  |
| 2 | `18/W6` | Optional read-only provider evidence for externally performed squash merges and exact-head reconciliation, over the provider connection, which is the… | `18/W2a`, `18/W2c`, `17/F3`, `17/F5`, `31/S1a` |  |
| 2 | `19/G4` | Claude TUI and wake. Use the M2 Claude wake and busy-delivery evidence | `19/G2`, `19/G3`, `18/T5`, `19/G22` |  |
| 2 | `19/G6` | Codex structured client. | `19/G1`, `19/G3` |  |
| 2 | `19/G8` | Implement the pi RPC and scoped tool capabilities that passed the early G9a probe. | `19/G1`, `19/G3`, `19/G9a`, `17/F3` |  |
| 2 | `19/G10` | agy ACP/stream-JSON probe. | `19/G1`, `19/G3` |  |
| 2 | `19/G12` | Implement the qualified opencode 1.x bridge and TUI… | `19/G2`, `19/G3`, `19/G23` |  |
| 2 | `19/G18` | Copilot guest via the published CLI protocol from Rust. | `19/G1`, `15/L19`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 2 | `25/X2` | Independent launchers, namespace checks and visible backend identity. | `25/X1`, `11/S1` |  |
| 2 | `25/X3` | Read-only snapshot planner and type/size/path guards. | `25/X1`, `11/S1` |  |
| 2 | `27/K9` | Guests: inbox folder, `attach` on the MCP tools, schema compatibility (M4) | `27/K2`, `19/G3`, `18/W2b` |  |
| 2 | `28/R1` | Connection and pairing in M4 using the M2 one-node exchange in `20/N5a`, a device key in the Android keystore, QR scan, three words and reconnect | `28/R0`, `10/P5a`, `20/N5a` |  |
| 2 | `29/MC2a` | Legacy Streamable HTTP sessions | `29/MC2`, `17/F3` |  |
| 2 | `29/MC16a` | Consume scoped Skills extension | `29/MC8e`, `18/T14a`, `17/F3` |  |
| 2 | `31/S1b` | Merge suggestions on `next`, accepted by the ordinary `accept` or dismissed (`task_update {dismiss}`, key `d` in the ticket pane) | `31/S1a`, `31/A7` |  |
| 2 | `35/S24` | Serve a disposable test database through an isolated endpoint authenticated by the node for a protected operation | `17/F8`, `35/S13`, `14/A5`, `18/W3a`, `35/S16` |  |
| 3 | `15/L24` | Public SIWC Responses route and eligibility checks | `15/L23`, `15/L7`, `17/F3` |  |
| 3 | `18/T11` | Worktree use by workflow steps, review, resume and cancellation, qualified guests, and the brokered `seam worktree commit`, built over W1b, W2a and… | `18/T3`, `18/T10`, `17/F3`, `17/F6`, `18/W1b`, `18/W2a`, `18/W2b`, `19/G3` |  |
| 3 | `18/T18` | Durable runtime step choice and insertion under the frozen workflow bounds | `18/T10`, `11/S2`, `17/F3` |  |
| 3 | `19/G5` | Claude stream-JSON probe and headless decoder. | `19/G1`, `19/G4` |  |
| 3 | `19/G7` | Codex TUI and jobs. Use the M2 Codex interrupt and permission-ID evidence | `19/G2`, `19/G6`, `19/G22` |  |
| 3 | `19/G9` | pi TUI and jobs. | `19/G2`, `19/G8` |  |
| 3 | `19/G11` | agy TUI and paused turns… | `19/G2`, `19/G10`, `19/G23` |  |
| 3 | `19/G13` | opencode 2.x and major-version gate… | `19/G12`, `19/G23` |  |
| 3 | `19/G19` | Copilot OAuth App or GitHub App account handoff to the official guest path. | `19/G18`, `15/L17b`, `15/L18`, `17/F3`, `17/F5` |  |
| 3 | `25/X4` | Configuration, profiles, hosts and catalogue conversion. | `25/X3`, `16/C1`, `16/C4`, `18/T2` |  |
| 3 | `25/X5` | Workflow import and archive/board conversion. | `25/X3`, `18/T6`, `18/T9` |  |
| 3 | `28/R2` | The overview screen with "needs you" first (M4) | `28/R1`, `23/V1` |  |
| 3 | `29/MC2b` | Modern server HTTP and stdio on the same endpoints | `29/MC2a`, `29/MC8c`, `17/F3` |  |
| 3 | `29/MC2c` | Optional 2024 HTTP+SSE server, conditional on 05 N9 | `29/MC2a` |  |
| 4 | `18/T14c` | Owned-resource findings, cleanup and external terminal setup compatibility; worktree findings from W1a and W2a join `leftovers`. | `18/T11`, `18/T13`, `18/W2a` |  |
| 4 | `18/T19` | Pause and resume a run with durable attempt state | `18/T18` |  |
| 4 | `18/T20` | Mid-run input through the approval inbox | `18/T18`, `17/F5` |  |
| 4 | `18/T21` | Scoped job-tree and log reads | `18/T8`, `18/T18`, `10/P4`, `17/F3` |  |
| 4 | `18/T27` | Integrate two handoffs on a pinned base in a disposable checkout… | `18/T11`, `33/M4`, `27/K6`, `27/K3`, `18/W1b` |  |
| 4 | `19/G15` | Qualify Codex vendor app-server for stock subscription sign-in and recovery. | `19/G6`, `19/G7`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 4 | `19/G16` | opencode 2.x private server probe and typed hydration. | `19/G13`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 4 | `19/G16c` | opencode headless and original terminal tier evidence. | `19/G13`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 4 | `25/X6` | Publish imports, serialize handoff, verify and compensate. | `25/X4`, `25/X5`, `11/S2`, `11/S2a`, `11/S2b`, `11/S2c`, `11/S2d` |  |
| 4 | `28/R3` | The approval sheet: whole command or diff, Allow / Deny / reply, first valid answer wins (M4) | `28/R2` |  |
| 4 | `28/R4` | Agent pane: items drawn, composer with `/` and `@`, steer, queue, interrupt, drafts (M4) | `28/R2`, `26/U6` |  |
| 4 | `28/R5` | Team tree and task board, read only (M4) | `28/R2` |  |
| 4 | `29/MC3` | Tools and discover from the role manifest, including the board role's `seam_task_*`, `seam_post` and `seam_ask` (`31/B6`) | `29/MC2b`, `19/G3`, `17/F3` |  |
| 4 | `29/MC5` | Serve resources, templates, prompts and completion | `29/MC2b`, `10/P4`, `18/T6`, `17/F3` |  |
| 4 | `29/MC12` | Modern OAuth resource server on loopback with test issuer | `29/MC2b`, `17/F3` |  |
| 5 | `18/T12` | Generate CLI, tool and compatibility dispatch for the installed feature set… | `18/T1`, `18/T2`, `18/T3`, `18/T4`, `18/T5`, `18/T6`, `18/T7`, `18/T8`, `18/T9`, `18/T10`, `18/T11`, `29/MC3`, `13/T8`, `26/U1`, `25/X1` |  |
| 5 | `19/G4a` | Build the outside-lead launcher and legacy read projection, then qualify the installed plugin. | `19/G3`, `19/G4`, `19/G11`, `25/X2`, `29/MC3` |  |
| 5 | `19/G16a` | Structured opencode submit, outcomes, interrupt and exact replies. | `19/G16`, `17/F5` |  |
| 5 | `19/G16d` | Independently qualify the opencode ACP route when used. | `19/G16`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 5 | `28/R5a` | Board, ticket and thread with posting | `31/A3`, `31/A4`, `31/A8`, `28/R3`, `28/R5` |  |
| 5 | `28/R5b` | The one question sheet for every `ask` (a ticket's, an artifact's, a taskless one): options, the recommendation first and its reason | `31/A4`, `14/A12`, `28/R3`, `28/R5` |  |
| 5 | `28/R6` | Notifications while connected; the foreground service for a watched session (M4) | `28/R3` |  |
| 5 | `28/R7` | Lifecycle: killed and restored, rotation, bad network, the back gesture (M4) | `28/R4` |  |
| 5 | `29/MC4` | Keyed retry and unkeyed duplicate guards | `29/MC3`, `11/S2`, `18/T4`, `18/T5` |  |
| 5 | `29/MC5a` | Server subscriptions, progress and logging | `29/MC5` |  |
| 5 | `29/MC12a` | 2025-03-26 origin OAuth compatibility | `29/MC2a`, `29/MC12`, `17/F3` |  |
| 5 | `29/MC13` | Serve configured MCP App resources and text fallbacks | `29/MC3`, `29/MC5`, `17/F3` |  |
| 5 | `29/MC14` | Serve Events discovery and poll | `29/MC5`, `17/F3` |  |
| 5 | `29/MC14c` | Serve Skills extension | `29/MC5`, `18/T14a`, `17/F3` |  |
| 5 | `31/B6` | Expose `seam_task_*`, `seam_post` and `seam_ask` through the board role manifest with scoped work cards and overlap warnings… | `31/A2`, `31/A3`, `31/A4`, `29/MC3`, `19/G3`, `31/A6`, `27/K6` |  |
| 5 | `35/S17` | Expose only separately granted broker operations to guests and inbound MCP seats… | `35/S16`, `19/G3`, `29/MC3`, `17/F8`, `35/S7`, `35/S8`, `35/S9a`, `35/S23`, `35/S25` |  |
| 6 | `18/T14b` | Settings editor compatibility, view actions and Markdown journal. | `18/T12`, `18/T14a` |  |
| 6 | `19/G16b` | opencode reconnect and original TUI arbitration. | `19/G16a` |  |
| 6 | `25/X7a` | Executable routing, seats and callbacks. | `25/X2`, `19/G3`, `19/G4`, `19/G4a` |  |
| 6 | `28/R12` | The artifact card on the phone: title, maker, version, summary, the text fallback and `sent/m`, and opening its questions in the one question sheet… | `28/R5b`, `32/A1b`, `32/A2a` |  |
| 6 | `28/R13` | Handle MCP forms and URL elicitation with native controls, origin warning and foreground recheck | `28/R3`, `28/R5b`, `29/MC9` |  |
| 6 | `29/MC6` | Serve tasks for waits and jobs | `29/MC4`, `29/MC5a`, `18/T8` |  |
| 6 | `29/MC14a` | Events stream and heartbeat | `29/MC14` |  |
| 6 | `31/S3` | Broker explicitly approved Git push and draft PR operations separately from the read-only GitHub link | `31/S1a`, `35/S17`, `17/F5`, `17/F8`, `18/W6` |  |
| 6 | `33/M8` | Map one adopted scope onto one existing workflow run and verify coverage under the frozen bounds | `18/T10`, `18/T18`, `18/T20`, `33/M1`, `33/M5`, `31/A11`, `18/T23`, `18/T12`, `18/T19`, `17/F5`, `10/P6`, `03/X2`, `31/A1` |  |
| 6 | `34/C13` | Enforce passage rights across guest, MCP and task-resource reads | `29/MC5`, `31/B6`, `34/C12`, `34/C10`, `10/P6`, `03/X2` |  |
| 6 | `35/S18` | Phone private-use card, actor and target recheck after unlock, rotation or reconnect | `35/S12`, `28/R3`, `28/R6`, `35/S25` |  |
| 7 | `16/C12` | Ship the granted first-party vault-journal, usage-report and cloud-jobs extensions with a shared view contract… | `16/C8`, `18/T14b`, `23/V5` |  |
| 7 | `19/G24` | Advertise a proven guest tier from stamped versions and degrade on drift | `19/G20`, `19/G22`, `19/G23`, `19/G15`, `19/G16b`, `19/G9`, `19/G11`, `19/G4`, `19/G4a`, `19/G5`, `19/G7` |  |
| 7 | `25/X7b` | Claude Code fixture and pinned live result. | `25/X7a`, `19/G4`, `19/G5` |  |
| 7 | `25/X7c` | Codex fixture and pinned live result. | `25/X7a`, `19/G6`, `19/G7` |  |
| 7 | `25/X7d` | pi fixture and pinned live result. | `25/X7a`, `19/G8`, `19/G9` |  |
| 7 | `25/X7e` | agy fixture and pinned live result. | `25/X7a`, `19/G10`, `19/G11` |  |
| 7 | `25/X7f` | opencode fixture and pinned live result per major. | `25/X7a`, `19/G12`, `19/G13` |  |
| 7 | `29/MC7` | Serve form and URL elicitation, modern round trips and task input | `29/MC6`, `17/F5`, `17/F3` |  |
| 7 | `33/M9` | Check reachability across workflow, ticket, approval and resource waits… | `33/M8`, `31/A5`, `18/T21`, `18/W3a`, `17/F5` |  |
| 7 | `33/M18` | Publish the pair of sealed reviews through a separately approved action and reconcile a lost reply | `18/T19`, `17/F5`, `33/M6`, `02/B11`, `31/S1a`, `31/S3`, `18/T10` |  |
| 7 | `36/Q12` | Privately install and update on a real phone… | `28/R7`, `28/R12` |  |
| 8 | `25/X7g` | Real team lifecycle and workspace exclusion. | `25/X6`, `25/X7b`, `25/X7c`, `25/X7d`, `25/X7e`, `25/X7f` |  |
| 8 | `29/MC5b` | Broker server requests for negotiated roots and sampling | `29/MC5a`, `29/MC7`, `17/F3` |  |
| 8 | `29/MC6a` | Expose the same dynamic run as a standard task | `29/MC6`, `29/MC7`, `18/T18`, `18/T19`, `18/T20` |  |
| 8 | `29/MC6b` | Legacy server-initiated task requests | `29/MC6`, `29/MC7`, `29/MC10a` |  |
| 8 | `29/MC17a` | Seam extension for view and approval projections and wake receipts | `29/MC7`, `29/MC13`, `29/MC14a`, `18/T20`, `27/K13`, `17/F3` |  |
| 8 | `33/M11` | Recover a workflow attempt across claim, lease, command and result boundaries under 18’s existing recovery rules | `31/B4`, `18/T11`, `14/A19`, `33/M9`, `18/T19`, `18/T22` |  |
| 9 | `25/X7h` | Rollback and re-entry. | `25/X7a`, `25/X7g` |  |
| 9 | `29/MC17` | Seam extension for job and dynamic run operations | `29/MC6a`, `18/T19`, `18/T21`, `17/F3` |  |
| 9 | `33/M12` | Invalidate affected observations by producer, output, input and toolchain revision | `33/M11`, `34/C9`, `33/M1` |  |
| 10 | `33/M13` | Adopt a revised goal in a linked successor run after previewing changed work and cost | `33/M12`, `18/T20`, `10/P6`, `03/X2`, `17/F5`, `33/M8` |  |
| 10 | `36/Q28` | Exercise the agent and client performance budgets on real paths including live idle timers | `36/Q25`, `13/T14`, `15/L14`, `16/C13`, `25/X7h` |  |
| 11 | `33/M14` | Check the actual integration result and record one outcome with residual work and authenticated next actions | `33/M12`, `33/M6`, `18/T23`, `18/T27`, `18/T21`, `31/A11`, `33/M13`, `33/M8`, `18/T12`, `23/V4`, `31/A7`, `18/T8`, `13/T13a`, `26/U7` |  |
| 12 | `29/MC18` | Exercise both MCP roles, outside lead and one run across reconnect… | `29/MC17`, `29/MC8e`, `29/MC7`, `19/G4a`, `31/B6`, `35/S17`, `33/M8`, `25/X1`, `34/C13`, `33/M14`, `29/MC6a`, `18/T8` |  |
| 12 | `31/S2` | Run 06 as repository workflow data on the generic runner… | `18/T9`, `18/T10`, `27/K4`, `31/S1a`, `31/S1b`, `02/S2`, `33/M14`, `33/M18`, `18/W6`, `02/B11`, `18/W2c`, `33/M6` |  |
| 12 | `33/M20` | Show pending checks and revision-bound decisions on the phone | `33/M14`, `28/R5a`, `28/R5b` |  |
| 12 | `33/M29` | Recover a lost lead from the run ID under a new epoch with no inherited approvals | `33/M11`, `18/T7`, `33/M14`, `18/T19`, `10/P6`, `03/X2` |  |
| 13 | `03/X10` | Exercise the contributor guide on one complete ticket under 06 | `03/X3`, `31/S2`, `36/Q4` |  |
| 13 | `17/F11a` | Repeat F11's independent adversarial review with full network rules, then fix or record accepted findings | `17/F11`, `17/F8`, `35/S17`, `19/G4`, `29/MC12`, `29/MC18`, `35/S24`, `35/S25` |  |
| 13 | `28/R8` | Usability pass with the owner on their phone (M4, end of the two weeks) | `28/R2`, `28/R3`, `28/R4`, `28/R5`, `28/R5a`, `28/R5b`, `28/R6`, `28/R7`, `28/R12`, `35/S18`, `28/R13`, `33/M14`, `31/S2`, `25/X7h`, `33/M20` |  |
| 13 | `36/Q11` | Repeat role, vendor and MCP checks on version changes with independent evidence | `19/G24`, `29/MC18`, `03/X7`, `35/S17`, `36/Q10`, `18/T25`, `33/M5` |  |
| 14 | `25/X7` | Sign the M4 local rehearsal from its cases below and the roadmap exit evidence | `25/X7a`, `25/X7b`, `25/X7c`, `25/X7d`, `25/X7e`, `25/X7f`, `25/X7g`, `25/X7h`, `18/T1`, `18/T2`, `18/T3`, `18/T4`, `18/T5`, `18/T6`, `18/T7`, `18/T8`, `18/T9`, `18/T10`, `18/T11`, `18/T12`, `18/T13`, `18/T14a`, `18/T14b`, `18/T14c`, `18/T18`, `18/T19`, `18/T20`, `18/T21`, `19/G1`, `19/G2`, `19/G3`, `19/G4`, `19/G4a`, `19/G5`, `19/G6`, `19/G7`, `19/G8`, `19/G9`, `19/G10`, `19/G11`, `19/G12`, `19/G13`, `19/G15`, `19/G16`, `19/G16a`, `19/G16b`, `19/G16c`, `28/R8`, `19/G24`, `29/MC18`, `36/Q11`, `36/Q12`, `36/Q13`, `33/M29`, `17/F11a`, `16/C19`, `03/X10`, `33/M8` |  |

### M5a · Mesh: direct links between known peers · 11 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `20/N1` | Extend N1a's device identity and protected state to a mesh home and its lock | `20/N1a` |  |
| 1 | `29/MC12b` | Paired device TLS forward to loopback MCP | `29/MC12a`, `10/P5a`, `17/F3` |  |
| 1 | `36/Q14` | Owner-held distribution key, signed manifests, rollback floor and rotation drill | `36/Q4`, `02/B2` |  |
| 2 | `20/N2` | Extend N2a's local one-node grants to signed mesh membership, static peers and peer stream expiry under one authority writer | `20/N1`, `20/N2a` |  |
| 2 | `36/Q15a` | Build `cargo xtask dist` for Linux… | `02/B5`, `36/Q4`, `36/Q14`, `03/X2` |  |
| 3 | `20/N3` | Direct QUIC, hello, stable link IDs and duplicate-dial tie-break | `20/N2`, `10/P4`, `20/N0` |  |
| 3 | `36/Q15` | Independently rebuild and verify the Linux packages, signed inventory and reproducibility claim | `36/Q13`, `36/Q14`, `36/Q15a` |  |
| 4 | `10/P9` | Check compatibility in both directions from the first signed pair of client and node builds | `36/Q15`, `12/M14` |  |
| 4 | `20/N4` | Cursor resubscription and in-flight reconciliation over M5a direct links | `20/N3` |  |
| 4 | `36/Q27` | Update Linux and WSL without mesh from a verified local artifact, preserving live holders and compatible rollback | `36/Q13`, `36/Q15`, `11/S13` |  |
| 5 | `10/P8a` | Direct binding of pane and agent subscriptions for static peers | `20/N4`, `10/P5a`, `11/S21`, `13/T17` |  |

### M5b · Mesh: members, relay, services · 20 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `20/N5` | Extend N5a's pair/join code and three-word confirmation to mesh membership | `20/N2`, `20/N5a`, `22/D5` |  |
| 1 | `20/N6` | Create `seam-coord` and its README… | `20/N2` |  |
| 1 | `20/N10` | Journal-backed outbox/inbox, unsettled-key retention and receipts | `20/N4`, `18/T4` |  |
| 1 | `20/N15` | Staged signed `seam node update` and safe reconnect, after the signing-key decision in 05 O10 | `20/N4`, `11/S6`, `36/Q15`, `11/S13`, `36/Q27`, `10/P9` |  |
| 1 | `29/MC12c` | Opt-in HTTPS resource endpoint for unpaired hosts, conditional on 05 N11 | `29/MC12a`, `29/MC12b`, `17/F3` |  |
| 2 | `20/N7` | Snapshot, revisioned deltas, bounded coordinator resume | `20/N6` |  |
| 2 | `20/N8` | TCP/TLS relay identity, bounded routing and quotas | `20/N0`, `20/N2`, `20/N6` |  |
| 2 | `29/MC14b` | Events webhook delivery | `29/MC14`, `29/MC12c`, `17/F3`, `17/F8` |  |
| 2 | `29/MC16b` | Consume signed Events webhooks | `29/MC16`, `29/MC12c`, `17/F3` |  |
| 3 | `20/N9` | Peer-secure relay adapter, stream fallback and path switch | `20/N4`, `20/N8` |  |
| 4 | `10/P8` | Extend P8a’s direct QUIC stream binding with the relayed stream fallback from area 20 (`20/N9`) and request forwarding with signed delegations | `10/P4`, `10/P5a`, `20/N3`, `20/N9`, `10/P8a` |  |
| 4 | `20/N11` | Named ports, `seam port expose`, `seam port connect`, policy and close semantics | `20/N9` |  |
| 4 | `20/N14` | Network diagnostics and mixed-version suite | `20/N7`, `20/N9`, `22/D5` |  |
| 4 | `20/N17` | The fifth pairing grant, artifacts, for a PC that can run the `seam` program but should only see and answer artifacts (32; M5b, 3 days) | `20/N5`, `20/N8`, `20/N9`, `32/A1b`, `32/A2a`, `32/A3a`, `32/A3b`, `32/A3c` |  |
| 5 | `20/N18` | Route and recheck remote object addresses | `10/P8`, `20/N10`, `17/F8` |  |
| 5 | `20/N19` | Bring up and recover the coordinator and relay | `20/N7`, `20/N9`, `20/N14` |  |
| 5 | `29/MC12d` | Mesh named port to loopback MCP | `29/MC12b`, `20/N11`, `17/F3` |  |
| 5 | `32/A5` | Shares and the node endpoint on loopback or a Unix socket, behind the operator's proxy | `32/A1b`, `32/A3b`, `20/N1`, `20/N17`, `17/F5`, `35/S15` |  |
| 6 | `12/M18` | Mix local and remote pane subscriptions in one layout | `20/N18`, `12/M10`, `13/T6` |  |
| 6 | `23/V12` | Aggregate remote attention and route answers to the owning node | `20/N18`, `23/V3`, `14/A12` |  |

### M5c · Mesh: paths across translated networks · 2 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `20/N12` | Probe codec and candidate/STUN collection | `20/N0`, `20/N3` |  |
| 2 | `20/N13` | Reciprocal hole punching, path selection and refresh | `20/N9`, `20/N12` |  |

### M5 · Mesh: everything due by its end · 39 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `18/T15a` | Route remote-team and peer worker operations with deduplicated outbox | `18/T4`, `18/T13`, `20/N4`, `20/N10`, `20/N18`, `31/A1` |  |
| 1 | `18/T17a` | Qualify Codex Cloud threads: CLI version, branch/base, recoverable artefact and unknown outcome. | `18/T8`, `18/T11`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 1 | `18/T17b` | Qualify Claude cloud PTY launch, session URL and pushed result branch. | `18/T8`, `18/T11`, `17/F3`, `17/F6`, `17/F7`, `17/F8` |  |
| 1 | `21/S1` | Create `seam-ssh` and its README… | `10/P2`, `10/P5` |  |
| 1 | `23/V9` | Nodes and links view | `20/N14` |  |
| 1 | `27/K10` | Attachments over the mesh: pull by hash, resume, git bundles (also for worktree hand-over with 18/T15c), per-link limits (M5) | `27/K1`, `20/N10` |  |
| 1 | `28/R9` | Mesh membership on the phone (M5) | `28/R1`, `20/N9` |  |
| 2 | `13/T11` | Views as text: extend `26/U10`'s local overview across nodes (`23/V4` and `23/V9`, "needs you" on top, filter, actions, a live `Thumbnail` preview)… | `13/T4`, `23/V4`, `23/V9`, `17/F5`, `18/T6`, `12/M10`, `26/U10` |  |
| 2 | `18/W4` | Cross-node worktree inventory and locally rechecked cleanup with receipts… | `18/W1a`, `18/W2a`, `18/W5`, `18/T15a`, `20/N4`, `31/A1` |  |
| 2 | `21/S2` | Host profile and single effective host-key trust source | `21/S1`, `11/S2`, `11/S1` |  |
| 2 | `21/S8` | Connection/session/forward objects and subscriptions | `21/S1`, `10/P4`, `11/S1` |  |
| 2 | `26/U8b` | Add the other-node mention resolver over the nodes view | `26/U8`, `23/V9` |  |
| 2 | `28/R11` | Push when the app is closed (moved from M8): decide the route (a server of ours to Google's, or an open alternative) and build the coordinator's side | `28/R6`, `28/R9`, `20/N6`, `20/N7` |  |
| 2 | `31/B8a` | Replicas: a member node keeps a read replica by subscription, with its age | `31/A1`, `31/A3`, `18/T15a`, `20/N4` |  |
| 3 | `21/S3` | Plain-sshd PTY, resize, lifecycle and reconnect reporting through system SSH | `21/S1`, `21/S2`, `12/M7` |  |
| 3 | `21/S4` | Remote OS/architecture probe and artifact selection | `21/S2` |  |
| 3 | `28/R11b` | The app's side of push, register, show a notification with the app closed, open the question sheet at that question | `28/R11`, `28/R5b`, `23/V12` |  |
| 3 | `31/B8b` | Remote writes: `pending` and `conflict` | `31/B8a`, `27/K10` |  |
| 4 | `18/T15d` | Fork a scoped committed thread prefix remotely over the attachment channel with an explicit byte budget | `18/T15a`, `27/K10`, `14/A1`, `34/C9`, `31/B8b`, `30/H8`, `35/S15` |  |
| 4 | `21/S5` | Verified transfer, staging, digest check and locked atomic publish | `21/S4`, `36/Q15`, `10/P9` |  |
| 4 | `21/S9` | Define the SSH adapter interface and evaluate the maintained wire-layer library for the owner’s O6 decision while system SSH remains available | `21/S2`, `21/S3`, `02/B2` |  |
| 4 | `31/B9a` | A home that sleeps | `31/B8b` |  |
| 5 | `21/S6` | Start the remote `seam node` and persist resumable bootstrap state | `21/S5`, `11/S1` |  |
| 5 | `31/B9b` | `seam board move --to <node>`: fence, ship records and blobs, new incarnation, redirect | `31/B9a` |  |
| 6 | `18/T15b` | SSH-only host operations, install-version inventory and setup checks. | `18/T15a`, `21/S3`, `21/S6` |  |
| 6 | `21/S7` | Pairing challenge and authenticated mesh handoff over direct or relayed paths | `21/S6`, `20/N2`, `20/N5`, `20/N3`, `20/N9` |  |
| 6 | `31/B9c` | Promoting a replica with the home epoch fence | `31/B9b`, `20/N18` |  |
| 6 | `34/C15` | Authorize every remote refill at home and reconcile corrections with active workers across a home move | `31/B9b`, `18/T15d`, `14/A9`, `33/M12` |  |
| 7 | `13/T15` | Build the M5 connect view for `26/U12`, with link state beside the node name in the tab bar, known machines, the add-machine checklist and pairing… | `13/T8`, `13/T12`, `20/N5`, `20/N14`, `21/S3`, `21/S7` |  |
| 7 | `18/T15c` | Project and artifact transfers, host sync and drift | `18/T15b`, `27/K10`, `35/S15` |  |
| 7 | `35/S19` | Execute on the named custodian and recheck live authority on every retry or promotion… | `35/S14`, `20/N10`, `18/T15a`, `31/B8b`, `31/B9c`, `23/V12`, `35/S24`, `18/T15b`, `21/S3`, `21/S7`, `21/S8`, `21/S6` |  |
| 8 | `19/G14` | Guests on remote machines with a Seam node. | `19/G3`, `19/G4`, `19/G4a`, `19/G5`, `19/G6`, `19/G7`, `19/G8`, `19/G9`, `19/G10`, `19/G11`, `19/G12`, `19/G13`, `18/T15a`, `18/T15b`, `18/T15c`, `20/N9`, `21/S8` |  |
| 8 | `26/U12` | The connect view and the commands behind it: `seam @node`, `node add`, `pair`/`join`, `ssh`, link state, errors with fixes, `doctor net` | `13/T15`, `20/N5`, `20/N14`, `21/S7` |  |
| 8 | `31/B10` | Reserve a remote task claim at home and confirm an exclusive worktree lease at the intended base | `31/B4`, `31/B8b`, `18/T15c`, `18/W4`, `27/K10`, `31/B9c` |  |
| 9 | `26/U16d` | M5 remote usability pass, using U16's procedure | `26/U16`, `26/U8b`, `26/U12`, `13/T11` |  |
| 9 | `27/K14` | Transfer an authorized review bundle with a requester pin and run the blind review on another host | `27/K4`, `27/K10`, `18/W2c`, `31/B10`, `33/M6`, `18/W4` |  |
| 9 | `33/M23` | Reconcile late results and unknown spend for cloud and guest attempts by handle | `18/T17a`, `18/T17b`, `19/G14`, `31/B10`, `15/L27` |  |
| 10 | `33/M22` | Recheck remote evidence against host, producer, current claim and selected inputs… | `27/K10`, `34/C15`, `33/M14`, `31/B10`, `27/K14`, `33/M11`, `35/S19` |  |
| 11 | `36/Q16` | Qualify a three-host team with relay loss, promotion and a phone decision using system SSH | `33/M22`, `33/M23`, `23/V12`, `28/R11b`, `31/B9c`, `35/S19`, `20/N15`, `21/S7`, `20/N19`, `32/A5`, `29/MC12d`, `26/U16d`, `20/N13`, `27/K14`, `31/B10`, `34/C15`, `12/M18` |  |

### M6 · Desktop app (Windows) · 47 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `22/D2a` | Terminal view, drawing: glyph atlas, cells, cursor, wide and combining characters, colour, rate control | `22/D0`, `12/M10`, `22/D5` |  |
| 1 | `22/D3a` | Agent view: block renderer, markdown, code highlight, diff, images, folds, selection across blocks | `22/D0`, `14/A9`, `22/D5` |  |
| 1 | `22/D9` | Mesh connection, node list, network map, the connect view | `20/N4`, `20/N8`, `20/N9`, `20/N14`, `26/U12` |  |
| 1 | `29/MC15a` | Conditional browser host page and scoped loopback bridge, subject to 05 N13 | `29/MC15`, `17/F3` |  |
| 1 | `30/H21` | Rule schema and first-open discovery | `16/C1`, `16/C2`, `16/C3`, `26/U1`, `17/F3`, `17/F6` |  |
| 1 | `30/H35` | Node action handler table from the shared registry | `26/U1`, `17/F3`, `17/F5` |  |
| 1 | `32/A7` | Support the owner’s multi-file page with relative assets under a bounded, versioned manifest | `32/A3b`, `32/A3d`, `35/S15` |  |
| 1 | `37/E1` | Expose board context, overlap, range mentions, diff decisions and undo over the Rust `seam ide` stdio JSON-RPC bridge with generated schemas | `13/T1`, `23/V1`, `23/V3`, `27/K6`, `30/H6`, `31/A6`, `17/F5`, `10/P6`, `03/X2`, `16/C2`, `26/U8`, `23/V4`, `27/K2`, `11/S21`, `03/X3`, `26/U1`, `23/V2`, `11/S4`, `35/S4`, `35/S11`, `35/S12` |  |
| 2 | `22/D2b` | Terminal view, input: keys, mouse, selection, copy and paste, scrollback by range | `22/D2a` |  |
| 2 | `22/D3b` | Composer: real text field, input methods, `/` and `@` menus, attachments with upload, drafts | `22/D3a`, `26/U6`, `26/U7`, `26/U8` |  |
| 2 | `28/R10` | Terminal panes with a key bar; the pane wall (M6, shared with the desktop) | `28/R4`, `22/D2a` |  |
| 2 | `29/MC15e` | Conditional browser App handshake and calls | `29/MC15a`, `17/F3`, `17/F5` |  |
| 2 | `30/H21a` | Rule enable and user-level scoped exceptions | `30/H21`, `30/H35`, `17/F3`, `17/F5`, `17/F6` |  |
| 2 | `37/E2` | Offer Seam diagnostics, CodeLens and commands through `seam ide --lsp` alongside the user’s language server | `37/E1`, `31/A11`, `33/M12`, `03/X3` |  |
| 3 | `22/D4a` | Shell: windows, tabs, docking with drop zones, zoom, sidebar and side panel | `22/D2b`, `22/D3b` |  |
| 3 | `30/H21b` | Self-wake in the native pane tool | `30/H21a`, `14/A5`, `18/T5`, `17/F3` |  |
| 3 | `30/H22` | Durable cursor and firing job admission | `30/H21a`, `11/S2b`, `11/S3`, `18/T8`, `17/F3`, `17/F6` |  |
| 4 | `22/D4b` | The menu, settings form, key presets | `22/D4a`, `26/U1`, `26/U13` |  |
| 4 | `22/D6` | Views: inbox, team tree, task board, mail, jobs, usage | `22/D4a`, `23/V4` |  |
| 4 | `22/D8` | Notifications; drag and drop upload | `22/D4a`, `22/D3b` |  |
| 4 | `26/U14` | Desktop: sidebar, side panel, the same menu, composer, mouse table and connect flow | `22/D4a`, `26/U1`, `26/U2`, `26/U3`, `26/U4`, `26/U4a`, `26/U5`, `26/U6`, `26/U7`, `26/U8`, `26/U8a`, `26/U8b`, `26/U9`, `26/U10`, `26/U11`, `26/U12`, `26/U13`, `26/U15`, `22/D3b` |  |
| 4 | `30/H23` | End-to-end cause, caps, spending and dry run | `30/H22`, `27/K13`, `17/F9` |  |
| 4 | `30/H26` | Verified exit and bounded pane match events | `30/H22`, `12/M11`, `12/M12`, `23/V7` |  |
| 5 | `22/D7` | Pane wall and the diff view | `22/D2a`, `22/D6` |  |
| 5 | `22/D10` | After the release-signing decision in 05 O10, package the Windows installer and signed updater with rollback through the release verifier | `22/D4b`, `36/Q15` |  |
| 5 | `22/D11` | Accessibility: keyboard reaches everything; a screen reader reads the transcript, the inbox and the menus; contrast in both themes | `22/D6` |  |
| 5 | `22/D13` | Artifacts: the card, the question panel in the app, *Open* showing the page in the separate browser; the desktop as the Windows "any PC" client… | `22/D5`, `22/D6`, `32/A3a`, `32/A3b`, `32/A3c`, `20/N17` |  |
| 5 | `22/D-b1` | Desktop board and ticket panels | `31/A7`, `31/A8`, `22/D6`, `22/D8` |  |
| 5 | `27/K8a` | Desktop attachment chips, previews and actions, including drop-to-send | `27/K8`, `22/D8` |  |
| 5 | `29/MC15b` | Desktop App availability and text result | `29/MC15`, `22/D6` |  |
| 5 | `29/MC15c` | Desktop form and URL elicitation | `29/MC9`, `22/D6` |  |
| 5 | `30/H24` | Typed notices, mail, scoped wake and inbox suggestion | `30/H21b`, `30/H23`, `30/H26`, `18/T5`, `23/V8`, `17/F3` |  |
| 5 | `30/H27` | Approval deadline subscriptions and scheduled time slots | `30/H23`, `17/F5` |  |
| 5 | `30/H28` | Scoped filesystem notifications | `30/H23`, `16/C3`, `17/F3`, `17/F6` |  |
| 5 | `35/S20` | Desktop approval, revocation and one decision across three devices | `35/S18`, `35/S19`, `22/D6`, `28/R11`, `28/R11b`, `35/S25` |  |
| 6 | `22/D-b2` | Desktop thread panel; drag and drop of cards between columns | `22/D-b1` |  |
| 6 | `29/MC15d` | Measure what text-only App use leaves out for N13 | `29/MC15b` |  |
| 6 | `30/H25` | Spawn with permitted trigger evidence | `30/H24`, `30/H26`, `27/K2`, `17/F3`, `17/F6`, `17/F7`, `33/M8`, `30/H23` |  |
| 6 | `30/H25a` | Brokered command action from eligible triggers | `30/H24`, `30/H26`, `14/A5`, `17/F3`, `17/F5`, `17/F6`, `17/F7` |  |
| 6 | `36/Q26` | Qualify the signed Windows and Android packages against the dependency and target inventory | `36/Q15`, `22/D10`, `36/Q12` |  |
| 7 | `22/D14` | Test nonempty extension, task, evidence and link health views against a live node | `16/C12`, `22/D6`, `22/D-b2`, `33/M14`, `22/D9`, `22/D10`, `31/A11` |  |
| 7 | `30/H29` | Rule list, status and receipts in the overview | `30/H24`, `30/H25`, `30/H25a`, `30/H27`, `30/H28`, `26/U14` |  |
| 7 | `36/Q18` | Rehearse recovery from incidents with the shipped operator guide and an allow-listed support bundle | `11/S8a`, `36/Q16`, `36/Q13`, `36/Q26` |  |
| 8 | `33/M24` | Desktop evidence, cancellation and pivot controls | `22/D14`, `33/M13`, `33/M20` |  |
| 9 | `22/D12` | Usability pass with the owner and a newcomer (feeds `26/U16e`) | `22/D9`, `22/D10`, `22/D11`, `22/D13`, `22/D14`, `35/S20`, `29/MC15c`, `33/M14`, `33/M24` |  |
| 10 | `28/R8a` | Phone and desktop together: repeat the cross-device day on the released desktop surface | `28/R8`, `22/D12`, `22/D-b2` |  |
| 11 | `26/U16e` | Run the M6 desktop usability pass under U16 and compare the terminal, desktop and phone on one task | `26/U16`, `26/U14`, `22/D12`, `28/R8a`, `36/Q16`, `30/H29`, `36/Q26`, `11/S8a` |  |

### M7 · ssh, ours, and the release decision · 30 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `21/S10` | Client transport/auth adapter for selected wire option | `21/S9` |  |
| 1 | `21/S11` | SSH server listener, principal mapping and auth | `21/S9`, `17/F3` |  |
| 1 | `21/S16` | SSH recording, retention and failure policy | `21/S8`, `12/M13` |  |
| 1 | `30/H16` | Materialise a manifest through the Git worktree lease | `18/T11`, `17/F3`, `17/F6`, `17/F7` |  |
| 1 | `30/H34` | Spike Git checkpoint diff-and-pin cost after a build | `30/H1`, `18/T11`, `17/F3`, `17/F6`, `17/F7` |  |
| 1 | `33/M26` | Reduce a failed run to a reproducible offline regression proposal for a human reviewer | `33/M11`, `36/Q2`, `11/S8a` |  |
| 2 | `21/S12` | Server session, scoped renderer child, PTY, exit and attach channels | `21/S11`, `12/M7`, `13/T13a`, `11/S13` |  |
| 2 | `21/S13` | Local/remote TCP forwarding and policy | `21/S10`, `21/S11`, `20/N0` |  |
| 2 | `21/S14` | SFTP v3 core parser and safe file operations | `21/S11`, `35/S4` |  |
| 2 | `30/H11` | Git turn checkpoints and coarse reverse diff | `30/H5`, `30/H33`, `30/H34`, `18/T11`, `27/K6`, `17/F3`, `17/F6`, `17/F7` |  |
| 2 | `30/H16a` | Bounded private copy of the verified Git manifest | `30/H34`, `17/F3`, `17/F6` |  |
| 2 | `36/Q21` | Run a support drill using the original failed input… | `36/Q11`, `11/S8a`, `36/Q16`, `33/M26`, `36/Q18` |  |
| 3 | `13/T13b` | Run the ordinary headless terminal client as the SSH session program… | `13/T12`, `13/T13a`, `21/S12`, `11/S13` |  |
| 3 | `21/S15a` | SFTP extensions and `scp` | `21/S14`, `35/S4` |  |
| 3 | `21/S15b` | Git and rsync command policy and integration | `21/S12`, `21/S14`, `35/S4` |  |
| 3 | `30/H13` | Fork a verified item or boundary into a new workspace | `30/H11`, `30/H16`, `30/H16a`, `14/A1`, `16/C2`, `18/T3`, `17/F3`, `17/F6` |  |
| 4 | `13/T15a` | Extend the connect view with the stock-SSH instructions and key enrollment for Seam's built-in SSH server | `13/T15`, `13/T13b`, `21/S11` |  |
| 4 | `21/S17` | SSH conformance, fuzz and security gates | `21/S10`, `21/S11`, `21/S12`, `21/S13`, `21/S14`, `21/S15a`, `21/S15b`, `21/S16`, `13/T13b`, `20/N18`, `35/S19` |  |
| 4 | `30/H15` | Admit and recover speculative groups using existing workflow and swarm | `30/H13`, `18/T8`, `18/T18`, `17/F3`, `17/F6`, `17/F7`, `17/F8`, `17/F9` |  |
| 5 | `19/G14a` | Qualify guests on SSH-only hosts with the integrated SSH path | `19/G14`, `21/S17` |  |
| 5 | `30/H17` | Test judge with pinned command and success paths | `30/H15`, `14/A5`, `17/F3`, `17/F6`, `17/F7`, `33/M5`, `33/M12` |  |
| 6 | `25/X8` | Peer/cloud qualification and retirement audit | `25/X7`, `18/T15a`, `18/T15b`, `18/T15c`, `18/T17a`, `18/T17b`, `19/G14`, `19/G14a`, `20/N9`, `21/S17`, `33/M23`, `28/R8a` |  |
| 6 | `33/M25` | Replay an approved counterexample across speculative candidates and the joined tree | `30/H17`, `33/M14` |  |
| 6 | `34/C16` | Limit historical forks and speculative judges to then-visible evidence and current permissions | `30/H13`, `30/H17`, `34/C15` |  |
| 6 | `35/S21` | Independent end-to-end disclosure audit with a known failing sink | `35/S20`, `21/S17`, `30/H17`, `35/S24`, `11/S8`, `29/MC5a`, `29/MC8g`, `15/L12`, `11/S8a`, `21/S14`, `21/S16`, `30/H11`, `31/B7`, `34/C11`, `36/Q13`, `30/H15`, `35/S14`, `37/E1`, `37/E2`, `36/Q1`, `35/S25` |  |
| 7 | `30/H18` | Read-only model judgment and one durable decision | `30/H17`, `27/K4`, `17/F3`, `17/F6`, `17/F7`, `17/F9`, `33/M25`, `34/C16` |  |
| 7 | `36/Q19` | Independent security review and key-loss drill across the actual trust boundary | `35/S21`, `17/F11a`, `36/Q16`, `21/S9`, `11/S8a`, `36/Q26` |  |
| 8 | `30/H19` | Winner hand-over and loser lifecycle | `30/H18`, `27/K2`, `27/K4`, `17/F3`, `17/F6`, `17/F7` |  |
| 9 | `30/H20` | Side-by-side comparisons and human choice | `30/H18`, `30/H19`, `26/U10` |  |
| 10 | `36/Q20` | Make the single version 1 decision after an independent clean installation, live work and recovery on all advertised platforms | `10/P9`, `25/X8`, `26/U16e`, `36/Q19`, `36/Q11`, `30/H20`, `36/Q21`, `03/X10`, `36/Q10`, `36/Q26`, `36/Q27`, `36/Q28`, `34/C16`, `33/M25`, `37/E2`, `13/T15a`, `32/A7`, `36/Q16`, `36/Q8`, `26/U16a` |  |

### M8 · Depth (after version 1) · 37 packages

| Step | Package | What | Needs | State |
|---|---|---|---|---|
| 1 | `13/T18` | Exercise the editor bridge across a real worktree handoff and return to a finding | `13/T17`, `33/M14`, `37/E2`, `37/E1` |  |
| 1 | `14/A20` | Compare bounded call composition with direct tools under the same grants | `14/A17`, `17/F8`, `29/MC8e` |  |
| 1 | `15/L21` | Conditional Bedrock Converse wire, tool and usage mapping | `15/L13`, `15/L16` |  |
| 1 | `17/F14` | Per-principal mesh egress rules | `17/F8`, `20/N18`, `20/N11` |  |
| 1 | `18/T28` | Reserve hard sublimits before remote use and reconcile late actuals exactly once | `15/L27`, `20/N10`, `31/B10` |  |
| 1 | `19/G17` | Optional read-only opencode-compatible API probe for one pinned SDK client. | `19/G16b`, `10/P4`, `17/F3` |  |
| 1 | `21/S18` | Check O6 triggers on the actual SSH workload and maintainership | `21/S17` |  |
| 1 | `23/V10` | Session and team timeline (M8), sparse retained projection checkpoints, causal merge across nodes | `23/V7`, `10/P8`, `11/S5`, `30/H8` |  |
| 1 | `24/W1` | `seam-sys` on Windows: `LocalEndpoint` with scoped tokens, paths, `Service` | `24/W0`, `22/D5` |  |
| 1 | `27/K12` | Evaluate rooms after version 1 against measured gaps in ticket threads | `27/K2`, `31/A3`, `27/K13` |  |
| 1 | `28/R11a` | Attachments from the phone: a photo, a file, a share from another app | `28/R4`, `27/K8` |  |
| 1 | `30/H12` | Spike possible staged shell contract, after version 1 | `30/H11`, `14/A5`, `17/F3`, `17/F6`, `17/F7` |  |
| 1 | `30/H14` | Spike optional copy-on-write on Linux and WSL2, after version 1 | `30/H16a`, `17/F3`, `17/F6`, `17/F7` |  |
| 1 | `30/H30a` | Desktop undo and native thread history controls | `30/H6`, `30/H8`, `26/U14` |  |
| 1 | `30/H30b` | Desktop candidate comparison | `30/H20`, `26/U14` |  |
| 1 | `33/M30` | Coordinate two independently authorized changes on separate repositories and homes | `33/M22`, `31/B9c`, `31/S3`, `36/Q16`, `31/S1a`, `18/W6`, `17/F5` |  |
| 1 | `34/C17` | Compare lexical, vector and hybrid retrieval offline under identical rights and resource limits | `34/C8`, `34/C12`, `34/C10` |  |
| 1 | `34/C18` | Publish a redacted lesson to a named second project by fresh human decision | `34/C7`, `34/C12`, `34/C15`, `17/F5` |  |
| 1 | `37/E3` | Gate the VS Code and VSCodium launcher on the owner’s language decision… | `37/E2` |  |
| 2 | `18/T16` | M8 idle native move with effect fencing | `18/T11`, `18/T15a`, `18/T15c`, `34/C15`, `35/S19`, `18/T28` |  |
| 2 | `18/T29` | Measure placement within an approved host set and refuse stale capacity | `18/T28`, `17/F14`, `18/T13` |  |
| 2 | `20/N22` | Test whether a named IP-only workload needs additional transport | `17/F14`, `20/N13` |  |
| 2 | `23/V11` | Search index and fan-out, filtered by what the asker may see (M8); digest (M8) | `23/V10` |  |
| 2 | `24/W2` | `Pty` on ConPTY with resize and exit; the bench traces through a real pseudoconsole | `24/W1`, `12/M7` |  |
| 2 | `24/W3` | `ProcessTree` on job objects: creation inside the job, limits, usage, kill tree | `24/W1` |  |
| 2 | `24/W7` | Terminal client input on the Windows console | `24/W1`, `13/T3` |  |
| 2 | `30/H32` | Qualify an optional copy-on-write backend | `30/H14`, `30/H16a`, `17/F3`, `17/F6`, `17/F7` |  |
| 3 | `24/W4` | Windows sandbox spike for file, process and network policy without elevation and after one-time elevated setup… | `24/W3`, `24/W11`, `17/F1`, `17/F6` |  |
| 3 | `24/W5` | Holder for pseudoconsoles as sole reader | `24/W2`, `11/S12` |  |
| 4 | `24/W13` | Implement qualified Windows file and process confinement | `24/W4`, `24/W3`, `35/S6` |  |
| 5 | `24/W14` | Windows private use and network confinement | `24/W13`, `17/F8`, `35/S13` |  |
| 6 | `24/W6` | Shell tool and command blocks on PowerShell… | `24/W2`, `24/W4`, `24/W14` |  |
| 6 | `24/W8` | Guests with Windows builds, adapters checked | `24/W2`, `19/G4`, `19/G7`, `19/G9`, `19/G11`, `19/G12`, `19/G13`, `24/W14`, `19/G24` |  |
| 7 | `24/W9` | Desktop app shows local panes of a Windows node… | `24/W5`, `24/W6`, `22/D10` |  |
| 8 | `24/W10` | `seam doctor` for Windows; docs | `24/W0`, `24/W1`, `24/W2`, `24/W3`, `24/W4`, `24/W5`, `24/W6`, `24/W7`, `24/W8`, `24/W9`, `11/S8` |  |
| 9 | `24/W15` | Publish macOS feasibility, blockers and qualification boundary | `24/W10` |  |
| 10 | `36/Q22` | Qualify the installed Windows node and each enabled post-v1 platform and depth option with a scheduled package | `36/Q20`, `36/Q21`, `24/W15`, `18/T29`, `18/T16`, `13/T18`, `14/A20`, `20/N22`, `21/S18`, `30/H30a`, `30/H30b`, `28/R11a`, `30/H32`, `30/H12`, `24/W10`, `23/V11`, `34/C17`, `34/C18`, `33/M30`, `37/E3`, `15/L21`, `19/G17`, `27/K12` |  |
