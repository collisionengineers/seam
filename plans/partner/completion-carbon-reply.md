# Phase 3 Reply — `carbon`

Written after reading `plans/partner/completion-astra.md` (758 lines) and `plans/partner/completion-glm.md` (394 lines) whole against `plans/partner/completion-carbon.md` and `plans/research/build-status-2026-12-14.md`.

---

## 1. Where the others are right and I was not

### 1.1 Taken from `astra` (and what I withdraw or change in mine)

1. **Planned holder restart stays in M1 via `11/S12a` (`astra` §5, line 184 & 535, from `#71`).**
   - **I withdraw my `11/S13` milestone move (`M1 -> M2`).** I moved `11/S13` (`seam node restart`) to M2 because `11/S13` needed `11/S12` (crash take-back, M2). Splitting `11/S12a` (planned screen-offset save and clean handoff in M1) from `11/S12` (unplanned crash replay/take-back in M2) keeps M1's roadmap promise that live panes survive a planned `seam node restart` with zero milestone inversion.
2. **`.git/objects` historical secret exposure and inode/link aliasing (`astra` `35/S4, S6, S15a`, `18/W1b Δ`, lines 74, 244, 250, 374, 474).**
   - **I amend my `33/SM2` and `18/W1b`.** My `33/SM2` bind-mounted `/dev/null` over live `.env*` files in the working tree, missing two real bypasses `astra` caught: (a) a hard link, symlink, or directory rename aliasing an excluded file by path string, and (b) `.env` committed and deleted five commits earlier remaining readable via `git log -p` or `git cat-file --batch-all-objects` inside `.git/objects`. I fold canonical `(dev, ino)` identity checks and `.git/objects` history scanning (warning the operator to rotate any secret already burned into Git history) into `33/SM2`, and add `astra`'s `.git`-less isolated snapshot option to `18/W1b` for repositories with unrotated historical secrets — without adopting `astra`'s 5-package split (`S6, S6a, S6b, S15a`).
3. **Open GitHub follow-up issues against already-merged M0 code (`astra` lines 212–228; ledger `#52, #54, #55, #72, #74, #77, #78, #79, #50, #83, #84`).**
   - Both `glm` and I packaged `#34, #36, #38, #42, #45, #41` and overlooked the 11 open code follow-up issues in `build-status-2026-12-14.md:67-70`. I take **consolidated `11/S14`** (`#52` store file ops into `seam-sys`, `#55` committer queue byte/count bound, `#83` typed `CommitResult`, `#84` raw payload boundary — 3 days in M0 before Gate G1) and **consolidated `24/W0a`** (`#77` journal path boundary, `#78` host-tool confinement — 1.5 days in M0), and fold the five unstarted-crate issues directly into their target rows (`#54 -> 11/S1`, `#72 -> 12/M4`, `#79 -> 12/M7`, `#74 -> 17/F2`, `#50 -> 19/G3`) instead of opening 13 one-day PRs.
4. **Fine-grained `#71` splits that eliminate multi-milestone straddlers (`astra` `10/P8a`, `15/L5a`, `27/K8a`).**
   - I take `10/P8a` (M5a direct QUIC stream binding, leaving `10/P8` for M5b relay binding), `15/L5a` (M2b budget-ledger hook so `15/L5` compiles cleanly in M2a ahead of `17/F9`), and `27/K8a` (splitting M6 desktop attachment UI out of M3a `27/K8`).
5. **Multi-branch integration staging (`astra` `18/T27`, M4, 2d), cross-node mixed panes & partition-fenced attention (`astra` `20/N18` consolidating `12/M18` + `23/V12`, M5b, 3d), and M3a 50-agent soak (`astra` `36/Q8` -> `35/R7`, M3a, 2.5d).**
   - Two sibling worker branches passing checks separately and breaking together (`18/T27`), mixed local/remote panes & colliding local `"needs you"` IDs under partition (`20/N18`), and proving `02`'s 50-agent memory budget under multi-hour churn before M4 cutover (`35/R7`) are real gaps in my proposal. I adopt all three.
6. **Three sharp single-row invariants from `astra`:**
   - **`15/L4 Δ`** (retain the reserved budget upper bound when a stream drops after acceptance with missing usage so spend caps cannot be bypassed by dropped connections);
   - **`17/F5 Δ`** (principal authority at approval commit comes strictly from the authenticated transport, rejecting MCP/guest/quoted-text human spoofing, rechecked after hooks);
   - **`14/A6 Δ` + `14/A7 Δ`** (one shared request compiler across streaming, turn, and `seam exec`, plus `/context` omission explainability from `astra` `34/C1`–`C3` without creating a separate 18-package Area 34).

### 1.2 Taken from `glm` (and what I withdraw or change in mine)

1. **Earlier timing for `bench-gate`, `support-bundle`, `ProofReceipt`, first tagged release + `10/P9`, and `eval-live` (`glm` `02/B2`, `11/S8a`, `02/R1`–`R2`, `14/A13`).**
   - **I move five of my own packages earlier to match `glm`'s better milestones:**
     - `35/R4` (`xtask bench-gate`): **M4 -> M1** (right after `12/M15`, so M2–M3 regressions are caught as they happen).
     - `35/R3` (`seam support-bundle` / `seam doctor --bundle`): **M6 -> M2b** (so M2–M5 dogfooding already produces redacted panic/store bundles).
     - `18/T22` (`ProofReceipt`): **M3a -> M2b** (its dependencies `14/A5, 12/M11, 17/F3, 11/S2d` are all done in M2a; landing it in M2b lets `14/A11` live-model runs emit `ProofReceipt`s from day one).
     - `35/R5` (`xtask eval-live` 30-task 7-role live corpus): **M6 -> M4** (grows `14/A11` across all 7 roles for the M4 cutover).
     - `35/R1` (release builder & signing) + `10/P9` (n-1 wire compatibility) + **real `state/` forward-migration test across tagged builds**: **M5c/M7 -> M5a** (`glm` `02/R1, R2` is right: tagging the first owner build at M5a runs `10/P9` and `state/` forward-migration in CI across M5b, M6, and M7 instead of testing compatibility once at the very end).
2. **Rename my `18/T23` to `02/B6` and add `glm`'s dependency-order rebase rule (`glm` §5.5 line 355).**
   - **I withdraw the ID `18/T23` in favor of `02/B6`.** Pre-M4 `xtask review-pack` + `xtask merge-train` is M0 repository tooling, not Area 18 orchestration, and `glm`'s rule ("merge roots first, auto-rebase leaves in dependency order") belongs inside `02/B6`.
