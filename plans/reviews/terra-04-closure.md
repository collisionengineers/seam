# Closure check

`closed` means the revised plan states the needed contract and check; no implementation or live test has been run.

## terra-02-core.md

- **closed — attach barrier:** snapshot/registration, filtered cursor, bounded queue and stalled-connection recovery are specified (`plans/areas/10-protocol.md:71`, `:73`, `:75`).
- **closed — holder has competing PTY readers:** sole reader/writer, byte offsets, checkpoint, ring gaps, exits and dropped SSH connections are specified (`plans/areas/11-node-and-store.md:102`, `:106`, `:114`, `:159`).
- **closed — multi-event record is not a concurrency protocol:** the single committer validates revisions and keys against staged state, and the journal record now includes the fields and result needed to rebuild deduplication (`plans/areas/11-node-and-store.md:39`, `:47`, `:54`).
- **closed — safety must follow argument-rewriting hooks:** final-argument and effect-time checks are explicit in all three areas (`plans/areas/14-agent-core.md:43`; `plans/areas/17-safety.md:62`; `plans/areas/16-config-and-extensions.md:42`).
- **closed — broker is not an in-process security boundary:** built-ins are explicitly trusted code; external code has separate OS confinement, scoped communication and descriptor restrictions (`plans/areas/17-safety.md:49`, `:51`, `:54`).
- **closed — sandbox arrives too late:** baseline broker, sandbox and cgroups precede real model-directed effects; restricted egress is refused until available (`plans/04-roadmap.md:53`; `plans/areas/14-agent-core.md:114`).
- **closed — path comparison races:** anchored directory handles, constrained resolution, hard-link/special-file policy and real concurrent filesystem tests are specified (`plans/areas/17-safety.md:58`, `:171`).
- **partly — cross-cutting journal, approvals and started tools:** staged-state validation, durable dedupe, pinned unsettled keys and first-answer revision are specified (`plans/areas/11-node-and-store.md:39`, `:54`, `:55`; `plans/areas/17-safety.md:131`); `:99` permits leaving a surviving child running and then says a replay-safe call runs again, conflicting with `:62`'s prohibition on a second attempt while the old child may run. Make the no-retry-while-alive rule explicit in the recovery table.
- **closed — cross-cutting broker boundary:** trusted code, confined guests/extensions, no inherited authority, checked pane input and final effect checks are stated (`plans/areas/17-safety.md:49`–`:62`).

## terra-03-teams.md

- **closed — screen approval repaint race:** sensitive approvals require a request-ID-bound vendor response or a person using the original UI; screen-only decisions remain pending (`plans/areas/19-guest-agents.md:60`, `:94`).
- **closed — guest delivery and ownership on failure:** one journal, local commit/outbox, separate acceptance and unknown guest outcomes are defined (`plans/areas/18-orchestration.md:13`, `:25`, `:27`); unsettled cross-node keys are pinned until settlement (`plans/areas/10-protocol.md:42`; `plans/areas/11-node-and-store.md:55`).
- **closed — tools and extensions precede their sandbox:** the M2 order gates all real effects and extension processes on broker and baseline sandbox (`plans/04-roadmap.md:53`–`:58`).
- **closed — G3 scheduled before its dependencies:** an M1 prototype precedes the production M2 gate (`plans/04-roadmap.md:19`, `:45`, `:63`).
- **closed — G1 oracle and package reference:** roadmap names the committer packages and correct crash oracle (`plans/04-roadmap.md:17`); area 11's record now includes the recoverable dedupe fields (`plans/areas/11-node-and-store.md:39`, `:55`).
- **closed — Windows restricted token/job claimed as file sandbox:** revised Windows plan states those limits, names ACL/identity requirements and refuses unenforceable modes (`plans/areas/24-windows.md:37`, `:64`).
- **closed — Windows proxy environment claimed as confinement:** Windows plan now requires OS enforcement or refusal, with direct-socket, DNS and loopback tests (`plans/areas/24-windows.md:39`, `:64`).
- **closed — signing advice conflicts with update path:** signed release key is required before M5 node updates; the Windows installer certificate is a separate decision (`plans/05-decisions.md:20`; `plans/04-roadmap.md:89`).
