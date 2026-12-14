# Seam: the plan set

Plans for one Rust system that is an agent harness, a terminal multiplexer, a private network between machines, an ssh server and client, and a desktop app, built as one thing. M0 has started: the repository, the toolchain and the first packages are merged, and [07-completion](07-completion.md) says which. The rest is plans, reviewed three times by other models, with the proofs they still need named as gates and spikes.

**Completion plan (2026-12-14).** The plans now run to the full completion of Seam: 652 work packages in 28 feature areas and the build packages of 02 and 03, each with a milestone, what it needs and a check, and no cycle among them (`cargo xtask check` verifies it). [07-completion](07-completion.md) lists every one in order with what is built marked. Five areas were added after the owner's own agent mcode and the earlier Scafforge were examined: missions and evidence, context and memory, project secrets, qualification and release, the editor bridge. What was taken and what was refused is in [05](05-decisions.md#ideas-taken-from-mcode).

**Status of the plan set (2026-12-05):** every blocker raised in review has a change in the plans; whether each change closes it is recorded in `reviews/terra-04-closure.md`. "Planned" below never means "proven": the gates in [04](04-roadmap.md) are where the design is tested first.

**The name.** The system is called **Seam** since 2026-12-05 (before that, tmc-harness). In these plans `seam` is the new system and `tmc` is today's tmux-controller or the alias kept for it. The research notes, reviews and partner notes were written before the name and still say `tmc` for both; they also name the folder `tmc-harness/`, which became this repository on 2026-12-06.

**The owner's answers.** All sixteen questions were answered on 2026-12-05: five more on 2026-12-06, when M0 started, and on 2026-12-07 five about the build process (N35 to N39), four about worktrees (N30 to N33) and five about artifacts (N25 to N29): see [05](05-decisions.md). They added a build procedure ([06](06-build-process.md)) and two areas ([27](areas/27-agent-collaboration.md), [28](areas/28-android-app.md)); these three, [area 29](areas/29-mcp.md), the plan changes of 2026-12-06, and [area 30](areas/30-history-and-automation.md) have not been through the reviewers of the original plan set. On 2026-12-07 the owner decided, among others, N15 to N24 ([05](05-decisions.md#answered-on-2026-12-07)): work tracking and shared context became [area 31](areas/31-work-and-context.md), M3 was split into M3a and M3b, and phone push moved to M5. On 2026-12-14 the owner answered N40 to N44 about the completion plan ([05](05-decisions.md#answered-on-2026-12-14)). The current owner questions are N6 to N14 and N45 to N52 in [05](05-decisions.md#open-now).

