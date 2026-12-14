# 17 · Safety: rules, approvals, sandbox and limits

What an agent may do, who decides when it asks, and what stops it when it should not. When this area is finished, every action of every agent goes through one checked path, a reviewer profile really cannot write, a worker really cannot leave its worktree, approvals from all agents on all machines arrive in one inbox with the exact request, and every decision is on record.

Three separate things, kept separate (Codex's lesson: `research/codex.md`, "Core execution and safety"): **rules** decide allow, ask or deny; the **sandbox** enforces what the operating system can enforce; **approvals** carry a question to someone who may answer. A rule is not a sandbox, and a reviewing model is not a person.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Principals and capability sets; children get a subset | Network rules per agent enforced through the mesh (own network namespace routed by the node) | Trusting an identity or a permission a client or a peer merely states |
| The broker: one checked path for files, processes, panes, network, other agents | Windows sandbox ([areas/24](24-windows.md)) | Raising a mode to get past a prompt |
| Rules: allow / ask / deny over tools, commands, paths, hosts, MCP tools | Signed audit log | Silent fallback when a requested policy cannot be enforced |
| Permission modes as named rule sets (`plan`, `ask`, `edit`, `auto`, `bypass`) | Short-lived scoped credentials issued per task | |
| Approvals as objects; routing; one inbox; timeouts | | |
| Linux sandbox for tool commands, guests and extensions: namespaces, Landlock, seccomp, cgroup v2 | | |
| Budgets (tokens, cost, time, processes) per agent and subtree | | |
| Project trust; secrets never reach agents | | |
| Audit log | | |

## Design

### Principals and capabilities

Everything that acts has a **principal**: a person on a client (`person:alex@desktop`), an agent (`agent:team/name`), a guest, an extension, a peer node. The node sets the principal from how the connection was authenticated ([areas/10](10-protocol.md), hello) or from the thread it is running; it is never taken from a message's content.

Each principal has a **capability set**:

```
Capabilities {
  mode,                      // named rule set
  rules: [Rule],             // extra allow / ask / deny
  fs:   { read: [paths], write: [paths] },
  net:  { hosts: allow-list | all | none },
  tools: allow-list,  mcp: allow-list,
  spawn: { may, max_children, max_depth, profiles: allow-list, nodes: allow-list },
  outward: [push, merge, pull_request, publish, install, cloud, other_node],   // opt-in, each named
  budget: { tokens, cost, wall_time, processes, memory },
  answer_approvals_for: [principals],
}
```

**A child's set is cut from its parent's**: `spawn` computes `requested ∩ parent` field by field and records both the requested and the effective set. "Cut" is defined per field so there is nothing to interpret: `mode` is the stricter of the two (order `plan < ask < edit < auto < bypass`); `rules` are the parent's `ask` and `deny` rules (always inherited), then the child's own `ask` and `deny` rules, and an `allow` only when both the request and the parent have it: a child never gains an `allow` its parent does not have, and a parent's mode default is not a rule that a child's `allow` could outrank, so `17/F2` also caps every decision by the parent's decision on the same operation, the mode default included; `fs` and `net` sets are intersections (a path is allowed only if both allow it; denials are united); `tools`, `mcp`, `outward` and spawn allow-lists are intersections; every number in `budget` and `spawn` is the smaller one, and `spawn.max_depth` is one less than the parent's, so it shrinks by one per level and depth 0 may not spawn. Only a person with `admin` on the parent can raise a parent's own ceiling, as a recorded change. An agent cannot give what it does not have, however the request is phrased and whichever profile it names. This is today's `ceiling.ts` made a property of the node instead of a check at one call site (`research/tmc-today.md` §3, "Permissions"). Outward actions are opt-in exactly as in today's skills: not listed means no, in every mode.

**On the wire, a set fails closed.** Every limit is stated, finite or explicitly `unlimited`; a missing limit or an unknown field is a decode error. That is the one exception in the protocol to "unknown fields are ignored" ([areas/10](10-protocol.md), rule 2): an unknown field may be a restriction, and ignoring it would grant more than was meant. A peer is only ever sent a set in the form of the protocol version both sides agreed, so a newer set never breaks an older peer's `hello`. A root has one wire spelling (`/a/b`, `C:\a\b`, `\\server\share\a\b`; `.` and empty components dropped, any `..` component refused, device paths refused) and is opaque on clients; a spelling is never a grant: the broker derives a child's root handles from the parent's held handles, never by resolving the child's spelling on its own (`17/F3`). An MCP grant is structured, a server or one named tool of it, so that a whole server cut with one of its tools is that tool.

The types live in two crates: `seam-proto` holds the capability set's data types and their schema, because clients receive the set in `hello`; `seam-safety` holds the cut and the enforcement, and owns an effective-grant type that only the cut can produce, so a set decoded from the wire or the journal is data and confers nothing.

### The broker

Agents are tasks in the node and share its address space, so isolation cannot come from the task. There are two kinds of code, and they are held by two different things:

**Inside the trusted base: the node and its built-in tools.** This is our code, in our process, with the node's rights. Here the broker is a *discipline*, not a wall: a built-in tool receives a broker handle bound to its thread's principal and has no other sanctioned way to open a file, start a process, write to a pane, open a socket, send mail or spawn; the broker checks rules and capabilities, records the decision, and performs the effect. What makes the discipline hold is review and structure: the trusted base is kept small and listed (`seam-node`, `seam-safety`, `seam-tools`, `seam-store`, `seam-sys`); a lint forbids file, process and socket APIs in tool code outside the broker; `unsafe` is forbidden outside `seam-sys`; dependencies of these crates are few and audited (02). A bug here is a bug in the node. We say so instead of calling it a sandbox.

**Outside it: everything that runs code we did not write.** Shell commands, guests, extensions, MCP servers and anything a model produces run as child processes, and here the wall is the operating system, not the broker:

- started by the broker with a sandbox profile derived from the capability set (next section);
- with no inherited file descriptors except the ones passed on purpose (everything else is close-on-exec; the spawner starts from an empty descriptor table);
- with no access to the node's socket folder, state folder or secrets. A child that must talk to the node (an extension, a guest's MCP bridge) gets its own socket pair or a socket that accepts one token scoped to its principal;
- with a cleaned environment.

