# Roadmap notes (partner, after the second review)

On `04-roadmap.md` and `05-decisions.md` as revised. Under sixty lines; each point says what I would change and why.

## Order

1. **Holder take-back on a planned restart moves to M1** (`11/S12`), crash take-back (`S13`) stays in M2. Reason: M1 claims "usable as a small, fast tmux", but the roadmap also says we work inside the node from M1 on ("we will be developing the node while working inside it", 01 decision 8). Every new binary would kill every pane of every agent building it. Planned restart is the easy half: save states at offsets, exit, take back. Without it M1 is not dogfoodable, and the team cannot be the first user the plan wants.
2. **M2 is two milestones' work.** Items 1 to 3 (sandbox first, model layer, loop, tools, approvals, agent panes, config and trust) are what "a coding agent that outlives its terminal" needs. Item 4 (extension host, SDK, model-written-extension spike, MCP client) and item 5 (crash take-back) are not. Move item 4 to M3 beside the teams (the team tools are built in, so nothing in M3 blocks on extensions) and the MCP client to M4, where the cutover needs it: today's lead reaches web search and image tools through MCP servers, and a native lead must too. M2 then has one exit check that can actually be met in a week of use.
3. **Freeze the contract at M0, the frame encoding at M1.** The `grid/*` frame format depends on the emulator spike (rows of runs or damage rectangles, `12/M6`), which cannot run before the grid and parser exist. M0 exit should freeze the three promises, the attach barrier and the names; `12/M10` freezes the bytes.
4. **Network allow-lists (`17/F8`) to M5.** "This agent may reach the registry and the test database on node B" is a mesh promise (vision 27); until there is a mesh, `none | all` is honest and cheaper than a proxy that will be redone.

## What slips, and what to cut from version 1 to protect M4

**M4 slips**: five vendor CLIs that change under us, a durable YAML workflow runner, worktrees, an MCP server with old names, network rules, survey, resources, cleanup, doctor, settings, import, side by side. Cut in this order:

1. **The YAML workflow runner (`18/T9`, `T10`) leaves M4** unless the owner runs `tmc run` daily (O13 should ask that). Native teams with fork and wait do what the five shipped flows did (vision 4); today's files run unchanged later, after cutover.
2. **Structured bridges only where the spec is in hand** (Codex app-server, pi RPC, `19/G6`, `G8`); the other three vendors cross on the screen bridge, structured later. The exit check already says what each tier promises.
3. **Import is minimal**: open tasks, unconfirmed mail, worktree refs. Transcripts stay readable in 0.2.0's folder; nothing is migrated.
4. **Cleanup and settings editor (`18/T14b`, `T14c`) to M8.** Doctor and resources stay: the rehearsal needs them.

**M5 cuts**: hole punching (M5c) and node update over the mesh (`20/N15`) leave version 1. Relay over TCP/TLS with reattach is "one system" at a latency cost; update by copy is fine for a handful of machines (02 says so). That also takes the release signing key (O10) off the critical path until there is something to sign.

**M7 cuts**: our own client for plain sshd. The `ssh` program is on every Linux and in Windows 10 and later; the node's own *server* (plain ssh attach, sftp, git, rsync, forwards) is the part nobody else gives us.

## Are these the right three gates

Two are: **G1 commit** (its failure changes the store) and **G2 link** (its failure changes M5). The third is not G3.

- **G3 "two clients"** tests rules already decided (leases, per-person drafts, frame skipping); its failure changes a rule, not an architecture. Keep it as the M1 prototype and the M2 exit check, not a gate.
- **The missing gate is confinement**: on every machine configuration we support, including this WSL2 kernel (02 could not read its Landlock line), a tool command run by a model cannot write outside its set, read the secrets folder or the node socket, or reach the network when it is `none`. Its failure changes the architecture the way G1's does (the worker-process host, or no real tools), and the second review made it the first blocker of two areas. Name it **G4 Confine** (`17/F6`, `F3`, `F11`), passed before the first real tool, as M2 item 1 already intends.
- The emulator's fidelity is the fourth proof in fact; it sits in M1's exit check, which is the right place.

## One thing nobody has planned for

**Build capacity on the one machine.** The unit of planning is a work package: one agent, one worktree, one to three days, and every one of them compiles the workspace. 02 records 8 cores and 12 GB, caps cargo jobs below 16 GB, and sends heavy builds "to another node once the mesh exists". But the roadmap runs three tracks from M0 and five from M2, two to four workers each: up to twenty agents, each with its own target directory, on a machine where one release build with LTO is already the stated limit. The mesh that would offload builds is M5; the desktop toolkit builds (wgpu, any GUI crate) are the heaviest of all and start as a spike in M1. Before M1: a shared build cache with per-agent limits, a per-worktree target budget, and one build machine reachable over ssh from day one (the Windows machine is already reachable; a Linux box for musl and GUI builds). Otherwise the parallel-tracks plan meets its first OOM in M1 and the schedule is set by `cargo`, not by the milestones.

Second, small and cheap if planned now: every duration, deadline and timestamp in the node must survive a laptop that sleeps. Linux's monotonic clock stands still during suspend; a roaming laptop (vision 15) that wakes after an hour has `Stale` waits, "ack 1 s late", hook deadlines and recording offsets all measured on a clock that did not run. One decision in `tmc-base` (boot-time clock for durations, wall clock for stamps, pairs in recordings) avoids a class of bugs nobody will attribute to suspend.
