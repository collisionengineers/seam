# 04 · Roadmap

The order of the work, what each milestone delivers by itself, what must be proven before we build on it, and how the building is organised. Work packages are named `area/ID` (for example `11/S2` is package S2 in [areas/11](areas/11-node-and-store.md)).

No dates. The unit is the work package (one agent, one worktree, one to three days) and the milestone (usable by itself). How fast milestones pass depends on how many tracks run at once, which is the owner's choice of agents and budget.

## Version 1

**Version 1 is milestones M0 to M7**: a Linux node with multiplexer, native agent, teams, guests, mesh and ssh, a terminal client, and the desktop app on Windows. M8 and the Windows node come after.

**Complete means one decision.** Version 1 is complete when `36/Q20` says so at the end of M7: a person on clean machines installs it, does the journeys of every milestone and finds the release what the plans say ([areas/36](areas/36-qualification-release-support.md)). M8 is depth after version 1, and `36/Q22` qualifies what M8 turns on. Every package of both, in order and with what is already built marked, is in [07 · Completion](07-completion.md). Publishing is the owner's.

**M3 is two milestones, M3a and M3b** (owner, 2026-12-07, [05](05-decisions.md#answered-on-2026-12-07) N23 and N24): M3a is boards, artifacts, local worktrees and core teams, so that what the owner asked for comes first; M3b is the MCP client, provider logins, extensions and undo. Build capacity (`02/B1`, issue #35, and `18/W3a`) is a gate on the new scope, stated once in N24: the delivery milestones do not move (`02/B1` is M0, `18/W3a` is M2), no package of the scope added on 2026-12-07 is assigned before #35 is closed, no M3a package of that scope before `18/W3a` is done, and `14/A12` (M2) may run beside `18/W3a`. Where another plan file says M3 for a team, board, worktree or artifact package it means M3a; where it says M3 for extensions, the MCP client, provider logins or undo it means M3b. The lists below say which is which.

## Gates: prove these before building on them

The reviews asked for three proofs before the architecture is frozen. Each ends with a written record in `docs/src/decisions/` with its measurements. If one fails, the plan changes there and not six milestones later. A gate passed by a prototype proves the design, not the product: each also names the production packages whose own checks must pass later.

| Gate | Proves | Packages | When | If it fails |
|---|---|---|---|---|
| **G1 Commit** | with one committer validating against staged state: an acknowledged change is durable, each operation commits at most once, a retry gets the first result. Cases: accept input; turn end → mail → wake; task claim; two competing approval answers and two competing claims in one batch; duplicate keys in one batch. Faults: torn and dropped writes, failed sync, crash between sync and reply, a corrupt record in the middle. A started outside effect with no outcome is a separate case and must come back as *unknown* | `11/S2`, `S2a`, `S2b`, `S2c`, `S2d` | M0 | the same contracts on an embedded transactional database as the journal (compared in S2d; a C database only if the owner allows it, [05](05-decisions.md) O5) |
| **G2 Link** | two unprivileged processes (real Linux and real Windows) behind simulated NATs: an authenticated, end-to-end encrypted connection through a TCP/TLS relay; wrong peer keys refused; simultaneous dials settle on one link; direct upgrade and fall back; and, measured, whether a live stream survives the switch | `20/N0` | M0–M1, decided before the relay and path-switching packages (`20/N8`, `N9`, `N13`) are designed. Direct links between machines that can already reach each other (M5a, `20/N1` to `N4`) need only the gate's first part, an authenticated direct link, and do not wait for the rest | if only the *switch* fails: reattach-only transport, which is already the promise. If the relayed connection or peer authentication itself fails: M5 is blocked and the transport is redesigned; there is no fallback under that |
| **G3 Confinement** | on every machine configuration we support (full kernel features; no user namespaces; an older Landlock; WSL2): a command run for an agent cannot write outside its folders, read the node's state or secrets, use a descriptor it was not given, reach the node's socket, reach the network under `none`, or outlive its agent; a swapped link between check and open does not get through; where a feature is missing, the profile that needs it is refused | `17/F3`, `F6`, `F7` | M2, **before the first tool that acts for a model is switched on** | that configuration runs only profiles it can enforce (in the worst case: ask for everything, no unattended agents) and says so; the sandbox design is revisited for it |

"Two clients on one pane and one agent" (sizes, input order, per-person drafts from two devices, a slow client, the input lease, a client that never takes its clipboard events) is not a gate, because its rules are settled; it is a **joined prototype** at the end of M1 and an exit check of M2 on the production packages.

Twelve more spikes decide a choice or find a problem early:

| Spike | Decides | Package | When |
|---|---|---|---|
| Emulator | keep the `vte` parser or write ours; rows-of-runs or damage rectangles on the wire | `12/M1`, `M2`, `M6` | M0 |
| Holder | whether panes can outlive the node through a separate process that is the only PTY reader, and what it costs per byte | `11/S11` | early M1; if it passes, planned handoff and restart through it (`11/S12a`, `11/S13`) follow in M1 so the people and agents building Seam inside Seam keep their panes across each new build; take-back after a crash (`11/S12`) is hardened in M2 |
| Guests, early | can a Rust node wake a Claude Code lead that is idle, deliver to a busy one, and exchange two matched turns with each of the five vendor CLIs in its own interface, with one final report, an approval and a denial, and a person taking over | M1 fixtures and guards in `19/G1` and `19/G2`, then the M2 harness in `19/G21`, Claude and Codex in `19/G22`, pi in `19/G9a`, agy and independent opencode 1.x and 2.x probes in `19/G23` before `19/G12` and `19/G13` | end of M1 to M2, long before the cutover depends on it |
| Desktop toolkit | which Rust GUI toolkit for Windows, and which candidates build for Android | `22/D0` | M1 |
| MCP wire | compare `rmcp` and our Rust boundary on both eras before production implementation | `29/MC1` | M2, prepare for the M3b client |
| Extension by a model | can an agent write a working extension in one turn from the SDK and one example | `16/C10` | M3b |
| Before-images | measure durable capture, dedupe and retained bytes before choosing undo budgets | `30/H1` | M3b, on the agent track after the native file tools |
| Git checkpoints | cost of a baseline and post-build diff and pin under the capture limit | `30/H34` | M7, before coarse undo and fork with files |
| Workspace copies | compare bounded copies and qualified copy-on-write on Linux and WSL2 filesystem placements | `30/H14` | M8 |
| Staged shell | measure costs and define visibility, Git, publication and background semantics | `30/H12` | M8 |
| ssh wire layer | a maintained library or our own, after the owner's answer | `21/S9` | before M7 |
| Git isolation | what an author's sandbox may write of a shared Git directory; whether a per-worktree view can be proven or the isolated clone is the default; the disk the clone costs | `18/W0` | M2 to M3, before `18/W1b` claims a protected profile |

## Milestones

Each row says what a person can do at the end that they could not do before.

### M0 · Foundations

Repository, toolchain and rules ([02](02-repo-and-toolchain.md)); the book skeleton and generators ([03](03-documentation.md) X1 to X9); protocol core (`10/P1` to `P7`); journal, committer and node skeleton (`11/S1` to `S5`, gate G1); the capability type, the item and thread types, the loop against the fake provider, and the broker interface with a fake broker (`17/F1`, `14/A1`, `A2`, `A4`); the fake model provider (`15`); build capacity (below); the emulator's grid and parser with the trace corpus (`12/M1`, `M2`); Windows CI for the crates that exist (`24/W0`); gate G2 started.

**Build capacity** is planned here because it sets the pace before any milestone does: this machine has 8 cores and 12 GB, and several agents each compiling the workspace in their own worktree will exhaust it. M0 sets up a shared compiler cache (`sccache`), one shared dependency build per toolchain, a limit on how many agents compile at once (a lock the `xtask` build wrapper takes, `02/B1`; it admits only commands run through `xtask`, so a bare `cargo` is held by the machine rule of `AGENTS.md` until `18/W3a` admits Seam's own build commands in M2), a jobs cap that follows the machine's memory (a memory limit on a build is the control group of `17/F7`, applied by `18/W3c` in M2), and measures how many building agents the machine carries. More than that needs a second Linux machine ([05](05-decisions.md) O15). M0 delivers the lock and the four-job limit; what remains is #35's measurement and `18/W3a`'s slot for each controlled build command (M2), and those two are the gate of N24 on the scope added on 2026-12-07.

**Usable as:** nothing for a user yet. For builders: `seam node` starts, a test client attaches to a fake object and resyncs correctly, the journal passes the fault suite, the corpus replays.

**Exit check:** gate G1 passed; both reviewers sign off the protocol core and the journal contract. From here the tracks share one vocabulary.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

60 packages. A builder can replay the protocol and terminal traces, boot the node and exercise durable commits under faults. Close #35 for N24. G1 requires the four cross-object oracles, torn writes, idempotency and recovery across versions, comparison with the database journal, the store follow-ups and two independent reviews of the contract. Verify the book, package inventory, static build and failing controls. Begin G2 alongside.

### M1 · Multiplexer and terminal client

`seam-vt` complete for the first tier of programs; panes, sessions, windows, layouts, size policy, grid sync, recording, command blocks (`12`); the terminal client's compositor, input, copy mode, prompt (`13`, without agent panes) and the view-model substrate and presence its chrome needs (`23/V1`, `23/V2`; `23/V3` follows in M2 and the team views in M3a and the nodes view in M5); the easy-multiplexer parts of [areas/26](areas/26-interaction-design.md) (`26/U1` to `U5`: menu, mouse, tab bar, presets); holder spike, planned handoff and planned restart (`11/S11`, `S12a`, `S13`); desktop toolkit spike (`22/D0`); gate G2 decided; the two-clients prototype; the guest probe fixtures and input guard (`19/G1`, `19/G2`) ahead of the M2 installed-version probes.

**Usable as:** a small, fast multiplexer that needs no manual: mouse, tabs, a menu, an overview. Detach, attach from two terminals, splits and floats, scrollback and search. Panes survive a planned restart if the holder spike passed; a crash still ends them until M2.

**Exit check:** differential tests against tmux pass on the corpus or every difference is listed with its reason; the installed version of each of Claude Code, Codex, pi, opencode and agy completes a scripted session in a pane (this proves those versions and those sessions; the nightly adapter tests in M4 are what keeps proving it); targets for memory, attach and echo are measured and written into [02](02-repo-and-toolchain.md).

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

46 packages. Use the multiplexer with two clients, split, detach, reattach and preserve panes across a planned restart on a qualified holder. Close G2 with the recorded network decision. Require clean-home installation, the two-client prototype, explained differential results, the O4 decision, five installed CLI smoke runs, U16 and Q25 against the 02 budgets. Crash take-back is M2.

### M2 · The native agent  (parallel track from M0)

In this order inside the milestone, because nothing that acts for a model may come before what confines it:

1. Rules and modes, the real broker with file access by handle, the baseline sandbox, cgroups (`17/F2` to `F4`, `F6`, `F7`): **gate G3**. Network inside the sandbox is `none` or `all` until M4; a profile that asks for an allow-list before then is refused, never widened.
2. Configuration layers, profiles, trust (`16/C1` to `C5`, with `17/F10` first because C2 needs it) and approvals as objects (`17/F5`), which the model layer's credentials and scheduler need; then the model layer with three provider families (`15`; its budget hook is wired when `17/F9` exists in M3a); the loop and threads (`14/A3`, on `14/A1` and `A2` from M0); then the real tools and `seam exec` (`14/A4a`, `A5`, `A10`), with the build-slot admission of Seam's own `shell` calls and their controlled environment (`18/W3a`, `18/W3c`, after `02/B1`) and, once F3, F6 and F7 exist, the Git-isolation spike (`18/W0`); and `todo` and `ask` (`14/A12`: a question to a person, answered from any client, on `17/F5`; it may run beside `18/W3a`, N24).
3. Agent panes and the composer in the terminal client (`13`, `26/U6` to `U9`, `U13`, with `23/V1` to `V3` and `V6`): `/` commands, `@` mentions, modes, the queue; command hooks (`16/C6`, `C7`).
4. Take-back after a crash through the holder (`11/S12`).
5. Finish the existing `15/L13` Gemini route after the three text families. The MCP wire spike can use fixtures. The catalogue, shared login foundation and production MCP client belong to the M3b agent track.
6. `14/A12`: `ask` with one or many questions, answers saved per person and sent once, so an agent can ask a person and the turn waits. The artifacts of [32](areas/32-artifacts.md) are built on it in M3a.

**Usable as:** a coding agent that outlives its terminal. Start `seam` in a project, give it work, close the terminal, reattach from another, watch it from two clients, answer its approvals. A first desktop preview over a local connection can follow here (`22/D1`, `D5`). Its one-node pairing uses local device identity, grants and enrollment (`20/N1a`, `N2a`, `N5a`) and direct device TLS (`10/P5a`).

**Exit check:** the two-clients check on the production packages (including two windows with different size owners, and a client that does not read its clipboard events); the agent task suite passes with two providers; the usability pass of `26/U16a`; the fault suite covers every commit point of a turn; a worker's `ask` answered from a second client arrives once, also after a node restart (`14/A12`); the escape suite passes on every machine configuration we support; a person uses it for a week of real work and the findings are fixed.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

98 packages.

**First local agent.** Use the prerequisites of `13/T17` as the first cut within M2. Start a protected local project, edit a file, run an admitted test, answer from another terminal and continue after a restart. G3 and the unmanaged-secret check precede the first real tool. Require a successful supported profile and explicit refusal on inadequate hosts. Verify one real route, and replay of the recorded exchange of the fake provider (`15/L2`), which the prerequisites of `13/T17` contain, including the same normalized request through standalone exec. The replay tooling of `15/L12` belongs to the full M2 exit below. No access to private operations is needed for this exit.

**Full M2.** Now a user can import or exclude project secrets, request a named operation, deliberately use a disposable test fixture, pair the Windows preview and sustain a week of work. Pass production two-client races, the replay tooling of `15/L12` over the committed corpus, every turn recovery boundary, secret rotation and loss, the first live two-family task suite, guest probes, W3a and W3c, the escape suite and U16a. Resolve the week’s findings. Require S25 before A11. No additional milestone label.

### M3a · Native teams, boards, artifacts and worktrees

The first half of the former M3 (N23). In this order, because the owner decided that build capacity comes before the rest of the new scope (N24) and that what they asked for comes first:

1. **The gate (N24):** `02/B1` (issue #35, M0) is closed and `18/W3a` (M2, a slot for each controlled build command) is done before any M3a package of the new scope is assigned.
2. **The first slice of boards** ([areas/31](areas/31-work-and-context.md)): `27/K1a`, `15/L25` and `31/A1` to `A10`, in the order of their needs. The slice needs no `18/T` package and no `23/V4`; it needs `23/V1` to `V3` (`A5` amends V3; `A7` needs V1; `A8` needs V2). `31/A1` creates `seam-team`; `K1a`, `A1` to `A6` and `A10` are team-track packages that run ahead of `18/T1`, `A7` and `A8` are surface-track. The artifacts' first slice (area 32) and the local worktrees can start beside it.
3. **Core teams, artifacts and local worktrees**, in parallel: teams and the tree, spawn with or without panes, fork, mail, wait, tasks (`18/T6` needs `31/A1`), reports and roll-up, jobs and swarms, limits down the tree, budgets by reservation (`17/F9`, integrated into the scheduler by `15/L5a`), approval routing through the team (`18/T1` to `T8`), the team tree, mail and jobs view models and the usage view (`23/V4`, `V5`), "needs you" notifications and pane replay (`23/V7`, `V8`), the overview on one node and team layouts (`26/U10`, `U11`; the two-node form of the overview waits for `13/T11` at M5; local agent and task mentions use `26/U8a`); how agents work together: mail attachments, branch hand-over, the shared folder, edit awareness, reading a teammate's pane and the wake budget (`27/K1` to `K8`, `K11`, `K13`). Area 32's packages `32/A1a` to `32/A4` (what an agent publishes for a person, a card, an artifacts list, questions answered through the one save and send method of `14/A12`, *Paste answers*, the read-only preview in the system browser, the opt-in browser test, and the scenario that is area 32's exit check; they need `14/A12` from M2 and `27/K13`, and nothing from M4 or later) and the `18/W` packages that area 18 assigns to M3a (`18/W1a`, `18/W1b`, `18/W1c`, `18/W2a`, `18/W2b`, `18/W2c`, `18/W2d`, `18/W2e`, `18/W3b` and `18/W5`, with the Git-isolation spike `18/W0`, M2 to M3, whose result gates `W1b`'s protected profile) are listed in those areas. Durable team wake receipts allow Events delivery in M3b.
4. **The packages that join boards to teams and worktrees,** each as soon as its needs are done: `31/B1` after `18/T1` and `18/T6`, `31/B4` after `18/W1b`, `18/W1c` and `18/W2a`, `31/B2`, `B3` and `B5` after their own `A` packages.

The worktree lifecycle of [18](areas/18-orchestration.md#worktrees-review-checkouts-and-build-space) is the `18/W` list of item 3, with `18/W3b` (quota status and cache budgets; `18/W3a` and `18/W3c` are M2). `27/K4` needs K1, W1b and W2b instead of M4's `18/T11`, so no package of this worktree scope needs one of M4. The gate of N24 applies as item 1 states it. Hard byte limits exist only on a host set up for builds with a tested quota; elsewhere `seam host capacity` says `unbounded / admission-only` ([05](05-decisions.md) N30, N31).

**Usable as:** a lead with native workers. One agent plans, spawns three workers that share its context, collects their reports, has a reviewer on another model check the result. Fifty agents on one machine. A person and their agents share one board: tickets with checklists and a "done when", a message board, attached files and images that agents can read and see, questions with options and a recommendation, one list of what waits for the person, and nothing lost to a restart.

**Exit check:** the team primitives, exercised as scripted native teams in each shape we use (plan → implement → review → fix; fan out and combine; debate with a judge), on the fake provider and once with real models. Workflow *files* and their durable runner are M4. One scenario per role the owner named, each with something only that role can get wrong: a controller with competing demands from two teams; a lead; a sub-lead whose team's results must roll up correctly; a planner; a reviewer that must find a planted defect by itself; a worker; a one-shot subagent. The soak test (hours of a scripted team under client disconnects and node kills) ends in the modelled state. One worktree scenario on the fake provider with temporary Git repositories: `spawn --worktree auto` starts an agent in a leased checkout in one step and reports its path; two reviewers of the same exact SHA submit blind, with the other reviewer and the requester holding ordinarily valid read grants, and the verdicts are released together; each review checkout is then reaped with its reviewed commit still retrievable and its history readable; a restart between any two steps leaves one verified lease or a visible unknown; an author tree whose work is not preserved stays with its blocker, and a squash merge outside Seam does not resolve it; `seam host capacity` shows `unbounded / admission-only` where no quota is proven. Not claimed at M3a: other nodes (M5), provider evidence (M4), and protection from a process Seam did not start. **A day of real work on one board, and `31/A10` passes** (the sentences of "what the operator gets" end to end, with the board read in under a second). **Runs as:** the team shapes and the seven roles are the done tests of `18/T1` to `T8` and the roles table of area 18; the seven collaboration scenarios are `27/K11`; the soak test is `11`'s, run with a scripted native team under client disconnects and node kills; the board script is `31/A10`; `26/U16b` is the usability check. The exit checks of the artifacts and worktree packages are in areas 32 and 18.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

93 packages. After N24, run a native team on boards and leased worktrees, share an artifact, prepare an optional checked outcome and retrieve scoped decisions. Verify the three team shapes, seven roles, independent blind verdicts, review cleanup with preserved commits, real-board day, restart and artifact scenario. Check revocation on the next prompt, the 50-agent soak against an independent reconstruction and the hosting comparison. A missing quota is shown honestly. Workflow files follow in M4.

### M3b · The agent's reach: MCP, logins, extensions, undo

The second half of the former M3 (N23), on the agent track. It follows M3a: `15/L20` needs the budget gate and the usage view (`17/F9`, `23/V5`) and Events delivery needs the durable team wake receipts, all M3a. Packages that need nothing M3a has not yet built can start while M3a's team packages finish.

On the agent track: the extension host and SDK, extensions as sandboxed processes, the model-written-extension spike (`16/C8` to `C10`), the MCP profile handoff and pickers (`16/C11`) and the extension budgets (`16/C13`). `16/C12` (first-party extensions) needs `18/T14b` and is M4.

- `15/L15`, `15/L15a`, `15/L15b`, `15/L15c`, `15/L16`, `15/L17`, `15/L17a`, `15/L17b`, `15/L18`, `15/L18a`, `15/L18b` deliver catalogue routes and the login foundation for the MCP and provider clients that first need them here.
- `15/L20` uses the team budget gate and usage view for account quotas. `15/L22` proves OpenRouter's documented PKCE flow and a real request using the resulting account key.
- After G3 on the agent track, `29/MC8`, `29/MC8a`, `29/MC8b`, `29/MC8c`, `29/MC8d`, `29/MC8e`, `29/MC8f`, `29/MC8g`, `29/MC8h`, `29/MC9`, `29/MC10`, `29/MC10a`, `29/MC11`, `29/MC11a`, `29/MC11b`, `29/MC11c`, `29/MC11d`, `29/MC16` make native threads MCP consumers. Finish C11 with the existing composer picker contracts. Durable team wake receipts allow Events delivery in this milestone.
- `30/H2`, `30/H3`, `30/H4`, `30/H5`, `30/H6`, `30/H33` add exact native undo, its guarded preview and purge after the normal tools. `30/H8` gives a small read-only view from the existing thread item index.

**Usable as:** native agents that use MCP servers, sign in to providers with OAuth where the owner has allowed it, can be extended by a model-written extension, and can undo their own file edits.

**Exit check,** each with the package whose done test is the entry: a catalogue that boots offline and rejects a bad update (`15/L15`), and a refresh intent that recovers without spending a stale token (`15/L18a`). The live OpenRouter sign-in and stream (`15/L22`; it needs the owner's OpenRouter test account, which the owner provides through an `owner` issue before the run, and a skipped live run does not close the exit), shared account quota (`15/L20`), five-revision client conformance (`29/MC8` to `MC8h`), task restart (`29/MC10`) and event cursor recovery (`29/MC16`) pass. The extension scenario is `16/C10`: a model is asked for a gate and a tool with only `seam ext new` output. Undo captured file-tool edits after a crash and refuse an outside edit (`30/H3` to `H5`). Read a retained native thread page with current redactions and no live effects (`30/H8`). `26/U16c` runs its short pass on the pickers and the history view.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

51 packages. Use provider login, offline catalogue, skills, extensions, undo and a native MCP client. Check token refresh across restart, failed catalogue updates, rejected hooks, both client eras and grants, task wakeup on replay, a conflicting undo, purge through a summary and read-only archive transfer. Pass the named provider and extension scenarios, U16c and Q10 with separate replay and live evidence.

### M4 · Guests and cutover

Guest bridges, screen and structured, in the order set in `19`; the two-era MCP server with today's tool names; workflow files with a durable runner, and worktrees in workflows and for guests (`18/T9` to `T11`, over the lifecycle of M3; today's files run unchanged); network allow-lists (`17/F8`); survey, resources, cleanup, doctor, settings (`18/T12` to `T14c`); import from tmc 0.2.0 and side-by-side running (`25`); attachments for guests (`27/K9`); the Android app's first version as the cutover's real project (`28/R0` to `R8` and `R12`).

- `18/T18`, `18/T19`, `18/T20`, `18/T21` extend the durable runner with runtime step selection, pause/resume, mid-run input and job logs/tree reads.
- `18/W6` adds optional provider evidence for squash-merged author trees, read through the GitHub link that `31/S1a` defines (W6 needs `31/S1a` and has no connection of its own); `18/T11` builds workflow use of worktrees, review, resume, cancellation, qualified guests and the brokered `worktree commit` over `18/W1b`, `W2a` and `W2b`; `18/T14c` adds worktree findings to `leftovers`.
- `31/B6` gives guests the board through the board role's MCP manifest, `28/R5a` and `28/R5b` put the board and its questions on the phone, and `31/B7` exports a board on demand. `31/S1a`, `S1b`, `02/S2` and `31/S2` run Seam's own build on boards: GitHub is linked read-only through the GitHub link that `31/S1a` defines (`18/W6` uses the same connection), no new GitHub issue is made after the cutover (N15), and the review verdicts are held until both reviewers have submitted and then published together (N16). The change to [06](06-build-process.md) is a prerequisite of `31/S2`. `16/C12` (first-party extensions) is here, because it needs `18/T14b`.
- `29/MC2`, `29/MC2a`, `29/MC2b`, `29/MC2c`, `29/MC3`, `29/MC4`, `29/MC5`, `29/MC5a`, `29/MC5b`, `29/MC6`, `29/MC6a`, `29/MC6b`, `29/MC7`, `29/MC12`, `29/MC12a` give guests the legacy tools and the full negotiated server, with both OAuth discovery patterns tested on loopback. Standard MCP tasks follow the same dynamic run.
- `29/MC13`, `29/MC14`, `29/MC14a`, `29/MC14c`, `29/MC15`, `29/MC16a`, `29/MC17`, `29/MC17a` add App serving and client text fallback, Events and Skills, and the richer Seam operations after the underlying team packages.
- `19/G15`, `19/G16`, `19/G16a`, `19/G16b`, `19/G16c`, `19/G16d` qualify Codex subscription, opencode structured and fallback tiers alongside the pinned guest adapters.
- `28/R12` puts an artifact's card on the phone and opens its questions in the one question sheet `28/R5b`, saved as you tap and sent once; with the app open, no push before `28/R11` and `28/R11b`, M5 ([32](areas/32-artifacts.md)).
- `15/L19`, `15/L23`, `15/L24`, `19/G18`, `19/G19` implement subscription switches and prepare public SIWC and the official Copilot guest. Fake-issuer or fake-driver tests can run before owner decisions. Live use is individually gated.

**Usable as:** a replacement for tmux-controller for local work. A Claude Code lead runs a team of Claude, Codex, pi, opencode and agy teammates on the Rust node, with the same tool calls it makes today.

**The real project of the cutover** (owner, O13) is an Android controller app for Seam ([areas/28](areas/28-android-app.md)), built by Seam's own teams through the procedure of [06](06-build-process.md) during the two weeks in which Seam and tmux-controller 0.2.0 run side by side. It reaches a node over a network that already works; the mesh comes with M5.

**The cutover is a decision, not a date.** It is local only, for the vendor CLI versions that were tested, after the owner signs off a rehearsal on a real piece of work; tmux-controller 0.2.0 stays installed and usable beside it, and the way back is tested ([areas/25](areas/25-migration.md)). Work on other machines, in the cloud and through the desktop app moves at its own gates (M5, M6, M7). A path that only works by hand does not close its parity row.

**Exit check:** the parity list (`docs/parity.md`) has no open row for local work, each closed by a deterministic test and, where it claims something about a vendor's CLI, a dated live result with the version it was run against (a skipped live test does not close a row); the plugin rows of [areas/19](areas/19-guest-agents.md), "The plugin and MCP, both ways" (Claude Code and agy leading with the plugin as installed today; guests as teammates; a mixed team); evidence for the five vendor paths, the old MCP tool schemas, a nested team, approvals, wake, a durable workflow and a worktree; the rehearsal in `25` (move, work, roll back, move again) passes; the escape suite passes with guests inside the sandbox. Add mixed-era server conformance on loopback, a dynamic run that pauses and restarts with inbox input, the same run through standard tasks and the Seam extension, and standard text with App availability on the Seam client, alongside an authorised `ui://` read by a capable host. Record Codex and opencode results in the migration rehearsal. Verify unapproved subscription switches stay off. A guest lists the board tools (`31/B6`) while the 36 legacy schemas stay byte-identical, and importing the plans' packages into a board twice changes nothing (`02/S2`). The review procedure of 06 runs on a board end to end (`31/S2`'s test: an imported ticket, one verdict, a restart, the second verdict, one publication, a plan-changing owner answer followed through its pull request).

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

119 packages. Run mixed teams, guarded workflows, MCP in both directions and the local cutover trial. Start Android R0 at entry. Keep 0.2.0 available for two weeks under O13, using disjoint clones and one allocator per project. Require the Android day and recovery, the real guest matrix, G3's follow-up, negotiated MCP and legacy parity, protected database diagnostics, migration and rollback, interrupted mission recovery, neutral reviews and a current-head publication under 06. Close only with the owner’s witnessed local move, reversal and second move at 25/X7. Switch work tracking under N15 and N16 only there; N17 took effect at M3a.

### M5 · Mesh

M5a static peers and direct links, remote panes and agents, reattach; M5b coordinator, relay, pairing, mail outbox, named ports, node update; M5c hole punching (`20`); `seam node add` through the `ssh` program and plain-sshd panes through it (`21/S1` to `S8`) and the evaluation of the SSH wire library for M7 (`21/S9`); remote teams (`18/T15a` to `T15c`); cross-node worktree inventory with cleanup rechecked at each node (`18/W4`); cloud jobs at both providers (`18/T17a`, `T17b`); the connect view and its commands (`26/U12`); the nodes view (`23/V9`). `seam-ssh` is created here as the narrow adapter around the `ssh` program; its own wire layer is M7. M5a (static peers, direct authenticated links on addresses that already work) does not wait for gate G2; M5b and M5c do.

- `31/B8a`, `B8b` and `31/B9a` to `B9c` share a board across nodes: replicas, writes that show `pending`, a home that sleeps, `board move`, and promoting a replica under a home epoch. `28/R11` and `R11b` bring phone push with the app closed forward from M8 (N18); they need the coordinator (`20/N6`, `20/N7`).
- `20/N17` adds the artifacts-only pairing grant, so a PC that can run the `seam` program answers and opens artifacts as any client does, and `32/A5` adds read-only shares through the operator's own proxy for a PC that can run nothing, both M5b ([32](areas/32-artifacts.md)).
- `29/MC12b` uses the paired TLS forward after `10/P5a`. `29/MC12d` uses the mesh named port after M5b. `29/MC12c`, `29/MC14b` and `29/MC16b` qualify the opt-in HTTPS listener and webhooks once N11 and the remote boundary are settled.

**Usable as:** every machine with a node is one system. A window mixes panes from three machines; a lead spawns a worker on the build server; a laptop on another network reaches home through the relay.

**Before node update over the mesh is switched on (`20/N15`):** how releases are signed, where the signing key is kept, and how it is rotated is decided and built ([05](05-decisions.md) O10). An unsigned build copied by hand is a development path only.

**Exit check:** the NAT lab matrix passes; real Linux ↔ Linux and Windows ↔ Linux tests pass, including with UDP blocked; mail survives kills on both sides; the parity rows for machines that run a node close. Rows for machines reached only by ssh, and for guests on them, close at M7. The cloud exit needs dated live proof of the requested branch/base and recoverable result for both CLIs. Codex records cloud thread/message IDs, and Claude records the session URL and verified result SHA. A restart must reconcile a known handle without submitting again. The MCP exit check exercises the paired forward, named-port grants and, when the owner enables external HTTPS, host-trusted issuer discovery and signed webhook replay. A board shared by two nodes survives a partition with a visible conflict and no lost write, a sleeping home delays only new claims, assignments and answers (`31/B9a`), a replica promoted while the old home was partitioned leaves a visible conflict and one writable home after reconnect (`31/B9c`), and a push for an approval and for a board question reaches a phone whose app is closed (`28/R11b`).

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

*M5a, 11 packages.* Connect known peers directly over reachable addresses. Reattach after loss without duplicate changes or lost committed events, reject an expired stream and exercise the paired MCP forward. Stage two signed Linux builds under O10, check both directions of version compatibility and interrupt a local update through rollback. Keep unsigned builds outside remote update.

*M5b, 20 packages.* Pair mesh members, reach a named service through a relay and mix panes on different machines. Exercise the M2 identity upgrade, blocked UDP, coordinator loss, receipt recovery, expiry during path change, named-port and share revocation, a signed remote update and the enabled external MCP paths. No stale answer crosses hosts. G2 must have passed.

*M5c, 2 packages.* Try direct paths across translated networks. Run the G2 address and NAT matrix, including failed probing and blocked UDP. Measure path selection and recovery, preserving the secure fallback. The exit is stated for the transport that G2 selects. Where G2 shows that a stream survives a path change, a live subscription must survive it. Where G2 shows that it cannot, the stream must recover by reattaching within the time G2 measured, with no lost or repeated output.

*M5, 39 packages.* Work across nodes with system SSH bootstrap, phone notifications, remote worktrees, cloud jobs and authorized checks. Require the real Linux and Windows links, a three-host partition and promotion drill, preserved conflicts, one accepted reply, custodian-only secret use, tested remote review cleanup and pinned live handles from both cloud vendors. Verify U16d and Q16. Keep SSH-only parity open until M7.

### M6 · Desktop app (Windows)

The app proper (`22/D2a` to `D12`, `26/U14`): terminal and agent views, layout, the inbox and other views, the pane wall, notifications, mesh connection, installer and update.

- `22/D-b1` and `22/D-b2` bring the board, ticket and thread panels and drag and drop to the desktop.
- `22/D13` puts the artifact card, the question panel and *Open* (the page in the separate browser) in the desktop app, which is also the Windows client for the artifacts grant ([32](areas/32-artifacts.md)).
- `29/MC15b`, `29/MC15c`, `29/MC15d` bring App availability, text and elicitation to the desktop and measure the omissions for N13. `29/MC15a` and `29/MC15e` can build the browser host and message channel only if N13 approves the exception.
- `30/H21`, `30/H21a`, `30/H21b`, `30/H22`, `30/H23`, `30/H24`, `30/H25`, `30/H25a`, `30/H26`, `30/H27`, `30/H28`, `30/H29` and `30/H35` add rules once the shared registry, approval notices, terminal replay and both overviews are available.

**Usable as:** see and control any node from Windows, without a terminal.

**Exit check:** the input-method and accessibility checklists pass; the owner runs a day of work from the app alone, boards included. The phone and desktop also pass the shared day in `28/R8a`. Verify the desktop lists Apps, shows their text and answers the same elicitation in its inbox. Report the measured omissions to the owner. A browser qualification applies only if N13 enables that path. The rule core refuses untrusted effects without a user-level exception, stops a loop through a spawned agent, and shows scope and budget receipts in both overviews.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

47 packages. Work from the signed Windows desktop and an editor, hand off to a phone and use scoped reactive rules. Require the owner’s desktop day, a newcomer, the two-device day, keyboard and input-method coverage, stale approvals, one failed rule and a blocked trigger loop. Exercise the editor alongside a stock server, the installed clients, support drill and U16e. Qualify a browser host only on the N13 decision.

### M7 · ssh, ours

`seam-ssh` with the wire layer the owner chose: server in the node (plain ssh attach, sftp, git, rsync, forwards), client for plain sshd without the `ssh` program, recording, the interoperation and fuzz gates (`21/S10` to `S17`; `21/S9` evaluates the wire library in M5 for this implementation).

- `30/H11` follows the Git checkpoint spike and adds explicitly coarse whole-turn file history. `30/H13`, `30/H15`, `30/H16`, `30/H16a`, `30/H17`, `30/H18`, `30/H19` and `30/H20` build historical folders and speculative runs over the existing workflow, worktree and hand-over paths.

**Usable as:** `ssh` into a node from any device and land in the session; managed, shared, recorded connections to machines without Seam.

**Exit check:** interoperation with OpenSSH 8.x to 10.x both ways; the fuzz and hostile-peer gates pass; the remaining remote parity rows (ssh-only machines, guests on them) close. Exercise a coarse restore conflict, a verified fork with files and a best-of-N hand-over under one budget with changed judge inputs flagged.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

30 packages. Install version 1 from shipped instructions, use built-in SSH, recover an interrupted remote project and compare alternatives from an earlier turn. Verify OpenSSH interop, SSH-only guests, history rights and counterexample replay, unresolved-host reporting, credential containment, security review, restore and patch rollback. **36/Q20 decides version 1 once** against the actual signed set, supported matrix and clean-machine journey. Publishing and retirement of a live legacy installation remain owner actions.

### M8 · Depth (after version 1)

The session and team timeline (`23/V10`), search and digest (`23/V11`); per-agent rules for the mesh itself (which nodes, forwards and named ports an agent may use); moving an idle agent between nodes (`18/T16`); automatic placement; mesh-wide budgets and code mode (not scheduled: no package exists, and they stay outside "complete" until the owner answers N52); IP mode of the mesh; the Windows node ([areas/24](areas/24-windows.md)); macOS; rooms for group conversations between agents (`27/K12`); the phone's attachments (`28/R11a`; push moved to M5); **our own ssh packet layer** in place of the library (owner, O6: started when the library cannot do what our server needs, when a measurement shows it and not the cipher limiting speed, or when it stops being maintained).

- `15/L21` adds Bedrock Converse only when a missing model, feature or entitled quota needs it. The binary stream and tool round trip are its exit checks.
- `19/G17` is an optional read-only opencode SDK probe when there is a real consumer. Its exit evidence, if started, is the pinned-client loss map and cost estimate.

- `30/H30a`, `30/H30b` bring undo and speculative comparison to desktop. `30/H32` qualifies optional copy-on-write only after the measured backend spike. Session scrubbing stays with the area 23 timeline.

**With the completion plan** (2026-12-14; the order inside the milestone is in [07](07-completion.md)):

37 packages. Use a qualified native Windows node and the enabled post-release extensions. Run the real Windows command, confinement, installation and recovery suites, then check move fencing, cross-home partial delivery and every enabled addition under Q22. Record measured or owner decisions for the conditional experiments and launcher. A negative decision leaves that feature unavailable. It cannot stand in for a working Windows node.

## Package index

Each area package is listed once, under the milestone in which the package is scheduled. See the [package table grammar](README.md#package-tables-and-milestone-lists).

### M0

- `02/B1`, `02/B2`, `02/B3`, `02/B4`, `02/B5`, `02/B6`, `02/B7`, `02/B8`, `02/B9`
- `02/B10`, `02/B11`, `03/X1`, `03/X2`, `03/X3`, `03/X4`, `03/X5`, `03/X6`, `03/X7`
- `03/X8`, `03/X9`, `10/P1`, `10/P2`, `10/P3`, `10/P3a`, `10/P4`, `10/P5`, `10/P6`
- `10/P7`, `11/S1`, `11/S2`, `11/S2a`, `11/S2b`, `11/S2c`, `11/S2d`, `11/S2e`, `11/S3`, `11/S4`
- `11/S5`, `11/S14`, `11/S15`, `11/S16`, `11/S17`, `11/S18`, `12/M1`, `12/M2`, `14/A1`
- `14/A2`, `14/A4`, `15/L1`, `15/L2`, `17/F1`, `17/F13`, `19/G20`, `20/N0`, `24/W0`
- `24/W11`, `24/W12`, `36/Q1`, `36/Q2`, `36/Q3`

### M1

- `11/S7`, `11/S8`, `11/S9`, `11/S10`, `11/S11`, `11/S12a`, `11/S13`, `12/M3`, `12/M4`
- `12/M5`, `12/M6`, `12/M7`, `12/M7a`, `12/M8`, `12/M9`, `12/M10`, `12/M11`, `12/M12`
- `12/M13`, `12/M14`, `12/M15`, `12/M16`, `12/M17`, `13/T1`, `13/T2`, `13/T3`, `13/T4`
- `13/T5`, `13/T6`, `13/T7`, `13/T8`, `13/T13a`, `13/T16`, `19/G1`, `19/G2`, `22/D0`
- `23/V1`, `23/V2`, `26/U1`, `26/U2`, `26/U3`, `26/U4`, `26/U5`, `26/U16`, `36/Q4`
- `36/Q25`

### M2

- `10/P5a`, `11/S6`, `11/S8a`, `11/S12`, `11/S21`, `11/S24`, `13/T9`, `13/T10`, `13/T12`
- `13/T14`, `13/T17`, `14/A3`, `14/A4a`, `14/A5`, `14/A6`, `14/A7`, `14/A8`, `14/A9`
- `14/A10`, `14/A11`, `14/A12`, `14/A13`, `14/A14`, `14/A16`, `14/A19`, `15/L3`, `15/L4`
- `15/L5`, `15/L6`, `15/L7`, `15/L8`, `15/L9`, `15/L10`, `15/L11`, `15/L12`, `15/L13`
- `15/L14`, `15/L26`, `16/C1`, `16/C2`, `16/C3`, `16/C4`, `16/C5`, `16/C6`, `16/C7`
- `17/F2`, `17/F3`, `17/F4`, `17/F5`, `17/F6`, `17/F7`, `17/F10`, `17/F11`, `17/F12`
- `18/W0`, `18/W3a`, `18/W3c`, `19/G9a`, `19/G21`, `19/G22`, `19/G23`, `20/N1a`, `20/N2a`
- `20/N5a`, `22/D1`, `22/D5`, `23/V3`, `23/V6`, `26/U6`, `26/U7`, `26/U8`, `26/U9`
- `26/U13`, `26/U15`, `26/U16a`, `26/U17`, `29/MC1`, `34/C1`, `34/C2`, `34/C3`, `35/S1`
- `35/S2`, `35/S3`, `35/S4`, `35/S5`, `35/S6`, `35/S7`, `35/S8`, `35/S9`, `35/S9a`
- `35/S10`, `35/S11`, `35/S12`, `35/S13`, `35/S22`, `35/S23`, `35/S25`, `36/Q6`

### M3a

- `15/L5a`, `15/L25`, `15/L27`, `16/C16`, `16/C17`, `16/C18`, `16/C19`, `17/F9`, `18/T1`
- `18/T2`, `18/T3`, `18/T4`, `18/T5`, `18/T6`, `18/T7`, `18/T8`, `18/T22`, `18/T23`
- `18/T25`, `18/W1a`, `18/W1b`, `18/W1c`, `18/W2a`, `18/W2b`, `18/W2c`, `18/W2d`, `18/W2e`
- `18/W3b`, `18/W5`, `23/V4`, `23/V5`, `23/V7`, `23/V8`, `26/U4a`, `26/U8a`, `26/U10`
- `26/U11`, `26/U16b`, `27/K1`, `27/K1a`, `27/K2`, `27/K3`, `27/K4`, `27/K5`, `27/K6`
- `27/K7`, `27/K8`, `27/K11`, `27/K13`, `31/A1`, `31/A2`, `31/A3`, `31/A4`, `31/A5`
- `31/A6`, `31/A7`, `31/A8`, `31/A9`, `31/A10`, `31/A11`, `31/B1`, `31/B2`, `31/B3`
- `31/B4`, `31/B5`, `32/A1a`, `32/A1b`, `32/A1c`, `32/A2a`, `32/A2b`, `32/A3a`, `32/A3b`, `32/A3c`
- `32/A3d`, `32/A4`, `33/M1`, `33/M3`, `33/M4`, `33/M5`, `33/M6`, `34/C4`, `34/C5`
- `34/C6`, `34/C7`, `34/C8`, `34/C9`, `35/S6a`, `35/S6b`, `35/S14`, `35/S15`, `35/S15a`
- `36/Q8`, `36/Q9`

### M3b

- `14/A17`, `15/L15`, `15/L15a`, `15/L15b`, `15/L15c`, `15/L16`, `15/L17`, `15/L17a`, `15/L17b`
- `15/L18`, `15/L18a`, `15/L18b`, `15/L20`, `15/L22`, `16/C8`, `16/C9`, `16/C10`, `16/C11`
- `16/C13`, `26/U16c`, `29/MC8`, `29/MC8a`, `29/MC8b`, `29/MC8c`, `29/MC8d`, `29/MC8e`, `29/MC8f`
- `29/MC8g`, `29/MC8h`, `29/MC9`, `29/MC10`, `29/MC10a`, `29/MC11`, `29/MC11a`, `29/MC11b`, `29/MC11c`
- `29/MC11d`, `29/MC16`, `30/H1`, `30/H2`, `30/H3`, `30/H4`, `30/H5`, `30/H6`, `30/H8`
- `30/H33`, `34/C10`, `34/C11`, `34/C12`, `35/S16`, `36/Q10`

### M4

- `02/S2`, `03/X10`, `15/L19`, `15/L23`, `15/L24`, `16/C12`, `17/F8`, `17/F11a`, `18/T9`
- `18/T10`, `18/T11`, `18/T12`, `18/T13`, `18/T14a`, `18/T14b`, `18/T14c`, `18/T18`, `18/T19`
- `18/T20`, `18/T21`, `18/T27`, `18/W6`, `19/G3`, `19/G4`, `19/G4a`, `19/G5`, `19/G6`
- `19/G7`, `19/G8`, `19/G9`, `19/G10`, `19/G11`, `19/G12`, `19/G13`, `19/G15`, `19/G16`
- `19/G16a`, `19/G16b`, `19/G16c`, `19/G16d`, `19/G18`, `19/G19`, `19/G24`, `25/X1`, `25/X2`
- `25/X3`, `25/X4`, `25/X5`, `25/X6`, `25/X7`, `25/X7a`, `25/X7b`, `25/X7c`, `25/X7d`
- `25/X7e`, `25/X7f`, `25/X7g`, `25/X7h`, `27/K9`, `28/R0`, `28/R1`, `28/R2`, `28/R3`
- `28/R4`, `28/R5`, `28/R5a`, `28/R5b`, `28/R6`, `28/R7`, `28/R8`, `28/R12`, `28/R13`
- `29/MC2`, `29/MC2a`, `29/MC2b`, `29/MC2c`, `29/MC3`, `29/MC4`, `29/MC5`, `29/MC5a`, `29/MC5b`
- `29/MC6`, `29/MC6a`, `29/MC6b`, `29/MC7`, `29/MC12`, `29/MC12a`, `29/MC13`, `29/MC14`, `29/MC14a`
- `29/MC14c`, `29/MC15`, `29/MC16a`, `29/MC17`, `29/MC17a`, `29/MC18`, `31/B6`, `31/B7`, `31/S1a`
- `31/S1b`, `31/S2`, `31/S3`, `33/M8`, `33/M9`, `33/M11`, `33/M12`, `33/M13`, `33/M14`
- `33/M18`, `33/M20`, `33/M29`, `34/C13`, `35/S17`, `35/S18`, `35/S24`, `36/Q11`, `36/Q12`
- `36/Q13`, `36/Q28`

### M5a

- `10/P8a`, `10/P9`, `20/N1`, `20/N2`, `20/N3`, `20/N4`, `29/MC12b`, `36/Q14`, `36/Q15`
- `36/Q15a`, `36/Q27`

### M5b

- `10/P8`, `12/M18`, `20/N5`, `20/N6`, `20/N7`, `20/N8`, `20/N9`, `20/N10`, `20/N11`
- `20/N14`, `20/N15`, `20/N17`, `20/N18`, `20/N19`, `23/V12`, `29/MC12c`, `29/MC12d`, `29/MC14b`
- `29/MC16b`, `32/A5`

### M5c

- `20/N12`, `20/N13`

### M5

- `13/T11`, `13/T15`, `18/T15a`, `18/T15b`, `18/T15c`, `18/T15d`, `18/T17a`, `18/T17b`, `18/W4`
- `19/G14`, `21/S1`, `21/S2`, `21/S3`, `21/S4`, `21/S5`, `21/S6`, `21/S7`, `21/S8`
- `21/S9`, `23/V9`, `26/U8b`, `26/U12`, `26/U16d`, `27/K10`, `27/K14`, `28/R9`, `28/R11`
- `28/R11b`, `31/B8a`, `31/B8b`, `31/B9a`, `31/B9b`, `31/B9c`, `31/B10`, `33/M22`, `33/M23`
- `34/C15`, `35/S19`, `36/Q16`

### M6

- `22/D-b1`, `22/D-b2`, `22/D2a`, `22/D2b`, `22/D3a`, `22/D3b`, `22/D4a`, `22/D4b`, `22/D6`
- `22/D7`, `22/D8`, `22/D9`, `22/D10`, `22/D11`, `22/D12`, `22/D13`, `22/D14`, `26/U14`
- `26/U16e`, `27/K8a`, `28/R8a`, `28/R10`, `29/MC15a`, `29/MC15b`, `29/MC15c`, `29/MC15d`, `29/MC15e`
- `30/H21`, `30/H21a`, `30/H21b`, `30/H22`, `30/H23`, `30/H24`, `30/H25`, `30/H25a`, `30/H26`
- `30/H27`, `30/H28`, `30/H29`, `30/H35`, `32/A7`, `33/M24`, `35/S20`, `36/Q18`, `36/Q26`
- `37/E1`, `37/E2`

### M7

- `13/T13b`, `13/T15a`, `19/G14a`, `21/S10`, `21/S11`, `21/S12`, `21/S13`, `21/S14`, `21/S15a`
- `21/S15b`, `21/S16`, `21/S17`, `25/X8`, `30/H11`, `30/H13`, `30/H15`, `30/H16`, `30/H16a`
- `30/H17`, `30/H18`, `30/H19`, `30/H20`, `30/H34`, `33/M25`, `33/M26`, `34/C16`, `35/S21`
- `36/Q19`, `36/Q20`, `36/Q21`

### M8

- `13/T18`, `14/A20`, `15/L21`, `17/F14`, `18/T16`, `18/T28`, `18/T29`, `19/G17`, `20/N22`
- `21/S18`, `23/V10`, `23/V11`, `24/W1`, `24/W2`, `24/W3`, `24/W4`, `24/W5`, `24/W6`
- `24/W7`, `24/W8`, `24/W9`, `24/W10`, `24/W13`, `24/W14`, `24/W15`, `27/K12`, `28/R11a`
- `30/H12`, `30/H14`, `30/H30a`, `30/H30b`, `30/H32`, `33/M30`, `34/C17`, `34/C18`, `36/Q22`
- `37/E3`

## Tracks

From M0 the work splits into tracks with disjoint crates. A track is led by one sub-lead agent with two to four workers, as tmc teams run today. Every work package is an issue and a pull request, reviewed by a GLM model and a GPT model and then by Opus before the merge: the procedure is [06](06-build-process.md). The tracks run on two machines, this one and `rowan` (owner, O15).

```
              M0            M1             M2            M3          M4           M5        M6       M7
contract   ██ proto, journal, committer ──── then: review duty, compatibility suite ───────────────────
surface    ░░ vt ─────────██ mux, tui ─────░ agent panes ░ views ───░ guests' screen bridge ───────────
safety     ░ capabilities, broker interface ██ broker, sandbox ─────░ network rules ──░ mesh rules ────
agent      ░░ llm, loop on a fake broker ───██ tools, exec, config, ext ───────────────────────────────
team                                                     ██ teams ──██ guests, workflows, import ──────
network    ░ gate G2 ─────░ ───────────────░ device keys, pairing ──░ ─────────██ mesh ───░ ───██ ssh
desktop                   ░ toolkit spike ─░ preview ──────────────────────────░ ───────██ app ────────
docs/qa    ██ book, generators, CI ── every milestone: guides, parity table, clean-machine walk-through ─
```

`██` is the track's main milestone, `░` is preparatory or follow-up work. M3 in the diagram is M3a for the team track and M3b for the agent track's extension, MCP, login and undo work; the boards run on the surface and team tracks in M3a. The **contract** track goes first and stays small: one agent writes `seam-proto` and the journal contract, both reviewers approve, and after that any change to the protocol is a pull request that this track reviews.

Rules for running tracks, taken from what works in tmux-controller's own development:

- One crate, one owner track. A change in another track's crate is a request to that track.
- Author and reviewers are from different model families; Opus is the final reviewer before a merge unless the owner names Fable ([06](06-build-process.md)).
- Every package's "done when" is a test in the repository, run in CI. A package without a passing check is not done.
- Merges happen away from the checkout that running agents use.
- A track that is blocked on another says so on the task board the same day; the contract track settles disputes about interfaces.

## What can sink this, and where we find out

| Risk | Found out by | In |
|---|---|---|
| The emulator is not faithful enough for full-screen agent CLIs | corpus and differential tests; the five vendor CLIs in panes | M0, M1 |
| A crash leaves the journal, mail or approvals wrong | gate G1; fault injection at every commit point; the soak test | M0, M3a |
| An agent acts outside its limits | broker and baseline sandbox before the first real tool; the escape suite on every supported machine configuration; adversarial review as its own package (`17/F11`) | M2, again in M4 |
| The network does not connect where it must (UDP blocked, hard NATs) or needs infrastructure nobody runs | gate G2; relay over TCP/TLS; static peers as the floor | M0 to M1, M5 |
| Scope: eight products in one plan | each milestone usable alone; version 1 ends at M7; cutover at M4 means the owner's daily work depends on it from then, which keeps it honest | every milestone |
| One process cannot carry fifty agents safely | the soak test; cgroup limits; the worker-process host is designed and held in reserve | M3a |
| The new scope of 2026-12-07 (boards, artifacts, worktrees) swamps M3 and delays teams, MCP and logins | M3 is split; the capacity gate of N24 comes first; the first slice of boards is 13 packages that need no `18/T` package and end in one scenario suite (`31/A10`) | M3a |
| No Rust GUI toolkit passes the Windows text tests | the toolkit spike, milestones before the app is due | M1 |
| The machine cannot carry the agents that build it | `02/B1` (issue #35): measured limit on concurrent builds; `18/W3a`: a slot for each controlled build command; the gate of N24 keeps the new scope back until both are done | M0, M2 |
| A guest CLI cannot be driven well enough from Rust for the cutover | the early guest probes | M1 to M2 |
| It is powerful but not easy | the interaction design is its own area with scripted tests; a usability pass per milestone, by the owner, by a newcomer, and by a model given only the screen | M1 onward |
| Extensions in Rust are too slow to write, so the harness is less adaptable than pi | the model-written-extension spike; most customisation is files, not code | M3b |
| Guest adapters break with every vendor release | each adapter has an acceptance test run nightly against the installed CLI; structured bridges preferred where they exist | M4 onward |
| Budgets (memory, latency, size) are wrong | they are targets until measured; measured in the milestone named in [02](02-repo-and-toolchain.md) | M1 onward |
| Writing security-critical code (ssh wire layer, sandbox, path layer) | libraries for primitives always; adversarial review by another model family as a package of its own; fuzzing in CI | M4, M5, M7 |

Area 30 uses the existing tracks. The contract track reviews history references and firing records. The agent track owns file capture and shell measurements. The team track owns reactive dispatch and speculative jobs. The surface track owns client views. Changes to broker and sandbox code go through the safety track.

## If a milestone slips: what to cut, in order

**The calendar is no reason to cut** (owner, 2026-12-14: "years is fine"; [05](05-decisions.md#answered-on-2026-12-14) N42). The order below is kept for one case only: something is found that cannot be made to work, and a milestone must still end. Lateness alone gives nothing up.

The owner asked for all of it, so nothing here is cut by this plan. This is the order in which to give things up when time must be saved, argued by the planning partner (`partner/roadmap-notes.md`); each item can come back as a point release. The alternative scope is put to the owner in [05](05-decisions.md) O12.

1. Hole punching (M5c): the relay and direct links on reachable addresses already connect everything; it only makes some links faster.
2. Node update over the mesh: update by `seam node add` again.
3. Our own ssh client for plain servers (part of M7): the `ssh` program as a pipe keeps doing that job. The ssh *server* in the node stays.
4. Structured bridges for three of the five guests: the screen bridge covers all five first.
5. The settings editor of tmux-controller and the full import of old archives: import what is live, keep old archives readable by 0.2.0.
6. The workflow-file runner moves from M4 to a release after the cutover, if teams by hand are enough for the first weeks.

If a later milestone slips, defer speculative runs and optional file or approval deadline trigger sources before relaxing any safety gate. Area 30 adds no cutover dependency. Enabled rules still keep proof classes, cause checks and budgets.

## The first two weeks, concretely

1. The owner has answered every question ([05](05-decisions.md)) and gave the word to start on 2026-12-06.
1a. The toolchain on this machine and on `rowan`; the private repository `seam`; milestones, labels and one issue per M0 package ([06](06-build-process.md)); the dependency survey for O3 as one of the first issues.
2. `git init`, the workspace skeleton, toolchain pinned, `xtask setup` and `xtask doctor`, CI green on an empty workspace, the book building.
3. Contract track: `10/P1` to `P4`, `11/S2` to `S2d` (gate G1).
4. Surface track: grid and parser on the trace corpus.
5. Agent track: fake provider and the loop against it, with a fake broker. Safety track: the capability type and the broker interface.
6. Network track: gate G2 as a throwaway spike.
7. Review of the protocol core and journal by both reviewers; M0 exit.
