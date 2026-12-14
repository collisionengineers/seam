# 11 · The node and the store

The process that owns everything, and how what it owns is kept on disk. When this area is finished, `seam node` starts in milliseconds, serves any number of clients, survives every one of them leaving, loses nothing that was acknowledged when it is killed, comes back with its threads and teams after a restart, and (with the holder) with its panes still running, so it can be replaced by a newer binary without closing one.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| One node per user per machine; start on demand; ready handshake; single-instance lock | Several named nodes per user (profiles of work) | A node shared by several OS users (each user runs their own; they meet on the mesh) |
| The event bus; the front (connections, identity, permissions, subscriptions) | The holder on by default (spiked in M1) | A database server |
| One journal as truth, rebuildable projections, snapshots | Search index over transcripts and scrollback | |
| Recovery after a crash: every object comes back in a stated condition | Encrypted logs at rest | |
| The node's own log, metrics, `seam doctor` | Export and import of a whole node | |
| Secret store for provider keys and node keys | | |
| Run as a systemd user service (optional) | | |

## Design

### Process and lifecycle

- **Home:** `$XDG_STATE_HOME/seam/` (state), `$XDG_CONFIG_HOME/seam/` (config), `$XDG_RUNTIME_DIR/seam/node.sock` (socket, mode 0600 in a 0700 folder), `$XDG_CACHE_HOME/seam/` (rebuildable). `SEAM_HOME` moves all four for tests and side-by-side installs.
- **Start:** `seam` (any command that needs a node) takes a lock file, checks the socket with `hello`, and if no node answers, starts `seam node` detached and waits for its ready line. Two starters racing produce one node (Codex's daemon does the same with a lock and a ready handshake: `research/codex.md`).
- **Environment:** a node does not inherit the first terminal's environment for later panes. Each `pane/open` and `thread/start` carries the caller's working folder and an environment delta, as tmux's clients do. (Codex's daemon inherits its launch environment and lists that as a weakness.)
- **Stop:** `seam node stop` drains: no new turns, running tool calls get a deadline, state is flushed. `kill -9` is also safe (see recovery).
- **Tasks:** one async runtime. Every agent, pane, connection, link and extension *connection* is a supervised task with a name (the extension itself is a separate sandboxed process: areas/16). A panic becomes an event (`node/task_failed`) and the owner object goes to a stated failed condition; the node continues.
- **One writer per object, one committer for the node.** Each pane, thread and team is owned by one task (an actor) that holds its live state and does its I/O. An actor never decides a durable change by itself: it sends a *proposal* to the committer (below), which is the only task that validates and orders changes. No object has a lock held across an `await`.

### The bus

Every state change is an `Event { seq, time, object, kind, payload }`. `seq` is one counter for the node, so "what happened, in what order" has one answer. Events are published by the committer in journal order, after the record that contains them is synced; nothing is published from a proposal that did not commit. Subscribers (connections, waits, hooks, the index, recordings, extensions) each have a bounded queue; a full queue drops that subscriber to `resync`, never the publisher (areas/10, attach).

High-rate data (pane output, model text deltas) does not go on the bus as one event per byte. Panes publish "pane changed" at most once per event-loop turn; clients pull diffs on their own streams. Model deltas are coalesced per turn of the loop. The bus stays cheap enough to have many readers.

### The store

**One journal is the truth.** `state/journal/` holds numbered segment files of records. A record is one **commit**:

```
Record { seq, incarnation, time, events: [Event, …],
         call?: { key, principal, method, fingerprint, result },   // present when the change came from a keyed call
         checksum }
```

- A commit may change several objects: `turn ended` + `mail filed to lead` + `waiter woken`; `task claimed` + `mail to creator`; `approval answered` + `tool call resumed`. Either all of it is in the journal or none of it. This removes the window between two files that tmc has today (`research/tmc-today.md` §6, "Disk bus") and that the first review found in revision 1 of this plan.
- **Format**: one JSON object per line with a length and checksum prefix, so a person can read it with ordinary tools and a torn last record is detected and cut off on recovery. Segments are closed at a size, never rewritten, and can be compressed or archived when every object in them is closed.

