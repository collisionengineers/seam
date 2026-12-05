# tmc-harness: partner proposal 1

My own view, to compare with the lead's draft. Paths are from `tmc-harness/` unless they start with `../` (then from `tmux-controller/`). "Check" marks a claim about a crate or behaviour I did not verify in the reference sources. Written with `plans/research/codex.md` for Codex; tmux, pi, tmc and tailscale read directly (paths below).

## 0. The shape in one line

One server process per user per machine (the **node**): it owns the ptys, the grids, the agent threads, the team state and the node identity. Everything else is a client speaking one frame protocol over any byte stream (unix socket, QUIC, TLS, WebSocket, an ssh channel, stdio). The node renders, clients display. Agents are tasks in the node, not child processes; foreign CLIs (claude, codex, pi, opencode, agy) are child processes in panes whose hooks and grids feed the same event bus. Roles are data.

---

## 1. The shape of the whole

### 1.1 One process, six modules

| Module | Owns | Starts when | Notes |
|---|---|---|---|
| `node` | identity key, listeners, peer table, client auth and capabilities, frame mux | always | one unix socket `$XDG_RUNTIME_DIR/tmc/0.sock`; network listeners only when peers exist |
| `mux` | sessions, windows, panes, ptys, grids, scrollback, layout, input routing, copy mode | always | tmux's model: server owns the grid and draws every client from it (`references/tmux/window.c` `window_pane_read_callback` → `input_parse_pane`; `screen-redraw.c` builds a per-client scene; `tty.c` writes cells) |
| `agent` | threads, turns, items, tools, providers, composer, server-side TUI renderer, compaction, skills | on first thread | pi's agent loop (`references/pi/packages/agent/src`, 2,549 lines) + pi-coding-agent's session/resource layers |
| `team` | roles, teams, mailbox, board, approvals, rollups, delegate/swarm, workflows, worktrees, profiles, ceilings, observers | on first team | all of `../src/core/*` rebuilt as one module over the store; foreign-agent adapters from `../src/harness/*` |
| `store` | SQLite (WAL): append-only event rows + rebuildable projections; pty recordings as segmented raw files + index | always | one canonical log, indexes rebuildable (the fix for `plans/research/codex.md` "Weak spots" on JSONL+SQLite duality) |
| `net` | QUIC/TLS transport, relay client, coordination client, ssh transports, adopt flow | when configured | `ssh` as a subprocess transport in v1 (§4.1) |
| `ext` | extension port: process extensions (v1), WASM host (v1.x) | when configured | no runtime linked unless used (§2.3) |

Why one process and not one process per agent (codex `exec-server`, pi `--mode rpc` children): the events we need exact (turn state, tool calls, approvals, cost) are produced inside the agent loop; an IPC hop per event buys isolation we do not need once tools run as child processes anyway. The failure unit is the tool process, not the loop. A panicking tokio task is contained (tokio catches task panics; the node keeps running). Guess, to test in M1 (§6).

### 1.2 Clients

| Client | Process | What it does | Size target |
|---|---|---|---|
| TUI (`tmc`) | separate binary, auto-starts the node like `tmux` | draws cells the node sends, parses nothing but keys; menus, status line and the agent composer come as cells from the node | ~3k lines. tmux's own client is 813 lines (`references/tmux/client.c`) and passes its tty fd to the server (`client.c:477`, `MSG_IDENTIFY_STDIN`; the server reads it at `server-client.c:3397`), all key parsing and drawing happen server-side (`tty-keys.c`, `tty.c`) |
| Desktop (Windows, v1) | separate binary, client only | same protocol over QUIC/TLS; cells + structured panels (§5) | |
| CLI (`tmc <cmd>`) | short-lived client | one request, print, exit; the whole `../README.md` command surface | |
| MCP server (`tmc mcp`) | client of the node, server to a foreign agent | exposes team/thread tools over stdio or streamable HTTP to claude/codex/pi leads, as today's `tmc` MCP | one protocol, adapter only |
| Other nodes | peers | the same protocol, node-scoped, capability-scoped (§1.4) | |

### 1.3 The one protocol

