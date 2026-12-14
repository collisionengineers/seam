# Phase 4: the lead's rulings, and who writes what

The owner's instruction for this phase (2026-12-14): synthesise everything into one full plan with what is done marked; delegate by size of task (small models for mechanical pieces, Opus and Neon for harder pieces and review, Carbon, Astra and the lead for the bigger plans); then start the build. "Years is fine."

## Rulings

Where the three replies agree, that stands and is not repeated here. These settle what was still open after two rounds.

| # | Question | Ruling | Reason |
|---|---|---|---|
| R1 | Whose list is the base | `astra`'s list as it stands after its second round (646 packages, 2,177 needs). `carbon`'s and `glm`'s further folds are taken only where they remove a second owner of the same state | It is the only list whose graph was checked for cycles, missing IDs and needs that come later, and it found real breaks in the other two. With length no longer a reason to cut, a row that `astra` restored with a named test that the folded form loses stays |
| R2 | The new areas | 33 Missions and evidence · 34 Context and memory · 35 Project secrets · 36 Qualification, release and support · 37 The editor bridge | All three take the first four after the second round; the editor bridge is `carbon`'s `E1` to `E3`, moved to 37 |
| R3 | One owner for each kind of state | No second observation store, step-recovery table, project-memory store or milestone verdict. Missions extend `18`'s runner; lessons are typed posts on `31`'s board; a milestone has one exit decision | Scafforge's split authority, in all three Scafforge notes |
| R4 | Does mutable project code ever hold a secret | Two classes, set by a person when a secret is stored. **Protected** (the default): never reaches code the agent can edit. It is used only by the node on a connection it makes itself (a header, a fixed operation) or through an isolated endpoint (`35/S24`), as `astra` has it. **Fixture**: a development or test value the person declares disposable. It may be handed to one approved command, by descriptor where the program can take it and by environment where it cannot, with no network unless hosts are named, output scrubbed and marked as untrusted evidence. The approval binds the program's digest, the arguments and the tree's manifest; a changed tree asks again unless the person granted a pattern for the session. The card says, in these words, that the command's own code can encode or send the value. One new row for it in area 35, in M2, after the matcher and revocation rows and before `14/A11` | `astra` is right that no filter can tell whether output carries the value, so no claim of secrecy may rest on scrubbing. `carbon` and `glm` are right that a manager which cannot run a project's ordinary tests will not be used, and the secrets stay in `.env`. The class makes the person, not the model, decide which values may take that risk |
| R5 | Secrets across machines | No value is forwarded over the mesh in version 1: a use runs on the node that holds the secret, or that node runs the operation for a remote worker (`35/S19`). A machine that needs a fixture value of its own gets it from a person at that machine | A delivered copy cannot be taken back. Revisit after version 1 with what the field test shows |
| R6 | `.env` and example files | Denied to agents in every mode. First offer: exclude or refuse (`35/S23`); import once the vault exists; the import looks through Git history. An example file is readable once a person has marked that content safe; names and descriptions are always available from the committed manifest | No automatic exemption (`astra`); agents still learn what variables exist |
| R7 | The filtered copy of a project | Opt-in profile at M3a. Not on the path to the first agent | Conceded by `astra` |
| R8 | Device identity and pairing | Keep #71's split (`20/N1a`, `N2a`, `N5a` in M2; `N1`, `N2`, `N5` in M5) with one key store and one pairing implementation that the M5 rows extend. Done test: a client paired in M2 keeps its identity through the M5 upgrade, a revoked one stays refused, and local pairing confers no mesh grant | Moving the whole rows forward would demand the peer-expiry test before peer streams exist |
| R9 | Milestone labels | No new labels. M2 keeps one label with two exits written into the roadmap: the first local agent, then the rest. The checker of #71 orders M0, M1, M2, M3a, M3b, M4, M5a, M5b, M5c, M5, M6, M7, M8 and the plan uses exactly those | A label the checker does not know fails the check; the believability `glm` asked for comes from the inner exit |
| R10 | Complete | Version 1 is complete at M7, decided once by `36/Q20` on clean machines. M8 is depth after version 1, the Windows node included. Publishing is the owner's | Agreed by all three |
| R11 | The procedure of 06 | Unchanged: one author; two blind reviews by different families on the same head, each with its own checkout and test run; every finding closed; one final review of one pull request; a non-author lead merges. Changed: reviews are dispatched from a neutral brief as soon as checks are green (`02/B11`); a branch is rebased in isolation **before** the final review, never after approval; a track holds at most two green heads waiting for review; the heavy suites (fuzz, the browser matrix, soak) run nightly and a red nightly stops the track; the lead may put two or three adjacent rows of one crate into one pull request when together they are at most three days and each row's done test is kept, and no estimate counts on it | An approval names a head; rebasing after it changes what was approved (`astra`). Final review of several pull requests in one sitting is refused |
| R12 | Left out | Trust earned from past success as authority; automatic promotion of a lesson to an instruction; automatic merge; standing outward permissions; a copied engine in each repository; inference inside the node; our own language analysis; a vector index in the default runtime (a measured challenger at M8 only); a shared hidden scratchpad | Agreed, or unanswered after two rounds |

