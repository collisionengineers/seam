# 36 · Qualification, release and support

How Seam proves that its built parts actually work together on clean machines, produces signed and reproducible releases, upgrades and restores live nodes without losing work, and gives an unfamiliar operator what they need when something fails. When this area is finished, every milestone has one authoritative exit proof that cannot be passed by a hollow stub or a skipped check, every release artifact is reproducibly built, signed and verified across adjacent versions, and version 1 is declared complete once on clean machines (`36/Q20`) rather than by summing green unit tests.

This area exists because both `mcode` (`../research/mcode-glm.md` §4, `../research/mcode-astra.md` §"Why completion was hard to trust") and `Scafforge` (`../research/scafforge-glm.md` §3, `../research/scafforge-carbon.md` §2) reached 100% closed tickets while core user surfaces were broken, unwired, or tested only against local mocks. Product tracks own fixing defects in their crates; this area (Docs and QA track, with a named release lead) owns the independent harnesses, release pipeline, upgrade/rollback drills, and support diagnostics that keep completion claims honest.

## Scope

| In version 1 | Later (M8) | Never |
|---|---|---|
| Scenario registry with negative controls and independent protocol/crash fault driver (`Q1`, `Q2`) | Post-release M8 qualification inventory covering the Windows node, macOS feasibility, IP/code-mode/vector trials and enabled depth features (`Q22`) | A second parallel verdict owner that contradicts a milestone exit in [04](../04-roadmap.md) |
| Per-host build/review capacity baseline (`Q3`), repeatable fixed-machine performance comparisons (`Q25`, `Q28`) | Public app-store distribution or hosted auto-update infrastructure (owner decides under O16) | Publishing releases or rotating production signing keys by an agent without owner authorization (`06` outward actions) |
| External-oracle coding task corpus (`Q6`), profile/extension regression suite (`Q10`), nightly dated vendor & MCP compatibility matrix (`Q11`) | | Counting a `Skipped`, zero-test, or mock-node run as `Pass` |
| 50-agent fault soak (`Q8`) and isolated-worker-process comparison spike (`Q9`) | | Automatic upload of crash logs, journals, recordings, or support bundles |
| Unprivileged clean-home Linux install/uninstall (`Q4`), store upgrade/backup/restore recovery (`Q13`), owner-held offline Ed25519 release signing & trust rotation (`Q14`), reproducible Linux build + SBOM/dependency inventory (`Q15`), non-mesh local Linux updater with rollback (`Q27`), signed Windows & Android package verification (`Q12`, `Q26`) | | |
| Three-host + phone partition/sleep/approval-race field test (`Q16`), operator recovery guide & support drills (`Q18`, `Q21`), independent release threat review & key-loss drill (`Q19`), and the single version 1 clean-machine acceptance record (`Q20`) | | |

## Design

### One exit decision per milestone

A milestone has one exit decision, never two (ruling R3 in `../tasks/completion-4.md`). Where an earlier draft proposed standalone qualification packages duplicating existing milestone exits (`Q5`, `Q7`, `Q17`, `Q23`, `Q24`), their assertions live inside the single owning check (`Q25` for M1, `26/U16a` + `11/S21` for M2, `26/U16e` for M6, `Q16` + `31/B9c` + `35/S19` for M5, and `Q20` for M7). Each qualification package produces a structured, dated evidence record bound to the exact commit SHA, host hardware, and installed binary versions, never a prose summary.

### Scenario registry, negative controls, and crash driver (`Q1`, `Q2`)

Every release and parity scenario is registered in `xtask` with:

```
ScenarioRecord { id, milestone, target_binary, observer, inputs, forbidden_outcomes,
                 platform, mode: Offline | LiveOptIn, result: Pass | Fail | Skipped { reason } | Unknown }
```

- **Negative controls (`Q1`):** Each registered scenario must turn red under a seeded mutation — replacing the tested mutation with a successful no-op, omitting the target consumer, returning an empty listing, or skipping a required check. A `Skipped` result or zero-case filter never closes a scenario or parity row (`03/X7`).
- **Independent fault driver (`Q2`):** Drives the compiled `seam` binary over a real socket or pipe (`10/P7`, `11/S2d`), drops replies after commit, reorders reconnects, kills the node at seeded sync boundaries, and reads back state from a **second independent client**. Failing runs persist a minimal replayable seed.

