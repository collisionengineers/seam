# 00 · Vision

## What we are building

**Seam** is one program that is an agent harness, a terminal multiplexer, a remote-access tool and a private network at the same time. Starting it starts a server (the **node**) and an agent inside it. The node keeps running when the terminal closes. A terminal client and a desktop app attach to it, from the same machine or from any other machine of ours.

Today these are five separate tools held together from the outside: an agent CLI, tmux, ssh, Tailscale and tmux-controller. Each one is blind to the others. tmux does not know a pane holds an agent. The agent does not know it runs in a pane, or that another machine exists. tmux-controller reads screens and sends keystrokes to make them work together. Seam replaces all five with one program in which every part knows about the others.

## The words we use

| Word | Meaning |
|---|---|
| **node** | One running Seam server: one per user per machine. It owns panes, agents, state and the machine's place in the network. |
| **session, window, pane** | As in tmux. A session is a named workspace, a window is a screen of panes, a pane is one rectangle. |
| **terminal pane** | A pane that runs a program on a PTY (a shell, an editor, another vendor's agent CLI). |
| **agent pane** | A pane that shows one of our own agents: its transcript and its composer. It has no PTY. Each client draws it from structured data. |
| **view pane** | A pane that shows node state: a task board, a team tree, a job log, the network map. |
| **thread, turn, item** | An agent's conversation, one round of work in it, and one typed part of a round (a message, a tool call, a file change, an approval). |
| **agent** | A thread with a profile, running in the node. It exists whether or not a pane shows it. |
| **guest** | Another vendor's agent CLI (Claude Code, Codex, Antigravity, opencode, pi) running in a terminal pane and taking part in teams. |
| **profile** | The data that makes an agent what it is: model, thinking level, instructions, tools, permissions, limits. A role is a profile. |
| **team** | A tree of agents (and guests) with a lead, a mailbox and a task board. |
| **board** | The shared place for a project's work: its tickets, posts and questions, with members who may see and change them. It needs no Git and no folder. It lives on one node, its home. |
| **ticket** (task) | One unit of work on a board: a title, optionally a description, a "done when", a checklist, labels and links. Who holds it and what has been ticked are facts the node keeps. The code word is `task`. |
| **post** | A message on a board's thread or a ticket's thread, read by whoever is a member. Only naming an agent wakes it. |
| **question** | What an agent asks a person with options and, if it has one, its recommendation (`ask`). The answer goes back to the agent that asked. |
| **mesh** | Our private network: every node and every desktop app is a member, with its own key. |
| **link** | The connection between two nodes: direct when possible, through a relay when not. |
| **client** | A program a person uses: the terminal client (`seam`), the desktop app, the command line. Clients hold no state that matters. |
| **artifact** | A page, report, image or note that an agent publishes for a person. The node keeps it in numbered versions; its questions are one `ask`, answered in Seam. |
| **share** | A read-only link to one artifact, minted by a person and signed by the node, for a PC that cannot run Seam. It lasts seven days and can be revoked. |

## Principles

1. **One node owns everything.** Panes, threads, mail, tasks, approvals, links: all are objects in the node, with stable IDs, saved to disk, reachable through one protocol. Clients only show and send.
2. **Exact where we own it, honest where we do not.** For our own agents nothing reads a screen to learn a state the node could know: a turn end is an event, a delivered message is an item in a thread, an approval is a request with an ID. For guests the node says which of these it can promise for that vendor's interface and shows `unconfirmed` instead of guessing.
3. **Small core, everything else is data or an extension** (pi's lesson). The agent core is a loop, a model layer and a handful of tools. Roles, workflows, layouts, keys, themes, skills and prompts are files. More behaviour comes from extensions.
4. **An agent is cheap; a pane is a view.** An agent is a task in the node, a few megabytes, not a separate program of several hundred. Fifty agents is ordinary. A pane shows an agent when someone wants to look.
5. **One protocol for every client and every node.** The terminal client, the desktop app, the command line, an extension and another node all speak it. What one can do, all can do.
6. **Every machine is one system.** A pane, an agent or a file on another node is addressed the same way as a local one. Where something runs is a setting, not a different tool.
7. **Fast and light.** No polling and no screen scraping for anything the node itself runs (guests in a terminal pane are the stated exception: where a vendor's program offers no structured interface, its screen is read, and the plans say what that can and cannot establish). No runtime to install. One static binary. Budgets are written down and tested ([02](02-repo-and-toolchain.md#performance-budgets)).
8. **All Rust.** Every line we write. Dependencies are pure Rust wherever a sound one exists ([05](05-decisions.md) lists the exceptions to decide).
9. **Guests stay welcome.** Other vendors' CLIs keep working in panes and in teams. Our own agent is the best citizen, not the only one.
10. **Each milestone is usable by itself**, and we use it ourselves from the first one.
11. **Questions are data, and answers are not grants.** A question is a typed object that every client draws and answers itself. A page an agent made is a document that is only shown. What counts as the person's answer is shown to them by Seam and kept in Seam, and it informs the agent: it never approves, grants or runs anything.
12. **A worker never shapes the evidence that judges it.** What counts as done is agreed before the work, checked by the node from a definition the worker cannot edit, and recorded with what actually ran. A check that was skipped has not passed, and what a worker says about its own work is a claim. This is what the owner's earlier systems taught ([05](05-decisions.md#what-scafforge-and-mcode-taught)).

## What becomes possible when the layers are one

These are the reasons to build this instead of improving the five tools. Each is used in the area plans.

### Coordination

1. **Turn state is a fact.** A native agent's state (idle, thinking, running a tool, waiting for approval, waiting for input, compacting, failed) is a field the node sets. No hooks, no sweeper, no "stuck busy" agents. (Guests: as exact as their bridge allows.)
2. **Messages are delivered into the thread.** Queue, steer and interrupt are operations with an acknowledgement, not pasted text and an Enter key. To a native agent a message cannot be lost, doubled or typed into the wrong prompt.
3. **One wait for everything.** `wait` takes any condition on the event stream: an agent goes idle, a task is done, a pane prints a pattern, a command exits, a file changes, a link comes up. Agents and people use the same one.
4. **Threads are data, so they fork and move.** A lead forks its own thread to make a worker that already knows everything the lead knows; where the provider caches prompt prefixes, the shared prefix is cheap. A thread can be handed to another model and, after version 1, moved to another node with its worktree.
5. **Agents without panes.** A sub-lead with ten helpers is eleven threads, not eleven windows. Any of them can be put in a pane, on any client, at any time, and taken out again.
6. **Limits the node enforces.** A child never has more than its parent: permissions, folders, tools, network, budget. Today that is a convention checked at spawn; here the node refuses the call.
7. **Budgets and rate limits across the whole tree.** The node counts the tokens its native agents spend, as the providers report them. It stops a subtree at its budget, and it schedules requests so twenty agents on one API key do not all hit the limit together.
8. **Placement by load.** Every node reports its load over the mesh, so the choice of machine is informed. In version 1 a person or a lead names the node; automatic placement comes after.
9. **A lead reads its team structurally.** It subscribes to a child's items (with a filter: only tool calls, only errors, only the final answer) instead of reading a screen. An observer is a subscription.
9a. **Work state is shared and durable.** A board, not anyone's memory, says who does what and what waits for whom: the same tickets, posts and questions for the person and for every agent, kept in the node's journal, so a restart, a closed terminal or a stopped lead loses nothing ([areas/31](areas/31-work-and-context.md)).

### Working with programs

10. **The agent's shell is a pane.** Every command an agent runs is a real terminal pane, shown or hidden. A person can look at it, type into it (a password, a prompt the agent did not expect), or take it over. A dev server the agent started is a pane that stays.
11. **Command blocks.** With shell integration the node marks where each command starts and ends in a pane, so "the output of the last command" and its exit code are exact, for agents and for people. Programs that do not emit the marks get a weaker fallback, and the marks are treated as claims by the program, not as proof.
12. **Agents can use full-screen programs.** A tool reads a pane as a grid with the cursor, waits until the screen is stable and sends keys. Our agent can drive an editor, a debugger, or another vendor's agent CLI.
13. **Named ports.** A server started in a pane on any node is reachable from any other node and from the desktop app by name, through the mesh. No port numbers to remember, nothing opened to the internet.

### Remote work

14. **A window can mix machines.** The left pane is a shell here, the right one an agent on the build server, the bottom one a log on a third machine.
15. **Roaming terminals.** A pane's display is synchronised state, not a replayed stream. A laptop that sleeps, changes network or drops to a relay reattaches and gets the current screen at once. A slow link skips frames, never the program.
16. **A new machine in one command.** `seam node add user@host` logs in with ssh, copies the one binary, starts the node and joins it to the mesh. Our own program cannot differ between machines unnoticed, because it is one binary checked by hash and every node reports its version; configuration is carried by the node, not copied by hand. What still differs per machine (operating system, the vendor CLIs installed, their logins) is reported, not hidden.
17. **Stock ssh still works, both ways.** Our node can open panes on machines that only run sshd, and any ssh client (a phone) can attach to our node.

### What a person sees

18. **One approval inbox.** Every pending approval from every agent on every machine in one list, each with the full command, the diff, the agent's reason and its place in the team. Answer from the terminal, the desktop or a phone.
19. **The team as a live tree**: who leads whom, each agent's state, model, current tool, tokens and cost, updated as events arrive.
20. **A timeline.** Turns, tool calls, messages and approvals of the whole team on one time axis. Click a point to see every pane and transcript as it was then, as far as their recordings reach; gaps are shown. The session and cross-node timeline is M8 in [23](areas/23-interface-and-observability.md#recording-and-replay).
21. **Replay.** Threads are kept whole; panes are recorded within a size limit that can be raised. "What happened while I was away" is a question the node can answer, and a failed run can be watched again as far back as its recording reaches.
22. **Search across everything kept.** One search over the transcripts, the recorded terminal output and the mail that each node still holds and that the person asking may see, on all nodes that can be reached.
23. **A wall of panes.** The desktop app shows every pane of a team as a live thumbnail. The node sends each at the rate its size deserves.
24. **Rich where it helps.** The desktop app draws an agent's transcript as formatted text, diffs, images and tables; the terminal client draws the same items as text. Typing in either lands in the same composer.
25. **The network map.** Nodes, links (direct or relayed), latency, what runs where.

### Safety and cost

26. **Sandbox per agent, enforced by the operating system**: every command an agent runs is a child process confined to that agent's files, processes and network, and the node refuses to start it when it cannot confine it. A reviewer cannot write. A worker reaches its worktree and nothing else.
27. **Network rules per agent.** An agent's commands run in their own network namespace whose only way out is the node, so "this agent may reach the package registry and the test database on node B, nothing else" is one rule the node can enforce.
28. **Resource accounting per agent.** Each agent's processes run in their own control group: their memory and CPU are measured, limited and killed as a tree. The node's own use is shared and shown as one line.
29. **Memory.** Today an agent costs roughly 0.75 GB. An idle agent of ours costs its transcript.
30. **Secrets stay in the node.** The node uses a key on an agent's behalf; the agent's processes cannot read the user's key files. A project's own secrets are kept the same way: an agent cannot read `.env` in any mode, a Protected value never reaches code an agent can edit, and known literal and encoded forms of a stored value are removed before any model request, transcript or recording. The node uses it for the agent, or hands a value a person has declared a disposable Fixture to one approved command; for that value the removal is a second line only, and the command's own code can encode or send it ([areas/35](areas/35-project-secrets.md)).

## What we are not building

- A general VPN product, an ssh replacement for the world, or a tmux clone with every feature. Each part is built to the extent Seam needs it.
- A hosted service. Everything runs on our own machines.
- A project-management suite: no stages, required documents, priorities, sprints or estimates. A board holds tickets, posts and questions, and nothing walks a ticket through steps ([areas/31](areas/31-work-and-context.md)).
- Compatibility with tmux's command language or config files. We keep the concepts, not the syntax. (A table from tmux commands to ours is part of the docs.)
- Support for every platform in version 1. Linux first for the node; Windows first for the desktop app; a full Windows node has its own plan ([areas/24](areas/24-windows.md)).