**For the owner** (the lead writes these into 05 as questions; nothing waits on them): Fable as a second final reviewer on tracks other than contract and safety; a third Linux build machine; the VS Code extension as an exception to "all Rust" (`37/E3`); external security review before wider distribution; porting code from mcode where a note names a file.

**Folded in:** pull request #71 (`plans/needs-check`) is merged into this branch at `0e1aad9`. Its grammar for package tables and the roadmap's package index is binding (`plans/README.md`, "Package tables and milestone lists"), and `cargo xtask check` verifies the result. Only the lead runs it.

## Who writes what

Every file has one writer. Nobody commits; the lead does.

### Step 1 · the final list (`astra`)

Write `plans/research/completion-final-list.md`: the plan's packages after the rulings above, as data the others apply without judgement.

- **Every new package and every changed package**, grouped by area in area order, new areas 33 to 37 included. For each: the complete row in the checker's grammar, ready to paste: `| ID (Mx) | package text · n days | crates | needs | done when |`. Needs are fully spelled IDs, comma-separated, `—` for none, ` (interface)` where that is meant. For a changed package give the whole new row and one line saying what changed.
- **Removed or renamed packages**, with where their content went.
- **The package index**: for each milestone label, the full list of IDs in it, old and new, in the form the roadmap's `## Package index` needs.
- **Per milestone**: what a person can do at its end, the exit check, and the order inside it (the levels of your §5), M2 with its two exits.
- **What your check says** about this final list: package count, needs count, cycles, missing IDs, inversions. Say how you checked.
- Apply R4 to R8 as written. Add the direct-use row of R4 and the editor bridge rows of R2 (`carbon`'s `E1`, `E2` in version 1, `E3` at M8 behind the owner's question).
- Close the open issues that are packages without rows (#34, #36, #38, #42, #45) and the follow-ups (#52, #54, #55, #72, #77 to #81, #83, #84): each gets a row or is named as folded into one.

Then write the two area files that are yours: `plans/areas/33-missions-and-evidence.md` and `plans/areas/34-context-and-memory.md`, in the template of `plans/areas/_template.md`, their package tables being exactly the list's rows.

### Step 2 · new area files (in parallel, start now)

| File | Writer | From |
|---|---|---|
| `plans/areas/35-project-secrets.md` | `carbon` | your design and `astra`'s `35/S*` rows, joined by R4 to R7 |
| `plans/areas/37-editor-bridge.md` | `carbon` | your `34/E1` to `E3`, renumbered |
| `plans/areas/36-qualification-release-support.md` | `glm` | `astra`'s `36/Q*` rows after its second round, your release and support material |
| `plans/06-build-process.md` and the build rules in `plans/02-repo-and-toolchain.md` | `glm` | R11; the checks all three Scafforge notes asked for ("what Seam must not repeat"), each as a rule a machine enforces, naming the package that builds it |

Write everything except the package table now: scope, design, what is better because the layers are one, tests, documentation, risks. Use `astra`'s IDs. When `plans/research/completion-final-list.md` exists, paste its rows for your area as the table; if a row is wrong, tell `astra` by `tmc msg send --to astra` and the lead, do not change it yourself. In 06 and 02 change only what the rulings and the notes call for, and leave the rest word for word.

### Step 3 · the existing area files (small workers, started by the lead once the list exists)

One worker per area file pastes the list's rows for that area: new rows added, changed rows replaced, removed rows deleted. No judgement, no rewording.

### Step 4 · the lead

`plans/04-roadmap.md` (milestones and the package index), `plans/05-decisions.md` (the rulings above, the owner's questions), `plans/README.md`, `plans/BRIEF.md` and `plans/00-vision.md` (the owner's additions of 2026-12-14), and `plans/07-completion.md`: every package in order, with what is merged and what is in review marked.

### Step 5 · check and review

`cargo xtask check` on the package graph (the lead). Then review by models that did not write the part: Opus and Neon on the new areas and the process files, a small worker comparing each pasted row with the list.

## End your turn with

What you wrote, what you are waiting for, and anything in the rulings you could not apply as written.