**File access by handle, not by path.** Comparing a resolved path and then opening it can be raced: a link or folder is swapped between the check and the open. So the broker never does that. For each allowed root it holds a directory handle; every open is made relative to such a handle with the kernel refusing to leave it (`openat2` with `RESOLVE_BENEATH` and no magic links; where that call is missing, component-by-component opens with `O_NOFOLLOW`). The tool gets the opened handle and uses that handle to the end. Writes refuse special files, and refuse a file with more than one hard link unless the rule allows it (a hard link can point at a file outside the root). `search` walks through the same handles. A child's root is opened beneath the parent's handle the same way, on Windows too, with no Win32 name normalisation: a trailing dot or space, a reserved name such as `CON`, an alternate data stream are spellings like any other in the set, kept as written, and the opener gives them no other meaning ([areas/24](24-windows.md)).

**Nothing an agent starts is a standing permission.** The `shell` tool runs one process per command, each checked before it starts and inside the sandbox; a background command or a pane that belongs to someone else is reached only through `pane send`, which is checked as input to that pane and, for another principal's pane, needs a grant ([areas/14](14-agent-core.md), tools `shell` and `pane`).

**Order of checks at a tool call:** hooks, then the broker on the final arguments, then (if `ask`) an approval bound to exactly that operation, then the effect with a re-check ([areas/14](14-agent-core.md), the loop).

**History, candidate folders and rule effects.** Use the same broker for image capture, guarded undo and worktree materialisation in [30](30-history-and-automation.md). A reactive rule dispatch carries its owner and captured ceiling, with current rights checked again at effect time. The reactive rule cannot grant anything or answer an approval. Speculative children have independent workspaces and cgroups inside one reservation ledger. Their tool network stays closed and published ports disabled unless a fresh grant for that exact action is enforceable. Refuse a speculative run if its isolation cannot be enforced. It cannot fall back to bypass.

### Rules and modes

A rule: `{ effect: allow | ask | deny, match: tool | command prefix | path glob | host | mcp server/tool, scope, reason }`. On the wire the match is named `match`; `scope` is defined by `17/F2`, with the engine that evaluates it. Deny beats ask beats allow. Commands are matched on a parsed form (program and arguments, per segment of a pipeline), never on a raw string. The parser recognises a deliberately small language: simple commands joined by `&&`, `||`, `;` and pipes, with literal arguments. Anything else (substitutions, expansions that can run code, redirections to paths, `eval`, here-documents, functions, a shell dialect it was not told about) is `ask`. "Read-only command" means a program and argument pattern from a shipped list (`ls`, `cat`, `git status`, `git diff`…), matched on that parsed form; and even those run inside the sandbox, so the list being wrong costs a prompt that was skipped, not an escape. This is Codex's exec policy and tmc's bash rules, in one engine (`research/codex.md`; `research/tmc-today.md` §6, "Tool rules and isolation").

