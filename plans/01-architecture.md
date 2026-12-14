# 01 · Architecture

The whole system on one page, then each part. Words are defined in [00-vision](00-vision.md#the-words-we-use). Details of each part are in `areas/`. This is revision 3: it takes in the partner's proposal (`partner/proposal-1.md`), three adversarial reviews and two fact checks (`reviews/`), and the owner's later requirements (interface, MCP both ways); what changed in each revision is listed at the end.

## The shape

```
                         ┌──────────────── clients (no state that matters) ────────────────┐
                         │  seam (terminal client)   seam-desktop (Windows)   seam <cmd>   │
                         │  extensions (processes)   guests' MCP bridge       other nodes  │
                         └───────────────────────────────┬─────────────────────────────────┘
                                                         │  the seam protocol
                         unix socket · stdio · the ssh program as a pipe · mesh link
 ┌───────────────────────────────────────────────────────┴───────────────────────────────────────────┐
 │  NODE  (one process: `seam node`)                                                                  │
 │                                                                                                    │
 │   front        connections, who is calling, what they may do, subscriptions                        │
 │   ───────────────────────────────────────────────────────────────────────────────────────────     │
 │   surfaces     sessions · windows · panes · layouts            (areas/12)                          │
 │   terminals    emulator · grid · history · recording           (areas/12)                          │
 │   agents       threads · turns · items · tools · models        (areas/14, 15)                      │
 │   guests       vendor CLIs in terminal panes, bridged          (areas/19)                          │
 │   teams        agent tree · mail · tasks · jobs · workflows    (areas/18)                          │
 │   safety       broker · rules · approvals · limits             (areas/17)                          │
 │   extensions   host for extension processes                    (areas/16)                          │
 │   mesh         identity · links · relay client · forwards      (areas/20)                          │
 │   ssh          client to plain sshd · server for plain ssh     (areas/21)                          │
 │   ───────────────────────────────────────────────────────────────────────────────────────────     │
 │   bus          every change is one typed event, in one order per node                              │
 │   store        one journal (the truth) + projections (rebuildable) + recordings   (areas/11)       │
 └────────────────────────────────────────────────────────────────────────────────────────────────────┘
        │ child processes, all sandboxed: pane programs, tool commands, guests, extensions
        │ holder process: keeps the PTYs so panes outlive a node restart
```

Two small services exist outside the node, both the same binary: `seam coord` (who is in the mesh) and `seam relay` (carries links that cannot be direct). A mesh needs one of each, on a machine the others can reach.

## Decisions that shape everything

### 1. One process per node, agents inside it; isolation comes from the broker and the sandbox

The node is one process. An agent's loop is a task in it. Programs (pane shells, tool commands, guests, extensions) are child processes.

- **Why:** an agent that is idle or waiting for a model costs almost nothing as a task, and all state is in one place, so nothing is synchronised between processes and nothing is guessed. Codex's app-server does this for threads; we extend it to panes and the network.
- **What it does not give:** isolation. A task has no file, network or memory boundary of its own. So: (a) the node and its built-in tools are a small, listed **trusted base**; inside it every effect an agent causes goes through a **broker** bound to the agent's identity, the only sanctioned path to files (by directory handle, not by path), processes, panes, the network and other agents. That is a discipline kept by structure, lints and review, not a wall; (b) everything that runs code we did not write is a child process under the OS **sandbox** (namespaces, Landlock, seccomp, control groups) with nothing inherited, and a requested policy that cannot be enforced refuses the spawn. The broker and a baseline sandbox exist **before** the first tool that acts for a model is switched on ([areas/17](areas/17-safety.md); gate G3 in [04](04-roadmap.md)). Resource use is exact for an agent's children and reported as one shared line for the node itself.
- **The cost:** one crash domain. Panics are caught per task; the journal holds everything acknowledged; tool processes are memory-limited so they die before the node does; panes survive a node restart through the holder (decision 8). An agent or extension **can be hosted in a worker process** with the same broker contract when it must be separate; that host is designed and built only when a measurement asks for it.
- **Headless use:** `seam exec` runs one agent without a node, in the calling process.

### 2. Three kinds of pane

| Kind | Backed by | Drawn by | Input goes to |
|---|---|---|---|
| terminal | a PTY and the node's emulator | the client, from grid state the node sends | the PTY |
| agent | a thread | the client, from items | the thread's queues (a node object) |
| view | node state (board, tree, log, map) | the client, from a subscription | protocol calls |

The terminal client draws all three as cells. The desktop app draws terminal panes as a grid and the other two natively. **An agent pane is interactive**: transcript, composer, keys and commands, and several clients can watch and type at once. Each client edits its own draft locally (no typing lag on a slow link, a real text field for Windows input methods); the draft is saved in the node per person and thread with a revision number; what is *submitted* enters the thread's queue, which is the single place input lands whichever client sent it. Shared drawing logic (items to blocks of styled lines, folds, hit targets) lives once in `seam-client`. For a plain SSH login, the node starts a sandboxed headless terminal client as a child for that connection. Its short-lived credential is scoped to that SSH principal, channel and allowed session.

A terminal pane has **one real size**, owned by one client at a time (the focused one by default; a lease, visible to all); other clients see it clipped or scaled. Clients lay out panes and draw borders and the status line themselves, so each client can differ (a zoom on one, a wall of thumbnails on another).

A guest runs in a terminal pane; if it offers a structured interface it can be shown as an agent pane instead ([areas/19](areas/19-guest-agents.md)).

### 3. One protocol

Every client, extension and node speaks the same protocol ([areas/10](areas/10-protocol.md)):

- **Shape:** requests, responses and notifications in both directions, as in Codex's app-server (the node also asks: approvals, questions to a person). Types are defined once in Rust; schemas and reference docs are generated. Control messages are JSON in version 1; terminal state, raw bytes and files travel as binary frames on their own streams with their own flow control.
- **Attach is exact:** every subscription starts with a snapshot and a cursor, then events after that cursor from a bounded queue. A client that falls behind is told to resync. Nothing is skipped silently.
- **Terminal panes:** three things, not one. *Display* is synchronised state: the node keeps the grid and sends each client the difference between what it acknowledged and now, at a rate it can take, skipping intermediate frames on slow links. *Side effects* (bell, clipboard, title, notifications) are ordered events. *The record* is a bounded raw recording of the program's output per pane, which is the source for replay, for exact command output and for rebuilding a grid.
- **Idempotent mutations:** calls that create or send carry a caller-chosen key, stored in the same journal record as the change, so a retry after a dropped link cannot spawn or send twice. A side effect outside the node (a command that ran) is reported as "outcome unknown", never repeated blindly.
- **Versions:** a major version and a capability list at `hello`; unknown fields ignored, unknown methods refused cleanly, so nodes and clients of different ages work on one mesh.
- **What is guaranteed depends on the tier.** Native agents: exact state, exact delivery. Guests over a structured bridge: what that vendor's interface reports. Guests over the screen bridge: exact reading of the screen, best-effort delivery with an honest `unconfirmed` state.

### 4. The bus and the store

Every change in the node is one typed event with a per-node sequence number. Subscriptions, waits, hooks, the timeline and the projections are readers of it.

The store ([areas/11](areas/11-node-and-store.md)):

- **One journal is the truth, and one committer writes it.** A commit is one record that may change several objects at once (a turn ends, mail is filed, a waiter is woken), written and synced before the answer goes out. Every change is proposed to the committer with the object revisions it was built against; the committer validates it against everything committed *and* everything already staged in the batch, so two stale decisions cannot both commit. The idempotency key is in the record. A failed sync stops all writing until a restart has read back what is really on disk.
- **Projections** (lists, lookups, unread counts, usage sums) live in an embedded pure-Rust database and can be rebuilt from the journal.
- **Recordings and large blobs** are separate files referenced by journal records.
- **Order across nodes** is not one line: each node has its own sequence and an incarnation number that grows on every start (and on a restore from backup); cross-node views (the timeline) order by causal links where they exist and by time otherwise, and say so.

### 5. The agent: a small loop, profiles for roles

The core ([areas/14](areas/14-agent-core.md)) is a thread, a loop, a model layer ([areas/15](areas/15-models.md)) and tools. Thread, turn and item are Codex's model; the loop, the steering and follow-up queues, threads as trees and the system prompt as named sections are pi's. Tool calls are committed as intent, then effect, then outcome.

- **Built-in tools are few:** read, write, edit, search, shell, pane, ask, todo. The shell tool runs in a real pane. Team tools are registered by the team module.
- **A role is a profile, not a mode.** Lead, sub-lead, planner, reviewer, worker and subagent are shipped files that set model, thinking level, instructions, tools, permissions and limits. There is no code path per role.
- **Capabilities go down the tree and only shrink.**
- **Everything else is a file or an extension** ([areas/16](areas/16-config-and-extensions.md)): files for profiles, skills, prompts, commands, hooks, keys, themes, layouts, workflows; extension processes that speak the protocol (a subset of it, over stdio) and add tools, hooks, commands, views and providers, written in Rust with our SDK crate; first-party modules compiled in behind the same trait. Extensions are sandboxed child processes with scoped credentials and a deadline on every hook. No scripting language and no WASM in version 1; the messages are the same if a WASM host is added later.

### 6. Orchestration is native; guests are bridged

Teams, mail, tasks, jobs, workflows, profiles, approvals, observers, resources and cleanup are node objects with protocol methods, commands, built-in tools and views ([areas/18](areas/18-orchestration.md)). The parity list is `research/tmc-today.md` §3; every row has an owner and a milestone in area 18.

Guests ([areas/19](areas/19-guest-agents.md)) join through a structured bridge where the vendor offers one, and through a screen bridge otherwise. [Area 29](areas/29-mcp.md) owns both MCP wire directions, with both eras on one endpoint and today's tool names for a guest or outside lead.

### 7. The mesh and ssh

**Between our nodes** ([areas/20](areas/20-mesh-network.md)): each node and each desktop app has a key. Membership and what each member may do come from `seam coord` (or a static file for a fixed set of machines). A link is authenticated by those keys and carries protocol streams and forwarded TCP connections. A path layer picks the route: direct, hole-punched, or through `seam relay`, which is reachable over TCP/TLS for networks that block UDP. It needs no administrator rights, which the Windows desktop app requires.

**What the mesh promises** is reattachment, not unbroken connections: when a path changes or a link drops, clients and nodes reattach from their cursors and repeat idempotent calls. Keeping one live connection across a path change is a goal the first network spike must prove with the chosen libraries; nothing depends on it. A virtual IP network for other programs is after version 1.

**ssh** ([areas/21](areas/21-ssh.md)), three uses:

- the **`ssh` program as a pipe**: the first transport to a machine without a node, and the way `seam node add user@host` installs one (copy the binary, start it, exchange keys over the authenticated login);
- our **server** inside the node, so plain ssh clients can attach to a session and sftp, git and rsync work against a node. Plain clients authenticate with an SSH key or certificate that the node maps to a person; identity taken from the mesh applies only to connections that arrive over the mesh;
- our **client**, to open terminal panes on machines that will never run Seam, as managed, shared, reconnecting connections.

Between our own nodes we do not use ssh: the protocol over a mesh link does remote panes, commands, files and forwards with structure. Whether the SSH wire layer inside `seam-ssh` is our own code or a reviewed Rust library is the owner's decision ([05](05-decisions.md)); the crate's interface is the same either way.

### 8. Panes outlive the node

A tiny **holder** process is the parent of every pane's program and the only reader and writer of every PTY. It numbers each byte of output, keeps the last megabytes per pane in a ring, and passes bytes to the node and input back. When the node is upgraded or crashes, programs in panes keep running; the new node loads each pane's saved screen state and continues from that byte offset, marking a gap if the ring no longer reaches back. Every long-lived object can be written out and read back, so the node itself restarts from the journal. The holder is spiked early in M1 (it is small; the spike also measures its cost per byte); planned restarts through it follow in M1, take-back after a crash in M2. Until then, and for panes where it is switched off, a pane ends with the node and says so. Model requests in flight are the one thing a restart loses; they are marked interrupted.

### 9. Platform layer

What differs by operating system sits behind `seam-sys`: PTYs, process trees and control groups, local sockets, sandbox, signals, service install, the holder. Version 1 implements Linux. Third-party crates (the async runtime, QUIC) have their own OS code; the rule is that *our* crates above `seam-sys` call no OS API directly. CI builds the client crates for Windows from M0. The Windows node is planned in [areas/24](areas/24-windows.md).

## The crates

One Cargo workspace. This is the target; a crate is created when its track starts, and M0 begins with the first block. Splits that do not earn their keep in build time or clarity are merged back.

| Crate | Holds | Depends on | Created |
|---|---|---|---|
| `seam-base` | IDs, addresses, errors, time, paths, the layout arithmetic (one pure function used by node and clients) | — | M0 |
| `seam-proto` | protocol types, the capability set's data types and schema (clients receive the set in `hello`), shared action descriptors, framing, schema generation, dispatch skeleton | base | M0 |
| `seam-sys` | OS layer: PTY, processes, cgroups, sockets, sandbox primitives, holder, opening a URL in the system browser | base | M0 |
| `seam-store` | journal, projections, snapshots, recordings | base, proto | M0 |
| `seam-vt` | escape parser, grid, history, screen state, diffing | base, proto (key and cell types only; no I/O) | M0 |
| `seam-mux` | sessions, windows, panes, layouts, pane programs, command blocks | vt, sys | M1 |
| `seam-llm` | model providers, streaming, registry, usage and cost | base | M0 |
| `seam-agent` | threads, loop, queues, compaction, tool and broker traits, context | llm, proto | M0 |
| `seam-tools` | built-in tools | agent | M2 (after the broker and baseline sandbox) |
| `seam-node` | bus, supervisor, front, broker, node action handlers, wiring | the node-side crates | M0 |
| `seam-client` | connection, mirrors of node state, view models, menus and action bindings for both UIs | proto | M1 (created by `13/T1`) |
| `seam-config` | configuration types, layers, origins, schema | base | M2 |
| `seam-tui` | terminal client | client, vt | M1 (created by `13/T3`) |
| `seam-preview` | the read-only preview of an artifact: a loopback HTTP server that gives one version of one artifact to the system browser, with a fixed header set. Client side, used by `seam-tui` and `seam-desktop`, never by the node. It ships no HTML or script of its own ([areas/32](areas/32-artifacts.md)) | proto, sys | M3a |
| `seam` | the binary and every command | node, tui | M0 |
| `seam-safety` | the cut of a child's capability set and the effective grant only the cut can produce (the data types are `seam-proto`'s), rules, broker implementation, approvals, budgets, audit | proto, sys | M0 (capability type), M2 |
| `seam-team` | teams, mail, tasks, jobs, workflows, profiles, team tools; boards, tickets and posts | agent, safety | M3a (created by `31/A1`) |
| `seam-ext` | extension host | proto, sys | M3b |
| `seam-ext-sdk` | what an extension author depends on | proto | M3b |
| `seam-mcp` | both MCP wire directions, versioning, transports and extensions; node ports for broker, secrets and journal | base | M2 (comparison interface spike, created by `29/MC1`), M3b (client), M4 (server) |
| `seam-guest` | vendor adapters, structured bridges and legacy MCP manifests | mux (from M1), team (from M3a) | M0 (shared manifest types, created by `19/G20`; the two dependencies are the target and are added when those crates exist), M4 (production adapters) |
| `seam-net` | keys, links, path layer, relay client, forwards | base, proto | M0 (spike, created by `20/N0`), M5 |
| `seam-coord` | coordinator and relay services | net | M5b (created by `20/N6`) |
| `seam-desktop` | desktop app | client, vt, net | M2 (pairing preview, created by `22/D5`), M6 |
| `seam-mobile` | Android app ([areas/28](areas/28-android-app.md)) | client, vt, net | M4 first version (the cutover's project) |
| `seam-ssh` | the `ssh` program as a pipe (M5); ssh client and server (M7) | base, sys | M5 |
| `xtask` | developer tasks | — | M0 |
| `tests` | the root test package: end-to-end, corpus, interop and network suites. A test-only workspace member, never built into a binary | the crates under test | created by the first package row that lists it and says so |
| `benches` | the root benchmark package. A test-only workspace member | the crates under test | created by the first package row that lists it and says so |

Rules: `seam-proto` does no I/O. Client crates never depend on node-side crates. `seam-agent` depends on traits for the journal and the broker, not on the store or the node, so `seam exec` and tests can host it. `seam-vt` and `seam-llm` are usable alone.

## How the main flows run

**Starting.** `seam` looks for the node's socket. If none answers it starts `seam node` detached, waits for the ready handshake, creates a session with one agent pane in the current folder and attaches. `seam` again from another terminal attaches a second client. `seam -r <node>` attaches to another machine's node.

**A prompt.** The client sends `turn/start` with a key. The node commits the user item, answers `started` or `queued`, streams the model's answer as item events to every subscriber, checks and runs tool calls through the broker (shell calls in a pane), and commits the turn end together with the mail and wake-ups that follow from it.

**A lead starts a worker.** The lead calls `spawn`. The node cuts the worker's capabilities from the lead's, creates a thread from the profile (or forks the lead's), and returns its address. No pane unless asked. The lead `wait`s on the bus. The worker's final answer is an item; the same commit files it as mail to the lead and wakes the lead's thread.

**An approval.** A tool call hits an "ask" rule. The node commits an approval object and routes it: the profile's reviewer if any, the lead if it may answer for this agent, then every attached person with the `approve` permission. It shows in every client's inbox with the exact request. The first valid answer settles it in one commit; everyone is told. With nobody to answer it stays pending and durable; a dropped client is never a yes.

**A second machine.** `seam node add user@host`: the `ssh` program logs in, the binary is copied if its hash differs, the node there is started, the two nodes exchange keys over that login. From then on they use a mesh link. Objects there appear under the node's name; `spawn --on host` and `split --on host` work. Mail to an unreachable node waits in a spool.

**The desktop app.** A mesh member with its own key and a `seam-client`. It connects to a node, subscribes to what is on screen, draws terminal panes from grid state and agent panes from items, and sends input. Closing it changes nothing on the node.

## What we take from each reference

| From | We take | We leave |
|---|---|---|
| **pi** | small loop and core; hook points; steering and follow-up queues; threads as trees; prompt as sections; skills and templates as files; one model layer; the fake provider; from its server parts: one server per person, persist before show, intent/effect/outcome, incarnation numbers, a hash-verified remote binary | extensions inside the agent's process; no permissions or sandbox; one process per agent; a general object platform |
| **Codex** | a server that owns threads; thread/turn/item; server-to-client requests for approvals; attach with snapshot then events; generated schemas; rules separate from sandbox; real OS sandbox; agent tree with limits; origin classes for context | two protocol generations; several half-authoritative stores; ~130 crates; cloud and account machinery; the size of the TUI |
| **opencode** | pinned server adapter, typed session and inbox evidence, catalogue overlay with a bundled fallback, runtime model discovery | the server as our native wire, a full API clone and vendor token rows. [Server and comparison](research/opencode.md#the-server) · [For Seam](research/opencode.md#for-seam) |
| **tmux** | sessions, windows, panes; detach and attach; the layout tree; command marks per line; resize rules; the event idea; the bench traces | the server drawing into the client's terminal; formats and command strings as the programming interface; killing slow clients; terminfo |
| **OpenSSH** | the protocol as specified, modern subset; connection sharing; forwards; privilege separation as a pattern | old algorithms and auth methods; the config language |
| **Tailscale** | keys as identity; a coordinator narrowed to who and where (Tailscale's also carries filters, DNS and ssh policy; ours does not); probing for a direct path with a relay to fall back on (Tailscale treats its relay as the last resort; we may start on it and upgrade); access decided by identity for connections that arrive over the mesh | the kernel device as a requirement; scale and enterprise features |
| **tmc today** | every function ([parity list](research/tmc-today.md)); the skills' knowledge as built-in docs; vendor adapters | everything that exists only because tmc sat outside tmux and the agents |

## The person's side

Decided after the owner's later requirements ([BRIEF](BRIEF.md) 11 to 14):

- **One behaviour, two clients.** The terminal client and the desktop app share connection, state, view models and one **action registry** (`seam-client`). `/` commands, the menu, key bindings and mouse menus are views of that registry; [areas/26](areas/26-interaction-design.md) specifies the behaviour once: a composer with `/`, `@` and `!` like the agent CLIs people know; a multiplexer that works with the mouse and shows a tab bar, a menu and an overview; `simple` keys by default with `tmux` as a preset; connecting by one command or one code.
- **MCP both ways.** The node is an MCP server (stdio and HTTP) offering today's 36 tool names unchanged, so Claude Code and agy keep using the tmux-controller plugin as installed: as leads from outside whose workers are guests, native agents or both, or as guests inside a team led by a native agent or a person. Native agents are MCP clients. [Area 29](areas/29-mcp.md) specifies both eras and the richer Seam operations; [area 19](areas/19-guest-agents.md#the-plugin-and-mcp-both-ways) keeps the plugin arrangements and their limits.

## What changed in revision 2

| Was | Now | Why |
|---|---|---|
| Isolation implied by "agents are tasks" | Broker plus OS sandbox, fail closed; worker-process host kept possible | review: a task is not a boundary |
| Per-object log files | One journal with multi-object commits | review: a crash between two files loses a wake or doubles a claim |
| Two control encodings | JSON only in version 1 | partner and review: measure first |
| "One connection moves between paths" | Reattach from cursors is the promise; live continuity is a spike | review: unproven with a TCP relay |
| Mesh identity for all ssh logins | Plain ssh clients use SSH keys mapped to a person | review: a phone is not a mesh member |
| Terminal panes as grid sync only | Display sync + ordered side effects + raw recording; one size with an owner | review: a grid cannot replay or carry side effects |
| Restart in place by `exec` | A holder process keeps the PTYs | review: also covers crashes, and ports to Windows |
| Shared node-side composer | Local drafts per client, saved per person; the thread's queue is the shared thing | review and partner: two writers need an owner |
| All crates from day one | Created per track; team tools in `seam-team`; agent depends on traits | review: dependency smells |
| Own ssh wire layer assumed | Owner's decision; `ssh` program as first transport | partner and review both advise a library |

## What changed in revision 3

| Was | Now | Why |
|---|---|---|
| "Every effect goes through the broker" stated as the isolation | A listed trusted base where the broker is a discipline; the OS sandbox as the wall for everything else; file access by directory handle | second review: a trait is not a sandbox; a checked path can be swapped before it is opened |
| Sandbox in M4 | Broker and baseline sandbox in M2 before the first real tool; network allow-lists in M4; a confinement gate per machine configuration | second and third reviews; partner |
| A record with several events makes a commit atomic | One committer validates proposals against committed and staged state with expected revisions; stop on a failed sync | second review: two answers to one approval could both commit in one batch |
| Holder hands the PTY to the node and keeps a ring | Holder is the only PTY reader and writer; numbered bytes; saved screen state at an offset | second review: two processes cannot both read one PTY |
| Safety is the first hook | Hooks first, then the broker on the final operation; approval bound to that operation; re-check at the effect | second review: a later hook could rewrite an approved call |
| One persistent shell per agent, command ends found by marks | One process per command; exit status from the process, output by byte offsets; folder and environment carried by the node | review: a program can forge marks |
| Attach: snapshot then events | A barrier at one journal sequence; reserved room for `resync`; three stated promises for terminal panes (display, side effects, exact output) | second review |
| Forwarded requests carry permissions | A signed delegation naming the original principal; intersection at the home node | second review |
| Gates: commit, link, two clients | Gates: commit, link, confinement; two clients is a prototype and an exit check | partner against reviewer; lead ruled |
| Extensions and MCP client in M2 | M3, on the agent track beside teams; since the split of M3 (owner, 2026-12-07, N23) M3b, after the teams | partner: M2 was two milestones |
| Cutover at M4 | Conditional, local first, old version kept until every parity row is closed by a test; guest feasibility probed from M1 | third review, reviewer astra |
| Interface described per client | One behaviour spec (areas/26) and one action registry for both | owner |
| MCP as a compatibility detail of guests | A stated promise in five arrangements, both directions | owner |
