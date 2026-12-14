# Review of the completion plan

You review one part of a pull request that changes the plans of Seam. You report; you do not fix. You change no file in the repository and you do not commit, push or use the network. Your review is your final answer, in the form at the end.

## What the pull request is

The owner asked for the tasks until the full completion of Seam, taking in two earlier systems of the owner's (mcode and Scafforge) and a local secrets manager: `plans/BRIEF.md`, items 35 to 38. Three planners proposed, argued two rounds, and the lead ruled: `plans/tasks/completion-4.md`, R1 to R12. The rulings are the brief you review against. A ruling is itself a finding only where it contradicts the owner's words in the BRIEF, an earlier decision in `plans/05-decisions.md`, or another ruling.

The base is `main` at `a951109` with the branch of pull request #71 merged in. `xtask/` is #71's code and is not under review here. What is under review is `plans/` and `AGENTS.md`. See what changed with `git diff a951109 -- <path>`.

## The parts

| Part | Files | Written by |
|---|---|---|
| A | `plans/areas/33-missions-and-evidence.md`, `plans/areas/34-context-and-memory.md`, and every package row that `plans/research/completion-final-list.md` adds or replaces in any area file (the rows only, in all of `plans/areas/`) | GPT (`astra`) |
| B | `plans/areas/35-project-secrets.md` and `plans/areas/37-editor-bridge.md`, without their package rows | Gemini (`carbon`) |
| C | `plans/areas/36-qualification-release-support.md` without its package rows, `plans/06-build-process.md`, `plans/02-repo-and-toolchain.md` | GLM |
| D | `plans/04-roadmap.md`, `plans/05-decisions.md`, `plans/07-completion.md`, `plans/README.md`, `plans/BRIEF.md`, `plans/00-vision.md`, `plans/03-documentation.md`, `AGENTS.md` | Claude (the lead); two sections of 05 ("Ideas taken from mcode", "What Scafforge and mcode taught") by Gemini |
| E | In the area files 10 to 32, the subsection "Added with the completion plan (2026-12-14)" at the end of each `## Design` section | Claude (Sonnet) |

You are told which part is yours. Read the other parts as far as you need them to judge yours.

## What to look for

For every part:

- **Contradictions**: between a file and the rulings, between two files, between an area's prose and its package rows, with `plans/01-architecture.md` and with the decisions in 05. Name both places.
- **Claims that are not true**: a number, a package ID, a file or a line that is not what the text says. Check, do not assume.
- **Things the owner asked for that are missing** (BRIEF 35 to 38, and the earlier items where your part touches them).

Part A, the rows: is each "done when" something a test can show, with an input and an observable result? Does a package use something it does not list under needs? Is a row more than three days of work for one author, or two packages in one? Does the milestone hold: can a person do, at the end of that milestone, what the row's test needs? For areas 33 and 34: does the design say enough for an author to build each row, and does any row or design make a second owner of state that another area already owns (ruling R3)?

Part B, area 35, adversarially: find a way a stored secret value still reaches a model request, a transcript, a recording, a log, an export, a guest agent, an MCP server, an extension or another machine, under the design as written. Find a way an agent reads `.env` content. Find a way the fixture class (R4) is used to get a protected value. Find what a person must do that they will not do, so that the secrets stay in `.env`. Each attack: the steps, and the sentence of the design that should stop it and does not. Area 37: does it keep to a thin overlay, with no code analysis of its own?

Part C: can each new rule in 06 and 02 be enforced by a machine as it is written, and does the package it names build that check? Does any change weaken what 06 required before? Is anything in 06 now impossible to follow on two machines with one cargo command at a time? Area 36: is there exactly one exit decision per milestone and one decision that version 1 is complete?

Part E: each paragraph describes one added package. Does it agree with that package's row (the row is the authority)? Does it claim anything that neither the row, the final list, the proposals in `plans/partner/` nor the rulings say? Does it name the right existing package or design section as what it extends? Is any added package of the area left without a paragraph?

Part D: does 07 agree with the area tables and with GitHub's state as stated? Do 04's milestone texts agree with the rows in them? Does 05 record each ruling correctly, and are the two sections on mcode and Scafforge supported by the notes in `plans/research/` (spot-check at least ten claims against the notes and say which)? Do README and BRIEF send a reader to the right place?

## Running the check

Your checkout is your own. One cargo command runs on this machine at a time, so run exactly this and nothing else with cargo:

`flock /tmp/seam-cargo.lock env CARGO_BUILD_JOBS=4 cargo xtask check --fast`

It begins with the plan check, which must print `652 plan packages checked.` Say what it printed.

## The form of your review

First line: `Review by <family> (<model>) of part <letters>, head <commit>` and, on a second line, `verdict: approve` or `verdict: changes needed`. If you stand in for another family's slot, the first line says so.

Then **What was run**, with the result.

Then **Findings**, numbered, most serious first. Each one: file and line; what is wrong; the other place or the input that shows it; what would close it. A finding without a file and line is not a finding. Do not report style, and do not report what you would have designed differently where the rulings decided it.

Then **Checked and found sound**: what you verified, so the next reader need not.
