# Where the build stands on 2026-12-14

The lead's ledger for the completion plan: every work package the plan set names, and its state on GitHub. Made from the package tables of `plans/areas/*.md` and `plans/03-documentation.md`, the milestone sections of `plans/04-roadmap.md`, and the issues and pull requests of `collisionengineers/seam` as they were on 2026-12-14. `main` is at `a951109`.

## In short

- **Seam is early in M0.** Nothing a person can use exists. Six packages are merged and eight are in review (five and eight of the 467 rows below; the workspace skeleton has no row). No package of M1 or later has an issue.
- **The plan set names 467 packages** in 25 areas (the table below; a package is a row of any table with the columns Crates and Needs, as `02/S2` defines it). An issue or a pull request exists for 33 of them, all in M0; the other 434 have never been opened.
- **Review is where the build is stuck, not authoring.** All nine open pull requests were last touched on 2026-12-07. Eight have both reviews; one of them has passed the final review and is not merged; three conflict with `main`.
- **No gate is passed.** G1 (commit) is `11/S2d`, issue #21, not started; it needs `11/S2a` (in review, conflicting) and `11/S2c` (not started). G2 (link) is issue #37, not started. G3 (confinement) is M2.
- **The roadmap does not place every package.** 116 of the 467 are not named in any milestone section, by ID or by a range; the roadmap names their area as a whole ("`12`", "`15`") or not at all. Their milestone below is the area's, marked `~`. A plan "to completion" has to place each one.

## The code

