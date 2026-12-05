# pi: p4, durable, chord, env, codemode — research note

Companion to `plans/research/pi.md` (which named these five only in passing). Same rules: every claim carries a
path; a guess is marked. Sizes are non-test source lines: `.ts`/`.tsx` with `*.test.ts(x)` and any path under `test/`
excluded, Rust via `wc -l` (`apps/p4`: `src/` 8,173, `plugins/` 65,823), read from `references/pi` at the revision in
this checkout.

## 1. What it is

Five answers to "who owns the agent's state", stacked:

```
                codemode (QuickJS sandbox: model-written scripts call tools)
                     ↑ used by
p4  ──  server (1 per machine)  ──ipc link──  session worker (1 process per session)  ──  durable harness
 │            │  store, HTTP, route                    │ own sqlite store, plugins        │ entries/tasks/docs
 │            │                                        │                                  │
 │       supervisor (restarts it)                  chord plugins                        env ──ssh──> Rust daemon on
 │                                                                                        another machine
 └── clients: web page (WebSocket /chord + sign-in token), `p4` command (unix socket, no token),
              native shells: apps/p4-mac (Swift/WKWebView), apps/p4-windows (C#/WinUI3+WebView2)
```

| System | Path | Lines | Owns |
|---|---|---|---|
| p4 base | `apps/p4/src/` | 8,173 (3,382 bootstraps + 4,540 API + 251 page) | server/worker/supervisor/command bootstraps, data directory, sockets, the `/v1` API, the page base |
| p4 plugins | `apps/p4/plugins/` (19 dirs) | 65,823 | everything else: things (31,057 — 47% of the total), transcript, sessions, providers, backup, admin, chrome, coding, harness, host-bridge, layout, sign-in, runner, tools, … |
| p4 docs | `apps/p4/docs/` | 12,301 | `target-api.md` (4,424) is the design of record; `things-decisions.md` (2,368), `recipes.md` (2,356) |
| native shells | `apps/p4-mac` (Swift), `apps/p4-windows` (C#) | 11,675 / 13,495 | one window showing the Pi's page, sign-in, recovery |
| durable | `packages/durable/src/` | 44,992 | persist-before-show harness: sessions, entries, documents, tasks, submissions, storage backends |
| chord | `packages/chord/src/` | 86,036 | objects/contracts/references, documents+transactions+ops, jobs, links, registries, plugin hot-reload, store, sync |
| env (TS side) | `packages/env/src/` | 2,697 | SSH connect, host-key handling, daemon deploy, `RemoteExecutionEnv` |
| env (daemon) | `packages/env/daemon/src/` | 11,200 Rust | `pi-env`: framed stdio protocol, fs/exec/pty/process/watch; `src/agent/` (6,665) is a separate Radius agent mode |
| codemode | `packages/codemode/src/` | 1,364 | QuickJS-WASM sandbox; the model-facing `codemode` tool lives in `coding-agent/docs/codemode.md` |

## 2. The map

### 2.1 p4 — one server per person, a worker per session

Topology, from `apps/p4/docs/base.md` (authoritative, verified against `src/`):

```
pages, clients    reach everything through the server (WebSocket /chord, a sign-in token)
      │
   server         one per Pi: host Server(), its store, HTTP, every server facet, the route to workers
      │           one IPC link per worker; relays clients' holds and calls
session workers   one process per session: host Session({ id }), its own lock, store, worker facets
```

| Piece | Path | What it does |
|---|---|---|
| data directory | `src/files.ts` (188) | `~/.pi/p4/<name>` or `--dir`; `0700` dir / `0600` files; refuses home, root, another user's, a parent others may change, a path too long for its sockets; `openPrivateStore` (sqlite) |
| `server.sock` | `src/local-socket.ts` (398) | the server's **lock and** the command's channel: one JSON line each way. `{kind:"status"}` → `starting`/`running` (pid, port, version, startedAt, **workers' pids**); `{kind:"command",name}` → a plugin's `ServerCommands` (`stop`, `apply`, `owner-link`) |
| `supervisor.sock` | same | `{kind:"status"}` → `{supervising, pid, server}`; `{kind:"stop"}` |
| supervisor | `src/supervisor.ts` (120) | runs the server as its child in a process group, restarts after a crash: 1 s, doubled per crash in a row, cap 30 s; a child that ran 60 s resets the delay; a child that never signalled `listening` failed its start and the supervisor exits with its code instead of looping; a stop is `SIGTERM`, and a `SIGTERM` exit counts as clean. Log: `<data>/logs/server.log` |
| command | `src/bin.ts` (450) | `p4` / `server` / `status` / `stop` / `restart` / `apply` / `list`; `--pi <name>` or `--dir`, `--port`, `--wait`. Timeouts: start 30 s, stop 10 s, apply 5 min |
| server bootstrap | `src/server.ts` (715) | takes `server.sock` **first** (it is the lock), then the store, the host, Chord's HTTP and plugins, the route to workers, the base's registries and the runner with the plugins' wraps over it. A failed store exits non-zero for the supervisor |
| worker bootstrap | `src/worker.ts` (233) | takes the session **lock** (`processLock`, named by the runner), opens the session's sqlite store, connects its host to the server over the fork's IPC channel, loads the shipped plugins, says `ready`; stops on `close`/`end`/`shutdown`/disconnect/signal; exits 1 if a close failed or did not finish in **3 s** (`FORCED_EXIT_MS`) |
| principal model | `src/app.ts` (112) | `{kind:"person",id,name,signIn?}`, `{kind:"worker",session}`, `{kind:"server"}`; every host keys principals by `callerKey` = `person:<id>`, so one person's phone and laptop are one caller. **Identity only**; what someone may do is data that admissions read |
| the route | `src/server.ts` `admitRoute`, `src/route-recovery.ts` (147), `src/current-workers.ts` (36), `src/closing-link.ts` | lets a person reach `Session({id})` only while `SessionAccess` answers non-null (followed live); the server's own holds pass; a worker never reaches another session's worker. Restart intents (`retry`/`recover`) asked while a start is unsettled are **held** and run once if it settles failed |
| applying base code | `src/applying.ts` (150), `src/base-code.ts` (140), `src/apply-records.ts` (90), `src/observed-plugins.ts` (193) | `p4 apply` builds changed plugins and rolls them out to every running/starting worker; **a changed base file is never loaded live** — the apply names it as "restart needed" |

**How a session worker is forked** (`plugins/runner/worker-process.ts:180-200`): `fork(runtime.worker.entry, [], {execArgv, env:{NODE_COMPILE_CACHE:<data>/cache/node}, detached:true, serialization:"advanced", stdio:["ignore","inherit","inherit","ipc"]})`.
So: a **process group of its own** (killed as one at its end), stdout/stderr inherited into the server's log, and one
**IPC channel** carrying both Chord's link frames (`ipcLink`) and control messages (`api/v1/control.ts`:
`start`/`reload`/`shutdown` down, `locked`/`ready`/`reloaded`/`reload_failed`/`closed` up). The child waits for its
session lock *before* opening the store, so a previous worker still closing finishes first, and says `locked`; a start
that times out without `locked` is killed and the reason says the previous worker still held the lock.

**Runner policy** (`plugins/runner/local-runner.ts` (297), `plugins/runner/worker.ts` (44)):

- one operation at a time per session (a start waits for the previous worker's exit);
- a worker not ready within **60 s** (`START_MS`) is killed; a worker killed or whose link is gone gets a **5 s grace**
  (`GRACE_MS`) before its process group is `SIGKILL`ed;
- **idle stop**: the worker stops itself when its host has no holds, calls, jobs or lingering objects and every
  `WorkerBusy` count is 0, for `idleMs` (default **5 min**, `src/server.ts` `IDLE_MS`);
- a crash fails the session until `retry` or a rollout; a stop suspends it until `retry`;
- `remove` validates the session id against `^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$` **before** touching the filesystem
  (a plugin's server code supplies it).

**Trust boundary = the OS user.** The data directory is `0700`, so only the owner's processes can create or connect to
its sockets; **no token travels** on `server.sock`/`supervisor.sock`. The README states the consequence plainly: every
process of the owner's user may `stop` or `apply`. POSIX only — **p4 does not run on Windows**, "where the socket would
be a named pipe every local user can reach" (ERNDL-1059). Socket paths: `<data>/supervisor.sock` must fit 108 bytes
(Linux/Android) or 103 (macOS/BSD) (`MAX_SOCKET_PATH_BYTES`), so a data directory's path gets 92/87.

Taking a socket is worth stealing as a pattern: listen on a random dot-name in the same directory, take a short guard
(`processLock`; an abstract socket on Linux, a temp file elsewhere), check whether a live holder answers at the real
path, then `rename()` into place — so two takers of a killed holder's file cannot both win and there is never a moment
without a socket at the path; release removes the file only while it is still its own inode (`placed`, `heldAt`).

**Clients and their protocol.**

| Client | How it reaches the Pi | Sign-in |
|---|---|---|
| web page | `WebSocket /chord` to the server, Chord link + sign-in token (`docs/base.md`); one page bundle, plugins' scripts loaded as facets | a token `<id>.<secret>`, secret kept only as a hash (`plugins/sign-in/contract.server.ts`); **never a cookie**. The owner signs in through a one-time **owner link** (single use, 10 min, a fresh one drops the previous, `plugins/sign-in/owner.ts`), made by `p4 owner-link` over the socket |
| `p4` command | `server.sock` / `supervisor.sock`, one JSON line each way, no token | none (OS user) |
| macOS shell | WKWebView, message handler `piHost`; redeems the owner link it gets from the channel | in the web view's origin storage |
| Windows shell | WinUI 3 + WebView2 (`apps/p4-windows`, C#; unpackaged, self-contained, Native AOT, x64+ARM64) | same, in `Pi.Core/PageSignIn.cs`; the window opens the Pi's `/_p4/signed-in` under a cover, checks the kept sign-in, redeems an owner link only when none is kept or refused |

Page ↔ shell channel (`plugins/host-bridge/`): a versioned typed message pair. Host→page: `hello` (values + capabilities
`pointer|route|signIn`), `values` (safe-area `insets`, `titlebarArea`, up to 16 unusable `regions`, `linkBase`),
`pointer`, `navigate`. Page→host: `hello`, `ready` (values applied **and painted**), `appearance`, `bye`, `pointer`,
`route`, `signedOut`. Transport is the app channel if there is one, else `postMessage` to a cross-origin parent (the
Radius shell, the only framer the CSP allows); a browser tab has **no** host and no transport. `ready` waits for the
first contentful paint plus one frame, never a fixed delay (`frames.ts`).

**How a session survives a client leaving.** Nothing lives in the client. The transcript, task state and documents are
in the session worker's sqlite store; the server holds the session's World row and its agent thing. A client leaving
releases its holds → the worker has no holds, calls, jobs or lingering objects → it idles out after 5 min; the route
starts a fresh worker on the next hold, which reopens the store, and Durable resumes any run that was interrupted
(`README` "Persist and Resume"). Read marks per person/session (`ReadAt`, `plugins/sessions`) live server-side.

**Desired vs observed, and the fence.** `plugins/sessions/agent-thing.ts` keeps what people chose (`model`, `location`,
`settings` per conversation) apart from what the worker **reported** (`conversations`); a report never writes a choice.
Reports are fenced by the worker's Chord `ctx.incarnation` (**never** taken from the report) plus a `seq` the server
keeps (`plugins/sessions/store.ts` `fence`), and the server records which worker is current per session
(`src/current-workers.ts`) so a replaced worker's late report is ignored. The agent thing is served **on the server**,
so "a header shows the model and run state of dozens of sessions for free" — reading a list never starts a worker.

### 2.2 durable — persist before show

One `Harness` = one open storage + one **mutation line** (`SessionImpl.#tail`). Invariants (`docs/spec.md:42-92`), the
ones that matter to us:

1. one commit is atomic across all record and document writes;
2. a commit is **published** only after the storage call that stored it settled, in line order — also when that call
   then rejects; a commit that fails before it is durable publishes nothing;
3. all visible progress is durable **except** what a *deferred* commit holds: a watch may be ahead of storage by up to
   `withinMs`, and a crash loses that window. Deferred commits are only for latest/initial-fork **documents**;
4. external effects never run inside the mutation transaction;
5. entries and IDs are immutable, never reused;
7. one callback runs at a time; no callback observes an unpublished commit (it waits at its first touch of such a key);
   outcomes are delivered in line order;
8. a storage error is **fatal** to the open session — it must be reopened.

**What is written before what** for one answered input (`README` "Concepts", spec §5.2 "effect sandwich"):

```
submit(input)            → commit: pi.user entry + submission record (admitted durably; requestId dedupes)
                         → commit: pi.generation task created, initial checkpoint {phase:"request"}
   [external] model call → commit: pi.assistant entry (+ pi.live doc: attempt, tools)
     per tool call        → commit: intent {phase:"execute"} → [external: execute()] → commit: pi.tool-result
                         → commit: next generation intent … (turn boundary)
   final                → commit: pi.assistant answer + submission `done`
```

The pattern is always **commit intent → perform external effect → commit outcome or next phase**. Reopening in an
intent phase means the effect *may* have happened; the handler retries safely, polls an external handle, or records
interruption (`docs/spec.md:2430-2444`).

Streaming does not break rule 3 in practice because progress is committed on a timer: partial answers and tool output
are committed **at most every 100 ms** by default, and *storage* gets them later, as deferred commits — at the next
commit that reads `pi.live`, and at the latest after `settings.progress.persistWithinMs` (default **1,000 ms**). A
crash loses at most about that window of an answer or of tool output (`README` "Watching a Conversation").

**Storage** (`src/storage/`: `memory.ts`, `sqlite/`, `jsonl/`, `indexeddb.ts`, plus the conformance suite
`src/testing/storage-conformance.ts` 2,045 lines). The contract is a set of typed writes (`StorageWrite`:
conversation/entry/task/submission/document.create/document.copy/…) committed as one call with a `seq`; scans are
cursor-based, documents are stored as an occasional **base** plus **deltas** (`docs/spec.md:6640+`). JSONL storage
repairs files on open, so a *reader* must open it `readOnly: true`, otherwise it may rewrite what the writer is
appending to.

**Resume after a crash.**

| Interrupted thing | What the record says | What happens on reopen |
|---|---|---|
| model call | the attempt was committed as `pi.live.generation.attempt`; a partial answer is kept as an **aborted entry** | counts as a **failed attempt** under `settings.retry`: a new attempt waits for the backoff (visible as `docs["pi.live"].generation.retry`); with no retry left the run ends with `runFailure` reason `interrupted` |
| deferred provider response | a durable phase holding the handle + next poll time | **polled again** as the next attempt, not requested again; cancelled when the run ends |
| tool call | intent committed before `execute()` | reruns **only** if declared `replay: "safe"`; otherwise the model gets an `interrupted` **error result** carrying the output committed so far. A replay-safe call cut off `settings.restartLimit` times in a row ends with a `restart_limit` error result |
| a close (not a crash) | – | a request it stopped is simply sent again |
| code-mode script | journal of each tool result it received | the script reruns deterministically (virtual clock, seeded randomness, UTC) and is handed the journaled results in the same order; a different path, a changed sandbox fingerprint, or an expired `timeout_ms` ends it with an error |

**Crash loops** are handled by counting, not by hoping: `open` counts each task a crash/eviction/reset cut off; a **new
state the task commits** resets the count; at `settings.restartLimit` (default **5**, `Infinity` never) the task ends
instead of running again (tool error result `restart_limit`, `compactionFailure`, `runFailure reason restart_limit`, or
`task_faulted` for your own task kinds). Every task running when the process dies is counted, not only the guilty one.
A crash loop always reaches `onReport`, which is the host's hook for a breaker.

**Signals** (`README` "Signals", spec §5.7): a typed JSON value delivered to a task from outside. A task sleeps on a
**key**; the value lives in the task record; `delivered`/`duplicate`/`invalid`/`closed`/`not_found` are the outcomes, so
a webhook retry is idempotent. A value that arrives **before** the task sleeps is kept and the sleep wakes at once. One
wait per key (the wake consumes it). Nothing checks who sends a signal — hosts authenticate senders.

**Task graph** (`harness.watchTaskGraph`): every live task of the session as one value, each node with its **owner edge**,
its committed status (`pending|running|waiting|sleeping|completing`), whether it is `background` or abort-marked, and
the conversations it owns. A task appears with the commit that creates it and leaves with the commit that makes it
terminal; after a restart, tasks that were `running` show as `pending`. Ordering between tasks exists **only** through
one task waiting on others (`allSettled|failFast|any`) — "there are no free-standing task dependencies".

**Gates.** A `beforeTool` hook returning `{sleep:{signals?,until?}}` parks the call **before it runs** — this is the
approval gate (`test/examples/44-approval-gate.ts`): every wake re-runs the call's checks from the top, the gate reads
its key with `api.readSignal()` and passes, blocks, or sleeps again on a new key. A parked call holds no process;
`cancel()` cleans up external work when it is stopped while parked. A park that breaks a rule (both `sleep` and `wait`,
a used key, a task it does not own) ends the call with `invalid_park`.

**Subagents are not a concept.** A subagent is a *conversation owned by a task*: create it inside the tool's own commit
with `ownership:{kind:"task",taskId}`, and a rerun finds it again by `tx.scanConversations({ownerTaskId})`. Then
aborting the call aborts the child, the parent stays busy until the child is idle, and `{background:true}` is a boundary
the parent's abort does not cross. Talking to a child across a restart is a **signal**, not an in-memory await:
`submit({…}, {notify:{taskId, key}})`, park on `SubmissionSettled.key(...)`, and the child's settled record is the
signal's value. Example `22-subagent-background.ts` is the product-shaped version (spawn/message/wait/stop/list).

### 2.3 chord — the ideas, only (one page)

- **Objects + references.** An object *type* is a contract: name, params that select the instance, the host kind it
  lives on, members (state + methods), version — written with JSON-Schema builders. A *facet* (a plugin's per-host
  declarations) serves types. Nobody gets an object: everyone holds a live **reference**; `get` hydrates and keeps it
  alive, and it behaves the same locally and across a link. One object per principal key.
- **Documents and transactions.** Named JSON values owned by an object, written in transactions; every change is a list
  of **operations** — `["r",value]`, `["s",path,value]`, `["d",path]`, `["a",path,str]`, `["t",path,n]`, `["p",path,from,del,items]`
  (splice), `["m",path,permutation]` (reorder) — plus occasional complete bases (`packages/chord/src/delta/index.ts`).
  Ops are tuples in memory, on the wire and on disk; the wire form interns paths (`["#",id,path]`) and drops repeated
  paths. A commit is one atomic batch with a `seq`; documents are a base plus deltas replayed to materialise.
- **Jobs** are owned work that outlives the call that started it — "fire this and keep it alive after the caller's
  reference goes".
- **Links** are the transport abstraction: `memoryLinkPair()`, `ipcLink(port)`, `webSocketLink(socket)`. The same call
  works over all three, which is why a browser tab, a worker process and an in-process test speak one API.
- **How state reaches several clients.** Two mechanisms: `watch` (a live value + the ops of each commit, folded per
  callback, with a root replacement past 10,000 pending ops) and *sources* over that (Durable's conversation view is a
  Chord source, so a store commit marks every dependent view in one batch). Far clients get it by a Chord link; offline
  ones by an experimental **sync outbox**: `uploadSession` / `pullSession` / `foldSession` (`@earendil-works/chord/sync`).
- **Hot reload.** Plugins are built with esbuild, evaluated into a host, and swapped host by host; running work, data and
  connections survive where they can. p4 leans on it hard: `p4 apply` reloads a changed plugin into every worker; the
  *base* is the only frozen part.
- Take these five words and stop: typed contracts, live references, op-based transactions, one link abstraction,
  copy-on-write reload.

### 2.4 env — the remote machine, mostly Rust already

**Shape.** A small Rust binary `pi-env` runs on the remote machine and speaks a framed protocol on its **stdin/stdout**,
which ssh provides. The TS side (`RemoteExecutionEnv`) is a Durable `ExecutionEnv` whose results match
`NodeExecutionEnv` running *on the remote* — "only error messages may differ" (`packages/env/docs/semantics.md`).
`pi-env agent` serves the same byte stream over a Radius env channel instead of stdio, and adds `forwards` (port
forwards for HTTP services on the machine's localhost).

**Protocol v1** (`packages/env/docs/protocol.md`, implemented in `daemon/src/frame.rs`):

```
u32 length | u8 type | u32 id | u32 jsonLength | json | payload        (big-endian, ≤16 MiB)
types: 1 request, 2 result, 3 error, 4 event, 5 cancel, 6 ping
```

- **Sync line**: shell startup files may print to stdout before the daemon runs, so its first output is
  `PI-ENV <token>\n` and the client discards everything before it; after that stdout carries only frames.
- Errors are `{code, message, syscall?, path?}` where **only `code` is the contract** — a Node-style code (`ENOENT`,
  `EISDIR`, `ERR_FS_EISDIR`, …) or one of `shell_unavailable`, `spawn_error`, `timeout`, `aborted`, `unknown`.
- **Cancellation** is registered before the request runs, so a cancel sent immediately after its request is never lost;
  `{mode:"kill"}` kills without aborting (the command finishes with the killed process's status, as `cleanup()` does).
- **Scheduling**: file ops on a fixed worker-thread pool; `exec`/`pty`/`process`/`watch` on their own threads;
  keystroke-shaped ops (`ptyWrite`, `ptyResize`, `ptyForeground`, `processWrite`, `processCloseStdin`) are answered in
  **arrival order by the frame-reading thread**, so keys and protocol messages never swap. Results, errors, pings and
  watch events are sent **before** queued command output, and results >64 KiB queue behind output too.
- **Liveness**: `ping` every 5 s; the daemon kills every process group it started and exits after **30 s** without
  receiving bytes, on stdin end, or on `SIGTERM`/`SIGINT`/`SIGHUP`. A dropped connection therefore stops remote
  commands. The client fails in-flight requests of a lost connection with `{code:"unknown", lost:true}` and starts a
  **new daemon on the next request**; handles belong to the daemon that opened them, so requests on old handles fail
  rather than reaching the new one.

**Operations** (all verified in `docs/protocol.md`): `hello` → protocol/version/os/arch/home/tmpdir/cwd/driveCwds/pid/
`features`; `lstat`, `realpath`, `write` (+`writeChunk` with a kept handle), `truncate`, `fsync`, `fsyncdir`, `rename`,
`mkdir`, `rm`, `mkdtemp`, `open` (+`pread`, `fstat`, `close`), `scanLines`, `opendir`/`readdir`, `listFiles`
(gitignore-aware, depth-first, bounded, `truncated` flag); `exec` with a **typed output window** (coalesced, paced,
`skipped{bytes,newlines}` replacement) and an optional spill file; `watch` (Durable's file watcher: native events →
debounced rescan → snapshot diff, falls back to polling with `overflow:true`, `ready` event once coverage is
established); **`pty`** (`cols`×`rows` 1…4096, new session with the terminal as controlling tty, login shell by default,
raw bytes, `ptyWrite`/`ptyResize` (+`SIGWINCH`), and **`ptyForeground`** → the terminal's foreground *process group* id
and leader name — i.e. a structured way to tell "a job is running" from "at the prompt"); **`process`** (plain pipes for
stdin/stdout/stderr, for MCP-style programs, `processWrite`/`processCloseStdin`, whole process group killed on exit, and
its own Windows job object). pty is **not supported on Windows** (`ENOTSUP`).

**Deploy and verification** (`packages/env/src/ssh.ts`, `deployDaemon`): the binary is named by its content —
`~/.pi/mobile/tools/pi-env-<first 32 hex of sha256>` — so versions never collide; the remote file is **verified by
SHA-256 before every start** (`sha256sum`, else `shasum -a 256`, else `openssl dgst -sha256`; without any of them the
deploy refuses: "has no sha256sum … to verify"); uploads go to a fresh temp file and are `mv`ed into place **only after
the hash matches**, then older `pi-env-*` binaries are removed (a running one keeps its file). Windows goes through
PowerShell with base64 lines ending in a `PI-ENV-END` marker (because Windows' sshd may never pass on the end of
stdin) and `Get-FileHash`; the move retries 20×250 ms because a running daemon or a virus scanner can hold the old file.
`ssh` runs with `BatchMode`, strict host-key checking against the application's **own** known-hosts file under a fixed
alias, no forwarding of any kind, no shared connections, no configured commands.

**Rust organisation** (`daemon/`): one crate `pi-env` (edition 2024, toolchain pinned 1.96.0, `publish = false`,
`lto = true`, `codegen-units = 1`, `strip`), **no async runtime** — `std::thread` + `std::io` throughout, which is why
"keystrokes are answered by the frame-reading thread in arrival order" is easy to state and to hold. Dependencies
(pinned `=`): `encoding_rs` (command output decoding), `ignore` (gitignore listing — the crate `fd`/ripgrep use),
`httparse`, `notify` (fs watching), `aws-lc-rs` + `rustls` + `webpki-roots` + `tungstenite` (the Radius agent mode's
TLS/WebSocket), `serde_json`, `libc` on unix, `windows-sys` with `JobObjects`/`IO`/`Threading` on Windows. Layout:
`main.rs` (642) frame loop + dispatch, `frame.rs` (120) the codec above, `fs.rs`, `list.rs`, `exec.rs`, `pty.rs`,
`process.rs`, `scan.rs`, `watch.rs` (807), `output.rs`, `window.rs`, `decode.rs`, `errors.rs`, `sys/{unix,windows}.rs`,
`agent/` (the separate Radius mode).

**What it costs them**: `docs/semantics.md` is a 75-line list of libuv/Node behaviours the daemon had to match exactly —
recursive `mkdir`'s `EEXIST` vs `ENOTDIR`, `rm`'s `ERR_FS_EISDIR`, `mkdtemp` joining the prefix with POSIX rules,
`tmpdir`'s env order, `readdir` names in **byte order** and non-UTF-8 names lstat'ed under their replacement-character
form, `openBinaryReader` nonblocking and regular-files-only, `/dev/null` reading empty while a FIFO blocks, `flushDir`
needing `O_DIRECTORY`, Windows error codes being libuv's translations, `128+signal` exit codes, output still collected
100 ms after exit, and which bash Windows uses (Git Bash; a legacy WSL `bash.exe` gets the command on **stdin**, others
in `PI_BASH_COMMAND`, because Cygwin cuts quoted args past ~8 KB).

### 2.5 codemode — what the model writes, calls, gets back, keeps

`packages/codemode` (1,364 lines) + the tool's own doc `packages/coding-agent/docs/codemode.md` (241).

- **What the model writes**: raw JavaScript, the **body of an async function** (top-level `await` and `return` work), not
  JSON and not a fenced block. It may open with one options line, `// @options: {"max_output_tokens":2000,"timeout_ms":60000}`
  — first line only, anywhere else fails before the script runs. Default output limit 10,000 tokens; the excess keeps its
  start and end and the full text goes to a temp file whose path is in the result.
- **What it can call**: `tools.<name>(args)` for every tool the session can call (non-identifier characters become `_`, so
  `mcp__dev-radius__search` is `tools.mcp__dev_radius__search`), `ALL_TOOLS`, `searchTools(query,{limit,namespace})`
  (BM25, default 8), `describeTool(name)`, `describeNamespace(name)`, `models.getModelsOfType/getAvailableOfType/
  getModelOfType/classify/generateImages` (non-LLM models, at most 4 such calls at once per script), the `globals` the
  host injects, and in the standalone package `store(key,value)` / `load(key)`. **Nothing else**: no timers, `fetch`,
  `process`, `require`, modules, `WebAssembly`. `eval`/`Function` only make more code inside the same VM.
- **What comes back**: a `result` with `output` (ordered `text`/`image` items), `value`, and `calls`; renders as
  `Script completed` or `Script failed` + wall time + output, `==> text N/M <==` per item, then one `<console_output>`
  block. **Nested tool calls never enter the LLM context** — that is the whole point. A failed script keeps its partial
  output and appends `Script error:`; calls already made are not undone; calls still running are cancelled and unawaited
  promises discarded.
- **What it saves**: `store`/`load` persist JSON across `codemode` calls. The sandbox persists nothing itself: the host
  passes `options.store` and gets back `result.storeWrites` (`{set,delete}`, only on success). In the coding agent each
  successful script appends a `codemode-store` **custom session entry**, so a resumed session keeps the values and each
  branch sees only what was written on its path. Limits: 256 KiB per value, 1 MiB total, no images.
- **Isolation and admission**: one QuickJS VM per execution — a **worker thread** per execution on Node/Bun, a Durable
  Object in a separate Worker on Cloudflare, or the calling thread (`InlineCodemodeSandbox`). `memoryLimitBytes` caps the
  VM heap; `timeoutMs` is a hard deadline; `onWorkerStarted(exited)` reports real worker lifetime and `acquireWorker()`
  is the admission hook (throw to refuse without starting a worker). `timeoutMs: Infinity` disables the deadline.
- **Why it matters for us**: it is the cheapest known way to let one model make many structured calls without paying
  context for them, and Durable's version adds **replay from a journal** after a crash (§2.2).

## 3. What we must keep

Our node is one Rust server per machine that owns terminal panes, agent threads, teams and the network. Ordered by how
much it hurts to add later:

1. **The worker-per-agent-thread topology, with the thread's authority outside the worker.** Server holds the row, the
   route decides when a worker exists, the worker holds the hot loop. Reading a list or a header must never wake a
   thread (p4: "a header shows the model and run state of dozens of sessions for free").
2. **Desired vs observed, fenced.** People (and the lead, and the desktop app) write choices; the worker *reports* what
   it is doing; a stale worker cannot overwrite. The fence is an **incarnation the server assigns**, plus a monotone
   sequence — never a field the client supplies (`plugins/sessions/store.ts` `fence`, `src/current-workers.ts`).
3. **Persist before show, with an explicit deferred window.** commit intent → external effect → commit outcome; a
   subscriber never sees what storage does not hold, except inside a bounded window we can name in milliseconds and
   bytes. Everything the app displays comes through this one mechanism.
4. **Idempotent admission.** `requestId` on submit, `delivered|duplicate` on signals, one wait per signal key. Our mail
   between agents, our `send-keys`, and our approval answers all need this or they will double-fire after a crash.
5. **Tasks as the universal unit, with ownership edges.** A tool call, a turn, a subagent, a team task and (for us) a
   pane's build step are all tasks in one graph: status, owner, abort bottom-up, "a task that finished while its work
   runs is `completing`". Subagents then need no new concept — a conversation owned by a task.
6. **Abort that runs bottom-up and undoes its own effects** (durable §5.5: abort the owned work first, then the abort
   handler), and `{background:true}` as a boundary.
7. **A framed, cancellable, pinged protocol with typed events**, where results never queue behind bulk output
   (env's §Scheduling rules). Our node↔node and node↔app links will carry far more bytes than an LLM stream.
8. **Hash-named, hash-verified deployment of a remote helper.** `pi-env-<sha256>`, verified before every start, temp
   file + rename, old versions reaped. Copy verbatim; it is the whole supply-chain story for our ssh layer.
9. **A session lock separate from the store lock**, taken before the store opens, with the previous holder allowed to
   finish (p4 worker start). Without it a crash-recovery restart races its predecessor.
10. **Supervision with sane backoff and a "never started" distinction** (1 s doubling to 30 s, 60 s settled reset, a
    child that never listened does not loop) and a supervisor socket that answers while no server runs.
11. **Kill the process group, always.** Every child we start gets its own group; we `kill(-pid)` on exit and on link
    loss after a grace. This is the difference between an orphaned build and a clean machine.
12. **A page↔shell channel that is typed and versioned** with safe-area insets, and `ready` meaning *painted*, not
    "script ran" — that is how the Windows/macOS shells know when to take the cover away.

## 4. What we can drop

| Drop | Where | Why |
|---|---|---|
| the `things` layer | `apps/p4/plugins/things` (31,057, 47% of all plugin code) | a full social/multi-user model (people, groups, ticks, the World, workspaces, view hosts). We have teams and principals; we do not need a general object society. |
| Chord, the platform | `packages/chord` 86k | objects/references/registries/plugin hot-reload/React bindings/web+tui surfaces/sync outbox. We take the *ideas* (§2.3) and build them into the node, not as a framework. |
| Chord's plugin hot reload, esbuild build pipeline, `p4 apply` | `src/applying.ts`, `chord/plugins` | It exists because TypeScript plugins must be built and swapped into live hosts. Our extension story is different (and Rust has no esbuild-shaped hole). |
| the whole sign-in/owner-link/invite/provider stack | `plugins/sign-in` (1,318), `plugins/admin` (2,931) | We have our own network identity; a link+cookie-equivalent for a web page is not v1. |
| layout / chrome / home / notes / coding / transcript UI plugins | 1,482 + 2,239 + 163 + 839 + 2,219 + 5,485 | The page's app shell, pane grid, tile home screen, transcript renderer. Our desktop app and TUI own that. |
| the native shells' recovery tables and stand-in fixtures | `apps/p4-mac`, `apps/p4-windows` (25k lines of Swift+C#) | Ours streams a display from a Linux server; their problem (a WebView showing a page, and 20 recovery states) is not ours. Steal only `ready`-means-painted and safe areas. |
| ~70 model providers, images/classifier plumbing | `packages/ai` | already dropped in the first pi note; unchanged. |
| Durable's Cloudflare/Durable-Object targets | `src/portable.ts`, `cloudflare.ts`, `docs/suspendable/` | We do not run agents on someone else's edge. Keep `onWake` as a *concept* for our own supervisor. |
| JSONL storage repair + IndexedDB | `src/storage/jsonl`, `indexeddb.ts` | SQLite (or our own log) is enough; two extra backends' quirks are pure tax. |
| p4's 19 benchmark plugins and A/B compare harness | `apps/p4/bench` | Their perf questions are not ours; take the *idea* of the bench, not the code (cf. tmux's `bench/`). |
| `apps/p2*`, `packages/evals`, `tool-search` | – | prototype, evals, deferred-tool search — later. |

## 5. Ideas worth taking — concretely, for our node

1. **Split the node exactly as p4 splits the Pi: `noded` (server) + `supervisor` + one worker per agent thread + one
   helper per remote machine.** The server owns the store, the panes' *definition*, teams, and the network; a worker owns
   one agent thread's hot loop; `pi-env`-shaped helpers own processes on other machines. Reading state never starts a
   worker; a worker idles out and comes back from the store.
2. **Make the *pane* a server-owned object and the worker a client of it.** Our advantage over p4: they re-implement
   ptys per worker via `pi-env`; we own the multiplexer, so a worker asks the node for a pane handle and gets
   `%output`-shaped bytes and OSC-133 marks (see `plans/research/tmux.md` §2.6), with the node doing the accounting and
   backpressure. The frame protocol from `packages/env/docs/protocol.md` is the right shape for exactly this, and
   `ptyForeground` is the structured "is a job running" signal we should expose, upgraded with our own OSC.
3. **Copy the `exec` output window verbatim** (`window{maxBytes,maxLines,minIntervalMs,bytesPerSecond}`, at most one
   unsent output frame per command, `skipped{bytes,newlines}` replacement, spill file past a threshold). Panes need the
   same bounds as agent bash calls, and this already exists as a design we can read.
4. **Copy env's ordering rules**: results/errors/pings/events before queued command output; payloads >64 KiB queue behind
   output; input backpressure at 4 MiB per handle; keystroke ops answered in arrival order by the reader thread. Our
   desktop app's input and our agents' `send-keys` need exactly these guarantees.
5. **Copy env's deploy**: `node-helper-<sha256[0..32]>` in a private dir, `chmod 700`, verify before every start,
   upload to temp + rename after the hash matches, reap older versions. Add an Ed25519 signature on top since we control
   the network anyway — the hash chain is the fallback for a machine that joined via ssh.
6. **Take durable's effect sandwich as the node's only write pattern**, and make the *deferred window* a per-stream
   number (a token stream is 100 ms/1 s; a pane's pty stream is bytes/sec and lines/sec; a team message is never
   deferred). One commit line per agent thread, group commit across threads sharing a store, publish in line order.
7. **Turn the task graph into the node's public shape.** `watchTaskGraph` is one value with owner edges — for us that is
   *the* thing the desktop app and the lead read: threads, turns, tool calls, subagents, team tasks, and which pane each
   owns. Add what we have that they lack: a pane edge and a network-node edge (which machine the task's process is on).
8. **Signals become mail.** `defineSignal` + key + "the wake consumes the key" is a better tmc mail primitive than a
   queue: it is idempotent, it survives a restart, it wakes a sleeping thread with no process held, and it composes with
   `notify:{taskId,key}` so a *subagent's* answer arrives as a signal. Our mail should be signals with typed payloads,
   plus a durable inbox view for unread.
9. **Gates become permission modes.** `beforeTool` returning `{sleep:{signals,until}}` is exactly an approval prompt:
   the call parks with no process, the person's answer is a signal, the deadline is a `until`, and every wake re-runs
   the checks so a policy change is picked up. Build permission modes on this instead of a separate approval subsystem.
10. **Ownership turns delegation into plumbing.** A team task is a task with children; a subagent is a conversation owned
    by a task; abort is bottom-up; `background:true` is how a spawned agent survives its spawner. That single mechanism
    covers tmc's delegate, swarm and subagent features without three implementations.
11. **The session lock file, the guard-and-rename socket take, and the supervisor's backoff** — take all three as-is
    (p4 `local-socket.ts`, `supervisor.ts`). They are small, they are hard-won, and they are the difference between a
    daemon that survives a laptop lid and one that leaves two of itself running.
12. **Give the node a `status`/`stop`/`apply`-shaped command channel over a socket in a 0700 directory, and let the
    desktop app use the *same* channel** instead of inventing an admin HTTP API. p4's split (socket = lock + local
    command; WebSocket + token = remote clients) is a good default for us: local clients are the OS user, remote clients
    are the network identity.
13. **Steal `ready`-means-painted and the typed safe-area channel** for the Windows desktop app: our app shows a streamed
    display, so it needs a "the far side has painted, take the cover away" signal and the caption-button rectangles.
14. **Codemode's shape, not its runtime**: a script the model writes whose nested calls do not enter context, with a
    journal so a rerun after a crash replays identical calls. For us the sandbox can be a WASM engine we choose; the
    keepable parts are the *contract* (`tools`, `text`, `image`, `store`, `ALL_TOOLS`, `// @options:`), the journal, and
    the rule that a script's output is what the model sees.

## 6. Weak spots — what they had to build because of Node/TypeScript, or because the mux and network were not theirs

| Symptom | Evidence | What it cost them, and what it tells us |
|---|---|---|
| **A process per session, and a supervisor, and a lock dance, and a socket-take guard** | `src/supervisor.ts` (120), `local-socket.ts` (398), `bin.ts` (450) | Node gives no cheap isolation and no service manager, so *process lifecycle* became ~970 lines of the 8,173-line base. In Rust an agent thread can be a task on a shared runtime with a real `Drop`-based cleanup; only the *pane* really needs a process boundary. |
| **Workers pay V8 startup and plugin load** | `NODE_COMPILE_CACHE`, `flushCompileCache()` at exit, `--expose-gc`, forced exit after 3 s, 60 s start timeout, 5 min idle stop | The whole start/idle/ready/lock protocol exists to amortise a heavyweight worker. Our threads start in microseconds; the *same* protocol is still worth having for panes, but the numbers should be far smaller. |
| **p4 does not run on Windows at all** | README + `ERNDL-1059`; the Windows app is a *client* of a remote Pi, with a stand-in until "p4's command channel is safe on Windows" | They could not own the local IPC trust boundary: a named pipe is reachable by every local user. We own our transport and our identity, so "server on Windows" is a transport design question for us, not a blocker — and it must be in the Windows plan, not bolted on. |
| **Socket path length limits force a data-directory path budget** | `MAX_SOCKET_PATH_BYTES` 108/103, "a data directory's path has at most 92 bytes" | A Unix-socket API constraint leaking into UX. If our node's control channel can be an abstract socket or a short hashed path, the limit disappears. |
| **Chord's store, deltas, group commit, deferred commits, outbox sync are all hand-built** | `packages/chord/src/{store,delta,sync}` (86k total) | There is no actor/persistence framework in Node, so they wrote one — and then had to write `docs/group-commit.md` to fix its throughput (26.8 → ~250 runs/s modelled). In Rust we can have a single-writer log with a publish watermark as *the* primitive instead of a framework. |
| **Multi-client sync is a separate, still-experimental subsystem** | `@earendil-works/chord/sync` ("experimental: outbox, upload, pull, fold") | The live path (`watch` over a link) is solid; the offline path is not. For us, "several clients see the same state" must be the *same* code path as "one client reconnects", i.e. a resumable subscription, not two mechanisms. |
| **They had to re-implement Node's `fs` semantics exactly** | `packages/env/docs/semantics.md` (75 dense lines), `src/testing/env-conformance.ts`, `test/differential.test.ts` | Every remote-execution layer that must behave like the local one pays this. We avoid the whole class by not promising Node-compatible `fs`: our remote ops should be *ours*, with their own documented semantics and one conformance suite. |
| **`pi-env` mirrors Durable's own `NodeExecutionEnv`, so the daemon is a port, not a design** | `docs/semantics.md` "The reference is Durable's `NodeExecutionEnv`" | Same cause. Also: `pty` is `ENOTSUP` on Windows and there is no multiplexer underneath, so a pty is just "spawn a program in a terminal" — no pane model, no scrollback, no attach, no damage redraw. We get all of that from owning the mux. |
| **`pi-images` WASM, `--expose-gc`, `onDropped`, "an idle worker may not collect for a long time"** | `src/worker.ts:150-160`, README "Tools" | Non-deterministic GC leaking into a resource policy. `Drop` + arenas in Rust make this a non-issue. |
| **Codemode needs a worker thread per execution, an admission hook and a lifetime hook** | `packages/codemode/README.md` (`acquireWorker`, `onWorkerStarted`) | A JS sandbox cannot be cheaply created, so concurrency control is bolted on. `wasmtime::Store` per execution inside a pool gives the same guarantee with less machinery. |
| **The page carries a lot of the product** | `plugins/host-bridge` 1,621, `transcript` 5,485, `chrome` 2,239, `layout` 1,482 | Because the page *is* the UI, p4 had to build a browser-side component system, transport negotiation, CSP-compatible framing, paint detection and a read-mark protocol. We own the display, so most of this collapses into our render protocol — but note what they needed that we also need: paint acknowledgement, safe areas, and per-person read state. |
| **Terms of trust are coarse** | README: "Any process of the owner's user may stop or apply … a stated non-goal" | Correct for a single-user laptop, wrong for a machine with a team on it. Our node needs per-principal rights from day one, because we already have many agents on one host. |
| **Sessions carry a *worker* identity, and the fence had to be invented** | `src/current-workers.ts`, `plugins/sessions/store.ts` `fence` | Symptom of "two writers, one row". In Rust the same problem appears as "a cancelled task's late report" — design the incarnation into the record from the start rather than adding a fence later. |

## 7. Open questions

1. **One process per agent thread, or one worker thread per agent thread?** p4 pays a process per session for isolation
   and pays for it in start time, memory and protocol. We have panes that need processes anyway. Option: the *pane* owns
   the process; the agent thread is a task in the node with a per-thread fibre, and a crashed child only kills its pane.
   Does an agent thread ever need to be a process? (Extension sandboxing may be the only real reason.)
2. **Where does the commit log live** once one machine has 50 threads and each has a task graph — one SQLite file per
   node with group commit (p4's shape), or one log per thread (durable's `Session` shape)? The former makes cross-thread
   queries (the task board, the team view) cheap; the latter keeps a single writer honest.
3. **Does the node's remote helper merge with the pane daemon?** `pi-env` exists because p4 had no mux. If our node runs
   panes, then on a remote machine we need *only* the node: `noded` there, with the same pane code. That would make
   "remote pane" and "remote agent" the same feature and delete the whole `pi-env` semantics-matching problem. What does
   the remote machine need that "just run noded there" does not give us (tiny machines, no Rust toolchain, a machine we
   only have shell on)? Probably: a *static helper* that speaks the node's protocol to the node, which is `pi-env` again
   but with our semantics, and a single well-defined subset.
4. **Signals or queues for mail?** Durable's signal has key semantics (`delivered`/`duplicate`, one wait per key, early
   delivery kept). tmc's mail is a queue with history. A queue is a *view* over signals with an inbox table; is there a
   case where a mail must not be consumed by a wait?
5. **How much of the task graph do we expose as the node's API?** Exposing it as one watched value is a big win for the
   desktop app and the lead, but it also fixes our internal representation. Which parts are contract (owner edges, status,
   abort) and which are ours to change?
6. **Do we want `desired`/`observed` for panes too?** p4 needed it for sessions because people and workers both write.
   Panes have the same shape (the person says "split here", the app says "the pty is 80×24 now"), and the tmux note shows
   tmux mixes both in one struct. Splitting them in our model from the start may be the single most valuable import.
7. **The Windows server.** p4's blocker was local IPC trust. Ours will be: ConPTY, named pipes, job objects, no fork, a
   sandbox — and the transport. The Windows plan should be written now as a constraint on the transport design (a
   transport that works over both a Unix socket and a named pipe with an authenticated peer), not after v1.
8. **Codemode as our swarm primitive?** Durable's answer is "a subagent is a conversation owned by a task". A script that
   calls 20 subagents in parallel inside a sandbox is a *different* primitive with much better context economics. Do we
   build one, the other, or a script runtime that can start tasks (as `api.executeTool` can)?

## Seen in passing

- `packages/durable/docs/spec.md` §12 "API footguns" (7352-line spec, footguns at 7135) is a list of every trap they hit
  in a persist-before-show design; worth reading end to end before we design ours.
- `apps/p4/docs/performance.md` and `bench/compare/` (an A/B of a base ref against the checkout) show how they gate perf
  on a TS codebase — the shape (recorded traces + a published table of instructions/cycles/bytes/time) is what our
  tmux-`bench` plan wants anyway.
- `packages/chord/docs/design.md` (5,186) + `decisions.md` (4,918) are a full decision log for an object platform; useful
  as a worked example of "one rule book per subsystem", which is how our node should document its own invariants.
- `apps/p4/plugins/tools` is only 791 lines: the coding tools (read/write/edit/bash) are thin because the *environment*
  (durable's `ExecutionEnv`) does the work. Good separation worth copying: tools are policy, the env is mechanism.
