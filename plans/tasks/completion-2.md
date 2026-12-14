# Phase 2, for every planner: your own proposal for completing Seam

Write `plans/partner/completion-<your name>.md`. It is **your** proposal. Do not read the other planners' proposals (`plans/partner/completion-*.md`) until phase 3; do read their research notes.

## Read first

- `plans/research/build-status-2026-12-14.md`: where the build stands and every package with its state. Its last section before the ledger lists what the ledger shows about the plan itself.
- `plans/research/mcode-astra.md`, `mcode-carbon.md`, `mcode-glm.md`: the three examinations of mcode. And `plans/research/scafforge-astra.md`, `scafforge-carbon.md`, `scafforge-glm.md`: the three examinations of Scafforge (`plans/tasks/completion-scafforge.md`). If one is not there yet when you start, go on and read it before you finish; if it is still not there when the rest is done, say so in your report.
- The plan set. All of `plans/BRIEF.md`, `00`, `01`, `04`, `05`, `06`, and every area file your proposal changes or builds on. You cannot propose completing a plan you have not read: say in your report which area files you read whole.

## What the owner asked for

The best agent harness that can be built, with nothing held back for the sake of simplicity where complexity buys something real, and with every part working with every other: the shared multiplexer server, the built-in ssh, the mesh, shared context, files and tasks, MCP both ways, guests, and the native agent. And every task from here to the end, new additions and improvements included.

## Added by the owner while you worked

- **Scafforge** (`plans/tasks/completion-scafforge.md`): examined before this proposal, and taken into sections 2 and 3.
- **A built-in local secrets manager** (the owner, 2026-12-14, on hearing that an agent could read `.env` in its workspace and send it to a model provider: "built in local secrets manager maybe?"). Seam plans a node secret store for its own keys (`11/S7`, `15/L11`, `17` "Trust and secrets") and refers to "shared secret deny patterns" that no package builds. Propose the whole thing: the project's own secrets held by the node; a command that runs with a secret it was granted, by name, without the agent or the model ever holding the value; what happens to `.env` files (import, deny, ask); values scrubbed from command output, pane text, attachments, artifacts, history and model requests; grants down the team tree; use across nodes over the mesh; approval from any client; rotation and audit; what a guest CLI and an MCP server get. Say what it cannot protect against (a command that prints or sends its own environment) and what the honest claim is. `carbon` goes deepest; every proposal places it.

## What the proposal holds

1. **The harness as one system.** Seam's plans are written area by area. Follow real work across the areas instead: a lead on one machine plans, hands parts to workers on two others, they build in worktrees, share files and findings, ask the person a question on a phone, get reviewed, and merge. For each step say which packages carry it, and where the plans leave two layers side by side that should be joined, or leave a step to convention that the node could make a fact. Then the additions: what the best harness would do that neither Seam's plans nor mcode nor the tools we studied do. Each addition says what a person or an agent can then do, how it works across the layers, and what it costs. No list of adjectives; an addition that cannot be turned into packages with checks is not one.
2. **From mcode.** Your final view, over all three notes: what goes into Seam and exactly where (an existing package changed, a new package, a new area), what does not and why.
3. **What is missing for completion.** Go through the brief's numbered requirements and through each area: what has no package, which package has no check that would catch a hollow implementation, what is parked in "Later", M8 or "after version 1" without a plan, and what a finished product needs that no area owns (installing and upgrading, releases, the security review, real-model evaluation, performance over time, the documentation a stranger needs, support for the people who use it). "Complete" is yours to define: say what it means and where it ends.
4. **The task list.** Every new package and every changed package, in the plan set's table form: ID (the area's scheme), package, crates, needs, done when, milestone, days. A new area gets a number from 33 and a one-paragraph scope. Changed packages say what changes. The lead merges the three lists, so make yours mergeable: no "and similar".
5. **The order to the end.** Milestones from today to complete: what each holds, what a person can do at its end, its exit check, what runs in parallel in which track, the critical path, and where the 116 packages without a milestone go (by area or by rule, with the exceptions named). Then throughput: with the procedure of `06` and the machines we have, how long does your plan take, what limits it, and what would you change in the procedure or the machines so that it does not take years, without giving up what the reviews protect.
6. **Risks.** What is most likely to sink this, and what in your plan finds out early.
7. **Questions for the owner.** Only what the owner alone can decide, each with your recommendation.

## Your lens

Every planner covers all seven. Each goes deepest where its lens points, and the lead expects the other two to be thinner there:

| Planner | Deepest on |
|---|---|
| `astra` | the agent itself and the orchestration around it: how work is given, scheduled, verified and trusted; memory and context across threads, agents and machines; what a mission is and how it ends. And section 5's dependency order: no package may need something that comes later. |
| `carbon` | the joined system: the flows across multiplexer, ssh, mesh, boards, files, MCP and guests; what the person sees and does; safety and extension across all of it. Section 1 is yours to make concrete. |
| `glm` | completion: sections 3 and 5. The surfaces a person touches (terminal, desktop, phone, editor), release and upgrade, tests that cannot be passed by a hollow implementation, the build procedure and its throughput, and whether each size and each milestone is believable. Be the one who says what will not fit. |

## End your turn with

The file path; which area files you read whole; the five decisions you hold most strongly; how many new and how many changed packages you propose; and your one-line answer to "when is Seam complete, and what is the first thing a person can use".
