# Task for partner: your own architecture proposal

You are the lead's planning partner for tmc-harness. The lead is drafting the architecture at the same time; you will then compare, argue and merge. So give **your own** view, not what you think the lead wants.

Write `plans/partner/proposal-1.md`. Look into the reference repos and the parent folder (today's tmux-controller, `..`) as much as you need to ground it; other agents are writing detailed maps of each into `plans/research/`, so you do not have to map them, only to understand enough to design.

The proposal should answer:

1. **The shape of the whole.** One server process, or several? What is in the server (multiplexer, agent runtime, network node, ssh, state store) and what are clients (TUI, desktop app, CLI, other servers)? What is the one protocol between them, and what does it carry (terminal cells? agent events? both)? How do two servers on two machines become one system?
2. **The agent.** What is the minimal core (pi's lesson) and what is an extension? How does one harness serve every role (lead, sub-lead, planner, reviewer, worker, subagent) without becoming a pile of modes? How are extensions written when everything is Rust (WASM? scripting? external processes over the protocol? compiled-in crates?). Give the trade-offs and pick one.
3. **What we gain from owning every layer.** Today tmc drives agent CLIs from outside through tmux (send-keys, screen reading, hooks). When the multiplexer, the agent and the network are one program: what becomes exact that is a guess today? What becomes possible that is not possible today? Give at least fifteen concrete ideas, across coordination, observability, user interface, remote work, safety and cost. Be specific: "structured turn state instead of screen scraping" is the level wanted, with how it would work.
4. **ssh and the network.** Do we implement the SSH protocol (to reach machines that only run sshd), or only our own transport between our servers, or both? Do we implement WireGuard and a coordination server like Tailscale, or something simpler (for example QUIC with our own identity keys and a relay)? What is the smallest thing that gives "every machine of ours is one network"? What do we lose with each shortcut?
5. **The desktop app** (first version: Windows, connecting to a Linux server). How is the display streamed (cell diffs, raw bytes, structured agent events)? Which Rust GUI approach, and why? What does the app show that a terminal cannot?
6. **Risks.** The five things most likely to sink this project, and how the plan should be ordered to find out early.
7. **Build order.** Milestones where each one is usable by itself, starting from an empty repo.

Be opinionated and concrete. Where you are unsure, say so and say what experiment would settle it. Then end your turn with a short report: the file, and the five decisions you hold most strongly.
