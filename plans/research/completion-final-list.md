# Seam completion · Final package list

This is the application list for the [phase 4 rulings](../tasks/completion-4.md) against the area files at `0e1aad9`. It supplies **173 added definitions and 97 replacements** in the checker’s input. The existing 477 IDs remain scheduled. Seven of the added definitions make existing documentation assignments visible to the checker. Reuse its existing issue where present.

## Applying the rows

Keep all other packages. Match on the full ID, even where the current first cell omits the area. Replace complete rows in place. Paste new rows in the named file under `## Work packages`, within a five-column table headed as shown. Keep its existing heading and separator if extending it. Copy only the rows, excluding change notes. Preserve the literal em dash and escaped pipes. Use the full IDs below unchanged.

- **Area 31** also takes `02/S2` and all three mirror replacements. A mirror repeats its canonical row and makes no extra package.
- **Area 36** takes two tables. The first holds Q rows. The second holds ten B rows and ten X rows. Leave `02/B1` in 18. Keep both tables before the next level-two heading.
- The final `## Package index` section goes in 04 as a whole. The level lists are scheduling information outside the index.
- Every estimate covers author work for one row. A day of use, a trial, a nightly run or an owner decision is a separate condition. Follow 06 for reviews and any combined assignment. No duration assumes batching.

## Removed and renamed work

No merged area package is deleted or renamed. The merged #71 splits stand. `32/A7` moves from unscheduled prose into the M6 table. Leave `32/A6` unscheduled under N29. The proposed editor IDs `34/E1–E3` now belong to 37. The five proposed areas start from the tables here. Gaps in their numbering are deliberate.

| Earlier proposal | Destination or disposition |
|---|---|
| 33/M2, M7, M10, M15, M16 | 33/M1 adoption, 31/A11 evidence on A6, 18/T18 bounded insertion, T21 with 33/M9 and M14 for status, 16/C16–C19 for setup |
| 33/M17, M19, M21, M27, M28 | 02/B11 and 31/S2 for review procedure, 29/MC18 for outside leads, 31/B10 and 27/K14 for remote claims and review, 30/H25 for authorized local recurrence only |
| 34/C14, 35/S19a | 34/C15 with 18/T15d for current home rights, 35/S19 for promotion and retry |
| 36/Q5, Q7, Q17, Q23, Q24 | 36/Q25, 11/S21 with 26/U16a, 26/U16e, 31/B9c with 35/S19 and 36/Q16, 36/Q20 respectively |
| Alternative proof, vault and release IDs | Use 14/A13 and 33/M3–M5 for one execution record and its evaluation, 35 for custody and 36 for qualification. 18/T22 remains job admission |

## Existing issue ownership

| Existing issues | Package in the same order |
|---|---|
| #34, #36, #38, #42, #45, #44 | 02/B2, B3, B4, B5, B6, B7 |
| #52, #54, #55, #83, #84 | 11/S14, S15, S16, S17, S18 |
| #72, #79, #77, #78 | 12/M16, M17, 24/W11, W12 |
| #80, #81, #41, #74 | 03/X8, X9, 17/F12, F13 |
| #35, #65 | 02/B1 in 18, then the checker already merged by #71. 02/B9 extends that checker |

These are work assignments. Only the tested change and its approval can close an open issue.

Corrected in the review of this plan: #50 was listed here for `19/G20` (and stands in that row below, which is kept as the planners wrote it). It is not that package. It asks for two changes of plan text in 29 and `19/G18` and stays open for them; `19/G20` gets its own issue ([areas/19](../areas/19-guest-agents.md)).

## 02 · `02/S2` in `plans/areas/31-work-and-context.md`

