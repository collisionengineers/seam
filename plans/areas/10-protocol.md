# 10 · The protocol

The one language every client, extension and node speaks. When this area is finished, a program can connect to a node over any transport, learn what the node can do, attach to any object with a snapshot followed by events, and call any operation, with generated schemas and reference docs. Everything else in the project is built against it, so it is designed first and frozen in stages.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Framing with multiplexed streams; JSON control messages (the only control encoding in version 1); binary data streams (pane state, bytes, files) | A compact binary control encoding, negotiated at `hello`, only if a measurement asks for it | Two protocol generations kept alive side by side (Codex's v1/v2) |
| Requests, responses, notifications, requests from the node to a client | Compression per stream on slow links | Client-side state that the node depends on |
| `hello` with protocol version, capabilities, identity, permissions | WebSocket transport for browsers | Formats or command strings as the programming interface |
| Attach = snapshot + cursor + events; `resync` | | |
| Idempotency keys on every mutation that creates or sends | | |
| Transports: unix socket, stdio, the `ssh` program as a pipe, TCP with TLS and key authentication (the desktop app before the mesh; the relay path), mesh link (QUIC streams) | | |
| Schemas (JSON Schema) and reference docs generated from the Rust types | | |

## Design

### Framing

A connection is a byte stream (unix socket, stdio, ssh pipe) or a set of QUIC streams (mesh link). On a byte stream we multiplex ourselves:

```
frame := len:u32 | stream:u32 | kind:u8 | flags:u8 | payload
```

- Stream 0 is **control**: JSON messages.
- Other streams are opened by a control request and carry **data**: pane state frames, raw pane bytes, file chunks, forwarded TCP. Each has its own credit-based flow control (`kind = credit`).
- Credit per stream is not enough by itself: all streams share one socket, and a peer that stops reading stalls everything. So the writer side has **one scheduler per connection**: control frames go first, data streams take turns in bounded slices, and every queue is bounded. A frame is at most 256 KiB (larger payloads are split). A connection whose socket has accepted nothing for a set time (default 30 s) with control frames waiting is closed with reason `stalled`; the client reconnects and resumes from its cursors. Malformed framing closes the connection with `protocol_error`: after a bad length nothing that follows can be trusted.
- **Wire rules for streams on a byte stream.** Every peer must keep them, not only this crate:
  - A frame of any kind (`data`, `credit`, `end`, `reset`) for a stream that was never opened, a skipped number or one refused at `max_streams` included, is a `protocol_error` and closes the connection.
  - A frame for a stream that was opened and is now closed or reset is ignored: it was on its way when the stream went.
  - The side that asks to open a stream sends nothing on it, not even `end` or `reset`, until the peer has answered that it opened it. If the request is refused or never sent, the stream is dropped locally and no frame is written.
  - `reset` abandons both directions of a stream. The side that sends it drops what arrives on the stream afterwards; the side that receives it drops the stream, tells its caller once, and ignores whatever else is on its way. A reset never overtakes the control message that asked for its stream.
  - The smallest frame-size limit is 14 bytes (a `credit` frame is exactly that); `hello` with a smaller `max_frame_bytes` is refused with `invalid_params` and never raised to 14.
  - The record of opened streams is bounded (128 intervals of same-parity numbers per parity). When it is full it forgets a gap, a number that was never opened, by joining the two intervals beside the lowest-numbered gap; it never forgets an opened stream, so a late frame for an opened stream is always ignored and "never opened" is only raised for a number that truly was never opened. The cost: at most 127 gaps are remembered, and when a 128th arises one is forgotten, so a frame for a forgotten gap is ignored as late where it would have been an error. A peer gains nothing by forcing that, since the frame is dropped either way. Such frames are counted in the connection's counters.
- On a mesh link each of our streams is a QUIC stream and QUIC does the flow control; the frame header is the same minus what QUIC already provides. One code path above the framing.

### Messages

JSON objects in the shape Codex's app-server uses (`research/codex.md`): request `{id, method, params}`, response `{id, result}` or `{id, error:{code, message, data}}`, notification `{method, params}`. Both sides can send requests. Method names are `area/verb` (`pane/attach`, `thread/start`, `turn/steer`, `approval/respond`, `team/spawn`).

Rules:

1. **Every type is a Rust type in `seam-proto`** with a doc comment, serde and schema derives. No hand-written JSON anywhere.
2. **Unknown fields are ignored; unknown methods return `method_not_found`.** New fields are optional. That is how old and new nodes and clients work together on one mesh. The exception is anything that narrows or conditions an action (a scope, a limit, an expected revision, a delegation): such a field is only ever added together with a capability, and a request that uses it lists that capability in `requires: [..]`. A receiver that does not know a required capability rejects the request (`unsupported`) instead of acting on the part it understood. One type goes further and refuses an unknown field: a capability set ([areas/17](17-safety.md)), wherever it travels, `hello.granted` included. An unknown field there may be a restriction, and ignoring it would grant more than was meant, so it fails closed. A new field of a capability set therefore comes with a protocol version, and a peer is only ever sent a set in the form of the version both sides agreed (Hello), so that a newer set never breaks an older peer's `hello`.
3. **Errors have stable codes** (an enum), a message for people and typed `data`.
4. **Ordering, per connection:** on the connection that made a request, its response is written before any event that request caused; events for one object arrive in commit order. Nothing is promised about the order across objects or across connections, and no other subscriber waits for the requester. Requests from the node to a client (a question, an approval shown) are independent of this and never hold a response back. (tmux's guard-block guarantee, stated structurally.)
5. **Mutations that create or send take `key`**, a caller-chosen idempotency key. The key is stored in the same journal record as the change it caused ([areas/11](11-node-and-store.md), the committer), so a repeat within the retention window returns the first result even after a node restart. A key is scoped to the caller and the method. The fingerprint covers only the canonical method and parameters the caller sent, including any `expect: rev`. Reusing the key with other parameters is the error `key_reused`. Ordinary RPC keys are remembered for 24 hours by default, and `hello` gives the window. After that window the node evaluates a retry as a new call, which may commit again or return `conflict`. Clients re-read the affected state before retrying outside the window. Keys of operations between nodes are kept until both sides have settled them. The mesh uses `dedupe_window_expired` for expired retries whose age it can verify ([areas/20](20-mesh-network.md)). Changes to an existing object can also carry `expect: rev`; for a new call a stale revision is answered `conflict` with the current one. `team/spawn`, `mail/send`, `turn/start`, `approval/respond`, `pane/open` all take one. A key protects the node's own state; it cannot make an outside effect (a command that already ran) happen exactly once, so those report `outcome unknown` after a crash.
6. **Limits are part of the protocol.** `hello` states the maximum frame size, JSON depth and message size, streams and subscriptions per connection, and requests in flight in each direction (`max_requests`, 1 to 64, default 64). A request counts until its response, even if the caller stops waiting after sending any byte. A request over the bound gets `limit_exceeded` naming `max_requests`. Keep reading responses, notifications and stream control even at the bound. Exceeding a limit inside a well-formed frame is a coded error and the connection stays. Refuse `hello` with `invalid_params` if `max_message_bytes` is below 256, `max_json_depth` is outside 4 to 128 inclusive (count the envelope and every nested object or array), or `max_requests` is outside its range. These bounds let the decoder read the advertised depth and leave room for every automatic failure reply. An `unsupported` reply echoes the longest prefix of the unknown requirements that fits in 142 encoded bytes between the array brackets, possibly none.
7. **Every method has a required permission** in its definition (generated into the reference); the front checks it before dispatch.

**Raw data.** Data the protocol does not interpret (`RawJson`, as in an error's `data`) is carried as the text it arrived as. A value that contains an object whose first key is `serde_json`'s internal marker `$serde_json::private::RawValue` is refused with a decode error, because no protocol value has that shape and a library that took it could change the value on its way through, at any depth.

**History and automation.** The typed methods in [30](30-history-and-automation.md#reactive-rules) are `history/read`, `history/undo-preview`, `history/undo`, `history/purge`, `thread/fork-files`, `speculation/start`, `speculation/read`, `speculation/choose`, `speculation/cancel`, `rule/create`, `rule/list`, `rule/disable`, `rule/dry-run` and subscription events `rule/event`. Generate permissions and incompatible-feature checks from the types. Mutations use a caller key and a revision where applicable. Export shared action descriptors for `26/U1`, with node methods checked in `30/H35`.

### Hello

The first message on a connection:

```
hello { protocol: {major, minor}, client: {name, version, kind}, identity, capabilities: [..], want: [..] }
→     { protocol, node: {id, name, version, build}, capabilities: [..], granted: [..], session }
```

- `identity` is how the caller proves who it is: the unix socket peer's uid (local), the mesh key the link was authenticated with, or a token (extensions, guests). The node never trusts an identity a client merely states.
- `granted` is what this connection may do: a subset of `observe, input, resize, approve, spawn, manage, admin` and, for agents and extensions, the capability set of the agent they act for ([areas/17](17-safety.md)).
- `capabilities` name optional features (experimental methods, the binary encoding, image support). A feature is used only if both sides list it.
- A major version mismatch refuses the connection with a clear message. Minor versions never break. Both sides state their version here, before anything else is sent, and the older of the two minor versions is the form of the connection: the capability set in `granted` is sent in that form, since it is the one type that does not ignore an unknown field (rule 2).

### Attach

One contract for every object that changes: panes, threads, teams (roster, mail, board), jobs, runs, the node's object list, the mesh map.

```
x/attach { id, since?: cursor, … }  →  { snapshot?, cursor }
    then notifications  x/event { id, cursor, … }   in order, no gaps
    or                  x/resync { id }              when the node no longer holds events after `since`
x/detach { id }
```

- **The barrier.** A snapshot is the object's state at one committed journal sequence `n`, taken by the object's owner task in the same step in which it registers the subscription; the first event the subscription can receive is the first one after `n`. No change can fall between the two, and none is seen twice. A large snapshot (a long thread) is sent in pages on a data stream; the events after `n` queue behind it within the subscription's bound.
- With no `since`, or after `resync`, the node sends a snapshot and events after it. With `since`, only the events after that cursor, read back from the journal if they are no longer in memory.
- **A cursor** is opaque to clients. Inside: the node's incarnation, the journal sequence, and the subscription's filter. It survives a node restart. The node answers `resync` for a cursor it cannot serve: from a restored backup (older incarnation than the store's), older than the retained journal for that object, or for something that is not kept (see below).
- **Filters** (a thread: only item completions; a team: only mail for me) are applied after ordering: a filtered subscription sees a subsequence, and its cursor still advances past what it did not want.
- **Bounded queue per subscription.** If a client falls too far behind, the node drops that queue and marks the subscription `lagged`. The control stream always has room reserved for one `resync` per subscription and for a close reason, so the notice is not stuck behind the data that caused it. If even that cannot be written (rule about `stalled` above), the connection is closed and the client finds out by reconnecting with its cursors. A slow client costs the node a fixed amount of memory and never slows anyone else.
- **What "no gaps" covers.** Committed events (items, mail, tasks, approvals, roster, pane lifecycle) are never skipped: a client either gets all of them or is told to resync. Three things are not committed events and say so: display frames (skipped by design), text deltas of an item still being written (after a reconnect the client gets the item so far, not each delta), and pane side effects past their queue (next section).

### Terminal panes on the wire

The method names and frame formats are defined in [areas/12](12-multiplexer.md) (`grid/open`, `grid/snapshot`, `grid/frame`, `grid/ack`, `grid/history`, `grid/raw`, `pane/send`, `pane/read`, `client/resize`); this section is the contract they keep. A terminal pane gives a client three different things, with three different promises:

| What | Promise | How |
|---|---|---|
| **Current display** | always converges to what the program last drew; intermediate states may be skipped | snapshot, then diffs from the last acknowledged frame to *now*, on a data stream. Each subscription sets a maximum rate and a detail level (full, or thumbnail). A slow client or link gets fewer frames, never a backlog |
| **Side effects** | in order, each at most once per subscription, bounded | bell, title, clipboard write, desktop notification, progress mark, command-block mark arrive as events on the pane's subscription. The queue is bounded: bells coalesce to one with a count, titles and progress keep the latest, and an overflow is reported as `effects_gap {n}`. They are never re-sent after a reconnect, except command-block marks, which are also state and are in the snapshot. A clipboard write is only delivered to a client that asked for it in `hello` and whose principal holds `input` on the pane; the client decides whether to honour it |
| **Exact output** | exact within what the recording still holds; says so when it does not | `pane/read` by command block or line range reads the grid's history and, for bytes, the recording. Both are bounded per pane; a request that reaches past them returns what exists with `complete: false` and where the gap is. Frame skipping never affects this |

- History is not streamed; it is read by range.
- Terminal queries from the program are answered by the node's emulator, not by a client.
- **One size per window**, chosen by the window's size policy from the sizes its clients report (areas/12): by default the client that was active most recently. Other clients show a viewport or a scaled picture.
- **Input** is structured (`keys | text | paste | mouse`); the node encodes it for the program according to the pane's modes. Input from several principals interleaves in arrival order unless one of them holds the pane's **input lease** (`pane/lease {pane}`; the previous holder and all viewers are told who has it). An agent's sends are refused while a person holds the lease.
- A raw byte stream is available for clients that want one (recording tools, a client with its own emulator); it drops with a count when its reader is slow.

### Agent panes on the wire

No special stream: a client attaches to the thread (`thread/attach`) and receives items, deltas and the thread's queues. Input is `turn/start`, `turn/steer`, `turn/interrupt`, each answering with a disposition. A draft is edited locally in the client; `draft/save {thread, text, rev}` keeps it in the node per person and thread (compare-and-swap on `rev`), so it survives a restart and can be picked up on another device.

### Addresses

Every object has an ID (`pane_…`, `thr_…`): a prefix for the kind, then the node's id, its incarnation and a counter. The counter is saved with the journal, so an id is never issued twice, also after a crash or a clock change; a restored backup gets a new incarnation ([areas/11](11-node-and-store.md)) and a path people type: `@node/session:window.pane`, `team/agent`, `#task`. `resolve {path}` turns a path into an ID. Requests take IDs; the command line and agents' tools accept both.

### Routing between nodes

A request for an object that lives on another node is forwarded over the mesh link by the node that received it; responses and streams are relayed unchanged. A client that can reach the home node directly may be told so (`redirect`) and connect there. A forwarded request does not carry a list of permissions that the home node is asked to believe. It carries a **delegation** signed by the origin node: the original principal, the target object, the method, the request id and key, an expiry, and the chain if it passed through more than one node ([areas/20](20-mesh-network.md), "Admission, principal and trust"). The home node verifies the chain, refuses a replay or a wrong audience, and grants the intersection of what the delegation says, what its own policy gives that principal, and what the forwarding node itself may do. Permission checks are per object, not per connection.

### Where it lives

`seam-proto`: types, both framings, codecs, schema export, the error enum, a small typed client and server skeleton (dispatch tables) with no I/O. `xtask schema` writes `docs/reference/protocol/*.json` and the method reference; CI fails if they are stale.

### Added with the completion plan (2026-12-14)

One package splits the direct half of the mesh binding from the relayed half.

**`10/P8a`** is the first use of the attach contract over a real mesh link. It binds pane and agent subscriptions to a direct QUIC link between two static peers, so a client can resume a pane or a thread on another node with the cursor it already holds. It exists because `10/P8` needed the relay fallback (`20/N9`, M5b) and so could not land at M5a. P8 now extends the stream binding that P8a establishes. P8a must not need a coordinator or a relay, and a revoked delegate must stay unable to write over the link.

## Better because the layers are one

- One attach contract covers a terminal, an agent, a task board and the network map, so a client learns one thing and the desktop app can show all of them at once.
- The same connection carries a pane on another machine, an approval for an agent there and a forwarded port; none of them is a separate tool with its own login.
- Extensions, guests and other nodes get exactly the interface our own clients use. There is no private API.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| P1 (M0) | Base types: IDs, addresses, cursors, error enum, `hello` | base, proto | — | round-trip property tests pass; schema exports |
| P2 (M0) | Framing on a byte stream with stream multiplexing and credit flow control | proto | P1 | two tasks exchange 1 GB over 16 streams through a 64 KB pipe without deadlock or unbounded memory; fuzz target runs clean for 10 minutes |
| P3 (M0) | Request/response/notification dispatch, both directions, ordering rule 4, `requires`, limits, the per-connection write scheduler; the idempotency and revision *interface* (a trait the store implements) | proto | P2 | conformance tests: out-of-order responses, unknown methods, unknown required capability, cancelled requests; a peer that stops reading one stream does not delay control; a peer that stops reading everything is closed as `stalled` |
| P3a (M0) | Idempotency and `expect` wired to the journal | proto, store | `P3`, `11/S2b`, `11/S5` | duplicate and conflicting calls behave as rule 5 says when the process that holds the store is killed between sync and reply and the store is opened again. This is a test of the two libraries: no node exists yet, and the same kill on a running node is `36/Q2`'s |
| P4 (M0) | Attach machinery: barrier snapshot, per-subscription bounded queue, cursor with incarnation, filters, paged snapshots, reserved control room, `resync` | proto, store | `P3`, `11/S2` | property test over random interleavings of mutation, attach, slow reading, queue overflow, disconnect before `resync` is written, expired and foreign-incarnation cursors: for committed events, the client's folded state always equals the node's, with no event applied twice |
| P5 (M0) | Create `seam-sys` and its README. Transports: unix socket, stdio, child process pipe | proto, sys | P2 | e2e: the same test suite passes over each transport |
| P5a (M2) | Direct TCP with TLS and local device grants from `20/N2a`; listening is off by default and binds to loopback unless configured | proto, net, node | `P5`, `20/N2a` | the suite passes over it; a client with an unknown or revoked key is refused before `hello`; used by the desktop preview and the phone over a reachable network. Mesh transport and relay binding follow in P8 |
| P6 (M0) | Schema and reference generation, `xtask schema`, stale check | proto, xtask | P1 | CI job fails on a changed type without regenerated files |
| 10/P7 (M0) | Test client, scripted fake node and independently replayable transcript for first TUI and extension tests · 3 days | proto | 10/P3 | Used by the first `seam-tui` and `seam-ext` tests. A missing reply, reordered mutation, stalled stream or false success fails before the first real client exists. |
| 10/P8 (M5b) | Extend P8a’s direct QUIC stream binding with the relayed stream fallback from area 20 (`20/N9`) and request forwarding with signed delegations · 2 days | proto, net, node | 10/P4, 10/P5a, 20/N3, 20/N9, 10/P8a | E2e over a direct link and over the relay with UDP blocked, attach from node A to a pane on node B, kill the link, reattach with the cursor, no committed event missing. A retried mutation commits once. A forged or replayed delegation is refused. Run the direct suite unchanged through the relay with UDP blocked. Revoke access between path change and reattach. No grant widening. |
| 10/P8a (M5a) | Direct binding of pane and agent subscriptions for static peers · 2 days | proto, net, node | 20/N4, 10/P5a, 11/S21, 13/T17 | Over a real direct link resume a pane and a thread. A revoked delegate cannot write. Drop a receipt, reconnect and observe one committed input. No coordinator or relay. |
| 10/P9 (M5a) | Check compatibility in both directions from the first signed pair of client and node builds · 2 days | tests, proto, xtask | 36/Q15, 12/M14 | Runs in CI from the first tagged release. Before the first tag use two staged versioned artifacts. Exercise attach, omitted capabilities, approval, disconnect and incompatible mutation refusal. Replace the baseline with the last signed build once available. |

P1 to P4 are milestone M0 and are reviewed by both reviewers before anything else is built on them. P5a first connects paired clients directly over an already reachable address in M2. In M5a, P8a binds subscriptions over a direct link and P9 checks compatibility in both directions with two staged, signed versions. P8 adds relay fallback in M5b. P9 switches to the last signed release as its baseline once there is a tag.

## Tests

Property tests for every codec (encode/decode round trip, arbitrary bytes never panic). Fuzzing of the frame decoder and the JSON dispatch. Conformance tests as data files (`tests/protocol/*.jsonl`: messages in, messages out) that any implementation of a client can be run against. Budget: a control round trip on a unix socket under 100 µs; a full-screen snapshot of 200×50 cells encoded in under 200 µs; 100 000 small events per second to ten subscribers on one core.

## Documentation

`docs/reference/protocol/` (generated: every method, event, type, error), `docs/concepts/protocol.md` (framing, hello, attach, idempotency, compatibility rules: written from this plan), `docs/guides/writing-a-client.md` with the test client as the example.

## Risks and open questions

| Question | Settled by |
|---|---|
| Is JSON fast enough for thread deltas and high-rate events? | measurement in P3 against the budget. If not, the binary encoding needs its own compatibility rules (field numbering, unknown variants) and its own cross-version tests before it ships |
| Cell encoding for diffs: rows of runs as described, or damage rectangles (tmux 3.9's scene/span idea)? | the emulator spike in areas/12 measures both on the trace corpus |
| How long does the node remember idempotency keys? | settled: in the journal, 24 hours by default, stated in `hello` ([areas/11](11-node-and-store.md)) |
| Does a forwarded request carry the original client's permissions or the forwarding node's? | settled: a signed delegation naming the original principal; the home node grants the intersection with its own policy and the forwarder's rights |
| Two people typing to one agent | settled: drafts are per person; submissions enter the thread's queue in commit order, each shown with its sender. A shared live draft is not in version 1 |
