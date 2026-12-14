# Completing Seam: `glm`'s proposal

Phase 2, 2026-12-14. Written on the corrected ledger (`plans/research/build-status-2026-12-14.md`: 467 packages, 5 merged, 8 in review, 20 with an issue, 434 not started, 116 without a milestone) and on the six research notes (`mcode-astra`, `mcode-carbon`, `mcode-glm`, `scafforge-astra`, `scafforge-carbon`, `scafforge-glm`). Package IDs follow each area's scheme; paths into mcode and Scafforge are as in those notes.

**Area files read whole:** `10`, `11`, `12`, `13`, `14`, `15`, `16`, `17`, `18` (both tables), `19`, `20`, `21`, `22`, `23`, `24`, `25`, `26`, `27`, `28`, `29`, `30`, `31`, `32`; and `BRIEF`, `00`, `01`, `02`, `03`, `04`, `05`, `06`. Not read: `partner/*` (the other proposals, by rule), `reviews/*`, `research/*` other than the six mcode and Scafforge notes.

**What this proposal is.** My lens is completion: what a person touches, release and upgrade, the tests a hollow implementation cannot pass, the build procedure and its throughput. Sections 1, 2, 6 and 7 are shorter here than in the other two; sections 3, 4 and 5 are mine.

---

## 1. The harness as one system

The plan set is right about the shape: one node, one journal, one protocol. Where it is weak is not a layer that is missing; it is the seams between layers that are each planned but never joined. Below, the cross-machine scenario is followed step by step, then the seams, then the additions.

### 1.1 A lead on one machine, workers on two others

The person runs `seam` on `laptop` (`11/S1`, `13/T1`–`T6`). A lead agent is a thread in that node (`14/A1`–`A3`). It has a board for the project (`31/A1`) with the tickets the person and the agents share.

| Step | Packages that carry it | Where the plan leaves two layers side by side |
|---|---|---|
| The lead plans, and splits the work into tickets on the board (`todo` for itself, `task_add` for the board; `14/A12`, `31/A2`, `31/A6`) | 14, 31 | **The lead's `todo` and the board's checklist are two objects with no bridge** (`14` "`ask` and `todo`", `31` "The agent's private plan and the shared checklist"). A lead that plans in `todo` and then writes the same plan again as tickets does the work twice, and the two drift. The node could make this a fact: `todo` lines of a lead that name tickets are a projection of those tickets' titles, and a `todo` line can be promoted to a ticket with one call (`31/A2`). |
| It places two workers on other machines: `spawn --on build --worktree auto` (`18/T3`, `18/T15a`, `18/W1b`) | 18, 20, 21 | **Placement is a name the lead types and a check the node makes at spawn; nothing records why that machine.** `18/T13` (survey) and `18/T15b` (host inventory) exist, but `spawn` carries no placement receipt. The node should record, in the spawn record, the load sample and the capability record it consulted, so the team tree can show "placed on build because laptop was at 7/8 jobs" (`23/V4`). |
| Each worker gets a leased worktree on its machine (`18/W1b`, `31/B4`) and the branch the ticket names (`27/K4`) | 18, 27, 31 | **A worktree lease is created on the worker's node, but the ticket lives on the board's home.** `31/B4` reserves the lease then claims, on one node. At M5 with a board whose home is `laptop` and a worker on `build`, the claim is a remote write (`31/B8b`) and the lease is local to `build`; the plan does not say which commits first, nor what the ticket shows if the lease succeeds and the remote claim is `pending`. `31/B4` must name the order and the shown state for the cross-node case. |
| They build. Each `shell` call takes a build slot on its own machine (`18/W3a`, `18/W3c`) and runs in that agent's sandbox (`17/F6`, `17/F7`) | 14, 17, 18 | None: this seam is joined by design (`14/A5` names `18/W3a`, which names `17/F7`). It is the one place in the plan set where three areas were written to meet. |
| Worker 1 needs the lead's context; the lead forks itself (`14/A1` fork by reference) or sends a range of its own items as an attachment (`27/K1`, `27/K2`, `27/K10`) | 14, 27, 20 | **A fork on another node copies the prefix by reference to a thread that lives on the home node; `27/K10` carries attachments by hash but nothing carries a thread prefix.** `18/T16` (move an idle agent, M8) is the only package that moves a thread. Before M8 a cross-node fork degrades to a summary in a brief. The honest form now: `spawn --fork THREAD@ITEM --on build` refuses at M5 unless the origin node is reachable, and when it is, ships the committed prefix as a blob (the same `27/K10` path) and records the origin thread and item as a read-only reference the worker can page with `30/H8`. This is `18/T15a`'s scope extended by one package (`18/T15d`, below). |
| Worker 2 finds a file the recipient cannot read and attaches it instead of naming the path (`27/K3`) | 27 | None. |
| Worker 1 hits something only the person can decide, and asks with `ask { task, blocking: true }` (`14/A12`, `31/A4`) | 14, 17, 31 | **The question goes to "needs you" on the board's people (`23/V3`), but the phone only sees it at M4 (`28/R5b`) and only with push at M5 (`28/R11`).** Between M2 and M4 a blocking `ask` from a worker stops the turn until someone opens a terminal or the desktop preview. The node should mark the thread `waiting_input` in the team tree (`23/V4`) and the lead should be told once (`17/F5` already says "its lead is told once") so the lead can reassign or answer if its profile allows. That is planned; the gap is that no package tests "a blocking `ask` with nobody attached, for an hour, then a client attaches" end to end. `14/A12`'s test restarts the node between answer and delivery but never exercises the wait itself. `23/V8`'s test does; `14/A12` should cite it. |
| The person answers on the phone (`28/R3`, `28/R5b`); the answer is delivered into the worker's thread once (`14/A12`, `11/S2d`) | 28, 14, 11, 20 | **The phone at M4 talks TLS over an existing network (`28` "Connecting"); the worker is on `build`, the board's home is `laptop`.** The answer is a write to the home (`31/B8b` if the phone reaches `build` first) and a wake to `build` (`18/T15a`, `20/N10`). The plan says each hop; it does not say the whole path's promise. One sentence in `20/N10` fixes it: a question answered from any client is delivered to the asker exactly once, with the same guarantee as local, and the receipt follows the same outbox. |
| Both workers hand over for review: a branch attachment and a review request (`27/K4`); two blind reviewers on other families get checkouts (`18/W2b`); the round barrier holds (`27/K4`) | 27, 18 | **The review checkouts are created on the reviewers' nodes, but `27/K4` is written for one node.** "The recipient gets a read-only checkout of exactly that commit in its own worktree" is a local sentence. On the mesh the branch must travel as a bundle (`27/K10`), the pin must live on the requester's node (`18/W2c`), and the reaping happens where the checkout is. `27/K4` needs a cross-node paragraph, and its M3 test is local by design, so a second test at M5 (`27/K14`, below). |
| Verdicts land; the lead merges through the project's workflow (`18/T10`, `31/S2` after M4) | 18, 31 | **Squash merge by a lead is an outward action (`17` `outward: merge`), and `18/W2c` says a merge alone is not preservation evidence.** The two are consistent but written apart: the merge step of a workflow must also produce the evidence `18/W2c` accepts (a surviving ref or a verified receipt), or the author tree is retained with a blocker after every merge. `31/S2`'s merge step should say so. |
| Panes, agents and mail from three machines appear in one overview on the terminal and the desktop (`26/U10`, `13/T11`, `22/D6`, `23/V9`) | 13, 22, 23, 26 | None at the design level. `26/U10`'s M3a test is one node by design; the two-node form waits for `13/T11` at M5, which is fine. |

### 1.2 What the plan leaves to convention that the node could make a fact

| Convention today | The fact the node could keep | Package |
|---|---|---|
| A package's "done when" is a sentence in a plan file; whether it ran is a reviewer's judgement (`06` step 7) | A typed check receipt per required check: `Pass`, `Fail`, `Skipped { missing prerequisite }`, `Unknown { effect may have happened }`, bound to the commit, the exact argv, the tool identity and an output blob (`plans/research/scafforge-astra.md` §3 shows every way a prose verdict was gamed) | New `18/T10a`, changed `27/K4`, `31/S2`, `03/X2` |
| A ticket moves to `review` when its owner says so (`31/A1`) | The move carries the receipts of the checks the project declares; a move without them is shown as "unchecked", not refused (boards have no gates) but the workflow (`31/S2`) and the GitHub link facts (`31/S1a`) read the same receipts | `31/A1`, `31/S1a` |
| A workflow step that keeps failing is the lead's problem to notice | A rework counter per step; at three returns to the same step for the same reason the run pauses and files one "needs you" entry with the attempts attached | `18/T10` |
| "The build is stuck" is noticed by a person | With `02/B1` merged, the lead's status line and the team tree show the build slot queue: who holds a slot, since when, who waits and why (`18/W3a` has the record; `23/V4` does not show it) | `23/V4` |
| Which host can run which profile is re-probed at each spawn (`17/F6`) | The probe's result is kept per host with its age and shown in the survey and on the agent (`18/T13` has "stale"; it does not keep the last passing result) | `18/T13` |

