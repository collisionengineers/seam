# Seam: the brief every planning agent reads first

This folder holds the plans for **Seam** (called tmc-harness until 2026-12-05; the folder keeps that name until the repository exists): our own agent harness, written from scratch. Nothing is built yet. The work now is planning only: no product code, no installs, no git commits, no pushes.

## What the owner asked for

1. **One harness that is good in every role**: controller, lead, sub-lead, planner, reviewer, worker, subagent. Varied and strong in all of them.
2. **In the style of pi, improved with what Codex does better.** Small core, very customisable and configurable, fast. Codex is the second model harness to learn from, in particular its **app-server** (a server that owns agent threads and that clients talk to over a protocol).
3. **A terminal multiplexer like tmux built into the harness.** Starting the harness starts an agent *and* a server like tmux's: sessions, windows, panes, detach and attach, many clients.
4. **All of tmc (the existing tmux-controller) built in**, every function it has: teams, spawning agents, mail between agents, turn-end reports, task board, delegate and swarm jobs, workflows, profiles, permission modes, worktrees, other machines, approvals, observers, and so on.
5. **Our own ssh**, integrated: remote shells, remote panes, remote agents, managed by the same server.
6. **Our own Tailscale-like network**, integrated: every machine that runs the harness joins one private network of ours, with identity, NAT traversal and relays.
7. **A desktop app** that shows and controls the server: the display is streamed from wherever the server runs (for example a Linux server), and what the person types in the app lands in an agent's composer. The agents still run in interactive mode.
8. **Everything in Rust.** No exceptions.
9. **Speed and efficiency matter most**: powerful, but lightweight and minimal, and very configurable.
10. **Version 1 runs on Linux** for the main parts (server, agent, multiplexer, ssh, network, terminal client). **The desktop app's first version is for Windows**, connecting to a Linux server. **A Windows version of the whole thing (server and all) is planned too**, as its own plan after version 1: do not design it out (ConPTY instead of PTYs, named pipes, no fork, a Windows sandbox), do not put it into version 1. macOS likewise comes later.

The owner's picture of it: *one server that is like Tailscale, tmux and ssh together, with our own agent inside it that we fully control.* The parts working in tandem should make coordinating and orchestrating agents much stronger than today, and should allow things that separate tools cannot do. Better user interface is wanted too: what can we show and display once we own every layer?

Added by the owner on 2026-12-05, while the plans were being written:

11. **A solid design for the interface, layout and interaction of everything**: the terminal client, the agent's own interface in it, and the desktop app. It works like the agent CLIs people already know: `/` commands, `@` for files and other things, and the rest of what they have. Nice, easy, simple.
12. **The multiplexer is easy to use**: the mouse works everywhere, there is an easy overview of everything that is running, and nobody has to learn tmux first.
13. **Connecting is simple** for the person, in the terminal and in the desktop app: to the local node, to another machine, to a new machine.
14. **Full MCP, both ways.** Claude Code and agy (and the others) can still use the plugin as before. They can be agents *of* the new harness (teammates in its teams), and they can lead from outside and use the harness for some of their workers. Native agents use MCP servers too.

Added by the owner on 2026-12-05, with the answers to the sixteen questions ([05](05-decisions.md)):