**Framing.** Length-prefixed frames on a byte stream: `len | flags | stream | kind | payload`. Streams multiplex one connection: control, pane data, thread events, pty bytes, port forwards. Control payloads are JSON in JSON-RPC 2.0 shape (`id/method/params`, `result/error`, notifications, server-initiated requests) as Codex does (`references/codex/codex-rs/app-server-protocol/src/rpc.rs`; methods `thread/start`, `turn/start`, `turn/steer`, `turn/interrupt`, `item/*/requestApproval` in `app-server-protocol/src/protocol/common.rs:583-1981`). Data payloads are binary (cells, bytes). One encoding for control in v1 (JSON); MessagePack later by negotiation if a measurement asks for it.

**What it carries: both, as separate streams, correlated by ids.**
- `pane/*`: a pane's display. `pane/attach` → `snapshot` (size, cells, cursor, title) then `diff` (changed runs, cursor, scroll, bell) at the client's own viewport size. Raw pty bytes are a separate optional stream (`pane/bytes`, for passthrough, recording, and clients that want their own VT emulator).
- `thread/*`: structured agent events (turns, items, tool calls, approvals, usage) for native threads; hook-derived status for foreign agents.
- `team/*`, `mail/*`, `board/*`, `job/*`, `wf/*`, `approval/*`: coordination.
- `node/*`, `peer/*`, `ext/*`: node management, peers, extensions.

**Attach contract, everywhere the same:** `attach { id, since?: cursor, viewport? }` → `snapshot { state, cursor }` → `events { after: cursor }` in order; `resync_required` when the cursor is older than retention. Applies to panes (grid + diff cursor), threads (history + events), board, mailbox. This is the gap `plans/research/codex.md` names ("Attach has no snapshot/replay boundary", cloud-client).

**State per object:** panes keep the grid always current + a byte ring (scrollback bytes, configurable); threads keep items forever (the store) and a bounded live-event buffer; approvals are durable (replayed to a reattaching client; exactly one accepted answer; all subscribers told who answered).

**Permissions per connection:** `observe | input | resize | approve | manage | admin`, set at pairing. A human's desktop/TUI gets all; a CLI gets what its key allows; a peer node gets a scoped subset. Input has a lease per pane (the last focused client holds the keyboard), as tmux does with per-client flags. Approvals: the node serialises, first accepted answer wins, and a dropped client is never an answer (`plans/research/codex.md`, "Ideas worth taking").

**Method and event vocabulary:** reuse pi's agent events verbatim (`references/pi/packages/agent/src/types.ts:528-544`: `agent_start/end`, `turn_start/end`, `message_start/update/end`, `tool_execution_start/update/end`) plus `agent_settled` and pi's `disposition` (`packages/coding-agent/docs/rpc-commands.md:40,66`: `prompt` answers `started | queued | handled`, `steer`/`follow_up` answer `queued | handled`); reuse tmc's `HookEffect` vocabulary (`../src/harness/types.ts`: `ready | busy | waiting | resumed | turn_end | session | urgent_check`) as the common member status for native and foreign agents; take Codex's item model (`item/started`, deltas, `item/completed`) for thread items.

### 1.4 Two nodes become one system

- **Every object has one home node**: a pane's pty, a thread's loop, a team's mailbox and board live where they were created. Nothing is "shared"; everything else is a cache with a cursor.
- **Any node is a gateway.** A client on A asking for an object homed on B gets it relayed by A over a peer link (frames pass unchanged, snapshots carry `home`). Direct connection later as an optimisation (A answers `redirect { endpoint }`; the client tries, falls back to relay). Simplest thing that works from behind NAT.
- **Peer link:** a persistent QUIC connection (or TLS stream) authenticated by node keys; the frame protocol runs on its streams. Requests are capability-scoped per peer (may spawn, may attach, may mail). On top of it: remote panes (`pane/open { node }` → the pty is on B, bytes and keys stream through), `thread/start { node }`, mail relay with local spooling (a teammate on an unreachable laptop `msg/send`s into a local outbox; flushed on reconnect), `worktree/create { node }`, port forwards (a stream carrying `direct-tcpip` semantics, as `references/openssh-portable/channels.c` `direct-tcpip`/`forwarded-tcpip`).
- **Team state:** owned by the lead's node (the team's home). Members on other nodes talk to it through peer links or spool. Read models (board, tree, HUD counts) are subscriptions with cursors. Today's equivalent is `../src/core/panehost.ts` (an `ssh -R` relay with a bearer token, one per pane) and `../src/core/hosts.ts` (tmc copied by hash over ssh) — both become "a peer link".
- **Transports v1:** `unix`, `quic`, `tcp+tls`, `stdio` (child process), `ssh` (the `ssh` binary as a byte pipe: `ssh host tmc node --stdio`, frames inside; precedent: `references/openssh-portable/PROTOCOL.mux` "Proxy" mode runs connection-protocol messages through a mux socket). WebSocket later for browsers and proxies.

