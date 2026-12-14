# Added by the owner on 2026-12-14: examine Scafforge too

**The owner's words:** "have them take a look at scafforge too … this one was what mcode was initially built under but there's many iterations of it / issues."

Scafforge is the owner's system for generating a repository together with the agents, skills, tools, tickets and workflow that then build it. mcode was built under it (`references/mcode/.opencode/`, `tickets/`, `.scafforge-audit/`, `diagnosis/`). It went through many iterations and it had many problems; both are the reason to read it. Seam plans the same ground natively: workflows (`18/T9`, `18/T10`, `18/T18` to `T21`), boards and tickets (area 31), the build procedure as a workflow file (`31/S2`, `plans/06-build-process.md`), blind review (`27/K4`), worktrees (`18/W*`), skills and profiles (area 16).

## Where it is

Seven repositories, read only, under `references/scafforge/` in this worktree (ignored by git; the same trees as `/home/rowan/scafforge/`):

| Repository | What | Slice of |
|---|---|---|
| `scafforge-core` (277 commits, 2026-03-15 to 2026-05-05) | the engine: the skill bundle (`skills/repo-scaffold-factory`, `scafforge-audit`, `scafforge-repair`, `scafforge-pivot`, `ticket-pack-builder`, `opencode-team-bootstrap`, `handoff-brief`, `agent-prompt-engineering`, …), templates, validation scripts, `USERGUIDE.md`. Its git history is the record of the iterations: read `git log` and what the "Harden …" commits changed and why | `astra` |
| `scafforge-archive` (3,040 files) | the history: archived audits of generated repositories (GPTTalker, spinner, glitch), diagnosis plans, the recovery plan, the "9-phase attempted fix", superseded plans, session analyses, mined reference material on autonomy and validation | `glm` |
| `scafforge` (the front door: `docs/`, `docs/plans/`, `docs/known-issues.md`, the v2 release plan pack, `workspace/`), `scafforge-orchestration-backend` (worker dispatch, router, repo truth, projections, jobs, billing, security), `scafforge-control-plane`, `scafforge-spec-factory`, `scafforge-content-studio` | where it was going: the ecosystem, the backend that was to run it, the operator's client, the idea-to-brief factory | `carbon` |

Skim outside your slice as you need; map only your own.

## Write `plans/research/scafforge-<your name>.md`

1. **What it is and how it works**, for your slice, with `path:line` (paths from the repository's root, the repository named).
2. **The iterations.** What changed from one to the next and what problem each change answered. Which problems came back after they were "fixed", and how often.
3. **The problems, by cause.** Not a list of bugs: the causes. Why did a system with stage gates, write leases, verification states and deterministic smoke tests still produce repositories whose tickets were all done and whose programs did not work (`plans/research/mcode-glm.md` has mcode's side of this)? Which of the causes were the weak models it was built for, which were the design, and which would bite any system that lets agents report their own work, Seam included?
4. **Concepts against Seam.** The same table as for mcode: concept, where Seam plans it (file and package ID) or that it does not, verdict (*already there*, *improves a planned package*, *new*, *leave out*) with the reason. Scafforge's central idea, a generated operating layer per repository, deserves a direct answer: should Seam be able to set up a project (profiles, skills, workflow, board, checks) for a new repository, and if so what is the smallest honest form of it?
5. **What Seam must not repeat**, as checks: each one a rule a machine can enforce or a test, and where it would go (`02`, `06`, `xtask check`, a package's "done when", the workflow runner).
6. **What you did not read.**

Same rules as before: write only your own file, no commits, no builds or scripts run (read them), no network, nothing changed under `references/`.

## Then

Go on with phase 2 (`plans/tasks/completion-2.md`). Your proposal takes Scafforge in: section 2 becomes "From mcode and Scafforge", and section 3 answers whether Seam's build procedure and its workflow runner would have caught what Scafforge's did not.

## End the Scafforge turn with

The file path; the three causes you rank highest; the one Scafforge concept you would most want in Seam and the one you would most want kept out.