15. **The name is Seam.** The system has become its own thing. `tmc` in these plans now means today's tmux-controller, or the alias kept for it.
16. **Connecting is easy and seamless, whatever is underneath**: one machine shows a code and you enter it on the other, "or even easier than that".
17. **Full control, to optimise every element.** Speed and efficiency are the reason for Rust. Where something is not our own Rust, the plan says why.
18. **The build runs through issues and pull requests.** GLM and GPT models review; Opus is the final reviewer before a merge, unless the owner names Fable. *Note, 2026-12-07:* issues until the M4 cutover, then Seam tickets; pull requests stay ([N15](05-decisions.md#answered-on-2026-12-07)).
19. **More build tracks, on two machines**: this one and `rowan` on the tailnet.
20. **The first real project on Seam is an Android controller app for Seam.**
21. **Agents work together well**: how they interact, communicate and collaborate is designed as a whole, down to "can they send each other files?".
22. **Learn from oh-my-pi** (`references/oh-my-pi`): look it over for ideas and concepts.

Added on 2026-12-06, when the build started:

23. **Full MCP, all of it**: "full mcp functionality and support, including tasks, apps, elicitations, and also providing support for the earlier protocol."
24. **Our own ecosystem may go further than the standards**: "For our own app we could also just enhance anything", for example "better versions of tasks, dynamic workflows".
25. **Cloud agents through other CLIs**: "we still want to be able to integrate other clis to launch cloud agents".
26. **The Codex app-server**: use it, "unless we can build our own and use our codex subscription through that".
27. **OAuth logins**: "we do need to support oauthing things - everthing we can".
28. **Many providers**: "Look at how all of them can support so many different providers and we need to be too."
29. **Study opencode in depth** (clone it): "how it works, its design and features". Also pi and oh-my-pi again for providers and logins.
30. **Build it all**: "As there are no further decisions, proceed to full implementation. Implement full plans end to end." Agents run without permission prompts on the build machine (the owner's answer of 2026-12-06).
31. "add rewind-and-fork, speculative runs and reactive rules to the plan".

Added on 2026-12-07:

32. **Work tracking and shared context**: "tickets or something that contains tasks / todos for the agents and the operator to see and interact with. Maybe a message board for the operator and the agents. Maybe a way we can attach files and notes and images... it would be shared context and information for agents". Of the owner's earlier tracker, Kanmer: it "was quite good, but the process itself became a bit too cumbersome"; its concepts come in with improved design and utility. Planned in [area 31](areas/31-work-and-context.md) as boards and tickets for any project: tasks and todos that the operator and the agents both see and act on; a message board; files, notes and images attached, which agents can read and see; questions from agents with the answers going back to them; one list of what waits for the operator. Kanmer's concepts without its process weight.

33. **Artifacts for the operator, and answers coming back**: "agents can create these artifacts and share them for the operator either within the desktop app or on any pc, over Seam's own mesh network. And the answers to any questions can go into the agent or on the agents shared space." It must be "easy and user friendly". The artifacts the owner showed are HTML pages with questions in them, and a page's questions are answered where the person is, in Seam's own controls. Planned in [areas/32](areas/32-artifacts.md); the owner's answers are N25 to N29 in [05](05-decisions.md#answered-on-2026-12-07).

34. **Worktree management is key, and so is general agent orchestration**: "Hopefully we have some good worktree management planned/intended for seam, if not, we need to examine that, as its key. General agent orchestration and such is also important to have planned." Worktree management is a feature of Seam for any Git project, and its first test is the failure of 2026-12-06: after a day of a twelve-agent team 23 worktrees stood on one machine and 4 on another, 15 of them detached review checkouts, nothing recorded which were safe to delete, two held work that was on no remote, and build output filled the disk.

Added on 2026-12-14:

35. **Take what is good in mcode**: "a rust coding agent with some interesting concepts. I wanted to try and integrate parts of this into our project too." mcode is the owner's own Rust coding agent. It was examined in full by three planners ([astra](research/mcode-astra.md), [carbon](research/mcode-carbon.md), [glm](research/mcode-glm.md)). What Seam takes from it, and what it does not, is in [05](05-decisions.md#ideas-taken-from-mcode).

36. **Look at Scafforge too**: "this one was what mcode was initially built under but theres many iterations of it / issues". Scafforge is the owner's earlier system for running agents on a project, in seven repositories. The three notes ([astra](research/scafforge-astra.md), [carbon](research/scafforge-carbon.md), [glm](research/scafforge-glm.md)) say why its iterations failed. What Seam must not repeat is in [05](05-decisions.md#what-scafforge-and-mcode-taught) and is enforced by the rules of [06](06-build-process.md).

37. **A local secrets manager**: "built in local secrets manager maybe?" The owner asked this when the examination found that nothing in the plan stopped an agent from reading a project's `.env` and sending it to a model provider. Planned in [areas/35](areas/35-project-secrets.md).

38. **Plan every task to the full completion of Seam, then build it**: "plan out tasks until full completion of the seam project, including any new additions or improvements", as "the ultimate agent harness, no effort spared on complexity, including full use of all our other ideas and features including the shared "tmux" server, the built in ssh control, sharing context, files, tasks, the mcp tools and the harness and everything else working together." Then: "start the build as well once the plan is done also years is fine". The whole list, in order, with what is done marked, is [07 · Completion](07-completion.md). The additions are areas [33](areas/33-missions-and-evidence.md) to [37](areas/37-editor-bridge.md). No package is cut or put off for the calendar's sake.

## Where things are

| Path (from `tmc-harness/`) | What |
|---|---|
| `references/pi` | pi, the coding agent (TypeScript). Style model. |
| `references/oh-my-pi` | oh-my-pi, a fork of pi with Rust parts (cloned 2026-12-05). Notes in `research/oh-my-pi.md`. |
| `references/opencode` | opencode (cloned 2026-12-06). Notes in `research/opencode.md`. |
| `references/mcode` | mcode, the owner's Rust coding agent (copied 2026-12-14). Notes in `research/mcode-*.md`. |
| `references/scafforge` | Scafforge, seven repositories (copied 2026-12-14). Notes in `research/scafforge-*.md`. |
| `references/codex` | OpenAI Codex CLI (`codex-rs/` is the Rust workspace; see `app-server*`, `core`, `exec-server`, `tui`). |
| `references/tmux` | tmux (C). |
| `references/openssh-portable` | OpenSSH (C). `PROTOCOL*` files describe the protocol extensions. |
| `references/tailscale` | Tailscale (Go). |
| `..` (the parent folder) | tmux-controller as it is today (TypeScript): `src/core`, `src/harness`, `skills/`, `docs/`, `README.md`. |
| `plans/` | The plans. `plans/research/` for research notes, `plans/reviews/` for reviews, `plans/partner/` for the planning partner's drafts. |

The reference repos are read-only study material. Never edit them.

## Rules for every agent on this team

- **Planning only.** Do not write product code, install anything, run builds of the reference repos, commit, push, or use the network beyond what your CLI needs to run.
- **Write only inside `plans/`**, and only the file named in your task.
- **Say only what you checked.** Every claim about a reference repo carries a path (`references/tmux/server.c`, with a function name or line where it helps). Mark a guess as a guess.
- **Stay on the task you were given.** If you see something important outside it, add one line under "Seen in passing" and go on.
- **Keep notes dense.** No introductions, no summaries of the summary. Tables and lists over prose.
- **End your turn with a short report**: the file you wrote, and at most five lines on what matters most. The lead reads the file.

## Format of a research note (`plans/research/<name>.md`)

1. **What it is**: the parts and how they talk to each other (processes, threads, sockets, protocols, files on disk).
2. **The map**: a table of component, path, size (lines), what it does.
3. **What we must keep**: the behaviour a rewrite in Rust cannot leave out, smallest useful core first.
4. **What we can drop**: features and legacy we do not need.
5. **Ideas worth taking**: design decisions that are good and why.
6. **Weak spots**: what is slow, complicated or limiting, and what we could do better because we own every layer.
7. **Open questions.**