---

## 2. The agent

### 2.1 Minimal core, everything else a module

pi's lesson, measured: `packages/agent/src` is 2,549 lines and has exactly: messages (`AgentMessage`, a tree of entries), `streamFn`, `transformContext`/`convertToLlm`, tools, the turn loop with queue modes and steering, ten event types, abort. `pi-coding-agent` adds sessions, resources, extensions, TUI, RPC. The README says it "skips features like sub-agents and plan mode" on purpose (`references/pi/README.md`). "All interfaces use the same agent and session mechanisms" (`packages/coding-agent/docs/how-pi-works.md`).

| Core (in `agent`, no feature flags) | Module (compiled in, enabled by config) |
|---|---|
| thread = entry tree (pi's session tree, `how-pi-works.md` "Sessions") | providers beyond the OpenAI-compatible one (Anthropic, Google, Ollama; pi's catalog approach) |
| turn loop: request → stream → tools → next; queue `all`/`one-at-a-time`; steer/follow-up; abort | coding tools (`bash`, `read`, `write`, `edit`), skills, prompt templates |
| events (§1.3) + `disposition` on `turn/start` | compaction, memory, MCP client, codemode |
| append-only log of entries + cursor | team module (roles, mail, board, jobs, workflows, worktrees, approvals, ceilings, observers) |
| composer + transcript renderer writing to a pane's grid (ratatui `Backend` impl over our grid) | sandbox per thread (bwrap/landlock/seccomp; `references/codex/codex-rs/linux-sandbox/src/`), network policy |

The core stays small by being the only place that talks to models. Every module is a set of tools, hooks and subscriptions registered through the same port as extensions.

### 2.2 Every role with one thread type