3. **Cross-node thread fork (`glm` `18/T15d`, M5b, 2d) and CLI `--json` + shell completions (`glm` `26/U17`, M2b, 1.5d).**
   - Both close real seams I missed: `spawn --fork THREAD@ITEM --on node` shipping the committed prefix over `27/K10` (with `astra` `34/C5`'s recipient-grant filter applied before transfer!), and `03/X2`-enforced `--json` + `seam completions` across non-interactive commands.
4. **Splitting M2 into `M2a` and `M2b` (`glm` §5.4 line 333).**
   - With ~68–75 packages in M2, `glm` is right that M2 needs an internal checkpoint: **M2a** (broker, sandbox Gate G3, project secrets `33/SM1`–`SM4`, `seam-llm` core, agent loop & tools `14/A2`–`A8, A10, A13`) and **M2b** (TUI agent panes & composer `13/T9`–`T14`, `26/U6`–`U17`, pairing `20/N1,N2,N5` + `10/P5a`, WSL desktop preview `22/D1`–`D5`, `18/T22`, `14/A11`, `35/R3`).
5. **Anti-mock and negative-control `"Done when"` upgrades (`glm` §3.3 lines 165–177) plus small UX/state joins (`18/T3`, `23/V4`, `31/A2`, `12/M11`, `11/S8`).**
   - Requiring real in-process `seam-node` (never a mock server) on `22/D6` and `28/R2`–`R5`, a 1-wrong-cell negative control on `12/M14`, a planted-escape fixture on `17/F11`, dual-decoder check on `15/L6`–`L8`, fresh-home auth-free check on `11/S8, 15/L17b, 13/T15`, `18/T3` placement receipts, `23/V4` Cargo slot queue display, `31/A2` one-call `todo`->ticket promotion, and `12/M11` recording the O4 decision are all zero-package quality upgrades. I adopt every one.

---

## 2. Where the others are wrong

### 2.1 Objections against `glm`

1. **`glm` `17/K6` (line 201 & 212) hands raw project secrets to vendor guest CLIs' launch `envp` — a direct secret-exfiltration hole to external model clouds.**
   - *What breaks:* `17/K6`'s `"Done when"` requires that *"a guest CLI receives the granted variable and a tool it runs sees it; the guest's transcript as Seam records it never does."* Guest CLIs (Claude Code, Codex, OpenCode, agy, Copilot) are full vendor agent processes that spawn their own shells and send tool outputs directly over HTTPS to Anthropic/OpenAI/Google/GitHub servers. Scrubbing Seam's local PTY transcript does **nothing** to stop the guest CLI from reading its own `envp` or subshell output and transmitting the secret straight to the vendor model!
   - *What to do instead:* Adopt `carbon` `33/SM5` + `astra` `35/S17`: mask `.env*` out of the guest's filesystem view, pass **zero** project secrets in guest launch `envp`, and expose secrets to guests exclusively via Seam's MCP broker tool `seam_secret_exec` (which runs the allowed program in a Seam command pane and returns **already-scrubbed** stdout/stderr to the guest).
2. **`glm` `17/K1`–`K3` (lines 197, 207–209) allows agents to `read(".env")` via normal `ask` in `edit`/`auto`, leaves `shell { secrets }` unrestricted by program or network, and delays `.env` import + the byte scrubber until M3a while claiming M2 `17/K2` outputs are scrubbed!**
   - *What breaks:* Three bugs in one table: (a) in `17/K1`, `"a read of .env in a granted folder asks in edit"` means one routine click dumps raw `.env` into `ToolResult` and sends every project credential to the LLM provider; (b) `17/K2` (M2) has no `allowed_programs`, no `net: none` default, and does not strip secrets from `14/A5` shell-wrapper env carry-over, so an agent granted `DATABASE_URL` can run `printenv` or `curl`; (c) `17/K2` (M2) claims *"the agent's `shell` result, the pane's recording, the transcript and the model request contain the scrubbed form"*, yet `glm` schedules **`17/K3` (`.env` import and the scrubbing filter) in M3a** — an M2->M3a dependency inversion that leaves M2 live-model runs (`14/A10`, `14/A11`) completely unscrubbed!
   - *What to do instead:* Build `33/SM1`–`SM4` (vault, `.env` deny-in-all-modes + `import-dotenv` + `/dev/null` mask, `allowed_programs`/`allowed_hosts` grants, `14/A5` env strip, and 6-boundary streaming `SecretScrubber`) **all in M2a** before `14/A10` and `14/A11` run.
3. **Six milestone inversions in `glm` §4 and §5 (plus three `#65` inversions left unfixed):**
   - **`11/S10` moved to M2 (line 296):** Breaks **M1** `12/M4` and `12/M13`, both of which list `11/S10` in `Needs` (ledger lines 183, 192). Keep `11/S10` in **M0/M1.1**.
   - **`13/T12` and `13/T14` placed in M1 (line 298 & 318):** `glm` checked only for `14/*` dependencies and missed that `13/T12` needs **`16/C7` (M2) and `26/U13` (M2)** (ledger line 211), and `13/T14` needs `13/T12`. Move `13/T12` and `13/T14` to **M2b**.
   - **`11/S13` kept in M1 without `11/S12a` (line 318):** `11/S13` needs `11/S12` (M2). Add `11/S12a` in **M1**.
   - **`18/T10a` (`CheckReceipt`) placed in M4 (line 226) while cited by M2 `14/A11` (line 257) and M3a `27/K4` (line 246):** A two-milestone inversion (`M2 -> M4` and `M3a -> M4`), caused by making `18/T10a` depend on `18/T10` (M4) and `31/S1a` (M4). Invert the edge: build `18/T22` (`ProofReceipt`) in **M2b** over `14/A5` + `17/F3`, and have M3a `27/K4` and M4 `18/T10, 31/S1a` consume it.
   - **`19/G14` and `25/X8` placed in M4 (lines 302, 305, 322):** Both explicitly `Need` M5 remote teams (`18/T15a`–`c`), mesh (`20`), and SSH (`21`) (ledger lines 370, 501). Move `19/G14` and `25/X8` to **M5c/M7**.
   - **Unsplit `10/P8` placed in M5a (line 323):** `10/P8` needs `20/N9` (relay fallback, M5b, ledger line 151). Split `10/P8a` (M5a direct) + `10/P8` (M5b relay).
   - **Unfixed `#65` cycles:** `glm` never fixed `26/U1 (M1) -> 16/C7 (M2)`, `26/U8 (M2) -> 18/T4 (M3a)`, or `13/T9 <-> 26/U9`.
   - **Arithmetic slip (line 311) & merged-row mutation (line 260):** Line 311 says *"5 of them different from the area's"* and then lists **11** packages in parentheses (`N0`; `N1,N2,N5`; `L1,L2`; `S7,S10,S6,S8,S9`). Line 260 mutates `17/F1`, which is already merged (`#51`); `Capabilities.secrets` belongs in the M2 secrets package (`33/SM3`).
4. **Batching 5 to 8 pull requests into one Opus final-review sitting (`glm` §5.5 line 356) weakens `06`'s final safety barrier and increases queue latency.**
   - *What breaks:* Feeding 8 diffs + 16 first-round reviews + 8 test logs (~80k tokens) into one Opus prompt causes attention dilution on subtle cross-file bugs — the exact failure final review exists to stop — while holding PR #1 unmerged until PR #8 is ready *worsens* `main` rebase conflicts.
   - *What to do instead:* Coalesce 2–3 adjacent sub-packages *of the same crate* (`<= 3 days` total) at **authoring** time so Opus still reviews **one coherent PR diff per sitting** immediately on green checks, and if final review remains a serial bottleneck, use `glm`'s own Q1 (owner-approved second final-review family Fable on non-safety/non-contract tracks).
5. **`glm` `33/E0`–`E2` (lines 273–280) builds custom per-editor host wrappers and asks for a TypeScript rule exception instead of speaking standard LSP.**
   - *What breaks:* Wrapping `seam-client` via bespoke FFI/shims for three editor families ("2,000 lines per editor family" + TypeScript) creates three UI clients to maintain.
   - *What to do instead:* Build `carbon`'s pure-Rust `34/E1` (`seam ide` stdio JSON-RPC wired to `26/U1`) + `34/E2` (`seam ide --lsp` zero-parsing overlay LSP for `codeLens`, `27/K6` overlap `diagnostics`, and `executeCommand`), giving Neovim, Helix, Zed, and Emacs instant support in 100% Rust, with `34/E3` emitting the thin VS Code `.vsix` launcher in M8.

---

### 2.2 Objections against `astra`

1. **+179 new packages (+198 with `#71` = 663 packages, 1,356 author-days, ~530 five-day workdays = >2.1 YEARS in `astra`'s own table, lines 691–710) duplicates existing areas with parallel bureaucracies.**
   - *What breaks:* `astra` creates **99 new packages across four new areas alone** (`Area 33` 30 pkgs, `Area 34` 18 pkgs, `Area 35` 26 pkgs, `Area 36` 25 pkgs), ballooning M2 to **103 packages** and M4 to **124 packages**. Specifically:
     - **`Area 33 · Missions` (`33/M1`–`M30`, 30 packages, 65 days)** builds a second formal obligation/scope-adoption/invalidation/successor-run state machine on top of `18` (workflows, `T9`–`T11, T18`–`T21`), `31` (ungated boards), `27/K4` (blind review), and `30/H17`–`H20` (speculation) — directly fighting `00-vision.md` and `05` Decisions 8–12 ("boards have no gates or mandatory stages"). Everything `Area 33` *actually* buys is delivered in **4 packages**: `18/T22` (base-pinned `ProofReceipt`), `27/K4 Δ` (input-sealed blind review), `31/S3` (authorized dual-verdict & PR publisher), and `18/T27` (multi-branch integration check). Cut the other 26 packages of `Area 33`.
     - **`Area 34 · Context and project memory` (`34/C1`–`C18`, 18 packages, 37 days)** builds a parallel memory-proposal governance and derivative-summary revocation DAG (`C6`–`C18`) beside Area `31`'s pinned board decisions + `31/A6` work card + `30/H33` history purge. Keep `34/C1`–`C3` (single request compiler + `/context` explainability inside `14/A6`–`A7 Δ`) and `34/C5` (recipient-filtered fork inside `18/T15d` / `27/K3`); cut the remaining 15 packages of `Area 34`.
     - **Micro-package inflation across `35`, `36`, and `16`:** `astra` splits `seam init` into **4 packages** (`16/C16, C17, C18, 33/M16` = 8 days, 12 reviews), splits the byte scrubber into **6 packages** (`35/S9, S9a, S10, S11, S15, S16`), splits client `secret_use` cards into **3 packages** (`35/S12, S18, S20`), and adds **25 QA meta-packages** (`36/Q1`–`Q25`) that largely re-test existing area exit checks (`31/A10`, `32/A4`, `27/K11`, `21/S17`, `25/X7`). Consolidating Secrets into 7 packages (`33/SM1`–`SM7`) and Release/Ops/QA into 7 packages (`35/R1`–`R7`) preserves every real invariant while cutting **~138 packages (~415 LLM reviews)**.
2. **`astra`'s `35/S8` & `35/S12` ("status-only, no output channel, fixed binary with immutable dependencies", lines 69, 76, 254, 256, 750) breaks the #1 real-world use of project secrets: running `cargo test` / `pytest` and reading test failures!**
   - *What breaks:* `35/S8` and `35/S12` forbid project-controlled code/plugins and suppress command stdout/stderr (*"no raw output channel. Only the bounded status or independently read result is returned"*; *"The model chooses an allowed name and receives only a typed status"*). In real software development, `DATABASE_URL` and `STRIPE_TEST_KEY` exist so the agent can run `cargo test` or `pytest` (which compiles and executes mutable workspace code and `build.rs`) and **read the failing assertion traceback** when a test breaks! Returning only `exit 1` makes debugging impossible.
   - *What to do instead:* Use `carbon` `33/SM3`–`SM5`: prefer zero-process-exposure `HttpHeader` proxy injection (`33/SM5`) for external APIs/MCP; when a local test runner (`cargo test`, `pytest`) is explicitly granted `(secret, allowed_programs, allowed_hosts)` by a person (defaulting to `net: none`), return **`SecretScrubber`-filtered stdout/stderr** (`33/SM4`) so the agent can read stack traces and compiler errors while raw/encoded secret bytes are scrubbed, and state the binary-trust limit honestly on the approval card.
3. **`astra`'s `35/S19` ("No value replication" across the mesh, lines 78 & 265) breaks ephemeral remote and SSH-bootstrapped test workers.**
   - *What breaks:* Under `35/S19`, if an operator on `laptop` bootstraps a fresh SSH box `devbox` (`21/S7`) or spawns a remote test worker on `rowan` (`18/T15a`), that worker cannot run secret-needing tests unless the operator manually provisions a duplicate secret vault on every worker host first.
   - *What to do instead:* Keep local-only custody as the default (`outward_nodes: []`), AND support explicit human-approved **`33/SM6` lease-bound AEAD envelopes** sealed to the remote `DeviceKind::Node` key, held exclusively in remote `mlock`ed RAM for one `(attempt_id, epoch, ttl)` and zeroized on child exit or revocation (as both `carbon` `33/SM6` and `glm` `17/K5` specify).
4. **Ghost `#71` dependencies (`20/N1a, N2a, N5a` in M2 vs `20/N1, N2, N5` in M5a/M5b) and missing v1 surface joins.**
   - *What breaks:* `astra` relies on 18 undefined rows from conflicting branch `origin/plans/needs-check` (`3222dbd`) without defining them in §4; splits `20/N1, N2, N5` (only 7 days total!) into shadow twins `N1a, N2a, N5a` in M2 (`lines 545–548`) and `N1, N2, N5` in M5a/M5b (`lines 609–615`); leaves **`32/A7` (multi-file diagram artifacts)** unscheduled (`line 520`) despite the owner's sample `index.html` using relative images; and misses **Android MCP form/URL elicitation (`28/R13`)**, **Android zero-WebView `seam-preview` open (`28/R12`)**, and **`@url` web-fetch (`16/C12`)**.
   - *What to do instead:* Move `20/N1, N2, N5` whole to M2b (no shadow twins), write out the 3 kept `#71` splits (`11/S12a`, `10/P8a`, `27/K8a`) explicitly in §5, schedule `32/A7` in M3a/M6, and include `28/R13`, `28/R12 Δ`, and `16/C12 Δ`.

---

## 3. The same thing proposed twice or three times

| Capability | Proposed as | One canonical form to merge |
|---|---|---|
| **Built-in local project secrets manager** | `carbon`: `33/SM1`–`SM7` (7 pkgs, 19d) · `glm`: `17/K1`–`K6` (6 pkgs, 14d) · `astra`: `35/S1`–`S23` + `S6a,S6b,S9a,S15a,S19a` (26 pkgs, 55d) | **Area `33` (`33/SM1`–`SM7`, 7 pkgs, 20d)**: `carbon`'s 7-package architecture (`SM1`–`SM4` all in **M2a**, `SM5` proxy/MCP/guest `seam_secret_exec` in M4, `SM6` RAM-only mesh envelopes in M5b, `SM7` rotation/panels in M6) + `astra`'s `(dev, ino)` alias checks, `.git/objects` historical-secret scan, and stateful split-chunk scrubber window. |
| **Runner-minted verification receipts** | `carbon`: `18/T22` (M3a, 2.5d) · `glm`: `18/T10a` (M4, 3d) · `astra`: `14/A13` + `02/B10` + `33/M3`–`M5` (5 pkgs, 12d) | **`18/T22` (M2b, 3d)**: `carbon`'s runner-only `ProofReceipt` (`Pass \| Fail \| Skipped \| TimedOut \| Unknown`), placed in **M2b** (solving `glm`'s M2/M3a->M4 inversion), adding `glm`'s disposition class (`host_blocker \| source \| harness`) & `31/S1a` GitHub check mapping and `astra`'s `33/M3` deep script/fixture hash. |
| **Input-sealed blind review & brokered PR/verdict publishing** | `carbon`: `27/K4 Δ` + `31/S3` · `glm`: `27/K4 Δ` + `27/K14` · `astra`: `33/M6` + `33/M17` + `33/M18` | **`27/K4 Δ` (M3a)** (neutral node-built review brief, zero coordinator prose, `06` family eligibility, `18/T22` receipt required) + **`31/S3` (M4, 2.5d)** (brokered Git push, draft PR sync, and atomic dual-verdict PR publishing without ambient `GITHUB_TOKEN`). |
| **Cross-node worktree claim & cross-node review bundle** | `carbon`: `31/B10` (M5b, 2.5d) · `glm`: `31/B4 Δ` + `27/K14` (M5, 2d) · `astra`: `33/M21` + `33/M22` (M5, 5d) | **`31/B10` (M5b, 2.5d)**: two-phase home-claim + remote `18/W1b` lease with attempt fencing (`astra` `M21`) and automatic `27/K10` Git bundle transfer + remote review checkout/reap (`glm` `27/K14`). |
| **Ticket stale-proof & split/superseded tracking** | `carbon`: `31/A1 Δ` · `glm`: `31/A11` + `31/A2 Δ` · `astra`: `33/M7` + `33/M12` | **`31/A1 Δ` + `31/A2 Δ` (M3a)**: `proof_receipts`, `verified_at_rule_rev`, non-destructive `stale_proof` badge, `task_update {reverify}`, `superseded` ticket link, and one-call lead `todo`->ticket promotion in M3a. |
| **Data-only project setup (`seam init` / `/init`)** | `carbon`: `16/C14` (M3a, 2.5d) · `glm`: `16/C14` (M4, 2d) · `astra`: `16/C16`–`C18` + `33/M16` (4 pkgs, 8d) | **`16/C14` (M3a, 2.5d)**: single package in M3a (when `/init` and `31/A1` exist) with read-only preview, precondition check (`astra` `C17`), `.seam/config.toml`, `33/SM2` `.env` import offer, idempotent board + `glm`'s `finish` bar, and baseline `18/T22` receipt. |
| **Doom-loop breaker, compaction state & `/context`** | `carbon`: `14/A13` + `14/A7 Δ` · `astra`: `14/A19` + `34/C1`–`C4` · `glm`: `18/T10 Δ` | **`14/A13` (M2a, 2.5d)** (turn-level unchanged-error/paraphrase breaker, ignoring quiet builds/waits per `astra` `A19`) + **`14/A6 Δ` & `14/A7 Δ` (M2a)** (shared request compiler, `WorkingSetHeader`, `/context` explainability) + **`18/T10 Δ` (M4)** (3-cycle step rework cap + `next` card). |
| **Freshness-checked & atomic multi-file editing** | `carbon`: `14/A4a Δ` · `astra`: `14/A14` + `14/A15` | **`14/A4a Δ` (M2a, 3d)**: build preimage freshness, normalized match diagnostics, and atomic multi-file patch once in `14/A4a` rather than rewriting it two packages later. |
| **M0 repo table, DAG check, anti-hollow & merge-train** | `carbon`: `02/B2`–`B5` + `18/T23` · `glm`: `02/S3` + `xtask rebase` · `astra`: `02/B2`–`B11` + `36/Q1` | **`02/B2`–`B6` (5 pkgs, M0, 9.5d)**: `B2` (`#34` O3 scanner), `B3` (`#36, #44, #45` refs & tool pins), `B4` (`#38` overview + `check-plan` DAG/inversion gate), `B5` (`#42` static musl + `check-hollow` target/stub gate), `B6` (`review-pack` + dependency-ordered `merge-train`). |
| **Editor bridge & Release/QA operations** | `carbon`: `34/E1`–`E3`, `35/R1`–`R6`, `03/X8` · `glm`: `33/E0`–`E2`, `02/R1,R2,B2`, `11/S8a`, `14/A13`, `17/F12`, `03/X8` · `astra`: `13/T18`, `36/Q1`–`Q25` | **Area `34` (`34/E1`–`E3`, 6.5d)** (pure-Rust `seam ide` JSON-RPC + `--lsp` overlay wired to `26/U1`, dirty-range guard from `astra` `T18`, `.vsix` in M8) + **Area `35` (`35/R1`–`R7`, 18d)** + **`03/X8` (3d)** using `glm`'s earlier M1/M2b/M4/M5a timings and `astra`'s M3a 50-agent soak (`35/R7`). |

---

## 4. The big differences

### 4.1 Why `41 new / 508 total` is the right size (and why `24` is slightly under and `179` will sink the project)

- **`astra`'s 179 new packages (663 total, ~530 working days)** grows the plan by 42% without a budget check. About 10 packages' worth of `astra`'s additions are essential engineering catches (M0 merged-store bugs `#52/#55/#83/#84`, `11/S12a` M1 restart split, `.git/objects` + inode-alias secret guards, `18/T27` integration staging, `20/N18` cross-node pane/attention fencing, `35/R7` 50-agent soak). The other ~165 rows duplicate existing areas (`Area 33` Missions over `18`+`31`, `Area 34` Memory lineage over `31/A6`+`30/H33`) and shard single features into 4–26 micro-PRs, multiplying review queue wait 3x.
- **`glm`'s 24 new packages** has the right discipline on size and milestone realism (`M2a`/`M2b` split, M1 `bench-gate`, M2 `support-bundle`, M5a first tag + `10/P9`), **but leaves real gaps open**: unclosed M0 repo/store issues (`#34, #36, #38, #42, #45, #52`–`#84`), unfixed `#65` dependency inversions, an unsafe guest/M2 secrets split (`17/K6` leaks to vendor clouds; `17/K3` delays scrubbing to M3a), no brokered GitHub PR credentials (`31/S3`), no cross-node rate-limit gossip (`15/L26`), and no phone MCP elicitation / artifact browser preview (`28/R13`, `28/R12`).
- **`41 new packages` (`508` total; `483` through M7 v1.0, `24` in M8, `1` unscheduled `32/A6`)** closes every open GitHub issue, every `#65` cycle/inversion, every cross-machine seam, and every safety hole while adding less than 9% to the baseline package count.

### 4.2 Positions on the five contested decisions

1. **What "complete" is and at which milestone it ends:**
   - **Version 1 Complete ends at M7** (all three proposals agree on M7 as the v1 ship line, honoring `05` O12). Where `glm` cuts M8 from the plan text and `astra` folds M8 into a 663-row marathon, the clean rule is two named bars in `04`: **v1.0 Complete (M7)** — signed Linux static node, built-in Rust SSH, NAT-traversing mesh, native + guest teams, project secrets, MCP both ways, Windows Desktop over WSL2/mesh, Android phone, editor bridge `34/E1`–`E2`, installer/self-update, live-model evals, and stranger cold-start sign-off (`35/R6`) — followed by **M8 (Post-v1 Platform Complete)** holding the native Windows node (`24/W1`–`W10`), timeline/search (`23/V10`–`V11`), CoW (`30/H32`), rooms (`27/K12`), and VS Code `.vsix` (`34/E3`).
2. **Whether device identity and pairing move forward to M2, and what that costs the critical path:**
   - **Move `20/N1`, `20/N2`, `20/N5`, and `10/P5a` whole to M2b** (`carbon` + `glm`), rejecting `astra`'s split into shadow twins (`N1a/N2a/N5a` in M2 + `N1/N2/N5` in M5).
   - **Cost to the critical path: 0 days.** `20/N1 -> N2 -> N5 -> 10/P5a` (9 author-days) depends *only* on M0 (`11/S1, S2a`, `10/P5`). It runs on the Network track in M2 alongside the Safety/Agent critical path (`17/F2`–`F7` -> `33/SM1`–`SM4` -> `14/A4a`–`A5`), unblocks real M2b WSL desktop pairing (`22/D5`) and M4 phone pairing (`28/R1`), and *removes* 9 days from M5.
3. **Where the secrets manager lives, and what its first milestone must hold:**
   - **Where:** **Dedicated Area `33 · Project secrets` (`33/SM1`–`SM7`)**, owned by the Safety track (`11/S7` stays strictly node-internal LLM/OAuth/device keys; `17` stays confinement, command policy, broker, and approvals). A 9-crate subsystem with its own CLI (`seam secret`), committable manifest (`.seam/secrets.toml`), MCP guest broker, and mesh lease protocol deserves its own 7-row area table rather than bloating `17-safety.md` or fragmenting into `astra`'s 26-row Area 35.
   - **First milestone (M2a) must hold all four local pillars (`33/SM1`–`SM4`):** disjoint encrypted vault, inode-aware `.env*` deny-in-all-modes + `import-dotenv` + `/dev/null` mount-mask + `.git/objects` check, `SecretGrant` (`allowed_programs`, `allowed_hosts`, `net: none` default) + `execve`/`memfd` injection stripped from `14/A5` shell carry-over, and **live 6-boundary streaming `SecretScrubber`** — all active *before* `14/A10` or `14/A11` touches a real repository or live LLM.
4. **Which additions are version 1 (M0–M7) and which are after (M8):**
   - **Version 1 (M0–M7):** `02/B2`–`B6`, `11/S12a, S14`, `24/W0a`, `33/SM1`–`SM7` (secrets), `18/T22` (`ProofReceipt`), `14/A13` (doom-loop breaker), `15/L5a, L26`, `26/U17`, `16/C14` (`seam init`), `17/F11b`, `18/T27` (integration staging), `28/R13` (phone MCP elicitation), `31/S3` (brokered GitHub PRs), `10/P8a`, `18/T15d` (cross-node fork), `20/N18` (mixed-node routing/attention), `31/B10` (cross-node claim/bundle), `27/K8a`, `32/A7` (folder diagram artifacts), `34/E1`–`E2` (pure-Rust editor bridge & overlay LSP), `35/R1`–`R7` (release, installer/self-update, support bundle, bench-gate, live evals, clean-room sign-off, 50-agent soak), and `03/X8`.
   - **After Version 1 (M8):** `24/W1`–`W10` (Windows node), `34/E3` (VS Code `.vsix` bundle), `23/V10`–`V11`, `27/K12`, `28/R11a`, `18/T16`, `30/H12, H14, H30a, H30b, H32`, `15/L21`, `19/G17`. (`32/A6` omitted under N29 = No; `astra`'s `14/A20` code-mode, `34/C17` vector benchmark, and `11/S22`–`S23` encrypted journal deferred past M8.)
5. **The throughput change — what in `06` changes, what never does:**
   - **Never changes:** Green local + CI checks (including static `musl` and `check-hollow`) before review; **two parallel blind reviews from non-author families** (GLM + GPT, strict Gemini stand-in rule) running tests in fresh checkouts from **input-sealed neutral briefs**; every finding closed by code + pass/fail regression fixture (`glm`), disproving test, or written lead ruling; **one-PR-per-sitting final review** (rejecting `glm`'s 5–8 PR prompt batching); non-author lead squash-merge outside running agent checkouts.
   - **Changes:** (1) **Dependency-ordered automated merge-train (`02/B6`)** rebasing, checking, and merging approved PRs in an isolated merge worktree within minutes; (2) **Zero-wait automated blind-review dispatch (`02/B6` -> `31/S2`)** on green CI; (3) **Authoring-time coalescing of 2–3 adjacent sub-packages in the same crate (`<= 3 days` combined, every row's `"Done when"` preserved)**, cutting ~502 unmerged rows to ~345 PRs without diluting Opus's per-PR focus; (4) **Owner-designated second final-review family (`Fable` beside `Opus`, `glm` Q1)** on non-safety/non-contract tracks so final review is two parallel ports instead of one; (5) **Nightly heavy suites (`fuzz`, browser matrix, 50-agent soak) off per-PR lock** with red-nightly track-stop rule (`glm`) + **track WIP cap of 2 green waiting PRs** (`astra`) + **3rd Linux build host** (`sccache` + `02/B1`).

---

## 5. My merged list

**100 rows total: 41 new packages (`+`) and 59 changed existing packages (`Δ`)**, bringing the 467-package baseline ledger to **508 packages** (`483` through M7 v1.0 Complete, `24` in M8, `1` unscheduled `32/A6`; all 116 `~` packages placed as in `carbon` §5.1 with `11/S12a` keeping `11/S13` in M1 and `10/P9` moved to M5a). Rows marked **`[CUT-FIRST]`** (5 new packages, 11 days) are the first to defer to M8 if v1 must shrink.

### 5.1 Merged new packages (`41`)

| ID | One-line scope | Milestone | Days | Whose |
|---|---|---|---|---|
| `02/B2` | Dependency C/C++ build-script scanner in `xtask` and O3 pure-Rust survey record (`#34`) | M0 | 1.5 | `carbon` + `astra` |
| `02/B3` | `xtask refs` (`#36`) and pinned cargo-tool ownership & clean-home repair check (`#44`, `#45`) | M0 | 2 | `carbon` + `astra` |
| `02/B4` | `xtask overview` (`#38`) and `xtask check-plan` uniform table, DAG cycle & milestone-inversion gate | M0 | 2 | `carbon` + `astra` + `glm` |
| `02/B5` | Static `musl` CI target (`#42`) and `xtask check-hollow` target/test-inventory & anti-stub gate | M0 | 2 | `carbon` + `astra` |
| `02/B6` | Pre-M4 `xtask review-pack` (neutral brief) and dependency-ordered isolated `xtask merge-train` | M0 | 2 | `carbon` + `glm` + `astra` |
| `03/X8` | Stranger handbook: Quickstart, `tmux`/guest migration, Secrets boundary, Contributor (`31/S2`) & Support guides | M6 | 3 | `carbon` + `glm` |
| `10/P8a` | Direct QUIC stream binding for pane and agent subscriptions between static peers | M5a | 2 | `astra` (`#71`) |
| `11/S12a` | Planned holder screen-offset save & clean handoff so `11/S13` (`seam node restart`) ships in M1 | M1 | 2 | `astra` (`#71`) |
| `11/S14` | Pre-G1 store hardening: `#52` file ops to `seam-sys`, `#55` queue bound, `#83` `CommitResult`, `#84` raw payload | M0 | 3 | `astra` (consolidated) |
| `14/A13` | Turn-level futile-retry / paraphrase doom-loop breaker (quiet-wait safe) & post-compaction working-set check | M2a | 2.5 | `carbon` + `astra` |
| `15/L5a` | Bind `15/L5` scheduler reservation trait to `17/F9` subtree budget ledger across cancellations & restarts | M2b | 1.5 | `astra` (`#71` + `15/L27`) |
| `15/L26` | Per-route provider health circuit breaker, capability-checked fallback, and mesh `Retry-After` cooldown gossip | M5b | 2.5 | `carbon` + `astra` |
| `16/C14` | `seam init` / `/init` data-only bootstrap: preview, `.seam/config.toml`, `.env` import offer, board + `finish`, baseline receipt | M3a | 2.5 | all three |
| `17/F11b` | Second cross-family adversarial safety review (with planted escape) covering `17/F8`, `33/SM5`, `29`, and `19` | M4 | 2.5 | `carbon` + `astra` + `glm` |
| `18/T15d` | Cross-node thread fork (`spawn --fork THREAD@ITEM --on node`) with recipient-grant-filtered prefix over `27/K10` | M5b | 2 | `glm` + `astra` |
| `18/T22` | Runner-minted `ProofReceipt` (`Pass\|Fail\|Skipped\|TimedOut\|Unknown`, class, deep script/fixture/tree digest) | M2b | 3 | all three |
| `18/T27` | **`[CUT-FIRST]`** Multi-branch integration staging checkout & combined `ProofReceipt` before batch completion | M4 | 2 | `astra` |
| `20/N18` | Remote object address routing, path-switch principal recheck, mixed-node panes & partition-fenced `"needs you"` | M5b | 3 | `astra` (consolidated) |
| `24/W0a` | Portability follow-ups: `#77` Unix-byte / Windows-wide path at journal boundary, `#78` host-tool confinement | M0 | 1.5 | `astra` (consolidated) |
| `26/U17` | `seam completions` and `--json` contract enforced across all non-interactive CLI commands by `03/X2` | M2b | 1.5 | `glm` + `astra` |
| `27/K8a` | Desktop attachment chips, previews, actions, and drag-and-drop-to-send (split from M3a `27/K8`) | M6 | 1.5 | `astra` (`#71`) |
| `28/R13` | Phone MCP form & URL elicitation (`29/MC9`) and `33/SM3` `secret_use` approval cards with foreground recheck | M4 | 2 | `carbon` + `astra` |
| `31/B10` | Cross-node `task_claim {worktree: auto}` fenced lease handshake and cross-node `review` Git-bundle checkout/reap | M5b | 2.5 | all three |
| `31/S3` | Node-brokered Git push, draft PR sync, and atomic dual-verdict PR publishing without ambient `GITHUB_TOKEN` | M4 | 2.5 | `carbon` + `astra` |
| `33/SM1` | Encrypted per-project secret vault disjoint from `11/S7`, keyring / Argon2id `mlock`ed unlock, metadata-only journal | M2a | 3 | `carbon` + `astra` |
| `33/SM2` | Inode-aware sensitive-path/content detector, `.env*` deny + `import-dotenv`, `.git/objects` check, `/dev/null` mount-mask | M2a | 3 | all three |
| `33/SM3` | `SecretGrant` (`allowed_programs`, `allowed_hosts`, `net: none` default), client approvals, `execve`/`memfd` injection, env-carry strip | M2a | 3 | all three |
| `33/SM4` | Stateful split-chunk streaming `SecretScrubber` across all 6 output/recording/wire/blob/undo/artifact boundaries + canary test | M2a | 3 | all three |
| `33/SM5` | Outbound `17/F8` & MCP HTTP `$SEAM_SECRET` header injection, stdio MCP grants, and guest `seam_secret_exec` broker | M4 | 3 | `carbon` + `astra` |
| `33/SM6` | Lease-bound RAM-only cross-node mesh secret envelopes (`outward_nodes` policy, zeroized on exit/revocation) | M5b | 2.5 | `carbon` + `glm` |
| `33/SM7` | Secret rotation, active-lease invalidation, `/secrets` TUI & desktop panels, and honest boundary-copy checks | M6 | 2.5 | `carbon` + `astra` |
| `34/E1` | **`[CUT-FIRST]`** `seam ide` pure-Rust stdio JSON-RPC bridge (`26/U1` actions, dirty-guarded range mentions, inbox, undo) | M6 | 2.5 | all three |
| `34/E2` | **`[CUT-FIRST]`** `seam ide --lsp` zero-parsing overlay LSP (`codeLens`, `27/K6` overlap `diagnostics`, `executeCommand`) | M6 | 2 | `carbon` |
| `34/E3` | **`[CUT-FIRST]`** Declarative VS Code / VSCodium `.vsix` wrapper emitter (`cargo xtask dist-ide`) | M8 | 2 | `carbon` + `glm` |
| `35/R1` | Reproducible release builder, offline Ed25519 signing (O10), SBOM, first tag at M5a, and `10/P9` + `state/` migration gate | M5a | 2.5 | all three |
| `35/R2` | Linux & WSL packaging (`.tar.zst`, `.deb`, `.rpm`) and atomic holder-preserving `seam self-update` with rollback | M6 | 2.5 | all three |
| `35/R3` | `seam support-bundle` / `seam doctor --bundle` redacted diagnostic archive wired through `33/SM4` scrubber | M2b | 2 | all three |
| `35/R4` | `cargo xtask bench-gate` pure-Rust continuous performance & idle-wakeup regression comparison on pinned host | M1 | 2 | all three |
| `35/R5` | `cargo xtask eval-live` growing 30-task 7-role real-model evaluation suite scored by `18/T22` `ProofReceipt`s | M4 | 3 | all three |
| `35/R6` | v1.0 Clean-room threat review, revocation/key-loss drill, external-audit closure, and stranger cold-start sign-off | M7 | 3 | all three |
| `35/R7` | **`[CUT-FIRST]`** Multi-hour 50-agent team soak, kill/reconnect fault run, and memory/fd-leak gate | M3a | 2.5 | `astra` (`36/Q8`) |

### 5.2 Merged changed packages (`59`)

| ID | One-line change | Milestone | Days | Whose |
|---|---|---|---|---|
| `03/X2` | Enforce callable registration match, verb+error descriptions, and `--json`/interactive command check | M0 | 2 | `glm` + `astra` |
| `10/P5a` | Move to M2b alongside `20/N1, N2, N5` for WSL desktop (`22/D5`) and Android (`28/R1`) mutual TLS | M2b | 2 | `carbon` + `glm` |
| `10/P8` | Scope to M5b relay & routed-delegation stream binding on top of M5a `10/P8a` | M5b | 2 | `astra` + `carbon` |
| `10/P9` | Start n-1 wire compatibility suite in CI at M5a from first tagged release (`35/R1`) through M7 | M5a | 2 | `glm` |
| `11/S1` | Fold in `#54` node display-name collision and host-rename local ownership preservation | M0 | 2 | `astra` |
| `11/S7` | Enforce strict namespace wall so project secret handles (`33/SM1`) never address node/LLM/mesh keys | M1 | 2.5 | `astra` + `carbon` |
| `11/S8` | Require `seam doctor` to succeed on a fresh home with zero provider credentials and no running node | M1 | 2 | `glm` + `astra` |
| `11/S13` | Keep in M1 by depending on `11/S12a` planned handoff instead of M2 `11/S12` crash take-back | M1 | 2 | `astra` |
| `12/M4` | Fold in `#72` scrollback history byte ceiling alongside line limit | M1 | 2.5 | `astra` |
| `12/M7` | Fold in `#79` non-UTF8 and portable working-directory validation | M1 | 3 | `astra` |
| `12/M9` | Remove upward `13/T4` `Needs` edge so `seam-mux` size lease has no `seam-tui` dependency | M1 | 2 | `carbon` |
| `12/M11` | Record O4 shell marks-vs-guessing measurement in `docs/decisions/` | M1 | 2.5 | `glm` |
| `12/M14` | Add 1-wrong-cell negative control so `tmux` differential harness proves it catches mismatches | M1 | 2.5 | `glm` |
| `13/T8` | Remove M4 `18/T12` `Needs` edge; consume `26/U1` action registry directly in M1 | M1 | 2 | all three |
| `13/T9` | Remove `26/U9` cycle edge and drive snapshot fixture from `10/P7` stream with dropped-event negative control | M2b | 3 | `carbon` + `glm` |
| `14/A4a` | Add read-before-edit freshness, normalized match diagnostics, atomic multi-file patch, and `33/SM2` path refusal | M2a | 3 | `carbon` + `astra` |
| `14/A5` | Forward `use_secrets` to `33/SM3`, strip secrets from shell env carry-over, and scrub output via `33/SM4` | M2a | 3 | `carbon` + `astra` |
| `14/A6` | Use one shared request compiler across streaming, turn, and `seam exec` with typed origin/reader groups | M2a | 2.5 | `astra` |
| `14/A7` | Preserve deterministic `WorkingSetHeader` across compaction and expose `/context` omission reasons | M2a | 3 | `carbon` + `astra` |
| `14/A11` | Commit task corpus and emit `18/T22` `ProofReceipt`s across two live model families | M2b | 2.5 | `glm` + `astra` |
| `15/L3` | Run `33/SM4` `SecretScrubber` defense-in-depth hook on outbound HTTP request payloads | M2a | 2.5 | `carbon` + `astra` |
| `15/L4` | Keep reserved budget upper bound charged when stream drops after acceptance with missing usage | M2a | 2 | `astra` |
| `15/L5` | Decouple from `17/F9` via `15/L5a` and add single outage probe per endpoint/account with ageing | M2a | 2.5 | `astra` |
| `15/L6` | Cross-check recorded Anthropic replay through `15/L12` independent decoder path | M2a | 2.5 | `glm` |
| `15/L7` | Cross-check recorded OpenAI Responses replay through `15/L12` independent decoder path | M2a | 2.5 | `glm` |
| `15/L8` | Cross-check recorded OpenAI Chat replay through `15/L12` independent decoder path | M2a | 2.5 | `glm` |
| `16/C1` | Enforce non-widening project config ceiling (cannot widen user rules/hosts or auto-grant secrets) | M2a | 2.5 | all three |
| `16/C12` | Set milestone to M4; add `17/F8`-gated `web-fetch` (`@url`) plus `review-changes`/`maintain` data workflows | M4 | 3 | `carbon` + `glm` |
| `17/F2` | Add secret-dump/exfiltration shell classifiers and reconcile `#74` safety rule fixtures | M2a | 2.5 | `carbon` + `astra` |
| `17/F5` | Enforce transport-derived principal authority (reject MCP/guest human spoofing) and post-hook hash recheck | M2a | 2.5 | `astra` |
| `17/F6` | Add Ubuntu 24.04 AppArmor detection/profile (`#41`), active escape-attempt assertions, and `/dev/null` `.env*` mask | M2a | 3.5 | `carbon` + `astra` |
| `17/F11` | Scope to M2 Gate G3 (`F1`–`F7` + `33/SM1`–`SM4`) and require catching a planted escape in a fixture build | M2b | 2.5 | `carbon` + `glm` |
| `18/T3` | Record host load sample and capability fit as a placement receipt on `spawn` | M3a | 2.5 | `glm` |
| `18/T10` | Add 3-return rework cap (`"needs you"` escalation), typed `next` action card, and `18/T22` `Pass` gate | M4 | 3 | `carbon` + `glm` |
| `18/T11` | Set milestone to M4; wire `27/K4` input-sealed review, `18/T22` `ProofReceipt`, and `31/S3` brokered Git push | M4 | 3 | `carbon` |
| `18/T12` | Verify parity manifest count against `tmc-today.md` §3 and exercise real dispatch per frontend | M4 | 2.5 | `glm` + `astra` |
| `18/W1b` | Require real Git status/fsck checks and add optional `.git`-less isolated snapshot mode for sensitive repos | M3a | 3 | `astra` |
| `19/G3` | Reconcile `19` & `29` seat/version tables (`#50`) and byte-compare against checked-in 0.2.0 manifests | M4 | 2.5 | `astra` + `glm` |
| `20/N1` | Move whole from `~M5` to M2b (device identity, protected keys, home lock) | M2b | 2 | `carbon` + `glm` |
| `20/N2` | Move whole from `~M5` to M2b (single authority, signed membership, static peers, grants, expiry) | M2b | 2.5 | `carbon` + `glm` |
| `20/N5` | Move whole from `~M5` to M2b (PAKE pair/join code, three-word confirmation, Windows desktop enrollment) | M2b | 2.5 | `carbon` + `glm` |
| `22/D6` | Test desktop views against a real in-process `seam-node` (never a mock server) and show Cargo slot queue | M6 | 3 | `glm` + `astra` |
| `23/V4` | Show per-node Cargo build-slot holders/waiters and `waiting_input` threads, checked against store facts | M3a | 2.5 | `glm` + `astra` |
| `26/U1` | Remove M2 `16/C7` `Needs` edge so compiled-in `ActionRegistry` ships cleanly in M1 | M1 | 2 | `carbon` + `astra` |
| `26/U4a` | Move pane-title/tab drag drop-zones from M1 to M3a alongside `26/U11` automatic layout | M3a | 1.5 | `carbon` + `astra` |
| `26/U8` | Remove M3a `18/T4` `Needs` edge via pluggable `MentionResolver` trait in M2b | M2b | 2.5 | `carbon` + `astra` |
| `27/K1a` | Gate attachment admission through `33/SM2` sensitive-file detector and `33/SM4` scrubber | M3a | 2 | all three |
| `27/K4` | Seal neutral review inputs (strip coordinator free text), enforce `06` family rules, require `18/T22` receipt | M3a | 3 | all three |
| `28/R2` | Drive phone overview/views (`R2`–`R5`) against a real in-process `seam-node` rather than mock fixtures | M4 | 2 | `glm` |
| `28/R11` | Set closed-app push route milestone cleanly to M5b | M5b | 2.5 | all three |
| `28/R11b` | Set app-side push wake milestone to M5b and block stale/revoked-device push disclosure | M5b | 2 | `carbon` + `astra` |
| `28/R12` | Add zero-WebView Android loopback `seam-preview` + `Intent.ACTION_VIEW` system-browser launch | M4 | 2 | `carbon` |
| `30/H2` | Exclude `33/SM2` sensitive files and scrub before/after undo images through `33/SM4` | M3b | 2.5 | all three |
| `31/A1` | Add `proof_receipts`, `verified_at_rule_rev`, `stale_proof` badge, `reverify`, and `superseded` ticket link | M3a | 3 | `carbon` + `glm` |
| `31/A2` | Add one-call lead `todo`-line to board ticket promotion and live title projection | M3a | 2 | `glm` |
| `31/B6` | Include `31/A6` 400-token work card and `27/K6` edit-overlap warnings in guest MCP `seam_task_claim`/`read` | M4 | 2 | `carbon` |
| `31/S1a` | Map GitHub check runs onto `18/T22` `ProofReceipt` records | M4 | 2 | `glm` |
| `31/S2` | Require `18/T22` `Pass`, `27/K4` sealed inputs, `31/S3` brokered PRs, `18/W2c` merge proof, and isolated merge worktree | M4 | 3 | all three |
| `32/A1a` | Reject and audit `artifact_publish` / `update` payloads matching `33/SM2` or `33/SM4` project secrets | M3a | 3 | all three |

---

## 6. Still open

Decisions only the lead or the owner can rule on, with my recommendation:

1. **Lead ruling — PR granularity vs final-review batching (`06`):**
   - **Recommend:** Coalesce 2–3 adjacent sub-packages of the same crate (`<= 3 days` total, every row's `"Done when"` test kept) at authoring time + ask the owner to authorize `Fable` as a second final-review family on non-safety/non-contract tracks (`glm` Q1); **reject** `glm`'s 5–8 PRs-per-Opus-sitting batching.
2. **Lead ruling — How `#71` (`#65`) lands on `main`:**
   - **Recommend:** Do not import `#71`'s 19 split IDs wholesale (several are shadow twins like `20/N1a,N2a,N5a` made unnecessary by moving `20/N1,N2,N5` whole to M2b). Apply the merged table above directly onto `main` (`a951109`) with only the 3 clean splits (`11/S12a`, `10/P8a`, `27/K8a`) and validate with `02/B4` (`xtask check-plan`).
3. **Lead ruling — `32/A7` (multi-file folder artifacts with relative images):**
   - **Recommend:** Schedule `32/A7` in **M3a** (`glm`) or **M6** (`carbon`) — I accept `glm`'s **M3a** placement since `32/A3b` and `32/A3d` are both M3a and the owner's sample `index.html` uses relative images; do not leave it unscheduled (`astra`).
4. **Owner decision — Secret-bearing local test commands (`33/SM3` vs `astra` `35/S8`):**
   - **Recommend:** Allow person-approved `(secret, allowed_programs, allowed_hosts)` runs (defaulting to `net: none`) to return **`SecretScrubber`-filtered stdout/stderr** (`33/SM3`–`SM4`) so agents can debug `cargo test` / `pytest` failures, rather than `astra`'s status-only / immutable-binary restriction.
5. **Owner decision — Paid external security audit (`glm` `17/F12` Q2) and third Linux build machine (`carbon` / `glm` Q6):**
   - **Recommend:** Add one 16–32 core Linux build host by M2; run cross-family clean-room threat review (`35/R6`) for owner/private M5–M7 builds and commission an external human audit before public multi-user distribution.
6. **Owner decision — Open gates `N6`–`N14`, `N29`, `O3`, `O10`:**
   - **Recommend:** `N9 = No` (drop `29/MC2c`), `N10 = No` (grant-gated only if needed), `N11 = External issuer only`, `N13 = Defer until 29/MC15d measures`, `N14 = On by default` (with `33/SM2` exclusion), `N29 = No` (omit `32/A6`), offline Ed25519 key for `O10` by M5a (`35/R1`).


---

## Second round

With calendar length removed as an objection ("years is fine", "no effort spared on complexity"), I re-evaluated all 101 rows of `astra`'s Areas `33`–`36` strictly on technical merit: what genuine capabilities my Round 1 consolidation lost, what still fails on merit (two state owners, duplicate checks, undebuggable test runs, or delaying M1/M2), my package-by-package ruling, and the ordering rules that keep M1 and M2a fast.

*(Round 1 cleanups also accepted from `glm`'s reply: keep Gate G2 `20/N0` in **M0–M1** on the parallel network track rather than M3b; split `#41` Ubuntu 24.04 AppArmor host report out of `17/F6` as `17/F12` [M2a, 2d] so `17/F6` stays `<= 3d`; restrict M2 scrubber `"Done when"` assertions to M2 surfaces while M3a/M3b packages test their own hooks; and keep `02/B5` banning crate-wide `#![allow(dead_code)]`/`unused_*` alongside orphan target checks.)*

To prevent ID collisions when keeping `astra`'s four areas, `astra`'s numbering **`33` (Missions), `34` (Context & Memory), `35` (Project Secrets), `36` (Qualification & Release)** stands, and our pure-Rust Editor Bridge (`glm` + `carbon`) shifts cleanly to **`Area 37 · Editor bridge` (`37/E1`–`E3`)**.

---

### 1. Area `33 · Missions and evidence` (`33/M1`–`M30`, 30 rows)

#### What it buys that my consolidated form (`18/T22`, `27/K4 Δ`, `31/A1 Δ`, `31/S3`, `18/T27`) lost
- **Typed Friday-to-Monday outcome contracts & explicit scope adoption (`33/M1`, `M2`, `M7`, `M8`):** `18/T10` workflows are procedural step templates and `31/A1` boards are ungated ticket lists. Neither expresses an adopted outcome contract (non-goals, required integrated observations, spend/retry ceilings) where answering a clarifying `ask` cannot silently mutate the adopted goal (`M2`).
- **Proactive cross-object wait-graph deadlock detection (`33/M9`):** My `14/A13` and `18/T10 Δ` only caught *reactive* 3-strike loops after burning tokens; `M9` catches unreachable completion cycles spanning tickets, deferred checks, and approvals *before* dispatch.
- **Selective dependency invalidation & mid-run objective pivot (`33/M12`, `M13`, `M24`):** My `31/A1 Δ` (`verified_at_rule_rev`) invalidated globally when project config changed; `M12` tracks fine-grained fixture/producer/toolchain edges so changing one helper dirties only dependent proofs, and `M13` + `M24` preview affected work/cost and fence late results from a superseded objective when the operator pivots mid-run.
- **Chat-independent lead replacement & bounded standing authorizations (`33/M15`, `M27`, `M28`, `M29`):** If a lead agent stalls or corrupts 30 hours into an unattended run, `M15` + `M29` let a fresh lead take over under a new epoch from committed obligations alone *without* inheriting the old lead's personal human approvals. `M27` + `M28` bind standing authorizations to recurring/reactive diagnostic runs (`30/H21`–`H28`) that auto-revoke if inputs or external effects widen.
- **Speculative counterexample cross-pollination & failure-to-regression reduction (`33/M25`, `M26`):** `M25` takes a failing counterexample discovered against Candidate A in `30/H17` and replays it against Candidate B and the integration tree without leaking Candidate A's code draft. `M26` reduces a failed transition into a standalone sanitized offline regression fixture separating product bugs from harness bugs (my `support-bundle` only archived logs).
- **Cloud-handle late reconciliation & two-repo coordination (`33/M23`, `M30`):** Reconciles delayed/lost vendor cloud handles (`18/T17a,b`) against moved bases (`M23`) and partial merges across two repositories (`M30`).

#### What is still wrong with it, length aside
1. **State with two owners (`M3`–`M5` vs `18/T22`; `M10`–`M11` vs `18/T10`–`T11` & `31/B4`; `M21` vs `31/B10`):** If `33` owns a separate observation ledger, a separate step-recovery state machine, or a separate remote worktree claim table from `18` and `31`, Seam recreates split-brain state. There must be **one** `ProofReceipt` ledger (`18/T22`), **one** workflow attempt/recovery engine (`18/T10`–`T11`), and **one** remote claim+lease handshake (`31/B10`), which `33` composes over by ID and revision.
2. **Siloing universal safety fixes inside Mission-only packages (`M6`, `M16`, `M17`, `M18`):** Input-sealed blind review (`M6`) must live in `27/K4` so *ordinary* non-mission reviews cannot be coordinator-seeded; project baseline setup (`M16`) belongs in `16/C14` (`seam init`); and `06` review eligibility + atomic dual-verdict PR publishing (`M17`, `M18`) belong in `31/S2` + `31/S3` so Seam's own PR workflow has one owner.

#### Ruling by ID (`Area 33` taken as a 19-package area)
- `33/M1` — **Take as written** (M3a, 2d: mission outcome, obligation, non-goal & scope-revision types referencing `31/A1` & `18/T10`).
- `33/M2` — **Take as written** (M3a, 2d: explicit human scope-adoption approval distinct from `ask` answers).
- `33/M3`–`M5` — **Take merged into `18/T22` (M2b, 3d: shared `ProofReceipt` & deep input/script/fixture hash) + `33/M4` (M3a, 3d: isolated disposable-output postcondition runner)**; no second observation store.
- `33/M6` — **Take merged into `27/K4 Δ` (M3a)** so all blind reviews seal neutral inputs, not just missions.
- `33/M7` — **Take as written** (M3a, 2d: project mission proof/unmet obligations onto `31/A6` work card without gating plain boards).
- `33/M8` — **Take as written** (M4, 3d: compile adopted mission scope onto one `18/T10` workflow run with coverage & cost bounds).
- `33/M9` — **Take as written** (M4, 2d: cross-object wait-graph cycle and unreachability checker).
- `33/M10`–`M11` — **Take merged into `18/T10 Δ`, `18/T11 Δ`, and `33/M8`** (one step-decomposition and crash-recovery state machine).
- `33/M12` — **Take as written** (M4, 2d: selective input/fixture/output/toolchain dependency invalidation).
- `33/M13` — **Take as written** (M4, 2d: mid-run objective change via successor run with old-epoch fencing).
- `33/M14` — **Take merged with `18/T27` into `33/M14` (M4, 3d)**: multi-branch integration checkout + assembled-artifact proof & completion reducer.
- `33/M15` — **Take as written** (M4, 2d: conversation-free reconnect status, pending proof & authorized `next` actions).
- `33/M16` — **Take merged into `16/C14` (`seam init`, M3a)** so project setup has one command and owner.
- `33/M17`–`M18` — **Take merged into `31/S2 Δ` and `31/S3` (M4)** (`06` family/Gemini-stand-in rules and atomic dual-verdict PR publisher).
- `33/M19` — **Take as written** (M4, 2d: expose missions symmetrically through MCP tasks and outside guest leads).
- `33/M20` — **Take as written** (M4, 2d: Android mission card and revision-safe cross-client decision).
- `33/M21`–`M22` — **Take `M21` merged into `31/B10` (M5b, 3d: fenced remote claim + worktree lease + bundle) and take `33/M22` as written (M5b, 2d: remote proof import & mandatory local-rerun policy)**.
- `33/M23` — **Take as written** (M5c, 2d: late result and unknown-spend reconciliation for cloud/guest handles).
- `33/M24` — **Take as written** (M6, 2d: Windows desktop mission evidence, stop & successor-scope pivot controls).
- `33/M25` — **Take as written** (M7, 3d: cross-candidate counterexample replay across speculative branches without draft leaks).
- `33/M26` — **Take as written** (M7, 2d: offline failure-to-regression reducer separating product vs harness defects).
- `33/M27` — **Take as written** (M4, 2d: standing bounded authorization for recurring missions with auto-revoke on scope drift).
- `33/M28` — **Take as written** (M6, 2d: reactive automation rule -> bounded diagnostic mission without wake-loop escalation).
- `33/M29` — **Take as written** (M4, 2d: stranded-lead replacement under a new epoch stripping personal approvals).
- `33/M30` — **Move after version 1 (M8, 3d)**: two-repository / two-home partial-merge coordination.

---

### 2. Area `34 · Context and project memory` (`34/C1`–`C18`, 18 rows)

#### What it buys that my consolidated form (`14/A6 Δ`, `14/A7 Δ`, `18/T15d`) lost
- **Post-hook final wire admission & viewer-private `/context` reproduction (`34/C1`–`C3`):** Re-validating token headroom and grants *after* the last hook or route switch (`C2`) and explaining omissions without leaking private sibling thread titles (`C3`).
- **Per-recipient grant-filtered fork/handoff reconstruction (`34/C4`, `C5`):** Rebuilding a thread prefix per recipient's exact grants so a narrower worker or blind reviewer gets permitted history without sealed drafts or ungranted files.
- **Counterexample-backed project memories with source-revision staleness (`34/C6`, `C7`, `C18`):** `31/A3` pinned posts are static text that silently rots when code changes; `C6`–`C7` attach supporting/contrary observations and source file revisions, flag lessons stale when source files move, block self-promotion by repetition, and let a person publish a redacted lesson across projects (`C18`).
- **Source-to-summary lineage index for mid-compaction revocation, `forget`, mesh partition, and M7 judge time-fencing (`34/C9`, `C12`, `C14`, `C15`, `C16`):** Without `C9` + `C12`, purging a sensitive/wrong item via `30/H33` deletes the raw item while compacted summaries and forks keep injecting its derived text into every future prompt! And without `C16`, M7 historical forks and tournament judges leak post-fork outcomes across candidates.
- **On-demand worktree symbol lookup (`34/C10`), grant-stripped thread export/import (`34/C11`), and revocable guest/MCP passage citations (`34/C13`).**

#### What is still wrong with it, length aside
1. **Two owners for project memory (`34/C6`–`C7` vs `31/A3` pinned board posts) and two search indices (`34/C8` vs `31/B2`):** Project lessons in `34/C6`–`C7` **must be stored as typed lesson records on the `31/A1` board** (extending `31/A3` pinned posts rather than creating a rival memory store), and `34/C8` must share one permission-prefiltered retrieval index with `31/B2`.
2. **M2 critical-path inversion (`14/A17` 500-tool deferral + `16/C14_astra` skill DAG placed ahead of `34/C1` and `14/A10`):** Putting 500-tool MCP schema deferral ahead of M2a's `seam exec` delays the first usable agent for a need that arrives with M3b's MCP client (`29/MC8e`).

#### Ruling by ID (`Area 34` taken as a 15-package area)
- `34/C1`–`C2` — **Take merged into `34/C1` (M2a, 3d)**: unified request compiler + post-hook final wire budget/grant admission (decoupled from `14/A17`, which moves to M3b).
- `34/C3` — **Take as written** (M2b, 2d: viewer-scoped `/context` omission and prefix-change explanation).
- `34/C4` — **Take as written** (M3a, 2d: working-set assembly from ticket, latest corrections, branch & unsatisfied questions).
- `34/C5` — **Take as written** (M3a, 2d: recipient-grant-filtered prefix reconstruction on fork, handoff & blind review).
- `34/C6` — **Take as written, stored on `31/A1` board** (M3a, 2d: counterexample-backed lesson proposals bound to source revisions; zero auto-promotion).
- `34/C7` — **Take as written, stored on `31/A1` board** (M3a, 2d: human review, source-change staleness flag, superseding correction & withdrawal).
- `34/C8` — **Take merged with `31/B2` into `34/C8` (M3a, 2.5d)**: unified permission-prefiltered lexical/path/symbol retrieval over board and workspace.
- `34/C9` — **Take as written** (M3a, 2d: source-to-summary dependency lineage index for revocation and stale summaries).
- `34/C10` — **Take as written** (M3b, 2d: brokered on-demand worktree symbol & definition lookup at exact revision).
- `34/C11` — **Take as written** (M3b, 2d: redacted versioned thread export and grant-stripped read-only import).
- `34/C12` — **Take as written** (M3b, 2d: `forget`/purge propagation across retained derivatives and forks, extending `30/H33`).
- `34/C13` — **Take as written** (M4, 2d: revocable context passage rights for guests and MCP `resources/read`).
- `34/C14`–`C15` — **Take merged into `34/C14` (M5b, 3d)**: home-authorized mesh context retrieval and board-move epoch fencing.
- `34/C16` — **Take as written** (M7, 2d: time-and-scope-fenced memory in historical forks and speculative judges).
- `34/C17` — **Move after version 1 (M8, 2d, as `astra` placed it)**: held-out lexical vs vector/hybrid retrieval trial under revocation.
- `34/C18` — **Move after version 1 (M8, 2d)**: fresh-human redacted cross-project lesson publication.

---

### 3. Area `35 · Local project secrets` (`35/S1`–`S23` + `S6a, S6b, S9a, S15a, S19a`, 28 rows)

#### What it buys that my 7-package `33/SM1`–`SM7` lost
- **Privilege-separated custody helper (`35/S1`):** Isolates decrypted project secrets in a `seam-sys` custody helper outside the main `seam-node` async heap, invalidating handles immediately on lock or crash.
- **Offline custodian recovery without grant revival (`35/S22`):** Recovers a sealed store from separately held recovery material when an OS keyring is lost, while guaranteeing backup restore never revives old use grants.
- **Brownfield pre-flight secret gate (`35/S23`):** Scans tracked, ignored, and symlinked dotenv/credential files *before* the very first model request or tool call in an uninitialized repo.
- **Dual release policy (`35/S9a` `StatusOnly` alongside `ScrubbedOutput`):** Suppressing all child output and artifacts in `StatusOnly` mode closes stdout covert channels for deploy/publish/signing connectors where the agent only needs pass/fail.
- **Shared use-count attenuation (`35/S14`), home-promotion epoch fencing (`35/S19a`), and M7 end-to-end canary sink audit (`35/S21`).**

#### What is still wrong with it, length aside (four hard breaks to fix)
1. **Full-project snapshot copying (`35/S6a, S6b, S6`) on M2's critical path ahead of `14/A4a` and `14/A5`:** Copying a multi-GB Rust workspace without `.git` before commands breaks `build.rs` git-hash embeds, ruins Cargo incremental builds, and delays the first usable agent. **Fix:** M2a uses zero-copy `17/F3` `openat2` + inode `(dev, ino)` deny + `17/F6` `/dev/null` mount-masking (`<1 ms`, live `.git` & `target/` preserved); `.git`-less filtered snapshot copy/export (`S6a+S6b+S15a`) moves to **M3a** as an opt-in `isolated_snapshot` profile for repos with unrotated secrets in `.git/objects` or hosts without mount namespaces.
2. **Undebuggable test failures under mandatory status-only execution (`35/S8`, `35/S12`):** Returning only `exit 1` with zero stdout/stderr makes `cargo test` / `pytest` database integration failures impossible to debug. **Fix:** Support **both** `ReleasePolicy::StatusOnly` (default for unattended/deploy/outward connectors) **and** `ReleasePolicy::ScrubbedOutput` (for person-approved local test runners under `net: none` or pinned staging hosts, returning `35/S9`-scrubbed tracebacks and stripping `14/A5` env carry-over).
3. **Refusing encrypted RAM-only mesh leases for ephemeral remote compute (`35/S19`):** Requiring pre-provisioned local vaults on every SSH-bootstrapped worker (`21/S7`) breaks elastic remote testing. **Fix:** Support *both* `astra`'s custodian-node remote execution (for service connectors) *and* `carbon`'s `outward_nodes`-gated AEAD RAM-only lease envelope (for remote test compute, zeroized on exit/revocation).
4. **`35/S1` and `35/S2` placed in M1:** M1 is the multiplexer with no agent or tools; project secrets start at **M2a.1**.

#### Ruling by ID (`Area 35` taken as an 18-package area, superseding my `33/SM1`–`SM7`)
- `35/S1`–`S2` — **Take merged into `35/S1` (M2a, 3d, moved out of M1)**: isolated local custody helper + crash-atomic random-versioned project vault disjoint from `11/S7`.
- `35/S3` — **Take as written** (M2a, 2d: person-only private input `set|list|rotate|rm|lock` with zero argv/history leak).
- `35/S4` — **Take as written** (M2a, 2d: inode/hardlink/case-aware sensitive-path & content floor + `/dev/null` sandbox mount-mask).
- `35/S5` + `35/S23` — **Take merged into `35/S5` (M2a, 3d)**: literal no-eval dotenv import, `.seam/secrets.toml` manifest, `.git/objects` exposure report, and brownfield pre-flight gate before first LLM request.
- `35/S6`, `35/S6a`, `35/S6b`, `35/S15a` — **Move off M2 critical path and merge into `35/S6a` (M3a, 3d: allow-listed snapshot & preimage-checked delta exporter) + `35/S15a` (M3a, 2d: `.git`-less tracked-history worktree mode)** as opt-in high-isolation profiles.
- `35/S7` — **Take as written** (M2a, 3d: versioned, template/program/host/TTL/count-bound `SecretGrant` in `Capabilities`).
- `35/S8` + `35/S9a` + `35/S12` — **Take merged into `35/S8` (M2a, 3d, amended)**: `HttpHeader` connector, `memfd`, and `execve` child invocation (`net: none` default, `14/A5` env-carry strip) supporting **both** `StatusOnly` and `ScrubbedOutput` release policies + operator preview card.
- `35/S9` — **Take as written** (M2a, 2d: stateful split-byte & control-sequence streaming `SecretScrubber` across raw/URL/JSON/hex/Base64 forms).
- `35/S10`–`S11` — **Take merged into `35/S10` (M2a, 3d)**: ingress scrubbing across M2 mux grid/title/recording/tool/hook/context/`seam-llm` wire & crash traces.
- `35/S13` — **Take as written** (M2b, 2d: lease revocation, active-child cancel, rotation & value-free audit reader).
- `35/S22` — **Take as written** (M2b, 2.5d: offline custodian key-loss recovery without reviving grants on restore).
- `35/S14` — **Take as written** (M3a, 2d: shared use-count attenuation & epoch invalidation across spawn, fork & parked revival).
- `35/S15` — **Take as written** (M3a, 2d: publication/blob gate across board, mail, shared folder, bundles, image blocks & artifacts).
- `35/S16` — **Take as written** (M3b, 2.5d: `30/H2` undo exclusion, thread export, extension & outbound `$SEAM_SECRET` MCP/HTTP header connector).
- `35/S17` — **Take as written, incorporating `seam_secret_exec`** (M4, 2.5d: zero guest `envp` secrets, `.env` masked, brokered MCP execution returning scrubbed output or status, vendor-credential disclosure).
- `35/S18` — **Take merged with `28/R13` into `35/S18` (M4, 2.5d)**: phone `secret_use` approvals, foreground freshness recheck & MCP elicitations.
- `35/S19` + `35/S19a` — **Take merged into `35/S19` (M5b, 3d, amended)**: supports both custodian-node remote execution *and* `outward_nodes` AEAD RAM-only lease envelopes, with `S19a` home-promotion epoch fencing.
- `35/S20` — **Take as written** (M6, 2.5d: desktop `secret_use` approvals, `/secrets` panel & 3-client race suite).
- `35/S21` — **Take as written** (M7, 2d: end-to-end canary containment audit across SSH, backups, MCP logs & speculative forks).

---

### 4. Area `36 · Qualification, release and support` (`36/Q1`–`Q25`, 25 rows)

#### What it buys that my 7-package `35/R1`–`R7` lost
- **Universal negative-control mutation harness (`36/Q1`) & seeded deterministic protocol/crash simulator (`36/Q2`):** Automatically fails scenarios that stay green under injected no-ops/dropped events (`Q1`) and shrinks minimal failing reconnect/crash seeds (`Q2`) in M0.
- **M1 clean compiler-free Linux install test (`36/Q4`):** Proves unprivileged staging, restart, uninstall, and wrong-arch refusal at the end of M1 instead of waiting until M5/M6.
- **M3a in-process vs isolated-subprocess agent benchmark (`36/Q9`):** Empirically tests under `Q8`'s 50-agent soak whether in-process native agent tasks meet memory/crash-isolation bounds or require child-process workers.
- **Nightly live vendor-CLI + MCP matrix wired to `docs/parity.md` (`36/Q11`), real-device Android mid-question APK upgrade/downgrade test (`36/Q12`), interrupted store-migration fault suite (`36/Q13`), M5 three-host chaos/promotion drills (`36/Q16`, `Q23`), and M7 patch-backport/incident-triage drill (`36/Q21`).**

#### What is still wrong with it, length aside
1. **Three pure duplicates of existing milestone exit checks (`Q5`, `Q7`, `Q17`):** `Q5` re-runs M1's `12/M15` + `13/T16` + `26/U16`; `Q7` re-runs M2's `11/S21` + `13/T10` + `26/U16a`; `Q17` re-runs M6's `22/D11`–`D12` + `26/U16e`.
2. **Three artificial splits of single deliverables (`Q3 + Q25`, `Q14 + Q15`, `Q20 + Q24`):** `Q3` (M0 build/perf baseline) and `Q25` (M1 host-normalized `bench-gate`) are one M1 tool; `Q14` (signing) and `Q15` (reproducible release assembly + SBOM) are one M5a `xtask release` pipeline; `Q20` and `Q24` are both the M7 clean-machine release gate (`Q20` directly depends on `Q24` at `M7.11 -> M7.12`).

#### Ruling by ID (`Area 36` taken as an 18-package area, superseding my `35/R1`–`R7`)
- `36/Q1` — **Take as written** (M0, 2d: runnable scenario registry and automated negative-control checks).
- `36/Q2` — **Take as written** (M0, 2d: seeded deterministic protocol, reconnect & crash fault driver).
- `36/Q3` + `36/Q25` — **Take merged into `36/Q3` (M1, 2.5d)**: host-normalized `xtask bench-gate` & build/review queue baseline.
- `36/Q4` — **Take as written** (M1, 2d: clean compiler-free Linux home install, restart, uninstall & wrong-arch check).
- `36/Q5` — **Drop** (fold 5-CLI pane smoke assertion into `13/T16` / `26/U16` M1 exit check).
- `36/Q6` — **Take as written** (M2b, 2d: held-out coding, refactoring & refusal task corpus with out-of-checkout oracles).
- `36/Q7` — **Drop** (covered by `11/S21` attach-barrier race and `26/U16a` M2 week-of-use findings register).
- `36/Q8` — **Take as written** (M3a, 3d: multi-hour 50-agent soak with kills, reconnects & independent cost/leak fold).
- `36/Q9` — **Take as written** (M3a, 2d: empirical comparison of in-process vs isolated-process worker under `Q8`).
- `36/Q10` — **Take as written** (M3b, 2.5d: live multi-family skill, profile, route-fallback & extension evaluation suite).
- `36/Q11` — **Take as written** (M4, 2d: nightly installed vendor-CLI & dual-era MCP compatibility matrix updating `parity.md`).
- `36/Q12` — **Take as written** (M4, 2d: real-device Android APK install, mid-question update, rotation & downgrade check).
- `36/Q13` — **Take as written** (M4, 3d: interrupted store schema-migration fault suite & grant-stripping backup/restore).
- `36/Q14` + `36/Q15` — **Take `Q14 + Q15` merged into `36/Q14` (M5a, 3d: offline Ed25519 signing, reproducible multi-target release assembly, SBOM & first tag) and use `36/Q15` for `.deb`/`.rpm` + holder-preserving `seam self-update` rollback (M6, 2.5d, from my `35/R2`)**.
- `36/Q16` — **Take as written** (M5c, 3d: three-host NAT/UDP-blocked/sleeping-home/phone-race field test).
- `36/Q17` — **Drop** (fold simultaneous 3-client action check into `22/D12` and `26/U16e`).
- `36/Q18` — **Take as written in M6 (2d: unfamiliar-operator full-disk/lost-device recovery drill), paired with `11/S8a` (`seam doctor --bundle` CLI in M2b, 1.5d)**.
- `36/Q19` — **Take as written** (M7, 2.5d: cross-family release threat review, downgrade/compromised-repo drill & key-loss response; pair with external human audit before public non-owner distribution).
- `36/Q20` + `36/Q24` — **Take merged into `36/Q20` (M7, 3d)**: v1.0 clean-machine acceptance across Linux, Windows+WSL2, Android, built-in SSH & published install guides.
- `36/Q21` — **Take as written** (M7, 2d: maintenance runbook, incident-to-replay triage, patch backport & rollback drill).
- `36/Q22` — **Move after version 1 (M8, 2d, as `astra` placed it)**: M8 post-release platform & experiment support matrix.
- `36/Q23` — **Take as written** (M5c, 2d: partition ordinary-work & replica-promotion joined recovery drill).

---

### 5. Order, not size — protecting M1, M2a, and M4 from critical-path drag

Adopting the full 4-area depth (`33` 19 pkgs, `34` 15 pkgs, `35` 18 pkgs, `36` 18 pkgs, plus `37` Editor Bridge 3 pkgs) delays neither the first usable multiplexer (**M1**) nor the first usable native agent (**M2a**) provided six ordering invariants hold:

1. **Zero packages from `33`, `34`, or `35` in M0 or M1:**
   - Move `35/S1`–`S2` out of M1 to `M2a.1`. In M0–M1, only `36/Q1`–`Q2` (M0 QA track, parallel with `12/*` VT work) and `36/Q3`–`Q4` (M1 exit `bench-gate` and clean-home install) run, adding **0 days** to the `11/S2d -> 12/M3..M13 -> 13/T1..T8` path to daily `tmux` replacement.
2. **Zero snapshot-copy packages (`35/S6a, S6b, S15a`) on M2's path:**
   - M2a uses zero-copy `17/F3` `openat2`/inode deny + `17/F6` `/dev/null` mount-masking (`35/S4`–`S5`). Filtered `.git`-less snapshot copying (`35/S6a, S15a`) sits in **M3a** off the first-agent critical chain.
3. **Split M2 into `M2a` (first usable local CLI/TUI agent) and `M2b` (richer surfaces & harnesses):**
   - **On M2a's critical path:** only `17/F2`–`F7, F10, F12`, `35/S1, S3, S4, S5, S7, S8, S9, S10` (core vault, dotenv gate, dual-mode invocation, streaming scrubber), `14/A2`–`A8, A10, A13`, `15/L3`–`L11`, `16/C1`–`C6`, and `34/C1` (core request compiler, **without** `14/A17` 500-tool MCP deferral, which moves to M3b).
   - **Moved to M2b (after the agent already works locally):** `34/C3` (`/context` UI), `35/S13, S22` (rotation UI & offline custodian recovery), `18/T22` (`ProofReceipt`), `36/Q6` + `14/A11` (held-out live evaluation), `11/S8a` (`doctor --bundle`), `20/N1, N2, N5` + `10/P5a` + `22/D1`–`D5` (pairing & WSL desktop preview), and any early guest probes (`19/G21`–`G23` if run, strictly non-blocking).
4. **All of `Area 33` (Missions) and `34/C4`–`C16` (Memory & Lineage) start at M3a or later** — never gating M1 or M2.
5. **Unlock `28/R0` at `M4.1`:** Remove `31/S2`, `18/T25`, `25/X7h`, and `36/Q8` from `28/R0`'s `Needs` (`Needs: 22/D0` only) so the Android track runs in parallel from day 1 of M4 instead of sitting behind `M4.11`.
6. **Keep `20/N1, N2, N5` whole in M2b** (dropping `#71`'s duplicate `20/N1a, N2a, N5a` stubs).