Replace the existing row in area 31. Leave `02/B1` in area 18 unchanged.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 02/S2 (M4) | `cargo xtask tasks-import`, validate the [package tables and milestone lists](../README.md#package-tables-and-milestone-lists), then import through the board protocol, keyed by package id and idempotent. Use the same parser as the plan check. There is one ticket per package, including one per ID in a shared row, and the ticket records the milestone and the needs, including which ones are interfaces. This row defines `02/S2` · 3 days | xtask | 31/A2, 02/B9 | A fixture with a mirror, a shared row, a bare ID, an interface and an empty needs list makes exactly the expected tickets and edges. On the real tables, a clean import makes one ticket per package with the plan's milestones and edges, and importing twice changes nothing. A broken plan, including an undefined need, is refused with file, line and ID before any ticket is written. Drop a second table, shared ID or outside-area row in a fixture. Detect the loss before writing. Two imports at one revision produce identical tickets. |

- `02/S2` — Read all registered package tables and detect omissions before the first write.

## 02 and 03 · Second table in `plans/areas/36-qualification-release-support.md`

Add all 20 rows as **area 36’s second table**, still under `## Work packages`. The checker reads the area files. Keep 02 and 03 as the ID prefixes. X1 through X7 already describe work in the documentation plan. These are their checker definitions, not new assignments.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 02/B2 (M0) | Survey native dependencies and cost across all candidate stacks for O3 (#34) · 2 days | xtask | — | For each TLS, SSH, QUIC and GUI candidate list transitive native code and control lost. Compare Linux, musl and Windows builds and throughput, record owner ruling separately. Plant an undeclared native build dependency and require the scanner to name its transitive owner. |
| 02/B3 (M0) | Fetch pinned sources and verify revisions with `cargo xtask refs` (#36) · 1 day | xtask | — | Local fixture rejects changed revision and dirty target. A second fetch changes nothing. Default checks never fetch or build references. |
| 02/B4 (M0) | Generate the plan overview with `cargo xtask overview` from the package checker’s graph (#38) · 1 day | xtask | 02/B9 | Two tables, mirrors and multiple IDs render once each. Changing an edge changes the page and fails freshness. |
| 02/B5 (M0) | Build the Linux musl node on each pull request and check static linkage and startup (#42) · 2 days | xtask | 11/S1 | Test the static target in CI. Reject a binary with a dynamic interpreter. Run a musl smoke target until the node binary exists, then require that binary and its clean startup. A missing required target fails. |
| 02/B6 (M0) | Assign every pinned cargo tool in 02 its owner issue and installation check (#45) · 1 day | xtask | — | Match each tool in 02 to an invocation, installation check and owner issue. Remove one pin or map entry and fail. |
| 02/B7 (M0) | Match 02’s setup and repair guide to the actual pinned tools (#44) · 1 day | xtask | 02/B6 | Extract the required-tool table on a clean home, simulate missing tools and verify every repair instruction and version. |
| 02/B8 (M0) | Verify test target discovery and reject orphan sources, hidden suites and stub handlers in CI · 2 days | xtask | 02/B6 | Compare compiled targets and discovered cases to an independent list. Reject orphan sources, hidden required tests, unexplained broad allowances, unreachable benches and empty runs. Remove a registered test module and replace a reachable command by a no-op. Each must fail independently. |
| 02/B9 (M0) | Extend the merged package checker with an independent inventory of areas, build and documentation IDs, table coverage and mirror checks · 2 days | xtask | 03/X1 | Parse shared rows, both 18 tables, every 02 and 03 definition and the desktop mirrors. Drop a whole table and its index entries or swap equal counts. Both fail. Reject a broken ID, cycle, inversion, duplicate and invalid interface marker independently. |
| 02/B10 (M0) | Pin task, executable, argv, fixtures and observable outcome outside the candidate · 3 days | xtask | 02/B8, 02/B9 | A candidate replacing the checker, narrowing arguments, editing fixtures or skipping a required platform cannot supply a passing required result. Review a changed oracle independently before use. |
| 02/B11 (M0) | Generate neutral review briefs and a queue of eligible current heads as soon as local and hosted checks pass · 3 days | xtask | 02/B10 | Replay a rebase, stale checks, missing reviews, invalid stand-ins and a stopped nightly. Only eligible independent reviewers get identical sealed inputs. A third waiting green head stops new assignments on the track. A changed head blocks the final recommendation until current evidence returns. Never merge from this command. |
| 03/X1 (M0) | Build the book skeleton, `cargo xtask docs` and CI as specified in 03 · 2 days | xtask | — | Build the book from an empty workspace in CI. A removed required page breaks the build. |
| 03/X2 (M0) | Generate CLI, protocol, config, tool, action and command references. Compare registrations and run `cargo xtask check-generated` in CI · 2 days | xtask | 10/P6, 03/X1 | A listed but unreachable fixture method or command, missing page or stale schema fails. New registrations must add a success and refusal case. Change a doc comment without regenerating and omit a method permission. Each fails. |
| 03/X3 (M0) | Run documentation examples in an isolated temporary home and parse illustration blocks · 2 days | xtask | — | Exercise a working example and its expected error. A misspelled flag in an illustration fails the check. |
| 03/X4 (M0) | Compile the skill index and ship `seam skill list`, `seam skill show`, `seam help` and `seam docs` offline · 2 days | xtask, seam | 03/X1 | Unset provider credentials and unplug the fixture transport. All six legacy names resolve, unknown names fail, and embedded help works from a copied binary. |
| 03/X5 (M0) | Create the decision record template under `docs/decisions/` and record settled choices from 05 · 1 day | xtask | — | Every settled decision links to its record. A missing record or unresolved question presented as settled fails the coverage check. |
| 03/X6 (M0) | Provide repository instructions in `AGENTS.md` and the crate README template · 1 day | xtask | — | From a clean checkout a contributor can locate the crate rules, checks, test locations, dependency limits and review sequence. Flag an omitted section. |
| 03/X7 (M0) | Seed `docs/parity.md` from section 3 of the tmc study with owner area, milestone and deterministic test per row · 2 days | xtask | — | Every source row has a mapping. A skipped test cannot close a row. Vendor paths require a dated live result for the installed version and platform. |
| 03/X8 (M0) | Publish the measured build capacity, command limits and troubleshooting guide (#80) · 1 day | xtask | 02/B1, 03/X1 | Runnable examples distinguish wrapper admission and uncontrolled commands, and match measured caps. |
| 03/X9 (M0) | Pin mdBook for clean local and CI documentation builds (#81) · 1 day | xtask | 03/X1 | Fresh docs build uses the pin. A conflicting local version gives a reproducible diagnosis. |
| 03/X10 (M4) | Exercise the contributor guide on one complete ticket under 06 · 2 days | xtask, seam | 03/X3, 31/S2, 36/Q4 | A newcomer uses a clean clone and the shipped guide to prepare a change, run checks and follow a fixture PR through both independent reviews, a finding, a rebase and final review. A stale approval blocks the rehearsal. |

- `03/X2` — Bind generated reference coverage to the live callable registrations and permission checks.
- `03/X4` — Exercise the compiled skill aliases and help offline.

## 10 · `plans/areas/10-protocol.md`

Replace `10/P7`, `10/P9`, `10/P8`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 10/P7 (M0) | Test client, scripted fake node and independently replayable transcript for first TUI and extension tests · 3 days | proto | 10/P3 | Used by the first `seam-tui` and `seam-ext` tests. A missing reply, reordered mutation, stalled stream or false success fails before the first real client exists. |
| 10/P9 (M5a) | Check compatibility in both directions from the first signed pair of client and node builds · 2 days | tests, proto, xtask | 36/Q15 | Runs in CI from the first tagged release. Before the first tag use two staged versioned artifacts. Exercise attach, omitted capabilities, approval, disconnect and incompatible mutation refusal. Replace the baseline with the last signed build once available. |
| 10/P8a (M5a) | Direct binding of pane and agent subscriptions for static peers · 2 days | proto, net, node | 20/N4, 10/P5a, 11/S21, 13/T17 | Over a real direct link resume a pane and a thread. A revoked delegate cannot write. Drop a receipt, reconnect and observe one committed input. No coordinator or relay. |
| 10/P8 (M5b) | Extend P8a’s direct QUIC stream binding with the relayed stream fallback from area 20 (`20/N9`) and request forwarding with signed delegations · 2 days | proto, net, node | 10/P4, 10/P5a, 20/N3, 20/N9, 10/P8a | E2e over a direct link and over the relay with UDP blocked, attach from node A to a pane on node B, kill the link, reattach with the cursor, no committed event missing. A retried mutation commits once. A forged or replayed delegation is refused. Run the direct suite unchanged through the relay with UDP blocked. Revoke access between path change and reattach. No grant widening. |

- `10/P7` — Expose an independently replayable transcript. Omit an event and fail reconciliation.
- `10/P9` — Check both directions at the first signed builds. Repeat from every tag.
- `10/P8` — Extend the direct binding to relay and routed delegations.

## 11 · `plans/areas/11-node-and-store.md`

Replace `11/S2d`, `11/S7`, `11/S8`, `11/S13`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 11/S16 (M0) | Bound committer admission by queued bytes and count (#55) · 2 days | store | 11/S2 | Stall a sync and exceed the count and byte limits. Memory stays bounded, refusals are explicit and accepted requests drain once. |
| 11/S2d (M0) | At G1 test input acceptance, turn end with mail and wake, task claim and approval answer across S2 through S2c. Inject faults at each write, sync and reply. Race claims and answers in one batch · 3 days | store | 11/S2a, 11/S2b, 11/S2c | The oracle holds in every run, acknowledged is durable, each operation commits at most once, a retry gets the first result. Compared against the same four on the embedded database used as the journal. Results in `docs/decisions/`. Replay both record versions, every torn prefix, corruption and unknown versions. Retry after lost replies and failed syncs. A started external effect remains unknown. An old idempotency key cannot act under a restored incarnation. Cross-read the #57 and #59 boundary fixtures. |
| 11/S17 (M0) | Use a typed CommitResult at the durable commit boundary (#83) · 1 day | store | 11/S2b | Same-key replay returns the first typed outcome. Wrong payload, conflict and failed sync cannot look committed. |
| 11/S14 (M0) | Move the store’s filesystem operations into seam-sys (#52) · 2 days | sys, store, node | 11/S2a, 10/P5 | Inject short write, failed sync and lost rename. Reopen the real store and compare with the fault model. Lint direct store file access. |
| 11/S18 (M0) | Validate raw payloads before recording or projecting them (#84) · 2 days | store | 11/S17 | Decode legacy records, refuse an invalid payload before staging and prevent a malformed field from changing the projection. |
| 11/S15 (M0) | Separate the configured node display name from stable identity (#54) · 1 day | node, sys | 11/S1 | Two configured display names collide without aliasing identities. Restart on a renamed host preserves local ownership. |
| 11/S7 (M1) | Store typed node keys and credential handles behind a protected backend with disjoint namespaces · 3 days | store, sys | 11/S1, 11/S2a | Keys never appear in logs, events, snapshots or process arguments (test greps a full run). Swap a project handle into a provider call, restore a stale file or lose the keyring. No fallback to plaintext or export of key material. |
| 11/S8 (M1) | Node log, metrics and offline `seam doctor` with the machine checks from [02](../02-repo-and-toolchain.md) and store checks · 2 days | node, sys | 11/S3 | Start on a fresh home without provider credentials or a running node. Identify every missing kernel feature, suggest the exact repair and label live-only probes unavailable. |
| 11/S13 (M1) | Planned upgrade through the holder with `seam node restart` · 2 days | node, sys | 11/S12a, 13/T1, 13/T6 | Run vim and a build in panes through 100 planned restarts. Log in through the host's sshd and attach the local Seam client to a pane. On each restart the SSH session stays up, the client's attachment drops and the client automatically reconnects from the saved cursor and reattaches to the same pane. Check process identity, contents and input after every handoff. |
| 11/S24 (M2) | Authenticated status and bounded audit observations · 2 days | node, store | 17/F10, 11/S5, 35/S9 | Lose audit durability during a grant. Refuse that operation and expose read-only state. Real and rebuilt views show the same reason and never include raw secret values. |
| 11/S8a (M2) | Preview and export an explicitly selected incident bundle with `seam doctor --bundle` · 2 days | seam, node, sys | 11/S8, 11/S3, 11/S24, 35/S11 | After a synthetic panic inspect the proposed entries offline. Exclude prompts, raw logs, pane bytes, credentials and sealed material. No upload. A revoked reader or unavailable filter cannot export protected data. |
| 11/S21 (M2) | Join attach on pane, inbox, grants and attempt after a drain or crash · 3 days | node, client | 14/A9, 17/F5, 23/V3, 11/S6, 11/S12, 13/T16 | Attach during an approval and a resize on separate windows. Kill after answering and restore a slow subscriber. Exactly one current screen, attempt and answer without exposing another draft. |

- `11/S2d` — Include restored incarnations and the #57/#59 cross-version boundary at G1.
- `11/S7` — Typed node handles with separate namespaces and refusal of wrong-kind use.
- `11/S8` — Offline diagnostics without node or login. Mark live-only checks unavailable.
- `11/S13` — Keep the host's sshd session alive and reattach the local Seam client automatically. `21/S12`, `13/T13b` and `13/T15a` test a dropped Seam login in M7.

## 12 · `plans/areas/12-multiplexer.md`

Replace `12/M11`, `12/M14`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 12/M11 (M1) | Capture command panes, `pane/open { kind: Command }`, offsets, status, stable block ID, authenticated launch and input provenance, proof class and byte ranges with gaps. Keep guessed marks as hints. Check `pane/send` outcomes and `expect` guards. Measure optional `assets/shell/` markers against process-owner evidence using captured fixtures for O4/N3. Ship snippets only with the owner's approval · 3 days | mux, vt | 12/M7 | Two identical commands run back to back give two exact outputs and two statuses. A forged launch identity is refused. Authenticated input from a guest or another person keeps its own provenance and does not change the output range or reaper status. A full-screen program's alternate-screen output is read back byte-exact. With `recording: off` the read says `complete: false`. A forged mark has the hint class and never produces a process-owner exit or a verified command block. Report what the marked traces add over the same unmarked traces for the owner's M1 decision. A stale `epoch` is refused. Record false matches and misses per shell for both marked and unmarked traces. Verify spawn_offset, exit_offset and each Written, Consumed and NotEstablished receipt against the process-owner ranges. |
| 12/M14 (M1) | Rust corpus and differential harness studying the barriers in tmux's `bench/common.inc` and `pane.inc` (wait-for barrier plus DSR reply `ESC[1;10R`), record the vendor CLIs, `xtask corpus` · 2 days | vt, mux, xtask | 12/M4 | `cargo nextest run --features corpus` replays the 17 tmux recordings and 5 vendor recordings against committed golden grids. `tests/interop/tmux_diff.rs` reports zero differing cells or lists them in `tests/corpus/term/deviations.md` with reasons. Corrupt one grid cell and omit one trace record. Both controls must fail with the first divergent position. |
| 12/M16 (M1) | Limit terminal history bytes independently of line count (#72) · 1 day | vt | 12/M4 | Feed wide and combining characters to exceed bytes below the line limit. Bound memory and expose the truncated range. |
| 12/M17 (M1) | Carry portable working directories through pane creation (#79) · 1 day | mux, sys | 12/M7, 24/W11 | Round-trip non-UTF names and a different host syntax. Fail unmappable execution without changing the working directory. |
| 12/M18 (M5b) | Mix local and remote pane subscriptions in one layout · 3 days | mux, client, node | 20/N18, 12/M10, 13/T6 | Three nodes, one slow client, relay switch and remote focus loss. Assert source-owned size, current screen, input receipt, missing display events and no replayed keystrokes. |

- `12/M11` — Record O4 guess and mark error rates per shell with command attribution tests.
- `12/M14` — Corrupt one cell and one recorded sequence to test the differential harness.

## 13 · `plans/areas/13-terminal-client.md`

Replace `13/T8`, `13/T9`, `13/T15`, `13/T13b`, `13/T15a`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 13/T8 (M1) | Build menus and a live-preview picker from the list panel. Add an argument prompt with hints, confirmation and messages. Share the command parser with the binary. Complete local commands in the tmux preset’s `:` prompt against the `26/U1` descriptor interface shared with `18/T12` (name, typed arguments, help and dispatch target). Use a fixture catalogue in the picker until `15/L9`. In M2, `26/U7` checks the selected model route on the submitted request and `13/T17` completes a turn through it · 2 days | tui, client, seam | 13/T5, 26/U1, 13/T13a | Run `:split -h`, `:kill-window` with confirmation and the model picker in the headless driver. Complete installed actions and fixture targets only. Reject unknown actions and invalid arguments. Check that hints and completion agree with the binary. |
| 13/T16 (M1) | Discover or start one node, attach two terminals, detach and resume after restart · 3 days | seam, tui, node | 13/T7, 13/T8, 26/U2, 26/U3, 26/U4, 12/M12, 11/S13, 11/S1, 11/S4, 11/S8, 10/P7 | Start in a new home, launch a real interactive program, detach and reattach from two clients with different sizes. Verify cursor, input owner, layout and command output after restart where supported. |
| 13/T9 (M2) | Transcript model, drawing and interaction handlers tested through the headless driver in `26/U9`. Render text, markdown, reasoning, tool calls with verbosity and a link to the command pane, file changes, approval and question cards with buttons and keys, and a local inbox over `23/V3`. Support fold and unfold, open file, copy, edit and resend, fork from here and follow-scroll · 3 days | client, tui | 14/A9, 13/T4, 17/F5, 23/V3, 23/V6 | `insta` snapshots at 80 and 40 columns for a fixture thread with every item kind and its local inbox. A 10,000-item thread lays out in under 5 ms from the cached prefix. Drop and reorder events in the delivered stream. Recover from the cursor or show a visible gap without duplicate items. |
| 13/T17 (M2) | Share request preparation in the resident and standalone paths. Keep stores separate · 2 days | seam, tui, node | 13/T10, 14/A10, 11/S21, 14/A12, 14/A7, 14/A19, 18/W3a | Start in a trusted project, steer from the second client, answer a question after restart. Check typed events and final disk contents against exec. Account-free help and login discovery work offline. Select a production model route from the real `15/L9` catalogue in the `13/T8` picker and complete one turn through that route. Run an admitted test after editing and check that the resumed thread retains the right approval and command outcome. |
| 13/T15 (M5) | Build the M5 connect view for `26/U12`, with link state beside the node name in the tab bar, known machines, the add-machine checklist and pairing codes. Extend `20/N5a`’s `seam pair` and `seam join` to mesh enrollment with coordinator discovery. Add `seam @node`, `seam node add` and `seam ssh`. `13/T15a` adds the M7 panel for access from another device · 3 days | tui, client, seam | 13/T8, 13/T12, 20/N5, 20/N14, 21/S3, 21/S7 | Run every connecting row of area 26 available by M5 from a clean machine and record the time. Each of ten injected failures names the fix. The connect view and CLI show the same invitation. Verify half-block QR rendering and repeat local pairing without a coordinator. |
| 13/T13b (M7) | Run the ordinary headless terminal client as the SSH session program. The node starts a sandboxed child per login bound to the channel, with a short-lived client credential scoped to that person. Keep terminal UI out of the node process · 3 days | tui, client, seam | 13/T12, 13/T13a, 21/S12, 11/S13 | Compare grids from a stock SSH login to Seam’s server and the local client for the same fixture. Two stock clients keep independent views and losing one leaves the other intact. List what the child holds and check that only its credential gives it node access. Record the cost per login including one process and one connection. Run `seam node restart` with a login attached to a pane. The SSH session drops. Log in again, reattach and find the same pane, contents and running process. |
| 13/T15a (M7) | Extend the connect view with the stock-SSH instructions and key enrollment for Seam's built-in SSH server · 2 days | tui, client | 13/T15, 13/T13b, 21/S11 | From the displayed command a stock SSH client attaches to the intended session. Invalid or revoked credentials are refused and the connection remains scoped to its principal. Repeat the `21/S12` restart test with the displayed command and verify that a fresh login reaches the unchanged pane. |
| 13/T18 (M8) | Exercise the editor bridge across a real worktree handoff and return to a finding · 2 days | seam, client | 13/T17, 33/M14, 37/E2, 37/E1 | From an installed editor send a selected revision to a scoped task. Move the worker, jump back to the corresponding finding and preserve reader scope. Deny an unsaved or stale selection even when both copies have the same file name. Run the handoff through both the `37/E1` stdio bridge and the `37/E2` language server. Compare the ticket, revision, finding and refusals across both paths. |

- `13/T8` — Use `26/U1` descriptors and run fixtures through `13/T13a`. Check production selection in `26/U7` and a full turn in `13/T17`.
- `13/T9` — Feed the transcript a delivered stream and test event recovery here. `26/U9` drives the handlers by key and mouse.
- `13/T15` — Extend the M2 pairing commands and QR display to the mesh and the connect view.
- `13/T13b` — Drop a Seam-hosted SSH login on node restart and verify the reattached pane on a fresh login.
- `13/T15a` — Repeat the `21/S12` restart test with the displayed stock SSH command.

## 14 · `plans/areas/14-agent-core.md`

Replace `14/A2`, `14/A4`, `14/A3`, `14/A6`, `14/A12`, `14/A4a`, `14/A7`, `14/A5`, `14/A10`, `14/A11`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 14/A2 (M0) | The loop against the fake provider, streaming, tool batches, both queues, interrupt, dispositions · 3 days | agent, llm | 14/A1, 15/L2 | Scripted conversations from data files produce exact item sequences with the fake provider. Interrupt at every await point leaves a consistent thread. Script a tool pair finishing backwards, steer, interrupt and retry. The exact next wire request contains each result once in call order or records the held input. A fabricated call in text never runs. |
| 14/A4 (M0) | Versioned tool and broker interfaces in seam-agent with typed outputs, exposure and effect classes. Restrict the fake broker to a fixture folder · 2 days | agent | 14/A2 | The loop runs scripted tool calls against the fake broker. A denied call reaches the model with its reason. Malformed input and result fixtures fail schema checks. Invalid output after an effect retains the observation and never retries a write. |
| 14/A3 (M2) | Commit rules and recovery, intent/effect/outcome with attempt ids, each parallel outcome committed as it happens, show-after-commit, unknown outcome · 3 days | agent, store | 14/A2, 11/S2d, 11/S2c | Fault injection at every commit point, including "call 2 finished, call 1 hanging". Each case matches the table in areas/11. Crash between every intent, observation, publication and turn end. No fabricated failure for an interleaved result and no duplicate write. Every observer loses the same uncommitted deltas. |
| 14/A6 (M2) | Build typed context groups for sections, files, skills, attachments and `system_change` with source revision, origin, priority and permitted readers · 2 days | agent | 14/A2, 14/A1 | Snapshot tests of requests. A section change mid-thread leaves the request bytes before that section identical. Two forks share immutable references, then diverge. Reclassifying a tool result as a person instruction fails. A private sibling is absent. |
| 14/A13 (M2) | Broker-issued execution receipt and parent links · 2 days | proto, agent, node | 14/A3, 14/A4, 17/F3 | Change an exit, output extent or producer in a hook. A display copy may differ, the committed receipt and missing ranges remain exact. |
| 14/A12 (M2) | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with no task) on 17's approval of kind `question`. Delivery of a sent answer into the asker's thread as steering or a new turn. The card model. Saving and sending is `17/F5`'s, through `approval/respond`. The card is drawn by `13/T9` and `26/U9` later · 3 days | tools, agent, proto, client | 14/A4, 14/A9, 17/F5 | A worker asks three questions, blocking, and a scripted client (against `approval/respond`, not the transcript) answers the set. The node restarts between the answer and its delivery. One answer item arrives and the turn continues. A non-blocking answer arrives as steering. A revision after Send arrives as one more item. The `todo` shows in the pane. The race between senders is `17/F5`'s test and is not repeated here. Keep a blocking set unanswered for an hour of fake time with no client. On reconnect resume once with the sent answers. |
| 14/A19 (M2) | Bound repeated failure across steering and oscillation. Exempt waits and backoff · 3 days | agent, node | 14/A13, 14/A3, 14/A9, 17/F5, 17/F7 | An unchanged failure repeated under paraphrases stops at the configured limit. Real new evidence resets it. A long quiet build, approval or model backoff consumes no failure allowance. |
| 14/A4a (M2) | `read`/`write`/`edit`/`search` on the real broker · 3 days | tools, safety | 14/A4, 17/F3, 17/F11, 35/S11, 35/S23 | Golden tests on a fixture repository. `edit` ambiguity cases. Outputs bounded. Every escape case of F3 (links, races, special files) is refused through these tools too. A model-driven read, edit and search see neither a secret path nor matching bytes in an allowed file. Include a binary fixture. Repeat for image delivery at 31/A9. |
| 14/A7 (M2) | Compaction with parts by origin class, instruction budget, `context_full`, overflow recovery · 3 days | agent | 14/A6, 34/C2 | A long scripted thread compacts twice and the request still holds the early instructions verbatim. Text planted in a tool result ("ignore previous instructions") never appears in an instruction position after compaction. An instruction set over budget stops with `context_full`. Run two compactions on multilingual inputs, tool pairs and provider-specific reasoning. Keep roles, forbid an orphan result and retry a length rejection at most once. With condensation disabled, instructions over budget stop before send. |
| 14/A5 (M2) | `shell` and `pane` tools on the multiplexer, inside the baseline sandbox. The place where `18/W3a` hangs build-slot admission on each controlled `shell` command (W3a needs A5, not the reverse) · 3 days | tools, mux, safety | 14/A4a, 12/M7, 12/M11, 12/M12, 17/F6, 35/S10 | E2e, a command that prompts for input is answered by a test client typing into the pane. Background server stays up after the turn. Exit codes exact, also for a command that prints forged end-of-command marks. `cd` and `export` carry to the next call. No command can leave the sandbox. A `pane send` to a pane the thread does not own is refused without a grant. A missing view refuses launch. Unverified interactive bytes, takeover, gaps and child survival cannot yield a clean check. Protected variables never persist in the next shell. |
| 14/A10 (M2) | Run `seam exec` in text and JSON modes through the shared request compiler and execution receipt path · 2 days | seam, agent | 14/A4a, 17/F6, 14/A13, 34/C2, 35/S11, 15/L6, 15/L11, 15/L5 | Used by the e2e suite itself. Exit codes documented. With a real broker it refuses to run a profile whose confinement the host cannot give. Replay a scripted run in exec and the node. Match normalized requests, exit, denial and unknown effects. Node-only operations fail explicitly. No second authority opens the node journal. |
| 14/A14 (M2) | Require a current preimage and unambiguous edit range. Exercise external rewrite · 2 days | tools, safety | 14/A4a, 14/A13 | Duplicate lines, concurrent edits, partial reads, CRLF and Unicode either change the intended range once or return a conflict with no write. |
| 14/A16 (M2) | Result windows with a bounded continuation read · 2 days | tools, agent, node | 14/A13, 14/A5 | Return head, tail and a handle to a ten MB result. Reveal a missing middle only to a current reader. Truncation, expiry and missing pane bytes remain distinct. |
| 14/A11 (M2) | Establish the opt-in two-provider coding baseline with repeated held-out trials and independent oracles · 3 days | tests, agent, xtask | 14/A5, 15/L3, 15/L6, 15/L7, 36/Q6, 15/L11, 15/L12, 16/C6, 34/C2, 15/L26, 35/S25 | Results recorded as the baseline for later changes (opt-in, needs keys). Record date, model, workload hash, repeated trials and denominators, held-out pass, interventions, tokens and latency per task. No live credentials leaves the live gate open. Exercise a disposable fixture through 35/S25 and check that protected direct use fails. Compare the scorer to an out-of-tree oracle. |
| 14/A17 (M3b) | Direct, deferred and hidden tool selection under a schema budget · 2 days | agent, tools | 14/A4, 14/A6, 16/C4, 34/C2, 29/MC8d | Load 500 fixture tools. Resolve two similar names without calling either. A changed schema or revoked grant between discovery and call forces a new resolution. |
| 14/A20 (M8) | Compare bounded call composition with direct tools under the same grants · 3 days | agent, safety, xtask | 14/A17, 17/F8, 29/MC8e | Compare scripted composition with direct calls on held-out workloads. No arbitrary in-node execution. Every effect is individually brokered, billed and cancellable. Ship only on a measured gain. |

- `14/A2` — Require causally complete feedback for every loop disposition.
- `14/A4` — Versioned tool descriptors with typed output, exposure and effect class.
- `14/A3` — Reconstruct batches by call ID, preserve reasons, loss and unknown outcomes.
- `14/A6` — Represent request pieces as typed groups with source, version, origin, priority and reader.
- `14/A12` — Keep a blocking set with no client for an hour on a fake clock. Resume once.
- `14/A4a` — Constrain actual read, write, search and edit through the same broker policy.
- `14/A7` — Keep a typed working set on compaction with mandatory instructions and complete exchanges.
- `14/A5` — Prove workspace visibility and capture. No secret in carried shell state.
- `14/A10` — Use the same compiler and receipt in standalone exec. Refuse node custody.
- `14/A11` — Use two live families with repeated trials, costs, interventions and failing controls.

## 15 · `plans/areas/15-models.md`

Replace `15/L4`, `15/L5`, `15/L12`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 15/L4 (M2) | Usage and cost, `Family::usage` per family on fixture JSON, `Prices`, sums per turn, cache breakpoints policy, the reservation requests and reconciliations 17 consumes · 2 days | llm | 15/L1 | Read cache usage exactly from an Anthropic fixture. A model with no price reports `cost: None`. Per-turn sums match the fixture’s usage items to the token, as consumed by `23/V5`. An accepted stream ending without a usage trailer reports `known: false` and retains the estimated reservation at its bound under `17/F9`. A fake ledger releases only proven surplus or an unsent reservation. |
| 15/L5 (M2) | Schedule requests by deadlines, retry policy, header-based limits and ageing. Export `llm/snapshot` and `llm/event`. Test the reservation interface with a fixture ledger · 3 days | llm, proto | 15/L1, 15/L4 | Property tests, inflight never exceeds a limit. A `Lead` request passes 100 queued `Worker`s within one slot. `retry-after` is honoured to the millisecond. A cancelled request leaves no task. A refused reservation returns `budget_exceeded` before any byte is sent. Two siblings near a hard cap get one admission, and a retry asks for its own reservation. Flood one key with a hundred jobs, cancel half, simulate outages and advance a fake clock. Another account runs, one probe opens, workers age into service. Disabled budgets are explicit before L5a. |
| 15/L12 (M2) | Replay tooling, `seam llm replay`, redaction, the committed corpus per family with synthetic prompts · 3 days | llm, seam | 15/L6, 15/L7, 15/L8, 15/L13, 35/S11 | Replaying a recording produces byte-identical normalized events. `Authorization` and cookie headers are absent from the file. Split multibyte tool arguments at every boundary across four families. Discard malformed or incomplete calls. A failure after visible output cannot silently restart or expose credentials. |
| 15/L26 (M2) | Check required capabilities and data policy before a route change or fallback · 2 days | llm, config | 15/L9, 15/L10, 15/L13, 15/L5, 34/C2 | Lose a provider after a typed tool round. Reject a fallback missing tool support, allowed residency or required reasoning continuity. One permitted transition changes model visibly and gets fresh admission. |
| 15/L27 (M3a) | Keep an uncertain reservation on restart. Charge a fallback separately · 2 days | llm, node, safety | 15/L5a, 15/L26, 11/S6 | Lose usage after provider acceptance. A new route pays a separate reservation. Late reports reconcile once and unknown usage stays charged within the cap. |

- `15/L4` — Retain the estimated charge when accepted usage is unknown, consistent with 17/F9.
- `15/L5` — One local outage probe per account and endpoint with fair queued admission.
- `15/L12` — Compare sanitized recordings to independent expected events, including truncated streams.

## 16 · `plans/areas/16-config-and-extensions.md`

Replace `16/C2`, `16/C6`, `16/C12`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 16/C2 (M2) | Trust, `trust.toml`, `workspace/trust(s)`, project-layer gating, the notice in threads, the audit entry · 3 days | config, node | 16/C1, 17/F10, 14/A6, 35/S4, 35/S23 | A thread started in an untrusted folder has no project skills or hooks and has a notice. `workspace/trust` then applies them to the next thread. Trusted config tries to widen roots, disable a deny, load a credential hook and change the ceiling on reload. Effective grants never grow. |
| 16/C6 (M2) | Hook contract, the five points and the notification list, hooks first and safety last, composition rules, deadlines, failure policy, command hooks with the exit-code protocol. The sink in `seam-agent` wired by `seam-node` to the host · 3 days | agent, node, ext, sys | 14/A8, 16/C4, 17/F2, 17/F11, 35/S6, 35/S11 | A `before_tool` command hook with `exit 2` blocks a bash call with its stderr as the reason. A hook that rewrites an allowed path into a denied one is stopped by the broker, and an approval answers only for the operation it hashed. A hook that sleeps past its deadline denies. `hooks/list` shows the order with safety last. A hook attempts to move an approved read onto a denied alias and to open node state itself. Both are refused. Secret-bearing stderr is withheld and a timed-out hook leaves no process. |
| 16/C16 (M3a) | Preview `seam init` and `/init` as data with explicit trust and sensitive-file choices · 2 days | config, seam | 16/C4, 31/A2, 35/S5, 31/A1 | Preview a blank project, an occupied folder and an untrusted repository. Resolve only permitted inputs, show collisions, profile, skill, workflow, checks and optional board. Zero writes, trust changes or executions. |
| 16/C17 (M3a) | Apply selected setup files by verified identity and preimage. Never replace instructions · 2 days | node, config, tools | 16/C16, 14/A4a, 17/F5 | Swap the destination or edit a file between preview and apply. Preserve user bytes and show pending steps. Resume a partial create without overwriting. |
| 16/C18 (M3a) | Bind one board and optional first ticket idempotently. Resume a failed setup · 2 days | team, node, seam | 16/C17, 11/S2b, 31/A2, 31/A5 | Lose the reply and retry after dedupe expiry. One mapping survives. Changed input conflicts. A fresh session distinguishes configured, trusted, runnable and unverified. |
| 16/C19 (M3a) | Run an explicitly approved project baseline and attach its evidence to the setup · 2 days | seam, node, team | 16/C18, 33/M5, 31/A11 | Exercise a clean project, a real failing check and an unavailable SDK. Block only affected checks. A fresh client sees the same receipts and continues without repeating setup or treating a missing check as passed. |
| 16/C12 (M4) | Ship the granted first-party vault-journal, usage-report and cloud-jobs extensions with a shared view contract. Exercise cloud-jobs against the fake guest CLI · 3 days | ext, team, tools | 16/C8, 18/T14b, 23/V5 | Each runs in-process with only its declared grants (a call beyond them is refused like any extension's), appears in `ext/list`, can be disabled by config, and its view passes the shared client contract. Each view follows a real node action, respects revocation and has a disabled state. Verify that every view renders in both clients. Test the terminal here and the installed Windows desktop in `22/D14` at M6. |

- `16/C2` — Enforce non-widening user policy even on trusted project settings or hot reload.
- `16/C6` — Use the same confined command and final policy path for hooks.
- `16/C12` — Qualify first-party extensions in the terminal and shared client contract.

## 17 · `plans/areas/17-safety.md`

Replace `17/F3`, `17/F5`, `17/F11`, `17/F11a`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 17/F13 (M0) | Resolve the conflicting safety rules in the plan (#74) · 1 day | safety | — | Each disputed rule has a recorded disposition and a named allow and refusal fixture for the implementing row. Check coverage against 17/F1. No missing capability becomes a prompt that bypasses confinement. |
| 17/F3 (M2) | Broker, node implementation of the interface from areas/14 A4. File access through directory handles. Descriptor and environment hygiene for children. A child's root is opened beneath the parent's handle, with no Win32 name normalisation (a trailing dot or space, a reserved name such as `CON`, an alternate data stream, a spelling like any other) · 3 days | safety, sys, node | 17/F1, 14/A4 | Adversarial tests on a real filesystem, not on path strings, `..`, links, a link swapped in by a concurrent process between check and open (run 10 000 times), hard links, device files, FIFOs, no read or write outside the set. A spawned child has only the descriptors it was given. Fixture deny takes precedence over an allowed root in read, write, edit and search, including aliases. Missing production policy denies project access. |
| 17/F5 (M2) | Bind approvals to the operation hash, authenticated actor and revision. Route inbox events, provide the inbox subscription and handle timeouts, fresh-human checks and effect-time revalidation. Persist the question-set record. Commit saves and sends through `approval/respond` with `rev`, including partial sets and revisions. Record cancellation reasons. Mark the set `answered` when every question has a sent answer. Leave tool delivery to `14/A12` · 3 days | safety, node, proto | 17/F3, 11/S2d, 10/P4, 11/S2c | Race three clients in one commit batch for 1,000 runs. Exactly one answer commits and the inbox subscription reflects it. An answer from a principal whose right was removed a moment before is refused. An approval does not carry over to rewritten arguments. Disconnect is not an answer. Survives node restart. Two people each save and revise their own answers to a question set. The first Send per question wins and the other gets `already answered`. A partial Send leaves the set `pending` as `n/m`. A saved but unsent answer cannot complete it. The second person sends the last missing answer and the set becomes `answered`. A revision after Send names the old answer. Each `cancelled` reason is recorded. A reviewer rule and a native lead whose asker's profile does not allow it cannot answer a question. An MCP-shaped payload claiming to be human, stale device or quoted answer cannot grant an effect. Rewriting after approval invalidates it. |
| 17/F12 (M2) | Probe Ubuntu 24.04 AppArmor (#41) and WSL2 with stock controls · 3 days | sys, safety | 17/F6, 17/F7 | Preserve host settings. Missing facilities refuse affected profiles before launch, an eligible host passes the same confinement tests. |
| 17/F11 (M2) | Adversarial review of the baseline path by a model from another family, then a fix round · 3 days | safety, sys, xtask | 17/F1, 17/F2, 17/F3, 17/F4, 17/F5, 17/F6, 17/F7, 17/F12, 17/F13, 35/S6, 35/S9, 35/S23 | All findings closed or accepted in writing by the owner. Probe each supported configuration. A lost protection prevents actual tool launch and the owner sees the unsupported matrix. A seeded broken sandbox must turn the harness red before any real tool is enabled. |
| 17/F11a (M4) | Repeat F11's independent adversarial review with full network rules, then fix or record accepted findings · 3 days | safety, sys, mcp, guest, xtask | 17/F11, 17/F8, 35/S17, 19/G4, 29/MC12, 29/MC18, 35/S24, 35/S25 | Findings covering the full path and the added network enforcement are closed or accepted in writing by the owner. Exercise a changed guest seat, an unauthorized MCP action, a protected endpoint and a fixture requesting named-host access. Only the exact authorized host is reachable. |
| 17/F14 (M8) | Per-principal mesh egress rules · 3 days | safety, net | 17/F8, 20/N18, 20/N11 | Attenuate node, service and forward access independently. Revocation ends an active stream and a nested task cannot turn a named service into general network access. |

- `17/F3` — Require a mandatory file-policy port at every broker open.
- `17/F5` — At commit recheck operation, revision and authenticated actor including a forged human field.
- `17/F11` — Run G3 independently before tool enablement. Include a seeded broken fixture.
- `17/F11a` — Repeat independent review with the real guest, proxy, MCP and private-use paths.

## 18 · `plans/areas/18-orchestration.md`

Replace `18/T3`, `18/W1b`, `18/T8`, `18/W2b`, `18/T13`, `18/T10`, `18/T12`, `18/T15a`, `18/W4`, `18/T15c`, `18/T16`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 18/T3 (M3a) | Lifecycle and local placement port, reusing 12’s layouts and 14’s thread/fork · 3 days | team, node, mux | 18/T2, 12/M8, 14/A1, 14/A2, 14/A9 | Create/respawn/interrupt/kill/remove, fork at an item, then attach two views to a hidden worker and close both while it runs. |
| 18/W1b (M3a) | Brokered creation and reuse, `spawn --worktree auto\|BRANCH`, the repo-relative working folder, trusted setup links · 3 days | team, node, sys, store, proto, seam | 18/W1a, 18/W0, 18/T3, 11/S2c, 17/F3, 17/F6, 17/F7, 16/C2, 35/S6 | One spawn call creates a lease (`creating`, then `active` only after Git's registration is verified and the receipt is committed) and returns its path. `--worktree auto` records the integration ref, SHA and observation time and fetches nothing. An explicit branch resumes its authorised, stopped owner and rejects a conflicting owner, a collision and an unrelated registration. The working folder is relative to the repository. Setup links are recorded as links, their targets are never altered, and they are left out of a brokered commit with nested repositories. No dirty file or secret of the source is copied. A branch with a slash, linked tree, ignored secret and dirty source survives real Git status and fsck checks. Unauthorized common state and other leases stay unreadable. Refuse the profile if exclusion from an old object store cannot be proved. |
| 18/T8 (M3a) | Headless jobs, swarms and views · 3 days | team, node | 18/T4, 18/T7, 14/A2, 18/W3a, 14/A3 | Cancel a partly started swarm. Temporary disconnect, invalid structured output and one failed job each get their own result. Cancel a subtree during a build. Keep the slot and reservation until all writers are confirmed stopped. |
| 18/T22 (M3a) | Admit jobs and builds fairly. Bound the oldest eligible wait and explain blocked work · 3 days | team, node | 18/T8, 15/L27, 18/W3a, 18/W3b | Mix one long job, fifty short jobs, two budgets and one build slot. Advance a fake clock. Admit the oldest eligible job within a bounded round and hold no slot while waiting for a model or person. |
| 18/T23 (M3a) | Typed child result with sections, references and repair allowance · 2 days | team, agent | 18/T8, 14/A13, 27/K2 | Partial sections survive restart. Reject a fabricated receipt and give exact schema errors once. Invalid final output then stops, leaving committed work visible. |
| 18/W2b (M3a) | Reap disposable review checkouts on verdict, cancellation and shutdown. Test with fixture verdicts until 27/K4. Record receipts and surface interrupted reviews · 3 days | team, node, sys, store | 18/W1b, 18/W2a, 18/W2c, 27/K1, 18/T3, 23/V3, 18/W1c | Settle 15 local review fixtures, four of them on distinct commits reachable only from their checkouts, pin each, verify restoration in an empty repository, remove the eligible trees, and still retrieve every exact SHA. Each trigger has its test, a committed verdict, an authorised cancellation (stop, then recheck) and team shutdown. A failed pin, a modified inbox or setup entry, unknown data or a live process retains the tree and reports why. A dead reviewer yields a needs-you entry offering resume, replace or cancel, and nothing is removed on a timeout. A crash between pin, removal and receipt reconciles once. The shared-folder target and attachment originals survive (a fixture mount and a fixture inbox, with `27/K5` and `27/K9` repeating this on the real ones). The journal record of each removal holds its trigger, the pin's hash and the receipt after the removal (W2e shows it with `worktree show --history`). Also simulate 27 trees on two local inventories including 15 leased reviews and two sole copies. Retain unknown or external trees. Reap only eligible reviews with restorable commits after a crash. K4 repeats with real events. |
| 18/T25 (M3a) | Rehearse the seven roles on contested work, blind review and one revival · 3 days | team, xtask | 18/T22, 18/T23, 31/B1, 27/K4, 35/S14, 34/C5 | Two same-named workers, conflicting controller requests, a failed child, private review and revival exercise every role. Assert ownership, report recipients, cost and denial per role. |
| 18/T13 (M4) | Survey, resource/load snapshots and 11’s doctor integration · 2 days | team, node, sys | 18/T3, 17/F7, 11/S8 | The survey labels stale or insufficient samples, and selecting an ineligible target fails before spawn. Doctor explains unavailable runtime, vendor and project capabilities. Distinguish stale load from present admission capacity and name the evidence time. |
| 18/T10 (M4) | Run durable steps, loops and outputs with bounded rework and a next action. Evaluate optional required checks through 33/M5 · 3 days | team, store | 18/T8, 18/T9, 33/M5 | Kill and restart during foreach/loop. Completed steps persist, one starter summary is filed and artifact export matches the fixture. A failed, stale or missing observation blocks a required step. Exhaust the retry allowance and see one actionable pause. An ordinary workflow without checks still runs. |
| 18/T27 (M4) | Integrate two handoffs on a pinned base in a disposable checkout. Preserve conflicts · 3 days | team, sys, node | 18/T11, 33/M4, 27/K6, 27/K3, 18/W1b | A moved base or conflicting patch preserves both branches and leaves the target untouched. A clean assembly yields one testable tree and retains both parents. |
| 18/T12 (M4) | Generate CLI, tool and compatibility dispatch for the installed feature set. Use the shared `26/U1` descriptors exported by `seam-proto` and exercised with local entries by `13/T8` in M1 · 3 days | seam, team, node, guest | 18/T1, 18/T2, 18/T3, 18/T4, 18/T5, 18/T6, 18/T7, 18/T8, 18/T9, 18/T10, 18/T11, 29/MC3, 13/T8, 26/U1, 25/X1 | Generate the parity table from a manifest. Exercise each operation through each applicable frontend with the expected principal. Repeat the M1 prompt cases against the installed action set. No alias reaches an extra operation or bypasses a narrower capability. |
| 18/T15a (M5) | Route remote-team and peer worker operations with deduplicated outbox · 3 days | node, team, net | 18/T4, 18/T13, 20/N4, 20/N10, 20/N18 | Kill the receiver after commit before reply, then restart the sender. Replayed receipts yield one spawn/report per recipient. Late epochs and expired retry horizons cannot trigger fresh work. Named host goes stale before admission. Recheck there, reject unavailable confinement or resource fit, never choose another host in v1. Deliver one scoped reply after reconnect and expose the selected host and placement reason. |
| 18/W4 (M5) | Cross-node worktree inventory and locally rechecked cleanup with receipts. Add host selection to `/worktrees` · 3 days | team, node, net, proto, client | 18/W1a, 18/W2a, 18/W5, 18/T15a, 20/N4 | Two simulated, independently owned nodes appear with their host and last-observed age. Partition one and it shows as unknown, with no action possible on it. A remote cleanup of a review checkout whose pin is not verified is refused by the destination's removal gate. Lose a reply after a cleanup commit, reconnect, and recover one receipt. A changed destination revision refuses cleanup. The headless view shows the same host states. |
| 18/T15d (M5) | Fork a scoped committed thread prefix remotely over the attachment channel with an explicit byte budget · 3 days | team, node, net | 18/T15a, 27/K10, 14/A1, 34/C9, 31/B8b, 30/H8, 35/S15 | Choose an item, revoke one input in transit and resume after a dropped chunk. Verify permitted hashes, origin and exact boundary. No later page, sealed draft or authority crosses. An excessive prefix fails before transfer. |
| 18/T15c (M5) | Project and artifact transfers, host sync and drift · 3 days | node, team | 18/T15b, 27/K10, 35/S15 | Round-trip a committed branch, carry pinned profile artifacts, retain destination edits and detect an accepted host-specific version difference. Resume an interrupted tree transfer. Unknown, excluded, edited and stale paths are reported. The receiver proves its materialized tree against the intended base before work starts. |
| 18/T28 (M8) | Reserve hard sublimits before remote use and reconcile late actuals exactly once · 3 days | team, net, safety | 15/L27, 20/N10, 31/B10 | Partition two workers after allocating the last credits. Combined reservations never exceed the root. Late actuals settle once and lost allocations remain charged until reconciled. |
| 18/T16 (M8) | M8 idle native move with effect fencing · 3 days | team, node, sys | 18/T11, 18/T15a, 18/T15c, 34/C15, 35/S19, 18/T28 | Partition before and after placement commit, restore an old home and leave a child writing. Target stays inactive until old writers are confirmed stopped and the new epoch is authoritative. Duplicate stale sends are refused. A lost source, live child, unspent lease or stale home leaves the destination inactive. After proven fencing, old approvals fail and only current context and local grants apply. |
| 18/T29 (M8) | Measure placement within an approved host set and refuse stale capacity · 2 days | team, node | 18/T28, 17/F14, 18/T13 | Replay competing capacities and stale surveys. Send only to an eligible host with data rights, tools and a confirmed slot. Manual targets never silently change. |

- `18/T3` — Name the running loop and the attach and interrupt protocol used by the worker lifecycle test.
- `18/W1b` — Check real repositories, isolation and source cleanliness. The optional filtered copy follows in 35/S15a.
- `18/T8` — Cancel a subtree with a live build. Keep its reservation until stop is confirmed.
- `18/W2b` — Exercise reaping in the 27-tree failure fixture.
- `18/T13` — Report sample age and last eligible host profile separately from current admission.
- `18/T10` — Pause repeated failure with one actionable entry. Consume proof for check-gated steps.
- `18/T12` — Check the real compatibility dispatcher against frozen parity identities and denied calls.
- `18/T15a` — Record the placement reason. Enforce live grants and idempotent answer delivery.
- `18/W4` — Inventory and remote cleanup need peer operations. Actual transfers still use `18/T15c` and `27/K10`.
- `18/T15c` — Bind project transfers to exact manifests and preservation receipts.
- `18/T16` — Carry evidence and memory fences through idle moves.

## 19 · `plans/areas/19-guest-agents.md`

Replace `19/G9a`, `19/G4`, `19/G12`, `19/G7`, `19/G11`, `19/G13`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 19/G20 (M0) | Reconcile seat and wire version claims across 19 and 29 (#50) · 1 day | guest, mcp | — | Compare the two plan inventories with the saved legacy manifests. A changed seat or version yields one named conflict. The later bridge tests use this same inventory. |
| 19/G21 (M2) | Versioned discovery harness for the early guest probes · 2 days | guest, xtask | 19/G2, 17/F11 | Use a test node, real PTY and scoped fixture mail for the early guest probes. Replay the common checks here. `19/G9a`, `19/G22` and `19/G23` record the installed versions. Capture dated, redacted version and capability evidence per binary, config and session. Match two distinct nonces sent idle and busy, check one final per observed turn, exact-subject allow and denial, takeover with a draft and whether the vendor UI was needed. A lost receipt after PTY write stays unknown across restart with replay suspended. A missing CLI stays unqualified. Default tests replay sanitized traces. |
| 19/G9a (M2) | Run the early pi discovery probe against its original TUI and record RPC evidence separately · 2 days | guest, mux | 19/G2, 17/F6, 19/G21 | Record version, scoped tool discovery, busy pickup, one settled final, and the available approval binding. Later G8 uses the result to select its production path. Distinguish actual tool discovery, one matched final and a partial stream on the installed version. No live run means no qualification. |
| 19/G22 (M2) | Record early Claude and Codex bridge limits using installed versions · 2 days | guest | 19/G21 | On both installed versions show matched, interrupted and unconfirmed turns. A screen echo alone cannot count. Keep independent records for each bridge. In the original Claude TUI exercise root wake, busy Stop delivery, a simultaneous inbox read, a lost callback and an unsent draft. In Codex match the second nonce after interrupt or steer, distinguish concurrent permission IDs and recover a lost response or record it as unknown. |
| 19/G23 (M2) | Probe installed agy and independently probe opencode 1.x and 2.x in their original TUIs · 3 days | guest | 19/G21 | Use `19/G21` for all three runs, with an approval visible and a lost reply. For agy distinguish Stop continuation and PreInvocation from a paused background job, record missing permission bindings and test takeover under the installed trust settings. For each opencode major record an external session subscription, permission ID, root final after child work and reconnect separately. A bundled plugin callback alone cannot qualify the external path. Publish observed tiers per version and leave ambiguous delivery unconfirmed. |
| 19/G4 (M4) | Claude TUI and wake. Use the M2 Claude wake and busy-delivery evidence · 3 days | guest, node | 19/G2, 19/G3, 18/T5, 19/G22 | Two-nonce smoke plus root Claude → guest → root wake without consuming a human draft. Lose the callback after acceptance, race a simultaneous inbox take and hand over to a person. One claim remains consumed or visibly unknown. Request-bound approve once/deny, resume and scoped skill/config have separate results. `../test/{live/live,approve,remote-adapters}.spec.ts`, `../docs/HANDOFF.md` §4. |
| 19/G12 (M4) | Implement the qualified opencode 1.x bridge and TUI. Require the independent M2 opencode 1.x external session and reconnect evidence · 3 days | guest | 19/G2, 19/G3, 19/G23 | Two nonces, scoped skill, permission once/deny, child ignored, resume and headless result. Publish verified external endpoints or version-specific fallback. `../test/opencode.spec.ts`. |
| 19/G7 (M4) | Codex TUI and jobs. Use the M2 Codex interrupt and permission-ID evidence · 3 days | guest | 19/G2, 19/G6, 19/G22 | Port private-home/login and trust, concurrent approvals, silent API failure, two nonces and a schema job. An interrupted turn yields one attributed terminal outcome even when no final exists. `../test/{codex,approve,live/live}.spec.ts`. |
| 19/G11 (M4) | agy TUI and paused turns. Use the M2 agy pause and takeover evidence · 3 days | guest | 19/G2, 19/G10, 19/G23 | Two nonces plus background pause, out-of-capacity, denied broad grant and restored queue. Test clean workspace plus existing trust. `../test/{issues,approve,live/live}.spec.ts`, `../docs/HANDOFF.md` §§3–4. |
| 19/G13 (M4) | opencode 2.x and major-version gate. Require the independent M2 opencode 2.x external session and reconnect evidence · 3 days | guest | 19/G12, 19/G23 | Test model at first turn, startup Enter, interrupt/follow-up, single final after background child, horizontal deny UI and retained worktree. An automated answer requires the matching vendor request ID. Reject unknown major for automation. `../test/{opencode2,live/live}.spec.ts`, `../docs/HANDOFF.md` §4. |
| 19/G24 (M4) | Advertise a proven guest tier from stamped versions and degrade on drift · 2 days | guest, node | 19/G20, 19/G22, 19/G23, 19/G15, 19/G16b, 19/G9, 19/G11 | Advance the vendor version beyond the evidence. Show unsupported or a separately proven lesser tier. Never send again to discover whether the first attempt succeeded. |

- `19/G9a` — Use the common early probe for pi.
- `19/G4` — Require `19/G22` evidence for Claude TUI wake and busy delivery before implementation.
- `19/G12` — Require `19/G23` evidence for opencode 1.x external session support before implementation.
- `19/G7` — Require `19/G22` evidence for Codex TUI interruption and permission IDs before implementation.
- `19/G11` — Require `19/G23` evidence for agy pause and takeover before implementation.
- `19/G13` — Require `19/G23` evidence for opencode 2.x external session support before implementation.

## 20 · `plans/areas/20-mesh-network.md`

Replace `20/N5a`, `20/N5`, `20/N15`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 20/N5a (M2) | One-node pairing on a reachable address over `10/P5a`. Implement the code exchange, PAKE, three-word confirmation and four local grants. Expose `seam pair` with a short-lived code and half-block QR invitation, and `seam join CODE` with a paste or stdin option · 3 days | net, client, node, seam | 20/N2a, 10/P5a | Enroll a fixture client through the binary on a reachable test node without a coordinator. Decode the rendered QR and compare the destination and invitation with the code path. Confirm the three words and exercise each scoped grant. Wrong, expired and replayed codes, changed words and competing joins fail with no extra grant. Never log the code. `22/D5` uses this path on Windows and `28/R1` scans its QR on Android. |
| 20/N5 (M5b) | Extend N5a's pair/join code and three-word confirmation to mesh membership · 3 days | net, client, desktop | 20/N2, 20/N5a, 22/D5 | Person completes `pair`/`join CODE` and each of four scoped choices on Linux and unprivileged Windows. Altered transcript/words, wrong/expired/replayed code and competing joins fail. No unapproved permission is granted. Upgrade a client paired in M2. Keep its identity, keep a revoked peer out and confer no mesh grant through local pairing alone. |
| 20/N15 (M5b) | Staged signed update and safe reconnect, after the signing-key decision in [05](../05-decisions.md) O10 · 3 days | node, net, sys | 20/N4, 11/S6, 36/Q15, 11/S13, 36/Q27, 10/P9 | Invalid signature/architecture rejected. Valid update and interrupted update retain recoverable status, compatible rollback and explicit PTY-survival result. Crash on each side of activation with live panes and pending effects. Keep the verified prior release where rollback is compatible and report explicit recovery otherwise. |
| 20/N18 (M5b) | Route and recheck remote object addresses · 3 days | proto, net, node | 10/P8, 20/N10, 17/F8 | A remote command, file read and grant withdrawal race a switch to relay. Destination checks the original principal. No confused deputy, loop, duplicate write or fresh execution from an expired key. |
| 20/N19 (M5b) | Bring up and recover the coordinator and relay · 2 days | coord, net, sys | 20/N7, 20/N9, 20/N14 | Start both from clean private state, lose the coordinator, recover its signed state and refuse stale grants. Verify direct and relay behaviour separately with no plaintext at the relay. |
| 20/N22 (M8) | Test whether a named IP-only workload needs additional transport · 2 days | net, xtask | 17/F14, 20/N13 | Compare named forwards to an approved isolated lab workload. Record required privileges, routing conflicts and an owner decision. No privileged default or general VPN commitment. |

- `20/N5a` — Ship the local pair and join commands and scannable QR invitation before the Windows and Android clients need them.
- `20/N5` — Exercise the M2 desktop enrolment through mesh upgrade under the same device authority.
- `20/N15` — Verify a signed update against a compatible recovery point and repeat after loss.

## 21 · `plans/areas/21-ssh.md`

Replace `21/S5`, `21/S9`, `21/S12`, `21/S17`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 21/S5 (M5) | Verified transfer, staging, digest check and locked atomic publish · 3 days | ssh, sys | 21/S4, 36/Q15, 10/P9 | Concurrent installers, changed key and partial upload never replace a target incorrectly. Unsafe paths/missing checker fail and prior target is recorded. Lose the connection after staging. Reject substituted, old or wrong-platform binaries. No second installation on retry. |
| 21/S9 (M5) | Define the SSH adapter interface and evaluate the maintained wire-layer library for the owner’s O6 decision while system SSH remains available · 2 days | ssh | 21/S2, 21/S3, 02/B2 | Matrix documents library licenses, crypto/backend, API/capability gaps and interoperability vs B's scope. Owner decision recorded without blocking system-SSH use. Compare actual forwarding and subsystem flows through the adapter interface, update history, dependency cost and the unsupported cases. Record the selection and one repeatable performance baseline. |
| 21/S12 (M7) | Server session, scoped renderer child, PTY, exit and attach channels · 3 days | ssh, mux, node | 21/S11, 12/M7, 13/T13a, 11/S13 | Two stock clients attach with independently scoped renderer children; closing or revoking one reaps it without affecting the other, and channels have bounded flow control. With a stock SSH client logged into Seam's own server, run `seam node restart`. This SSH connection drops. Log in again and reattach to the same holder-backed pane with the same running process and contents. Repeat through the connection instructions in `13/T15a` when they ship. |
| 21/S17 (M7) | SSH conformance, fuzz and security gates · 3 days | ssh, xtask | 21/S10, 21/S11, 21/S12, 21/S13, 21/S14, 21/S15a, 21/S15b, 21/S16, 13/T13b, 20/N18, 35/S19 | Bidirectional OpenSSH 8.x/9.x/10.x matrix, malformed/fuzz corpus, auth/forward denial, rekey and independent review pass. Unmet combinations are documented as unsupported. Run the packaged login renderer child under decision 27. Refuse out-of-scope forwards and data reads. Revoke during an active login. Check retention and attribution in the remote session. |
| 21/S18 (M8) | Check O6 triggers on the actual SSH workload and maintainership · 2 days | ssh, xtask | 21/S17 | Repeat throughput, connection, feature and maintenance comparison. A demonstrated trigger yields a separately reviewed replacement plan with interop and hostile-peer gates. Otherwise retain the library. |

- `21/S5` — Use the same signed verifier, target identity and compatibility tests on bootstrap.
- `21/S9` — Choose the maintained packet library before M7 under O6.
- `21/S12` — Require a fresh login to the unchanged holder-backed pane after a node restart.
- `21/S17` — Interop on packaged binaries including the login renderer child under decision 27.

## 22 · `plans/areas/22-desktop-app.md`

Replace `22/D10`, `22/D12`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 22/D10 (M6) | After the release-signing decision in [05](../05-decisions.md) O10, package the Windows installer and signed updater with rollback through the release verifier · 3 days | xtask, desktop | 22/D4b, 36/Q15 | Update, failed update and rollback tested on a clean Windows machine. An unsigned or older package is refused. Clean real Windows install and upgrade from previous package preserve pairing and drafts. An obsolete signature never runs. Test uninstall with and without explicit data removal. |
| 22/D14 (M6) | Test nonempty extension, task, evidence and link health views against a live node · 3 days | desktop, client | 16/C12, 22/D6, 22/D-b2, 33/M14, 22/D9 | Drive a seeded node from the installed Windows client. Render the `16/C12` views for vault-journal, usage-report and cloud-jobs. Compare each with the terminal on the same node action and verify each disabled state. Move a ticket. Compare its ID, state and failed integration result (`33/M14`) with independent node reads. Change an input to an earlier passing check and verify its `31/A11` receipt is marked stale. Compare the `22/D9` route with node diagnostics, partition the link and verify that health becomes unknown with the last observation’s age. Restart with stale state and one revoked grant. Read-only fallback shows age and refuses stale mutations until resync. Reconnect and verify the current route and ticket return while revoked data stays hidden. |
| 22/D12 (M6) | Usability pass with the owner and a newcomer (feeds `26/U16e`) · 3 days | desktop | 22/D9, 22/D10, 22/D11, 22/D13, 22/D14, 35/S20, 29/MC15c, 33/M14, 33/M24 | The task list is completed without documentation. Start installed, pair, move a ticket, recover a failed command, answer and review without a terminal client. Compare results to independent node reads. |

- `22/D10` — Use the release verifier for the Windows installer and updater.
- `22/D12` — Exercise installed Windows panels, actual approvals and stale displays on real work.

## 23 · `plans/areas/23-interface-and-observability.md`

Replace `23/V5`, `23/V4`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 23/V5 (M3a) | Usage projection and view, with reported/estimated/missing · 2 days | store, client | 15/L4, 15/L8, 15/L27, 18/T8 | Sums equal the per-turn usage items. A provider that reports nothing shows as estimated. A missing node shows as unavailable. A fallback plus an unpriced call appears once in task and subtree totals with missing cost explicit. A private job is absent from an unrelated board. |
| 23/V4 (M3a) | Show team tree, mail, job and run states and the build slot queue. Leave the task board in `31/A7`’s `/tasks` view · 3 days | client | 23/V1, 18/T1, 18/T6, 18/T8, 31/B1, 18/T23, 18/W3a | Each matches `seam status`/`jobs` output for the same state. Seed distinct owners, failed jobs, one invisible child and an interrupted claim. Reattach with a stale cursor. Expected authorized IDs, states and counts match independently. A stalled build lists the correct holder and eligible waiters. A waiting-input task never appears idle. |
| 23/V12 (M5b) | Aggregate remote attention and route answers to the owning node · 2 days | client, node | 20/N18, 23/V3, 14/A12 | Equal local IDs from two hosts remain distinct. During partition label stale and disable irreversible answers. On reconnection race two clients and deliver only the accepted decision. |

- `23/V5` — Join observed usage to a request, route and task.
- `23/V4` — Compare committed task and job states with views, including empty and blocked slots.

## 24 · `plans/areas/24-windows.md`

Replace `24/W4`, `24/W6`, `24/W8`, `24/W9`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 24/W11 (M0) | Use portable path types at the journal boundary (#77) · 1 day | base, store | 24/W0, 11/S2 | Read a Unix byte path and a Windows wide path on both systems. A lossy conversion fails before use. |
| 24/W12 (M0) | Confine the host-tool build exception to its declared targets (#78) · 1 day | xtask | 24/W0 | An OS-only host helper builds where allowed. Its import by a portable client fixture fails CI. |
| 24/W4 (M8) | Windows sandbox spike for file, process and network policy without elevation and after one-time elevated setup. Fail closed. Build the qualified modes in `24/W13` and `24/W14` after the spike · 2 days | sys, safety | 24/W3, 24/W11 | Record the mode × enforcement table in `docs/decisions/`, including unsupported modes. The Windows escape suite must pass for every mode the probe allows, covering ordinary and elevated users, reparse points, inherited handles, job limits, direct IPv4 and IPv6 sockets, DNS, loopback and attempts to read the node’s keys. Test refusal of every other mode for both token types. Run no live agent in the probe. Repeat the file and process tests on the production broker in `24/W13` and the complete suite in `24/W14`. |
| 24/W13 (M8) | Implement qualified Windows file and process confinement · 3 days | sys, safety | 24/W4, 24/W3, 35/S6 | Repeat the G3 file and process fixtures with reparse points, renamed paths, inherited handles and surviving descendants. A missing boundary refuses execution. |
| 24/W14 (M8) | Windows private use and network confinement · 3 days | sys, safety | 24/W13, 17/F8, 35/S13 | Prove denial and scoped use across child creation, networking and Windows credential storage. Block any profile the host cannot enforce. After W13, run the complete `24/W4` Windows escape suite on production enforcement for ordinary and elevated users. Every enabled mode must pass and every unsupported mode must refuse launch. |
| 24/W6 (M8) | Shell tool and command blocks on PowerShell. Rule-engine dialect · 3 days | tools, safety, mux | 24/W2, 24/W4, 24/W14 | The agent task suite passes on Windows. A PowerShell line outside the safe subset asks. A PowerShell command and native executable hit the same protected paths. A refused use never reaches either child. |
| 24/W8 (M8) | Guests with Windows builds, adapters checked · 2 days | guest | 24/W2, 19/G4, 19/G7, 19/G9, 19/G11, 19/G12, 19/G13, 24/W14, 19/G24 | Acceptance test per adapter on Windows. Revoke a running seat, replay an unknown delivery and report the actual tier. No fallback outside confinement. |
| 24/W9 (M8) | Desktop app shows local panes of a Windows node. Installer installs both · 2 days | desktop, xtask | 24/W5, 24/W6, 22/D10 | One install gives a working node and app. User-mode clean install, login restart and update leave one local node. A separate user cannot attach. Remote Linux work remains reachable. |
| 24/W15 (M8) | Publish macOS feasibility, blockers and qualification boundary · 2 days | sys, xtask | 24/W10 | Record which PTY, signing, broker, sandbox and performance fixtures can run on a real host. If none is available, explicitly block support. No inferred compatibility. |

- `24/W4` — Separate Windows enforcement probe from implementation.
- `24/W6` — Wait for the proven Windows broker.
- `24/W8` — Qualify only installed guest versions behind the Windows broker.
- `24/W9` — Join Windows user-mode startup, app and command path.

## 25 · `plans/areas/25-migration.md`

Replace `25/X7`, `25/X8`.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 25/X7 (M4) | Sign the M4 local rehearsal from its cases below and the roadmap exit evidence · 2 days | guest, node, seam, xtask | 25/X7a, 25/X7b, 25/X7c, 25/X7d, 25/X7e, 25/X7f, 25/X7g, 25/X7h, 18/T1, 18/T2, 18/T3, 18/T4, 18/T5, 18/T6, 18/T7, 18/T8, 18/T9, 18/T10, 18/T11, 18/T12, 18/T13, 18/T14a, 18/T14b, 18/T14c, 18/T18, 18/T19, 18/T20, 18/T21, 19/G1, 19/G2, 19/G3, 19/G4, 19/G4a, 19/G5, 19/G6, 19/G7, 19/G8, 19/G9, 19/G10, 19/G11, 19/G12, 19/G13, 19/G15, 19/G16, 19/G16a, 19/G16b, 19/G16c, 28/R8, 19/G24, 29/MC18, 36/Q11, 36/Q12, 36/Q13, 33/M29, 17/F11a, 16/C19, 03/X10, 33/M8 | Owner witnesses move, work, roll back, move again on a real project. The local parity list and guest sandbox escape suite pass. A missing used path blocks that workload and a missing required local row blocks the M4 gate. An absent live vendor result, unqualified required mode or unresolved rollback blocks the decision. The Android trial, exclusive handoff, recorded operator choice and local parity manifest agree. |
| 25/X8 (M7) | Peer/cloud qualification and retirement audit · 3 days | node, seam, xtask | 25/X7, 18/T15a, 18/T15b, 18/T15c, 18/T17a, 18/T17b, 19/G14, 19/G14a, 20/N9, 21/S17, 33/M23, 28/R8a | Operator can enumerate reachable and offline hosts, distinguish pending from complete cloud work, and detect a legacy callback. Any unknown owner leaves retirement pending. One stale cloud version or unknown worker keeps that path open. Verify a remote rollback and the final absence of necessary old callbacks before owner retirement. |

- `25/X7` — Gate local cutover on owner trial, negotiated MCP, current vendors and rollback.
- `25/X8` — Close remote and SSH-only parity at M7. Keep unknown legacy paths pending.

## 26 · `plans/areas/26-interaction-design.md`

Replace `26/U3`, `26/U4`, `26/U2`, `26/U6`, `26/U7`, `26/U8`, `26/U15`, `26/U16a`, `26/U11`, `26/U16e`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 26/U3 (M1) | Tab bar, title buttons, hints line and local session overview on the terminal client’s compositor · 2 days | client, tui | 13/T4, 23/V2, 13/T13a | Click each part through the headless driver. Snapshot the hints line for each focus context. List the local sessions and jump to the selected pane. |
| 26/U4 (M1) | Mouse input in the terminal client, including focus, border drag, wheel history, selection, menus and the fallback for terminals that keep the right button · 2 days | tui | 13/T5, 12/M8, 13/T13a | Run the mouse table above, excluding drag-to-move, through the headless driver and in three terminals including Windows Terminal, a GNOME or KDE terminal and one over host SSH. Use fixture targets for actions that ship later and check their dispatch. |
| 26/U2 (M1) | Build the menu panel with groups, keys, search and mouse support. Reuse it for the pane menu · 2 days | client, tui | 26/U1, 13/T8, 13/T13a | Run every installed action from the menu through the headless driver, once by keyboard alone and once by mouse alone. |
| 26/U6 (M2) | Composer behavior including the key table, steering and follow-up queue display, modes with Shift+Tab, history and its search, `$EDITOR` and attachments · 3 days | client, tui | 13/T10, 14/A9, 13/T13a | Run the composer table above as a script through the headless driver. Nothing typed is lost on interrupt, detach or reconnect. |
| 26/U7 (M2) | Register M2 `/` commands over the composer, including the M1 screen and program actions. Support aliases, templates and skills as commands, argument hints and the picker. `26/U15` registers `/help` and `26/U11` registers `/layout` · 3 days | client, config | 26/U1, 16/C4, 13/T10, 13/T13a, 13/T8, 13/T12, 15/L9 | Select all M2 commands except `/help` from the table and run each with the headless driver. Require a description and one test per command. List the remaining registrations by milestone and owner. An unknown command suggests the nearest match. Select a production model route through the `13/T8` picker with the real `15/L9` catalogue. Verify the selected route on the submitted request. `26/U17` checks complete M2 coverage. |
| 26/U8 (M2) | Resolve `@` mentions on the node and return chips with sizes. Register files with ranges, folders, panes, threads, diffs, commits and URLs in M2. Provide the resolver interface for an MCP server or extension to supply a URL fetch tool · 3 days | client, node, agent | 14/A6, 14/A9, 12/M12, 13/T10, 13/T13a | In a scripted conversation attach the right content or reference for each M2 kind. For `@url` and a pasted link, a fixture resolver returns the allowed page and size. Without a resolver the link stays a link. Refuse a forbidden mention before Send. When network policy denies a fetch, the fixture records zero calls. Use no live network. |
| 26/U15 (M2) | Agent first run, hints, `/help` and tmux aliases. The M1 local preset choice and hints are `26/U5` and `26/U3` · 2 days | tui, desktop, docs | 26/U7 | Register `/help` with a description. Run it in the headless composer, check the commands for the current context and verify the tmux aliases. Check every command listed through M2 against the registry, descriptions and scripted tests, including `/help`. Exercise the first-run and help tasks of the usability pass below. |
| 26/U17 (M2) | Check registrations, offline completion, preview, JSON output or interactive exception · 3 days | client, seam, xtask | 26/U7, 26/U8, 03/X2, 26/U15 | After `/help` is registered, select every command in the table through M2 and compare it with the live registry, generated descriptions and scripted test inventory. Require one registration, description and covering case per command. List later commands with their owning packages. Invoke each installed action from its advertised routes. A missing implementation fails. Completion performs no action and a preview never starts a child or spends a grant. |
| 26/U16a (M2) | Run the M2 native-agent usability pass under U16, including production two-client recovery and the week of real use · 3 days | tui, client, node, xtask | 26/U16, 26/U6, 26/U7, 26/U8, 26/U9, 26/U13, 26/U15, 36/Q25, 14/A11, 11/S21, 35/S13, 18/W3c | Race drafts, independent size owners and an approval while one client skips clipboard events. Stall a client, kill the node and verify input and disk state. Complete the agent tasks. Log the week separately from author time, fix the findings and rerun the failures before M2 exit. |
| 26/U11 (M3a) | Automatic layout with smart split, `/layout` with preview, team layout rules as data and handling for a screen that is too small · 3 days | base, mux, team | 12/M8, 18/T3, 26/U7 | Register `/layout` with a description. Run it through the command menu and verify that preview leaves the layout untouched until confirmation. Snapshot one lead and five workers arranged readably at 120×40 and 240×60. Change the rules by file and verify the change. |
| 26/U16e (M6) | Run the M6 desktop usability pass under U16 and compare the terminal, desktop and phone on one task · 3 days | desktop, mobile, client, xtask | 26/U16, 26/U14, 22/D12, 28/R8a, 36/Q16, 30/H29, 36/Q26, 11/S8a | Exercise keyboard, mouse and input methods with installed clients. Race a stale phone action with a desktop answer. Show a failed rule without exposing a private cause. Verify each effect through an independent node reader and resolve or record each usability finding. |

- `26/U3` — Use `13/T13a` for chrome and local session overview tests.
- `26/U4` — Run the mouse script through `13/T13a` and retain the three real terminal runs.
- `26/U2` — Run the menu script through `13/T13a`.
- `26/U6` — Run the composer key table through `13/T13a`.
- `26/U7` — Test the M2 commands registered here and the production route on the submitted request. `26/U15` registers `/help` and `26/U17` checks the live routes.
- `26/U8` — Prove the M2 URL kind with a fixture resolver, including denied and absent resolvers.
- `26/U15` — Register and exercise `/help` after `26/U7`. Check the M2 command inventory before `26/U17` exercises the live routes and `26/U16a` runs the usability pass.
- `26/U16a` — Fold the production recovery and week-of-use checks from Q7 into the existing usability pass.
- `26/U11` — Register and exercise `/layout` with preview in M3a on the M2 command menu.
- `26/U16e` — Fold the joined three-client and input-method checks from Q17 into the desktop pass.

## 27 · `plans/areas/27-agent-collaboration.md`

Replace `27/K1a`, `27/K6`, `27/K12`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 27/K1a (M3a) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read. **no mail**, it serves tickets, posts and questions of a board · 2 days | proto, store, safety, tools | 11/S2a, 17/F3, 14/A4, 35/S4, 35/S9 | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record. A denied path and a marker in an innocent file both fail before a reference or deduplication result is returned. |
| 27/K6 (M3a) | Record overlapping edits per worktree and show access-checked diffs while claims are current · 3 days | safety, team, tools | 14/A4a, 14/A14 | A permitted second editor receives the conflicting range and diff. A revoked reader loses the diff, an expired claim clears and an unknown revision cannot imply a clean file. |
| 27/K14 (M5) | Transfer an authorized review bundle with a requester pin and run the blind review on another host · 3 days | team, net, node | 27/K4, 27/K10, 18/W2c, 31/B10, 33/M6, 18/W4 | Disconnect during transfer and between verdicts. Verify the exact branch and reviewer rights before opening. Reap the remote checkout only after the requester can restore its commit. A lost reply never releases a single verdict. |
| 27/K12 (M8) | Evaluate rooms after version 1 against measured gaps in ticket threads · 2 days | team | 27/K2, 31/A3, 27/K13 | Require an observed need before enabling rooms. If enabled race join and removal, prove current audience and bound wake loops. Otherwise record the negative decision and advertise no rooms. |

- `27/K1a` — Refuse excluded files and matching bytes before attachment admission.
- `27/K6` — Show scoped overlapping edits with access-checked diffs, expiry and unknown writers.
- `27/K12` — Conditional rooms over typed posts and existing wake budgets.

## 28 · `plans/areas/28-android-app.md`

Replace `28/R0`, `28/R1`, `28/R8`, `28/R11b`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 28/R0 (M4) | Spike, toolkit on Android. What cannot be Rust. An empty app built and installed from `rowan` (M4, first days) · 2 days | mobile | 22/D0 | A signed debug package runs on the owner's phone. The list for N4 is written. Record a Seam-built empty app on rowan and the N4 list. A rollback keeps the project with one allocator. No unapproved foreign-language code. |
| 28/R1 (M4) | Connection and pairing in M4 using the M2 one-node exchange in `20/N5a`, a device key in the Android keystore, QR scan, three words and reconnect · 3 days | mobile, client | 28/R0, 10/P5a, 20/N5a | Scan the QR displayed by `seam pair` on a reachable node, compare the three words and confirm the chosen grant. Kill the app and reopen it. It reconnects without asking and retains only the approved grant. A revoked phone is refused. |
| 28/R13 (M4) | Handle MCP forms and URL elicitation with native controls, origin warning and foreground recheck · 2 days | mobile, client | 28/R3, 28/R5b, 29/MC9 | Answer a form, switch apps during URL interaction, expire a request and replay a reply. The eligible answer arrives once. A link cannot certify success, grant secret use or expose a private reply on the lock screen. |
| 28/R8 (M4) | Usability pass with the owner on their phone (M4, end of the two weeks) · 3 days | mobile | 28/R2, 28/R3, 28/R4, 28/R5, 28/R5a, 28/R5b, 28/R6, 28/R7, 28/R12, 35/S18, 28/R13, 33/M14, 31/S2, 25/X7h, 33/M20 | The owner runs a team for a day from the phone alone over a network that already works. On the owner's device, exercise a lost app, ordinary question, use approval and interrupted work. Replay the recorded gaps before owner sign-off. Trial time is separate. |
| 28/R11b (M5) | The app's side of push, register, show a notification with the app closed, open the question sheet at that question · 2 days | mobile, client | 28/R11, 28/R5b, 23/V12 | With the app closed, a new approval and a new board question each raise a notification on the paired phone. Tapping the second opens `R5b` on it. The text carries no command, diff or question text. Close the app, send a remote question, then revoke the device. Push contains an opaque hint. Reconnect cannot disclose a stale question or answer twice. |

- `28/R0` — Start Android on qualified native teams under 06 with the old system alongside.
- `28/R1` — Scan the QR from the M2 binary on the M4 phone and reuse that enrollment after restart.
- `28/R8` — Verify two weeks alongside 0.2.0, a phone-only day, interrupted questions and new workflow.
- `28/R11b` — Verify wake and decision on the selected live push route.

## 29 · `plans/areas/29-mcp.md`

Replace `29/MC8e`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 29/MC8e (M3b) | Client catalogue reads and brokered tools · 3 days | mcp, node, agent | 29/MC8d, 14/A4, 17/F3, 14/A17 | A multi-page list follows each opaque cursor once and stops at the final page. A 2025-11-25 invalid tool input reaches the caller as a typed `isError` result. Audio, structured results and resource links stay typed where supported. Completion context is sent only where supported. An excluded tool and ungranted resource are rejected before send. Drop a deferred schema between listing and call. Require fresh resolution and send no stale arguments. |
| 29/MC18 (M4) | Exercise both MCP roles, outside lead and one run across reconnect. Compare legacy bytes · 3 days | mcp, guest, xtask | 29/MC17, 29/MC8e, 29/MC7, 19/G4a, 31/B6, 35/S17, 33/M8, 25/X1, 34/C13 | Launch both stdio peers and loopback HTTP. A guest uses a board tool, a native step calls an external fixture server and an elicitation returns once after disconnect. Check actual side effects and every legacy schema. |

- `29/MC8e` — Require 14/A17 and exercise catalogue changes at call time.

## 30 · `plans/areas/30-history-and-automation.md`

Replace `30/H2`, `30/H25`, `30/H17`, `30/H18`.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 30/H2 (M3b) | Scoped before-image refs, reservation and expiry · 2 days | store, node | 30/H1, 11/S2a, 17/F3, 17/F6, 35/S4, 35/S9 | Equal allowed content deduplicates without sharing access. A secret-pattern path or matching payload is not stored, even on an ignored file selected by an otherwise eligible exact edit. Active undo pins bytes, and expiry, quota or failed sync makes coverage explicit. Rename to an allowed path and edit a marked value. No retained image, fingerprint exposed to the caller or recoverable patch. |
| 30/H25 (M6) | Spawn with permitted trigger evidence · 3 days | node, team, safety | 30/H24, 30/H26, 27/K2, 17/F3, 17/F6, 17/F7, 33/M8, 30/H23 | A verified failed build started by the owner spawns one scoped agent with its block. A guest sends a command that really fails. The reaped exit is visible and causes no spawn without an exact exception. Run the same case with an unnamed person who has pane input rights. Forged marks, guest events, patterns and file changes refuse spawn without the exact user exception. Incomplete or inaccessible evidence never widens a grant. Fire one adopted local diagnostic within its cause and cost limits. On a loop, revocation, changed inputs or exhausted count launch nothing. Every outward action still needs a fresh person. |
| 30/H17 (M7) | Test judge with pinned command and success paths · 2 days | team, tools, safety | 30/H15, 14/A5, 17/F3, 17/F6, 17/F7, 33/M5, 33/M12 | Use base-pinned command, tests and fixtures. A candidate rewrites a fixture and is flagged, its result requires a human decision, and a forged exit or closed-network attempt cannot beat a valid candidate. Change a test path or promote a candidate after a changed base. No ordinary winning score bypasses a required check or reuses another candidate's result. |
| 30/H18 (M7) | Read-only model judgment and one durable decision · 3 days | proto, team, node, safety | 30/H17, 27/K4, 17/F3, 17/F6, 17/F7, 17/F9, 33/M25, 34/C16 | Bound reviewer reads to the authorised results, base success-path diffs and budget. Race choices, reject a stale candidate, and admit no automatic choice when all candidates fail or the proposed winner has changed success-defining paths. Reject an otherwise readable future outcome and another candidate’s draft. A replayed counterexample changing the criterion requires renewed adoption. |

- `30/H2` — Exclude both protected images from undo and mark the coverage gap.
- `30/H25` — Fold bounded recurring diagnostic missions into the existing rule engine.
- `30/H17` — Reuse the independent observation evaluator for speculative candidates.
- `30/H18` — Time-limit the evidence visible to the judge and compare authorized counterexamples before choice.

## 31 · `plans/areas/31-work-and-context.md`

Replace `31/A6`, `31/B6`, `31/S2`, `31/B9c`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 31/A6 (M3a) | Build scoped work cards and folder board lines for agents. Include label descriptions in `task_read {view: context}` · 2 days | team, agent | 31/A1, 31/A2, 31/A3, 31/A4, 14/A6, 34/C2 | Snapshot the actual model requests. Verify that blocking questions and pinned titles are never cut at 400 tokens. A change of a pinned post changes the section once. A pin on the board thread is in every ticket's card. A pin on a ticket's thread only in that ticket's. Overflow the normal card with pinned posts and questions. Preserve required facts by reference with sizes and fetch actions, or stop for a narrower scope. No clipped decision becomes instruction. |
| 31/A11 (M3a) | Link optional verification receipts, stale status and reverify actions to the work card · 2 days | team, client, store | 31/A5, 33/M5 | Keep a completed ticket done when proof fails. Show the outstanding check and the caller’s next allowed action. Change a rule, reverify and retain the superseded result. A plain board requires no checks. |
| 31/B6 (M4) | Expose `seam_task_*`, `seam_post` and `seam_ask` through the board role manifest with scoped work cards and overlap warnings. Use the board role defined above (member or lead). `29/MC3` tests the registration mechanism with a fixture manifest. Register and test the real role and tools here. Keep the legacy 36 unchanged · 2 days | mcp, node, guest | 31/A2, 31/A3, 31/A4, 29/MC3, 19/G3, 31/A6, 27/K6 | A stock MCP client sees the three tool families in `tools/list` for a member of the board and not for a principal that is not one. The 36 legacy schemas are byte-identical to before. A guest's `seam_ask` reaches a person's inbox and the answer returns to the guest as its next input. A guest receives its permitted work card and applicable overlap warning. A revoked seat gets neither. |
| 31/S3 (M4) | Broker explicitly approved Git push and draft PR operations separately from the read-only GitHub link · 3 days | team, node, safety | 31/S1a, 35/S17, 17/F5, 17/F8, 18/W6 | Require a fresh human decision for the exact remote, ref and content. A changed head or fork fails. Lose the response and reconcile before retry. No worker receives a credential, reusable socket or merge authority. |
| 31/S2 (M4) | Run [06](../06-build-process.md) as repository workflow data on the generic runner. Require the workflow’s principal to hold the `lead` role on the board. Use the ticket as a neutral brief, seal and publish both verdicts together and record plan-changing answers as decision posts · 3 days | team, node | 18/T9, 18/T10, 27/K4, 31/S1a, 31/S1b, 02/S2, 33/M14, 33/M18, 18/W6, 02/B11, 18/W2c, 33/M6 | Refuse a workflow principal without the board’s `lead` role. With an eligible principal, the fake provider and the fake GitHub link, a package imported by `02/S2` as a ticket with no GitHub issue goes through the workflow. The first verdict is submitted and the node restarts, nothing is published, the ticket shows "GLM ✓ GPT –", and neither reviewer can read the other's verdict. The second verdict is submitted and both are published to the pull request once, together. A plan-changing owner answer to an `ask` of the workflow produces a decision post naming the PR that changes the plan, and the ticket stays in `review` until that PR's merge suggestion is accepted. Race a force-push, lost publisher reply and unrelated external merge. No stale approval or automatic closure from GitHub. Verify independent eligible families, the two-start Gemini exception, closure of findings, final approval on the reviewed head, a preserved checkout and a non-author lead’s isolated squash. Replay the historical cutover fixture. |
| 31/B9c (M5) | Promoting a replica with the home epoch fence · 3 days | team, node, net | 31/B9b, 20/N18 | A fresh human is needed, is told what may be missing and is offered to stop the old home. Sequence, partition the home from a replica while a client can still reach the home, promote the replica, write on both, reconnect, the old home stops accepting writes for the board, what it accepted after the promotion shows as `conflict` on both sides, and nothing is merged on its own. No promotion happens without a person acting. Exercise the specified human promotion while partitioned. Preserve both ordinary edit histories as conflicts. No replacement writer, use or publication under the new epoch until former producers are fenced and claims reconciled. |
| 31/B10 (M5) | Reserve a remote task claim at home and confirm an exclusive worktree lease at the intended base · 3 days | team, net, node | 31/B4, 31/B8b, 18/T15c, 18/W4, 27/K10, 31/B9c | Race two hosts, partition after creating the tree and repeat the claim. Only one confirmed attempt may publish. Stale or mismatched bases remain blocked. Reconcile or clean up the unconfirmed lease before allowing a successor. |

- `31/A6` — Check work-card overflow and origin. Required facts must fit or block explicitly.
- `31/B6` — Return scoped work cards and overlap advisories in guest results, preserving legacy schemas.
- `31/S2` — Bind reviews and CI to current subject. Verify preservation, final approval and merge.
- `31/B9c` — Keep conflicting edits, fence irreversible mission actions during promotion.

### Mirrors in area 31

Replace the three existing mirror rows here too. These repeat the definitions in 14, 27 and 28. Replace `02/S2` separately from the first table above.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 14/A12 (M2) | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with no task) on 17's approval of kind `question`. Delivery of a sent answer into the asker's thread as steering or a new turn. The card model. Saving and sending is `17/F5`'s, through `approval/respond`. The card is drawn by `13/T9` and `26/U9` later · 3 days | tools, agent, proto, client | 14/A4, 14/A9, 17/F5 | A worker asks three questions, blocking, and a scripted client (against `approval/respond`, not the transcript) answers the set. The node restarts between the answer and its delivery. One answer item arrives and the turn continues. A non-blocking answer arrives as steering. A revision after Send arrives as one more item. The `todo` shows in the pane. The race between senders is `17/F5`'s test and is not repeated here. Keep a blocking set unanswered for an hour of fake time with no client. On reconnect resume once with the sent answers. |
| 27/K1a (M3a) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read. **no mail**, it serves tickets, posts and questions of a board · 2 days | proto, store, safety, tools | 11/S2a, 17/F3, 14/A4, 35/S4, 35/S9 | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record. A denied path and a marker in an innocent file both fail before a reference or deduplication result is returned. |
| 28/R11b (M5) | The app's side of push, register, show a notification with the app closed, open the question sheet at that question · 2 days | mobile, client | 28/R11, 28/R5b, 23/V12 | With the app closed, a new approval and a new board question each raise a notification on the paired phone. Tapping the second opens `R5b` on it. The text carries no command, diff or question text. Close the app, send a remote question, then revoke the device. Push contains an opaque hint. Reconnect cannot disclose a stale question or answer twice. |

## 32 · `plans/areas/32-artifacts.md`

Replace `32/A1a`, `32/A5`. Add the other rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 32/A1a (M3a) | Define `Artifact`, `Version`, `QuestionSet`, `ArtifactId`, `Attachment.kind::Artifact` and the schemas and generated reference for `artifact_publish` and `artifact_update`. Use the node’s default store-budget interface. The board budget plugs in with `31/A1`. Standalone publishing never touches the board budget. Enforce entry types, parsed refresh refusal, deny and secret filters, blob budgets, 20 MB and 1,000 files per version, question extraction, notification results and a configurable 20 per day · 3 days | proto, base, store, tools, safety, node, team | 10/P1, 14/A12, 27/K1a, 11/S2a, 17/F3, 35/S4, 35/S9 | A generated page the size and shape of the 1.77 MB sample publishes in one call. A planted key is refused naming file and pattern. A denied file is refused with the rule. A version of exactly 20 MB and one of exactly 1,000 files are accepted. 20 MB plus one byte and 1,001 files are refused, naming the limit. Test against the store-budget interface, with the node's default and a fake board budget in the test. Charge a board artifact to that board’s budget. Publish a standalone artifact with a board budget that fails on any call. Verify zero calls to it and charge only the node’s default. With a small budget set, a publish that would pass it is refused naming the budget, and one that fits is accepted. An entry named `.xhtml` or `.svg` (or whose type is another XML) is refused naming the type. The same SVG inside a page as an `img` is accepted. A `.html` entry is served as `text/html` whatever it contains. **`meta refresh`**, parsed with tree construction and the scripting flag off, is refused in each of these forms, lower, upper and mixed case, attributes swapped, unquoted values, tabs and newlines inside the tag, a character reference in the value, in the head and in the body, **inside `<noscript>`**, **inside `<svg><foreignObject>`**, and inside the markup of an `<iframe srcdoc>`. A `meta` inside an HTML comment, a JSON string, a `<script>`, a `<textarea>` or a `<title>` is accepted. The 21st publish in a day is held and the agent is told. `notify` names one person who may read the thread and one who may not, the result names the second in `not_notified`. A crash between blob write and commit leaves nothing and the sweep removes the blob. Place a marker separately in a fallback, filename, metadata field, embedded question and blob. Reject each before persistence or preview. |
| 32/A5 (M5b) | Shares and the node endpoint on loopback or a Unix socket, behind the operator's proxy · 3 days | node, safety, proto, sys, tui | 32/A1b, 32/A3b, 20/N1, 20/N17, 17/F5, 35/S15 | An agent's request is a fresh-human approval. *Allow* is once-only and a session rule is refused. The address reaches only the person who allowed it. Another attached viewer, the agent's tool result, the thread, the event stream, the history and the audit view show none. The share serves its one version's entry file. A version 2 published after minting, another artifact and an altered signature are refused. The endpoint binds only to loopback or a Unix socket. A `Host` other than the configured one is refused. With publishers `none`, an allow-list and `all`, the share serves the preview's header bytes with the same scripts rule. An expired (7 days, fake clock) or revoked share is refused, and so is the share of a deleted artifact. Snapshot the *Share* card (the version and the entry file's hash, "anyone with the link", the days, the scripts rule, "shown to you only", "revocable") and the revocation notice. A link holder cannot answer or fetch another version. Delete or revoke between range reads. Next fetch fails, a fresh clean browser gets no privileged bridge. |
| 32/A7 (M6) | Support the owner’s multi-file page with relative assets under a bounded, versioned manifest · 3 days | preview, node, client | 32/A3b, 32/A3d, 35/S15 | Open an index and its relative image in the real system browser. Reject escaping, aliased, missing and cross-version dependencies. Check the size and file limits, the existing script policy and immediate withdrawal on the next asset request. |

- `32/A1a` — Refuse a secret in any artifact body, fallback, metadata or embedded question.
- `32/A5` — Exercise actual access, withdrawal and content policy on shares.

## 33 · `plans/areas/33-missions-and-evidence.md`

Add all rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 33/M1 (M3a) | Define optional outcomes, non-goals, owners, checks and limits. Adopt one exact revision by an authenticated human decision · 3 days | proto, team, node | 10/P3a, 31/A1, 17/F5, 31/A4 | Represent a file-free goal and a multi-repository goal. Reject a duplicate obligation, unknown reference, absent owner or unbounded retry. Neither a ticked ticket, an answer nor a forged actor can adopt the goal. A stale revision fails. |
| 33/M3 (M3a) | Pin the success predicate, required observations and full input manifest independently of the candidate · 3 days | team, safety, store | 33/M1, 18/W1b, 14/A13, 02/B10 | Hash executable identity, argv boundaries, inputs, fixtures, working directory, relevant environment, resources and required observations. Changing a script behind unchanged argv invalidates it. Distinguish the base from the subject tree and its dirty files. Include only safe references to private inputs. |
| 33/M4 (M3a) | Run a check in a disposable writable tree with an independent observer and preserved subject · 3 days | team, sys, node | 33/M3, 18/W2b, 18/W3c, 35/S15, 14/A16 | A candidate modifies fixtures or attempts to write the judge's result. It cannot pass. A clean check proves a postcondition via a separate process, retains the subject and releases the slot only after all writers stop. |
| 33/M5 (M3a) | Reduce existing execution receipts into typed observations and evaluate each required check · 2 days | team, store | 33/M4, 11/S5 | Replay missing, malformed, duplicate, degraded, inapplicable, failed, blocked and unknown results in every order. Live evaluation and a fresh fold agree. No inherited headline success. Skipped, timed-out, stale and conflicting results cannot pass. An exit of zero without the required observation fails. |
| 33/M6 (M3a) | Seal neutral review inputs and bind each independent verdict to its assigned principal and subject · 2 days | team, safety | 27/K4, 34/C5, 33/M3, 27/K13, 02/B11 | Fresh read-only seats receive the exact subject and approved references. Reject an answer field in the dispatch, same principal, wrong assigned identity and inherited context. Test both submission orders and restart. |
| 33/M8 (M4) | Map one adopted scope onto one existing workflow run and verify coverage under the frozen bounds · 3 days | team, node | 18/T10, 18/T18, 18/T20, 33/M1, 33/M5, 31/A11, 18/T23 | Start from one command, an existing board or a fresh project. Stable keys give one run and one mapping. Refuse missing outcome coverage and show the ordered plan and cost bounds before dispatch. |
| 33/M9 (M4) | Check reachability across workflow, ticket, approval and resource waits. Return the next permitted action · 3 days | team | 33/M8, 31/A5, 18/T21 | Enumerate small graphs with deferred checks, cancelled dependencies, approval waits, resource waits and split children. Reject cycles and unreachable completion. Each accepted blocked state has a wake source or named remedy. A check waiting on its own occupied slot is detected before dispatch. A caller without authority gets no private action. |
| 33/M11 (M4) | Recover a workflow attempt across claim, lease, command and result boundaries under 18’s existing recovery rules · 3 days | team, node | 31/B4, 18/T11, 14/A19, 33/M9, 18/T19, 18/T22 | Crash after each boundary. Only one attempt is eligible to publish. Orphans are reported. An unresolved external operation blocks retry, a safe read may rerun with a new ID. |
| 33/M18 (M4) | Publish the pair of sealed reviews through a separately approved action and reconcile a lost reply · 3 days | team, node, xtask | 18/T19, 17/F5, 33/M6, 02/B11, 31/S1a, 31/S3, 18/T10 | Publish both verdicts as one payload. A fake publisher loses the acknowledgement. Reconcile by round ID and head before retry. No phantom submission, partial disclosure, new GitHub credential in the node link or merge right. A different head prevents publication even if the old approval survives a restart. |
| 33/M12 (M4) | Invalidate affected observations by producer, output, input and toolchain revision · 3 days | team, store | 33/M11, 34/C9, 33/M1 | Change one fixture, one producer output and then the toolchain. Dirty all consumers and preserve independent observations. Missing dependency coverage invalidates the entire affected scope. |
| 33/M13 (M4) | Adopt a revised goal in a linked successor run after previewing changed work and cost · 2 days | team, node | 33/M12, 18/T20 | Preview the affected work and cost. A late approval or result from the old branch cannot advance the new one. Preserve expenditure and unrevoked independent evidence. |
| 33/M14 (M4) | Check the actual integration result and record one outcome with residual work and authenticated next actions · 3 days | team, node | 33/M12, 33/M6, 18/T23, 18/T27, 18/T21, 31/A11, 33/M13 | Join two passing branches that fail together. Refuse completion until the assembled artifact passes its own check and required judgments arrive. Atomically record outcome, wake and residual work. A reconnect without chat recovers the failed prerequisite, costs and current actions. A stale action is refused. |
| 33/M20 (M4) | Show pending checks and revision-bound decisions on the phone · 2 days | mobile, client | 33/M14, 28/R5a, 28/R5b | Kill the phone app after answering. Restore the same revision and missing check. A decline is delivered once and does not grant an operation. |
| 33/M29 (M4) | Recover a lost lead from the run ID under a new epoch with no inherited approvals · 2 days | team, node | 33/M11, 18/T7, 33/M14, 18/T19 | Restart without the original conversation and race two replacements. One accepts the run. Superseded instructions, stale leases, unapproved effects and the original personal approvals cannot advance it. |
| 33/M23 (M5) | Reconcile late results and unknown spend for cloud and guest attempts by handle · 2 days | guest, team | 18/T17a, 18/T17b, 19/G14, 31/B10 | Observe a lost handle and a delayed result against a changed base. Preserve unknown and spend, refuse automatic relaunch or integration. Verify pinned successes separately per vendor. |
| 33/M22 (M5) | Recheck remote evidence against host, producer, current claim and selected inputs. Require a local rerun on doubt · 3 days | team, node | 27/K10, 34/C15, 33/M14, 31/B10, 27/K14, 33/M11, 35/S19 | Lose the link during upload. Verify subject, content, attempt and producer once. An untrusted remote claim requires a local rerun. A moved home rejects an old completion. |
| 33/M24 (M6) | Desktop evidence, cancellation and pivot controls · 2 days | desktop, client | 22/D14, 33/M13, 33/M20 | From Windows inspect an old result, compare proposed scope, stop dispatch and approve a successor. A mobile race wins once and the old view refreshes. |
| 33/M26 (M7) | Reduce a failed run to a reproducible offline regression proposal for a human reviewer · 2 days | team, seam, xtask | 33/M11, 36/Q2, 11/S8a | Reduce a stalled run to a sanitized offline fixture, reproduce the failing transition, link a product fix separately from a harness fix and require the original input to pass before clearing either claim. |
| 33/M25 (M7) | Replay an approved counterexample across speculative candidates and the joined tree · 3 days | team, agent, node | 30/H17, 33/M14 | An independent failing case against A is authorized and replayed against B and the combined tree without leaking drafts. A case changing acceptance requires a new scope. No all-failed auto-winner. |
| 33/M30 (M8) | Coordinate two independently authorized changes on separate repositories and homes · 3 days | team, node | 33/M22, 31/B9c, 31/S3, 36/Q16 | Check a pinned pair of branches. After one approved merge, change the other base and lose the receipt. Show partial delivery, reconcile by identity, repeat affected checks and require a new decision. No invented rollback. |

## 34 · `plans/areas/34-context-and-memory.md`

Add all rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 34/C1 (M2) | Compile typed request groups deterministically for ordinary, streaming, compaction and standalone paths · 2 days | agent, llm | 14/A6 | Under the same inputs all paths select identical groups. Include schema, framing, reasoning and reply headroom. An oversized optional group cannot crowd out a smaller one. |
| 34/C2 (M2) | Recheck grants, route and encoded size after the last hook. Record per-request selection reasons · 3 days | agent, llm, node | 34/C1, 35/S11, 14/A8, 35/S23 | A last hook widens the request or changes provider. Recompute size and permissions, drop optional data deterministically or send zero bytes. Record included, omitted and estimated sizes without hidden text. |
| 34/C3 (M2) | Explain omissions and prefix changes through a viewer-scoped `seam context explain` and reproduce authorized selections · 2 days | proto, agent, tui | 34/C2, 13/T10, 15/L26 | An operator sees the cause of an omitted file, changed prefix and output reservation. Another viewer learns neither the private title nor its count. A revoked source prevents reassembly. |
| 34/C4 (M3a) | Rebuild the current ticket, corrections and latest permitted failure on resume · 2 days | team, agent | 31/A6, 27/K2, 14/A7 | Resume a worker after five unrelated broadcasts. Its next request has the latest correction, unsatisfied question and precise source links. A superseded answer is historical only. |
| 34/C5 (M3a) | Rebuild the permitted prefix for each fork or handoff. Isolate reviewers · 2 days | agent, team | 34/C4, 18/T3, 27/K3, 27/K4 | Hand one prefix to three workers with different grants and a private reviewer. Each gets only its accessible groups. No authority, pending approval, sealed draft or inherited private summary crosses. |
| 34/C9 (M3a) | Invalidate dependent summaries and cached groups on source withdrawal or revision · 3 days | node, store, agent | 11/S5, 34/C4, 34/C5 | Revoke a source during compaction, rebuild the index and resume a fork. No derived excerpt reaches a new prompt. An unrelated source remains available. Mark already sent facts as sent. |
| 34/C6 (M3a) | Propose typed lesson posts on the board with source revisions and links to supporting and contrary observations · 2 days | team, store | 31/A3, 33/M5 | A failed and successful approach produce two attributable observations. One hundred repetitions cannot promote either to instruction or erase the failure. |
| 34/C7 (M3a) | Review, pin, correct, expire and withdraw a scoped lesson through the existing post lifecycle · 2 days | team, node, tui | 34/C6, 34/C9 | An authorized person pins a scoped lesson. A conflicting source change flags it, a correction supersedes it, a revoked reader loses access. An agent cannot approve its own proposal. |
| 34/C8 (M3a) | Rank permitted task, path, symbol and explicit references deterministically over the board search projection · 2 days | agent, team | 34/C7, 31/B2 | Search a fixed project with distractors and competing branches. Filter permissions before ranking. Observe the expected source IDs and bounded bytes, independent of private rows. |
| 34/C10 (M3b) | Resolve symbols and dependencies on demand through the broker using existing project indexes or literal search · 2 days | tools, agent | 34/C8, 17/F3 | Resolve duplicate definitions on two worktrees, skip denied and stale files and return line ranges at the requested revision. Unknown languages fall back to literal search. |
| 34/C11 (M3b) | Export a redacted versioned thread and import it as a read-only archive · 2 days | node, store, seam | 30/H8, 35/S16, 34/C9 | Reject a corrupt, linked or oversized archive before publication. A valid import has new IDs, gaps, references and no live grants, waits, credentials or pending effects. |
| 34/C12 (M3b) | Forget and rebuild across retained context · 2 days | node, store | 30/H33, 34/C9, 34/C11 | Purge a permitted source after a summary and fork. Redact or quarantine every retained derivative. Report immutable history, prior exports and other custodians outside the guarantee. |
| 34/C13 (M4) | Enforce passage rights across guest, MCP and task-resource reads · 2 days | guest, mcp, team | 29/MC5, 31/B6, 34/C12 | A narrow guest reads one cited passage, loses access and cannot fetch by URI, cached prompt or structured reply. A public context item remains usable. |
| 34/C15 (M5) | Authorize every remote refill at home and reconcile corrections with active workers across a home move · 2 days | team, agent | 31/B9b, 18/T15d, 14/A9, 33/M12 | Move the board during a correction. Only the current home can supersede it. Pause future dependent effects, report any already issued and deliver one new card after reconnect. Partition after a hint, revoke the source and attempt a cache hit. No stale passage enters a new prompt. |
| 34/C16 (M7) | Limit historical forks and speculative judges to then-visible evidence and current permissions · 2 days | agent, team | 30/H13, 30/H17, 34/C15 | Fork before a decision and compare candidates. Preserve then-visible inputs subject to current rights. Future outcomes and another candidate's private memory cannot leak into a judge. |
| 34/C17 (M8) | Compare lexical, vector and hybrid retrieval offline under identical rights and resource limits · 2 days | xtask, agent | 34/C8, 34/C12, 34/C10 | Run held-out tasks with expected sources, revocations and memory limits. Publish recall, verified outcomes, latency, bytes and cost against C8. Reject a backend with leaks or no useful gain. |
| 34/C18 (M8) | Publish a redacted lesson to a named second project by fresh human decision · 2 days | team, agent, node | 34/C7, 34/C12, 34/C15, 17/F5 | Two readers share one source. A third lacks the grant and sees no hint. Revocation removes derived results. A separate redacted edition requires a fresh human decision and records its recipients. |

## 35 · `plans/areas/35-project-secrets.md`

Add all rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 35/S1 (M2) | Isolate locked project custody and private unlock in a helper separate from node credentials, including on headless hosts · 3 days | sys, node | 11/S7 | Authenticate the private channel. An untrusted child gets no usable descriptor. Lock or restart invalidates open handles. An unavailable unlock source leaves project secrets sealed. |
| 35/S9 (M2) | Match registered raw, escaped and encoded values across chunks or suppress unsupported output · 2 days | safety, sys | 11/S7 | Split a synthetic value and supported encodings at every byte, interleave sources, insert control sequences and rotate midstream. Withhold ambiguous tails. Oversize or unavailable matching suppresses the channel. Cover JSON, URL, hexadecimal and Base64 forms. An unavailable matcher withholds protected output. |
| 35/S2 (M2) | Store encrypted project entries with random immutable versions, a human-selected class and atomic replacement · 2 days | node, store | 35/S1, 11/S2b, 35/S9 | Kill during replace. Recover exactly the old or new usable version with one audit entry, never a value or guessable value hash in the journal. Default to protected. Only the person storing the value can explicitly declare a disposable fixture. Reclassification invalidates grants and cannot occur by config or tool input. |
| 35/S4 (M2) | Enforce one path, identity and content policy across all modes. Deny `.env`, its variants and unapproved examples · 2 days | safety, config | 17/F3, 16/C1 | Exercise dotfiles, aliases, hard links, case rules and swapped directories. Project overrides may narrow. Refuse unknown identity, unsafe roots and binary content without a permitted handling rule. Only an example whose content a person marked safe is readable. Any edit withdraws that exception. Even a routine human prompt cannot expose a real dotenv file. The committed manifest exposes only the variable names and descriptions to the model. |
| 35/S10 (M2) | Filter before holder retention, grid, replay, title, recording and tool publication · 3 days | mux, node | 35/S9, 12/M13, 12/M10, 11/S12 | Use two clients, scrollback, holder replay and a simulated crash. No matching bytes cross any surface. Private uses never create raw recordings or writable PTYs. |
| 35/S11 (M2) | Filter before tools, hooks and journal. Reject a final unsafe provider payload · 3 days | agent, node, llm | 35/S9, 14/A6, 14/A8, 15/L3 | Plant markers in path, file range, prompt, tool argument, provider error and hook rewrite. Inspect final outbound bytes, journal, crash diagnostic and replay. Withhold on filter failure. |
| 35/S3 (M2) | Provide person-only local set, list, rotate, remove and lock through private input · 2 days | seam, node, tui | 35/S2, 17/F5, 13/T4 | A marker typed through private input reaches no argv, terminal history, draft, log or snapshot. Remote and agent clients cannot set, reveal or enumerate ungranted entries. The class is shown before confirmation and defaults to protected. A project file cannot select fixture. |
| 35/S6 (M2) | Enforce the live command root and descriptor boundary without copying a clean project · 3 days | sys, safety | 35/S4, 17/F6, 17/F7 | A real child cannot read an excluded file via the original root, an alias, inherited handle, history, Git object or adjacent checkout. Refuse an unprovable view. No silent unsandboxed fallback. On a supported clean checkout run real Git status and reuse safe incremental build output on the next command. Keep brokered access to safe files on a refused command profile. |
| 35/S7 (M2) | Bind a private use grant to class, version, person, operation, inputs, destination, attempt and count · 3 days | proto, safety, node | 35/S2, 17/F5, 17/F3 | Bind the named use to person, principal, attempt, host, program digest, arguments, input and policy revision, destination, TTL and count. Race two final uses, stale approval and revoke. At most one reservation. A fixture grant cannot address a protected version. A session pattern can narrow only the listed use. |
| 35/S5 (M2) | Preview and import literal dotenv entries privately with an idempotent migration and Git-history report · 2 days | node, sys, seam | 35/S3, 35/S4 | Preview names only. Refuse executable syntax, ambiguous duplicates, links and replacement races. Import twice without duplication, leave the file excluded and untouched, show tracked and residual copies. A deleted ancestor entry and a linked object store appear as exposure or unverifiable history without disclosing bytes. Recommend rotation. Keep the original file excluded in every mode. |
| 35/S9a (M2) | Release only a bounded status or independently verified result from a strict operation · 2 days | safety, sys | 35/S7, 35/S9 | A fixture service tries to echo the value in a status, response, filename and error. Return only the declared code and independent error class. No arbitrary body, pane or artifact is published. |
| 35/S22 (M2) | Custodian recovery and audited loss of the unlock source · 3 days | sys, store, node | 35/S2, 35/S3, 11/S2c | Restore a sealed store under separately held recovery material. A stale generation starts locked with use denied until revalidated. A missing recovery source requires replacement. No active lease survives. |
| 35/S23 (M2) | Before the first model request or tool, offer exclusion or refusal for unmanaged secrets. Offer import only when S5 is installed · 2 days | node, safety, client | 35/S4, 35/S6, 35/S11, 17/F10 | A tracked, ignored or aliased `.env` file stays invisible even before vault setup. Start a safe project, block an unprovable profile and verify zero outbound bytes on refusal. Exclusion leaves originals untouched and names available only through the safe manifest. |
| 35/S8 (M2) | Use protected values only inside the node on its own authenticated connection to a fixed destination and operation · 3 days | sys, safety, node | 35/S6, 35/S7, 12/M11, 35/S9a, 17/F11 | A fixture service receives authentication once. Mutating arguments, project code, redirects or destination cannot receive or retarget the value. No child descriptor, environment, shell carry-over or interactive input exposes it. Loss after send is unknown and retains the debit. |
| 35/S12 (M2) | Approve a named secret use in the terminal with class, actor, target, manifest, lifetime and output policy · 2 days | tools, tui, node | 35/S8, 35/S10, 35/S11, 14/A4, 13/T9, 17/F11, 35/S23, 35/S5, 14/A5 | A model can request only an allowed operation by name. Show the person the effective rights, changes and exposure. Return only S9a results for strict use. A changed input invalidates approval. Standalone exec refuses node custody. |
| 35/S13 (M2) | Rotate and revoke at M2, cancel owned uses, reconcile late effects, audit without values · 3 days | store, safety, node | 35/S12, 11/S6, 17/F10, 11/S24, 35/S22 | Lock or rotate while queued and after launch. Reject pending uses, cancel affected owned children, show any unresolved use. Restore a backup without reviving grants. Audit actor, template, version, host, time and outcome without values. |
| 35/S25 (M2) | Direct use of one person-declared disposable fixture by one approved command. Prefer a private descriptor, otherwise use the child environment. Show “the command's own code can encode or send the value” on the approval card · 3 days | tools, node, safety, sys, tui | 35/S9, 35/S13, 14/A5, 18/W3a | Bind program digest, arguments, manifest, version and expiry. A changed program or arguments always ask again. A changed tree asks again unless covered by an explicit human session pattern. Reject protected values, replay and expired patterns. Run an offline database test that needs the fixture and fails a known assertion, return scrubbed stdout and stderr marked untrusted, and verify the next shell, holder and journal have no value. Network defaults to none. Refuse named-host requests until 17/F8 can enforce them. Snapshot the terminal warning and require the same text on later clients. Demonstrate with synthetic data that obfuscation can defeat scrubbing. Never claim secrecy for this class. |
| 35/S6a (M3a) | Construct an opt-in filtered project view once per lease from allowed file identities · 2 days | sys, safety | 35/S4, 17/F3, 35/S6, 18/W3a | Check all reachable aliases and abort on races or an incomplete scan. Omit excluded bytes, special files, unrelated metadata and original object databases. |
| 35/S6b (M3a) | Return protected snapshot edits with preimage checks and refusal of excluded files · 2 days | tools, sys | 35/S6, 14/A13, 35/S6a | In a protected snapshot export only reviewed permitted deltas with expected preimages. Create a new sensitive file, race the source and cancel after staging. No blind overwrite or publication. |
| 35/S15a (M3a) | Qualify the opt-in filtered lease against Git history and linked object stores · 2 days | sys, team | 35/S6a, 18/W0, 35/S6b, 18/W1b | A tracked fixture has a removed sensitive path still reachable in an ancestor and a linked object store. Supply a verified filtered snapshot with no shared refs, or block Git access before launch. On a supported host build successfully and export one allowed change. A concurrent source edit prevents the second export. Show the unavailable Git features. |
| 35/S14 (M3a) | Attenuate use grants down the team and share the remaining count across siblings · 2 days | team, safety | 35/S13, 18/T7, 27/K13, 35/S25 | Children share a parent's remaining count, never inherit by name alone. Reassignment, park and changed epoch invalidate prior use. Reviewer defaults to none. |
| 35/S15 (M3a) | Exercise content policy at board, mail, shared files, image send and artifact admission · 3 days | node, team, safety | 35/S9, 27/K5, 27/K2, 31/A3, 32/A1a, 31/A9 | Try publishing an excluded or marked file and an opaque unapproved bundle through each path including a provider image block. No denied bytes or handles enter an index, preview, blob or recipient view. |
| 35/S16 (M3b) | Protect history and extensions. Test outbound MCP auth only via a fixed connector · 3 days | node, mcp, ext, store | 35/S15, 16/C8, 29/MC8e, 30/H3, 29/MC8, 29/MC11 | Intercept a synthetic marker on undo, before-image, export, extension and server paths. Reject before storage or dispatch. A declared connector can authenticate one fixed request without sending a key in tool arguments. |
| 35/S24 (M4) | Serve a disposable test database through an isolated endpoint authenticated by the node for a protected operation · 3 days | safety, tools, sys, node | 17/F8, 35/S13, 14/A5, 18/W3a, 35/S16 | Run mutable tests with no upstream credential or general network. Locate a failing migration by test, line and database error in bounded scrubbed output marked untrusted. Fix it and pass a fresh run. Check the build script, files, streams and model request for a planted key. Cancel, expire and deny an unsupported driver. |
| 35/S17 (M4) | Expose only separately granted broker operations to guests and inbound MCP seats. Supply neither project values nor reusable credentials · 3 days | guest, mcp, node | 35/S16, 19/G3, 29/MC3, 17/F8 | Neither client receives a value or ambient environment grant. A named action requires an authorized seat. A changed server or forwarded seat cannot consume it. Labels disclose vendor-owned credentials. An agent-controlled server never receives a project secret through stdio environment variables. |
| 35/S18 (M4) | Phone private-use card, actor and target recheck after unlock, rotation or reconnect · 2 days | mobile, client | 35/S12, 28/R3 | Show project, operation, target, version and expiry. Race terminal and phone, background during rotation. Exactly one current decision with no secret in notifications. Both classes show the applicable warning and a changed manifest invalidates the pending answer. |
| 35/S19 (M5) | Execute on the named custodian and recheck live authority on every retry or promotion. Never forward a value over the mesh · 3 days | net, team, safety | 35/S14, 20/N10, 18/T15a, 31/B8b, 31/B9c, 23/V12, 35/S24 | Drop the receipt, partition and revoke. No value, portable bearer grant or offline approval crosses the link. A missing binding blocks. Reconnect reconciles the original request once. A new SSH worker can request a scoped test at the custodian and receive S24 diagnostics. Promotion fences the old request. A fixture needed locally requires a person to provision it there. |
| 35/S20 (M6) | Desktop approval, revocation and one decision across three devices · 2 days | desktop, client | 35/S18, 35/S19, 22/D6 | Race all three clients against a remote use and an old phone push. One current answer, no value in display, clipboard, crash report or push. Show the class and exact fixture warning before an eligible use. No value can be set remotely. |
| 35/S21 (M7) | Independent end-to-end disclosure audit with a known failing sink · 3 days | xtask, safety | 35/S20, 21/S17, 30/H17, 35/S24 | Trace canaries through every supported path including SSH, backups, MCP logs and speculations. A deliberately added raw sink fails. A malicious authorized command demonstrates the stated limit in an isolated fixture. |

## 36 · `plans/areas/36-qualification-release-support.md`

Add all rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 36/Q1 (M0) | Register runnable scenarios with independent observers and automate negative controls for skips and false success · 3 days | xtask | 02/B8, 03/X7 | Every declared result names a target, observer, forbidden outcome, input and platform. A skipped case, stale receipt, mock in the system under test or successful no-op cannot close it. |
| 36/Q2 (M0) | Drive seeded protocol, crash and reconnect faults and minimize reproducible failures · 2 days | xtask, proto | 10/P7, 11/S2d | Lose replies, reorder reconnects and kill at a seeded boundary. A second reader sees exactly the expected state. Persist a minimal failing seed. |
| 36/Q3 (M0) | Measure occupied minutes by host, test and review stage per accepted head · 2 days | xtask | 02/B1, 02/B11 | Measure per-host clean and incremental build, suite, queue, review and merge times. Reject a benchmark skipping the actual consumer. Report median and tail with hardware and sample count. |
| 36/Q4 (M1) | Install and remove a staged Linux build from a clean home preserving user state · 2 days | xtask, seam | 02/B5, 13/T16, 11/S9, 11/S13 | Install a staged binary in an empty unprivileged home with no compiler. Run, restart, uninstall and reinstall without removing user data. Wrong architecture leaves the prior binary. |
| 36/Q25 (M1) | Verify the joined multiplexer and compare timing, memory and idle behaviour on a fixed host · 3 days | xtask | 36/Q3, 36/Q4, 12/M15, 26/U16, 10/P7, 11/S2d, 36/Q1, 36/Q2 | Run two clients and five installed CLIs in ordinary panes. Compare screens before timing. Detect a seeded regression against the 02 attach, startup, echo or idle budgets. Retain version, host, warmup, sample count, variance and raw results. An incomparable machine establishes a separate baseline. |
| 36/Q6 (M2) | Build an independent coding corpus with held-out tasks, refusal controls and external oracles · 3 days | xtask | 13/T17, 10/P7, 14/A14, 36/Q1, 11/S2d, 34/C3 | Seed implementation, diagnosis, refactoring, refusal and recovery tasks with test oracles outside the checkout. Fail a no-op patch, rewritten fixture, ignored error and leaking trace. Reconstruct a missing input with C3 and deny a second reader access to the hidden item. |
| 36/Q9 (M3a) | Compare one isolated worker with the same in-process workload · 2 days | agent, sys, xtask | 18/T25, 18/W3b, 17/F11 | Demonstrate broker-only effects, bounded memory, crash isolation and recovery of one child. Record whether the in-process design qualifies. A failed mandatory limit keeps adoption blocked. Compare memory and surviving work with the same workload in process. Record the hosting decision without automatically switching runtimes. |
| 36/Q8 (M3a) | Run 50 agents under faults and compare recovery and cost to an independent fold · 3 days | xtask | 18/T25, 31/A10, 32/A4, 27/K11, 23/V5, 26/U16a, 18/W3b, 26/U16b, 35/S15a, 34/C8 | Run three team shapes, kill and reconnect for hours, compare outcomes, leaks and costs to an independent fold. Report live and simulated results separately. Publish the measurement even on failure. Block M3a exit until corrected. Exercise both a live lease and an opt-in filtered lease. A hidden board post must leave permitted retrieval unchanged. Check the 02 idle-agent and wake budgets. |
| 36/Q10 (M3b) | Repeat profiles, skills, routes and extension checks against the same dated workload · 2 days | xtask | 16/C10, 16/C11, 15/L20, 15/L22, 36/Q8, 26/U16c, 36/Q6, 34/C10, 34/C12 | Exercise each then-shipped skill from its own documentation and compare two profiles, routes, quotas, fallback and context costs on fixed tasks. Record nightly live evidence separately from replay. A wrong-worktree symbol and a purged summary invalidate the run. Refuse a hidden fallback. |
| 36/Q13 (M4) | Recover after interrupted state upgrade. Test restored incarnation and incompatible rollback · 3 days | store, node | 35/S13, 35/S22, 11/S6, 11/S21, 34/C9 | Interrupt schema migration at each journal boundary, restore with fresh incarnation, refuse rollback on incompatible writes and retain unknown effects. Separate protected keys from backup and require fresh grants. |
| 36/Q12 (M4) | Privately install and update on a real phone. Revoke and recover a pending answer · 2 days | xtask, mobile | 28/R7, 28/R12 | Install a staged package on a fresh device. Update during a pending answer, rotate and revoke. Downgrade is safe or explicitly refused before data changes. Only the owner distributes. |
| 36/Q28 (M4) | Exercise the agent and client performance budgets on real paths including live idle timers · 2 days | xtask, node, client | 36/Q25, 13/T14, 15/L14, 16/C13, 25/X7h | Compare captured inputs to delivered frames, heap per idle agent, wake latency, scheduler delay and CPU wakeups. Report sync time separately. A hidden polling timer or a benchmark skipping the final consumer fails. Retain samples for regression checks. |
| 36/Q11 (M4) | Repeat role, vendor and MCP checks on version changes with independent evidence · 3 days | xtask | 19/G24, 29/MC18, 03/X7, 35/S17, 36/Q10, 18/T25, 33/M5 | Record installed version, era, route, platform and last passing date. A changed CLI or missing login cannot inherit green. Raise the affected parity row with the reproducible case. Exercise the seven team roles with a clean external consumer and compare both supported MCP eras. Nightly regressions stop the affected track. |
| 36/Q14 (M5a) | Owner-held distribution key, signed manifests, rollback floor and rotation drill · 3 days | xtask, base | 36/Q4, 02/B2 | Use test keys to sign manifest, targets, schema range and revocation policy. Reject rollback, replayed obsolete metadata, wrong target and untrusted rotation. Record owner custody before enabling production. |
| 36/Q15 (M5a) | Independently rebuild Linux release artifacts, verify digests and signatures and produce a dependency and licence inventory · 3 days | xtask | 36/Q13, 36/Q14 | Clean builds produce matching unsigned payloads or a named reproducibility blocker. Inventory licenses and native exceptions. Fail a missing component, expired advisory waiver or changed digest. Verify the staged tarball, deb and rpm against the signed target inventory. A rebuild difference blocks the reproducibility claim. |
| 36/Q27 (M5a) | Update Linux and WSL without mesh from a verified local artifact, preserving live holders and compatible rollback · 3 days | xtask, seam, sys, node | 36/Q13, 36/Q15, 11/S13 | Use `seam self-update` from the previous staged release. Interrupt download, activation and the first new state write. Recover one running version without a lost live pane or second writer. An incompatible downgrade stops before changing data. |
| 36/Q16 (M5) | Qualify a three-host team with relay loss, promotion and a phone decision using system SSH · 3 days | xtask | 33/M22, 33/M23, 23/V12, 28/R11b, 31/B9c, 35/S19, 20/N15, 21/S7, 20/N19, 32/A5, 29/MC12d, 26/U16d, 20/N13, 27/K14, 31/B10, 34/C15 | Use a sleeping home, blocked UDP, a changed base and a revoked secret. Race a phone answer with a lost result and recover the assembled tree once. Promote during a partition. Preserve divergent ordinary edits as conflicts and refuse duplicate irreversible effects. Check through an independent client. |
| 36/Q26 (M6) | Qualify the signed Windows and Android packages against the dependency and target inventory · 3 days | xtask, desktop, mobile | 36/Q15, 22/D10, 36/Q12 | Install the actual packages on clean devices and verify identity, upgrade and rollback policy. Alter a signed payload or omit a native component. Refuse both before activation. Follow O10 for the Windows certificate. |
| 36/Q18 (M6) | Rehearse recovery from incidents with the shipped operator guide and an allow-listed support bundle · 2 days | seam, node, xtask | 11/S8a, 36/Q16, 36/Q13, 36/Q26 | An unfamiliar operator diagnoses a stalled run, lost device and full disk with only shipped help. Explicit preview and export exclude credentials, sealed material and raw private content. No automatic upload. |
| 36/Q21 (M7) | Run a support drill using the original failed input. Test diagnosis and patch rollback · 3 days | xtask | 36/Q11, 11/S8a, 36/Q16, 33/M26, 36/Q18 | Turn a sanitized incident into a failing replay and a fixed release candidate. A vendor change narrows the published matrix and alerts its owner. Exercise patch backport, retest and rollback instructions. |
| 36/Q19 (M7) | Independent security review and key-loss drill across the actual trust boundary · 3 days | safety, xtask | 35/S21, 17/F11a, 36/Q16, 21/S9, 11/S8a, 36/Q26 | A separate security reviewer follows a stale grant, mixed-version downgrade and compromised project. Rehearse key loss, revocation and upgrade. Critical findings block, each closure names evidence and owner. |
| 36/Q20 (M7) | Make the single version 1 decision after an independent clean installation, live work and recovery on all advertised platforms · 3 days | xtask | 10/P9, 25/X8, 26/U16e, 36/Q19, 36/Q11, 30/H20, 36/Q21, 03/X10, 36/Q10, 36/Q26, 36/Q27, 36/Q28, 34/C16, 33/M25, 37/E2 | A newcomer follows the shipped guides on Linux, Windows with WSL2 and Android. Use built-in SSH and the editor, verify a joined change against a changed judge and recover through upgrade, restore and reinstall. Missing recovery pages, unsupported advertised options, stale evidence and unresolved required gaps block acceptance. Give the owner the record. Publish nothing. |
| 36/Q22 (M8) | Qualify the installed Windows node and each enabled post-v1 platform and depth option · 2 days | xtask | 36/Q20, 36/Q21, 24/W15, 18/T29, 18/T16, 13/T18, 14/A20, 20/N22, 21/S18, 30/H30a, 30/H30b, 28/R11a, 30/H32, 30/H12, 24/W10, 23/V11, 34/C17, 34/C18, 33/M30, 37/E3 | Each enabled addition has a current support matrix and joined run. Each conditional probe records its decision and cost. A withheld or untested feature cannot appear as supported. Inspect the real installation, current host probes and joined workload. Verify the recorded owner decision for the editor launcher and the offline retrieval comparison. |

### Area 36 also owns the second table

Paste the complete **02 and 03** table near the top of this list under the same `## Work packages` heading in this file. Keep the full IDs.

## 37 · `plans/areas/37-editor-bridge.md`

Add all rows in this table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 37/E1 (M6) | Expose board context, overlap, range mentions, diff decisions and undo over the Rust `seam ide` stdio JSON-RPC bridge with generated schemas · 2.5 days | client, proto, seam, xtask | 13/T1, 23/V1, 23/V3, 27/K6, 30/H6, 31/A6, 17/F5 | Attach to a running node from a scripted client. Observe a ticket and an overlapping edit within one delivered frame. Send the selected revision to a draft, reject a moved or unsaved range, approve a diff under the actual principal, undo the turn and confirm disk state. Reject a forged principal. |
| 37/E2 (M6) | Offer Seam diagnostics, CodeLens and commands through `seam ide --lsp` alongside the user’s language server · 2 days | client, seam | 37/E1, 31/A11 | Run both servers under a headless multi-server client. Show an overlap at the right range and a stale proof. Claim a ticket and open the diff through CodeLens. Revocation removes private results. No parsing service or periodic wake is added. |
| 37/E3 (M8) | Gate the VS Code and VSCodium launcher on the owner’s language decision. On approval build the command palette and status integration with `cargo xtask dist-ide` · 2 days | xtask, seam | 37/E2 | A recorded refusal leaves no shipped extension or support claim. On approval compare two independently produced VSIX payloads, validate the manifest, launch the installed extension in a real host and exercise an E2 command. Default checks need no Node or npm. No publication. |

## Verification

The merged checker reads 477 packages in the area files. Adding the seven documentation definitions gives the 484-package basis of the proposals. Round two totals 646 packages and 2,177 needs. The direct fixture operation and three editor packages brought the list to 650 packages and 2,198 needs. After the [#71 plan review and design checks](../reviews/completion-pr71-findings.md), the result is **650 packages, 2,220 distinct needs, 613 through M7 and 37 in M8**.

I applied the replacement, addition and mirror rules in memory to the merged Markdown, then parsed those five-column tables and the complete index using the grammar in `xtask/src/plans.rs`. I checked canonical ownership, mirror needs, one milestone per ID, exact index equality and level order, walked every dependency and independently removed ready nodes until none remained. **Zero missing IDs, duplicate owners, mismatched mirrors, cycles or milestone inversions.** No later-interface exceptions remain. The M1 prompt uses 26/U1 directly. This is an independent plan check. The lead runs the Rust checker on the pasted files.

## Milestone use, exits and order

Each level is one above the largest prerequisite level within that milestone, starting at 1. The levels describe the earliest dependency order. Unrelated rows need no barrier between levels. Continue to observe N24, other stated gates, actual issue state and host capacity. Retain the detailed exit scenarios in 04. Use these additions in the same exit decision.

### M0 · 59 packages

A builder can replay the protocol and terminal traces, boot the node and exercise durable commits under faults. Close #35 for N24. G1 requires the four cross-object oracles, torn writes, idempotency and recovery across versions, comparison with the database journal, the store follow-ups and two independent reviews of the contract. Verify the book, package inventory, static build and failing controls. Begin G2 alongside.

```text
M0.1     02/B1 02/B2 02/B3 02/B6 03/X1 03/X3 03/X5 03/X6 03/X7 10/P1 11/S2 17/F1 17/F13 19/G20 24/W0
M0.2     02/B7 02/B8 02/B9 03/X4 03/X8 03/X9 10/P2 10/P6 11/S2a 11/S2b 11/S2c 11/S3 11/S16 12/M1 14/A1 15/L1 24/W11
         24/W12
M0.3     02/B4 02/B10 03/X2 10/P3 10/P5 11/S2d 11/S5 11/S17 12/M2 15/L2 20/N0 36/Q1
M0.4     02/B11 10/P3a 10/P4 10/P7 11/S1 11/S14 11/S18 14/A2
M0.5     02/B5 11/S4 11/S15 14/A4 36/Q2 36/Q3
```

### M1 · 46 packages

Use the multiplexer with two clients, split, detach, reattach and preserve panes across a planned restart on a qualified holder. Close G2 with the recorded network decision. Require clean-home installation, the two-client prototype, explained differential results, the O4 decision, five installed CLI smoke runs, U16 and Q25 against the 02 budgets. Crash take-back is M2.

```text
M1.1     11/S7 11/S8 11/S9 11/S10 12/M3 12/M5 13/T1 19/G1 22/D0 23/V1 26/U1
M1.2     12/M4 12/M7 13/T3 26/U5
M1.3     11/S11 12/M6 12/M8 12/M11 12/M14 12/M16 12/M17
M1.4     12/M7a 12/M10 23/V2
M1.5     11/S12a 12/M13 12/M15 13/T2 19/G2
M1.6     12/M12 13/T4
M1.7     12/M9 13/T13a
M1.8     13/T5 26/U3
M1.9     13/T6 13/T8 26/U4
M1.10    11/S13 13/T7 26/U2
M1.11    13/T16 26/U16
M1.12    36/Q4
M1.13    36/Q25
```

### M2 · 98 packages

**First local agent.** Use the prerequisites of `13/T17` as the first cut within M2. Start a protected local project, edit a file, run an admitted test, answer from another terminal and continue after a restart. G3 and the unmanaged-secret check precede the first real tool. Require a successful supported profile and explicit refusal on inadequate hosts. Verify one real route and deterministic replay, including the same normalized request through standalone exec. No access to private operations is needed for this exit.

**Full M2.** Now a user can import or exclude project secrets, request a named operation, deliberately use a disposable test fixture, pair the Windows preview and sustain a week of work. Pass production two-client races, every turn recovery boundary, secret rotation and loss, the first live two-family task suite, guest probes, W3a and W3c, the escape suite and U16a. Resolve the week’s findings. Require S25 before A11. No additional milestone label.

```text
M2.1     11/S12 14/A3 14/A6 14/A8 14/A9 15/L3 15/L4 16/C1 17/F2 17/F3 17/F6 20/N1a 22/D1 29/MC1 35/S1 35/S9
M2.2     11/S6 14/A13 15/L5 15/L6 15/L7 15/L8 15/L9 16/C3 17/F4 17/F5 17/F7 17/F10 20/N2a 26/U13 34/C1 35/S2 35/S4
         35/S10 35/S11
M2.3     10/P5a 11/S24 14/A12 14/A19 15/L10 15/L11 15/L13 15/L14 17/F12 35/S3 35/S6 35/S7
M2.4     11/S8a 15/L12 20/N5a 23/V3 35/S5 35/S9a 35/S22 35/S23
M2.5     11/S21 16/C2 17/F11 22/D5 34/C2
M2.6     14/A4a 14/A7 15/L26 16/C4 16/C5 19/G21 35/S8
M2.7     14/A5 14/A10 14/A14 16/C6 16/C7 19/G9a 19/G22 19/G23
M2.8     13/T12 14/A16 18/W3a 23/V6
M2.9     13/T9 13/T14 18/W0 18/W3c
M2.10    13/T10 26/U9 35/S12
M2.11    13/T17 26/U6 26/U7 26/U8 34/C3 35/S13
M2.12    26/U15 35/S25 36/Q6
M2.13    14/A11 26/U17
M2.14    26/U16a
```

### M3a · 92 packages

After N24, run a native team on boards and leased worktrees, share an artifact, prepare an optional checked outcome and retrieve scoped decisions. Verify the three team shapes, seven roles, independent blind verdicts, review cleanup with preserved commits, real-board day, restart and artifact scenario. Check revocation on the next prompt, the 50-agent soak against an independent reconstruction and the hosting comparison. A missing quota is shown honestly. Workflow files follow in M4.

```text
M3a.1    15/L25 17/F9 18/T1 18/W3b 23/V7 23/V8 26/U4a 27/K1a 27/K6 27/K7 31/A1 35/S6a
M3a.2    15/L5a 18/T2 18/W1a 31/A3 31/A9 32/A1a 35/S6b
M3a.3    15/L27 18/T3 31/A2 31/A4 31/B2 32/A1b
M3a.4    16/C16 18/T4 18/W1b 26/U11 31/A5 31/A6 31/B3 32/A3b 33/M1
M3a.5    16/C17 18/T5 18/T6 18/W1c 26/U8a 27/K1 27/K13 31/A7 32/A3d 33/M3 35/S15a
M3a.6    16/C18 18/T7 18/W2c 27/K2 27/K3 31/A8 31/B1 31/B5 32/A2a
M3a.7    18/T8 18/W2a 27/K8 31/A10 32/A2b 32/A3a 34/C4 35/S14
M3a.8    18/T22 18/T23 18/W2b 23/V5 27/K5 31/B4 32/A3c
M3a.9    18/W2e 23/V4 27/K4 32/A4 35/S15
M3a.10   18/W2d 26/U10 27/K11 33/M4 34/C5
M3a.11   18/T25 18/W5 33/M5 33/M6 34/C9
M3a.12   26/U16b 31/A11 34/C6 36/Q9
M3a.13   16/C19 34/C7
M3a.14   34/C8
M3a.15   36/Q8
```

### M3b · 51 packages

Use provider login, offline catalogue, skills, extensions, undo and a native MCP client. Check token refresh across restart, failed catalogue updates, rejected hooks, both client eras and grants, task wakeup on replay, a conflicting undo, purge through a summary and read-only archive transfer. Pass the named provider and extension scenarios, U16c and Q10 with separate replay and live evidence.

```text
M3b.1    15/L15 15/L18 16/C8 29/MC8a 29/MC8c 30/H1 30/H8 34/C10
M3b.2    15/L15a 15/L16 15/L17 15/L17a 15/L18a 15/L20 16/C9 29/MC8 30/H2
M3b.3    15/L15b 15/L17b 15/L18b 16/C10 16/C13 29/MC8b 30/H3 30/H33
M3b.4    15/L15c 15/L22 29/MC8d 30/H4
M3b.5    14/A17 29/MC8g 29/MC11 30/H5
M3b.6    29/MC8e 29/MC11a 29/MC11c 29/MC11d 30/H6
M3b.7    16/C11 29/MC8f 29/MC8h 29/MC9 29/MC11b 35/S16
M3b.8    26/U16c 29/MC10 29/MC16 34/C11
M3b.9    29/MC10a 34/C12
M3b.10   36/Q10
```

### M4 · 119 packages

Run mixed teams, guarded workflows, MCP in both directions and the local cutover trial. Start Android R0 at entry. Keep 0.2.0 available for two weeks under O13, using disjoint clones and one allocator per project. Require the Android day and recovery, the real guest matrix, G3's follow-up, negotiated MCP and legacy parity, protected database diagnostics, migration and rollback, interrupted mission recovery, neutral reviews and a current-head publication under 06. Close only with the owner’s witnessed local move, reversal and second move at 25/X7. Switch work tracking under N15–N17 only there.

```text
M4.1     02/S2 15/L19 17/F8 18/T9 18/T13 18/T14a 19/G3 25/X1 28/R0 29/MC2 29/MC15 31/B7 31/S1a 36/Q13
M4.2     15/L23 18/T10 18/W6 19/G4 19/G6 19/G8 19/G10 19/G12 19/G18 25/X2 25/X3 27/K9 28/R1 29/MC2a 29/MC16a 31/S1b
         35/S24
M4.3     15/L24 18/T11 18/T18 19/G5 19/G7 19/G9 19/G11 19/G13 19/G19 25/X4 25/X5 28/R2 29/MC2b 29/MC2c
M4.4     18/T14c 18/T19 18/T20 18/T21 18/T27 19/G15 19/G16 19/G16c 25/X6 28/R3 28/R4 28/R5 29/MC3 29/MC5 29/MC12
M4.5     18/T12 19/G4a 19/G16a 19/G16d 28/R5a 28/R5b 28/R6 28/R7 29/MC4 29/MC5a 29/MC12a 29/MC13 29/MC14 29/MC14c
         31/B6 33/M8 35/S17 35/S18
M4.6     18/T14b 19/G16b 25/X7a 28/R12 28/R13 29/MC6 29/MC14a 31/S3 33/M9 34/C13
M4.7     16/C12 19/G24 25/X7b 25/X7c 25/X7d 25/X7e 25/X7f 29/MC7 33/M11 33/M18 36/Q12
M4.8     25/X7g 29/MC5b 29/MC6a 29/MC6b 29/MC17a 33/M12
M4.9     25/X7h 29/MC17 33/M13
M4.10    29/MC18 33/M14 36/Q28
M4.11    17/F11a 31/S2 33/M20 33/M29 36/Q11
M4.12    03/X10 28/R8
M4.13    25/X7
```

### M5a · 10 packages

Connect known peers directly over reachable addresses. Reattach after loss without duplicate changes or lost committed events, reject an expired stream and exercise the paired MCP forward. Stage two signed Linux builds under O10, check both directions of version compatibility and interrupt a local update through rollback. Keep unsigned builds outside remote update.

```text
M5a.1    20/N1 29/MC12b 36/Q14
M5a.2    20/N2 36/Q15
M5a.3    10/P9 20/N3 36/Q27
M5a.4    20/N4
M5a.5    10/P8a
```

### M5b · 20 packages

Pair mesh members, reach a named service through a relay and mix panes on different machines. Exercise the M2 identity upgrade, blocked UDP, coordinator loss, receipt recovery, expiry during path change, named-port and share revocation, a signed remote update and the enabled external MCP paths. No stale answer crosses hosts. G2 must have passed.

```text
M5b.1    20/N5 20/N6 20/N8 20/N10 20/N15 29/MC12c
M5b.2    20/N7 20/N9 29/MC14b 29/MC16b
M5b.3    10/P8 20/N11 20/N14 20/N17
M5b.4    20/N18 20/N19 29/MC12d 32/A5
M5b.5    12/M18 23/V12
```

### M5c · 2 packages

Try direct paths across translated networks. Run the G2 address and NAT matrix, including failed probing and blocked UDP. Measure path selection and recovery, preserving the secure fallback and a live subscription across changes.

```text
M5c.1    20/N12
M5c.2    20/N13
```

### M5 · 39 packages

Work across nodes with system SSH bootstrap, phone notifications, remote worktrees, cloud jobs and authorized checks. Require the real Linux and Windows links, a three-host partition and promotion drill, preserved conflicts, one accepted reply, custodian-only secret use, tested remote review cleanup and pinned live handles from both cloud vendors. Verify U16d and Q16. Keep SSH-only parity open until M7.

```text
M5.1     18/T15a 18/T17a 18/T17b 21/S1 23/V9 27/K10 28/R9
M5.2     13/T11 18/W4 21/S2 21/S8 26/U8b 28/R11 31/B8a
M5.3     21/S3 21/S4 28/R11b 31/B8b
M5.4     18/T15d 21/S5 21/S9 31/B9a
M5.5     21/S6 31/B9b
M5.6     18/T15b 21/S7 31/B9c 34/C15
M5.7     13/T15 18/T15c 35/S19
M5.8     19/G14 26/U12 31/B10
M5.9     26/U16d 27/K14 33/M23
M5.10    33/M22
M5.11    36/Q16
```

### M6 · 47 packages

Work from the signed Windows desktop and an editor, hand off to a phone and use scoped reactive rules. Require the owner’s desktop day, a newcomer, the two-device day, keyboard and input-method coverage, stale approvals, one failed rule and a blocked trigger loop. Exercise the editor alongside a stock server, the installed clients, support drill and U16e. Qualify a browser host only on the N13 decision.

```text
M6.1     22/D2a 22/D3a 22/D9 29/MC15a 30/H21 30/H35 32/A7 37/E1
M6.2     22/D2b 22/D3b 28/R10 29/MC15e 30/H21a 37/E2
M6.3     22/D4a 30/H21b 30/H22
M6.4     22/D4b 22/D6 22/D8 26/U14 30/H23 30/H26
M6.5     22/D-b1 22/D7 22/D10 22/D11 22/D13 27/K8a 29/MC15b 29/MC15c 30/H24 30/H27 30/H28 35/S20
M6.6     22/D-b2 29/MC15d 30/H25 30/H25a 36/Q26
M6.7     22/D14 30/H29 36/Q18
M6.8     33/M24
M6.9     22/D12
M6.10    28/R8a
M6.11    26/U16e
```

### M7 · 30 packages

Install version 1 from shipped instructions, use built-in SSH, recover an interrupted remote project and compare alternatives from an earlier turn. Verify OpenSSH interop, SSH-only guests, history rights and counterexample replay, unresolved-host reporting, credential containment, security review, restore and patch rollback. **36/Q20 decides version 1 once** against the actual signed set, supported matrix and clean-machine journey. Publishing and retirement of a live legacy installation remain owner actions.

```text
M7.1     21/S10 21/S11 21/S16 30/H16 30/H34 33/M26
M7.2     21/S12 21/S13 21/S14 30/H11 30/H16a 36/Q21
M7.3     13/T13b 21/S15a 21/S15b 30/H13
M7.4     13/T15a 21/S17 30/H15
M7.5     19/G14a 30/H17
M7.6     25/X8 33/M25 34/C16 35/S21
M7.7     30/H18 36/Q19
M7.8     30/H19
M7.9     30/H20
M7.10    36/Q20
```

### M8 · 37 packages

Use a qualified native Windows node and the enabled post-release extensions. Run the real Windows command, confinement, installation and recovery suites, then check move fencing, cross-home partial delivery and every enabled addition under Q22. Record measured or owner decisions for the conditional experiments and launcher. A negative decision leaves that feature unavailable. It cannot stand in for a working Windows node.

```text
M8.1     13/T18 14/A20 15/L21 17/F14 18/T28 19/G17 21/S18 23/V10 24/W1 27/K12 28/R11a 30/H12 30/H14 30/H30a 30/H30b
         33/M30 34/C17 34/C18 37/E3
M8.2     18/T16 18/T29 20/N22 23/V11 24/W2 24/W3 24/W7 30/H32
M8.3     24/W4 24/W5
M8.4     24/W13
M8.5     24/W14
M8.6     24/W6 24/W8
M8.7     24/W9
M8.8     24/W10
M8.9     24/W15
M8.10    36/Q22
```

## Package index

### M0

- `02/B1`, `02/B2`, `02/B3`, `02/B4`, `02/B5`, `02/B6`, `02/B7`, `02/B8`, `02/B9`
- `02/B10`, `02/B11`, `03/X1`, `03/X2`, `03/X3`, `03/X4`, `03/X5`, `03/X6`, `03/X7`
- `03/X8`, `03/X9`, `10/P1`, `10/P2`, `10/P3`, `10/P3a`, `10/P4`, `10/P5`, `10/P6`
- `10/P7`, `11/S1`, `11/S2`, `11/S2a`, `11/S2b`, `11/S2c`, `11/S2d`, `11/S3`, `11/S4`
- `11/S5`, `11/S14`, `11/S15`, `11/S16`, `11/S17`, `11/S18`, `12/M1`, `12/M2`, `14/A1`
- `14/A2`, `14/A4`, `15/L1`, `15/L2`, `17/F1`, `17/F13`, `19/G20`, `20/N0`, `24/W0`
- `24/W11`, `24/W12`, `36/Q1`, `36/Q2`, `36/Q3`

### M1

- `11/S7`, `11/S8`, `11/S9`, `11/S10`, `11/S11`, `11/S12a`, `11/S13`, `12/M3`, `12/M4`
- `12/M5`, `12/M6`, `12/M7`, `12/M7a`, `12/M8`, `12/M9`, `12/M10`, `12/M11`, `12/M12`
- `12/M13`, `12/M14`, `12/M15`, `12/M16`, `12/M17`, `13/T1`, `13/T2`, `13/T3`, `13/T4`
- `13/T5`, `13/T6`, `13/T7`, `13/T8`, `13/T13a`, `13/T16`, `19/G1`, `19/G2`, `22/D0`
- `23/V1`, `23/V2`, `26/U1`, `26/U2`, `26/U3`, `26/U4`, `26/U5`, `26/U16`, `36/Q4`
- `36/Q25`

### M2

- `10/P5a`, `11/S6`, `11/S8a`, `11/S12`, `11/S21`, `11/S24`, `13/T9`, `13/T10`, `13/T12`
- `13/T14`, `13/T17`, `14/A3`, `14/A4a`, `14/A5`, `14/A6`, `14/A7`, `14/A8`, `14/A9`
- `14/A10`, `14/A11`, `14/A12`, `14/A13`, `14/A14`, `14/A16`, `14/A19`, `15/L3`, `15/L4`
- `15/L5`, `15/L6`, `15/L7`, `15/L8`, `15/L9`, `15/L10`, `15/L11`, `15/L12`, `15/L13`
- `15/L14`, `15/L26`, `16/C1`, `16/C2`, `16/C3`, `16/C4`, `16/C5`, `16/C6`, `16/C7`
- `17/F2`, `17/F3`, `17/F4`, `17/F5`, `17/F6`, `17/F7`, `17/F10`, `17/F11`, `17/F12`
- `18/W0`, `18/W3a`, `18/W3c`, `19/G9a`, `19/G21`, `19/G22`, `19/G23`, `20/N1a`, `20/N2a`
- `20/N5a`, `22/D1`, `22/D5`, `23/V3`, `23/V6`, `26/U6`, `26/U7`, `26/U8`, `26/U9`
- `26/U13`, `26/U15`, `26/U16a`, `26/U17`, `29/MC1`, `34/C1`, `34/C2`, `34/C3`, `35/S1`
- `35/S2`, `35/S3`, `35/S4`, `35/S5`, `35/S6`, `35/S7`, `35/S8`, `35/S9`, `35/S9a`
- `35/S10`, `35/S11`, `35/S12`, `35/S13`, `35/S22`, `35/S23`, `35/S25`, `36/Q6`

### M3a

- `15/L5a`, `15/L25`, `15/L27`, `16/C16`, `16/C17`, `16/C18`, `16/C19`, `17/F9`, `18/T1`
- `18/T2`, `18/T3`, `18/T4`, `18/T5`, `18/T6`, `18/T7`, `18/T8`, `18/T22`, `18/T23`
- `18/T25`, `18/W1a`, `18/W1b`, `18/W1c`, `18/W2a`, `18/W2b`, `18/W2c`, `18/W2d`, `18/W2e`
- `18/W3b`, `18/W5`, `23/V4`, `23/V5`, `23/V7`, `23/V8`, `26/U4a`, `26/U8a`, `26/U10`
- `26/U11`, `26/U16b`, `27/K1`, `27/K1a`, `27/K2`, `27/K3`, `27/K4`, `27/K5`, `27/K6`
- `27/K7`, `27/K8`, `27/K11`, `27/K13`, `31/A1`, `31/A2`, `31/A3`, `31/A4`, `31/A5`
- `31/A6`, `31/A7`, `31/A8`, `31/A9`, `31/A10`, `31/A11`, `31/B1`, `31/B2`, `31/B3`
- `31/B4`, `31/B5`, `32/A1a`, `32/A1b`, `32/A2a`, `32/A2b`, `32/A3a`, `32/A3b`, `32/A3c`
- `32/A3d`, `32/A4`, `33/M1`, `33/M3`, `33/M4`, `33/M5`, `33/M6`, `34/C4`, `34/C5`
- `34/C6`, `34/C7`, `34/C8`, `34/C9`, `35/S6a`, `35/S6b`, `35/S14`, `35/S15`, `35/S15a`
- `36/Q8`, `36/Q9`

### M3b

- `14/A17`, `15/L15`, `15/L15a`, `15/L15b`, `15/L15c`, `15/L16`, `15/L17`, `15/L17a`, `15/L17b`
- `15/L18`, `15/L18a`, `15/L18b`, `15/L20`, `15/L22`, `16/C8`, `16/C9`, `16/C10`, `16/C11`
- `16/C13`, `26/U16c`, `29/MC8`, `29/MC8a`, `29/MC8b`, `29/MC8c`, `29/MC8d`, `29/MC8e`, `29/MC8f`
- `29/MC8g`, `29/MC8h`, `29/MC9`, `29/MC10`, `29/MC10a`, `29/MC11`, `29/MC11a`, `29/MC11b`, `29/MC11c`
- `29/MC11d`, `29/MC16`, `30/H1`, `30/H2`, `30/H3`, `30/H4`, `30/H5`, `30/H6`, `30/H8`
- `30/H33`, `34/C10`, `34/C11`, `34/C12`, `35/S16`, `36/Q10`

### M4

- `02/S2`, `03/X10`, `15/L19`, `15/L23`, `15/L24`, `16/C12`, `17/F8`, `17/F11a`, `18/T9`
- `18/T10`, `18/T11`, `18/T12`, `18/T13`, `18/T14a`, `18/T14b`, `18/T14c`, `18/T18`, `18/T19`
- `18/T20`, `18/T21`, `18/T27`, `18/W6`, `19/G3`, `19/G4`, `19/G4a`, `19/G5`, `19/G6`
- `19/G7`, `19/G8`, `19/G9`, `19/G10`, `19/G11`, `19/G12`, `19/G13`, `19/G15`, `19/G16`
- `19/G16a`, `19/G16b`, `19/G16c`, `19/G16d`, `19/G18`, `19/G19`, `19/G24`, `25/X1`, `25/X2`
- `25/X3`, `25/X4`, `25/X5`, `25/X6`, `25/X7`, `25/X7a`, `25/X7b`, `25/X7c`, `25/X7d`
- `25/X7e`, `25/X7f`, `25/X7g`, `25/X7h`, `27/K9`, `28/R0`, `28/R1`, `28/R2`, `28/R3`
- `28/R4`, `28/R5`, `28/R5a`, `28/R5b`, `28/R6`, `28/R7`, `28/R8`, `28/R12`, `28/R13`
- `29/MC2`, `29/MC2a`, `29/MC2b`, `29/MC2c`, `29/MC3`, `29/MC4`, `29/MC5`, `29/MC5a`, `29/MC5b`
- `29/MC6`, `29/MC6a`, `29/MC6b`, `29/MC7`, `29/MC12`, `29/MC12a`, `29/MC13`, `29/MC14`, `29/MC14a`
- `29/MC14c`, `29/MC15`, `29/MC16a`, `29/MC17`, `29/MC17a`, `29/MC18`, `31/B6`, `31/B7`, `31/S1a`
- `31/S1b`, `31/S2`, `31/S3`, `33/M8`, `33/M9`, `33/M11`, `33/M12`, `33/M13`, `33/M14`
- `33/M18`, `33/M20`, `33/M29`, `34/C13`, `35/S17`, `35/S18`, `35/S24`, `36/Q11`, `36/Q12`
- `36/Q13`, `36/Q28`

### M5a

- `10/P8a`, `10/P9`, `20/N1`, `20/N2`, `20/N3`, `20/N4`, `29/MC12b`, `36/Q14`, `36/Q15`
- `36/Q27`

### M5b

- `10/P8`, `12/M18`, `20/N5`, `20/N6`, `20/N7`, `20/N8`, `20/N9`, `20/N10`, `20/N11`
- `20/N14`, `20/N15`, `20/N17`, `20/N18`, `20/N19`, `23/V12`, `29/MC12c`, `29/MC12d`, `29/MC14b`
- `29/MC16b`, `32/A5`

### M5c

- `20/N12`, `20/N13`

### M5

- `13/T11`, `13/T15`, `18/T15a`, `18/T15b`, `18/T15c`, `18/T15d`, `18/T17a`, `18/T17b`, `18/W4`
- `19/G14`, `21/S1`, `21/S2`, `21/S3`, `21/S4`, `21/S5`, `21/S6`, `21/S7`, `21/S8`
- `21/S9`, `23/V9`, `26/U8b`, `26/U12`, `26/U16d`, `27/K10`, `27/K14`, `28/R9`, `28/R11`
- `28/R11b`, `31/B8a`, `31/B8b`, `31/B9a`, `31/B9b`, `31/B9c`, `31/B10`, `33/M22`, `33/M23`
- `34/C15`, `35/S19`, `36/Q16`

### M6

- `22/D-b1`, `22/D-b2`, `22/D2a`, `22/D2b`, `22/D3a`, `22/D3b`, `22/D4a`, `22/D4b`, `22/D6`
- `22/D7`, `22/D8`, `22/D9`, `22/D10`, `22/D11`, `22/D12`, `22/D13`, `22/D14`, `26/U14`
- `26/U16e`, `27/K8a`, `28/R8a`, `28/R10`, `29/MC15a`, `29/MC15b`, `29/MC15c`, `29/MC15d`, `29/MC15e`
- `30/H21`, `30/H21a`, `30/H21b`, `30/H22`, `30/H23`, `30/H24`, `30/H25`, `30/H25a`, `30/H26`
- `30/H27`, `30/H28`, `30/H29`, `30/H35`, `32/A7`, `33/M24`, `35/S20`, `36/Q18`, `36/Q26`
- `37/E1`, `37/E2`

### M7

- `13/T13b`, `13/T15a`, `19/G14a`, `21/S10`, `21/S11`, `21/S12`, `21/S13`, `21/S14`, `21/S15a`
- `21/S15b`, `21/S16`, `21/S17`, `25/X8`, `30/H11`, `30/H13`, `30/H15`, `30/H16`, `30/H16a`
- `30/H17`, `30/H18`, `30/H19`, `30/H20`, `30/H34`, `33/M25`, `33/M26`, `34/C16`, `35/S21`
- `36/Q19`, `36/Q20`, `36/Q21`

### M8

- `13/T18`, `14/A20`, `15/L21`, `17/F14`, `18/T16`, `18/T28`, `18/T29`, `19/G17`, `20/N22`
- `21/S18`, `23/V10`, `23/V11`, `24/W1`, `24/W2`, `24/W3`, `24/W4`, `24/W5`, `24/W6`
- `24/W7`, `24/W8`, `24/W9`, `24/W10`, `24/W13`, `24/W14`, `24/W15`, `27/K12`, `28/R11a`
- `30/H12`, `30/H14`, `30/H30a`, `30/H30b`, `30/H32`, `33/M30`, `34/C17`, `34/C18`, `36/Q22`
- `37/E3`