### 1.3 Additions

Each is a package with a check. Sizes are in §4.

**A. Typed check receipts and the receipt-bound transition** (`18/T10a`, `27/K4`, `31/S1a`, `31/S2`; M4). What a person can do: read on a ticket which checks passed on which commit, run by whom, and never confuse a skipped check with a passed one. What an agent can do: stop writing "tests pass" in a review; attach a receipt. Across the layers: the runner (`18/T10`) produces receipts through the broker's `shell` path (`14/A5`), so they carry the sandbox profile and the slot; the GitHub link (`31/S1a`) maps a check run on GitHub to the same type; `27/K4` verdicts reference receipts; the board shows them. Cost: one type in `seam-proto`, one projection, two views. This is Seam's answer to Scafforge's `smoke_test` `command_override`, its prose-verdict parsers, and mcode's `ls`/`grep` evidence.

**B. Rework cap and stuck-work facts** (`18/T10`; M4, inside the existing package's scope, 1 day). Covered in §1.2.

**C. The built-in secrets manager** (`17/K1`–`K6`; see §3.5). Placed here as an addition; the design is carbon's, the packages are mine.

**D. An editor bridge** (new area 33; `33/E0`, `33/E1`, `33/E2`; after M6). What a person can do: in VS Code, Neovim or Zed, click a CodeLens on a function (`▶ Ask about this`, `👁 Review this change`, `🧪 Run this test`) and have a Seam thread start with the file, range and diff attached as references; read the thread's items and answer an approval in the editor's own panel; see the team tree in a sidebar. How it works: a thin extension over `seam-client`'s existing connection and mirrors (no second protocol, no LSP server that parses code: the editor already has a language server). The extension registers actions through the action registry (`26/U1`) so the same action is in the menu, the `/` command and the editor. Cost: one crate of maybe 2,000 lines per editor family that wraps `seam-client` through FFI or a small stdio sidecar, and a decision on whether editor extension code counts as "all Rust" (N4's question, again). mcode built the reverse (an LSP server with a hand-written parser and a TypeScript extension that never talked to it); this is the cheap, honest form.

**E. `seam init`, the data-only project setup** (`16/C14`; M4). What a person can do: in a new or existing repository, run `seam init`, answer one round of questions, and get a `.seam/config.toml` with the stack's canonical check commands, a board bound to the folder, a first ticket, and a baseline receipt from running the declared check once through the broker. What it never does: copy a tool, a plugin or a state file into the repository (the whole of `plans/research/scafforge-glm.md` §4 is the reason). Preview before trust (`16/C2`); apply through the broker's handles (`17/F3`); record the result as a setup receipt, not as a product claim. Both other Scafforge notes reached the same shape; I keep it here because it needs a package.

**F. Crash and diagnosis bundles** (`11/S8a`; M2). What a person can do: run `seam doctor --bundle` and get one redacted file (node log tail, store check results, probe results, versions, the last N task panics with their incident IDs, no secrets and no pane bytes) to attach to a bug report. The alternative, today, is a folder of state a stranger cannot read. Every client's "something went wrong" screen links to it (`26` principle 6). Cost: one command and a redaction pass over the node log; a day and a half.

