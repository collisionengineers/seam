# Phase 3 Reply (`glm`)

Read `plans/partner/completion-astra.md` and `plans/partner/completion-carbon.md` whole. Below: what I concede, what I attack, how I collapse duplicates, where I stand on the big differences, and the merged list I will sign.

---

## 1. Where the others are right and I was not

### Taken from `carbon`

- **Pure-Rust editor bridge (`34/E1` stdio JSON-RPC + `34/E2` minimal overlay LSP) beats my `33/E0`–`E2`.** My `33/E0` required per-editor TypeScript/Lua shims and triggered an immediate "all Rust" exception (like N4) for VS Code. `carbon`'s `seam ide --lsp` advertises only `diagnostics`, `codeLens`, and `executeCommand` alongside `rust-analyzer`/stock LSPs in pure Rust with zero JS in v1 (`34/E3` `.vsix` emitter moves to M8). **I withdraw `33/E0`–`E2` and adopt `carbon`'s `34/E1`–`E3`.**
- **Project secrets architecture (`33/SM1`–`SM7`) beats my `17/K1`–`K6` on four concrete points:**
  1. Physically disjoint vaults (`state/secrets/node/` vs `state/secrets/projects/<id>/`) plus headless Argon2id `mlock` RAM unlock (`33/SM1`).
  2. Three-tier injection order (`HttpHeader` in host proxy `33/SM5` with zero child exposure > `memfd` descriptor > `execve` `envp` defaulting to `net: none` + `14/A5` env-carryover stripping) and `/dev/null` bind-masking of `.env*` inside mount namespaces (`33/SM2`).
  3. **Guest secret brokering via `seam_secret_exec` MCP tool (`33/SM5`) instead of my `17/K6` launch-env injection.** I withdraw `17/K6`'s guest launch-env design: injecting project secrets into a guest CLI's PTY `envp` leaks them to vendor CLIs that read their own environment and ship transcripts to vendor clouds.
  4. **Brokered Git push / GitHub PR helper (`31/S3`)** over a transient `GIT_ASKPASS` socket so workers open PRs without ambient `GITHUB_TOKEN`s.
  - **I withdraw `17/K1`–`K6` and adopt Area `33` (`33/SM1`–`SM7`)**, with the two fixes in §2.
- **Same-crate `<= 3 day` PR batching (`06` rule 1) + `xtask review-pack` & `xtask merge-train` (`18/T23`).** Cutting ~32% of redundant PR review/rebase round-trips across micro-rows in `29` (52 rows) and `15` (32 rows) without dropping GLM + GPT + Opus review on a single line of code is strictly stronger than my proposal to lighten review on Tier B. I keep my batched Opus sitting and third build box alongside it.
- **Cross-node `task_claim` + `review` Git bundle handshake (`31/B10`)** replaces my weaker one-sentence edit to `31/B4`.
- **Resolving `11/S13` (M1 -> M2) and `12/M9`, `13/T8`, `13/T9`, `26/U1`, `26/U8` cycles/inversions.** My proposal left `11/S13` at M1 even though it needs `11/S12` (M2); I concede and adopt those fixes.
- **Added gaps I missed:** read-before-edit freshness & atomic multi-file patch rollback (`14/A4a`), `WorkingSetHeader` across compaction (`14/A7`), cross-node provider cooldown gossip (`15/L26`), first-party `web-fetch` for `@url` (`16/C12`), second adversarial review pass (`17/F11b`), phone MCP elicitation & `secret_use` cards (`28/R13`), and clean-room signed release/SBOM/install/rehearsal (`35/R1`–`R6`, which absorbs my `02/R1`, `02/R2`, `02/B2`, `11/S8a`, and `14/A13`).

### Taken from `astra`

