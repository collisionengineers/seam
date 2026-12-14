# 06 · How the build is run

The owner's rule (BRIEF item 18): the work runs through issues and pull requests; GLM and GPT models review; Opus is the final reviewer before a merge, unless the owner names Fable. This file turns that into a procedure that agents follow without being told again. It applies from the first commit of M0.

BRIEF 30 authorises build agents to run without interactive permission prompts on the build machine. This is a setting for the build agents. Seam's broker, sandbox and approval contracts still apply to the system being built.

## The unit of work

One **work package** from an area plan (`11/S2`, `12/M7` …) is one **issue** and, when it is built, one **pull request**. Packages are one to three days of an agent's work by design; a package that turns out larger is split into issues before code is written, not after. The track's lead may put two or three adjacent rows of one crate into one pull request when together they are at most three days and each row's done test is kept and named individually; no schedule estimate counts on it.

| Thing | Where | Rule |
|---|---|---|
| Milestone | a GitHub milestone: `M0`, `M1`, `M2`, `M3a`, `M3b`, `M4`, `M5a`, `M5b`, `M5c`, `M5`, `M6`, `M7`, `M8` (the plan's thirteen labels, [04](04-roadmap.md)) | its description is the milestone's "usable for" line and exit check from [04](04-roadmap.md) |
| Work package | an issue titled `11/S2 · journal record format and committer` | the body is the package row from the area plan: what, crates, needs, the test that says it is done; links to the plan section |
| Dependency | "needs" in the issue body, as issue links | an issue is not started while a needed issue is open, unless the plan says it builds against an interface |
| Gate or spike | an issue with the label `gate` or `spike` | closes with a written result in `docs/src/decisions/`, pass or fail |
| Question for the owner | an issue with the label `owner` | one question, the recommendation first; work that does not depend on it goes on |
| Something found while building | a new issue, linked to the package | not fixed silently inside an unrelated pull request |

Labels: the area (`area:11`), the track (`track:contract`), the kind (`package`, `gate`, `spike`, `bug`, `owner`, `docs`), and the state of review (`review:glm`, `review:gpt`, `review:final`).

## From issue to merge

```
issue ─► branch in a worktree ─► draft pull request ─► checks green ─► GLM review ┐
                                                                     GPT review ┴► fixes ─► Opus final review ─► merge
```

1. **Take it.** The track's lead assigns the issue to one agent. The agent works on a branch `area/package-short-name` (for example `11/s2-committer`) in its own worktree.
2. **Open a draft pull request early**, linked to the issue ("Closes #n"). Its description says what was built, how it was tested, and what is knowingly left out.
3. **Checks.** Everything in [02](02-repo-and-toolchain.md) "On every pull request" must be green before any review is asked for: a reviewer's time is not spent on what a machine can find. Required checks run unmodified from the trusted base (`02/B10`); an author cannot narrow `cargo xtask check` to a crate subset, and a `Skipped` or zero-test required check never counts as `Pass` (`36/Q1`). The heavy suites (fuzz, browser matrix, soak) run nightly off the pull-request critical path, and a red nightly stops the track until fixed.
4. **Two reviews, in parallel, by different model families**: one GLM model and one GPT model. Reviews are dispatched from a neutral brief (`02/B11`) as soon as checks are green: the brief carries only the diff, the issue, the plan section and the check receipt, never a coordinator-written summary or suggested verdict. Each reviewer uses its own checkout of the same head, runs the tests, and writes findings on the pull request as review comments: what is wrong, where, and what would show it. A reviewer does not fix; it reports. Neither sees the other's review before writing its own. If a reviewer is blocked, the stand-in rule below applies. A track holds at most two green heads waiting for review.
5. **The author fixes** or answers each finding. A finding is closed by a change, by a test that shows it does not apply, or by the lead's ruling with the reason written down. "Won't fix" without a reason is not an answer.
6. **Final review by Opus.** The branch contains the current `main` (by a rebase or by merging `main`), in isolation, **before** the final review and is checked again so checks are green on that head; it is never rebased or merged with `main` after approval. The two first-round reviews keep the head they read, tagged with their reviewed SHA, and the final reviewer is given those reviews alongside the diff on the head that contains `main`; any change of head after the final approval voids that approval. Opus reviews one pull request at a time (never several pull requests in one sitting): it reads the diff as it now stands, both reviews and how each finding was closed, and checks the package's own "done" test from the plan. It approves, or sends it back with a short list. Opus is the last reviewer before every merge. The owner can name Fable for a pull request, a track or a milestone; without that word it is Opus.
7. **Merge.** Squash merge by the track's lead after the final approval, never by the author, and never in a checkout that running agents use (a side worktree, as today). The issue closes with the merge. Work that the lead itself wrote is the one exception to "never by the author": the lead merges it after a GPT Astra or a Gemini Neon reviewer has read the exact head and approved it ([05](05-decisions.md#answered-on-2026-12-14), N50 and N51). That read is added to the reviews above and replaces none of them: the final review of step 6 is still of the head that is merged.
8. **Documentation is part of the package** ([03](03-documentation.md)): a pull request that adds a command, a setting or a protocol method without its page and its generated reference does not pass the checks.

Rules that keep this honest:

- **The author's model family is never one of its own first-round reviewers, and the final reviewer is never the model that wrote the work.** The family rule governs the two first-round reviews: if GLM wrote it, the two reviewers are GPT and a third family, and the same the other way round. When the author's family is one of those two, the lead names the third family that stands in, a Gemini model first, as for a blocked slot (below). For the final review, Opus does not write what Opus finally reviews, and Fable (if named by the owner under N45) does not write what Fable finally reviews; work written by another Claude model such as Claude Sonnet may still receive final review from Opus.
- **A pull request with authors of several families is reviewed part by part** (lead's ruling, 2026-12-14, for the completion plan, which four families wrote). Its description names the parts, who wrote each and who reviews each. Every part gets two reviews by two different families other than its author's, and a Gemini model may fill one of those slots when it did not write that part (never both slots, and never a part written by Gemini). When no such pair exists for a part, the pull request waits and the owner is told. The final review is one review of the whole pull request.
- **A blocked reviewer is replaced by a Gemini model.** A GLM or GPT reviewer is blocked when its slot was started on the pull request twice and both attempts failed for a reason on the provider's side: a refusal by its safety filter, an outage or a usage limit. A slot that was never started, or is only unavailable, is not blocked. The stand-in fills that one slot, takes that slot's label (`review:glm` or `review:gpt`), and its review's first line says that it stands in, and for which reviewer. The pull request records the slot, the provider's message from each attempt, and the stand-in's model ([05](05-decisions.md), N35). The two reviews are of two different families, neither the author's: a Gemini model never stands in on a pull request, or a part of one, that a Gemini model wrote, and never fills both slots. When no such pair can be formed (a Gemini author with a blocked reviewer, or both reviewers blocked), the pull request waits and the owner is told.
- **Reviews are reproducible and test the real surface.** A finding names a file and line and, where it claims a bug, the input that shows it. The fact checks during planning used the same rule. Reviewers check which assertion fails if a state-changing operation returned a canned success (`36/Q1`) or if a read-only operation stopped matching stored state, reject assertion-weak tests (`is_ok()`, `!is_empty()`, or mock-only node servers used to close a package) and verify that a runtime feature is driven through its public entry point rather than only from unit tests (`02/B8`, `03/X2`).
- **No informal stub waivers and no gate-skip paths.** Neither an author nor a reviewer may waive a stub, placeholder response or unmet done test as "acceptable scaffolding"; narrowing scope requires a written lead ruling that updates the plan in the same pull request. Protected workflow gates expose no caller-supplied input or flag (such as `fast_gate` or `skip_verify`) that can bypass a required check receipt or review step (`31/S2`).
- **Bug and failed-gate fixes carry a runnable regression.** A pull request closing a `bug` or failed-gate issue adds a test that fails on the prior head and passes on the fix. `cargo xtask check` executes the added test on the present head; the author shows it failing on the prior head in the pull request, and the review brief (`02/B11`) carries that proof for the final reviewer to run again, never pasted prose alone.
- **Disagreement goes up once.** Author and reviewer exchange at most two rounds; then the track's lead rules, and a ruling that changes a plan is written into the plan in the same pull request.
- **Gates need both.** A pull request that closes a gate (`G1`, `G2`, `G3`) is reviewed adversarially by both reviewers ("try to make it fail") before the final review, and the owner is told the result.
- **Outward actions stay the owner's.** Agents push branches and open pull requests in this repository. They do not publish releases, change repository settings, add secrets or collaborators, or touch other repositories.

## Who does what

Authors per track (proposed as owner question N5 and accepted on 2026-12-06). Reviewers are fixed by the owner's rule.

| Track | Lead (plans, splits, merges) | Authors | Reviews |
|---|---|---|---|
| Contract (protocol, journal) | a strong model, one sub-lead | one or two strong implementers; this track stays small on purpose | GLM + GPT, then Opus |
| Surface (emulator, multiplexer, terminal client) | sub-lead | strong implementers for the emulator and compositor; fast models for corpus tests and tables | same |
| Safety (broker, sandbox) | sub-lead | strong implementers only; adversarial review on every package | same |
| Agent (models, loop, tools, config) | sub-lead | strong implementers; fast models for provider fixtures | same |
| Team, Network, Desktop, Docs | as they start ([04](04-roadmap.md)) | as above | same |

"Strong" and "fast" are tiers, not names, so the table survives new models. The leads' profiles name the models; the owner's word on a model overrides the table.

The owner's word of 2026-12-14 ([05](05-decisions.md#answered-on-2026-12-14), N44) names the models for three kinds of work. It adds to the table and changes none of the review rules: an author's family never gives a first-round review of its own work, the final reviewer is never the model that wrote the work (Opus does not write what Opus finally reviews, nor Fable what Fable finally reviews), and the final review is Opus until the owner answers N45.

| Work | Models the owner named |
|---|---|
| Small and mechanical: fixtures, tables, corpus tests, moving text, one clear change in one file | GLM 5.3 flash, GPT 6 luna, GPT 6.1 and 6.2 terra, Claude Sonnet |
| Harder pieces, and reviews of work | Opus, Gemini neon |
| Bigger plans, diagnosis, and reviews of plans | Gemini carbon, GPT 6.3 astra, Fable |

## Machines

| Machine | Role | State on 2026-12-06 |
|---|---|---|
| this machine (WSL, 8 cores, 12 GB) | the owner's seat; leads; light builds | Rust installed for the user on 2026-12-06, with `mold`, `clang`, `musl-tools` |
| `rowan` (Linux, tailnet) | second build machine: the heavy compiles and test suites, and the tracks that do not fit here | 8 cores, 15 GB, Ubuntu 24.04. Reached with the login tmux-controller already has (host `rowan`); toolchain brought to the same state as here on 2026-12-06 (N2). On 2026-12-07 its AppArmor setting was left at Ubuntu's stock one, until gate G3 ([05](05-decisions.md), N38) |
| `cealex-may25` (Windows) | Windows build runner for the client crates and the desktop app (O14) | reachable over ssh |
| GitHub Actions | the checks on every pull request | GitHub's hosted runners during M0 ([05](05-decisions.md), N36) |

The dependency survey for O3 is finished before the owner rules on O3 ([05](05-decisions.md), N37); its work so far is on branch `02/dependency-survey`.

How many agents compile at once on each machine is measured in M0 (`02/B1`, issue #35, in [04](04-roadmap.md)); no package of the scope added on 2026-12-07 is assigned before #35 is closed, and no M3a package of it before `18/W3a` is done (N24 in [05](05-decisions.md)). Builds share one cache and a per-machine limit so that a team cannot starve the owner's own work.

## Until Seam can run this itself

The first milestones are built with today's tmux-controller teams, which is where these rules come from. From M3a the native teams take over track by track (that is the soak test of M3a), and the Android app ([28](areas/28-android-app.md)) is the first project built entirely on Seam. What agents need to know about this procedure is written into the repository's `AGENTS.md` and the built-in skills, not kept in anyone's memory.

**This procedure becomes a workflow file, not a type.** When the generic workflow runner of [area 18](areas/18-orchestration.md) exists (M4, `18/T9` and `T10`), Seam's own procedure above is shipped as the package `31/S2` of the work-tracking area, a workflow definition and profiles in this repository: green checks, reviewers of independent model families who submit blind and in parallel (the workflow holds both verdicts and publishes them together), exact-SHA verdicts, findings, the final review and a merge by an authorised lead who is not the author (or, for the lead's own work, by the lead after the added independent review of N51). GitHub reviews and merges reach Seam only through the provider connection of `18/W6`, which is the GitHub link that `31/S1a` defines (one authenticated, read-only link). It runs on the same runner as any other project's workflow; there is no `PackageRun` type in the core and no `seam package merge`. Check receipts and final approval bind to one exact head: a rebase before the final review requires fresh green checks on the rebased head while carrying forward the first-round reviews tagged with the head they read for the final reviewer to inspect; any head change after final approval voids the approval, and an external merge is reconciled, never assumed; the workflow does not manufacture an authorisation. Until the runner exists this procedure is followed by hand. From M3a the node reaps the checkouts of review rounds that Seam manages (`27/K4`) after keeping the reviewed commit reachable (`18/W2b`, with the blind round barrier of `27/K4`); a review of a pull request from a checkout made by hand has no lease and no verdict event for the node to act on, stays `external`, and is cleaned by hand until `31/S2` runs the procedure as a managed round ([area 18](areas/18-orchestration.md#worktrees-review-checkouts-and-build-space)).

## What changes with boards and at the cutover

Three of the owner's decisions of 2026-12-07 change this procedure, each at its own time ([05](05-decisions.md), N15 to N17). Until then every rule above holds word for word.

- **Questions for the owner (N17), from M3a.** Once boards exist (`31/A4`), a question for the owner is a Seam question (`ask`, [14](areas/14-agent-core.md#ask-and-todo)) in "needs you", not an issue labelled `owner`; the answer returns to the agent that asked. An answer that changes a plan is still written into the plan by a pull request.
- **Work (N15), at the M4 cutover.** The work state of Seam's own build is Seam tickets (`02/S2` imports the packages) and no new GitHub issue is made; pull requests stay on GitHub, which is linked read-only (`31/S1a`, `S1b`). The "Work package" and "Dependency" rows of the table above then read "ticket" for "issue".
- **Verdicts (N16), with the workflow file.** Review verdicts are Seam objects (`27/K4`), held until both reviewers have submitted and then published together to the pull request, so neither reviewer sees the other first. The workflow file of `31/S2` does this.

This section says what changes; the rows of the procedure itself are reworded by the pull request that adds `31/S2`, and that rewording is `31/S2`'s prerequisite: it is not merged without it. The native-team soak ("Until Seam can run this itself") and the gradual adoption of native teams are M3a.