**G. Performance over time** (`02/B2`; M1). What a person can do: see, for each release, whether attach, echo, start-up and emulator throughput moved. `02` names Criterion budgets "compared with the last release" but no package builds the comparison or pins the fixed machine. A pure-Rust `xtask bench-compare` (mcode's was Python with a 150% threshold and failure disabled) and a nightly job on `rowan` that writes `docs/perf/<release>.md`. Cost: two days; one CI job.

---

## 2. From mcode and Scafforge

### 2.1 What goes into Seam

| From | Where in Seam | Change |
|---|---|---|
| mcode: editor CodeLens and panels (unused, unbuilt in mcode) | New area 33 | `33/E0`–`E2` editor bridge over `seam-client` (three actions, thread panel, inbox and tree) |
| mcode: `suggest` and `maintain` as structured, non-conversational workflows | `16/C12` first-party extensions | Add two shipped workflows (`review-changes`, `maintain`) as data over `seam exec --json`; no engine in the CLI |
| mcode: `LoginContext` (a command must run with no credential and no node) | `15/L17b`, `11/S8`, `13/T15` | Add to each "done when": the command succeeds on a fresh home with no key and no node |
| mcode: `split_scope` with `parallel_independent` / `sequential_dependent`; `superseded` with evidence | `31/A1` | Add `split` as a link kind with a `waits` flag, and `superseded` as a closed state that needs the superseding ticket; no stage machinery |
| mcode: resolution vs verification state; reverify with current evidence | `31/A1`, `31/S1a`, `31/S2` | A closed ticket keeps `verified_by: [receipts]`; when a receipt goes stale (its check changed or its commit is no longer the head) the ticket shows `stale evidence` as a badge, and `task_update {reverify}` asks for a fresh receipt. No second state machine |
| mcode: diagnosis packs and the remediation rerun rule | `06`, `02` | A pull request that closes a `bug` or a failed gate reruns the original failing input and embeds its output as a receipt; a four-part post-mortem template in `docs/decisions/` for gate failures (what failed, how the process admitted it, what in the process changes, what it costs) |
| mcode: `--json` on every non-interactive command, `seam completions` | `03/X2`, `13/T15` | Add both to the generator's list and the reference check |
| mcode: invocation telemetry | `23/V5` | Count `skill` tool reads and `seam skill show` as usage rows |
| mcode: universal auth-free diagnostics | `11/S8` | `seam doctor` must not need a provider |
| Scafforge: executable next-action card | `18/T10`, `31/A5` | `workflow/status` and `task_read` return `{ next: [{ actor, action, args, needs }] }` built from the same table the runner enforces with |
| Scafforge: product finish contract; runnable vs packaged vs finished | `04`, `28/R8`, `22/D10`, `31/A1` | Each milestone exit check names which of the three bars it proves; a board setting `finish: runnable | packaged | finished` that `seam init` asks for |
| Scafforge: disposition classes (host blocker vs source vs harness) | `11/S8`, `18/T10` | Check receipts carry a `class` so a missing toolchain is never shown as a code failure |
| Scafforge: regression-candidate routing (failure family → owning repo → fixture) | `06`, `02` | The rule: every finding closed by a change adds a fixture pair (one that must pass, one that must fail) in the same pull request; `xtask check` refuses a `tests/regressions/` entry without both |
| Scafforge: rework cap and repeat-failure escalation | `18/T10` | As §1.2 |
| Scafforge: archive as a separate evidence repository with catalogs | **Leave out.** Seam's journal is the evidence store; `seam audit` and `23/V10` are the query. |

### 2.2 What does not go into Seam, and why

| Not taken | Why |
|---|---|
| mcode's `mcode-tui`, `mcode-ide` LSP server, `vscode-extension` as code | Never wired to anything; `13`, `22` and area 33 replace them |
| mcode's per-command engines (`ask`, `edit`, `suggest`, `maintain`) | Duplicated the tool gateway three times; Seam's tools go through the broker once |
| mcode's weak-model prompt-density tiering | Verbose prompts on a weak model still approved stubs; Seam ships concise skills tested against real models (`03`) and uses strong models for leads |
| mcode's Scafforge process layer (7 stages, 18 tools, 5 plugins, 42 agents, leases over paths) | `00` forbids stages and required documents; `11`'s committer does atomically what the leases approximated |
| Scafforge's copied per-repository operating layer | The node is the operating layer; `.seam/` holds data only |
| Scafforge's audit/repair cycle | Nothing to repair when the engine is not in the repository |
| Scafforge's stack-family proof graders (PNG colour buckets, WAV RMS, APK zip scans, QA-markdown regexes) | Proxy evidence that was gamed four times (`scafforge-carbon` §2); projects provide their own tests; Seam runs them and records receipts |
| Scafforge's banned-word linters | They taught models to write silent no-ops; Seam forbids crate-wide `allow(dead_code)` and requires assertion-bearing tests instead |
| Scafforge's asset pipeline, Blender route, content studio | Not Seam's product |

### 2.3 Whether Seam's build procedure and workflow runner would have caught what Scafforge's did not

Scafforge failed at four points. Each against Seam's `06` as written and the runner as planned:

| Scafforge's failure | Would `06` + `18/T9`–`T10` + `31/S2` catch it? | What is still missing |
|---|---|---|
| The author chose or narrowed the verification command | **Yes.** `06` step 3 requires GitHub's checks green before review; `31/S2` runs the same `xtask check`; no agent-supplied command exists on the path | Nothing, provided `02` keeps the musl build (#42) and the e2e suite in the required set |
| The author wrote the evidence (prose verdict, `ls`/`grep` output) | **Partly.** Two blind reviewers of other families read the diff and run the tests; one may still accept a weak test | The reviewer brief must name the assertion: "show which assertion fails if the call under test returned a canned success" (`scafforge-astra` §5). And `18/T10a` receipts replace prose for anything a machine can run |
| The author's family reviewed its own work, or the lead seeded the verdict | **Yes.** `06` forbids the author's family in either slot; `27/K4` seals the round and builds the reviewer's input from the frozen ticket, diff and test ids; `31/S2` publishes both verdicts together | `27/K4`'s text already says "the requester sees progress only"; add that the dispatch carries no free text (astra's check) |
| The test passed on the wrong tree or with a stale fixture | **No.** Nothing in `06` binds a test run to a commit and a fixture digest; GitHub's check run is bound to the SHA, a local run is not | `18/T10a`: a receipt binds `(sha, argv, tool digest, fixture digest, exit, output hash)`, and a review on another SHA is stale (`31/S1a` already shows "on old head") |
| A module existed, compiled, was unit-tested, and was never called | **Partly.** `-D warnings` and no crate-wide allows catch an unused field; a module called only from its own tests is not dead code to the compiler | `06` final review rule: the "done when" test drives the feature through its public entry point (CLI, protocol method, pane), not the module's own function. Add to `02`'s test table and `AGENTS.md` |
| The coordinator-authored artifacts and the lease system blocked the honest path | **Yes.** There is no lease over paths in Seam; the committer decides contention; a reviewer's principal is set by the transport, not a name |

So: the procedure catches three of six outright, two partly with the changes in §4, and one (`18/T10a`) needs the new package. Without `18/T10a`, a Seam author can still run the right command on the wrong tree and paste the result.

---

## 3. What is missing for completion

### 3.1 What "complete" means

Seam is complete when a person who has never seen it can install it on two Linux machines and a Windows PC from the book's `start/` pages, pair them, run a team across them for a day, answer a question on the phone, and shut everything down and find it all again tomorrow; and when a stranger can follow the contribution guide, pick a ticket, and land a pull request through `31/S2` without asking anyone anything the book does not answer.

That is version 1 (M0–M7) plus four things no milestone owns: **install and upgrade** for the node (not only the desktop), **a release**, **a security review** of the whole trust base, and **real-model evaluation** that is more than one baseline run. It ends where M8 begins: the Windows node, the timeline, search, IP mode and code mode are after complete. I would cut M8 from "complete" explicitly and say so in `04`.

### 3.2 The brief's requirements, one by one

| BRIEF | Covered by | Missing |
|---|---|---|
| 1 Every role good | 14, 17, 18; the seven role scenarios of `18` | A real-model run of the seven roles exists at M3a's exit; nothing re-runs it when models change. Add to `14/A11`: the task suite is a committed corpus, re-run nightly opt-in, with a dated result per model (as `18` does for guests) |
| 2 pi + Codex | 14, 15 | Nothing |
| 3 Multiplexer built in | 12, 13 | Nothing |
| 4 All of tmc | 18, 19, 25 | `25/X1`–`X8` have no milestone in `04` (§5.4) |
| 5 ssh | 21 | `21/S1`–`S8` need `10/P5a`, which is "M0, M5" and has no issue; M5 cannot start without it (§5.4) |
| 6 Tailscale-like | 20 | `20/N0` is G2 and is still "~M5"; it must be M0–M1 as `04` says |
| 7 Desktop app | 22 | `22/D10` (installer and update) needs the release key (O10), which has no package: see §3.4 R1 |
| 8 All Rust | 02 | The dependency survey (#34) has no end date in the plan; it gates O3 and so `29/MC1` and `20/N3` |
| 9 Fast and light | 02 budgets | Measured in M1 by `12/M15`, `13/T14`; nothing after that (`02/B2`, §1.3 G) |
| 10 Linux first, Windows later | 24 | Nothing |
| 11 Interface design | 26 | Nothing |
| 12 Easy multiplexer | 26, 12, 13 | Nothing |
| 13 Simple connecting | 26, 20, 21 | `26/U12` needs `21/S7`, which needs the mesh; before M5 "add a machine over ssh" does not exist, and the connect view at M2 has only "this PC" |
| 14 MCP both ways | 29, 19, 16 | Nothing |
| 15–17 Name, ease, control | 05, 02 | Nothing |
| 18 Issues and PRs | 06 | The procedure is the bottleneck (§5.5) |
| 19 Two machines | 06, 04 | `rowan` has no assigned track in `04`'s track diagram; all tracks are drawn on "this machine" |
| 20 Android first project | 28 | Nothing |
| 21 Agents together | 27 | Nothing |
| 22 oh-my-pi | 05 | Nothing |
| 23 Full MCP | 29 | Nothing |
| 24 Richer tasks | 18, 29 | Nothing |
| 25 Cloud agents | `18/T17a`, `T17b` | Both are M5 and depend on `17/F8` (M4): fine, but neither has an owner for the vendor account needed to test |
| 26 Codex app-server | `19/G15`, `15/L23`, `L24` | Behind N6 |
| 27 OAuth | 15, 29 | Behind N6–N12 |
| 28 Many providers | 15 | Nothing |
| 29 Study opencode, pi, omp | research | Done |
| 30 Build end to end | 06 | Throughput (§5.5) |
| 31 Rewind, fork, speculation, rules | 30 | `30/H12`, `H14` are "after version 1" spikes inside an area marked M3b–M8; they should move to M8 with the features they precede |
| 32 Boards and tickets | 31 | Nothing |
| 33 Artifacts | 32 | `32/A6`, `A7` unscheduled (owner N29); place `A7` (folder pages) at M3a since the owner's sample page has relative images, and leave `A6` unscheduled |
| 34 Worktrees, orchestration | 18 | Nothing |

### 3.3 Packages whose "done when" would not catch a hollow implementation

Read against the three ways a package passes while hollow (a mock at the seam, a weak assertion, a check the author chose):

| Package | Why its check is weak | Change |
|---|---|---|
| `13/T9` | "`insta` snapshots at 80 and 40 columns for a fixture thread" can pass against a hand-written mirror; the mirror is never fed by a real node | Add: the fixture is a recorded event stream from `10/P7`'s fake node, and a mutation that drops one item event turns the snapshot red |
| `22/D6` | "each view matches the terminal client's data in a scripted team run": the scripted run may be a mock server. Scafforge's Tauri control plane was tested only against `mock_control_plane_backend.py` and six of nine views were blank against the real one | Add: the scripted run drives a real in-process `seam-node` with the fake provider; a view that receives an empty collection the node did not send fails |
| `28/R2`–`R5` | "matches the terminal's overview item for item": same | Same: a real node, the fake provider, and an assertion on counts after a mutation |
| `18/T12` | "Generate the parity table from a manifest. Exercise each operation through each applicable frontend": a generated table can be regenerated from a wrong manifest | Add: the manifest is checked against `research/tmc-today.md` §3's row count by `02/S2`, and one operation per frontend is exercised through the real dispatch with a fake provider |
| `29/MC3` | "Golden lists and calls": golden files written by the author | Add: the legacy schemas are byte-compared to the checked-in 0.2.0 manifests (`19/G3`), not to goldens the package writes |
| `15/L6`, `L7`, `L8` | "Recorded replay to golden": a golden the author writes from the author's decoder | Add: every recording is replayed through a second decoder (`15/L12`'s redaction-free path) and the two event lists must agree; and one recording per family is checked in with the request that produced it, read by the real provider's own documentation, not by the decoder |
| `31/A10` | Strong (sentences as scenarios); one gap: the tracking-call count can be gamed by a model that skips tracking | Count calls from the journal, and assert that a scenario that skips `task_claim` cannot tick |
| `03/X2` | "a method registered without a description or permission fails CI": true for methods; commands with an empty long description pass | Add: a minimum of one sentence that names the effect (a verb) and the errors |
| `12/M14` | "Reports zero differing cells or lists them": a harness that compares a grid to itself passes | Add: the differential harness is itself tested by feeding it one deliberately wrong cell |
| `17/F11` | "Findings closed or accepted in writing": an adversarial review that finds nothing passes | Add: the reviewer is given a planted escape in a fixture build and must find it (as `18` does for the reviewer role) |
| Every `T*`, `D*`, `R*`, `U*` package | "Scripted test" can mean a mock at the seam | Rule in `02` and `06`: a client test runs against a real node (in-process, fake provider); only the model, GitHub and vendor boundaries are faked |

### 3.4 What a finished product needs that no area owns

| Need | Where it would live | Package |
|---|---|---|
| **Installing and upgrading the node** | `xtask dist` builds the binary (`02`); `20/N15` updates a remote node over the mesh; `11/S13` restarts through the holder. Nothing installs on the first machine, nothing upgrades a node that has no mesh yet, nothing migrates the journal format across versions on a real old state | `02/R1` release engineering: `seam selfupdate` (download, verify signature against the release key, swap, restart through the holder when one exists, roll back on a failed handshake), `xtask dist` for `.deb` and a tarball, and a migration test that keeps a real `state/` from each release and starts the next node on it. M5 (needs O10). The Homebrew formula and `.deb` of mcode were templates with placeholder hashes; Seam's are built, not written |
| **A release** | `04` has no release milestone; `10/P9` says "from the first tagged release" | `02/R2`: the first tag (M5a, when two machines work), the changelog rule, the compatibility suite (`10/P9`) in CI from that tag, and a release checklist in `docs/` |
| **Security review of the whole trust base** | `17/F11` reviews the sandbox path; `21/S17` the ssh; nothing reviews the protocol front, the broker's handle code, the mesh's key handling and the artifact preview as one system, and nothing is external | `17/F12`: an external audit of the trusted base (`seam-node`, `seam-safety`, `seam-store`, `seam-sys`, `seam-preview`, `seam-net`) before the first release to anyone but the owner; a date and a budget are the owner's (§7 Q3). Until then every "release" is an owner build |
| **Real-model evaluation** | `14/A11` runs one suite once; `15/L12` replays recordings; `03` tests skills nightly | `14/A13`: the committed task suite, grown from every real failure, run opt-in nightly on two families; a result is a receipt (`18/T10a`) with cost, turns and interventions; the exit checks of M2, M3a and M4 cite it |
| **Performance over time** | `02` budgets | `02/B2` (§1.3 G) |
| **A stranger's documentation** | `03` is complete for M0 | `03/X8`: the contribution guide (how to pick a ticket, the worktree, the checks, the review, where to ask), written at M4 when `31/S2` exists, and tested by a newcomer at `26/U16`'s M4 pass |
| **Support for the people who use it** | Nothing | `11/S8a` diagnosis bundles (§1.3 F) and a `docs/support.md` page: where to ask, what to attach, what never to attach (a journal, a recording) |
| **The secrets manager** | `11/S7` holds the node's own keys; `17` "Trust and secrets" refers to "shared secret deny patterns" that no package builds; `27/K1a`, `30/H2` and `32/A1a` all cite them | `17/K1`–`K6` (§3.5) |
| **Shell snippets decision** | O4, N3: decide at M1 with `12/M11`'s measurement | No package writes the measurement down; add to `12/M11`'s "done when": the guess-vs-mark comparison in `docs/decisions/` |

### 3.5 The built-in secrets manager (`17/K1`–`K6`)

Carbon goes deepest; this is the placement and the checks.

**Scope.** The project's own secrets (database URLs, API keys for its tests, signing keys, tokens for its deployments) are held by the node and used by agents and their commands **by name**. An agent writes `seam secret use DATABASE_URL -- npm test`, or a workflow step names `env: [DATABASE_URL]`; the node resolves the value, hands it to the child through a private descriptor or an environment the broker builds, and the value never enters a thread, a tool result, a pane's recording, a model request or an agent's own environment. `.env` files in a project are imported once, by a person, and then denied to agents (ask in `edit` and `auto`, deny in `plan`).

**What it cannot do, said plainly.** A command that prints its own environment, or sends it somewhere, leaks the secret; the node scrubs the value from the pane's bytes, the recording, the tool result and the transcript (it knows the value), but not from the network the command talks to. The honest claim: "the model never sees the value unless a program the agent ran exfiltrates it in a form the node does not recognise", and the scrub is a filter with a known list, not a guarantee. Encoded, hashed or split values pass it.

**Grants.** `Capabilities.secrets: BTreeSet<SecretRef>` cut by intersection like `tools` and `mcp` (`17/F1`). A child gets a subset of its parent's names; a profile lists names; a project's `.seam/config.toml` may bind an MCP server's `env` entry to a name (`16` "MCP configuration" already says the broker grants the resolved value) but may not widen the set. A guest CLI gets a scoped child environment built the same way (`19/G3`); an MCP server gets its `env` from the broker (`29/MC8`). Across the mesh, a secret is resolved on the node that runs the command; the home node ships the sealed value over the mesh link on request, under the same delegation rule as any forwarded request (`10` "Routing between nodes"), and a remote node never keeps it after the child exits.

**Packages.** The area uses `17`'s ID scheme extended with a `K` prefix (after `F`), since the types and enforcement belong to safety:

| ID | Package | Crates | Needs | Done when | Milestone | Days |
|---|---|---|---|---|---|---|
| `17/K1` | The secret table and the deny patterns it shares: path patterns (`.env*`, key files, credential folders) and content patterns (key blocks, token shapes), versioned, in `seam-safety`; `17/F2`–`F4` consult it on `read`, `search`, `write`; `27/K1a`, `30/H2`, `32/A1a` import the same table (today each cites "shared patterns" that no package builds) | safety | `17/F1` | a read of `.env` in a granted folder asks in `edit`, is denied in `plan`; a `search` result never contains a line that matched a content pattern; the table has one definition and three consumers in the same test | M2 | 2 |
| `17/K2` | Records, grants and the `secret use` path: `seam secret set \| list \| rm \| grant \| revoke`, a `Secrets` capability field cut by intersection, `shell { secrets: [names] }` and `pane/open { env: { name → secret } }` resolved by the broker into the child's private environment; audit of every resolution with principal, name, command and time, never the value | safety, node, sys, store, proto | `17/K1`, `17/F3`, `11/S7` | a script that runs under `secret use` sees the value in its environment and its parent does not; the agent's `shell` result, the pane's recording, the transcript and the model request contain the scrubbed form; a child without the grant gets `permission_denied` naming the secret; `seam audit` lists each resolution; a grep of the whole journal after a scripted run finds no value | M2 | 3 |
| `17/K3` | `.env` import and the scrubbing filter: `seam secret import .env` (a person, fresh-human, once; the file is then added to the deny table for that folder unless the person keeps it readable); a byte filter over pane output, tool results, attachments and artifact publishes that replaces every known value (and its base64, hex and URL-encoded forms) with `seam-secret:<name>` before any of them is recorded or sent; rotation (`seam secret rotate NAME` re-wraps, tells which agents hold a grant, and fails commands that cached the old value only when they next resolve) | safety, mux, store, team, tools | `17/K2`, `12/M13`, `27/K1a`, `32/A1a` | after import, `read .env` is denied for every agent while the person's own shell pane still reads it; a program that prints `DATABASE_URL=...` in three encodings leaves three `seam-secret:DATABASE_URL` marks in the pane, the recording and the transcript; an attachment and an artifact containing the value are refused at the broker with the name; rotation is one journal record and the old value resolves nowhere | M3a | 3 |
| `17/K4` | Questions and approvals for secrets from any client: granting a secret to an agent is an approval of kind `secret` (a fresh-human checkpoint, like an outward action); the inbox card shows the name, the agent and the command, never the value; revocation is immediate and shown on the agent | safety, node, client | `17/K2`, `17/F5`, `23/V3` | a grant is asked for and answered on the terminal and on the desktop with the same id; a disconnect is not an answer; a revoked grant stops the next resolution; the card never carries the value in any client's event stream | M3a | 2 |
| `17/K5` | Secrets on the mesh: a command on another node resolves a name through a forwarded request under `10`'s delegation rule; the sealed value crosses the link, is unwrapped in the remote node's broker, lives only for the child's lifetime, and is audited on both nodes | safety, net, node | `17/K2`, `10/P8`, `18/T15a` | a spawn on `build` with `secrets: [TOKEN]` runs a command that sees the value on `build`; the home's journal and the link capture hold no value; after the command exits the remote node holds nothing; a revoked grant stops a resolution on the far node within the link's revalidation interval | M5 | 2 |
| `17/K6` | Guests and MCP servers: a guest's launch environment gets the granted names through its adapter; an MCP server's `env` entry resolves from the broker (`29/MC8`, `16/C11`); a tool result from either is scrubbed by `17/K3`'s filter | guest, mcp, safety | `17/K3`, `19/G3`, `29/MC8` | a guest CLI receives the granted variable and a tool it runs sees it; the guest's transcript as Seam records it never does; an MCP server with an unresolvable reference is refused at spawn with the name | M4 | 2 |

Total: 14 days. `17/K1` and `17/K2` belong in M2 before `14/A10` turns on `seam exec` with a real broker, because the first real project will have a `.env`.

---

## 4. The task list

IDs follow each area's scheme. "Change" rows amend an existing package; the milestone stays unless said.

### 4.1 New packages in existing areas

| ID | Package | Crates | Needs | Done when | Milestone | Days |
|---|---|---|---|---|---|---|
| `18/T10a` | Typed check receipts: `CheckReceipt { check: CheckId, sha, argv, tool_digest, fixture_digest, exit, output: BlobRef, class: Pass \| Fail \| Skipped { missing } \| Unknown { effect }, at, by }` in `seam-proto`; the runner records one per required check through the broker's `shell` path; `27/K4` verdicts cite receipts; `31/S1a` maps a GitHub check run to the same type; a ticket's `review` move lists them; a review on another SHA is stale | proto, team, node, safety, client | `18/T10`, `14/A5`, `31/S1a` | a receipt for `cargo xtask check` on commit A cannot satisfy a check on commit B; a receipt whose fixture digest differs from the committed one is `Skipped`; an agent cannot mint a receipt except by running the check through the broker (a forged JSON is refused); the ticket pane shows `3 passed · 1 skipped (no Android SDK)`; `27/K4`'s verdict with a stale receipt is refused at the barrier | M4 | 3 |
| `18/T15d` | Cross-node fork: `spawn --fork THREAD@ITEM --on node` ships the committed prefix as a blob over `27/K10`, starts the worker with the prefix by reference plus a local copy it can page, and records the origin; refuses when the origin node is unreachable | team, net, agent | `18/T15a`, `27/K10`, `14/A1` | a worker on `build` answers a question about the lead's earlier tool call from the copied prefix; the origin thread is unchanged; a fork while the origin is partitioned is refused with the reason; the copy is charged to the team's attachment budget | M5 | 2 |
| `27/K14` | Cross-node review round: the branch travels as a bundle, the pin lives on the requester's node, the reaping happens where the checkout is, and the barrier holds across nodes | team, net, sys | `27/K4`, `27/K10`, `18/W2c` | two reviewers on two other nodes get the same commit; neither can read the other's work before the barrier; after the barrier both checkouts are reaped where they are and the commit restores from the requester's pin | M5 | 2 |
| `11/S8a` | Diagnosis bundle: `seam doctor --bundle OUT` writes one redacted file (versions, probe results, store check, node log tail, task panics with incident ids, slot and lease state); every client's error card names it | node, sys, client | `11/S8`, `11/S3` | a bundle after a scripted panic contains the incident id and no secret, no pane bytes and no environment value (grep); the terminal and desktop error cards show the command | M2 | 1.5 |
| `02/B2` | Performance over time: `xtask bench-compare` (pure Rust), a fixed-machine nightly run, `docs/perf/<release>.md` | xtask | `12/M15`, `13/T14` | a deliberate 20% regression in one bench fails the comparison; a deliberate improvement is recorded; the report names the machine and the commit | M1 | 2 |
| `02/R1` | Release engineering for the node: `xtask dist` (static musl binary, tarball, `.deb`, checksums, signature), `seam selfupdate` with signature check, holder handoff and rollback; a migration test that starts the current node on a real `state/` from each earlier release | xtask, sys, node | release key (O10), `11/S13`, `12/M15` budgets | a signed build updates a node with vim and a build in panes and both survive; an unsigned or older build is refused; a node started on the previous release's state folder reports nothing lost; the `.deb` installs on a clean Ubuntu and `seam doctor` passes | M5 | 3 |
| `02/R2` | The first release: tag, changelog rule, `10/P9` compatibility suite in CI from the tag, release checklist in `docs/` | xtask, tests | `02/R1`, `10/P9` | the suite runs against the last tag and the current node in both directions; the checklist is the one the owner followed | M5 | 1 |
| `02/S3` | `cargo xtask tasks-import` as a check of the plans themselves: every table with Crates and Needs columns yields one ticket per row, mirrors collapse, ranges expand, and the count is compared with the ledger's (467 today) | xtask | `02/S2` | a row with a need that names no package is refused with the row named; a table the importer does not recognise (a second table with a different header, as area 18's) fails the check; the count equals the ledger's | M4 | 1 |
| `17/F12` | External security review of the trusted base (`seam-node`, `seam-safety`, `seam-store`, `seam-sys`, `seam-preview`, `seam-net`) before any release to someone other than the owner; findings become issues with fixture pairs | all | `17/F11`, `21/S17`, `32/A3d` | every finding is closed by a change, a test or the owner's written ruling; the report is in `docs/decisions/` | M6 | 0 (external) |
| `14/A13` | Real-model evaluation over time: the committed task suite of `14/A11`, grown from every real failure, run opt-in nightly on two families; results as `18/T10a` receipts with cost, turns and interventions; a regression against the last run is an issue | tests, team | `14/A11`, `18/T10a` | the suite has at least 30 tasks across the seven roles; two dated runs exist per family; a model change that drops a scenario below its last pass rate files an issue | M4 | 3 |
| `03/X8` | The contribution guide and the support page: pick a ticket, the worktree, the checks, the review, where to ask, what to attach | docs | `31/S2`, `26/U16` | a newcomer completes `26/U16`'s M4 pass from the guide alone | M4 | 1 |
| `16/C14` | `seam init`: preview and apply a data-only project setup (`.seam/config.toml` with the stack's check commands, a bound board, a first ticket, an optional `AGENTS.md` if absent), run the declared check once through the broker and record a setup receipt; never writes a tool, plugin or state file; `finish: runnable \| packaged \| finished` asked once and kept on the board | config, node, safety, team | `16/C2`, `17/F3`, `31/A1`, `18/T13`, `18/T10a` | an empty repo, a Rust repo and an untrusted repo: preview writes nothing; apply makes one board and one ticket and leaves existing files; the check runs once and its receipt is on the ticket (pass or fail, honestly); no file under `.seam/` is executable | M4 | 2 |
| `26/U17` | `seam completions` and `--json` on every non-interactive command: the generator lists both; the reference check fails a command without them | config, `seam`, xtask | `03/X2` | `seam completions bash` is valid bash; every command in the reference has a `--json` row or is marked interactive | M2 | 1 |
| `31/A11` | Resolution vs evidence on tickets: a closed ticket keeps `verified_by: [receipts]`; a receipt whose check or commit went stale shows `stale evidence`; `task_update {reverify}` asks for a fresh receipt; `split` link kind with `waits`, and `superseded` as a closed state naming its successor | team, client | `31/A1`, `18/T10a` | a ticket closed on commit A shows `stale evidence` when the check's definition changes; reverify on commit B clears it; a sequential split child cannot be claimed while its parent is open; a superseded ticket's dependents follow the successor | M4 | 2.5 |
| `12/M11a` | The O4 measurement written down: marks vs guessing on the owner's shells, in `docs/decisions/` | mux, vt | `12/M11` | the record exists with the measured wrong-guess rate per shell | M1 | 0.5 |

### 4.2 Changed packages

| ID | Change | Milestone |
|---|---|---|
| `27/K4` | The reviewer's dispatch is built from the frozen ticket, diff, test ids and plan section only; no free text from the requester reaches a reviewer; a verdict cites `18/T10a` receipts; a cross-node paragraph (local at M3a, `27/K14` at M5) | M3a |
| `31/S2` | The merge step produces the evidence `18/W2c` accepts; checks are `18/T10a` receipts; the importer's count is checked by `02/S3` | M4 |
| `31/S1a` | A GitHub check run maps to a `CheckReceipt`; "on old head" reads from the receipt's sha | M4 |
| `31/B4` | Names the order for a cross-node claim (lease first, remote claim second) and the shown state while the claim is `pending` | M3a |
| `31/A2` | A lead's `todo` lines that name tickets are a projection of those tickets; `task_add` from a `todo` line is one call | M3a |
| `18/T10` | Rework cap: three returns to a step for the same reason pause the run and file one "needs you" entry; `workflow/status` returns the typed next-action card; receipts (`18/T10a`) on every check step | M4 |
| `18/T3` | The spawn record carries a placement receipt (load sample, capability record, why) | M3a |
| `23/V4` | The team tree shows the build slot queue per node (holders, waiters, ages) and a `waiting_input` thread whose asker has nobody attached | M3a |
| `18/T13` | The survey keeps each host's last passing probe with its age | M4 |
| `18/T15a` | One sentence and a test for the whole path: a question answered from any client reaches the asker once, with the local guarantee | M5 |
| `14/A12` | Cites `23/V8`'s test for the nobody-attached wait; its own test covers restart between answer and delivery | M2 |
| `14/A11` | The suite is a committed corpus; its result format is `18/T10a`'s; re-run by `14/A13` | M2 |
| `13/T9`, `22/D6`, `28/R2`–`R5`, `18/T12`, `29/MC3`, `15/L6`–`L8`, `03/X2`, `12/M14`, `17/F11` | The assertion changes of §3.3 | as is |
| `15/L17b`, `11/S8`, `13/T15` | Each command runs on a fresh home with no key and no node | as is |
| `17/F1` | `Capabilities` gains `secrets: BTreeSet<SecretRef>`, cut by intersection (`17/K2` builds the enforcement) | M2 |
| `16/C1` | A project layer may not widen `mode`, add an `allow` over a user `ask` or `deny`, widen `net.hosts`, or bind a secret to an MCP server without a user grant (carbon's finding) | M2 |
| `16/C12` | Adds `review-changes` and `maintain` as shipped workflows over `seam exec --json` | M4 |
| `23/V5` | Counts `skill` reads and `seam skill show` as usage rows | M3a |
| `10/P9` | Placed at M5 with `02/R2`, not "first release" unnamed | M5 |
| `10/P5a` | Placed at M2 (it is needed by `22/D5` and `21/S1`) with an issue now | M2 |
| `12/M11` | Its "done when" includes `12/M11a`'s record | M1 |
| `30/H12`, `30/H14` | Moved to M8 with the features they precede | M8 |

### 4.3 New areas

The secrets manager lives in area 17 as `17/K1`–`K6` (§3.5), because its types and enforcement are safety's and its crates exist. That leaves one new area, numbered 33.

**Area 33 · The editor bridge.** One protocol client more: VS Code, Neovim and Zed as places where a person starts a Seam thread about a file, a range or a diff, reads its items, answers an approval, and sees the team tree, without a second protocol or a language server of Seam's own. It is `seam-client` wrapped for each editor, its actions registered in the one action registry (`26/U1`), its panels drawn from the same view models as the terminal and the desktop. In version 1: three actions from the editor (ask about this, review this change, run this test), the thread panel, the inbox and the tree, the status bar item, and an approvals card. Later: more editors. Never: an LSP server that parses code (the editor has one), HTML of Seam's own in the editor, or a plugin inside the node. Milestone: after M6 (it needs the desktop's block renderer).

| ID | Package | Crates | Needs | Done when | Milestone | Days |
|---|---|---|---|---|---|---|
| `33/E0` | Spike: wrap `seam-client` for one editor (a Rust core, a thin host shim, a stdio sidecar where the host cannot load Rust); decide whether the shim's TypeScript counts under "all Rust" (an `owner` issue, like N4) | editor (new crate) | `13/T1`, `10/P7` | a thread starts from a CodeLens and its items reach a panel; the owner's answer is recorded | after M6 | 2 |
| `33/E1` | The bridge: connection, mirrors, the three actions with file, range and diff as attachments (`27/K2`), the thread panel from the shared blocks, the status item | editor, client | `33/E0`, `26/U1`, `13/T9` | clicking a CodeLens starts a thread whose first item carries the range; an approval asked by that thread appears in the editor and in the terminal with the same id; the stale-answer rule holds from the editor | after M6 | 3 |
| `33/E2` | The inbox and the team tree in the editor; the other two editors' shims | editor, client | `33/E1`, `23/V4`, `23/V3` | the inbox and tree match the terminal's for the same node; each editor passes the same scripted test | after M6 | 3 |

**Totals.** New packages: 15 in existing areas (§4.1) + 6 secrets (`17/K1`–`K6`, §3.5) + 3 editor (`33/E0`–`E2`, §4.3) = **24 new**. Changed packages: **38** (22 rows in §4.2, including the grouped assertion, auth-free and spike rows). New areas: **one** (33).

---

## 5. The order to the end

### 5.1 The rule for the 116

A package without a milestone takes the **earliest milestone in which every package it needs is done**, and never later than the first package that needs it. Applied with two exceptions the owner decides (`32/A6` stays unscheduled by N29; `24/W1`–`W10` stay after version 1 by BRIEF 10).

### 5.2 Where they go

| Area | Packages | Milestone | Why |
|---|---|---|---|
| 10 | `P8` (mesh transport binding), `P9` (compatibility suite) | `P8` M5 (needs `20/N3`, `N9`); `P9` M5 with `02/R2` | `P9` says "first release"; the first tag is M5a |
| 11 | `S6` recovery scan, `S7` secrets store, `S8` log and doctor, `S9` systemd service, `S10` snapshot traits | `S7` M2 (needed by `15/L11`, `17/K2`); `S10` M2 (needed by `11/S12`); `S6` M2 (needs `12`, `14`); `S8` M2 (needed by `17/K1`'s host classification, `18/T13`); `S9` M2 | All five are needed in M2 by packages already placed there; the ledger's "~M0–M1" is wrong for them |
| 12 | `M3`–`M15` | M1 | The ledger's "~M1" is right; `04` names the area, not the ids. `M14` (corpus harness) and `M15` (budgets) close M1 with the exit check |
| 13 | `T1`–`T8`, `T12`, `T13a`, `T14` (M1); `T9`, `T10` (M2); `T15` (M5); `T13b` (M7) | M1 / M2 / M5 / M7 | `T1`–`T8`, `T12`, `T13a`, `T14` have no agent dependency (`T8` needs `18/T12`, which is M4: so `T8` splits; the list panel and picker are M1, the `:` prompt over the registry waits for `18/T12` at M4, as the plan's note already says). `T9`, `T10` need `14/A9` (M2); `T15` needs M5 mesh/ssh; `T13b` needs `21/S12` (M7) |
| 14 | `A6`–`A9`, `A11` | M2 | All M2: `A6`–`A9` need only M2 packages; `A11` needs `A5` and `15/L3` |
| 15 | `L1`–`L12`, `L14` (`L13` is already M2) | `L1`, `L2` M0; `L3`–`L12`, `L14` M2 | `L1`, `L2` are M0 deliverables by `04` ("the fake model provider is built in M0") and should be placed at M0 (`14/A2` needs them); the rest are M2 |
| 17 | `F11` | M2, after `F1`–`F7` (and repeated at M4 after `F8`) | Already in `04`'s M2 order; the ledger missed it |
| 19 | `G1`–`G14` (including `G4a`) | M4, with `G1`, `G2` and the probes starting at the end of M1 (as `04` says) | `G1`, `G2` need only `10` types and `12`'s grid; they are the early probes. `G3` needs `16/C11` (M3b) and `18/T1`, `T4`, `T6` (M3a): M4. The rest follow in `04`'s order |
| 20 | `N0`–`N5`, `N8`–`N14` (`N6`, `N7`, `N15`, `N17` already placed) | `N0` M0–M1 (gate G2, as `04` says; the ledger's "~M5" is wrong); `N1`, `N2`, `N5` M2; `N3`, `N4` M5a; `N8`–`N11`, `N14` M5b; `N12`, `N13` M5c | The dependency on `22/D5` forces `20/N1`, `N2`, `N5` into M2. `04` says so for `D5` but not for the mesh packages |
| 24 | `W1`–`W10` | after version 1 | BRIEF 10 |
| 25 | `X1`–`X8` (including `X7a`–`X7h`) | M4 (`X1`–`X5` can start in M3a) | `04`'s M4 names "the rehearsal in `25`"; the ids are not named. `X1`, `X2`, `X3` need only M0/M1; `X4`, `X5` need `16` and `18/T2`, `T6` (M3a); `X6`–`X8` M4 |
| 26 | `U15` | M1 for the first run and `seam ls` aliases; `/help` at M2 | It is one package across six milestones in the ledger; split at issue time into `U15a` (first run, hints: M1) and `U15b` (`/help`, `/hotkeys`, `?`, aliases: M2) |
| 29 | `MC1` | M2 | `04` says "M2, prepare for the M3b client"; the ledger's range is wrong |
| 30 | `H1` M3b; `H34` M7; `H12`, `H14` M8 | as listed | `H1` precedes `30/H2` (M3b); `H34` precedes `30/H11` (M7); the two spikes follow their features to M8 |
| 32 | `A7` M3a; `A6` unscheduled | | `A7` (folder pages) is what the owner's sample needs; `A6` waits for N29 |

So of the 116: 10 stay after version 1 (`24`), 1 stays unscheduled (`32/A6`), 2 move to M8 (`30/H12`, `H14`), and 103 get a milestone, 5 of them different from the area's (`20/N0` to M0–M1; `20/N1`, `N2`, `N5` to M2; `15/L1`, `L2` to M0; `11/S7`, `S10`, `S6`, `S8`, `S9` to M2).

### 5.3 Milestones from today

| Milestone | Holds | A person can, at its end | Exit check | Tracks in parallel | Critical path |
|---|---|---|---|---|---|---|
| **M0 · Foundations** (now) | What `04` lists, plus `15/L1`, `L2` moved here; `02/B2` starts; the review queue cleared | Nothing yet; a builder: `seam node` starts, a test client attaches, the journal passes the fault suite, the corpus replays | G1 (`11/S2d`); both reviewers sign off protocol and journal | contract, surface (`12/M1`–`M2`), agent (`14/A1`–`A4`, `15/L1`–`L2`), safety (`17/F1`), network (`20/N0` started) | `11/S2a` → `11/S2c` → `11/S2d`; `10/P2` → `P3` → `P4` → `P5` |
| **M1 · Multiplexer and terminal client** | `12/M3`–`M15`, `13/T1`–`T8`, `T12`–`T14`, `26/U1`–`U5`, `U15a`, `23/V1`, `V2`, `11/S11`, `S13`, `22/D0`, `12/M11a` | A small, fast multiplexer: mouse, tabs, menu, overview; detach and attach; panes survive a planned restart | Differential tests against tmux pass on the corpus or every difference is listed; the five vendor CLIs complete a scripted session in a pane; budgets measured | surface (two agents: emulator, client), network (`20/N0` decided), desktop (`22/D0`), guests (probes `19/G1`, `G2`) | `12/M2` → `M3` → `M4` → `M7` → `M8` → `M9` → `M10` → `M11` → `M12` → `M13`; `13/T1` → `T2` → `T3` → `T4` → `T5` → `T6` |
| **M2 · The native agent** | As `04` lists, plus `17/K1`, `K2` (secrets), `11/S7`, `S10`, `S6`, `S8`, `S8a`, `S9`, `20/N1`, `N2`, `N5`, `10/P5a`, `26/U15b`, `29/MC1`, `26/U17` | A coding agent that outlives its terminal; a question answered from two clients; a desktop preview | The two-clients check; the task suite on two providers; G3; the escape suite; a week of real work | agent (two agents: loop and tools; models), safety (broker, sandbox, cgroups), surface (agent panes `13/T9`, `T10`, `23/V3`, `V6`), desktop (`22/D1`), network (`20/N1`–`N5`) | `17/F1` → `F2` → `F3` → `F6` → `F7` → `14/A4a` → `A5` → `A10`; `14/A1` → `A2` → `A9` → `13/T9` → `T10` |
| **M3a · Teams, boards, artifacts, worktrees** | As `04` lists, plus `17/K3`, `K4`, `23/V4`'s slot queue, `18/T3`'s placement receipt, `31/A2`'s todo bridge, `32/A7`, `25/X1`–`X5` | A lead with native workers; one board for person and agents; artifacts answered in Seam; worktrees that clean themselves | `31/A10`; the seven role scenarios; the worktree scenario; a day on one board | team (two agents), surface (views `13/T11`, `31/A7`, `A8`, `27/K8`), safety (`17/K3`, `K4`), migration (`25/X1`–`X5`) | `18/T1` → `T2` → `T3` → `T4` → `T5` → `T6`/`T7` → `T8`; `18/W1a` → `W1b` → `W2c` → `W2a` → `W2b` |
| **M3b · MCP, logins, extensions, undo** | As `04` lists | Native agents that use MCP servers, sign in with OAuth, write an extension, undo their edits | `15/L15`, `L18a`, `L22`, `29/MC8`–`MC8h`, `16/C10`, `30/H3`–`H5`, `30/H8` | agent (two agents: MCP client, extensions) | `29/MC1` → `MC8a` → `MC8c` → `MC8` → `MC8d` → `MC8e`; `16/C8` → `C9` → `C10` |
| **M4 · Guests, cutover, the phone** | As `04` lists, plus `18/T10a`, `17/K6`, `02/S3`, `03/X8`, `14/A13`, `16/C14`, `16/C12`, `31/A11`, `25/X6`–`X8`, `18/T10`'s rework cap | tmux-controller's work on Seam; a Claude Code lead with a mixed team; the phone answers a question | `docs/parity.md` has no open local row; the plugin rows; the rehearsal; `31/A10`; the review procedure on a board | team (guests), migration, mobile (`28`), docs | `19/G1` → `G2` → `G3` → `G4`/`G6` → `G4a` → `25/X7`; `29/MC8` → `MC8a` → `MC2` → `MC2b` → `MC3` → `MC4` → `MC5` → `MC6` → `MC7` |
| **M5a · Static peers, direct links, ssh pipe, first release** | `20/N3`, `N4`, `10/P8`, `21/S1`–`S7`, `18/T15a`, `T15b`, `T15c`, `T15d`, `02/R1`, `02/R2`, `10/P9` | Every machine with a node is one system; `seam node add user@host` installs a node | Real Linux ↔ Linux through NATs, mail survives kills, the first tag | network (two agents), ssh | `20/N3` → `N4` → `10/P8` → `18/T15a` → `21/S1` → `S2` → `S3` → `S5` → `S6` → `S7` |
| **M5b · Coordinator, relay, pairing, push** | `20/N6`, `N7`, `N8`–`N11`, `N14`, `N15`, `N17`, `27/K10`, `K14`, `31/B8a`–`B9c`, `28/R9`, `R11`, `R11b`, `17/K5`, `32/A5`, `29/MC12b`–`MC12d`, `MC14b`, `MC16b`, `18/W4`, `T17a`, `T17b`, `23/V9`, `26/U12` | A laptop on another network reaches home through the relay; a phone is pushed an approval; a board is shared | The NAT lab matrix; the mesh exit check of `04` | network (two agents), team (remote), mobile, mcp | `20/N6` → `N7` → `N8` → `N9` → `N10` → `N11` → `N13` |
| **M5c · Hole punching** | `20/N12`, `N13` | A faster link when the NATs allow | The NAT matrix's direct rows | network | after `N9` |
| **M6 · Desktop app** | As `04` lists, plus `17/F12`, `22/D-b1`, `D-b2` | A day of work from the app alone | The input-method and accessibility checklists; `26/U16`; the security review's findings closed | desktop (two agents), agent (rules `30/H21`–`H29`) | `22/D2a` → `D2b` → `D4a` → `D4b` → `D6` → `D7` → `D10` |
| **M7 · ssh, ours; coarse undo; speculation** | As `04` lists | ssh into a node from any device; a verified fork with files | OpenSSH interop both ways; fuzz and hostile-peer gates | ssh (two agents), agent (history `30/H11`–`H20`) | `21/S9` → `S10`/`S11` → `S12` → `S13` → `S14` → `S17` |
| **After M6 · The editor bridge** | `33/E0`–`E2` | Ask about a function from the editor | `33/E1`, `33/E2` | editor (one agent) | `33/E0` → `E1` → `E2` |
| **Complete** | `02/R2` done, `17/F12` closed, `10/P9` in CI, the owner's day in the app and on the phone | See §3.1 | The checklist of `02/R2` | | |

### 5.4 What will not fit, said plainly

1. **M2 is the largest milestone and the plan says it is one.** The ledger places 47 packages in M2 plus the ones above move in (`11/S7`, `S6`, `S8`, `S8a`, `S9`, `S10`, `20/N1`, `N2`, `N5`, `10/P5a`, `17/K1`, `K2`, `26/U15b`, `26/U17`, `15/L3`–`L14` already there): about 70 packages, of which the agent track alone owns 28 (`14`, `15`). Two agent-track authors cannot do 70 packages in one milestone at two days each. **M2 must split** as M3 was split: M2a (safety, the loop, the tools, `seam exec`, the secret table and `secret use`: the first real tool) and M2b (the models beyond the first three families, the desktop preview `22/D1`–`D5`, the terminal client's agent panes `13/T9`, `T10`, the composer `26/U6`–`U9`, `13`, `20/N1`, `N2`, `N5`, `10/P5a`). The desktop preview can then follow M2b instead of being "a first preview can follow here".
2. **M4 holds 96 packages by the ledger** plus 8 more above. No single track can carry it; it is really three: guests (`19`, `25/X7*`: 23), MCP server (`29/MC2`–`MC17a`: 30), and the phone and Seam's own build on a board (`28`, `31`, `02`: 16). They run on three tracks and M4 is complete when the cutover's exit check passes, which needs only the first and third. The MCP server's full negotiation is not on the cutover's path and should be allowed to finish in M5a.
3. **M5a depends on `20/N0` (G2) being decided in M0–M1.** It is not started (issue #37). If it is not, M5a slips whole. Start it now, on the surface track's idle days.
4. **The desktop app needs `20/N1`, `N2`, `N5` at M2**, which the ledger does not show; three mesh packages are M2 work.
5. **`25/X1`–`X8` have no milestone in `04`** though the M4 exit check names the rehearsal. Place them (§5.2).
6. **Area 24 and M8 are not in "complete".** Say so in `04`.

### 5.5 Throughput

The ledger's own numbers: fourteen pull requests in three days, six merged, and then a week with the nine open ones untouched. At six merged in three days, 462 packages take 231 working days: about eleven months of unbroken work on one machine with one track. The plan has six to eight tracks. So the question is not the authoring; it is the review queue and the one cargo command.

**What limits it.**

1. **The final review is one reviewer for every package** (`06` step 6). Two blind reviews per family are parallel; the final review is a serial port. At three final reviews a day the ceiling is 90 packages a month: five months for 462.
2. **The lead's merge is a serial port too** (`06` step 7), and the lead is one agent.
3. **One cargo command at a time on this machine** (`AGENTS.md`): with four to six authors in worktrees, each `cargo xtask check` waits behind the others. `sccache` and a shared dependency build help; the link step of a 20-crate workspace does not.
4. **Rebases.** Three of nine open pull requests conflict with `main` after one week. Every package that lands on `seam-proto` or `seam-store` invalidates the others' bases.

**What I would change, without giving up what the reviews protect.**

| Change | What it protects | What it costs |
|---|---|---|
| **Merge in order of dependency, not of completion.** A pull request waits for the pull requests it needs; the lead merges the roots first and rebases the leaves with one `cargo xtask rebase` command (a new xtask task: rebase, run `xtask check`, push). Conflicts are then a queue problem, not nine separate ones | Nothing is given up | Two days of xtask |
| **Batch the final review.** Opus reviews five to eight small packages in one sitting, each with both reviews and the done test in front of it; the rule that it approves the diff as it stands and the done test is kept per package. `06` says "per pull request"; it becomes "per sitting" | The same reviewer, the same diff, the same test; only the queueing changes | Nothing, once `31/S2` builds the sitting; until then the lead assembles it |
| **Two final reviewers when the owner names a second** (Fable is already allowed; ask for it as the default for the agent and team tracks, §7 Q1) | Same | The owner's word |
| **A third machine.** `rowan` is the second; a third Linux box (or two more `rowan`s) with 16 GB and 8 cores, on which the agent and team tracks compile and run their suites, doubles the cargo throughput. `02/B1`'s measurement decides how many builds each machine carries; it should be re-run with the workspace at 20 crates | Nothing; `06` already plans two machines and names more as the owner's choice | One machine |
| **The nightly suites off the critical path.** Fuzzing, interop, the network suite and the performance run run on `rowan` at night, not in the per-pull-request check; the per-pull-request check is format, lints, deny, the musl build, unit, snapshot, property, corpus and e2e (as `02` lists) and takes under ten minutes on a warm cache | The nightly job blocks the next day's merges when it fails (a red nightly is a stop sign for the track, posted on the board) | A rule in `06` |
| **Authors of the "fast" tier for the packages that are tables, fixtures and snapshots** (`06` already allows it): `12/M14`, the corpus recordings, `15`'s fixtures, `18/T12`'s manifest, the `26` scripted tests. That is a quarter of the packages | Two blind reviews of other families, unchanged | Nothing |
| **Pull requests that only change plans, docs or assets skip the build slot** and take a five-minute check | Nothing | A label |

With these, the critical path is the contract track's (`11/S2d`, then `10/P4`, then `17/F3`, `F6`, then `14/A5`): about fifteen packages deep, each one to three days with its reviews. Everything else runs beside it. A believable calendar: **M0 by the end of January 2027** (30 packages, the review queue cleared, G1 passed), **M1 by the end of March** (M2 split as above starts on the agent track in February), **M2a by the end of May**, **M2b and M3a by the end of August**, **M3b by the end of October**, **M4 by the end of January 2028**, **M5a by the end of February**, **M5b and M5c by the end of April**, **M6 by the end of June**, **M7 by the end of August 2028**, complete in September 2028. That is about twenty months with the two machines and six tracks, and about a year with a third machine and two final reviewers. I do not see a way to do it in less than a year without giving up the two blind reviews on the small packages, which I would not.

---

## 6. Risks

| Risk | What finds it early |
|---|---|
| **The review queue is the plan.** Nine open pull requests untouched for a week is the real state of M0; the first month's measure is merges per week, not packages opened | `02/B1`'s measurement and the lead's board; a merge rate under five a week for two weeks is a stop-and-change signal |
| **G2 (`20/N0`) is not started and M5a depends on it** | Start it in M0; its decision record by the end of M1 |
| **G3 fails on WSL2 or under Ubuntu 24.04's AppArmor** (#41) | `17/F6` in M2a; the fail-closed profile list is written before the first tool |
| **The desktop toolkit spike fails all three candidates** (`22/D0`) | M1; the fallback in `22` is a toolkit plus a native text field for the composer only |
| **M2 does not fit** | It is split now (§5.4), before issues are opened for it |
| **A secrets scrub that misses a value gives false comfort** | `17/K3`'s test names the three encodings it catches and the honest claim is on the card and in the book; `17/F12` reviews the filter |
| **The editor bridge is a second client that drifts** | `33/E1` is tested against the same fixtures as the terminal and desktop; the action registry is the contract |
| **Real-model evaluation shows the agent is worse than the fake-provider tests suggest** | `14/A11` at M2 and `14/A13` from M4; a suite that only passes on the fake provider is a red flag, not a pass |
| **A model change breaks a guest adapter** | Already planned: nightly pinned tests from M4 |
| **The owner's open questions (N6–N14) block M3b and M4 packages** | Each has a recommendation; the ones that block the critical path (N13 for `29/MC15a`, N14 for `30/H3`) are asked first (§7) |

---

## 7. Questions for the owner

| # | Question | Recommendation |
|---|---|---|
| Q1 | May a second model family do the final review (Fable beside Opus) by default on the agent and team tracks, so that the final review is not one serial port? | Yes. The rule stays: not the author's family, not either blind reviewer's; Opus on the contract and safety tracks where the stakes are highest |
| Q2 | May `02/R1` (install and update) and `17/F12` (external security review) be paid for: a release-signing key on a hardware token or a hosted signer, and an audit budget? | A hosted signer from M5 and an audit of two weeks before the first release to anyone but the owner |
| Q3 | Does an editor extension's host shim count under "all Rust" when the editor can only load TypeScript (VS Code)? | Treat it like the Android question (N4): the shim is the thinnest that loads a Rust sidecar over stdio, and it is listed in `NOTICE` and the book; if the answer is no, area 33 ships Neovim and Zed only, whose plugins can be binaries |
| Q4 | Should `.env` files in a project be denied to agents by default (ask to read, deny in `plan`), with import by a person the way to use them? | Yes; the default is the safe one and `seam secret import` is one command |
| Q5 | Is M8 outside "complete"? | Yes: complete is version 1 plus install, a release, the audit and the evaluation suite; the Windows node, the timeline, search and speculation depth are after |
| Q6 | Is a third build machine possible before M3a? | If yes, buy or rent it at M2; the calendar is a year shorter with it |
| Q7 | The two unscheduled artifact packages: `32/A7` (folder pages) at M3a, `32/A6` (answer page for a PC that runs nothing) only if you still want it (N29)? | Build `A7`; leave `A6` |
