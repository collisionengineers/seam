# Task for carbon, phase 1: examine mcode, slice "safety, tools and extension"

Read `plans/tasks/completion-common.md` first, then `plans/README.md`, `plans/00-vision.md`, `plans/01-architecture.md` and `plans/04-roadmap.md`.

## Your slice of mcode

| | |
|---|---|
| Crates | `mcode-security`, `mcode-tools`, `mcode-mcp`, `mcode-plugins`, `mcode-skills`, `mcode-llm`, `mcode-config`, `mcode-git` |
| Specs (`/home/rowan/mcode/specs/`) | 05, 06, 10, 11, 14, 18, 20 |
| Also | `docs/llm/`, `examples/config/`, `.system_prompt_backup.txt` |

Everyone may skim `/home/rowan/mcode/README.md`, `AGENTS.md`, `docs/spec/CANONICAL-BRIEF.md`, `docs/architecture/` and `specs/01-architecture-overview.md` for the whole picture. The other two slices belong to the other planners; you need not map them.

## Seam's side

Compare with these plan files above all: `areas/15`, `16`, `17`, `18` (the worktree packages), `19`, `29`, `32`. Read others as the comparison needs.

## Write `plans/research/mcode-carbon.md`

1. **What is there.** For each crate or part: what it does, its main types and flows, with `path:line`. Real, partial or stub, judged from the code and its tests.
2. **The concepts worth knowing.** Every idea in your slice that is more than ordinary plumbing: what problem it solves, how it works in mcode, how far it got. Do not stop at the well-known ones; the owner called mcode's concepts interesting, so look for what is unusual.
3. **Each concept against Seam.** One table: concept, where Seam already plans the same thing (file and package ID) or that it does not, and your verdict: *already there*, *improves a planned package* (which, and how), *new* (which area it would join, or that it needs a new one), or *leave out* (why). Where Seam's plan is the better one, say that too.
4. **What went wrong in mcode.** What its own diagnosis, audit and stub records and the code show about why parts did not finish or cannot be trusted, and what Seam's plan or build process should do so that the same does not happen.
5. **What you did not read.**

No length limit; completeness matters more than brevity, but no filler.

## End your turn with

The file path, the five concepts you would most want in Seam with one line each, and the one thing in Seam's plans you now think is wrong or missing.