- **Explicit packages for all orphaned M0 issues and PR `#71` reconciliation.** My proposal forgot to assign packages to the live follow-ups found during M0 (`#41, #44, #50, #52, #54, #55, #72, #74, #77–#81, #83, #84`) and did not specify how to drain the 9 open PRs (`#58` uncommitted test, `#59` half-finished rebase, `#73` dirty worktree, `740e43f` discrepancy with `#57`). I adopt `astra`'s M0 cleanup sequence and its concrete packages for those open issues (`02/B2`–`B9`, `11/S14`–`S18`, `12/M16`–`M17`, `17/F12`–`F13`, `19/G20`, `24/W11`–`W12`, `03/X8`–`X9` — compacted where trivial).
- **`11/S2d` needing `11/S2c` + cross-version `#57`/`#59` proof at G1**, and **fixing `15/L4` missing-usage semantics** (retain reservation bound on unknown usage to match `17/F9`, rather than releasing an estimate).
- **`14/A3` out-of-order parallel tool-call crash test**, **`14/A19` paraphrase-resilient unchanged-failure detector** (explicitly exempting real waits/approvals — cleaner than `carbon`'s `14/A13` alone), **per-request context selection explain view (`34/C2`–`C3`)**, and **redacted thread export/read-only import (`34/C11`)**.
- **Template-bound secret invocation for unattended/delegated runs (`35/S7`–`S8`)** and **custodian key-loss recovery (`35/S22`)** — both harden `carbon`'s `33/SM1`/`SM3` against agents running arbitrary inline scripts under `use_secrets`.

---

## 2. Where the others are wrong

### Against `astra`

1. **179 new packages (+4 sprawling areas -> 663 total packages) breaks the schedule without buying proportional value.**
   - By `astra`'s own math (`completion-astra.md` §5), 625 packages to v1 takes **491 working days (~2 full years at 5 days/week)** even assuming 6 nonstop authors, 3 merged PRs every day, and zero failed spikes. Worse, `astra` rejects PR batching and keeps strictly 1 row = 1 PR across **658 remaining rows**, requiring **1,974 manual reviews (1,316 first reviews + 658 serial Opus finals)**. You cannot inflate the plan by 38% while keeping the exact throughput model that stalled at 0 merges/week in M0.
   - Four specific bloat sites to reject:
     - **Area `33 · Missions and evidence` (30 packages: `33/M1`–`M30`):** Duplicates `18/T9`–`T10`, `18/T18`–`T21`, `30/H17`–`H20`, and `31/A1`–`A5`. Rebuilding a 30-package "mission compiler, wait-graph analyzer, successor-run invalidator, lead-transfer engine, and two-repo coordinator" on top of existing workflows and boards is **Scafforge's Mission Control all over again**. Keep only `18/T22` (`ProofReceipt`), input-sealed `27/K4`, and `16/C14` (`seam init`) — 3 packages instead of 30.
     - **Area `35 · Local project secrets` (25 packages: `35/S1`–`S23` + `S6a, S6b, S9a, S15a, S19a`):** 50+ author-days for secrets alone, with **7 packages inserted directly on M2's critical path before `14/A4a` (`read`/`write`/`edit`) can even exist** (`17/F3 -> 35/S4 -> 35/S6a -> 35/S6 -> 17/F11 -> 14/A4a -> 14/A5`, `completion-astra.md` §5). Worse, `35/S6a` + `35/S6b` ("copy the entire project into a filtered allow-listed snapshot before every command and diff-export changed files back with expected preimages") is **operationally broken for real Rust/Node builds** (copying hundreds of MB per command, stripping `.git/`, breaking incremental compiles) when `carbon`'s `/dev/null` mount-mask (`33/SM2`) + `openat2` broker deny (`17/F3`) confines `.env*` at zero copy cost. Keep `carbon`'s 7-package `33/SM1`–`SM7` plus `astra`'s recovery and template-binding checks.
     - **Area `34 · Context and project memory` (18 packages: `34/C1`–`C18`):** `34/C6, C7, C18` (project memory proposal lifecycle, lesson curation, cross-project lesson publishing) reinvent `31/A3` pinned decision posts and `16/C4` skills as a second knowledge store. Drop the memory bureaucracy; keep only the unified context compiler + explain view (2 packages in `14`) and redacted thread export (1 package in `30`).
     - **Area `36 · Qualification, release and support` (25 packages: `36/Q1`–`Q25`):** Turning every milestone's existing exit check into 2–3 extra PRs (`Q1`–`Q25`, 56+ author-days) duplicates the exit checks already written into `04-roadmap.md` and `25/X7`, `27/K11`, `31/A10`, `32/A4`. `carbon`'s 6-package `35/R1`–`R6` (15.5 days) covers every genuine operational gap.
2. **Duplicate pairing packages (`20/N1a, N2a, N5a` in M2 AND `20/N1, N2, N5` in M5a/M5b).** Inheriting `#71`'s `N1a/N2a/N5a` stubs creates throwaway local pairing code in M2 that gets rewritten in M5. Move `20/N1, N2, N5` cleanly to M2 once (zero duplicate code).
3. **Android `28/R0` parked at level `M4.12` (after `31/S2`, `33/M15`, `36/Q11`).** Placing 8 serial Android levels (`M4.12`–`M4.19`) *behind* the entire workflow/MCP/mission chain bloats M4's critical chain to **44 author-days** (2+ months for M4 alone). `28/R0` (toolkit spike on `rowan`) needs only `22/D0` (M1) and should start at the opening of M4 (or end of M3b) in parallel with workflows and guests.

### Against `carbon`

1. **Concrete dependency inversion: `35/R1` (M5c) depends on `20/N15` (M5c), while `20/N15` and `21/S5` need signed release artifacts from `35/R1`.** `20-mesh-network.md:74` requires `seam node update` (`20/N15`) to verify a signed release manifest, and `21/S5` transfers a signed binary. `35/R1` cannot need `20/N15`; `35/R1` belongs in **M5a** (needs `02/B5` and release key O10), and `20/N15` + `21/S5` need `35/R1` (matching `astra`'s `36/Q14`–`Q15` ordering).
2. **Milestone inversion inside `33/SM4`'s `"Done when"` (M2 testing M3a/M3b packages).** `completion-carbon.md` §4.1 schedules `33/SM4` in M2, yet its `"Done when"` requires checking `27/K1a` attachments (M3a), `30/H2` undo blobs (M3b), and `32/A1a` artifacts (M3a). Those packages do not exist in M2. Fix: `33/SM4` (M2) tests `ToolResult`, `pane/read`, `RecEvent`, and `seam-llm` wire capture; `27/K1a`, `30/H2`, and `32/A1a` run the canary test against `33/SM4` when they land in M3a/M3b.
3. **Moving Gate G2 (`20/N0` NAT/relay spike) from M0–M1 out to M3b is backwards.** `04-roadmap.md` puts G2 in M0–M1 specifically so a QUIC-over-TCP-relay failure is caught before 250 packages are built on top of it, and the network track is idle in M0–M1 anyway. Keep `20/N0` in **M0–M1**.
4. **Refusing to split M2 (~75 packages) and M4 (~105 packages), plus an unrealistic 22-week (~5-month) v1.0 schedule.**
   - Look at `carbon`'s math (`completion-carbon.md` §5.3): `469` unmerged rows to v1.0 across `~335` PRs at "3.5–4.0 merged PRs/working day = ~5–5.5 package rows/day -> 22 weeks". That requires **every single working day for 5 straight months** sustaining 4 full blind-reviewed + Opus-approved + CI-green merges, with zero holiday/downtime, zero rework rounds, zero failed spikes, AND completely forgets M2's mandatory 1-week human use check and M4's mandatory 2-week side-by-side Android cutover!
   - Packing ~75 packages into M2 (including all of `14`, `15`, `16/C1–C7`, `17/F2–F11`, `33/SM1–SM4`, `20/N1,N2,N5`, `10/P5a`, `22/D1–D5`, `13/T9,T10,T12,T14`) hides the real milestone boundary: split M2 into **M2a** (confinement G3 + secrets `SM1`–`SM4` + core agent/tools/exec) and **M2b** (remaining models + agent panes/composer + pairing + WSL desktop preview), and decouple M4's full dual-era MCP server (`29/MC5`–`MC17a`) from the local cutover gate (`M4a` cutover vs `M4b` full MCP + extra guests).
5. **Overloading M4's Android cutover (`28/R12` changed to embed `seam-preview` + Android `Intent.ACTION_VIEW` loopback server).** `28-android-app.md:20` deliberately kept `28/R12` at 1 day (card + text fallback + `28/R5b` question sheet, "no page"). Adding loopback HTTP serving + Android browser Intent JNI + mobile CSP verification into M4's 2-week cutover adds N4 ("all Rust" JNI) risk right on the cutover path. Keep `28/R12` as written in M4 and put Android browser preview in M6/M8.
6. **Dropped the 12 open M0 bug/follow-up issues (`#44, #50, #52, #54, #55, #72, #74, #77–#81, #83, #84`) and PR `#71` reconciliation.** Those are already open on GitHub (`build-status-2026-12-14.md`); leaving them outside the package tables guarantees they get lost or silently fixed in unrelated PRs (violating `AGENTS.md`).
7. **`02/B5` (`xtask check-hollow`) bans `todo!()`/`unimplemented!()` without banning crate-wide `#![allow(dead_code)]`/`unused_*` and orphaned `.rs` files.** As `carbon`'s own `scafforge-carbon.md` proved, lexical `todo!()` bans alone train models to write silent `Ok(vec![])` stubs; pairing with `dead_code`/`unused_*` bans and `astra`'s `02/B8` test-target inventory closes the loop.
8. **`33/SM3` allowing ad-hoc `shell { cmd, use_secrets }` for unattended agents.** For human-interactive `shell`, `allowed_programs` + `net: none` + `fresh human` approval is reasonable; for unattended/delegated agents, take `astra`'s rule (`35/S7`): only pre-approved named secret-use templates with pinned program/args may run unattended.
9. **`17/F6` estimated at 3.5 days** violates `AGENTS.md`'s hard 3-day package cap ("A package bigger than three days of work is split first"). Split `#41` Ubuntu 24.04 AppArmor probe/report into `astra`'s `17/F12` (2 days) so `17/F6` stays <= 3 days.

---

## 3. The same thing proposed twice or three times

| Capability | Competing proposals | Winning single form |
|---|---|---|
| **Project secrets manager** | `glm` `17/K1`–`K6` (6) · `carbon` `33/SM1`–`SM7` (7) · `astra` `35/S1`–`S23` (25) | **Area `33` (`33/SM1`–`SM7`, 7 pkgs)** — `carbon`'s design (disjoint vaults, `/dev/null` bind-mask, `HttpHeader`>`memfd`>`envp`, `seam_secret_exec` for guests, mesh RAM envelopes) + `astra`'s custodian recovery (`SM1`), template-bound unattended guard (`SM3`), and fixed M2-only `"Done when"` on `SM4`. |
| **Typed check / proof receipts** | `glm` `18/T10a` · `carbon` `18/T22` · `astra` `33/M3`–`M5` + `14/A13` | **`18/T22` (M3a, 2.5d)** — `carbon`'s ID & base-pinned runner + `glm`'s `Skipped`/`Unknown`/`tool_digest`/`fixture_digest` + `31/S1a` GitHub check mapping. Drop `astra`'s 30-pkg Area 33. |
| **Input-sealed blind review** | `glm` `27/K4` Δ · `carbon` `27/K4` Δ · `astra` `33/M6, M17, M18` | **Changed `27/K4` (M3a)** + **changed `31/S2` (M4)** — deterministic neutral brief built from `(sha, diff, ticket, plan, ProofReceipt[])` + publisher reconciliation. |
| **Data-only `seam init`** | `glm` `16/C14` (M4) · `carbon` `16/C14` (M3a) · `astra` `16/C16`–`C18` + `33/M16` | **`16/C14` (M3a, 2.5d)** — `carbon`'s single package + `astra`'s preview-before-trust & idempotent board-binding checks. |
| **Editor bridge** | `glm` `33/E0`–`E2` · `carbon` `34/E1`–`E3` · `astra` `13/T18` | **Area `34` (`34/E1`–`E2` in M6, `34/E3` in M8)** — `carbon`'s pure-Rust stdio JSON-RPC + minimal overlay LSP (`diagnostics`, `codeLens`, `executeCommand`). |
| **Release, signing, installer, support-bundle, bench gate, live evals, clean-room rehearsal** | `glm` `02/B2, R1, R2` + `11/S8a` + `14/A13` + `17/F12` + `03/X8` · `carbon` `35/R1`–`R6` + `03/X8` · `astra` `36/Q1`–`Q25` | **Area `35` (`35/R1`–`R6`) + `03/X8` + `17/F14` (external audit)** — `carbon`'s 6 packages, moving **`35/R1` to M5a** (before `20/N15` & `21/S5`), folding `astra`'s store-migration test (`36/Q13`) into `35/R2` and host-normalized perf checks (`36/Q25`) into `35/R4`. |
| **Area `02` table, anti-hollow CI, merge-train** | `glm` `02/S3` · `carbon` `02/B2`–`B5` + `18/T23` · `astra` `02/B2`–`B11` | **`02/B2`–`B6` (5 pkgs, M0)** — `B2` O3 survey (`#34`); `B3` `xtask refs` & tool pins (`#36, #44, #45`); `B4` `xtask overview` + `check-plan` DAG/cycle/mirror check (`#38, #65`); `B5` musl CI (`#42`) + `xtask check-hollow` (banning `todo!()`, crate-wide `allow(dead_code)`/`unused_*`, and orphaned `.rs` targets); `B6` `xtask review-pack` + `merge-train` (moving `carbon`'s `18/T23` to `02`). |
| **Doom-loop / stuck-progress guard** | `carbon` `14/A13` · `astra` `14/A19` | **`14/A13` (M2, 2d)** — `carbon`'s `WorkingSetHeader` verifier + `astra`'s paraphrase-resilient unchanged-failure counter exempting real waits/approvals. |
| **Provider circuit breaker & cooldown** | `carbon` `15/L26` (M5b) · `astra` `15/L5` Δ + `15/L26` (M2) | **Changed `15/L5` (M2)** for local per-route circuit breaker + single `HalfOpen` probe, and **new `15/L26` (M5b)** for cross-node cooldown gossip keyed by credential HMAC. |
| **Cross-node claim, fork & blind review** | `carbon` `31/B10` · `glm` `18/T15d`, `27/K14` · `astra` `33/M21, M22` | **`31/B10` + `18/T15d` + `27/K14` (all M5b, 6.5d)** — three disjoint, composable packages covering claim+bundle, cross-node fork, and cross-node blind review. |
| **Ticket stale-proof / reverify** | `glm` `31/A11` · `carbon` `31/A1` Δ · `astra` `33/M7, M12` | **Changed `31/A1` (M3a)** — `proof_receipts`, `verified_at_rule_rev`, `stale_proof` badge, `split` link, and `superseded` state without adding a second package. |
| **CLI completions & `--json` contract** | `glm` `26/U17` · `astra` `26/U17` | **`26/U17` (M2, 1.5d)** — generator + reference check for `--json`, `--dry-run`, and `seam completions`. |
| **Context explain & redacted thread export** | `astra` `34/C2`–`C3`, `34/C11` (inside 18-pkg Area 34) | **`14/A14` (M2, 2d)** (per-request selection record & explain view) + **`30/H36` (M3b, 2d)** (redacted versioned thread export/read-only import). Drop the rest of `astra`'s Area 34. |

---

## 4. The big differences

1. **Which size is right (`glm` 24 vs `carbon` 30 vs `astra` 179)?**
   - **`carbon`'s ~30–45 band is right; our merged list lands at 45 new packages and 35 changed (3 new areas: `33` Secrets, `34` Editor, `35` Release/Ops).**
   - `astra`'s 179 new packages is the plan set growing without a check on itself: 118 of those 179 packages live inside four new heavy areas (`33` Missions, `34` Memory, `35` 25-pkg Secrets, `36` 25-pkg Qualification) that either duplicate `18`/`31`/`04` or put a full-repo file-copier on M2's critical path. What *is* necessary from `astra` is the **12 open M0/M1/M2 follow-up issues** (`#41, #50, #52, #54, #55, #72, #74, #77–#81, #83, #84`), PR `#71` reconciliation, `14/A3` out-of-order crash tests, context-explain, and redacted thread export — about 14 packages, not 179.
   - What was missing from my own 24: those 12 open M0 issues, `31/S3` brokered GitHub push, `14/A13` doom-loop guard, `15/L26` mesh cooldown gossip, `28/R13` phone elicitations, and `35/R1`–`R6` clean-room release/SBOM/evals.

2. **What "complete" is and at which milestone it ends:**
   - **v1.0 Complete = end of M7 (`35/R6` clean-room stranger rehearsal + `10/P9` compatibility + `17/F14` external security audit).** M8 (native Windows node `24/W1`–`W10`, cross-node timeline/search `23/V10`–`V11`, CoW workspaces, rooms, idle move `18/T16`, VS Code `.vsix`) is explicitly **Full Platform Complete / v2.0**, not a blocker on v1.0. Both `carbon` and `astra` agree on M7 for v1.0; `04-roadmap.md` should state this two-stage finish line plainly.

3. **Moving device identity and pairing (`20/N1, N2, N5` + `10/P5a`) to M2:**
   - **Yes — move them directly to M2 (do not build `astra`'s duplicate `N1a/N2a/N5a`).** Cost on the critical path: **0 days**, because the network track runs in parallel with M2a's safety/agent chain, and it eliminates both the M2 `22/D5` and M4 `28/R1` milestone inversions. **Keep `20/N0` (Gate G2) in M0–M1** (rejecting `carbon`'s move to M3b).

4. **Where the secrets manager lives and what its first milestone must hold:**
   - **New Area `33` (`33/SM1`–`SM7`).** It spans `store`, `safety`, `sys`, `mux`, `tools`, `llm`, `mcp`, `guest`, `net`, and all three UIs; stuffing it into `17` hides its surface area.
   - **Its first milestone (M2a, before `14/A10` runs `seam exec` on a real broker) must hold `33/SM1`–`SM4`:** disjoint project vault + headless unlock + recovery, `.env` deny/import/`/dev/null` mount-mask, `SecretGrant` + template-bound `memfd`/`envp` injection (`net: none` default), and streaming scrubber verified on M2 boundaries (`ToolResult`, `pane/read`, `RecEvent`, `seam-llm`). M4 adds `33/SM5` (proxy `HttpHeader`, MCP, guest `seam_secret_exec`); M5b adds `33/SM6` (mesh RAM envelopes); M6 adds `33/SM7` (rotation + UI).

5. **Which additions are version 1 (M0–M7) vs after (M8):**
   - **In v1:** M0 issue closures & `02/B2`–`B6`, `33/SM1`–`SM7` secrets, `18/T22` `ProofReceipt`, `16/C14` `seam init`, `14/A13`–`A14` doom-loop & context explain, `30/H36` thread export, `31/S3` brokered PR push, `31/B10` + `18/T15d` + `27/K14` cross-node team joins, `15/L26` mesh cooldown gossip, `28/R13` phone elicitations, `35/R1`–`R6` + `03/X8` + `17/F14` release/ops/audit, and `34/E1`–`E2` pure-Rust editor bridge (at M6, marked cut-first if M6 slips).
   - **After v1 (M8):** Area `24` Windows full node, `23/V10`–`V11` timeline/search, `27/K12` rooms, `28/R11a` phone attachments, `18/T16` idle move, `30/H12, H14, H30a, H30b, H32`, `34/E3` VS Code `.vsix`, `15/L21` Bedrock, `19/G17` opencode SDK, Android loopback artifact browser preview, and `32/A6` (recommend drop).

6. **Throughput — what in `06` changes, what never does:**
   - **Never changes:** Blind parallel GLM + GPT reviews (non-author families, Gemini stand-in rule), Opus final review before merge (Fable only if owner designates), non-author lead squash-merge in a clean worktree, adversarial gate reviews, reproducible findings, green CI before review.
   - **Changes:** (a) **Same-crate `<= 3 day` PR batching** (`carbon`, cutting ~32% of PR overhead while keeping every `"Done when"` test); (b) **Automated `xtask review-pack` + `xtask merge-train` (`02/B6`)** from Day 2 of M0; (c) **Batched Opus final-review sittings** (5–8 PRs per sitting, each checked individually, with owner option to authorize Fable on agent/team tracks); (d) **Split M2 into M2a/M2b and decouple M4's full MCP server from the local cutover gate**; (e) **One rented 16–32 core / 64 GB Linux build box** on the tailnet beside `rowan`.
   - **Honest calendar:** **~8–10 months to v1.0 Complete** (M1 usable in ~5–6 weeks; M2a native agent in ~11–13 weeks; M4 local cutover in ~5–6 months) — between `carbon`'s over-optimistic 5 months and `astra`'s bloated 24 months.

---

## 5. My merged list (the list I will sign)

**45 new packages** (3 new areas: `33`, `34`, `35`) + **35 changed packages** on top of the 467-row ledger (with PR `#71`'s cycle fixes absorbed cleanly, without its duplicate `20/N1a,N2a,N5a` stubs). Cut-first markers (`[cut-1st]`..`[cut-3rd]`) mark the first items to defer to M8 if v1 slips.

### 5.1 New packages (45)

| ID | One line | Milestone | Days | Source | Cut order |
|---|---|---|---:|---|---|
| `02/B2` | C/C++ dependency scanner + O3 survey closure (`#34`) | M0 | 1.5 | carbon/astra | — |
| `02/B3` | `xtask refs` + pinned cargo-tool ownership & setup sync (`#36, #44, #45`) | M0 | 1.5 | carbon/astra | — |
| `02/B4` | `xtask overview` + `xtask check-plan` DAG/cycle/mirror verifier (`#38, #65`) | M0 | 1.5 | carbon/astra | — |
| `02/B5` | Static musl CI (`#42`) + `xtask check-hollow` (ban `todo!()`, crate-wide `allow(dead_code)`/`unused_*`, orphaned `.rs` targets) | M0 | 2 | carbon/glm/astra | — |
| `02/B6` | Pre-M4 `xtask review-pack` (neutral input-sealed brief) + isolated `xtask merge-train` | M0 | 2 | carbon (`18/T23`) | — |
| `03/X8` | Build capacity guide & mdBook pin (`#80, #81`) | M0 | 1 | astra (`X8+X9`) | — |
| `11/S14` | Move `seam-store` file boundary into `seam-sys` (`#52`) + node naming (`#54`) | M0 | 2 | astra (`S14+S15`) | — |
| `11/S16` | Committer queue bound (`#55`), typed `CommitResult` (`#83`), raw payload boundary (`#84`) | M0 | 2.5 | astra (`S16+S17+S18`) | — |
| `24/W11` | Portable path at journal boundary (`#77`) + confine host-tool exception (`#78`) | M0 | 1.5 | astra (`W11+W12`) | — |
| `12/M11a` | O4/N3 shell marks vs guessing measurement record in `docs/decisions/` | M1 | 0.5 | glm | — |
| `12/M16` | `seam-vt` history byte ceiling (`#72`) + portable working directories (`#79`) | M1 | 1.5 | astra (`M16+M17`) | — |
| `17/F12` | Ubuntu 24.04 AppArmor (`#41`) & WSL2 probe + safety contract reconciliation (`#74`) | M2a | 2 | astra (`F12+F13`) | — |
| `33/SM1` | Disjoint project secrets vault (`state/secrets/projects/`), headless Argon2id `mlock` unlock, custodian recovery (`35/S22`), `seam secret set\|list\|unset` | M2a | 3 | carbon + astra | — |
| `33/SM2` | Shared sensitive-file/token detector, `seam secret import-dotenv`, `.seam/secrets.toml`, sandbox `/dev/null` mount-masking | M2a | 3 | carbon | — |
| `33/SM3` | `SecretGrant` in `Capabilities`, team-tree intersection, template-bound unattended guard + `memfd`/`envp` injection (`net: none` default) | M2a | 3 | carbon + astra | — |
| `33/SM4` | Streaming multi-encoding `SecretScrubber` across M2 boundaries (`ToolResult`, `pane/read`, `RecEvent`, `seam-llm` wire) + audit hits | M2a | 3 | carbon | — |
| `14/A13` | Paraphrase-resilient repeated-failure/doom-loop breaker (exempting real waits) + post-compaction `WorkingSetHeader` verifier | M2a | 2 | carbon + astra | — |
| `14/A14` | Per-request context selection record & scoped explain view (`seam context explain`) | M2b | 2 | astra (`34/C2-C3`) | `[cut-3rd]` |
| `26/U17` | `seam completions` + universal `--json`/`--dry-run` CLI contract checked by `03/X2` | M2b | 1.5 | glm/astra | — |
| `16/C14` | Zero-copy `seam init` / `/init`: read-only probe, preview-before-trust, `.seam/config.toml`, `.env` import offer, idempotent board bind, baseline `18/T22` receipt | M3a | 2.5 | carbon/glm/astra | — |
| `18/T22` | Runner-minted `ProofReceipt` (`Pass\|Fail\|Skipped\|Unknown`) bound to `(tree_sha, dirty_manifest, argv, tool_digest, fixture_digest)` | M3a | 2.5 | carbon/glm/astra | — |
| `30/H36` | Redacted versioned thread export and read-only import | M3b | 2 | astra (`34/C11`) | `[cut-3rd]` |
| `02/S3` | Plan-table completeness check in `xtask tasks-import` (multi-table + count parity) | M4 | 1 | glm | — |
| `17/F11b` | Second cross-family adversarial safety audit covering `17/F8`, `33/SM5`, `29` MCP, and `19` guests | M4 | 2.5 | carbon | — |
| `19/G20` | Reconcile areas `19` and `29` seat/version tables (`#50`) | M4 | 1 | astra | — |
| `28/R13` | Phone MCP form/URL elicitation & `33/SM3` `secret_use` approval cards | M4 | 2 | carbon | `[cut-2nd]` |
| `31/S3` | Brokered Git push & GitHub PR helper (`seam pr open\|sync\|checks`) over transient `GIT_ASKPASS` socket (zero worker `GITHUB_TOKEN`) | M4 | 2.5 | carbon | — |
| `33/SM5` | Outbound HTTP proxy & MCP `$SEAM_SECRET` header injection, stdio MCP grants, and guest `seam_secret_exec` MCP broker tool | M4 | 3 | carbon | — |
| `35/R4` | Pure-Rust continuous perf & wakeup regression gate (`xtask bench-gate`, host-normalized) | M4 | 2 | carbon/glm/astra | — |
| `35/R1` | Reproducible `xtask release`, offline Ed25519 signing (O10), SHA-256 manifest & CycloneDX/SPDX SBOM (moved ahead of `20/N15` & `21/S5`!) | M5a | 2.5 | carbon/astra | — |
| `15/L26` | Cross-node provider rate-limit/`Retry-After`/breaker cooldown gossip keyed by credential HMAC | M5b | 2 | carbon | `[cut-2nd]` |
| `18/T15d` | Cross-node thread fork (`spawn --fork --on node`) shipping committed prefix via `27/K10` | M5b | 2 | glm | `[cut-2nd]` |
| `27/K14` | Cross-node blind review round (branch bundle, requester-side pin, remote reaping) | M5b | 2 | glm | — |
| `31/B10` | Cross-node `task_claim {worktree: auto}` handshake + automatic `review` Git bundle transfer | M5b | 2.5 | carbon | — |
| `33/SM6` | Lease-bound RAM-only cross-node mesh secret envelopes (`outward_nodes`, zeroized on exit/expiry/revoke) | M5b | 2.5 | carbon | — |
| `03/X9` | Stranger onboarding, contribution & security-boundary handbook verified by `03/X3` doc-tests | M6 | 3 | carbon (`X8`) + glm | — |
| `33/SM7` | Secret rotation, generation invalidation, `/secrets` TUI/desktop panels, honest warning-copy snapshots | M6 | 2.5 | carbon | — |
| `34/E1` | `seam ide` pure-Rust stdio JSON-RPC bridge over `seam-client` (board context, `27/K6` overlap, `@file:range`, approvals, undo) | M6 | 2.5 | carbon | `[cut-1st]` |
| `34/E2` | Minimal overlay LSP (`seam ide --lsp`: `diagnostics`, `codeLens`, `executeCommand` beside stock LSPs, zero JS) | M6 | 2 | carbon | `[cut-1st]` |
| `35/R2` | Linux/WSL `.deb`/`.rpm`/tarball, `seam self-update` with holder-preserving rollback, and store-version migration test (`36/Q13`) | M6 | 3 | carbon/glm/astra | — |
| `35/R3` | `seam support-bundle` redacted diagnostic archive (scrubbed via `33/SM4`, dry-run preview) | M6 | 2 | carbon/glm | — |
| `35/R5` | Committed 25-task real-model evaluation suite (`xtask eval-live`) scored by `18/T22` `ProofReceipt` across 2+ families | M6 | 3 | carbon/glm/astra | — |
| `17/F14` | External security review of the whole trusted base before non-owner release | M7 | 0 (ext) | glm/astra (`Q19`) | — |
| `35/R6` | v1.0 clean-room stranger install, `10/P9` compatibility & upgrade/rollback release rehearsal | M7 | 3 | carbon/astra (`Q20`) | — |
| `34/E3` | Declarative VS Code `.vsix` wrapper emitter (`xtask dist-ide`) over `seam ide --lsp` | M8 | 2 | carbon | `[cut-1st]` |

### 5.2 Changed packages (35)

- **Dependency/milestone/cycle fixes (11):** `10/P5a` (M2), `11/S2d` (needs `11/S2c` + `#57/#59` cross-version proof), `11/S10` (M0), `11/S13` (M2), `12/M9` (drop `13/T4`), `13/T8` (drop `18/T12`, M1), `13/T9` (drop `26/U9`, M2b), `20/N1, N2, N5` (M2b; `20/N0` stays M0–M1), `26/U1` (drop `16/C7`, M1), `26/U4a` (M3a), `26/U8` (trait-based resolvers, drop `18/T4` in M2b), `28/R11, R11b` (M5b), `30/H12, H14` (M8), `16/C12` (M4 + `web-fetch`).
- **Secrets & safety wiring (9):** `14/A4a` (freshness + atomic multi-file patch + `33/SM2`), `14/A5` (`use_secrets` + carryover strip + `33/SM4`), `15/L3` (outbound `33/SM4` hook), `16/C1` (non-widening project config), `17/F1` (`Capabilities.secrets`), `17/F2` (secret-dump classifier), `17/F6` (`/dev/null` `.env` mask + active exploit tests), `17/F11` (M2a G3 pass + planted escape), `27/K1a`, `30/H2`, `32/A1a` (wire `33/SM2`+`SM4` canary tests).
- **Anti-hollow, receipts, blind review & agent correctness (15):** `03/X2` (non-empty descriptions + callable registrations), `12/M14` (negative control), `14/A3` (out-of-order parallel tool crash), `14/A7` (`WorkingSetHeader`), `14/A11` (corpus format), `15/L4` (retain reservation on missing usage), `15/L5` (local per-route circuit breaker), `15/L17b` & `11/S8` & `13/T15` (auth-free/node-free invariant), `18/T10` (`max_rework_cycles` + `18/T22` gate + next-action card), `18/T11` (`18/T22` + `27/K4` + `31/S3`), `22/D6` & `28/R2`–`R5` (real in-process `seam-node`, never mock node), `23/V4` (build-slot queue + independent assertions), `23/V5` (skill telemetry), `27/K4` (input-sealed neutral brief + `18/T22`), `31/A1` (`proof_receipts`, `verified_at_rule_rev`, `stale_proof`, `split`/`superseded`), `31/A2` (`todo` -> ticket promotion), `31/B6` (guest work card + overlap warnings), `31/S1a` (GitHub check -> `ProofReceipt`), `31/S2` (`18/T22` + `27/K4` + `31/S3` + preservation proof on merge).

---

## 6. Still open (for the lead or owner to settle)

| # | Question | Who | My recommendation |
|---|---|---|---|
| 1 | **Same-crate `<= 3 day` PR batching (`06` rule 1) + batched Opus sittings (and optional Fable on agent/team tracks)?** | Owner | **Approve both.** Keeps 100% of dual-family blind review and Opus final approval while cutting ~155 redundant review/rebase cycles. |
| 2 | **Add one dedicated 16–32 core / 64 GB Linux build box on the tailnet?** | Owner | **Approve by M1/M2.** Without it, 4+ parallel tracks serialize behind Cargo on 12–15 GB machines. |
| 3 | **Area `33` Secrets default for `.env` + headless server unlock (`33/SM1`–`SM2`)?** | Owner | **Mask `.env*` with `/dev/null` inside all agent/guest sandboxes after `import-dotenv` (keeping `.env` on disk for non-Seam tools), and require `seam secret unlock` on headless servers with no OS keyring.** |
| 4 | **Scope of `astra`'s Area `33` (Missions) & Area `34` (Memory)?** | Lead | **Reject both as separate areas;** take only `18/T22` (`ProofReceipt`), `14/A14` (context explain), and `30/H36` (thread export). Re-evaluate mission/memory layers only after real v1 usage shows a gap. |
| 5 | **Batch-settle `05-decisions.md` `N9, N10, N11, N13, N14, N29` now?** | Owner | **N9 = No** (drop 2024 SSE server), **N10 = No** (unless a real server needs it), **N11 = External OAuth issuer only**, **N13 = Defer until M6 `29/MC15d`**, **N14 = Exact undo on by default**, **N29 = No** (drop `32/A6`). |
| 6 | **Two-stage completion (`v1.0` at M7, Windows full node `24` at M8) + external security audit budget (`17/F14`) + hosted release signer (`35/R1`)?** | Owner | **Approve M7 as v1.0 Complete** (M8 = v2.0), budget an external audit before non-owner distribution, and provision the release signing key before M5a. |
| 7 | **Drain the 9 open M0 PRs (`#58`–`#82`) and reconcile PR `#71` before opening any new M0/M1 issues?** | Lead | **Yes — Day 1 priority.** |