| Crate | Lines of Rust | Holds |
|---|---|---|
| `seam-base` | 876 | base types (`10/P1`) |
| `seam-proto` | 3,207 | protocol types (`10/P1`); framing is in PR #58 |
| `seam-store` | 2,375 | journal format, committer (`11/S2`), idempotency keys (`11/S2b`) |
| `seam-safety` | 2,404 | the capability set (`17/F1`) |
| `seam-vt` | 1,896 | the grid (`12/M1`); the parser is in PR #82 |
| `xtask` | — | `doctor`, `setup`, `check` (issue #1) |

Not yet created: `seam-sys`, `seam-node`, `seam-mux`, `seam-client`, `seam-tui`, `seam-agent`, `seam-tools`, `seam-llm`, `seam-config`, `seam-ext`, `seam-team`, `seam-guest`, `seam-net`, `seam-coord`, `seam-ssh`, `seam-mcp`, `seam-desktop`, `seam-mobile`, `seam-preview`, and the `seam` binary.

## Merged

| Package | Pull request |
|---|---|
| 02 · workspace skeleton, toolchain pin, `xtask setup` and `doctor`, CI | #40 |
| `10/P1` base types | #46 |
| `11/S2` journal format and the committer | #47 |
| `11/S2b` idempotency keys | #57 |
| `12/M1` `seam-vt::grid` | #56 |
| `17/F1` capability set | #51 |

Plan changes merged since the plan set was first written: #43 (MCP both eras, providers, logins), #49 (area 30), #66 (the rulings of 2026-12-07), #67 (worktrees), #68 (area 32), #69 (area 31).

## In review

| PR | Package | Size | Labels | State |
|---|---|---|---|---|
| #58 | `10/P2` framing, stream multiplexing, credit | +3,971 | glm, gpt, final | checks green, mergeable, final review done: waits for the lead's merge. An uncommitted change to `crates/seam-proto/tests/mux.rs` sits in its worktree |
| #59 | `11/S2a` durability | +3,830 | glm, gpt | conflicts with `main`; a rebase onto `a951109` stopped half-way in its worktree (`seam-store`'s `README.md`, `committer.rs`, `journal.rs`) |
| #60 | `14/A1` items, threads, tree operations | +6,596 | gpt | checks green; the GLM review is missing |
| #70 | `02/B1` build capacity (#35) | +2,224 | glm, gpt | checks green; waits for the final review |
| #71 | Plans: no cycle and no inversion in what a package needs (#65) | +1,270 −496 | glm, gpt | conflicts with `main`. It changes the "needs" of M1 to M4 packages: the completion plan must be written on top of it or absorb it |
| #73 | `15/L1` model types | +3,687 | glm, gpt | conflicts with `main`; its worktree is 2 ahead and 1 behind its branch with ten files uncommitted |
| #75 | `24/W0` portability rules | +1,061 | glm, gpt | checks green; waits for the final review |
| #76 | `03/X1` book skeleton | +464 | glm, gpt | checks green; waits for the final review |
| #82 | `12/M2` `seam-vt::parser` | +3,794 | none | checks green; no review started |

One thing is merged that its branch still disagrees with: `origin/11/s2b-idempotency-recovered` holds a commit (`740e43f`, "Review fixes as left when the session stopped") that is not in `main`.

## Issues that are not packages

| # | What | Kind |
|---|---|---|
| 34 | Dependency survey: what is not Rust inside each candidate (O3) | spike, owner |
| 36 | `xtask refs`: fetch each reference at its pinned version | package without an ID |
| 38 | `xtask overview`: the plan overview page from the plan files | package without an ID |
| 42 | Checks: build the node for musl on every pull request | package without an ID |
| 45 | Give each remaining cargo tool of 02 an owner issue | package without an ID |
| 41 | Sandbox: Ubuntu 24.04's AppArmor restricts unprivileged user namespaces | bug against G3 (M2) |
| 44, 50, 74 | Plan text to correct (02, 29 and 19, 17) | plan |
| 65 | Dependency cycles and milestone inversions in the "needs" of M1 to M4 | plan (PR #71) |
| 52, 54, 55, 83, 84 | `seam-store` follow-ups: file module to `seam-sys`, node name, committer queue bound, `CommitResult`, raw payload | found while building area 11 |
| 72, 79 | `seam-vt`: history bound by bytes; portable working directories | found while building area 12 |
| 77, 78 | portability: the path type at the journal boundary; the host-tool exception | found while building 24/W0 |
| 80, 81 | book: build-capacity pages; the mdBook pin | found while building 03/X1 |

02 has no package table of its own: its work is issues #1, #34 to #36, #38, #42 and #45. Its two package rows are in other areas' tables: `02/B1` in area 18's second table and `02/S2` (`cargo xtask tasks-import`) in area 31's.

## The owner's open questions

N6 to N14 in `plans/05-decisions.md` ("Open now"): the Codex and Claude subscription routes (N6, N7), Copilot (N8), old HTTP+SSE on the server (N9), deprecated MCP client features (N10), the authorization server for remote `/mcp` (N11), further subscription logins (N12), an HTML host page for MCP Apps (N13), file history on by default (N14). Four more come back with a result: O3 at M0, O4 and N3 at M1, N4 at M4, O8 at M5.

## What the ledger shows about the plan itself

1. **Packages without a place.** The 116 marked `~` below.
1a. **Package tables are not uniform.** Area 18 has two tables, the second with the header "ID · milestone"; area 31 holds rows of areas 02 and 22 (`22/D-b1`, `D-b2`); IDs carry notes ("V1 (M1)", "W3a · M2"). The first version of this ledger missed 18 rows for that reason (`astra` found it).
2. **02 has work but no table**, so its packages cannot be imported, ordered or checked like the others.
3. **Area sizes are uneven in a way the roadmap does not reflect.** 29 (MCP) has 52 packages and 30 (history and automation) has 36; 14 (the agent itself) has 13 and 16 (configuration and extensions) has 13.
4. **Throughput.** Fourteen package pull requests were opened in three days (2026-12-05 to 2026-12-07); six of them merged in that time and eight are still open, with no change in the week since. If the six merged in three days were the steady rate, the 462 packages left would take more than seven months of unbroken work on one machine, and the first week did not hold that rate. What limits it is the procedure of 06 (two reviews, a final review, the lead's merge) and the machine (four build jobs, one cargo command at a time), not the writing of code. The plan to completion has to say how both widen.

## Every package

Milestone: from the roadmap's milestone sections where the package is named there (by ID or inside a range), else from a note in the area's own table, else the area's milestone with `~`. State: *merged*, *in review* (an open pull request), *issue open*, *not started* (no issue).

| Area | Packages | Merged | In review | Issue open | Not started |
|---|---|---|---|---|---|
| 02 · Repository and toolchain | 2 |  | 1 |  | 1 |
| 03 · Documentation | 7 |  | 1 | 6 |  |
| 10 · Protocol | 11 | 1 | 1 | 5 | 4 |
| 11 · Node and store | 17 | 2 | 1 | 6 | 8 |
| 12 · Multiplexer | 15 | 1 | 1 |  | 13 |
| 13 · Terminal client | 16 |  |  |  | 16 |
| 14 · Agent core | 13 |  | 1 | 2 | 10 |
| 15 · Models | 32 |  | 1 | 1 | 30 |
| 16 · Config and extensions | 13 |  |  |  | 13 |
| 17 · Safety | 11 | 1 |  |  | 10 |
| 18 · Orchestration | 41 |  |  |  | 41 |
| 19 · Guest agents | 24 |  |  |  | 24 |
| 20 · Mesh network | 17 |  |  |  | 17 |
| 21 · ssh | 18 |  |  |  | 18 |
| 22 · Desktop app | 19 |  |  |  | 19 |
| 23 · Interface and observability | 11 |  |  |  | 11 |
| 24 · Windows | 11 |  | 1 |  | 10 |
| 25 · Migration | 16 |  |  |  | 16 |
| 26 · Interaction design | 17 |  |  |  | 17 |
| 27 · Agent collaboration | 14 |  |  |  | 14 |
| 28 · Android app | 17 |  |  |  | 17 |
| 29 · MCP | 52 |  |  |  | 52 |
| 30 · History and automation | 36 |  |  |  | 36 |
| 31 · Work and context | 25 |  |  |  | 25 |
| 32 · Artifacts | 12 |  |  |  | 12 |
| **All** | **467** | **5** | **8** | **20** | **434** |

### 02 · Repository and toolchain

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `02/B1` | Issue #35, defined in [02](../02-repo-and-toolchain.md#build-capacity-02b1): the `xtask` wrapper lock, cache… | the workspace skeleton and toolchain (#1, merged as #40); #35 is this… | M0, M2, M3a | in review (PR #70) |
| `02/S2` | `cargo xtask tasks-import`: plan packages into tickets through the board protocol, keyed by package id, idemp… | A2 | M4 | not started |

### 03 · Documentation

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `03/X1` | Book skeleton with the folder layout above, `xtask docs`, CI build |  | M0 | in review (PR #76, #2) |
| `03/X2` | Generators: CLI, protocol, config, tools, actions and commands; `xtask check-generated` in CI, including the… |  | M0 | issue open (#3) |
| `03/X3` | Doc-test runner for blocks marked runnable, in an isolated temporary home; parser check for illustration bloc… |  | M0 | issue open (#4) |
| `03/X4` | Skills compiled into the binary, `seam skill list/show`, `seam help`, `seam docs` |  | M0 | issue open (#5) |
| `03/X5` | `docs/decisions/` template and the first records: the decisions in [05](05-decisions.md) |  | M0 | issue open (#6) |
| `03/X6` | `AGENTS.md` and crate README template |  | M0 | issue open (#7) |
| `03/X7` | `parity.md` seeded from `research/tmc-today.md` §3: per row the owner area, the milestone, the deterministic… |  | M0 | issue open (#8) |

### 10 · Protocol

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `10/P1` | Base types: IDs, addresses, cursors, error enum, `hello` | — | M0 | merged (PR #46 merged, #9 closed) |
| `10/P2` | Framing on a byte stream with stream multiplexing and credit flow control | P1 | M0 | in review (PR #58, #10) |
| `10/P3` | Request/response/notification dispatch, both directions, ordering rule 4, `requires`, limits, the per-connect… | P2 | M0 | issue open (#11) |
| `10/P3a` | Idempotency and `expect` wired to the journal | P3, areas/11 S2b | M0 | not started |
| `10/P4` | Attach machinery: barrier snapshot, per-subscription bounded queue, cursor with incarnation, filters, paged s… | P3, areas/11 S2 | M0 | issue open (#12) |
| `10/P5` | Transports: unix socket, stdio, child process pipe | P2 | M0 | issue open (#13) |
| `10/P5a` | TCP with TLS, both ends authenticated by device key (the key and pairing come from areas/20 N1, N2, N5); list… | P5, areas/20 N2 | M0, M5 | not started |
| `10/P6` | Schema and reference generation, `xtask schema`, stale check | P1 | M0 | issue open (#14) |
| `10/P7` | A test client and a scripted fake node (for client and extension authors) | P3 | M0 | issue open (#15) |
| `10/P8` | Mesh transport binding (QUIC streams, and the relayed stream fallback from areas/20) and request forwarding w… | P4, P5a, areas/20 N3, N9 | ~M0 | not started |
| `10/P9` | Compatibility suite: last released client against current node and the reverse | first release | ~M0 | not started |

### 11 · Node and store

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `11/S1` | Paths, home layout, lock, socket, start-on-demand with ready handshake | areas/10 P5 | M0 | issue open (#16) |
| `11/S2` | Journal format and the committer: checksummed records, segments, proposals with expected revisions checked ag… | — | M0 | merged (PR #47 merged, #17 closed) |
| `11/S2a` | Durability: group commit, sync before answer, torn-tail cut, the `store_fault` stop on a failed write or sync… | S2 | M0 | in review (PR #59, #18) |
| `11/S2b` | Idempotency keys: scope, fingerprint, stored result, retention, rebuilt before the first write is accepted. T… | S2 | M0 | merged (PR #57 merged, #19 closed) |
| `11/S2c` | Incarnation and attempts: `state/incarnation`, attempt ids in `started` records and in the child's environmen… | S2 | M0 | issue open (#20) |
| `11/S2d` | **Gate before the architecture is frozen:** the four cross-object commits (accept input; turn end → mail → wa… | S2a, S2b | M0 | issue open (#21) |
| `11/S3` | Bus and supervisor: seq, bounded subscribers, panic capture, named tasks | S2 | M0 | issue open (#22) |
| `11/S4` | The front: connections, identity from socket peer, permissions, attach plumbing from areas/10 P4 | S3, P4 | M0 | issue open (#23) |
| `11/S5` | Projections (`redb`) and snapshots anchored to a journal sequence. Rebuild from the journal while the node se… | S2b | M0 | issue open (#24) |
| `11/S6` | Recovery scan with the table above as test cases | S5, areas/12, areas/14 | ~M0–M1 | not started |
| `11/S7` | Secrets store | S1 | ~M0–M1 | not started |
| `11/S8` | Node log, metrics, `seam doctor` (machine checks from 02, store checks) | S3 | ~M0–M1 | not started |
| `11/S9` | systemd user service: `seam node install` | S1 | ~M0–M1 | not started |
| `11/S10` | Snapshot traits and round-trip tests for every object | each area | ~M0–M1 | not started |
| `11/S11` | **Holder spike** (M1): `seam hold` as sole PTY reader, offsets, ring, input and resize path, exits; measure t… | areas/12 pane core | M1 | not started |
| `11/S12` | Take-back: saved screen state at an offset, replay from the ring, gap marking and repaint nudge, exits report… | S11, S10 | M2 | not started |
| `11/S13` | Planned upgrade through the holder; `seam node restart` | S12 | M1 | not started |

### 12 · Multiplexer

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `12/M1` | `seam-vt::grid`: `CellEntry`, `ExtCell`, `Line`, `Grid` with put, scroll, trim, text extraction, absolute lin… | `10/P1` | M0 | merged (PR #56 merged, #25 closed) |
| `12/M2` | `seam-vt::parser`: `Action` enum, state machine (vte or own), UTF-8 with wide and combining, param list of 24… | M1 | M0 | in review (PR #82, #26) |
| `12/M3` | `seam-vt::screen` part 1: cursor, SGR full, EL/ED/ICH/DCH/IL/DL/ECH/SU/SD, DECSTBM, origin, autowrap, reverse… | M2 | ~M1 | not started |
| `12/M4` | `seam-vt::screen` part 2: alternate screen 47/1047/1049 and 1048, save/restore, title and icon, OSC 8 links,… | M3, `11/S10` | ~M1 | not started |
| `12/M5` | `seam-vt::keys`: `Encoder` (all tables, application modes, bracketed paste, focus, three mouse encodings) and… | M2 | ~M1 | not started |
| `12/M6` | `seam-vt::diff` and `reflow`: `GridOp` coding, grid-to-grid diff, rewrap on resize; the wire-form measurement | M4 | ~M1 | not started |
| `12/M7` | `seam-mux` pane core over `PtySource`: `Direct` first, then `Holder` (open, `(offset, bytes)`, acks, input, r… | close | ~M1 | not started |
| `12/M8` | sessions, windows, `LayoutTree`, floating panes, z-order, modal, zoom, presets, `arrange` with chrome as a pu… | M7, `10/P3` | ~M1 | not started |
| `12/M9` | size lease and resizer: `client/resize`, `window/lease`, `window/resize`, default holder, coalesced PTY resiz… | M6, M8, `10/P4`, `13/T4` | ~M1 | not started |
| `12/M10` | Display: `grid/open { rate, detail }`, `snapshot`, `frame`, `ack`, `behind`, snapshot threshold, `grid/histor… | M6, `10/P4`, `17/F1` | ~M1 | not started |
| `12/M11` | command panes and marks: `pane/open { kind: Command }`, `spawn_offset`, `exit_offset` and status from the pro… | NotEstablished` and `expect` guards | ~M1 | not started |
| `12/M12` | `pane/read` (grid and recording, by lines or bytes, `complete: false`, gaps), `pane/search`, `pane/wait` (all… | M10, M11, M13 | ~M1 | not started |
| `12/M13` | the record and state at an offset: `RecEvent` stream into `seam-store` blocks, `Gap`, `recording: off`, size… | M7, `11/S2`, `11/S10` | ~M1 | not started |
| `12/M14` | corpus and differential harness: port `references/tmux/bench/common.inc` and `pane.inc` (wait-for barrier plu… | M4 | ~M1 | not started |
| `12/M15` | budgets: `benches/vt/{parse,diff}`, `benches/mux/{attach,flood,resize}` and the holder against `Direct` (`11/… | M7, M10, M14 | ~M1 | not started |

### 13 · Terminal client

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `13/T1` | `seam-client::Connection`: frame codec over unix socket and stdio, `hello`, request/response, `key`, event di… | `10/P3`, `10/P4`, `10/P5` (an authenticated stream is injected; no `s… | ~M1–M2 | not started |
| `13/T2` | `PaneGrid`: apply `grid/snapshot` and `grid/frame` by the epoch and base-frame rule, viewport, paged history… | T1, `12/M10` | ~M1–M2 | not started |
| `13/T3` | `Term` (raw mode, size in cells and pixels, mouse modes, probe for colour depth, sync output, focus, brackete… | `12/M5`, `11/S1` | ~M1–M2 | not started |
| `13/T4` | `Compositor` core and chrome: placements from `seam_base::arrange`, rows and hit rectangles reserved for the… | T2, T3, `12/M8`, `23/V2` | ~M1–M2 | not started |
| `13/T5` | Keys and mouse: the registry's bindings with the two default presets compiled in, `InputRouter`, prefix handl… | T4, `26/U1`, `26/U5`, `12/M9` | ~M1–M2 | not started |
| `13/T6` | Terminal pane input path: `pane/input`, `client/resize`, `window/lease` and `window/resize` as holder, per-cl… | T5, `12/M9`, `12/M10`, `23/V2` | ~M1–M2 | not started |
| `13/T7` | Copy mode and search: paging, cursor, selection by char, word and line, search through `pane/search`, copy on… | T6 | ~M1–M2 | not started |
| `13/T8` | Panels and prompts: the list panel the menu and the picker are made of, the picker with live preview, the arg… | T5, `18/T12` | ~M1–M2 | not started |
| `13/T9` | Transcript model, drawing and interaction: text, markdown, reasoning, tool calls with verbosity and a link to… | `14/A9`, T4, `17/F5`, `23/V6`, `26/U9` | ~M1–M2 | not started |
| `13/T10` | Composer machinery: the editor, drafts per person (conflict keeps the rejected copy; a submit clears the revi… | T9, `14/A9`, `16/C1`, `16/C4`, `16/C6` | ~M1–M2 | not started |
| `13/T11` | Views as text: the overview (the tree across nodes from 23/V4, "needs you" on top, filter, actions, a live `T… | T4, `23/V4`, `23/V9`, `17/F5`, `18/T6`, `12/M10` | M3a | not started |
| `13/T12` | Themes; the settings list, key editor with conflict check and theme preview of 26/U13 drawn here | `16/C7`, `26/U13` | ~M1–M2 | not started |
| `13/T13a` | Headless mode: the compositor and `CellWriter` over an in-memory connection and a virtual terminal; key and m… | T4 | ~M1–M2 | not started |
| `13/T13b` | The headless client as the ssh session program: the ordinary terminal client in headless mode, started by the… | T12, T13a, `21/S12` (M7) | ~M1–M2 | not started |
| `13/T14` | Budgets: attach path, redraw cost, input latency, idle check | T12, T13a | ~M1–M2 | not started |
| `13/T15` | The connect view (26/U12, M5): the node name's link state in the tab bar, the list of known machines, "add a… | T8, T12, `20/N5`, `20/N14`, `21/S3`, `21/S7` | ~M1–M2 | not started |

### 14 · Agent core

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `14/A1` | Item and thread types, tree operations (append, branch, fork by reference, active branch), journal trait | areas/10 P1 | M2 | in review (PR #60, #27) |
| `14/A2` | The loop against the fake provider: streaming, tool batches, both queues, interrupt, dispositions | A1, areas/15 L1 | M2 | issue open (#28) |
| `14/A3` | Commit rules and recovery: intent/effect/outcome with attempt ids, each parallel outcome committed as it happ… | A2, areas/11 S2d | M2 | not started |
| `14/A4` | Tool trait and the broker *interface* (defined in `seam-agent`; the fake broker for tests allows a fixture fo… | A2 | M0 | issue open (#29) |
| `14/A4a` | `read`/`write`/`edit`/`search` on the real broker | A4, `17/F3` | M2 | not started |
| `14/A5` | `shell` and `pane` tools on the multiplexer, inside the baseline sandbox; the place where `18/W3a` hangs buil… | A4a, areas/12 (pane core, command blocks, `pane/wait`), areas/17 F6 | M2 | not started |
| `14/A6` | Context builder: sections, context files, skills index, attachments, `system_change` | A2 | ~M2 | not started |
| `14/A7` | Compaction with parts by origin class, instruction budget, `context_full`, overflow recovery | A6 | ~M2 | not started |
| `14/A8` | Hook points with deadlines and failure policy; hooks before the final safety check | A4 | ~M2 | not started |
| `14/A9` | Thread protocol surface: `thread/*`, `turn/*`, `draft/save`, attach with filters, held input | A2, areas/10 P4 | ~M2 | not started |
| `14/A10` | `seam exec` and JSON mode | A4a, areas/17 F6 for anything but the fake broker | M2 | not started |
| `14/A11` | First real-model runs: a task suite on a fixture repository with two providers | A5, areas/15 L3 | ~M2 | not started |
| `14/A12` | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with n… | A4, A9, 17/F5 | M2, M3a | not started |

### 15 · Models

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `15/L1` | Types: `Request`, `Message`, `Block`, `StreamEvent`, `Usage`, `StopReason`, `ApiError`, `ModelRef`; serde and… | `10/P1` | ~M2 | in review (PR #73, #30) |
| `15/L2` | The fake provider: scripts, timing, errors, usage; fixtures for areas 14, 17, 18 and the clients | L1 | ~M2 | issue open (#31) |
| `15/L3` | `Transport` trait, `Http` over `hyper` + `rustls`, SSE reader (comments, multi-line data, `event:`), JSON str… | L1 | ~M2 | not started |
| `15/L4` | Usage and cost: `Family::usage` per family on fixture JSON, `Prices`, sums per turn, cache breakpoints policy… | L1 | ~M2 | not started |
| `15/L5` | Scheduler: limiters, header learning, priority classes with ageing, deadlines, cancel, retry policy, the rese… | L1, L4, `17/F9` | ~M2 | not started |
| `15/L6` | `AnthropicMessages`: messages, tools, adaptive and budget thinking with signatures, `cache_control`, `betas`,… | L3, L4 | ~M2 | not started |
| `15/L7` | `OpenAiResponses`: items, function calls with argument deltas, reasoning items and summaries, `prompt_cache_k… | L3, L4 | ~M2 | not started |
| `15/L8` | `OpenAiChat` with `Quirks`: tool-call deltas, `stream_options.include_usage` when `stream_usage`, every `reas… | L3, L4 | ~M2 | not started |
| `15/L9` | Registry: `assets/models/models.toml` (versioned by date), user `models.toml`, merge, alias resolution, capab… | probe`; `xtask models` from an upstream catalog | ~M2 | not started |
| `15/L10` | Thinking levels: maps, `clamp`, per-family translation, errors on unmapped levels | L6, L7, L8 | ~M2 | not started |
| `15/L11` | Credentials: route credential options and resolution, handles from the node's secret store, `seam exec` resol… | L9, `11/S7` | ~M2 | not started |
| `15/L12` | Replay tooling: `seam llm replay`, redaction, the committed corpus per family with synthetic prompts | L6, L7, L8 | ~M2 | not started |
| `15/L13` | `GoogleGemini`: SSE stream, function declarations, thought signatures, usage and Vertex variant | L6, L7, L8 | M2 | not started |
| `15/L14` | Budgets and wakeups: memory per in-flight stream, idle timers, adapter overhead | L5 | ~M2 | not started |
| `15/L15` | Per-model catalogue routes, validation and custom host rows | L6, L7, L8, L9 | M3b | not started |
| `15/L15a` | Catalogue provenance and last-known-good refresh | L15, `17/F3` | M3b | not started |
| `15/L15b` | Runtime model discovery from compatible or gateway lists | L15a, `17/F3` | M3b | not started |
| `15/L15c` | Local Ollama and LM Studio discovery readers | L15b | M3b | not started |
| `15/L16` | Azure and AWS Mantle endpoint and credential variants, shared signing | L15, L18, `17/F3` | M3b | not started |
| `15/L17` | PKCE browser callback and pasted-code grant | L18, `17/F3`, `17/F5` | M3b | not started |
| `15/L17a` | Device-code grant and polling | L18, `17/F3` | M3b | not started |
| `15/L17b` | Login commands for key entry, status and revoke | L11, L17, L17a, `17/F3` | M3b | not started |
| `15/L18` | Host-bound login records and node-owned scoped transport handles | L11, `11/S7`, `17/F3` | M3b | not started |
| `15/L18a` | Refresh intent, rotation and recovery | L18, `11/S2` | M3b | not started |
| `15/L18b` | Cross-process coalescing and two-node custody | L18a | M3b | not started |
| `15/L19` | Per-provider subscription switches and qualification rules | L17b, L18a | M4 | not started |
| `15/L20` | Published per-account usage and quota readers and scheduler signals | L5, L18, `17/F3`, `23/V5` | M3b | not started |
| `15/L21` | Conditional Bedrock Converse wire, tool and usage mapping | L13, L16 | M8 | not started |
| `15/L22` | Qualify OpenRouter's advertised PKCE key mint | L15, L17b, `17/F3` | M3b | not started |
| `15/L23` | Public SIWC registration and custody behind N6 | L17b, L18a, L19, `17/F3` | M4 | not started |
| `15/L24` | Public SIWC Responses route and eligibility checks | L23, L7, `17/F3` | M4 | not started |
| `15/L25` | Image wire encoding for `Block::Image` per family: L6, L7, L8 (with tool-result lowering into an adjacent use… | L4, L6, L7, L8, L9 | M3a | not started |

### 16 · Config and extensions

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `16/C1` | Config types, layers, merge rules, origins, fingerprints, schema, validation with file and line; `seam settin… | unset \ | M2 | not started |
| `16/C2` | Trust: `trust.toml`, `workspace/trust(s)`, project-layer gating, the notice in threads, the audit entry | C1, `17/F10`, `14/A6` | M2 | not started |
| `16/C3` | Live reload: watcher, merge, diff, `settings/changed` with classes, `settings/update`, `settings/reload` and… | C1, `11/S3` | M2 | not started |
| `16/C4` | Profiles, skills, prompt templates, commands, keys, themes, layouts: discovery, frontmatter parsing, `.gitign… | C2 | M2 | not started |
| `16/C5` | Context files: discovery up the tree, caps, `thread/context-sources` | C2, `14/A6` | M2 | not started |
| `16/C6` | Hook contract: the five points and the notification list, hooks first and safety last, composition rules, dea… | `14/A8`, C4, `17/F2` | M2 | not started |
| `16/C7` | Keys, themes and the status format as data for the clients: `settings/read` for `keys`, `theme`, `status`; `s… | list-keys`, `seam theme` through `settings/update` | M2 | not started |
| `16/C8` | Extension host: spawn, sandboxed process, stdio transport, `hello` with a token identity and grants, `ext/reg… | reload \ | M3b | not started |
| `16/C9` | SDK crate and the template crate; `seam ext new \ | test \ | M3b | not started |
| `16/C10` | The one-turn experiment ([04](../04-roadmap.md) spike): a model is asked for "block `rm -rf` and add a `greet… | C9 | M3b | not started |
| `16/C11` | MCP profile handoff to guest launch configuration and the completed command and mention pickers | C4, `29/MC8e`, `26/U7`, `26/U8` | M3b | not started |
| `16/C12` | First-party extensions behind the trait with declared grants: `vault-journal`, `usage-report`, `cloud-jobs` (… | C8, `18/T14b`, `23/V5` | M3b, M4 | not started |
| `16/C13` | Budgets: settings load and reload time, SDK size, extension call latency | C9 | M3b | not started |

### 17 · Safety

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `17/F1` | Capability set type, intersection, requested vs effective, serialisation | — | M0 | merged (PR #51 merged, #32 closed) |
| `17/F2` | Command parser and rule engine (ported cases from tmc's bash rules and Codex's exec policy tests) | F1 | M2 | not started |
| `17/F3` | Broker: node implementation of the interface from areas/14 A4; file access through directory handles; descrip… | F1, areas/14 A4 | M2 | not started |
| `17/F4` | Modes as rule sets; profile field; `on_ask`; old mode names mapped; mode shown in pane and status | F2 | M2 | not started |
| `17/F5` | Approval object bound to an operation hash, routing, inbox subscription, answer with `rev` through the commit… | F3, areas/11 S2d, areas/10 P4 | M2 | not started |
| `17/F6` | **Baseline sandbox (M2):** Landlock, seccomp, namespaces where available, network `none`/`all`, profile from… | F1 | M2 | not started |
| `17/F7` | cgroups: per-agent group, limits, usage, freeze and kill tree; the process-tree control that `18/W3a` uses to… | F6 | M0, M2 | not started |
| `17/F8` | **Full sandbox (M4):** network allow-list through the node's proxy with its own name resolution | F6 | M4 | not started |
| `17/F9` | Budgets by reservation in one subtree ledger; the budget approval | F5, areas/15 (usage) | M2, M3a, M3b | not started |
| `17/F10` | Project trust, audit log, `seam audit` (M2, before `16/C2`) | F3 | M2 | not started |
| `17/F11` | Adversarial review of the whole path by a model from another family, then a fix round; repeated after F8 | F1–F7, then F8 | ~M2 | not started |

### 18 · Orchestration

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `18/T1` | Team creation, membership, reducers and scoped lookup. | 10 IDs, 11 committer | M3a | not started |
| `18/T2` | Profile resolution and limits on tree mutations. | T1, 16–17 | M3a | not started |
| `18/T3` | Lifecycle and local placement port, reusing 12’s layouts and 14’s thread/fork. | T2, 12, 14 | M3a | not started |
| `18/T4` | Local mail proposals, receipts and ordinary/urgent queues. | T3, 11/S2d | M3a | not started |
| `18/T5` | Wait, requester routes, nested roll-up, lead wake and scoped observers. | T4 | M3a | not started |
| `18/T6` | Board and assignment notifications on the board's claim and state storage (`31/A1` owns it; `31/B1` adapts th… | T4, `31/A1` | M3a | not started |
| `18/T7` | Scoped approval router and tree budget allocation. | T2, T5, 17/F5 and F9 | M3a | not started |
| `18/T8` | Headless jobs, swarms and views. | T4, T7, 14 | M3a | not started |
| `18/T9` | YAML/JSON discovery, templates, validation and trust. | T2, 16 | M4 | not started |
| `18/T10` | Durable workflow steps, loops, attempts and outputs. | T8, T9 | M4 | not started |
| `18/T11` | Worktree use by workflow steps, review, resume and cancellation, qualified guests, and the brokered `worktree… | T3, T10, 17, W1b, W2a, W2b | M3a, M4 | not started |
| `18/T12` | Generate CLI, tool and compatibility dispatch for the installed feature set. | T1–T11, `29/MC3` | M4 | not started |
| `18/T13` | Survey, resource/load snapshots and 11’s doctor integration. | T3, 17 | M4 | not started |
| `18/T14a` | Profile and skill catalogue administration over 16’s config loader. | T2, 16 | M4 | not started |
| `18/T14b` | Settings editor compatibility, view actions and Markdown journal. | T12, T14a | M3b, M4 | not started |
| `18/T14c` | Owned-resource findings, cleanup and external terminal setup compatibility; worktree findings from W1a and W2… | T11, T13, W2a | M4 | not started |
| `18/T15a` | Route remote-team and peer worker operations with deduplicated outbox. | T4, T13, 20 | M5 | not started |
| `18/T15b` | SSH-only host operations, install-version inventory and setup checks. | T15a, 21 | M5 | not started |
| `18/T15c` | Project and artifact transfers, host sync and drift. | T15b | M5 | not started |
| `18/T16` | M8 idle native move with effect fencing. | T11, T15a/T15c | M8 | not started |
| `18/T17a` | Qualify Codex Cloud threads: CLI version, branch/base, recoverable artefact and unknown outcome. | T8, T11, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M5 | not started |
| `18/T17b` | Qualify Claude cloud PTY launch, session URL and pushed result branch. | T8, T11, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M5 | not started |
| `18/T18` | Durable runtime step choice and insertion under the frozen workflow bounds | T10, `11/S2`, `17/F3` | M4 | not started |
| `18/T19` | Pause and resume a run with durable attempt state | T18 | M4 | not started |
| `18/T20` | Mid-run input through the approval inbox | T18, `17/F5` | M4 | not started |
| `18/T21` | Scoped job-tree and log reads | T8, T18, `10/P4`, `17/F3` | M4 | not started |
| `18/W3a` | Per-`shell`-command Cargo slot admission, holder identity and crash recovery, and the capacity status record.… | `02/B1`, `14/A5`, `17/F3`, `17/F6`, `17/F7`, `11/S2c`, `11/S2d`; no l… | M0, M2, M3a | not started |
| `18/W3c` | Controlled environment of an admitted build command, idle eviction, the memory limit of the agent's control g… | W3a, `17/F6`, `17/F7` | M0, M2, M3a | not started |
| `18/W0` | The Git-isolation spike ([Git execution and isolation](#ownership-inventory-and-creation)): boundaries, clone… | `17/F3`, `17/F6`, `17/F7`; project trust `16/C2` when hooks and links… | M2, M3a | not started |
| `18/W3b` | Enforced target and cache budgets, the quota capability probe, `bounded` only on a host set up for builds, pr… | W3a, W3c, `17/F6` | M3a | not started |
| `18/W1a` | The durable lease record and the read-only inventory with external Git facts and discovered output sizes; `wo… | T1, `11/S2d`, `11/S5`, `17/F3` | M3a | not started |
| `18/W1b` | Brokered creation and reuse, `spawn --worktree auto\ | team, node, sys, store, proto, seam | M3a, M4 | not started |
| `18/W1c` | Recovery of a creation after a crash, and the explicit acceptance of a weaker isolation profile. · 1–2 days | W1b, W0, `11/S2c`, `17/F7` | M3a | not started |
| `18/W2c` | Preservation evidence that survives the removal: ancestry from a surviving designated ref, artifact receipts,… | W1a, `17/F3`, `27/K1`, `11/S2c` | M3a | not started |
| `18/W2a` | The safety evaluation, local release, `cleanup --preview` and `--apply`, the single removal gate, recovery of… | W1a, W1b, W2c, `11/S2c`, `17/F3`, `17/F7`, T1, `23/V3` | M3a, M4 | not started |
| `18/W2b` | Automatic reaping on verdict, on cancellation and at team shutdown, receipts for disposable entries, and the… | W1b, W2a, W2c, `27/K1`, T3, `23/V3`; consumes a verdict event interfa… | M3a, M4 | not started |
| `18/W2e` | Re-evaluation of retained author trees on events, and `worktree show --history`. · 1–2 days | W2a, W2b, W2c, T3 | M3a | not started |
| `18/W2d` | Authorised discard, output purge, and refusal of adoption without a handoff record. · 2–3 days | W2a, W2c, W2e, W3a, W3c, `17/F5`; the handoff record of [25](25-migra… | M3a | not started |
| `18/W5` | The local `/worktrees` view over W1a and W2a: details, preview and authorised actions, no separate dashboard… | W1a, W2a, W2d, T1, `23/V1`, `23/V3`, `13/T13a`; it uses a local list,… | M3a | not started |
| `18/W6` | Optional read-only provider evidence for externally performed squash merges and exact-head reconciliation, ov… | W2a, W2c, `17/F3`, `17/F5`, `31/S1a`; no other dependence on a projec… | M4 | not started |
| `18/W4` | Cross-node worktree inventory and locally rechecked cleanup with receipts; `/worktrees` gains host selection.… | W1a, W2a, W5, T15a, `20/N4`; T15c and `27/K10` only for an actual bra… | M5 | not started |

### 19 · Guest agents

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `19/G1` | Implement pure plan/effect types, LF-framed fake structured driver, fake terminal transcript and capability m… | 10 types, 12 grid interface | ~M4 | not started |
| `19/G2` | Add revision-guarded input and evidence recognizers. | G1, 12 input/grid | ~M4 | not started |
| `19/G3` | Legacy role manifests, seat fixtures and plugin operation mapping for [29](29-mcp.md). | G1, `16/C11`, `18/T1`, `18/T4`, `18/T6` | ~M4 | not started |
| `19/G4` | Claude TUI and wake. | G2–G3, 18 T5 | ~M4 | not started |
| `19/G4a` | Build the outside-lead launcher and legacy read projection, then qualify the installed plugin. | G3, G4/G11, `25/X2`, `29/MC3` | ~M4 | not started |
| `19/G5` | Claude stream-JSON probe and headless decoder. | G1, G4 | ~M4 | not started |
| `19/G6` | Codex structured client. | G1, G3 | ~M4 | not started |
| `19/G7` | Codex TUI and jobs. | G2, G6 | ~M4 | not started |
| `19/G8` | Implement the pi RPC and scoped tool capabilities that passed the G9 probe. | G1, G3, G9 early probe, 17 scope | ~M4 | not started |
| `19/G9` | pi TUI and jobs. | G2, G8 | ~M4 | not started |
| `19/G10` | agy ACP/stream-JSON probe. | G1, G3 | ~M4 | not started |
| `19/G11` | agy TUI and paused turns. | G2, G10 | ~M4 | not started |
| `19/G12` | Implement the qualified opencode 1.x bridge and TUI. | G2–G3, early G12 evidence | ~M4 | not started |
| `19/G13` | opencode 2.x and major-version gate. | G12, early 2.x evidence | ~M4 | not started |
| `19/G14` | Remote guests and SSH-only compatibility. | G3–G13, 18 T15a–T15c, 20–21 | ~M4 | not started |
| `19/G15` | Qualify Codex vendor app-server for stock subscription sign-in and recovery. | G6, G7, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M4 | not started |
| `19/G16` | opencode 2.x private server probe and typed hydration. | G13, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M4 | not started |
| `19/G16a` | Structured opencode submit, outcomes, interrupt and exact replies. | G16, `17/F5` | M4 | not started |
| `19/G16b` | opencode reconnect and original TUI arbitration. | G16a | M4 | not started |
| `19/G16c` | opencode headless and original terminal tier evidence. | G13, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M4 | not started |
| `19/G16d` | Independently qualify the opencode ACP route when used. | G16, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M4 | not started |
| `19/G17` | Optional read-only opencode-compatible API probe for one pinned SDK client. | G16b, `10/P4`, `17/F3` | M8 | not started |
| `19/G18` | Copilot guest via the published CLI protocol from Rust. | G1, `15/L19`, `17/F3`, `17/F6`, `17/F7`, `17/F8` | M4 | not started |
| `19/G19` | Copilot OAuth App or GitHub App account handoff to the official guest path. | G18, `15/L17b`, `15/L18`, `17/F3`, `17/F5` | M4 | not started |

### 20 · Mesh network

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `20/N0` | **First spike:** two unprivileged processes on Linux/Windows behind simulated NAT, initial encrypted relay co… | area 10 framing | ~M5 | not started |
| `20/N1` | Device identity, protected state, fingerprints and local home lock | area 11 journal | ~M5 | not started |
| `20/N2` | Single authority writer, signed membership, static peers, grants and stream expiry | N1 | ~M5 | not started |
| `20/N3` | Direct QUIC, hello, stable link IDs and duplicate-dial tie-break | N2, area 10 P4, N0 direct proof | ~M5 | not started |
| `20/N4` | Cursor resubscription and in-flight reconciliation over M5a direct links | N3 | ~M5 | not started |
| `20/N5` | Pair/join code, PAKE, three-word confirmation and Windows enrollment | N2 | ~M5 | not started |
| `20/N6` | Coordinator persistence and authenticated endpoint publication | N2 | M5 | not started |
| `20/N7` | Snapshot, revisioned deltas, bounded coordinator resume | N6 | M5 | not started |
| `20/N8` | TCP/TLS relay identity, bounded routing and quotas | N0, N2 | ~M5 | not started |
| `20/N9` | Peer-secure relay adapter, stream fallback and path switch | N4, N8 | ~M5 | not started |
| `20/N10` | Journal-backed outbox/inbox, unsettled-key retention and receipts | N4, area 18 mail | ~M5 | not started |
| `20/N11` | Named ports, policy and close semantics | N9 | ~M5 | not started |
| `20/N12` | Probe codec and candidate/STUN collection | N0, N3 | ~M5 | not started |
| `20/N13` | Reciprocal hole punching, path selection and refresh | N9, N12 | ~M5 | not started |
| `20/N14` | Network diagnostics and mixed-version suite | N7, N9 | ~M5 | not started |
| `20/N15` | Staged signed update and safe reconnect | N4, area 11 recovery | M5 | not started |
| `20/N17` | The fifth pairing grant, **artifacts**, for a PC that can run the `seam` program but should only see and answ… | N5, N8, N9, `32/A1b`, `32/A2a`, `32/A3a`, `32/A3b`, `32/A3c` | M5 | not started |

### 21 · ssh

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `21/S1` | System `ssh` pipe adapter, framing and stderr handling | area 10 P2/P5 | M5 | not started |
| `21/S2` | Host profile and single effective host-key trust source | S1, area 11 journal | M5 | not started |
| `21/S3` | Plain-sshd PTY, resize, lifecycle and reconnect reporting through system SSH | S1, S2, area 12 PTY | M5 | not started |
| `21/S4` | Remote OS/architecture probe and artifact selection | S2 | M5 | not started |
| `21/S5` | Verified transfer, staging, digest check and locked atomic publish | S4 | M5 | not started |
| `21/S6` | Start remote node and persist resumable bootstrap state | S5, area 11 startup | M5 | not started |
| `21/S7` | Pairing challenge and authenticated mesh handoff | S6, area 20 N2/N5 and N3 or N9 | M5 | not started |
| `21/S8` | Connection/session/forward objects and subscriptions | S1, area 10 P4 | M5 | not started |
| `21/S9` | Adapter interface and owner wire-layer decision spike | S2, S3 | M7 | not started |
| `21/S10` | Client transport/auth adapter for selected wire option | S9 | M7 | not started |
| `21/S11` | SSH server listener, principal mapping and auth | S9, area 17 broker | M7 | not started |
| `21/S12` | Server session, scoped renderer child, PTY, exit and attach channels | S11, area 12 | M7 | not started |
| `21/S13` | Local/remote TCP forwarding and policy | S10, S11 | M7 | not started |
| `21/S14` | SFTP v3 core parser and safe file operations | S11 | M7 | not started |
| `21/S15a` | SFTP extensions and `scp` | S14 | M7 | not started |
| `21/S15b` | Git and rsync command policy and integration | S12, S14 | M7 | not started |
| `21/S16` | SSH recording, retention and failure policy | S8, area 11 recordings | M7 | not started |
| `21/S17` | SSH conformance, fuzz and security gates | S10–S14, S15a/S15b, S16 | M7 | not started |

### 22 · Desktop app

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `22/D0` | **Toolkit spike** (starts in M1), one small app per candidate, each its own package of one to three days: D0a… | 10/P7 | M1 | not started |
| `22/D1` | `seam-client` on Windows: reuses the connection, reconnect and mirrors of `13/T1`; builds and runs its tests… | 13/T1, 10/P4 | M2 | not started |
| `22/D2a` | Terminal view, drawing: glyph atlas, cells, cursor, wide and combining characters, colour, rate control | D0, 12/M10 | M2, M6 | not started |
| `22/D2b` | Terminal view, input: keys, mouse, selection, copy and paste, scrollback by range | D2a | M2, M6 | not started |
| `22/D3a` | Agent view: block renderer, markdown, code highlight, diff, images, folds, selection across blocks | D0, 14/A9 | M2, M6 | not started |
| `22/D3b` | Composer: real text field, input methods, `/` and `@` menus, attachments with upload, drafts | D3a, 26/U6–U8 | M2, M6 | not started |
| `22/D4a` | Shell: windows, tabs, docking with drop zones, zoom, sidebar and side panel | D2b, D3b | M2, M6 | not started |
| `22/D4b` | The menu, settings form, key presets | D4a, 26/U1, U13 | M2, M6 | not started |
| `22/D5` | Local connection to a WSL node; pairing flow; credential store; revoke | D1, 10/P5a, 20/N1, N2, N5 | M2, M6 | not started |
| `22/D6` | Views: inbox, team tree, task board, mail, jobs, usage | D4a, 23/V4 | M6 | not started |
| `22/D7` | Pane wall and the diff view | D2a, D6 | M6 | not started |
| `22/D8` | Notifications; drag and drop upload | D4a, D3b | M6 | not started |
| `22/D9` | Mesh connection, node list, network map, the connect view | 20/N4, N8, N9, N14, 26/U12 | M6 | not started |
| `22/D10` | Installer, signed updates with version check and rollback | D4b, release key (05 O10) | M6 | not started |
| `22/D11` | Accessibility: keyboard reaches everything; a screen reader reads the transcript, the inbox and the menus; co… | D6 | M6 | not started |
| `22/D12` | Usability pass with the owner and a newcomer (26/U16) | D9 | M6 | not started |
| `22/D13` | Artifacts: the card, the question panel in the app, *Open* showing the page in the separate browser; the desk… | D5, D6, `32/A3a`, `32/A3b`, `32/A3c`, `20/N17` | M6 | not started |
| `22/D-b1` | Desktop board and ticket panels | `31/A7`, `31/A8`, D6, D8 | M6 | not started |
| `22/D-b2` | Desktop thread panel; drag and drop of cards between columns | D-b1 | M6 | not started |

### 23 · Interface and observability

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `23/V1` | View-model framework in `seam-client`: subscription → model → change set; snapshot tests | 10/P4 | M1, M2, M3a | not started |
| `23/V2` | Status line and border models; presence in the node (who is attached, focused object) | V1, areas/12 | M1, M2, M3a | not started |
| `23/V3` | "Needs you" list in the node with the five kinds, clear rules and urgency, filtered per person; a question en… | 17/F5, 14/A9, 14/A12 | M1, M2, M3a | not started |
| `23/V4` | Team tree, mail and jobs/runs view models. The task board is `31/A7`'s `/tasks`, not this row's | V1, areas/18 | M3a | not started |
| `23/V5` | Usage projection and view, with reported/estimated/missing | 15/L8 | M3a, M3b | not started |
| `23/V6` | Command-block navigation and the two-way link to tool calls | 12/M7, 12/M11, 14/A5 | M2 | not started |
| `23/V7` | Pane recording budget including checkpoints, read-only per-pane replay, asciicast export | `12/M13`, `12/M4` | M3a | not started |
| `23/V8` | Notification rules, per-person acknowledgement, delivery to attached clients, kept for later when none is | V3 | M3a | not started |
| `23/V9` | Nodes and links view | 20/N14 | M5 | not started |
| `23/V10` | Session and team timeline (M8), sparse retained projection checkpoints, causal merge across nodes | V7, `10/P8`, `11/S5`, `30/H8` | M8 | not started |
| `23/V11` | Search index and fan-out, filtered by what the asker may see (M8); digest (M8) | V10 | M8 | not started |

### 24 · Windows

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `24/W0` | Portability rules enforced: a lint that our crates above `seam-sys` use no OS API (with a listed exception fi… | M0 | M0 | in review (PR #75, #33) |
| `24/W1` | `seam-sys` on Windows: `LocalEndpoint` with scoped tokens, paths, `Service` | W0, 22/D5 | ~after v1 | not started |
| `24/W2` | `Pty` on ConPTY with resize and exit; the bench traces through a real pseudoconsole | W1 | ~after v1 | not started |
| `24/W3` | `ProcessTree` on job objects: creation inside the job, limits, usage, kill tree | W1 | ~after v1 | not started |
| `24/W4` | **Sandbox spike, then build**: which file and network policies are enforceable unelevated, which after a one-… | W3 | ~after v1 | not started |
| `24/W5` | Holder for pseudoconsoles as sole reader | W2 | ~after v1 | not started |
| `24/W6` | Shell tool and command blocks on PowerShell; rule-engine dialect | W2, W4 | ~after v1 | not started |
| `24/W7` | Terminal client input on the Windows console | W1 | ~after v1 | not started |
| `24/W8` | Guests with Windows builds: adapters checked | W2, areas/19 | ~after v1 | not started |
| `24/W9` | Desktop app shows local panes of a Windows node; installer installs both | W5 | ~after v1 | not started |
| `24/W10` | `seam doctor` for Windows; docs | all | ~after v1 | not started |

### 25 · Migration

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `25/X1` | Freeze invocation, scope and response fixtures, roots and origin IDs. | 10 schema | ~M4 | not started |
| `25/X2` | Independent launchers, namespace checks and visible backend identity. | X1, 11 S1 | ~M4 | not started |
| `25/X3` | Read-only snapshot planner and type/size/path guards. | X1 | ~M4 | not started |
| `25/X4` | Configuration, profiles, hosts and catalogue conversion. | X3, 16, 18 T2 | ~M4 | not started |
| `25/X5` | Workflow import and archive/board conversion. | X3, 18 T6/T9 | ~M4 | not started |
| `25/X6` | Publish imports, serialize handoff, verify and compensate. | X4–X5, 11/S2–S2d | ~M4 | not started |
| `25/X7` | Sign the M4 local rehearsal from its cases below and the roadmap exit evidence. | X7a–X7h, 18/T1–T14c, `19/G1` to `19/G13` including `19/G4a`, `19/G15`… | ~M4 | not started |
| `25/X7a` | Executable routing, seats and callbacks. | X2, 19/G3–G4a | ~M4 | not started |
| `25/X7b` | Claude Code fixture and pinned live result. | X7a, 19/G4–G5 | ~M4 | not started |
| `25/X7c` | Codex fixture and pinned live result. | X7a, 19/G6–G7 | ~M4 | not started |
| `25/X7d` | pi fixture and pinned live result. | X7a, 19/G8–G9 | ~M4 | not started |
| `25/X7e` | agy fixture and pinned live result. | X7a, 19/G10–G11 | ~M4 | not started |
| `25/X7f` | opencode fixture and pinned live result per major. | X7a, 19/G12–G13 | ~M4 | not started |
| `25/X7g` | Real team lifecycle and workspace exclusion. | X6, X7b–X7f | ~M4 | not started |
| `25/X7h` | Rollback and re-entry. | X7a, X7g | ~M4 | not started |
| `25/X8` | Peer/cloud qualification and retirement audit. | X7, 18 remote/cloud, 20–21 | ~M4 | not started |

### 26 · Interaction design

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `26/U1` | The action registry: shared names, typed arguments, scopes and node dispatch eligibility; bindings resolve to… | 16/C7 | M1 | not started |
| `26/U2` | The menu: panel with groups and keys, search, mouse; the same component for the pane menu | U1, 13/T8 | M1 | not started |
| `26/U3` | Tab bar, title buttons, hints line: behaviour and scripted tests on the terminal client's compositor | 13/T4, 23/V2 | M1 | not started |
| `26/U4` | Mouse in the terminal client: focus, border drag, wheel history, selection, menus, the fallback for terminals… | 13/T5, 12/M8 | M1 | not started |
| `26/U4a` | Drag a title to move a pane with drop zones; drag tabs (M3) | U4 | M1 | not started |
| `26/U5` | Key presets `simple` and `tmux`; first-run choice; pass-through; all direct keys optional | U1 | M1 | not started |
| `26/U6` | Composer behaviour: the key table, steering and follow-up queue display, modes with Shift+Tab, history and it… | 13/T10, 14/A9 | M2 | not started |
| `26/U7` | `/` commands: the built-in set, aliases, templates and skills as commands, argument hints, the picker | U1, 16/C4 | M2 | not started |
| `26/U8` | `@` mentions: files with ranges, folders, panes, agents, tasks, threads, diff and commits, urls, other nodes… | 14/A6, 12/M12, 18/T4 | M2 | not started |
| `26/U9` | Transcript interaction: fold and unfold, open file, show a command's pane, copy, edit and resend, fork from h… | 13/T9, 17/F5 | M2 | not started |
| `26/U10` | The overview: tree across nodes, state, "needs you" on top, filter, live preview, actions | 23/V4, 12/M10 | M3a | not started |
| `26/U11` | Automatic layout: smart split, `/layout` with preview, team layout rules as data, "too small" handling | 12/M8, 18/T3 | M3a | not started |
| `26/U12` | The connect view and the commands behind it: `seam @node`, `node add`, `pair`/`join`, `ssh`, link state, erro… | 13/T15, 20/N5, 20/N14, 21/S7 | M5 | not started |
| `26/U13` | Settings view, key editor with conflict check, theme preview | 16/C1, U1 | M2 | not started |
| `26/U14` | Desktop: sidebar, side panel, the same menu, composer, mouse table and connect flow | 22/D4a, U1–U13 | M6 | not started |
| `26/U15` | First run, hints, `/help`, tmux aliases | U7 | ~M1–M6 | not started |
| `26/U16` | **Usability passes**, one per milestone that adds interface (M1, M2, M3a, M5, M6), and a short one of five ta… | each milestone | M2, M3a, M3b | not started |

### 27 · Agent collaboration

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `27/K1a` | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, or… | 11/S2a, 17/F3, 14/A4 | M3a | not started |
| `27/K1` | Mail attachments: the message and its attachments committed as one record. `K1a` already delivers the `Attach… | K1a, 18/T4 | M3a | not started |
| `27/K2` | `attach` on `send` and `spawn`; forward; addresses for node objects with the rights check on every read. `att… | K1 | M3a | not started |
| `27/K3` | The recipient-can-read check for mentioned paths, against the recipient's effective worktree and shared-folde… | K1 | M3a | not started |
| `27/K4` | Branch attachments, read-only checkout as a worktree lease, review request and verdict objects, the optional… | K1, 18/W1b, 18/W2b | M3a | not started |
| `27/K5` | Team shared folder: creation, role rights, sandbox mount, archive (M3) | 18/T2, 18/W2a | M3a | not started |
| `27/K6` | Edit record per worktree, the overlap warning, claims (M3) | 14/A4a | M3a | not started |
| `27/K7` | Reading a teammate's pane and thread: grants, tool surface, the one-time grant (M3) | 14/A5, 14/A9 | M3a | not started |
| `27/K8` | Chips, previews and actions for attachments in both clients; drop-to-send (M3 terminal, M6 desktop) | K2, 26/U8 | M3a | not started |
| `27/K9` | Guests: inbox folder, `attach` on the MCP tools, schema compatibility (M4) | K2, 19/G3, 18/W2b | M4 | not started |
| `27/K10` | Attachments over the mesh: pull by hash, resume, git bundles (also for worktree hand-over with 18/T15c), per-… | K1, 20/N10 | M5 | not started |
| `27/K11` | Seven collaboration scenarios as scripted tests, part of M3a's exit (M3a) | K2 to K7, K13 | M3a | not started |
| `27/K12` | Rooms (after version 1) | K2 | M8 | not started |
| `27/K13` | Message kinds, receipts that say how a message landed, the wake budget, parked subagents revived by a message… | 18/T4, 17/F9 | M3a | not started |

### 28 · Android app

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `28/R0` | Spike: toolkit on Android; what cannot be Rust; an empty app built and installed from `rowan` (M4, first days) | 22/D0 | M4 | not started |
| `28/R1` | Connection and pairing: device key in the Android keystore, QR scan, the three words, reconnect (M4) | R0, 10/P5a | M4 | not started |
| `28/R2` | The overview screen with "needs you" first (M4) | R1, 23/V1 | M4 | not started |
| `28/R3` | The approval sheet: whole command or diff, Allow / Deny / reply, first valid answer wins (M4) | R2 | M4 | not started |
| `28/R4` | Agent pane: items drawn, composer with `/` and `@`, steer, queue, interrupt, drafts (M4) | R2, 26/U6 | M4 | not started |
| `28/R5` | Team tree and task board, read only (M4) | R2 | M4 | not started |
| `28/R5a` | Board, ticket and thread with posting | `31/A3`, `31/A4`, `31/A8`, R3, R5 | M4 | not started |
| `28/R5b` | The one question sheet for every `ask` (a ticket's, an artifact's, a taskless one): options, the recommendati… | `31/A4`, `14/A12`, R3, R5 | M4 | not started |
| `28/R6` | Notifications while connected; the foreground service for a watched session (M4) | R3 | M4 | not started |
| `28/R7` | Lifecycle: killed and restored, rotation, bad network, the back gesture (M4) | R4 | M4 | not started |
| `28/R8` | Usability pass with the owner on their phone (M4, end of the two weeks) | R2 to R7 | M4 | not started |
| `28/R9` | Mesh membership on the phone (M5) | R1, 20/N9 | M5 | not started |
| `28/R10` | Terminal panes with a key bar; the pane wall (M6, shared with the desktop) | R4, 22/D2a | M6 | not started |
| `28/R11` | Push when the app is closed (moved from M8): decide the route (a server of ours to Google's, or an open alter… | R6, R9, `20/N6`, `20/N7` | M4, M5 | not started |
| `28/R11b` | The app's side of push: register, show a notification with the app closed, open the question sheet at that qu… | R11, R5b | M4, M5 | not started |
| `28/R11a` | Attachments from the phone: a photo, a file, a share from another app | R4, 27/K8 | M8 | not started |
| `28/R12` | The artifact card on the phone: title, maker, version, summary, the text fallback and `sent/m`, and opening i… | `R5b`, `32/A1b`, `32/A2a` | M4 | not started |

### 29 · MCP

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `29/MC1` | Spike: compare official `rmcp` and our own Rust implementation behind our interface | O3, [02](../02-repo-and-toolchain.md) | ~M3b–M6 | not started |
| `29/MC2` | Legacy server stdio and lifecycle | MC8a, `17/F3` | M4 | not started |
| `29/MC2a` | Legacy Streamable HTTP sessions | MC2, `17/F3` | M4 | not started |
| `29/MC2b` | Modern server HTTP and stdio on the same endpoints | MC2a, MC8c, `17/F3` | M4 | not started |
| `29/MC2c` | Optional 2024 HTTP+SSE server | MC2a, N9 | M4 | not started |
| `29/MC3` | Tools and discover from the role manifest, including the board role's `seam_task_*`, `seam_post` and `seam_as… | MC2b, `19/G3`, `17/F3` | M4 | not started |
| `29/MC4` | Keyed retry and unkeyed duplicate guards | MC3, `11/S2`, `18/T4`, `18/T5` | M4 | not started |
| `29/MC5` | Serve resources, templates, prompts and completion | MC2b, `10/P4`, `18/T6`, `17/F3` | M4 | not started |
| `29/MC5a` | Server subscriptions, progress and logging | MC5 | M4 | not started |
| `29/MC5b` | Broker server requests for negotiated roots and sampling | MC5a, MC7, `17/F3` | M4 | not started |
| `29/MC6` | Serve tasks for waits and jobs | MC4, MC5a, `18/T8` | M4 | not started |
| `29/MC6a` | Expose the same dynamic run as a standard task | MC6, MC7, `18/T18`, `18/T19`, `18/T20` | M4 | not started |
| `29/MC6b` | Legacy server-initiated task requests | MC6, MC7, MC10a | M4 | not started |
| `29/MC7` | Serve form and URL elicitation, modern round trips and task input | MC6, `17/F5`, `17/F3` | M4 | not started |
| `29/MC8` | Client stdio, modern probe and legacy fallback | MC8a, MC8c, `14/A4`, `16/C4`, `17/F2`, `17/F3`, `17/F6`, `17/F7` | M3b | not started |
| `29/MC8a` | Shared legacy codecs and schema bounds | MC1 | M3b | not started |
| `29/MC8b` | Client legacy Streamable HTTP and old SSE fallback | MC8, `17/F3` | M3b | not started |
| `29/MC8c` | Shared modern codecs and negotiation | MC1 | M3b | not started |
| `29/MC8d` | Client modern HTTP and request routing | MC8b, MC8c, `17/F3` | M3b | not started |
| `29/MC8e` | Client catalogue reads and brokered tools | MC8d, `14/A4`, `17/F3` | M3b | not started |
| `29/MC8f` | Client subscriptions, caching and refresh | MC8e | M3b | not started |
| `29/MC8g` | Client progress, legacy ping and logging | MC8d | M3b | not started |
| `29/MC8h` | Optional roots and sampling for old servers | MC8e, `17/F3`, N10 | M3b | not started |
| `29/MC9` | Client forms and links in the terminal inbox | MC8e, `17/F5`, `26/U9` | M3b | not started |
| `29/MC10` | Client tasks and one durable completion wake | MC9, `11/S2` | M3b | not started |
| `29/MC10a` | Client-side 2025-11-25 task augmentation | MC10, `17/F3` and MC8h for sampling only | M3b | not started |
| `29/MC11` | HTTP OAuth discovery and authorization code by era | MC8d, `15/L17`, `15/L18a`, `17/F3` | M3b | not started |
| `29/MC11a` | OAuth registration order and CIMD publication | MC11, `17/F3` | M3b | not started |
| `29/MC11b` | Headless/client login command | MC11a, `15/L17b`, `17/F3` | M3b | not started |
| `29/MC11c` | OAuth client-credentials extension | MC11, `17/F3` | M3b | not started |
| `29/MC11d` | Enterprise-managed authorization extension | MC11, `17/F3` | M3b | not started |
| `29/MC12` | Modern OAuth resource server on loopback with test issuer | MC2b, `17/F3` | M4 | not started |
| `29/MC12a` | 2025-03-26 origin OAuth compatibility | MC2a, MC12, `17/F3` | M4 | not started |
| `29/MC12b` | Paired device TLS forward to loopback MCP | MC12a, `10/P5a`, `17/F3` | M5 | not started |
| `29/MC12c` | Opt-in HTTPS resource endpoint for unpaired hosts | MC12a, MC12b, `17/F3`, N11 | M5 | not started |
| `29/MC12d` | Mesh named port to loopback MCP | MC12b, `20/N11`, `17/F3` | M5 | not started |
| `29/MC13` | Serve configured MCP App resources and text fallbacks | MC3, MC5, `17/F3` | M4 | not started |
| `29/MC14` | Serve Events discovery and poll | MC5, `17/F3` | M4 | not started |
| `29/MC14a` | Events stream and heartbeat | MC14 | M4 | not started |
| `29/MC14b` | Events webhook delivery | MC14, MC12c, `17/F3`, `17/F8` | M5 | not started |
| `29/MC14c` | Serve Skills extension | MC5, `18/T14a`, `17/F3` | M4 | not started |
| `29/MC15` | Client App discovery and standard text fallback | MC8e | M4 | not started |
| `29/MC15a` | Conditional browser host page and scoped loopback bridge | MC15, N13, `17/F3` | M6 | not started |
| `29/MC15b` | Desktop App availability and text result | MC15, `22/D6` | M6 | not started |
| `29/MC15c` | Desktop form and URL elicitation | MC9, `22/D6` | M6 | not started |
| `29/MC15d` | Measure what text-only App use leaves out for N13 | MC15b | M6 | not started |
| `29/MC15e` | Conditional browser App handshake and calls | MC15a, `17/F3`, `17/F5` | M6 | not started |
| `29/MC16` | Consume Events poll/push under a wake policy | MC8f, MC11, `27/K13`, `17/F3` | M3b | not started |
| `29/MC16a` | Consume scoped Skills extension | MC8e, `18/T14a`, `17/F3` | M4 | not started |
| `29/MC16b` | Consume signed Events webhooks | MC16, MC12c, `17/F3` | M5 | not started |
| `29/MC17` | Seam extension for job and dynamic run operations | MC6a, `18/T19`, `18/T21`, `17/F3` | M4 | not started |
| `29/MC17a` | Seam extension for view and approval projections and wake receipts | MC7, MC13, MC14a, `18/T20`, `27/K13`, `17/F3` | M4 | not started |

### 30 · History and automation

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `30/H1` | Spike before-image latency, storage and retention | `11/S2a`, `17/F3`, `17/F6` | ~M3b–M8 | not started |
| `30/H2` | Scoped before-image refs, reservation and expiry | H1, `11/S2a`, `17/F3`, `17/F6` | M3b | not started |
| `30/H3` | Before- and after-image hooks for normal file tools | H2, `14/A3`, `14/A4a`, `17/F3`, `17/F6` | M3b | not started |
| `30/H4` | Build inverse preview, classes and conflict checks | H3, `17/F3`, `17/F6` | M3b | not started |
| `30/H5` | Apply checked inverse and recover interrupted apply | H4, `11/S2b`, `17/F3`, `17/F5`, `17/F6` | M3b | not started |
| `30/H6` | Native undo action and coverage labels | H5, H33, `26/U1`, `26/U9` | M3b | not started |
| `30/H8` | Paged read-only native thread history | `10/P4`, `11/S5`, `14/A1`, `27/K1` | M3b | not started |
| `30/H11` | Git turn checkpoints and coarse reverse diff | H5, H33, H34, `18/T11`, `27/K6`, `17/F3`, `17/F6`, `17/F7` | M7 | not started |
| `30/H12` | Spike possible staged shell contract, after version 1 | H11, `14/A5`, `17/F3`, `17/F6`, `17/F7` | ~M3b–M8 | not started |
| `30/H13` | Fork a verified item or boundary into a new workspace | H11, H16, H16a, `14/A1`, `16/C2`, `18/T3`, `17/F3`, `17/F6` | M7 | not started |
| `30/H14` | Spike optional copy-on-write on Linux and WSL2, after version 1 | H16a, `17/F3`, `17/F6`, `17/F7` | ~M3b–M8 | not started |
| `30/H15` | Admit and recover speculative groups using existing workflow and swarm | H13, `18/T8`, `18/T18`, `17/F3`, `17/F6`, `17/F7`, `17/F8`, `17/F9` | M7 | not started |
| `30/H16` | Materialise a manifest through the Git worktree lease | `18/T11`, `17/F3`, `17/F6`, `17/F7` | M7 | not started |
| `30/H16a` | Bounded private copy of the verified Git manifest | H34, `17/F3`, `17/F6` | M7 | not started |
| `30/H17` | Test judge with pinned command and success paths | H15, `14/A5`, `17/F3`, `17/F6`, `17/F7` | M7 | not started |
| `30/H18` | Read-only model judgment and one durable decision | H17, `27/K4`, `17/F3`, `17/F6`, `17/F7`, `17/F9` | M7 | not started |
| `30/H19` | Winner hand-over and loser lifecycle | H18, `27/K2`, `27/K4`, `17/F3`, `17/F6`, `17/F7` | M7 | not started |
| `30/H20` | Side-by-side comparisons and human choice | H18, H19, `26/U10` | M7 | not started |
| `30/H21` | Rule schema and first-open discovery | `16/C1`, `16/C2`, `16/C3`, `26/U1`, `17/F3`, `17/F6` | M6 | not started |
| `30/H21a` | Rule enable and user-level scoped exceptions | H21, H35, `17/F3`, `17/F5`, `17/F6` | M6 | not started |
| `30/H21b` | Self-wake in the native pane tool | H21a, `14/A5`, `18/T5`, `17/F3` | M6 | not started |
| `30/H22` | Durable cursor and firing job admission | H21a, `11/S2b`, `11/S3`, `18/T8`, `17/F3`, `17/F6` | M6 | not started |
| `30/H23` | End-to-end cause, caps, spending and dry run | H22, `27/K13`, `17/F9` | M6 | not started |
| `30/H24` | Typed notices, mail, scoped wake and inbox suggestion | H21b, H23, H26, `18/T5`, `23/V8`, `17/F3` | M6 | not started |
| `30/H25` | Spawn with permitted trigger evidence | H24, H26, `27/K2`, `17/F3`, `17/F6`, `17/F7` | M6 | not started |
| `30/H25a` | Brokered command action from eligible triggers | H24, H26, `14/A5`, `17/F3`, `17/F5`, `17/F6`, `17/F7` | M6 | not started |
| `30/H26` | Verified exit and bounded pane match events | H22, `12/M11`, `12/M12`, `23/V7` | M6 | not started |
| `30/H27` | Approval deadline subscriptions and scheduled time slots | H23, `17/F5` | M6 | not started |
| `30/H28` | Scoped filesystem notifications | H23, `16/C3`, `17/F3`, `17/F6` | M6 | not started |
| `30/H29` | Rule list, status and receipts in the overview | H24, H25, H25a, H27, H28, `26/U14` | M6 | not started |
| `30/H30a` | Desktop undo and native thread history controls | H6, H8, `26/U14` | M8 | not started |
| `30/H30b` | Desktop candidate comparison | H20, `26/U14` | M8 | not started |
| `30/H32` | Qualify an optional copy-on-write backend | H14, H16a, `17/F3`, `17/F6`, `17/F7` | M8 | not started |
| `30/H33` | Scoped history purge and recovery fences | H2, `17/F3`, `17/F6` | M3b | not started |
| `30/H34` | Spike Git checkpoint diff-and-pin cost after a build | H1, `18/T11`, `17/F3`, `17/F6`, `17/F7` | ~M3b–M8 | not started |
| `30/H35` | Node action handler table from the shared registry | `26/U1`, `17/F3`, `17/F5` | M6 | not started |

### 31 · Work and context

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `31/A1` | Creates `seam-team` and its README. Board and ticket records: board, members, the folder rule, settings; fiel… | 11/S2d, 11/S5, 10/P4, 17/F3 | M3a | not started |
| `31/A2` | `seam board` and `seam task` commands; native `task_*` (new fields) and `post`, in `seam-team` · 2 days | A1, A3, 14/A12 | M3a | not started |
| `31/A3` | Posts: board thread and ticket threads; mentions as follow-up, with the local wake limit; read cursors; attac… | A1, 27/K1a, 14/A9 | M3a | not started |
| `31/A4` | `ask` on boards: `task`, `audience` and `attach`; answer posted on the ticket, cancel on close, relabel on re… | A3, 14/A12, 17/F5, 27/K1a | M3a | not started |
| `31/A5` | Badges and `next`; start-up reconciliation to `interrupted`; quiet that respects `waiting_*`; "needs you" ent… | A1, A4, 23/V3, 14/A3 | M3a | not started |
| `31/A6` | The work card and the board line for agents in a board's folder; `task_read {view: context}` with label descr… | A1–A4, 14/A6 | M3a | not started |
| `31/A7` | Terminal `/tasks` pane and ticket pane with its thread, with keys for create, assign, claim, accept (one card… | A1, A4, A5, 23/V1, 13/T4, 13/T13a, 26/U9 | M3a | not started |
| `31/A8` | Board thread pane; `/task add`, `/task idea`, `/post`, `/attach` (template with brief); the "since I last loo… | A3, A7, 26/U7, 23/V2 | M3a | not started |
| `31/A9` | `attachment_read` returns an image block to image-capable models, otherwise metadata, a path and the reason;… | 27/K1a, 15/L25, 14/A6, 14/A4a | M3a | not started |
| `31/A10` | First-slice scenario suite: the sentences of "What the operator gets" end to end on one node; counted trackin… | A1–A9 | M3a | not started |
| `31/B1` | Teams on boards, amends `18/T6`: a team created on a board, or without `--board` (it uses the board of the fo… | A1, A2, 18/T1, 18/T6 | M3a | not started |
| `31/B2` | Board search: substring over the projection · 1–2 days | A1, A3 | M3a | not started |
| `31/B3` | Questions: "lead first" with a timeout, where the node forwards the same approval (same id) to the lead and t… | A4 | M3a | not started |
| `31/B4` | `task_claim {worktree: auto}`: reserve the `18/W1b` lease (`creating`), then claim. A lost race releases it t… | A2, 18/W1b, 18/W1c, 18/W2a | M3a | not started |
| `31/B5` | Per-label counts and the label view · 1–1.5 days | A1, A7 | M3a | not started |
| `31/B6` | Guests: `seam_task_*`, `seam_post` and `seam_ask` registered into the board role's MCP manifest (the role is… | A2–A4, 29/MC3, 19/G3 | M4 | not started |
| `31/B7` | `board/export` to Markdown on demand (N20) · 1–1.5 days | A1, A3 | M4 | not started |
| `31/S1a` | GitHub link facts: read-only, explicit links only, head SHA and time observed, the "on old head" staleness. D… | A1, A5 | M4 | not started |
| `31/S1b` | Merge suggestions on `next`, accepted by the ordinary `accept` or dismissed (`task_update {dismiss}`, key `d`… | S1a, A7 | M4 | not started |
| `31/S2` | The workflow file of this repository for the procedure of [06](../06-build-process.md) on the generic runner:… | 18/T9, 18/T10, 27/K4, S1a, S1b, 02/S2 | M4 | not started |
| `31/B8a` | Replicas: a member node keeps a read replica by subscription, with its age · 2–3 days | A1, A3, 18/T15a, 20/N4 | M5 | not started |
| `31/B8b` | Remote writes: `pending` and `conflict` · 2–3 days | B8a, 27/K10 | M5 | not started |
| `31/B9a` | A home that sleeps · 2 days | B8b | M5 | not started |
| `31/B9b` | `board move --to <node>`: fence, ship records and blobs, new incarnation, redirect · 2–3 days | B9a | M5 | not started |
| `31/B9c` | Promoting a replica with the home epoch fence · 2 days | B9b | M5 | not started |

### 32 · Artifacts

| ID | Package | Needs | Milestone | State |
|---|---|---|---|---|
| `32/A1a` | Types and publish: `Artifact`, `Version`, `QuestionSet`; `ArtifactId`; `Attachment.kind::Artifact`; `artifact… | `10/P1`, `14/A12`, `27/K1a`, `11/S2a`, `17/F3` (the store budget is a… | M3a | not started |
| `32/A1b` | Read, withdraw and delete: the text fallback, `artifact/list`, `artifact/read` (files by range) and `artifact… | `32/A1a`, `23/V3`, `14/A12`; the mention interface of `26/U8` | M3a | not started |
| `32/A2a` | What the artifact adds to `14/A12`: the stale rule (nothing accepted against a withdrawn `ask`), revival of a… | `32/A1a`, `14/A12`, `27/K13`, `18/T4` (the lead notice, with a team o… | M3a | not started |
| `32/A2b` | Versions: the life of a version's `ask`, what makes a question unchanged, the offers on a new version, the *u… | `32/A2a`, `32/A1b` | M3a | not started |
| `32/A3a` | The card, the question panel, *Paste answers*, Save and send, the composer hook that absorbs an answers block… | `13/T9`, `13/T10`, `13/T13a`, `26/U9`, `32/A1b`, `32/A2a`, `14/A8`, `… | M3a | not started |
| `32/A3b` | The read-only preview: `seam-preview`, `seam-sys::open_url` and its can-open check, the scripts rule, the Ope… | `32/A1b`, `15/L3`, `seam-sys`'s rules | M3a | not started |
| `32/A3c` | The artifacts list: `seam artifacts` and the menu entry, the first screen of a client paired with the artifac… | `32/A1b`, `32/A3a` | M3a | not started |
| `32/A3d` | The opt-in browser test: the WebDriver client, the hostile fixture, the results record, the prerequisites row… | `32/A3b` | M3a | not started |
| `32/A4` | The M3a scenario: the exit check and walk-throughs 1 and 3 end to end on one node, with no team and no board… | `32/A1a` to `32/A3c` | M3a | not started |
| `32/A5` | Shares and the node endpoint on loopback or a Unix socket, behind the operator's proxy (M5b, 3 days) | `32/A1b`, `32/A3b`, `20/N1`, `20/N17`, `17/F5` | M5 | not started |
| `32/A6` | The script-free answer page for a PC that runs nothing. **Unscheduled: the owner's decision N29; if built, af… | `32/A5` | ~M3a | not started |
| `32/A7` | Folder pages: a version of many files with relative links and images, as the sample `index.html` has. **Unsch… | `32/A3b`, `32/A3d` | ~M3a | not started |