### Capacity, performance, and real-model evaluation (`Q3`, `Q6`, `Q10`, `Q11`, `Q25`, `Q28`)

- **Build and review capacity (`Q3`):** Measures clean build, incremental rebuild, test suite, review queue, and merge duration in occupied minutes per accepted head on this machine, `rowan`, and `cealex-may25`. Rejects any benchmark that skips the real consumer (preventing `mcode`'s integer-summing stub benchmarks, `../research/mcode-astra.md` §"What the benchmarks measure").
- **Repeatable performance comparisons (`Q25`, `Q28`):** Runs `benches/` (pure Rust, no Python scripts) on a fixed host against committed baselines for `12/M15` (attach, echo, throughput, memory), `13/T14`, `15/L14`, and `16/C13`. Retains raw samples, median, p95/p99, hardware fingerprint, and idle wakeup counts. Injecting a synthetic regression or an extra idle timer must fail the check; an incomparable machine creates a fresh baseline rather than claiming improvement. At M1 (`Q25`), screens from five real vendor CLI sessions are verified before accepting timing numbers.
- **External-oracle coding corpus (`Q6`) and repeated comparisons (`Q10`):** Holds implementation, diagnosis, refactoring, refusal, and recovery tasks whose test oracles live **outside** the agent's writable checkout, so a candidate cannot edit its own tests (`../research/scafforge-astra.md` §3). Rejects no-op patches, rewritten fixtures, ignored errors, and leaking traces. `14/A11` runs the corpus live on two provider families; `Q10` repeats profile, skill, route, quota, fallback, and extension comparisons against the same dated workload in M3b.
- **Nightly vendor and MCP matrix (`Q11`):** Records exact installed CLI version, MCP protocol era, transport, platform, and last passing date for every guest and MCP arrangement (`19/G24`, `29/MC18`, `03/X7`). A changed vendor binary or missing login invalidates its cell and opens the affected parity row; a skipped live run never inherits an older green.

### Scale and isolation proof (`Q8`, `Q9`)

- **50-agent soak (`Q8`):** Runs three native team shapes (plan-implement-review-fix, fan-out-combine, debate-with-judge) for hours under random client disconnects, node kills, worktree contention (`18/W3b`), and board/artifact traffic (`31/A10`, `32/A4`, `27/K11`), comparing final state, memory, and spend against an independent journal fold. Simulated and live results are reported separately; a failed soak blocks M3a exit.
- **Isolated-worker comparison (`Q9`):** Runs one isolated child worker process against the same broker contract (`01-architecture.md` Decision 1) on the `Q8` workload, measuring broker enforcement, crash containment, and peak memory. Decides with measurements whether in-process hosting qualifies for version 1 or whether a worker-process host is needed; no second runtime is enabled automatically.

### Store migration, signing, distribution, and local updates (`Q4`, `Q12`–`Q15`, `Q26`, `Q27`)

- **Clean Linux install (`Q4`):** Stages the static musl `seam` binary (`02/B5`) into an empty unprivileged home with no Rust toolchain installed, exercises start, planned restart (`11/S13`), uninstall, and reinstall while preserving user state, and verifies wrong-architecture binaries leave the prior installation untouched.
- **Store upgrade, backup, and restore (`Q13`):** Keeps real state directories from prior journal/schema versions, interrupts migration at each commit boundary, tests `seam store restore` with a fresh incarnation (`11/S2c`), refuses rollback after incompatible writes, keeps protected secret stores (`35`) separate from backups, and never revives old grants on restore.
- **Release signing and reproducible assembly (`Q14`, `Q15`, `Q26`):**
  - `Q14` builds the Ed25519 release-signing manifest, target digests, schema compatibility range, rollback floor, and offline trust rotation drill under owner-held keys (`05-decisions.md` O10 — separate from O9 mesh authority keys, project secrets, and Android signing keys). Rejects rollback, replayed metadata, wrong target, and untrusted rotation.
  - `Q15` runs `cargo xtask dist` twice from clean checkouts to verify reproducible unsigned Linux payloads (or document any remaining reproducibility blocker), emits a dependency/licence/native-code inventory (SBOM from `Cargo.lock`), and fails on missing components, expired advisories, or digest drift.
  - `Q26` extends the same verification and inventory to signed Windows desktop (`22/D10`) and Android (`Q12`) packages on real devices; `Q12` rehearses private Android install, in-flight update during a pending `ask`, key rotation, revocation, and safe downgrade refusal.
- **Non-mesh local update (`Q27`):** `seam self-update` updates a standalone Linux node from a verified signed artifact before or without a mesh (`20/N15` reuses the same verifier and compatible checkpoint over the mesh), preserving running PTYs through `seam hold` (`11/S13`) and rolling back automatically — or stopping in an explicit recovery state if an incompatible state write already occurred — when post-restart health checks fail.

### Field qualification, threat review, support, and release acceptance (`Q16`, `Q18`–`Q22`)

- **Three-host + phone field test (`Q16`):** Exercises the joined system across three hosts and an Android phone under blocked UDP, relay fallback, sleeping board home, replica promotion with concurrent divergent writes (`31/B9c`), lost receipts, revoked secrets (`35/S19`), and changed Git bases (`33/M22`, `33/M23`).
- **Operator recovery and maintenance (`Q18`, `Q21`):** Built over `11/S8a`'s redacted diagnosis bundle (`seam doctor --bundle`, previewed before export, never containing secrets, sealed reviews, or raw prompts/pane bytes). `Q18` verifies that an unfamiliar operator can diagnose a stalled run, lost device, or full disk using only shipped help and guides. `Q21` turns a sanitized incident into a failing offline replay (`33/M26`), tests a patch fix, backport, and rollback runbook, and verifies that vendor drift narrows the published compatibility matrix.
- **Independent release threat review (`Q19`):** A separate security reviewer probes stale grants, mixed-version downgrades, compromised project repos, SSH/mesh/MCP/preview/secret boundaries (`35/S21`, `17/F11a`, `21/S9`), and executes a key-loss, revocation, and emergency-upgrade drill. Critical findings block release; external security review before distribution to anyone other than the owner is an owner decision (`05-decisions.md`).
- **Version 1 clean-machine acceptance (`Q20`):** The single version 1 exit record at M7 (ruling R10). Repeats the full multi-machine journey on clean Linux, Windows+WSL2, and Android machines using only signed distributable artifacts and shipped docs (`03/X10`): install, pair, run native and guest teams, answer on phone and desktop, SSH in via built-in `seam-ssh`, exercise the editor bridge (`37/E2`), run speculative comparison, restore from backup, upgrade from an adjacent signed build (`10/P9`), and recover from a fault. Any open required row, stale evidence, or broken advertised path blocks the release record.
- **M8 post-release qualification (`Q22`):** The single M8 acceptance inventory covering the installed Windows native node (`24/W10`), macOS feasibility (`24/W15`), and every enabled depth feature (`18/T16`, `23/V11`, `30/H30a`–`H32`, `34/C17`–`C18`, `33/M30`, `37/E3`). Disabled or negative-result experiments stay visibly marked unavailable.

### Crates and commands

Qualification harnesses, scenario registries, release builders, and benchmark comparators live in `xtask` (all Rust, zero shell or Python scripts per [02](../02-repo-and-toolchain.md)). Runtime support and self-update entry points (`seam doctor --bundle`, `seam self-update`, `seam store restore`) live in `seam`, `seam-node`, `seam-store`, and `seam-sys`. No new library crate is added.

## Better because the layers are one

- A single journal and one protocol mean the crash driver (`Q2`), soak test (`Q8`), and field test (`Q16`) verify panes, agents, boards, approvals, secrets, worktrees, and mesh links against one independent fold rather than correlating five tools' logs.
- The holder (`11/S13`) lets `seam self-update` (`Q27`) and mesh updates (`20/N15`) replace the node binary while live shells and builds keep running, using the same signed verifier (`Q14`, `Q15`).
- The same `35` secret matcher that protects live panes and model requests scrubs `seam doctor --bundle` (`11/S8a`, `Q18`), so support bundles cannot leak project or node credentials.

## Work packages

> **Pending Step 1:** Both tables below — area 36's own rows (`36/Q*`) and the checker-readable full-ID definitions for `02/B2`–`B11` and `03/X1`–`X10` (following `02/B1` in area 18 and `02/S2` in area 31) — will be pasted verbatim from `plans/research/completion-final-list.md` once `astra` completes Step 1. Do not hand-edit rows here; keep them identical to `completion-final-list.md` so `cargo xtask check` validates every ID, need, and milestone.

### Area 36 packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| *(pending Step 1)* | *(rows pasted from `plans/research/completion-final-list.md`)* | — | — | — |

### Toolchain and documentation packages (`02/B2`–`B11`, `03/X1`–`X10`)

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| *(pending Step 1)* | *(rows pasted from `plans/research/completion-final-list.md`)* | — | — | — |

## Tests

- **Offline deterministic (default `cargo xtask check`):** Scenario registry negative-control mutations (`Q1`), protocol/crash fault replays (`Q2`), store migration & restore chaos (`Q13`), signing/rollback/tamper verification with test keys (`Q14`, `Q15`, `Q27`), support-bundle secret-absence grep (`Q18`), and coding-corpus harness checks against the fake provider (`Q6`).
- **Nightly on `rowan` and `cealex-may25`:** Fixed-machine performance regressions (`Q3`, `Q25`, `Q28`), 50-agent soak (`Q8`), live-model coding corpus (`Q6`, `Q10`, `14/A11`), pinned vendor & MCP matrix (`Q11`), and clean-container/real-device install & upgrade rehearsals (`Q4`, `Q12`, `Q26`).
- **Milestone gates:** Clean-machine multi-host field run (`Q16` at M5), threat review & key-loss drill (`Q19` at M7), v1.0 release acceptance (`Q20` at M7), and M8 qualification (`Q22` at M8).
- **Budgets:** Clean `xtask check` stays within [02](../02-repo-and-toolchain.md) targets; `Q25` and `Q28` enforce all latency, memory, and zero-idle-wakeup budgets on fixed hardware.

## Documentation

Book pages: `docs/guides/install-and-upgrade.md` (Linux, WSL, Windows desktop, Android private installs, `seam self-update`, rollback), `docs/guides/backup-and-recovery.md` (with area 11: store restore, key loss, lost device, full disk), `docs/guides/support.md` (`seam doctor --bundle`, what is included and excluded, how to file a reproducible incident), `docs/guides/release-process.md` (owner signing ceremony, reproducibility check, SBOM, compatibility policy), `docs/reference/support-matrix.md` (generated from `Q11` and `Q20`/`Q22` dated results), and `docs/perf/` (per-release fixed-machine measurements from `Q25`/`Q28`). No agent skill text (operators and release leads run these commands; agents see only `seam doctor` hints).

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| Reproducible Rust builds can drift on debug paths, timestamps, or linker metadata | `Q15` tests two clean builds and records any concrete blocker rather than claiming bit-for-bit reproducibility without proof |
| Nightly live suites depend on vendor accounts, rate limits, and paid budgets | Every live test is opt-in outside default CI, capped by budget, and dated; a skipped live run leaves its matrix cell open rather than green (`Q11`) |
| External security audit timing and budget before wider distribution | Owner decision in [05](../05-decisions.md); `Q19` completes the internal independent threat review and drill at M7 regardless, and non-owner distribution waits on the owner's call |
| Local upgrade failing after a forward-incompatible journal schema write | `Q13` and `Q27` require a compatible pre-upgrade checkpoint and test stopping in an explicit recovery state rather than blindly running an older binary on newer state |
| Hardware differences invalidating performance comparisons | `Q25` records host hardware alongside samples and refuses to compare measurements taken on different machines |