Modes are shipped rule sets with sandbox defaults:

| Mode | Files | Commands | Network | Asks |
|---|---|---|---|---|
| `plan` | read only | read-only commands run; others denied | none | never |
| `ask` | read; writes ask | read-only run; others ask | ask | often |
| `edit` | read; write inside its folders | read-only run; others ask | ask | sometimes |
| `auto` | read; write inside its folders | all run inside the sandbox; risky ones ask | allow-list | rarely |
| `bypass` | all | all, no general sandbox (the sensitive-file masks of [35](35-project-secrets.md) stay) | all | never |

Today's tmc has six modes (`manual`, `acceptEdits`, `auto`, `bypass`, `plan`, `dontAsk`, with `ask` and `default` as aliases of `manual`: `../src/core/permissions.ts`). The names above are ours; old names are accepted and mapped, so profiles carry over:

| Today | Here |
|---|---|
| `manual`, `default`, `ask` | `ask` |
| `acceptEdits` | `edit` |
| `auto` | `auto` |
| `plan` | `plan` |
| `bypass` | `bypass` |
| `dontAsk` | `ask` with `on_ask: deny` (a profile field: whatever would ask is denied instead, so the agent never stops at a prompt; today's `observer-claude` profile uses it) |

`bypass` is only ever set by a person's explicit choice, per agent, and is recorded. It is a different and weaker guarantee, not a mode of the same one: no general sandbox and no asks, except that the sensitive-file floor of [35](35-project-secrets.md) still holds — `.env` and credential files stay denied to tools and masked or refused for commands; the views show it on the agent at all times.

In every mode the `net.hosts` list is a hard ceiling: a mode's "ask", and its "allow-list", never make a host that the set does not list reachable, and `17/F4` enforces it so.

### The sandbox (Linux)

Built in `seam-sys` from kernel features, no external helper program. It comes in two steps, because the first tool that runs a command needs the first step:

**Baseline (M2, before the shell tool or any guest or extension is switched on):**

- **Files:** Landlock rules for the read and write sets (it needs no privileges and works where user namespaces are restricted), plus a mount namespace where the kernel allows one.
- **Processes:** PID namespace where available, `no_new_privs`, a seccomp filter (deny mounting, kernel modules, tracing other processes, raw sockets, and creating new user namespaces).
- **Descriptors and environment:** as in "The broker": nothing inherited, node paths and secrets not reachable.
- **Resources:** every agent has a cgroup under the node's delegated subtree; its children live there. Memory and process limits come from `budget`; the group is frozen or killed as a whole. Usage per agent is read from the cgroup: exact for the agent's children. The node's own memory and CPU are shared and reported as one separate line.
- **Network:** only the two simple settings: `none` (a network namespace with nothing in it, or, where namespaces are unavailable, a seccomp rule denying socket creation except unix sockets that were passed in) and `all`.

**Full (M4):**

- **Network `allow-list`:** a network namespace whose only way out is the node's proxy. The proxy does the name lookup itself, checks the *name* against the list, connects to the address it resolved (so a name that later changes its address, or resolves to a private address, cannot be used to reach something else), refuses address literals unless listed, and is the only DNS the child can reach. Unix sockets other than the ones passed in are not reachable because the socket folder is not in the file rules.
- Per-agent rules for forwarded ports and the mesh (with areas/20).

**The probe.** Kernel features differ by machine, distribution and container (Landlock exists in versions with different abilities; user namespaces may be off; cgroup delegation may be missing; WSL differs again). `seam doctor` and every spawn run a probe that tests each feature by using it, and maps each promise in a profile to the features that keep it.

**Fail closed.** `seam doctor` and every spawn check what this kernel allows. If a profile asks for something that cannot be enforced here (no user namespaces, no cgroup delegation, a Landlock version without the needed right), the spawn is refused with the reason, or the person explicitly accepts the weaker enforcement for that profile on that machine, which is recorded and shown on the agent. Never silently.

**Limits the probe states for worktrees and build output** ([18](18-orchestration.md#worktrees-review-checkouts-and-build-space)). Each is a capability that is tested on the machine and refused where it fails, never assumed:

- *Shared Git directory.* Landlock grants rights to a hierarchy, so a writable common Git directory cannot have `refs/heads/main` subtracted from it. A profile that requires isolation therefore gets a separate clone with its own common directory, or is refused. A profile may use the shared directory only after a person explicitly accepts the weaker enforcement for that agent and host (the acceptance of "Fail closed" above); it is shown on the agent for as long as it holds, with the shared-ref hazard, and nothing is claimed about branch protection. `18/W0` is the spike that records what each supported kernel and filesystem allows.
- *A checkout's `target/`.* A writable checkout grant cannot exclude its `target/` child by Landlock alone. A profile that must keep build output out of the checkout needs a verified mount-namespace layout or is refused.
- *Direct Cargo.* The `shell` tool's admission (`18/W3a`) gives one build slot per admitted command and exports the target directory to it. A `pane send`, an interactive shell or a guest outside that admission is shown as `uncontrolled`, and no hard bound is claimed for it.
- *Quota.* A byte limit on build output exists only where the probe finds an enforced quota or a size-limited backing store (`18/W3b`). Setting it up needs an administrator once, by hand; setup never uses `sudo`.

The `git` child that the node starts for worktree effects is one of the sandboxed children of this section, with a narrow, per-effect profile, no hooks and no inherited credentials.

A guest CLI brings its own sandbox and permission system. The node's sandbox wraps it from outside; the guest's own settings are set as close to the capability set as its adapter can express, and the difference is shown ([areas/19](19-guest-agents.md)).

### Approvals

An approval is an object in the journal:

```
Approval { id, agent, thread, item, kind: command | write | network | tool | outward | question,
           request (exact command and folder / diff / host / tool arguments), reason from the agent,
           options: [once, for this turn, for this session with rule R, deny (+ message)],
           op: hash of (tool, final arguments, principal, policy revision), expires,
           eligible: [principals], rev, state: pending | answered(by, option, at) | expired | cancelled }
```

**Questions.** An approval of kind `question` is how an agent asks a person something (`ask`, defined in [14](14-agent-core.md#ask-and-todo); this area, `F5`, owns the kind, and `14/A12` the tool). An `ask` is answered by a person. A native agent that is the lead answers one only if the asker's profile says so (`lead_answers_questions`, off by default); a reviewer never does, so a rule or a reviewing model cannot resume an asker. Its `request` is a question set, and each question has its own options and its own answers. A client saves and sends through one method, `approval/respond`, with `answers` and `send` (`14`). An answer is saved at the node as one person's own as soon as it is given and can be revised until that person sends. Send commits all that person's unsent answers in one record, and the first *sent* answer to a question is the one that stands; later senders get `already answered` with it. The set is `answered` when every question has a sent answer; until then a Send is recorded and the set stays `pending`, shown as `n/m` on every client. A saved answer locks nothing, and a revision after Send names the answer it replaces and is one more resumption. The question kind adds no state to `state`. `cancelled` carries a reason: `withdrawn`, `task closed` or `asker gone`. A question may name a ticket and an audience (`31/A4`); without them, the routing below applies, and a question on a board goes to the board's people. The answer and the resumption of the asker are one journal record, as for every answer, so a restart between the answer and its delivery delivers once.

Routing, in order, stopping at the first that decides:

1. **Rules** (already ran: this is why it is `ask`).
2. **A reviewer**, if the profile names one (never for kind `question`): a rule set or a reviewing model with a bounded view of the request. A reviewer may allow or pass it on; **a reviewer's denial is final** unless the profile says denials go to a person. A reviewer never answers a `fresh human` checkpoint (below).
3. **The lead**, if its capabilities include answering for this agent and the request is inside the lead's own set (for kind `question`, only if the asker's profile says so: `lead_answers_questions`).
4. **People**: every attached client with the `approve` permission shows it in the inbox. An answer names the approval's `rev`; the committer ([areas/11](11-node-and-store.md)) accepts the first one whose `rev` is current and whose sender is eligible *at that moment*, in one journal record together with the resumption of the tool call; every viewer sees who answered. Later answers get `already answered` with that answer. When the tool then runs, the broker checks again that the operation's hash is the approved one and that the grant still stands.

Rules for the hard cases:

- **Nobody eligible is attached:** it stays pending and durable. The agent's state is `waiting_approval`; its lead is told once. A profile sets a time limit and what happens then (default: nothing; alternative: deny and continue). A push notice goes to the desktop app when it exists.
- **Outward actions and mode changes** are `fresh human` checkpoints: only a person, at the time, with the request shown; a remembered grant does not satisfy them. Minting a share of an artifact ([32](32-artifacts.md)) is an outward action: *Allow* is once-only, no "for this session" rule is offered for it, and the address goes to the person who allowed it and never to the agent.
- **A disconnect is never an answer.**
- **"For this session" grants** are rules added to the agent's set with their origin recorded; they never exceed the parent's set and are listed in the agent's pane.

Because the request is an object, the person always sees the whole command and the diff, at any pane size, and answers with one key or click. The problem that started this plan's team (prompts unreadable in small panes, `research/tmc-today.md` §6 "Approval answers") cannot occur on the native path.

### Budgets

Per agent and per subtree: tokens, cost, wall time, child processes, memory. Counting after the fact would let ten parallel requests each pass the check and together overshoot. So a model request **reserves** before it is sent: its input size (known) plus its output limit (the request's `max_tokens`), against one ledger per subtree, in the committer. When the usage arrives the reservation is replaced by the real figure. A request that does not fit is not sent; a `budget` approval goes to whoever may raise the limit. What this gives: spending cannot pass the limit by more than the error of the estimates, and the figure shown says which part is reserved, which is reported by the provider, and which is estimated because a provider reported nothing (some do not, for cached or reasoning tokens: areas/15). Version 1 counts within one node; a team spread over nodes has its budget split when agents are placed (a mesh-wide live budget is later).

### Trust and secrets

- **Project trust**: project-level config, skills, hooks and extensions load only after a person trusts the folder (pi and Codex both do this). Untrusted folders get built-in defaults.
- **Secrets** ([areas/11](11-node-and-store.md)) are used by the node on an agent's behalf (a model key, a git credential through a helper). They never appear in a thread, an environment or a log.

- **File history exclusions.** Before retaining a file image, reject paths outside the original roots and paths matching the shared secret deny patterns, including `.env`, private key files, credential directories and node state. Apply the node's configured path and content redaction rules (including recognized private-key blocks and token patterns) before retention. Exclude the whole matching image rather than save a restorable partial file. Pattern coverage cannot identify every secret, so keep the audited path purge available in [30](30-history-and-automation.md).
- **Artifact publish.** The same secret patterns and the deny list apply when an agent publishes an artifact ([32](32-artifacts.md), `32/A1a`): the node reads the files through directory handles, and a hit refuses the publish and names the file and the pattern. The patterns do not know every secret and do not see encoded data; the plan says so.
- **Historical workspace rights.** `workspace.history.read` is a grant on a named thread's folder. It narrows the read scope of both the stored manifest and its contents. A person restoring files also needs a current source read and destination write grant. The broker uses directory handles and refuses escaping links and changed identities at effect time.

### Audit

Every decision (rule matched, approval answered and by whom, capability granted or cut, sandbox profile applied or refused, pairing, mode change) is a journal record with principal, time and reason. `seam audit` filters by agent, team, kind and time.

### Where it lives

`seam-proto` (the capability set's data types and schema), `seam-safety` (the cut of a child's set and the effective grant, rules engine, command parser, approvals, budgets, audit), `seam-sys` (sandbox primitives, cgroups), the broker implementation in `seam-node`.

### Added with the completion plan (2026-12-14)

Three packages close open issues and one gap in the mesh.

**`17/F12`** reports on hosts we actually use. It builds on `17/F6` and `17/F7` and probes the Ubuntu 24.04 AppArmor case (issue #41) and WSL2 with stock controls. It extends the probe described under "Sandboxing" ("The probe"). The probe changes no host setting. A host missing a facility refuses the affected sandbox profiles before launch, and a host that has them passes the same confinement tests as any other. `17/F11` needs it before tools are enabled.

**`17/F13`** settles the conflicting safety rules recorded in issue #74. Each disputed rule gets a written disposition, and the row that implements it gets a named allow fixture and a named refusal fixture. Coverage is checked again against `17/F1`. A capability the plan lacks must never become an `ask` that bypasses confinement. It changes the text and the tests, not the model of the capability set.

**`17/F14`** adds per-principal egress rules on the mesh, built on the node proxy allow-list of `17/F8`, the remote addressing of `20/N18` and the named ports and policy of `20/N11`. Node, service and forward access are attenuated separately. Revoking a grant ends a stream already open, and a task nested under another cannot turn access to a named service into general network access.

## Better because the layers are one

- One rule engine and one sandbox for every native agent, instead of five vendors' permission systems translated approximately.
- Approvals are routed by team structure and shown in every client, because teams, agents and clients are all node objects.
- The mesh makes "which machines may this agent start work on" a capability like any other, and later makes per-agent network rules enforceable.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| F1 (M0) | Create `seam-safety` and its README. Capability set type, intersection, requested vs effective, serialisation | proto, safety | `10/P1` | property test: effective ⊆ parent for random sets; no field escapes intersection |
| F2 (M2) | Command parser and rule engine (ported cases from tmc's bash rules and Codex's exec policy tests) | safety | F1 | the two existing test suites' cases pass as data files; unparseable input is `ask` |
| 17/F3 (M2) | Broker, node implementation of the interface from areas/14 A4. File access through directory handles. Descriptor and environment hygiene for children. A child's root is opened beneath the parent's handle, with no Win32 name normalisation (a trailing dot or space, a reserved name such as `CON`, an alternate data stream, a spelling like any other) · 3 days | safety, sys, node | 17/F1, 14/A4, 11/S1 | Adversarial tests on a real filesystem, not on path strings, `..`, links, a link swapped in by a concurrent process between check and open (run 10 000 times), hard links, device files, FIFOs, no read or write outside the set. A spawned child has only the descriptors it was given. Fixture deny takes precedence over an allowed root in read, write, edit and search, including aliases. Missing production policy denies project access. |
| F4 (M2) | Modes as rule sets; profile field; `on_ask`; old mode names mapped; mode shown in pane and status | safety | F2 | each mode's table row is a test; each of today's six names loads and behaves as mapped |
| 17/F5 (M2) | Bind approvals to the operation hash, authenticated actor and revision. Route inbox events, provide the inbox subscription and handle timeouts, fresh-human checks and effect-time revalidation. Persist the question-set record. Commit saves and sends through `approval/respond` with `rev`, including partial sets and revisions. Record cancellation reasons. Mark the set `answered` when every question has a sent answer. Leave tool delivery to `14/A12` · 3 days | safety, node, proto | 17/F3, 11/S2d, 10/P4, 11/S2c | Race three clients in one commit batch for 1,000 runs. Exactly one answer commits and the inbox subscription reflects it. An answer from a principal whose right was removed a moment before is refused. An approval does not carry over to rewritten arguments. Disconnect is not an answer. Survives node restart. Two people each save and revise their own answers to a question set. The first Send per question wins and the other gets `already answered`. A partial Send leaves the set `pending` as `n/m`. A saved but unsent answer cannot complete it. The second person sends the last missing answer and the set becomes `answered`. A revision after Send names the old answer. Each `cancelled` reason is recorded. A reviewer rule and a native lead whose asker's profile does not allow it cannot answer a question. An MCP-shaped payload claiming to be human, stale device or quoted answer cannot grant an effect. Rewriting after approval invalidates it. |
| F6 (M2) | **Baseline sandbox (M2):** Landlock, seccomp, namespaces where available, network `none`/`all`, profile from capabilities, the probe (the Git-isolation and `target/` checks above are added to it by `18/W0`, the quota check by `18/W3b`), fail closed | sys | F1, `10/P5` | escape suite (write outside, read node state and secrets, use an inherited descriptor, reach the node socket, reach the network under `none`, trace the parent) contained on each configuration we support: full features, no user namespaces, old Landlock, WSL2; where a feature is missing the profile that needs it is refused with the reason |
| F7 (M2) | cgroups: per-agent group, limits, usage, freeze and kill tree; the process-tree control that `18/W3a` uses to hold and release a build slot and that `18/W2a` and `W2b` use to confirm a tree stopped | sys | F6 | a process bomb in one agent is stopped at its process limit and a memory hog at its memory limit; kill leaves no process; the measured slowdown of a second agent during both is recorded (it is a number, not a promise of zero) |
| F8 (M4) | **Full sandbox (M4):** network allow-list through the node's proxy with its own name resolution | sys, safety | F6 | an allow-listed agent reaches only listed names; an address literal, a name that re-resolves to another or a private address, a second DNS server and a unix socket outside its folders are all refused |
| F9 (M3a) | Budgets by reservation in one subtree ledger; the budget approval. Implement L5's reservation interface over L4's usage accounting | safety, llm | `F5`, `15/L4`, `15/L5` | 20 parallel requests against a limit that fits 5: 5 are sent; after usage arrives the ledger equals the sum of reported usage; a provider that reports no usage leaves the reservation in place, marked estimated |
| F10 (M2) | Project trust, audit log, `seam audit` (M2, before `16/C2`) | safety, seam | F3 | untrusted project loads no project code; every decision in a scripted run appears in the audit |
| 17/F11 (M2) | Adversarial review of the baseline path by a model from another family, then a fix round · 3 days | safety, sys, xtask | 17/F1, 17/F2, 17/F3, 17/F4, 17/F5, 17/F6, 17/F7, 17/F12, 17/F13, 35/S6, 35/S9, 35/S23 | All findings closed or accepted in writing by the owner. Probe each supported configuration. A lost protection prevents actual tool launch and the owner sees the unsupported matrix. A seeded broken sandbox must turn the harness red before any real tool is enabled. |
| 17/F11a (M4) | Repeat F11's independent adversarial review with full network rules, then fix or record accepted findings · 3 days | safety, sys, mcp, guest, xtask | 17/F11, 17/F8, 35/S17, 19/G4, 29/MC12, 29/MC18, 35/S24, 35/S25 | Findings covering the full path and the added network enforcement are closed or accepted in writing by the owner. Exercise a changed guest seat, an unauthorized MCP action, a protected endpoint and a fixture requesting named-host access. Only the exact authorized host is reachable. |
| 17/F12 (M2) | Probe Ubuntu 24.04 AppArmor (#41) and WSL2 with stock controls · 3 days | sys, safety | 17/F6, 17/F7 | Preserve host settings. Missing facilities refuse affected profiles before launch, an eligible host passes the same confinement tests. |
| 17/F13 (M0) | Resolve the conflicting safety rules in the plan (#74) · 1 day | safety | 17/F1 | Each disputed rule has a recorded disposition and a named allow and refusal fixture for the implementing row. Check coverage against 17/F1. No missing capability becomes a prompt that bypasses confinement. |
| 17/F14 (M8) | Per-principal mesh egress rules · 3 days | safety, net | 17/F8, 20/N18, 20/N11 | Attenuate node, service and forward access independently. Revocation ends an active stream and a nested task cannot turn a named service into general network access. |

F10 is in M2 too, before `16/C2`, which needs it. F1 is in M0. F2 to F7 are in M2, and F3 and F6 come before the first tool that touches a real file or process on a model's behalf (areas/14 A4a, A5): the second review's point that enforcement must not arrive after what relies on it. F9 is in M3a; F8 is in M4 with guests. F11 reviews the baseline in M2 and F11a repeats the review after F8.

## Tests

An escape suite that grows with every finding and runs in CI. Property tests on capability intersection (effective ⊆ parent for random sets, no field escaping the cut, and whatever a root encodes to it decodes from) and on rule precedence. Race and restart tests on approvals. Fuzzing of the command parser. Budget: a broker check under 20 µs; sandbox start adds under 5 ms to a command.

## Documentation

`docs/concepts/safety.md` (the three things and how they fit), `docs/src/reference/modes.md`, `docs/src/reference/rules.md`, `docs/src/guides/approvals.md`, `docs/internals/sandbox.md` (what is enforced by what, and what is not). Built-in skill for leads: what a child can and cannot be given, outward actions are opt-in.

## Risks and open questions

| Question | Settled by |
|---|---|
| User namespaces and cgroup delegation vary by distribution and by WSL version | F6's probe on every machine we use; Landlock-only fallback is defined; refusal otherwise |
| A reviewing model as approver: useful or false comfort? | off by default; F11 measures it on a set of bad requests |
| Parsing shell well enough to match rules | port the existing classifiers and their tests first; anything uncertain is `ask` |
| How much of a guest's own permission system can be driven from our capability set | areas/19, per adapter; the outer sandbox is the floor |
| The node itself holds every secret and every capability | least privilege inside the process is limited; a separate key-holder process is a later hardening step, listed in [05](../05-decisions.md) |