**The committer** is one task, and the only path to the journal. A record on disk is atomic by itself; what makes *decisions* atomic is that one task takes them in order (the second review's blocker: two answers to one approval, each built from a stale read, would otherwise both commit in one batch).

```
Proposal { key?, principal, method, fingerprint, result?, expects: [(object, rev)], events: [Event, …], reply }
```

1. Every object has a revision `rev` that grows with each committed change to it. A proposal names the revisions it was built against.
2. If the proposal has an idempotency `key`, the committer looks it up **before checking expected revisions**, scoped to `(principal, method)`, in committed and staged state. A matching fingerprint of the parameters returns the first result without appending. The fingerprint covers only the canonical method and parameters the caller sent, including any `expect: rev` ([area 10, rule 5](10-protocol.md#messages)). It excludes revisions the node read, timestamps, and IDs obtained while serving the call. A different fingerprint returns `key_reused`. In S2b, the key table is rebuilt from the journal alone before proposals are accepted. Ordinary RPC keys are kept for a stated window (24 hours by default) from their first commit. After that window, the key is forgotten and a submission with it is a new call. Between nodes, a key is pinned while its outbound intent is unsettled or its receipt unconfirmed. The mesh rejects an expired, age-verifiable retry as `dedupe_window_expired` ([areas/20](20-mesh-network.md)).
3. For a new call, the committer checks `expects` against its own table of revisions, which includes the proposals **already staged in the current batch**. A mismatch is answered `conflict` with the current revision; the caller re-reads and decides again (for an approval that is already answered: it gets the first answer). Contended rules (first answer wins, one claimant per task, queue order of inputs) are therefore decided here and nowhere else.
   A rejected proposal reserves no key. A later submission with that key is evaluated afresh.
4. Accepted proposals get consecutive `seq` numbers and are written as one batch, then synced (group commit: one sync for all commits that arrived together).
5. **Only after the sync succeeds**: revisions advance, projections are updated in journal order, events are published, replies are sent. So a state that could be lost is never visible to anyone.
6. **If a write or sync fails**, the outcome on disk is uncertain. The committer stops: the node answers every waiting and later mutation with `store_fault`, keeps serving reads and attached panes, and says so in `needs you`. It does not retry the sync and go on (a failed sync can silently drop the pages). Recovery is a restart, which reads back what is really there.

What this guarantees, and what the tests check: **an acknowledged change is durable; each logical operation commits at most once; a retry with the same key gets the first result.** A crash before the sync leaves zero or one copy of an unacknowledged change, and the caller's retry settles which.

**Incarnation and attempts.** `state/incarnation` holds a counter that the node increases and syncs at every start, before it accepts work; it is written into every record and every message to other nodes, so anything from an earlier run of this node (a delayed message, a child process found after a crash) is recognised and refused. (pi's server fences the same way with a fresh time-ordered id per run: `research/pi-server.md`.) Within one run, every tool call execution has an `attempt` id, journaled in the `started` record and given to the child process; a second attempt is never offered while a child of an earlier attempt may still be running (recovery finds it through its cgroup and stops it first). Restoring a backup is an explicit command (`seam store restore`) that sets the counter above anything the node has ever used and tells peers; a copied state folder started beside the original is refused by the home lock and, across machines, by the mesh's fencing (areas/20).

**Not in the journal, referenced from it:**

| What | Where | Durability |
|---|---|---|
| streaming text deltas | memory until the item completes; the completed item is committed | a crash loses the unfinished item's tail; the client is told |
| pane recordings (raw output with times, sizes, marks) | `state/panes/<id>/rec-N` in compressed blocks, with a size limit per pane | buffered; the last second can be lost in a power cut |
| large tool outputs, attachments | `state/blobs/<hash>` | written to a temporary name, synced, renamed, and the folder synced, all before the record that names them is proposed; a blob no record names is removed by a sweep |
| workspace before-images and retained file manifests | the same content blobs and authorised journal references | [30](30-history-and-automation.md) pins referenced versions before effects, and adds an independent budget and expiry. An expired ref stays visible as a coverage gap. |

For expiring workspace content, the blob sweep uses live pins and retention state. The historical reference can stay in the journal after its payload expires. [Area 30](30-history-and-automation.md) uses the existing item index for thread history. The session time index and retained projection checkpoints belong to `23/V10`. A rule's durable cursor advances in the same commit as the firing job or its recorded admission outcome. Use S2b for firing keys. Keep unresolved attempts and their evidence while a rule cursor could replay them.

**Projections** (`state/index.redb`, an embedded pure-Rust database): object lists, lookup by path, thread item offsets, unread counts, task states, usage sums, idempotency keys. Updated after each commit; can be deleted and rebuilt from the journal (`seam doctor --rebuild`). **Snapshots** (`state/snapshots/`) hold the folded state of live objects so start-up does not replay history.

**Retained keys.** Before any keyed method is exposed to callers, S5 persists the key table in `redb`. Normal start-up uses the projection and catches up from its journal sequence so the node can meet the 15 MB idle and 20 ms start-up budgets in [02](../02-repo-and-toolchain.md). S5 bounds retained keys by count and stored-result bytes, per principal and per node, and caps each result well below the 4 MiB journal record limit. A new keyed call that would exceed a bound is refused with a stable error code before it commits. Live keys are never evicted early and retained retries still return their stored results at the bound. Until S5, only `seam-store` can create keys.

**Reading one thread** as a file is an export (`seam thread export`), produced from the journal through the index. Layout on disk:

```
state/
├─ node.json                 identity, incarnation, format versions
├─ journal/00000001.tmcj …   the truth
├─ index.redb  snapshots/    rebuildable
├─ panes/<id>/…              recordings
├─ blobs/<hash>              large content
└─ secrets/                  keys (see below)
```

**Formats are versioned.** A newer node reads old segments; it never rewrites them. A folder of old states is kept as a migration test. Check the version before the rest of the header and body. An unsupported or malformed version blocks writes and truncation, including offline repair. For supported versions, recovery cuts off a torn record at the very end (it was never acknowledged). A bad checksum anywhere else starts the node read-only on the verified prefix and requires a person to run `seam store repair`, which shows exactly what is unreadable. The node never continues past a missing record by itself. Disk full: refuse new commits and say so. An index that disagrees with the journal: rebuild. Snapshots and the index each record the journal sequence and format they were built at, so a rebuild or a start knows exactly where to continue.

The owner's question "may we use SQLite" ([05-decisions](../05-decisions.md)) only affects the projections. The journal is ours either way.

### Recovery

After a crash or `kill -9`, each kind of object comes back in a stated condition and never pretends to have continued:

| Object | Comes back as |
|---|---|
| thread, idle | as it was |
| thread, input accepted but turn not started | the turn starts (the input was committed) |
| thread, model request in flight | turn marked `interrupted (node restart)`; text that was streamed but not committed is gone and clients are told; the agent is idle and its lead or the person is told. A profile may say "retry automatically" |
| thread, tool call `started` with no outcome | first any child process of that attempt still alive in the agent's control group is stopped. No new attempt of that call is made while one could still be running: if a profile says such children are to be left alone, the call stays `outcome unknown` and is not re-run until a person or the agent has stopped or adopted the child. Only then: a call whose tool declares `replay: safe` runs again as a new attempt and the model is told it was re-run (a file may have changed in between; `safe` means repeating has no effect on the world, not that the answer is the same). Anything else is given to the model as `outcome unknown` and is never re-run by the node: an effect that finished just before the crash cannot be told from one that never started |
| approval pending | still pending, shown again to whoever may answer |
| mail, tasks, team roster | exact |
| terminal pane | with the holder: the program is still running; the node rebuilds the screen from its last saved screen state plus the holder's bytes after that offset (see the holder), and marks a gap if the ring no longer reaches back that far. Without the holder: `ended (node restart)` with history and recording kept, and a one-key "run again" |
| job, workflow run | running steps marked interrupted; `run resume` continues from finished steps |
| worktree lease, creation or removal interrupted | creation and removal are journaled as intent, effect and receipt with stable operation IDs. Before any retry compare the repository's registry, the path's identity, the incarnation and attempt (`S2c`), the receipt and the control group's process state. A completed effect that is on record is recovered once; any mismatch leaves the lease `unknown` and retained, shown in needs-you, never guessed safe. A process that survived keeps its writer claim. A timeout or a disconnected client alone never authorises cleanup ([18](18-orchestration.md#release-preservation-and-safe-removal)) |
| review checkout reaping interrupted | pin of the reviewed commit, removal and receipt reconcile once. The pin is verified (hash and a restore into an empty repository) before the removal receipt can exist, so the reviewed commit is retrievable at every point of the crash; a verified pin without a removal receipt retries the checks and then the removal |
| build slot holder | the holder's control group and attempt identity are recovered. A holder whose liveness is uncertain keeps its slot reserved and is shown with its holder, start time and the reason; a timer never frees its storage; an authorised person stops or adopts it ([18](18-orchestration.md#command-scoped-build-slots)) |
| undo interrupted | when enabled in area 30, recover intent and per-path receipts. Reconcile current hashes and identities before proceeding. A conflict leaves a visible partial result and starts no unchecked write. |
| historical fork half materialised | when enabled, remove only uncommitted staging under the operation lease. If published, reconcile the same fork ID and never touch the original checkout. |
| mesh links, ssh sessions, client connections | The node loses its in-memory connections and encrypted session state. Clients and peers reconnect to the new incarnation and resync from cursors. M1 tests the local client connection. Host sshd sessions survive the node restart. From M7 a login to Seam's own SSH server drops and the person logs in again to find the same holder-backed pane. |

### The holder

`seam hold` is a separate, tiny process (a few hundred lines, no async runtime, no dependencies beyond `seam-sys`). When it is in use it, and not the node, is the parent of every pane's program and the **only reader and writer of every PTY**. (Two processes cannot both read one PTY: each byte goes to one reader. The second review caught the first version of this section doing that.)

```
program ⇄ PTY ⇄ holder ── bytes numbered by offset ──▶ node (parser, grid, recording)
                  ▲   ◀── input bytes, resize, signals ──┘
                  └ ring: the last N MiB of output per pane, by offset
```

- **Output.** The holder reads each PTY, gives every byte an offset (a counter per pane), keeps the last few megabytes in a ring, and sends the bytes with their offsets to the node over a unix socket. The node acknowledges offsets it has parsed.
- **Input, size, signals, exits.** The node sends input bytes, resizes and signals to the holder, which applies them. The holder reaps children and reports exit statuses, also ones that happened while no node was connected.
- **Screen state.** The node saves each pane's emulator state (grid, modes, parser state) at a known offset: at intervals, and at a planned stop. This state is small and is written beside the recording.
- **Take-back after a restart or crash.** The new node loads each pane's saved state at offset `k`, asks the holder for everything from `k`, and parses on. If the ring no longer reaches back to `k`, the node takes the oldest byte the holder has, marks a gap in the pane and its recording, and nudges the program to repaint (a resize to the same size, as tmux does). A full-screen program repaints; a shell's older lines in that gap are missing and the pane says so.
- **While no node is connected** the holder keeps reading raw bytes into its ring without scrubbing (it holds no secrets; replayed bytes pass the node's scrubber on take-back before they are retained, exported or shown to a model, [35](35-project-secrets.md)), so programs do not block; what overflows the ring is lost and counted. Questions a program asks the terminal in that time (cursor position, colours) get no answer until a node is back; programs that wait for one will wait.
- **Planned upgrade:** the node saves states, exits, the new binary starts and takes back as above; clients see a `resync`.
- The holder is so small that it should almost never need replacing; when it does, panes are lost and the upgrade says so first.
- **Cost:** one more copy and one more wake-up per chunk of output. The spike measures it against the direct path; if it is too much for the default, the holder is a setting per pane or session, and panes without it end with the node (as the recovery table says).
- Windows has the same shape with pseudoconsole handles ([areas/24](24-windows.md)).

What this requires from M0: every long-lived object has a `to_snapshot` / `from_snapshot` pair with a round-trip test, and nothing that must survive lives only in a task's local variables. Live encrypted sessions and in-flight requests are deliberately not saved: they are listed as interrupted, not restored.

### Secrets

Provider keys, node private keys and tokens live in `state/secrets/` (0600), encrypted with a key from the OS keyring when one is available. Agents never read them: the model layer and the mesh ask the node for a handle. `seam secret set|list|rm`. A profile names a secret; it never contains one.

### Where it lives

`seam-store` (journal, projections, snapshots, recordings, recovery), `seam-node` (bus, supervisor, front, lifecycle, wiring), `seam-sys` (lock, socket, service install, the holder).

### Added with the completion plan (2026-12-14)

These packages harden the store at its edges, join attach to the recovery table, and give an operator a way to report an incident.

**`11/S14`, `11/S15`, `11/S16`, `11/S17`, `11/S18`** answer open issues against the M0 store and node (#52, #54, #55, #83, #84), so that none is fixed silently in an unrelated pull request. S14 moves the store's file operations (write, sync, rename) behind `seam-sys`, so the fault model of S2a can be tested by injecting faults at one boundary, and adds a lint against direct file access. S15 keeps the configured display name apart from the stable node identity that S1 creates, so a rename or a collision never changes who owns what. S16 bounds the committer's admission queue by count and bytes, so a stalled sync cannot grow memory; refusals are explicit. S17 gives the durable commit boundary a typed `CommitResult`, building on the idempotency keys of S2b, so a replay returns the first outcome and a failed sync cannot look committed. S18 validates raw payloads before they are staged or projected, so a malformed field cannot change a projection. None of them adds a new store feature.

**`11/S21`** is the attach barrier for pane, inbox, grants and attempt after a drain or a crash. It extends the recovery table and the attach contract of [10](10-protocol.md): a client that attaches while an approval and a resize are pending on other windows gets one current screen, one attempt and one answer, and never another person's draft. It joins state that S6 and S12 recover separately and must not add a second owner for any of it.

**`11/S24`** gives the node an authenticated status view and bounded audit observations. When audit durability is lost during a grant, the node refuses the operation that needed the audit record and stays readable. The real and the rebuilt projection must show the same reason, and neither may contain a raw secret value.

**`11/S8a`** extends the offline `seam doctor` of S8 with `--bundle`. The operator selects what goes in, previews the proposed entries offline, and then exports them. The bundle excludes prompts, raw logs, pane bytes, credentials and sealed material, and nothing is uploaded. It relies on S24 and `35/S11` for what may be shown, so a revoked reader or an unavailable filter cannot export protected data.

## Better because the layers are one

- One order of events per node for terminals, agents, teams and links makes the timeline and "what happened while I was away" possible without correlating four tools' logs.
- Recovery is one procedure. Today a restart means reconciling tmux's panes, each CLI's session files and tmc's JSON state (`research/tmc-today.md` §6, "Seat, restart and version skew").
- The node knows which processes belong to which agent, so shutdown and cleanup are exact; `leftovers` shrinks to branches and worktrees.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| S1 (M0) | Create `seam-node` and its README. Paths, home layout, lock, socket and `seam node` startup on demand with a ready handshake | sys, node, seam | `10/P5`, `03/X4` | Run 50 concurrent `seam ping` commands on a cold machine. All receive a ready reply from the same node. Only one node starts. |
| S2 (M0) | Journal format and the committer: checksummed records, segments, proposals with expected revisions checked against staged state, sequence numbers, publish after sync | store | — | property test: any prefix of a valid journal plus garbage recovers to a valid prefix; 1 000 concurrent pairs of conflicting proposals in the same batches produce exactly one winner each |
| S2a (M0) | Durability: group commit, sync before answer, torn-tail cut, the `store_fault` stop on a failed write or sync, blob write order, read-only start on interior corruption, the offline repair library (`run_repair`) | store | S2 | fault injection with a file layer that can fail, tear or drop any write and sync (not only `kill -9`): no acknowledged commit is ever missing; a failed sync stops mutations; an interior bad checksum starts read-only |
| S2b (M0) | Idempotency keys: scope, fingerprint, stored result, retention, rebuilt before the first write is accepted. The key table is unbounded until S5. Only `seam-store` can create keys in the interim. | store | S2 | two parallel retries of one key commit once and get the same result; same key with other parameters is `key_reused`; holds across a crash between sync and reply |
| S2c (M0) | Incarnation and attempts: `state/incarnation`, attempt ids in `started` records and in the child's environment, the library operation for restoring a backup | store, sys | S2, `10/P5` | a record or message from an older incarnation is refused; restore moves the incarnation above every value ever used |
| 11/S2d (M0) | At G1 test input acceptance, turn end with mail and wake, task claim and approval answer across S2 through S2c. Inject faults at each write, sync and reply. Race claims and answers in one batch · 3 days | store | 11/S2a, 11/S2b, 11/S2c, 11/S14, 11/S15, 11/S16, 11/S17, 11/S18 | The oracle holds in every run, acknowledged is durable, each operation commits at most once, a retry gets the first result. Compared against the same four on the embedded database used as the journal. Results in `docs/src/decisions/`. Replay both record versions, every torn prefix, corruption and unknown versions. Retry after lost replies and failed syncs. A started external effect remains unknown. An old idempotency key cannot act under a restored incarnation. Cross-read the #57 and #59 boundary fixtures. Repeat with filesystem faults, a renamed node, a full queue and an invalid payload. Check the typed outcome, stable identity and absence of refused writes on replay. |
| 11/S2e (M0) | Wire `seam store repair` and `seam store restore` to the store libraries under the exclusive home lock · 2 days | seam | 03/X4, 03/X2, 11/S1, 11/S2a, 11/S2c | Check the generated reference and run both commands against temporary homes. On a damaged journal the repair preview lists the unreadable spans without writing. `--apply` preserves the damaged bytes and reports the recovered sequence. An unsupported format or a busy home stays unchanged. Restore an older backup, reopen the store and verify that its incarnation exceeds the prior high-water mark and rejects old messages. |
| S3 (M0) | Bus and supervisor: seq, bounded subscribers, panic capture, named tasks | node | S2, `11/S1` | a task that panics in a loop does not grow memory or stop others; 100k events/s to 10 subscribers on one core |
| S4 (M0) | The front: connections, identity from socket peer, permissions, attach plumbing from `10/P4` | node | `S3`, `10/P4` | permission matrix test: each of observe/input/resize/approve/spawn/manage/admin allows exactly its methods |
| S5 (M0) | Projections (`redb`) and snapshots anchored to a journal sequence. Rebuild from the journal while the store serves reads and takes writes, then swap. Before exposing keyed methods, persist the key table in `redb`, bound it by count and stored-result bytes per principal and per node, and cap each result. Refuse new keyed calls at the bound with a stable code and keep all live keys until expiry. | store | S2b | delete the index under load (readers and writers on the store's public interface; no node exists yet): queries during the rebuild are answered from the journal or refused as `rebuilding`, never wrong; after the swap every list query equals a fresh fold of the journal. At each count and byte bound, per principal and per node, refusal of new calls and replay of live keys hold before and after the store is opened again. The same rebuild under a serving node is `36/Q2`'s. |
| S6 (M2) | Recovery scan with the table above as test cases | store, node | `S5`, `12/M13`, `14/A3` | a fault-injection suite kills the node at every sync point; each object returns in its stated condition |
| 11/S7 (M1) | Store typed node keys and credential handles behind a protected backend with disjoint namespaces · 3 days | store, sys | 11/S1, 11/S2a | Keys never appear in logs, events, snapshots or process arguments (test greps a full run). Swap a project handle into a provider call, restore a stale file or lose the keyring. No fallback to plaintext or export of key material. |
| 11/S8 (M1) | Node log, metrics and offline `seam doctor` with the machine checks from [02](../02-repo-and-toolchain.md) and store checks · 2 days | node, sys, seam | 11/S3 | Start on a fresh home without provider credentials or a running node. Identify every missing kernel feature, suggest the exact repair and label live-only probes unavailable. |
| 11/S8a (M2) | Preview and export an explicitly selected incident bundle with `seam doctor --bundle` · 2 days | seam, node, sys | 11/S8, 11/S3, 11/S24, 35/S11, 03/X4 | After a synthetic panic inspect the proposed entries offline. Exclude prompts, raw logs, pane bytes, credentials and sealed material. No upload. A revoked reader or unavailable filter cannot export protected data. |
| S9 (M1) | systemd user service: `seam node install` | sys, seam | S1 | node survives logout where lingering is on; documented where it is not |
| S10 (M1) | Snapshot traits and the CI registration check. Each new object package adds its round-trip fixture when it introduces the object | all node-side | `S2` | CI enumerates the object kinds registered in the build and fails when one lacks a round-trip test. A fixture demonstrates the failure |
| S11 (M1) | **Holder spike** (M1): `seam hold` as sole PTY reader, offsets, ring, input and resize path, exits; measure the cost per byte against the direct path | sys, mux, seam | `12/M7`, `03/X4` | a flood and an interactive trace through the holder: overhead measured and recorded; decision "default on / per pane" in `docs/src/decisions/` |
| S12a (M1) | Planned holder hand-back: save screen state at the quiesced offset, replay the holder ring after attach, mark gaps and request repaint | sys, node, mux | `S10`, `12/M7a`, `12/M4`, `11/S1` | A drained handoff rebuilds the screen at the saved offset plus the later bytes, including a snapshot mid-escape-sequence. Overflow leaves a visible gap and requests repaint. |
| S12 (M2) | Crash take-back through the holder, built on S12a: recover the latest committed screen state after an unplanned exit and reconcile late process exits | sys, node, mux | `S12a` | node killed at random points in 1 000 runs, including in the middle of an escape sequence, during a state save, and with the ring overflowed: the rebuilt grid equals a reference emulator fed the same bytes, or the pane shows a gap; never a silently wrong screen |
| 11/S13 (M1) | Planned upgrade through the holder with `seam node restart` · 2 days | node, sys, seam | 11/S12a, 13/T1, 13/T6, 11/S4 | Run vim and a build in panes through 100 planned restarts. Log in through the host's sshd and attach the local Seam client to a pane. On each restart the SSH session stays up, the client's attachment drops and the client automatically reconnects from the saved cursor and reattaches to the same pane. Check process identity, contents and input after every handoff. |
| 11/S14 (M0) | Move the store’s filesystem operations into seam-sys (#52) · 2 days | sys, store, node | 11/S2a, 10/P5, 11/S1 | Inject short write, failed sync and lost rename. Reopen the real store and compare with the fault model. Lint direct store file access. |
| 11/S15 (M0) | Separate the configured node display name from stable identity (#54) · 1 day | node, sys | 11/S1 | Two configured display names collide without aliasing identities. Restart on a renamed host preserves local ownership. |
| 11/S16 (M0) | Bound committer admission by queued bytes and count (#55) · 2 days | store | 11/S2 | Stall a sync and exceed the count and byte limits. Memory stays bounded, refusals are explicit and accepted requests drain once. |
| 11/S17 (M0) | Use a typed CommitResult at the durable commit boundary (#83) · 1 day | store | 11/S2b | Same-key replay returns the first typed outcome. Wrong payload, conflict and failed sync cannot look committed. |
| 11/S18 (M0) | Validate raw payloads before recording or projecting them (#84) · 2 days | store | 11/S17 | Decode legacy records, refuse an invalid payload before staging and prevent a malformed field from changing the projection. |
| 11/S21 (M2) | Join attach on pane, inbox, grants and attempt after a drain or crash · 3 days | node, client | 14/A9, 17/F5, 23/V3, 11/S6, 11/S12, 13/T16 | Attach during an approval and a resize on separate windows. Kill after answering and restore a slow subscriber. Exactly one current screen, attempt and answer without exposing another draft. |
| 11/S24 (M2) | Authenticated status and bounded audit observations · 2 days | node, store | 17/F10, 11/S5, 35/S9 | Lose audit durability during a grant. Refuse that operation without falling back to an in-memory audit store and expose read-only state. Real and rebuilt views show the same reason and never include raw secret values. |

## Tests

Fault injection is the main tool: a test build of `seam-store` can abort the process at any numbered write point; the suite runs every point. Property tests on log recovery. A soak test runs a scripted team for hours under random client disconnects and node kills and compares the final state with a model. Budgets: idle node under 15 MB; start to ready under 20 ms with 1 000 threads on disk (snapshots make this independent of history size); no periodic timers when idle (target and measurement in [02](../02-repo-and-toolchain.md)).

## Documentation

`docs/concepts/node.md` (lifecycle, where files are, what survives what), `docs/src/reference/files.md` (every file and format, generated where possible), `docs/src/guides/backup-and-move.md`, `docs/internals/store.md` (sync classes, recovery rules), and a `doctor` page listing each check.

## Risks and open questions

| Question | Settled by |
|---|---|
| Is `redb` good enough as the only index (size on disk, crash safety, write rate)? | S5 measures it; fallback `fjall`, or SQLite if the owner allows C |
| One process means one crash domain. How often will a panic in one area take the node down despite task isolation (aborts, stack overflow, out of memory)? | S3 soak test; cgroup memory limit on tool processes so they die before the node; the holder plus recovery bound the damage |
| Own journal code against using the embedded database as the journal too | S2d compares both on the crash tests; the contract (one atomic commit, sync before answer, keys in the commit) holds either way |
| Journal growth: threads are kept forever | segments compress well; archiving closed segments and a retention setting for recordings; measure a month of real use in M3 |