A **role is a TOML file** (codex does this: `references/codex/codex-rs/agent-roles/src/discovery.rs` loads sorted `.toml`; today's tmc has `../profiles/*.yaml`): `kit` (prompt text: the team protocol the agent reads), `tools` (which modules/tools are exposed), `defaults` (model, thinking, permission mode), `reports_to` (position in the team), `returns` (what its settled turn must contain). One thread type, N drivers:

| Role / mode | Driver | Difference from a plain thread |
|---|---|---|
| controller (the person) | TUI/desktop client | none: it is a client with `manage` |
| lead | pane + thread | kit + `team/*` tools + "end with a report" |
| sub-lead | pane + thread | lead's tools, `reports_to`, rollup (today's `../src/core/rollup.ts`: a sub-lead's reports wait for its team) |
| planner, reviewer, worker | pane or headless | tool subset (read-only tools for planner/reviewer = today's `plan` permission mode), kit |
| subagent | tool call of another thread | `agent.run { role, prompt }` starts a thread with no pane; its settled output is the tool result (codex `core/src/tools/handlers/multi_agents.rs` does this) |
| delegate / swarm | job | headless thread + `result` sink + ceiling |
| interactive / print / json / rpc | client kind | the same thread, as pi does (`how-pi-works.md` "Interfaces") |

No code branches on "mode". A thread is `interactive` iff a pane is open for it.

**Native vs foreign agents:** a native thread renders its own TUI into its pane's grid server-side and emits exact events. A foreign CLI (claude, codex, pi, opencode, agy) runs as the pane's child process; its hooks (today's `../src/harness/*.ts` adapters) emit the same `HookEffect` events, and the node's grid gives it a far better fallback than today's screen scraping (§3, rows 1-3). Both are team members with the same record (`kind: native | foreign`).

### 2.3 Extensions in Rust: trade-offs and the pick

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| Compiled-in crates (`dyn Trait` registries, feature flags) | fastest, type-safe, no runtime | recompile to change; users need a toolchain; the model cannot write one in a turn | core modules and everything the brief mandates |
| External process over the protocol (JSON frames on stdio/unix socket) | any language; isolation by OS; hot restart; the model can write one (a 50-line Rust binary with our SDK crate, or a script); same framing as MCP; works remote for free | an IPC hop per event (~0.1 ms + JSON encode; check); no in-process gating of hot paths | **v1 extension path** |
| WASM (wasmtime + WIT) | in-process speed; capability-scoped host functions (a gate can read the tool call but not the filesystem unless granted); single `.wasm` distribution; hot swap; pure Rust runtime | binary size and compile time (check: wasmtime adds MBs); ABI versioning; the model writing Rust→wasm cold is a risk | **v1.x, as the in-process host of the same WIT** |
| Scripting (JS via an engine crate; Lua; Rhai) | the model writes it instantly, pi-like | a third runtime in the core to sandbox and keep small; QuickJS is C, V8 is C++; a pure-Rust engine is immature (check) | not in core. If model-written JS is wanted later, ship QuickJS *compiled to a wasm module* as an optional extension package: the engine is then a guest, not a core dependency (pi's codemode runs JS in a QuickJS sandbox, `packages/coding-agent/docs/codemode.md`; same idea) |

**Pick:** one extension ABI (a WIT interface: `event → effect`, `tool`, `command`, `renderer`, `provider`), two hosts: a process host in v1, a wasmtime host in v1.x. Extensions get pi's event surface (`packages/coding-agent/docs/extensions.md`: `tool_call` gate, `context` transform, `turn_end` continuation, `agent_before_settle`, `input` intercept, `ui.confirm/select/input`) because that surface is what makes pi "yours". Permissions: an extension declares the capabilities it needs (which events, which tools it may call, fs/network scopes) and the node enforces them at the port (process: by what host functions exist; wasm: by host functions granted). pi's "extensions run with full OS permissions" (`how-pi-works.md` "Trust and permissions") is the thing to improve on.

Unsure: whether a model can write a correct process extension in one turn from the WIT and one example. Experiment: M1, give the harness its own WIT and ask it for a "block `rm -rf`" gate.

---

## 3. What owning every layer makes exact or possible

Today, from the sources: `agentScreen()` and `stillScreen()` read `capture-pane -p -e -N` plus `#{cursor_x} #{cursor_y}` and compare two captures `gapMs` apart to beat spinners (`../src/core/agents.ts:858-881` `agentScreen`, `stillScreen`); a delivery is confirmed by searching 2,000 lines of scrollback for a tag (`agents.ts:883-889` `tagInTranscript`); approval dialogs are recognised by regexes over stripped screen text and background colour of the highlighted option (`../src/core/approve.ts:531-560`); a prompt "may be left in the box unsent: tmc looks, and presses Enter" (`../src/harness/types.ts` `promptInBox`); a turn that ended without a hook is found by `silentEnd`; interrupt is "the keys that interrupt a turn, pressed one after the other" (`interruptKeys`); mail is a Maildir of JSON files polled by `tmc wait` (`../src/core/mailbox.ts`); remote agents go through an `ssh -R` relay with a token per pane (`../src/core/panehost.ts`); teams drift from reality (`../src/core/drift.ts`) and leave processes behind (`../src/core/leftovers.ts`).

| # | Area | Today (tmc) | In the harness | How |
|---|---|---|---|---|
| 1 | Coordination | idle/ready by still-screen heuristic | **exact for native, better for foreign** | native: `turn/started|settled` events. foreign: hook events (claude/codex/pi have them) + the node's own signals: pty byte timestamps (output quiet), cursor cell, composer row text from the grid, child process state. No subprocess captures, no two-capture trick |
| 2 | Coordination | paste + tag in scrollback | **delivery with a disposition** | `turn/start` returns `turn_id` + `disposition: started|queued|handled`, and `turn/steer` returns `queued|handled` (pi's RPC has exactly these, `rpc-commands.md:40,66`). For foreign agents: the node records the bytes it pasted and sees when the child's next redraw consumed them; the hook confirms |
| 3 | Safety | approval regexes over ANSI text | **approvals as server requests** | native: `approval/request` to all clients + policy auto-answer; exactly one resolution, durable, replayed on reattach, "answered by X on client Y" to all. foreign: the recogniser runs on grid rows (plain text + exact cell attrs, no ANSI parsing) and answers with the key the adapter names; still per-agent adapters, but on exact input |
| 4 | Coordination | mail = Maildir files; `tmc wait` polls | **one log, cursors** | mailbox, board, turn reports are events in the store; `mail/poll { cursor, timeout }` long-polls; the lead's auto-wake is `turn/steer` from the node (no re-paste); urgent mid-turn messages are `turn/steer` with a marker in the composer |
| 5 | Coordination | team state in JSON files that drift | **no drift: state is the threads** | the agent graph (parent/child, role, status, depth) is a projection over the store; `team/tree` is exact; `drift.ts` and `leftovers.ts` shrink to "other machines" and "git branches" |
| 6 | Cost | usage parsed from transcripts; ceilings by hooks | **exact counters, enforced ceilings** | every native turn records input/output/cache-read/cache-write/cost from provider usage (tmc's `TurnUsage` shape); per team/role/day rollups; a ceiling is enforced by the node: when a thread's spend passes X the node refuses its next `turn/start`. Foreign: transcript parsing kept (`../src/harness/codex.ts` `codexTranscriptUsage`) |
| 7 | Observability | `capture-pane` for `tmc read`, observers digest screens | **screens are documents** | a tool `pane.read { pane, since? }` returns grid text + cursor + "composer empty?" + what changed since the last look; `pane.wait_idle` uses the node's idle detector; observers become cheap and exact (`../src/core/observe.ts`) |
| 8 | Observability | none | **recording and time travel** | pty bytes + thread events are in the store; a client scrubs a timeline and sees every pane as of T, or a turn replayed item by item with the screen at each item; asciinema-style export for free |
| 9 | Remote | `ssh -R` relay per pane, tmc copied by hash | **remote as a parameter** | `thread/start { node: "gpu" }`, `pane/open { node }`, `worktree/create { node }`: the pane appears locally, the loop runs where the credentials are, the team is homed at the lead; mail spools when offline. Provisioning a machine is the same path (`tmc adopt`, §4.1) |
| 10 | Safety | `PreToolUse` hook + `exit 2` guard scripts (`../src/harness/codex.ts:338`) | **policy in the node, sandbox at the OS** | rules match tool calls in-process (codex `execpolicy`'s ordered prefix idea); enforcement by bwrap/landlock per thread; permission modes (`plan`, `acceptEdits`, `bypass`) become real fs/network scopes; every decision logged with who/why |
| 11 | Safety | orphans hunted later (`leftovers.ts`) | **exact process ownership** | each thread's commands run in a cgroup/process group the node owns; `thread/interrupt` and team shutdown kill exactly that tree; no leftover sweep, no `kill-cgroup` guessing |
| 12 | Coordination | swarm concurrency by CLI flag | **a scheduler that sees everything** | per-provider concurrency budgets, priority (a lead's steer jumps workers' queued turns), dedupe warnings (two threads about to run the same command in one worktree), board deadlock detection (A waits B waits A): all in-process, all exact |
| 13 | UI | boards drawn as tmux popups (`../src/core/visuals.ts`, `menu.ts`), HUD text in a status line (`hud.ts`) | **views are objects** | a window's pane can be a *virtual* pane rendered server-side from structured state (board, swarm progress, job log, team tree); same cells in TUI and desktop; the status line is rendered by the node from live counts ("alpha: 2 busy · 1 idle · 3 unread" is a query, not a cache) |
| 14 | UI | one terminal, one screen per person | **many clients, many sizes, one truth** | TUI, desktop and a recording see the identical grid; observers attach at their own viewport (tmux's "window-size latest" for the primary, a viewport for the rest); approvals answered from any client |
| 15 | UI | a turn's report arrives as mail text | **structured turn-end reports** | `turn/settled` carries the final message, usage, items and error; the team module files it to the lead's inbox with a link to the thread; "ended with no final text" is an explicit state, not `silentEnd` |
| 16 | Coordination | reviewer requested by workflow + mail polling | **thread-to-thread calls** | `review.request(diff)` starts a reviewer thread and awaits its settled output as a tool result (subagent semantics) while both are visible as panes; today's `plan-review-implement` workflow collapses into a few tool calls |
| 17 | Cost | a stuck agent is noticed late | **stuck detection on real signals** | a thread with an open model request for > T, a tool process blocked on a full pty for > T, a pending approval for > T: the node knows each exactly and can notify, interrupt or escalate |
| 18 | Remote | foreign CLIs on other machines via relay + per-host installs | **one install, many nodes** | the harness on B is the same binary; A's lead spawns on B with the same profiles, skills and ceilings because the role files are synced by the node (the drift check becomes "the node's hash differs") |
| 19 | UI | keyboard only | **desktop beyond a terminal**: team map (threads, panes, mail as a graph), per-thread timelines, live worktree diff, approval inbox across nodes, OS notifications on `turn/settled`, search over every transcript, click a node to focus its pane | §5 |
| 20 | Safety | who approved what: JSON history | **audit as a first-class log** | every approval, policy decision, capability grant and pairing is a signed event with client identity; queryable per team, per agent, per day; exportable |

---

## 4. ssh and the network

### 4.1 SSH: both, with different jobs

| Need | Answer | Why |
|---|---|---|
| Reach a machine that runs sshd but not the harness | **the `ssh` binary as a transport** in v1 (`ssh host tmc node --stdio`, frames over stdio; `bash -ls` on stdin for scripts, as `hosts.ts` does). A Rust SSH client (russh: check crate health and API) replaces the subprocess later | OpenSSH's client is auth methods, ProxyJump, config files, certificates, FIDO (`references/openssh-portable/clientloop.c`, `auth2-*.c`); redoing them is weeks for no new capability. The protocol does not care what the pipe is |
| Make such a machine a node | `tmc adopt host`: ssh in, detect OS/arch, upload one static binary, start a user service, enrol with a one-time token, switch to the peer link | today's `hosts.ts` copies tmc by hash and prepares a PATH; same idea, end state is a node |
| Plain `ssh` clients reaching our node | **russh server inside the node** (v1.x): pubkey/node-key auth; a connection becomes a pane in a session named `ssh` (visible, recordable, killable like any pane); `exec tmc …` runs the CLI over the channel; `direct-tcpip` becomes a port-forward stream | this is "our own ssh": `ssh box` lands in the mux. Tailscale SSH does this (`references/tailscale/ssh/`, 10k lines Go); we need a fraction |
| Between two nodes | **our transport, never ssh** | multiplexed streams, node identity, resumption, relays (§4.2) |

Do not write the SSH wire protocol: kex, ciphers, host keys and the packet layer are subtle and audited to death in OpenSSH (`references/openssh-portable/kex.c`, `packet.c`, `cipher-*.c`); a Rust implementation exists as a crate. Our part is policy: who maps to which pane, what a session may do, what gets recorded.

### 4.2 Network: the smallest thing that makes "every machine of ours is one network"

| Option | Gives | Costs | Loses |
|---|---|---|---|
| A. Tailscale-like: WireGuard (TUN or userspace) + control + DERP + disco + MagicDNS | IP reachability for every app | TUN and CAP_NET_ADMIN, netstack, key rotation, relay fleet; `references/tailscale/wgengine` is 25.9k Go lines, `net/portmapper` 3k, `derp` 8.6k, `control` 8.4k | nothing, but v1 cannot afford it |
| B. **Pick:** node keys + QUIC (or TLS) + a tiny coordination endpoint + one relay | harness-level "one network": `tmc ls` lists every node's sessions, attach anywhere, spawn anywhere, port forwards over streams | one relay process (the same binary, `tmc fleet serve --relay`); STUN/disco later | no MagicDNS, no IP for third-party apps (mitigated by forwards; a TUN transport can be added later under the same protocol) |
| C. Static peers only (a TOML of `key@host:port`) | B without a server | nothing to run | no roaming (a laptop's IP change breaks links until the file changes); fine for a fixed fleet |

B in detail:
- **Identity:** one ed25519 key per node (`~/.local/share/tmc/node.key`). Clients have keys too and pair (a code shown by the node, Tailscale-style), which yields the capability set of §1.3.
- **Coordination endpoint:** `PUT /nodes/<id>` `{ addrs, relay, names }` signed by the node key; `GET /nodes` returns the fleet's map. Self-hosted, HTTPS, tiny; static TOML (C) when absent. Today's `hosts.ts` list is C.
- **Transport:** QUIC with TLS 1.3 using self-signed certificates bound to the node key, pinned by key (iroh's approach; check iroh's current discovery/relay story). quinn+rustls if iroh's hosted pieces do not suit us.
- **NAT traversal v1:** dial every published address (public via STUN, LAN). v1.1: disco-style ping/pong through the relay (`references/tailscale/disco/disco.go`: `Ping`, `Pong`, `CallMeMaybe`) to open holes. Relay otherwise: the relay sees only QUIC ciphertext; it forwards frames by node id.
- **What we lose with B against A:** nothing for our own traffic; third-party tools (a browser on a remote dev server, a database client) need `tmc forward` instead of an IP. Acceptable for v1; WireGuard is a later transport, not a redesign.

Unsure: iroh vs quinn. Experiment: two nodes behind symmetric NAT and a laptop changing networks; measure connect rate, relay bandwidth and CPU with a 10-pane attach.

---

## 5. The desktop app (Windows, to a Linux node)

**Streamed as cells.** The node sends `snapshot` then `diff` for the focused pane's grid at the app's viewport size, plus `thread/events` for panels. Cells are `text | fg | bg | flags | link`; a 200×50 snapshot is ~60 KB, diffs are tens of bytes per keystroke. The pane's pty keeps the size of the primary client (the focused one), others get a viewport (tmux semantics). Raw bytes are not needed by the app; images (kitty, sixel) are out of v1 (note: pi-tui has `terminal-image.ts`; agents' ratatui TUIs do not draw images). Sync output (mode 2026) is honoured by the grid so deltas batch.

**Input lands in the composer:** the app sends structured input (`key` with modifiers, `text` commits for IME, `paste`, `resize`, `mouse`), never escape sequences; the node routes keys to the pane's target, which for a native thread is its composer (a server-side component: multiline, history, attachments, slash commands, popups, as `../packages/coding-agent` and codex `tui/src/bottom_pane/chat_composer.rs` have). The app has no editor.

**GUI: egui + wgpu (eframe) with a custom cell renderer.** Why: the grid needs no text shaping (the node marks wide cells), so a wgpu instanced-quad renderer with a glyph atlas (~1.5k lines) is fast for dozens of panes; egui gives the shell (windows, DPI, panels, trees, tables, plots) and IME through winit. Alternatives: iced (retained, good text, more boilerplate), Slint (declarative, strong IME, less flexible for a custom GPU layer), gpui (best text; heavy build, tied to Zed's cadence; check Windows status). Experiment: a CJK IME composition into the composer through egui/winit on Windows; if it fails, Slint.

**What it shows that a terminal cannot:**
1. A team map: threads, panes, mail and reports as a graph; click a node to focus its pane.
2. Per-thread timelines: turns, tool calls, diffs and approvals as blocks; click one to see the screen at that moment (row 8).
3. A live worktree diff next to the agent that writes it.
4. One approval inbox across all nodes and teams, answered from anywhere.
5. Live cost per thread, team and day, with the ceiling visible.
6. Search over every transcript and every recorded screen.
7. OS notifications on `turn/settled` with the report text.
8. Picture-in-picture: a tool result that references a live pane embeds it.

---

## 6. Risks, and the order that finds them early

| # | Risk | Why it can sink us | Find out by |
|---|---|---|---|
| 1 | **The grid is not faithful.** A VT parser that mishandles sync output, bracketed paste, kitty keyboard, DECRQM, OSC, wide chars, or scroll regions makes every agent TUI look broken | tmux's parser and drawing are 4.2k + 3.5k + 2k lines (`references/tmux/input.c`, `screen-write.c`, `tty-keys.c`) after 15 years | M0: run claude/codex/pi/opencode through it on day one; golden tests from recorded byte streams; evaluate `alacritty_terminal`/`avt` as the engine (check their diff and scrollback APIs) |
| 2 | **Scope.** Seven products in one brief | nothing ships | every milestone usable alone (§7); hard lines: v1 = Linux node + Windows client; no Windows node, macOS, WireGuard, images |
| 3 | **Extensions in Rust nobody writes.** The brief mandates Rust; pi's strength is "ask Pi to build it" | the harness is less customisable than pi | M1: the WIT + a model-written extension experiment (§2.3); WASM host early enough to prove hot-path gates |
| 4 | **The network is not ours.** UDP blocked, NAT symmetric, relays cost money, pairing is confusing | "one network" is a headline promise | a two-node spike in M0-M1 (§4.2 experiment); `ssh`-subprocess transport as the always-works fallback |
| 5 | **State and crash consistency.** A node that dies mid-turn, with a pending approval, and comes back wrong | trust | M1: kill -9 tests on every store write path from the first week; interrupted turns are marked, never pretended resumed (`plans/research/codex.md` Open questions) |

Ordering: the grid (risk 1) and the store (risk 5) are M0-M1 because everything leans on them; the extension experiment (3) runs in M1 with a real model; the network spike (4) is a side task in M0-M1 so M4 is integration, not discovery.

---

## 7. Build order

| M | Delivers | Usable alone as | Retires |
|---|---|---|---|
| M0 | node + frame protocol + `pane/open|attach|keys|resize` + grid/diff + thin TUI client + one session with splits; `tmc run -- <cmd>` | a minimal tmux that also runs claude/codex/pi in panes | risk 1; the attach contract |
| M1 | agent core: `thread/start`, `turn/start|steer|interrupt`, events, bash/read/edit, OpenAI-compatible provider, store, composer rendered in a pane; `--print`, `--json`; `tmc mcp` server | a pi-like coding agent with detach, and a team *lead* for foreign CLIs through MCP | risk 5; the in-process-agent guess; the extension experiment |
| M2 | team module: roles (TOML), `team/*`, `mail/*`, `board/*`, approvals as requests, auto-wake as steer, foreign adapters (hooks from `../src/harness/*`), observers, HUD | tmc's local core: spawn, send, wait, status, read, focus, approve | |
| M3 | jobs and workflows: delegate, swarm, YAML workflows (`needs/foreach/loop`), worktrees, sandbox and permission modes, ceilings, profiles, trust | tmc's headless half | risk 3 (gates on every tool call) |
| M4 | network: node keys, QUIC/TLS transport, static peers, coordination endpoint + relay, remote panes, `thread/start { node }`, mail spool; `ssh` subprocess transport; `tmc adopt`; russh server | two machines are one system; `ssh box` lands in the mux | risk 4 |
| M5 | desktop (Windows): egui/wgpu client, pane view, thread panel, board, inbox, pairing | attach from Windows to a Linux node | the IME question |
| M6 | recording and time travel, port forwards, views as virtual panes, audit log, vault journal (`../src/core/vault.ts`), cloud one-shot jobs (`../src/core/cloud.ts`) | the "what we own" features | |

Spikes, started in M0 and run beside the milestones: grid fidelity against real CLIs; two nodes behind NAT; in-process agent under fault injection; a model writing an extension; egui IME on Windows.

---

## 8. Targets (not measurements)

Idle node RSS < 15 MB; TUI client < 5 MB; local attach < 50 ms; keystroke-to-cell round trip < 2 ms local; 10k events/s fan-out to 10 clients on one core; one static binary per platform; no runtime (wasmtime, QUIC listener) started until configured. For scale: tmux is a few MB, a Node-based agent an order of magnitude more.

---

## Seen in passing

- `references/pi/packages/chord` and `packages/durable`: an object/document runtime with transactions, jobs, principals and hot-reloaded plugins (`packages/chord/README.md`). It overlaps with our store and extension design; worth a research note before M1.
- Codex now has an agent message board (`references/codex/codex-rs/message-board/`), the same concept as tmc's board; its storage/permission split is worth a look at M2.
- `../src/core/cloud.ts` (hosted provider agents as one-shot jobs, work brought back as branches) is in "every function" but not in the brief's list; it needs a line in the plan (M6).
- `../src/core/safegit.ts` (git hardened against a repo an agent can write to): small, keep, belongs to M3's sandbox.

## Open questions

- Is "one pane per thread" enough for v1, or can two panes show one thread (two composers)? I say one pane, many clients.
- Where does a thread's store live when its loop runs on another node: at the loop (my pick, for crash consistency) or at the team's home (for one log)? Mail spool covers the gap either way.
- Do we ship the ratatui-based composer renderer as the only composer, or also a native desktop composer later (IME quality)? Decide after the M5 spike.
- Protocol versioning: Codex uses `experimentalApi` flags and no numeric version (`app-server-protocol/src/protocol/common.rs`); pi has none. Ours: capabilities at `initialize` + a major version; schemas generated from the Rust types (codex `app-server-protocol/src/export.rs`).