**If you read four files:** [00-vision](00-vision.md) (what it is and what becomes possible), [areas/26](areas/26-interaction-design.md) (what using it is like), [04-roadmap](04-roadmap.md) (the order, and what is usable at each step), [05-decisions](05-decisions.md) (the owner's answers and current questions).

## Read in this order

| File | What it settles |
|---|---|
| [BRIEF.md](BRIEF.md) | The owner's requirements as given, numbered. Every plan answers to this. |
| [00-vision.md](00-vision.md) | The words we use, the principles, thirty things that become possible when the layers are one, and what we will not build. |
| [01-architecture.md](01-architecture.md) | The shape: one node process per machine, three kinds of pane, one protocol, one journal with one committer, the trusted base and the sandbox, the holder, the crates. Revision 3; its last two sections list what each review changed. |
| [02-repo-and-toolchain.md](02-repo-and-toolchain.md) | The repository layout, what the build machines have and lack, dependency policy, code rules, tests, performance targets, CI. |
| [03-documentation.md](03-documentation.md) | How everything is documented for people, for agents and for builders; what is generated; pages per feature area. |
| [04-roadmap.md](04-roadmap.md) | Milestones M0 to M8 (M3 split into M3a and M3b), the three gates (commit, link, confinement), spikes, tracks, risks, what to cut first, the first two weeks. |
| [05-decisions.md](05-decisions.md) | The owner's answers (2026-12-05, 2026-12-06, 2026-12-07 and 2026-12-14) and the decisions that come back with a result; decisions taken and who argued what; what spikes will decide. |
| [06-build-process.md](06-build-process.md) | How the build is run: one issue and one pull request per work package, GLM and GPT reviews, Opus as the final reviewer, the machines. |
| [07-completion.md](07-completion.md) | Every package, by milestone and in the order of what it needs, with what is merged and what is in review. What "complete" means and how long it may take. Made from the area tables. |

## Package tables and milestone lists

`cargo xtask check` reads the five-column tables under `## Work packages` in
`plans/areas/*.md`. Keep each row on one line, with opening and closing pipes.
Use the exact header `| ID | Package | Crates | Needs | Done when |`. The first
data cell is `ID (M2)` or `ID1, ID2 (M2)` for packages sharing a row and milestone.
Use a Markdown separator row, fill all five cells and escape literal pipes as `\|`.
A blank line or heading ends the table.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| T1 (M1) | Local client | client | `10/P5` | A scripted client attaches over a Unix socket. |

An ID is two area digits, a slash and a name such as `13/T1`, `29/MC8a` or
`22/D-b1`. IDs may be in backticks. An ID without an area is local to the
area file. For a mirror, the row in its own area defines the package. The
mirror repeats the milestone and needs. Only when there is no file for that area, use one
definition with the full ID, as area 18 does for `02/B1`.

The `Needs` column must cover every package whose work the row’s test uses,
either directly or through the needs of the listed packages.
Write each package needed as an ID in a comma-separated list. Use `—` for an
empty list. Spell out each ID in a range. Put conditions, owner decisions and
fixture descriptions in the package or done-test text. If a package builds
against a later package's interface, append the literal suffix ` (interface)`
after that ID, for example `18/T12` (interface). Name the contract and how it
is tested in the package text. The check prints these interface dependencies
and still checks them for undefined IDs and cycles.

List every package once under `## Package index` in the [roadmap](04-roadmap.md#package-index).
Introductory prose may precede the first milestone. Under each `### M2`-style
heading, use only unindented single-line bullets starting with a hyphen and a
space. List comma-separated, fully qualified IDs, each plain or in one pair of
backticks without internal spaces. Both places must use the same label. The check
orders M0, M1, M2, M3a, M3b, M4, M5a, M5b, M5c, M5, M6, M7 and M8. Use M5
for work scheduled anywhere in M5 and due by its end. Describe an unscheduled
proposal outside the package tables and add its row and index entry when it
receives a milestone.

## Feature areas

Each file has the same sections: scope (version 1, later, never), design, what is better because the layers are one, work packages with a check for each, tests, documentation, risks. Work packages are referred to as `area/ID`, for example `11/S2`. IDs are local to an area: `12/M7` is package M7 of area 12, not milestone M7, and `19/G1` is not gate G1.

| # | Area | Crates | Milestone | Written by |
|---|---|---|---|---|
| [10](areas/10-protocol.md) | The protocol every client and node speaks | proto, base | M0 | lead |
| [11](areas/11-node-and-store.md) | The node process, the journal, recovery, the holder, secrets | node, store, sys | M0, M1 | lead |
| [12](areas/12-multiplexer.md) | Terminal emulator, panes, sessions, layouts, grid sync, command blocks, recording | vt, mux | M0, M1 | partner |
| [13](areas/13-terminal-client.md) | The terminal client: drawing, keys, copy mode, agent panes, views | client, tui | M1, M2 | partner |
| [14](areas/14-agent-core.md) | The native agent: threads, the loop, tools (`ask` and `todo` included), context, `seam exec` | agent, tools | M2 | lead |
| [15](areas/15-models.md) | Model providers, catalogue, login custody, usage and quota, scheduling, images to the model | llm, node, store | M0, M2 to M4 (M3a images, M3b logins), M8 conditional | partner |
| [16](areas/16-config-and-extensions.md) | Configuration layers, profiles, skills, hooks, the extension host and SDK, MCP profile settings | config, ext, ext-sdk | M2 (config, hooks), M3b (extension host and SDK, MCP settings handoff), M4 (first-party extensions) | partner |
| [17](areas/17-safety.md) | Capabilities, the broker, rules, modes, sandbox, approvals, budgets, audit | safety, sys | M0 (types), M2 (broker, baseline sandbox, before the first real tool), M4 (network rules) | lead |
| [18](areas/18-orchestration.md) | Teams: everything tmux-controller does today, native; tasks live on boards; the worktree lifecycle, review reaping and build slots | team, node, sys | M2 (build slots), M3a, M4, M5 (remote inventory) | astra |
| [19](areas/19-guest-agents.md) | Other vendors' agent CLIs as guests; the plugin, the legacy MCP manifests and vendor bridges | guest | M4 (probes from M1), M8 optional | astra |
| [20](areas/20-mesh-network.md) | The private network: identity, coordinator, relay, links, forwards, mail between nodes | net, coord | M5 | terra |
| [21](areas/21-ssh.md) | ssh: the `ssh` program as a pipe, our server in the node, our client for plain machines | ssh | M5, M7 | terra |
| [22](areas/22-desktop-app.md) | The Windows desktop app | desktop, client | M6 | lead |
| [23](areas/23-interface-and-observability.md) | What a person sees: views, "needs you", presence, recording, timeline, search | client, node | M1 (V1, V2), M2 (V3), M3a, M8 | lead |
| [24](areas/24-windows.md) | The full node on Windows (after version 1) and the rules that keep it cheap | sys | after v1 | lead |
| [25](areas/25-migration.md) | Moving from tmux-controller 0.2.0: side by side, import, cutover, rollback | all | M4 | astra |
| [26](areas/26-interaction-design.md) | How a person uses it: the composer (`/`, `@`, `!`), mouse, the menu, the overview, layouts, connecting, settings; one spec for terminal and desktop | client, tui, desktop | M1 to M6 | lead |
| [27](areas/27-agent-collaboration.md) | How agents work together: attachments in mail and on boards (files, diffs, branches, pane output), the shared folder, seeing each other's work, edit awareness, across machines and with guests | team, store, safety | M3a to M5 | lead (not yet reviewed) |
| [28](areas/28-android-app.md) | The Android controller app: pair by QR, overview, approvals, agent panes; the cutover's real project | mobile, client | M4 first version | lead (not yet reviewed) |
| [29](areas/29-mcp.md) | MCP, all of it, client and server in both eras, plus negotiated Seam extensions | mcp, node | M3b client, M4 server and App text, M5 remote HTTP, M6 desktop | plan-update (not yet reviewed) |
| [30](areas/30-history-and-automation.md) | Rewind and fork, speculative runs, reactive rules | store, node, team, safety, client | M3b exact undo and thread history, M6 rules, M7 coarse checkpoints, fork and speculation, M8 depth | plan-update (not yet reviewed) |
| [31](areas/31-work-and-context.md) | Work and context: boards, tickets with checklists, a message board, questions, attached files and images, one "needs you" list; for any project | team, proto, store, node, tools, client, tui | M2 (`ask`, `todo`), M3a first slice and core, M4 guests, phone, export, M5 replicas and a sleeping home, M6 desktop | plan-tracking, from a design by opus (two review rounds) |
| [32](areas/32-artifacts.md) | Artifacts: pages, reports, images and notes that agents make for the operator; questions answered in Seam and sent once; a read-only preview in the system browser; "on any PC" | proto, base, store, tools, safety, node, team, client, tui, preview, sys | M2 (`14/A12`), M3a terminal, M4 phone, M5b any PC, M6 desktop | plan-artifacts (not yet reviewed) |
| [33](areas/33-missions-and-evidence.md) | Missions and evidence: an outcome and its proof agreed with a person, checks the worker cannot shape, records of what ran, selective reuse when something changes, on the workflow runner of 18 | team, node, safety, store, tools | M3a to M7, M8 | astra (reviewed in the completion plan) |
| [34](areas/34-context-and-memory.md) | Context and memory: one compiler for every model request that can explain what it put in and left out, revocable sources, lessons as board posts a person accepts, export and forget | agent, store, team, node | M2 to M7, M8 | astra (reviewed in the completion plan) |
| [35](areas/35-project-secrets.md) | Project secrets: a vault in the node, `.env` denied to agents, protected and fixture classes, use without showing the value to a model, scrubbing before anything is kept or sent | safety, sys, node, store, tools | M2 core, M3a to M7 | carbon, on astra's packages (reviewed in the completion plan) |
| [36](areas/36-qualification-release-support.md) | Qualification, release and support: controls that must fail, soak and field tests, signed releases and updates, the support bundle, the one decision that version 1 is complete; and the package rows of 02 and 03 | xtask, seam, node | M0 to M7, M8 | glm, on astra's packages (reviewed in the completion plan) |
| [37](areas/37-editor-bridge.md) | The editor bridge: boards, overlaps, approvals and threads in an editor, as a thin overlay beside the project's own language server | client, seam, xtask | M6, M8 | carbon (reviewed in the completion plan) |

Requirement to plan, for checking nothing was dropped. "Where" means where it is planned; what proves it is the tests and gates named there:

| Requirement in the brief | Where |
|---|---|
| Fusion of pi and Codex, own agent | 14, 15, 16; `research/pi.md`, `research/codex.md` |
| A full multiplexer inside; starting it starts an agent and a server | 01, 11, 12, 13 |
| Good in every role: controller, worker, planner, reviewer, lead, sub-lead, subagent | 14 (profiles), 17 (limits down the tree), 18 |
| All of tmux-controller built in | 18, 19, 25; parity list in `research/tmc-today.md` |
| Better than the references, new concepts | 00; "Better because the layers are one" in every area |
| Our own ssh | 21 |
| Our own Tailscale | 20 |
| Desktop app that shows and controls the server; typing lands in an agent's composer | 22, 23 |
| All Rust | 02; decision O3 in 05 |
| Fast, light, minimal, very configurable | 02 (targets), 16 |
| The app-server idea from Codex | 10, 01 |
| Repository structure first | 02 |
| Everything the machine needs | 02 (prerequisites table), decision O1 |
| How everything is documented | 03 |
| Linux first, desktop on Windows, a plan for full Windows | 22, 24 |
| Interface, layout and interaction for terminal, agent and desktop; `/` and `@` like the known CLIs | 26 (behaviour), 13 and 22 (the two clients), 23 (views); `research/cli-conventions.md` |
| An easy multiplexer: mouse, overview | 26 ("The multiplexer, made easy"), 12, 13 |
| Simple connecting in terminal and desktop | 26 ("Connecting, made simple"), 20, 21, 22 |
| Full MCP both ways; Claude Code and agy keep using the plugin, as leads or as agents of the harness | 29, 19 ("The plugin and MCP, both ways"), 16 (profile handoff), 25 |
| The name is Seam | 05 (decision 28), 25 (the `tmc` alias) |
| Connecting as easy as a code, or easier | 26 ("Connecting, made simple": same-network join, QR), 20, 28 |
| Full control to optimise; say why where something is not our Rust | 05 ("O3: what the survey has to show"), 02 |
| Issues and pull requests; GLM and GPT review, Opus last | 06 |
| More tracks on two machines | 06, 04 |
| The first real project is an Android controller app | 28, 04 (M4) |
| Agents work together, files included | 27 |
| Learn from oh-my-pi | `research/oh-my-pi.md`; what was taken is in 05 ("Ideas taken from oh-my-pi") and 27 |
| 23. Full MCP, both eras, with tasks, Apps and elicitation | [29](areas/29-mcp.md#revision-checks), including `29/MC15` for App availability and text. The optional browser path in `29/MC15a` and `29/MC15e` needs N13. `19/G3` keeps the legacy manifest. [05](05-decisions.md#open-now) N9 to N11 and N13. |
| 24. Richer native tasks, views, wakes and dynamic workflows | `18/T18` to `18/T21` build the engine and views. `29/MC6a`, `29/MC17`, `29/MC17a` expose the run and richer operations. |
| 25. Launch cloud agents through vendor CLIs | `18/T17a`, `18/T17b`; [04](04-roadmap.md#m5--mesh) M5 exit check |
| 26. Codex app-server and the Codex subscription | `19/G6`, `19/G7`, `19/G15` for the vendor guest. `15/L23` and `15/L24` prepare public SIWC behind N6. |
| 27. OAuth logins for what we can support | `15/L17` to `15/L19`, `15/L22` proves OpenRouter PKCE, `19/G18` and `19/G19` prepare Copilot. `29/MC11`, `29/MC12`. [05](05-decisions.md#open-now) N6 to N8 and N11 to N12. |
| 28. Many providers | `15/L6` to `15/L9`, `15/L13`, `15/L15` to `15/L15c`, `15/L16`, `15/L20`; `15/L21` is conditional after version 1 |
| 29. Study opencode, pi and oh-my-pi for providers and logins | [opencode](research/opencode.md), [provider comparison](research/providers-and-logins.md), [oh-my-pi logins](research/omp-providers-and-logins.md); `19/G16` to `19/G16d`, `19/G17`, `15/L15` to `15/L21` |
| 30. Build the plans end to end | [06](06-build-process.md) for issue, PR and review procedure; [04](04-roadmap.md) for M0 to M8 with package tests and exit checks |
| 31. Rewind and fork, speculative runs and reactive rules | [30](areas/30-history-and-automation.md): `30/H1` to `30/H6`, `30/H8`, `30/H11` to `30/H13`, `30/H33`, `30/H34` for undo and restore. `23/V7` and `23/V10` own replay and timeline. `30/H14` to `30/H20`, `30/H30a`, `30/H30b`, `30/H32` for workspaces and views. `30/H21` to `30/H29` and `30/H35` for rules. |
| 32. Tickets and tasks for agents and operator, a message board, attached files, notes and images as shared context; Kanmer's concepts with less process | [31](areas/31-work-and-context.md): `31/A1` to `A10` for the first slice, `14/A12` (`ask`, `todo`), `27/K1a` (attachments), `15/L25` (images). Design: [research/work-tracking-design.md](research/work-tracking-design.md). N15 to N24 in [05](05-decisions.md#answered-on-2026-12-07) |
| 33. Artifacts for the operator, and the answers coming back | [32](areas/32-artifacts.md): `32/A1a` to `32/A4` for publish, read, answer and send, the card and panel, *Paste answers*, the read-only preview and the M3a scenario. `14/A12` is the one `ask` they use, answered by its save and send method. `28/R12` (with `28/R5b`) the phone, `20/N17` the artifacts grant, `32/A5` shares, `22/D13` the desktop card. The owner's answers are N25 to N29 in [05](05-decisions.md#answered-on-2026-12-07). |
| 34. Worktree management is key, and so is general agent orchestration | [18](areas/18-orchestration.md#worktrees-review-checkouts-and-build-space): `18/W0`, `W1a`, `W1b`, `W1c`, `W2a`, `W2b`, `W2c`, `W2d`, `W2e`, `W3a`, `W3b`, `W3c`, `W4`, `W5`, `W6` and `02/B1`, from the proposal in [research/worktree-lifecycle-design](research/worktree-lifecycle-design.md); `27/K4` (blind review barrier); [05](05-decisions.md) N30 to N33. General orchestration: `18/T1` to `T21` |
| 35. Take what is good in mcode | [05](05-decisions.md#ideas-taken-from-mcode): 24 ideas taken, with their packages, and what was refused and why. Notes: `research/mcode-*.md`. Owner's question N49 on porting code |
| 36. Look at Scafforge too | [05](05-decisions.md#what-scafforge-and-mcode-taught): what went wrong, why, and the rule or package that prevents it. The rules a machine enforces are in [02](02-repo-and-toolchain.md#tests) and [06](06-build-process.md); `02/B8`, `02/B10`, `02/B11`, `36/Q1` build them. Notes: `research/scafforge-*.md` |
| 37. A local secrets manager | [35](areas/35-project-secrets.md): `35/S1` to `35/S25`. Decisions 45 to 49 in [05](05-decisions.md#decided-in-this-plan) |
| 38. Plan every task to full completion, then build | [07](07-completion.md): 652 packages in order, with their state. [04](04-roadmap.md) for milestones and exits, `36/Q20` for the decision that version 1 is complete. The build goes on under [06](06-build-process.md) (N43) |

## How this was made

A lead (Claude) wrote the core files and ran a team through tmux-controller: a planning partner on another model family (glm-5.4 on pi) that wrote its own architecture before seeing the lead's and then argued the differences; two adversarial reviewers (Codex, two models) that also wrote the areas they knew best from the research; two fast scouts (deepseek and glm flash on pi) that read the reference code and checked the plans' factual claims against it.

| Folder | Contents |
|---|---|
| [research/](research/) | Notes on each reference with file paths: [codex](research/codex.md), [codex-surface](research/codex-surface.md), [cli-conventions](research/cli-conventions.md), [pi](research/pi.md), [oh-my-pi](research/oh-my-pi.md), [pi-server](research/pi-server.md), [tmux](research/tmux.md), [tmux-commands](research/tmux-commands.md), [openssh](research/openssh.md), [tailscale](research/tailscale.md), [tmc-today](research/tmc-today.md) (the parity checklist); [work-tracking-design](research/work-tracking-design.md) (the design of area 31, with its review dispositions); [mcp](research/mcp.md), [mcp-host-support](research/mcp-host-support.md), [mcp-in-the-references](research/mcp-in-the-references.md), [providers-and-logins](research/providers-and-logins.md), [omp-providers-and-logins](research/omp-providers-and-logins.md), [opencode](research/opencode.md); [worktree-lifecycle-design](research/worktree-lifecycle-design.md) (the design of the worktree packages of area 18); [artifacts-design](research/artifacts-design.md) (the design behind area 32) |
| [partner/](partner/) | The partner's independent proposal, its reply to the lead's architecture, and its argument with the roadmap |
| [reviews/](reviews/) | Three adversarial reviews by one reviewer, one by the other, two fact checks against the reference sources (354 checks), and the closing check. What was done about each blocker is in the revision tables of [01](01-architecture.md) and in [05](05-decisions.md); findings that were rejected say why in the file concerned |
| [tasks/](tasks/) | The briefs the team worked from |
| `../references/` | The reference source trees: codex, pi, tmux, openssh-portable, tailscale |

## Reading a cited path

Links between plan files are ordinary relative links. Source citations in running text are written from the root of this repository: `references/tmux/input.c:24` is under `references/` (not committed; fetched study material), and `../src/mcp.ts` is tmux-controller's own source at version 0.2.0, which was one level above when the plans were written and is now the checkout beside this one (`../tmux-controller/src/mcp.ts`). `research/…`, `reviews/…` and `areas/…` are under `plans/`.
