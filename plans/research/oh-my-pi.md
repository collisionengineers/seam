# oh-my-pi (`references/oh-my-pi`) — research note

1. oh-my-pi ("omp", version 19.4.5) is a fork of pi that kept the TypeScript agent (on Bun) and moved the hot and platform-bound parts into about 960k lines of Rust loaded as one N-API addon: an own bash engine with in-process coreutils, search, the edit engine, git, copy-on-write workspaces.
2. Its agents work together inside one process: `task` spawns child sessions that end with a schema-checked `yield`; any agent messages any other with `write agent://<id>`; finished agents stay revivable; a per-user daemon forwards messages between omp processes on the same machine. Nothing crosses machines.
3. Agents do not send files as attachments. They pass references: a scratch folder shared by a session's whole agent tree (`local://`), each agent's saved output (`agent://<id>`, with JSON-path reads), transcripts (`history://<id>`), and patches or branches from isolated workspaces.
4. The ideas most worth taking are the anchored edit format ("hashline"), the mail semantics (receipt outcomes, progress versus answer, guards against agents waking each other forever), references as the hand-off mechanism, copy-on-write workspaces, model roles with fallback chains, the advisor, and stream rules.
5. Its safety model is the opposite of Seam's and should not be copied: approval mode `yolo` is the default, subagents are forced to `yolo`, there is no OS sandbox and no project trust, and plugins run in-process.

How this note was made: the lead reader read sections 1, 3 and 4 from source and docs; four read-only scouts gathered sections 2 and 5 to 8, and about thirty of their citations were opened and confirmed (the ones checked are the ones the judgement table relies on). Paths are relative to the oh-my-pi root. `PCA/` stands for `packages/coding-agent/src/`. Sizes are `wc -l` over `src/` folders, tests inside `src/` included. Nothing from the tree was run.

## 1. What it is and how it is built

| Part | Language | Size (lines) | What it is |
|---|---|---|---|
| `packages/coding-agent` | TypeScript | 737k | The `omp` CLI: tools, sessions, subagents, modes, daemon, TUI glue. "Primary focus" of the repository (`AGENTS.md:5`) |
| `packages/ai` | TypeScript | 149k | Model layer: wire APIs, auth, rotation, usage readers |
| `packages/catalog` | TypeScript + KDL | 50k | Model catalog and the rule tree that holds every model and provider quirk (`AGENTS.md:184`) |
| `packages/tui` | TypeScript | 35k | Terminal UI library; row renderer and a "native" renderer for the Tern terminal (`docs/tui-core-renderer.md:355`) |
| `packages/agent` | TypeScript | 22k | The agent loop. pi's is 2.5k (`plans/research/pi.md` §2): the loop grew about ninefold |
| `packages/natives` | JavaScript | 8k | Loader for the Rust addon; no wrapper layer (`docs/natives-architecture.md:39`) |
| others | TypeScript | | `utils` 48k, `stats` 19k (usage dashboard), `mnemopi` 15k (memory engine), `metaharness` 14k (benchmark manager), `omptype` 14k (schema validation), `browser-relay` 8k, `wire` 4k, `snapcompact` 3k, `collab-web` 3k |
| `crates/` | Rust | 959k | See below. The README's "~80k lines of Rust core" (`README.md:31`) is out of date |
| `sdk/go`, `sdk/python`, `sdk/rust` | generated + thin clients | | RPC clients; each spawns `omp --mode rpc` (section 7) |
| `python/robomp` | Python | | A GitHub issue bot that drives omp over RPC (section 7) |

Rust crates (`docs/native-crates.md:9-22`, `Cargo.toml:6-27`):

| Crate | Lines | Role |
|---|---|---|
| `omp-shell` | 347k | A reimplementation of bash 5.3 (parser, VM with green-thread "virtual processes", builtins), persistent sessions, process spawner, a zsh dialect for Windows |
| `omp-builtins` | 299k | About 90 command-line utilities run inside the shell process (ports of uutils coreutils, findutils, sed; `jq` on vendored jaq; `rg`, `fd`, `ast-grep`) |
| `omp-natives` | 162k | The N-API `cdylib`: the only crate JavaScript sees. Also PTY, desktop control, clipboard, PDF, SVG, highlighting, token counting |
| `omp-web` | 41k | Web page reader: HTML to markdown, per-site extractors. Not in the docs table; bound through natives (`docs/natives-media-system-utils.md:89`) |
| `omp-edit` | 31k | Edit modes: parsing, matching, snapshots, stale-anchor recovery, streaming previews |
| `omp-xfs` | 23k | Parallel ignore-aware directory walker, listing cache, glob, content search |
| `omp-vcs` | 18k | In-process git (gitoxide) and Jujutsu (jj-lib) |
| `omp-vfs` | 11k | Injectable async filesystem so `scheme://` paths work in shell and search |
| `omp-ast` | 9k | tree-sitter and ast-grep; rare grammars are downloaded as WebAssembly on first use |
| `omp-predict` | 9k | Ghost-text word completion (n-gram, SmolLM) |
| `omp-iso` | 5k | Copy-on-write workspaces: APFS clone, overlayfs, btrfs, ZFS, reflink, Windows ProjFS, fallback git worktree or copy |
| `omp-voice` | 4k | Microphone, playback, Opus/WebRTC |
| `omp-diff` | 1k | Myers diff compatible with jsdiff |
| `crates/vendor/*` | 64k | Patched `grep-searcher` (chunk-fed search), `napi`, `jaq`, `tree-sitter-go` |

How the two halves talk. One addon per platform, `pi_natives.<platform>-<arch>.node`, loaded through N-API; napi-rs generates the TypeScript declarations (`docs/natives-architecture.md:3-6, 60-64`). In the compiled single binary the addon is embedded as a zstd frame and unpacked to a versioned cache folder on first run (`docs/natives-architecture.md:72`). CPU-bound work runs as cancellable blocking tasks, I/O as Tokio futures returned as promises (`docs/porting-to-natives.md:43-46`). No WebAssembly bridge and no helper subprocess for natives. Worker threads re-enter the same CLI entry point with a hidden argument (`AGENTS.md:53`).

A fact the docs barely mention: omp has a **per-user daemon** (`PCA/daemon/protocol.ts:1-10`). One process per user, a Unix socket or named pipe (loopback TCP if `OMP_DAEMON_TCP` is set), a control channel of line-delimited JSON that an `attach` turns into a byte tunnel to one "unit". Units are supervised processes or modules: shared language servers, MCP servers, local model workers, speech workers, the transcript index, named locks, per-provider request slots shared across processes, and the room that connects agents of different omp processes (`PCA/daemon/modules/*.ts`, first comment of each). Each unit has a policy: held by leases or persistent, idle grace, cap per scope, restart rule, and whether it survives a daemon restart (`PCA/daemon/daemon-types.ts:25-41`). Sessions are not in the daemon; an agent still dies with its terminal.

## 2. What it adds over pi

### Tools

Thirty built-ins (`PCA/tools/builtin-names.ts:3-34`), plus hidden `think`, `yield`, `goal`, and the staged-apply commands `resolve` and `reject`. `browser`, `computer` and `dsm` are not tools: they are objects inside `eval` cells (`PCA/sdk.ts:3044-3073`), although `README.md:313-314` lists them as tools.

| Tool | What is unusual |
|---|---|
| `edit` | **Hashline.** `read` and `grep` print `[PATH#TAG]` then `LINE:TEXT` rows. The tag is one per file: xxHash32 of the text with trailing whitespace stripped per line, low 16 bits, four hex digits (`crates/edit/src/store.rs:83-104`). A patch names the tag and line numbers of that snapshot: `PUT N.=M:` replaces a range, `PUT N*:` replaces the syntactic block starting at N, `PUT <N:` and `PUT >N:` insert, `CUT … @reg` and `PUT … @reg` move text through registers, `MV`, `REM` (`docs/tools/edit.md:67-80`). The session keeps snapshots and the set of lines the model was shown; an edit to lines never shown is refused (`docs/tools/edit.md:194`). A stale tag is repaired only when the snapshot chain proves a unique result; otherwise the reply carries the current tag and context (`docs/tools/edit.md:199`). Other modes exist (`replace`, `patch`, `apply_patch`, `magic`), chosen per model, and some model families are sent to `replace` by default (`PCA/utils/edit-mode.ts:23-47`). The only numbers are the README's (`README.md:135-140`: for example 6.7% to 68.3% for one model, 61% fewer output tokens for another); `packages/typescript-edit-benchmark` has no README and no results in the tree |
| `read` | One tool for files, folders, archives (`a.zip:inner`), SQLite tables, PDFs, notebooks, images, URLs and internal schemes. Files of 100 lines or more come back as a structural outline with elided spans and a footer of ranges to re-read (`docs/tools/read.md:124-128`); default 300 lines |
| internal URLs | About twenty schemes behind one router (`PCA/internal-urls/router.ts:104-131`): `agent://`, `history://`, `session://`, `local://`, `proc://`, `skill://`, `rule://`, `memory://`, `cfg://`, `ssh://`, `pr://`, `issue://`, `mr://`, `git://`, `mcp://`, `conflict://`, `help://`, and more. `read`, `write`, `grep` and the shell all accept them, so "a PR", "a subagent's result" and "a background job" are paths |
| `grep`, `glob` | In-process Rust on ripgrep's libraries; regex first, PCRE2 when needed (`docs/natives-text-search-pipeline.md:84`). Results are paged and interleaved across files (20 files per page, 10 matches per file) and carry edit tags (`docs/tools/grep.md:100-102`) |
| `find` | Lexical scan, then a "judge" model grades passages. On only when a judge model is available |
| `ast_grep`, `ast_edit` | ast-grep over 57 languages. `ast_edit` only previews; the model must then call `resolve "<reason>"` or `reject`, and the runtime forces that call if the model ignores it (`docs/resolve-tool-runtime.md:3-26`) |
| `bash` | Runs in the own bash engine, not the system shell, also on Windows. Persistent session. Options: `pty`, `async`, `notify=<regex>` (matching output lines become follow-up messages), `name` plus `ready` (a supervised service with a readiness probe on a log pattern or a port, `PCA/daemon/daemon-types.ts:10-15`). Output over 50 KiB spills to `local://N.log`; a "minimizer" rewrites noisy output and keeps the raw text as a spill (`docs/bash-tool-runtime.md:276-303`). A git guard refuses commands that discard or move work in a repository's main checkout and allows them in a linked worktree, saving what a reset discards to `refs/omp/discarded` (`docs/natives-shell-pty-process.md:53`) |
| tools as shell commands | `tools.commands` (default on): every rarely used tool, MCP tools included, is taken out of the request's tool list and installed as a command in the shell; `<tool> --help` is generated from its schema, and bad arguments return the help text (`PCA/tools/tool-commands.ts:1-22`) |
| `eval` | Persistent Python and JavaScript subprocesses. A cell can call the agent's tools (`await tool.read(...)`) over a loopback HTTP bridge with normal approval checks, define tools that subagents may call, and spawn agents (`agent()`, `workpool()`) (`docs/tools/eval.md:168-177, 232-265`) |
| `lsp`, `debug` | 14 LSP actions incl. rename and `rename_file` through will/didRenameFiles; 28 DAP actions. Diagnostics after a write are on by default, formatting and edit-time diagnostics are opt-in (`PCA/lsp/settings.ts:99-125`) |
| `task`, `wait` | Section 3 |
| `todo`, `ask` | `ask` takes an HTML form written by the model |
| `checkpoint`, `rewind` | The model marks a point, explores, then cuts the branch back to the mark and keeps a report (off by default) |
| memory tools | `retain`, `recall`, `reflect`, `memory_edit`, `learn`, `manage_skill` (off unless a backend is set) |
| others | `web_search` (a chain of 25 providers), `github`, `gitlab` (wrap `gh`, `glab`), `security_scan`, `generate_image`, `tts` |

`docs/toolconv/` documents in-band tool-call text formats for model families without native tool calling, implemented in `packages/ai/src/dialect/`.

### Prompts, modes, commands, UI

- **Prompts are files.** No prompt text may be built in code; every prompt is a `.md` template (`AGENTS.md:51`). `PCA/prompts/` holds 317 of them.
- **Modes:** plan mode with a review screen; goal mode; **vibe mode**, where the main session becomes a director with `read`, `todo` and five worker-control tools, driving persistent `fast` and `good` workers (`docs/vibe-mode.md:3, 28-45`); `/autoresearch`, a loop that writes a benchmark script and iterates on a metric on its own branch (`docs/autoresearch.md:3, 36-40`).
- **Magic keywords** in prose: `ultrathink`, `chillax` (effort up or down for one turn), `orchestrate` (inject a parallel-delegation contract), `workflowz` (inject an `eval` workflow contract) (`docs/magic-keywords.md:11-15`).
- **Commands** worth knowing: `/review` (builds a prompt; the main agent then spawns `reviewer` subagents, `docs/slash-command-internals.md:519`), `/annotate` (pin notes to a diff, a reply or a file, then send them), `/handoff`, `/shake`, `/fresh` (reset provider stream state, keep the transcript), `/btw` (side question), `/tan` (background agent for a tangent), `/omfg` (turn a complaint into a rule), `/fork pane|window|tab` (open a child omp in tmux or Zellij), `/collab`, `/advisor`, `/vibe`, `/wt`.
- **UI:** Agent Hub (section 3); a pinned list of live subagents above the editor; `^model` mentions in the composer that create a one-off agent pinned to that model (`docs/task-agent-discovery.md:99-101`); speech input; inline images, Mermaid and charts; a fullscreen `omp git`; the Tern Surface Protocol, where the TUI sends a document tree and the Tern terminal draws it natively (`docs/tui-core-renderer.md:355`).

## 3. Agents working together

### The pieces

| Piece | Mechanism | Source |
|---|---|---|
| Subagent | A child `AgentSession` **in the same process** (not a subprocess), with its own settings snapshot, tool list, transcript file `<id>.jsonl`, and an id that is its name (`Implement`, `Implement-2`, nested `Parent.Child`) | `docs/tools/task.md:130, 238` |
| Placement | On the main thread until 9 subagents run at once, then on up to 4 worker threads (one more per doubling: 9, 18, 36, 72). Shared state stays on the main thread and reaches workers by RPC | `docs/tools/task.md:148-152` |
| Spawn call | `task { context, tasks: [{ name?, agent?, task, solutionSpace, outputSchema?, isolated?, … }] }`. `context` is required shared background placed in every child's system prompt. Children "start blank": no conversation history | `docs/tools/task.md:35-39, 234` |
| Speculative launch | A child starts as soon as its item's JSON closes while the parent's call is still streaming; a mismatch with the finished call aborts it | `docs/tools/task.md:158` |
| Agent definitions | Markdown with frontmatter: `name`, `description`, `tools`, `spawns` (which agents it may spawn), `model` (a list, may name roles such as `@smol`), `thinking-level`, `output` (schema), `blocking`, `memory: false`, `advisor`, `prewalk`. Found in project, user, plugins, then bundled; first name wins | `docs/task-agent-discovery.md:27-51`, `docs/tools/task.md:163` |
| Bundled agents | `task` (worker, full tools), `sonic` (fast worker), `scout` (read-only research on `@smol`, structured result), `reviewer` (read-only, `@slow`, may spawn `scout`, verdict schema), `security-reviewer` | `PCA/prompts/agents/reviewer.md:1-22`, `scout.md:1-8` |
| Result | The child must finish with the hidden `yield` tool: `{ data }` or `{ error }`, optionally incremental sections. Up to 3 reminders, the last with forced tool choice. Validated against the schema; `permissive` accepts an invalid payload with a warning after retries, `strict` fails | `docs/tools/task.md:133`, `PCA/prompts/tools/yield.md:10-15`, `PCA/task/executor.ts:2936` |
| Delivery | With `async.enabled`, `task` returns ids at once and each result is injected into the parent later as an async-result message; `wait` blocks for the next one. Output up to 11.5k characters arrives whole, longer output as a 5k preview plus `agent://<id>` | `docs/tools/task.md:84-90, 205` |
| Lifecycle | A finished agent stays `idle` with its session live; after 7 minutes it is `parked` (session disposed, transcript kept). A message or the Hub revives it from the transcript. Killed agents leave a tombstone and can also be revived | `docs/tools/task.md:135-140, 197` |
| Limits | Depth 1 by default (subagents cannot spawn), 32 concurrent, a soft budget of 200 requests (wrap-up notice, forced stop at 1.5 times), optional wall clock | `docs/tools/task.md:195-204` |

### Messages

Called "IRC" in the code. One process-wide bus (`PCA/irc/bus.ts:1-9`).

```ts
interface IrcMessage { id; from; fromLabel?; to; body: string; ts; replyTo?;
                       wakeRelay?: boolean; broadcast?: boolean; progress?: boolean }
interface IrcDeliveryReceipt { to; outcome: "injected" | "woken" | "revived" | "failed"; error? }
```
(`PCA/irc/irc-types.ts:7-45`)

- **Send** is `write` to `agent://<id>` (body = the content). `agent://all` broadcasts, main agent only. `agent://<id>?progress` marks an interim note (`docs/tools/wait.md:21-22, 34`).
- **Delivery never waits for the recipient to answer.** The receipt says how the message landed: a busy agent gets it as an aside at its next tool-call boundary (`injected`), an idle one gets a real turn (`woken`), a parked or killed one is rebuilt from its transcript first (`revived`) (`PCA/irc/bus.ts:174-186, 283-374`). The recipient sees `<irc>Incoming IRC message from agent X: …` with instructions how to reply (`PCA/prompts/system/irc-incoming.md:1-9`).
- **Who answers what.** A subagent's final result answers its parent. A message from anyone else gets a turn of its own after the result is out, and that turn's output is relayed to the sender (`docs/tools/task.md:232`).
- **`wait`** blocks for a reply while a direct message of the caller is unanswered. A progress note keeps it waiting; a broadcast never counts as the answer; it ends without error when nobody asked can still answer (`docs/tools/wait.md:21-23`). Idle waits return after a window sized to stay inside the prompt-cache lifetime (4 minutes for a 5-minute cache) (`docs/tools/wait.md:20`).
- **Guards against loops.** Relays and broadcast legs never draw an automatic reply, "or two idle peers ping-pong forever" (`PCA/irc/irc-types.ts:19-31`). Across processes, one peer may wake another at most 20 times per 10 minutes until that instance's user types (`PCA/irc/mesh-link.ts:31-40, 340`).
- **Siblings** get a roster of peers in their system prompt and one rule: "Overlapping files? Give each file one owner via `write agent://<id>`; siblings message only to unblock, never to announce edits" (`PCA/prompts/tools/task-coordination-advisory.md:1`).
- **Not durable.** The bus is in memory; the mailbox holds at most 100 messages per agent and only for failed live hand-offs (`PCA/irc/bus.ts:59, 180-184`).

### Between omp processes

Default on (`task.crossInstance`, `PCA/task/settings.ts:513-524`). Every interactive or RPC omp process attaches one tunnel to the daemon's single "room" and publishes `MeshState { project, sessionFile, sessionId?, cwd?, status, lastActivity?, agents: [{ id, status, sessionFile }], title? }` (`PCA/irc/mesh-protocol.ts:32-50`). Another process is addressed by pid: `agent://<pid>` is its main agent, `agent://<pid>/<id>` a subagent (`PCA/irc/mesh-protocol.ts:8-9`). The room forwards `send` and returns the recipient's receipt; it stores nothing, so a send to an absent process fails at once (`PCA/daemon/modules/agents.ts:1-8`). Peers can also read each other's saved outputs, because the published session file locates the artifact folder. This is one machine only.

### Can they send each other files?

Not as attachments: a message body is a string. They hand over **references**, and four kinds exist.

| Reference | What it is | Source |
|---|---|---|
| `local://<name>` | A scratch folder per root session, `<session-dir>/local/`, shared by the parent and the whole subagent tree (one `ArtifactManager`). The `task` prompt says: "large payloads via local://<path>, NEVER inline". Tool-output spills live there too | `docs/blob-artifact-architecture.md:44, 50`, `PCA/prompts/tools/task.md:42` |
| `agent://<id>` | The agent's saved final output `<id>.md`, plus `<id>.json` when structured. `agent://<id>/findings/0/path` extracts a field. Before the output exists it returns status and the sections yielded so far | `docs/tools/task.md:105-107`, `PCA/internal-urls/agent-protocol.ts:9-19` |
| `history://<id>` | A concise transcript of a live or parked agent | `docs/tools/task.md:108` |
| the working tree | Unless isolated, all agents edit the same checkout. An isolated agent's changes come back as `<id>.patch` (or a branch `omp/task/<id>` that is cherry-picked), nested repositories as separate patches | `docs/tools/task.md:109, 161, 236-237` |

### Isolation, review, people

- **Isolated workspaces.** `isolated: true` gives the child a copy-on-write view of the repository through `omp-iso` (`crates/iso/src/lib.rs:1-21`), baseline capped at 1 GiB of uncommitted content. Merge is `patch` or `branch`; `apply: false` keeps the captured change without applying. A failed capture keeps the workspace for recovery (`docs/tools/task.md:159-161, 196`). Separately, `omp worktree add` clones a checkout copy-on-write **including ignored files** such as `node_modules`, and also `.env` and local credentials (`docs/cli-reference.md:406-412`).
- **Reviewer independence.** `memory: false` cuts an agent off from the memory bank "so a reviewer does not recall the implementer's notes" (`docs/task-agent-discovery.md:42`).
- **Advisor.** A second model on its own context reads each transcript delta of the primary and calls `advise(note, severity)`. `nit` is batched as an aside at the next turn boundary; `concern` and `blocker` steer, and can restart a turn that ended. A guard drops empty phrases ("lgtm"), repeats at the same severity, and more than 4 non-blocker notes per review; after a delivered concern the next 3 turns are immune to further concerns (`docs/advisor-watchdog.md:3-5, 119, 151-157, 183, 189-194`). A `WATCHDOG.yml` lists several named advisors.
- **Agent Hub** (`Alt+A`): roster with status, model, current tool, cost, requests, context fill, unread messages, tree view; opening an agent hands it the transcript, status line and editor, so typing steers that agent; revive and kill (`docs/agent-hub.md:26-31, 73-80`).
- **Collab** is for people, not agents: `/collab` shares the live session through a relay with frames sealed by a key in the link (section 7).

What does not exist: teams, a task board, roles above "main and sub", workflows as files (only prompt contracts and `eval` scripts), durable mail, agents on other machines.

## 4. Performance ideas

No benchmark results are stated anywhere in the docs read; the tree has harnesses (`crates/xfs/examples/bench.rs`, `crates/shell/benches/`) but no numbers. The rule for moving code to Rust is written down: port only a measured hot path, keep the boundary data-oriented, and "a native export that exists but is slower or behaviorally different is not a successful port" (`docs/porting-to-natives.md:7-9`).

| Idea | Detail | Source |
|---|---|---|
| No fork-exec for common commands | The shell and about 90 utilities run in-process; subshells and pipelines are green threads whose state forks in O(1) through persistent maps | `README.md:219`, `docs/natives-shell-pty-process.md:70, 97` |
| Directory listing cache | Process-wide, per directory, valid while (device, inode, mtime, ctime) are unchanged; no TTL and no invalidation API. A listing younger than 50 ms is never cached (git's "racily clean" rule). 64 shards, about 64 MiB. Only on filesystems with stable stamps; never on network or FUSE mounts | `docs/fs-scan-cache-architecture.md:7-9, 25-29, 36, 42` |
| Walker | Fixed pool of long-lived workers (8 on Linux), `openat` relative to the parent handle, bulk `getdents64` plus `statx`. Without a match budget each worker lists and scans its own files; with one, a serial cursor feeds an ordered pool so the first page is deterministic and the walk stops when the budget is met | `docs/fs-scan-cache-architecture.md:46-54`, `docs/natives-text-search-pipeline.md:95-96` |
| Backpressure end to end | Search batches go through a channel of 4 batches to the consumer; shell output through a queue of 64 chunks that the reader awaits | `docs/natives-text-search-pipeline.md:105`, `docs/natives-shell-pty-process.md:131` |
| Text in Rust | ANSI-aware width, wrap, truncate, slice; syntect highlighting with a streaming state; token counting with embedded vocabularies for 14 model families | `docs/natives-text-search-pipeline.md:221-228, 241-248, 259-263` |
| TUI | Settled transcript blocks are appended to terminal scrollback once and never repainted; only the live viewport is diffed, under synchronized output. The application marks a block final; the renderer never guesses | `docs/tui-core-renderer.md:19-32` |
| Cancellation | Every native call takes a token built from a timeout and an abort signal; dropping a future stops the walk | `docs/porting-to-natives.md:45`, `docs/fs-scan-cache-architecture.md:46` |
| Startup | No threads created while the addon loads; runtimes installed after; lazy entry points for desktop, clipboard, vcs; MCP discovery waits 250 ms and uses cached tool lists | `docs/natives-architecture.md:37, 80`, `docs/mcp-runtime-lifecycle.md:10` |
| Shared helpers | Language servers, MCP servers and local model workers are started once per user in the daemon and shared by every session | `PCA/daemon/modules/lsp.ts:1-12`, `mcp.ts:1-9`, `infer.ts:1-8` |
| Build | One x64 binary at the x86-64-v2 floor with AVX2 chosen at run time. Rejected with measurements: sccache, mold, `panic = "abort"` in dev | `docs/natives-architecture.md:60`, `AGENTS.md:286-288` |
| Token economy | Tools as shell commands keep rare schemas out of every request; `read` outlines; `wait` windows inside the cache lifetime; tool-result pruning only where it will not cost a cache rebuild | section 2, `docs/compaction.md:249-272` |

## 5. Models and providers

| Topic | What omp does | Source |
|---|---|---|
| Roles | Chat roles `default`, `smol`, `slow`, `plan`, `commit`, `vision`, `task`, `advisor`, `tiny`, `memory`, `widget`; kind roles `image`, `web`, `speech`, `dictation`, `judge`. Config `modelRoles.<role>` is a list (first available wins), may alias another role (`@slow`), and may carry a level (`:high`). Agent files and settings name roles, never models. Custom roles are allowed | `PCA/config/model-roles.ts:56-91`, `docs/models.md:988-997`, `docs/task-agent-discovery.md:55-78` |
| Subagent model | `task.agentModelOverrides[agent]`, then the agent's frontmatter list, then the parent's model. A per-call model must be on an operator-approved list; project settings can only narrow it | `docs/tools/task.md:64, 125` |
| Wire APIs | 18 chat APIs (incl. Cursor, Kiro, Devin, GitLab Duo, Factory, Apple on-device) and 18 non-chat "runner" APIs (judges, images, speech, embeddings) | `packages/catalog/src/types.ts:9-27, 51-70` |
| Policy as data | No model- or provider-conditional code in TypeScript. A KDL rule tree in strata (identity, model-line truths, host contracts, runtime heuristics, login flows) compiles to a committed `rules.json`; rules of equal rank that overlap are an error, never resolved by file order | `AGENTS.md:184-200`, `packages/catalog/src/compat/rules/README.md:5-11, 311-325` |
| Auth | API keys, OAuth code and device flows (Anthropic, OpenAI Codex, Copilot, Cursor and others), "coding plan" keys. Stored in SQLite `agent.db`, optionally encrypted with a key in the OS keychain | `docs/providers.md:33-47` |
| Several credentials | Start index is a hash of the session id (affinity), else round-robin. A failing credential is blocked for the error's scope (until reset time for a usage limit, only that model for an entitlement denial) and the next is tried | `packages/ai/src/auth/select.ts:159-196`, `packages/ai/src/auth/rotation.ts:560-588` |
| Broker and gateway | `omp auth-broker serve` holds the vault and is the only refresher of OAuth tokens; clients get snapshots without refresh tokens. `omp auth-gateway serve` proxies provider calls so a client never sees any token, with per-client model grants. Transport security is left to the operator ("Tailscale / Wireguard / reverse proxy") | `docs/auth-broker-gateway.md:3-9` |
| Usage | Per-message cost from catalog prices; subscription quota readers for 27 providers behind `omp usage`; `session.warnCost` and `session.maxCost`; `omp stats` builds a local dashboard from session files | `docs/models.md:628-642`, `docs/settings.md:1247-1255`, `packages/stats/README.md:7-24` |
| Thinking | `minimal … max`, plus `auto`: a cheap judge model picks the level per prompt; for a subagent the judge sees only the delegator's `solutionSpace` line, not the task text | `PCA/auto-thinking/classifier.ts:1-15`, `docs/tools/task.md:51` |
| Retry | 429, 5xx, overload, network; 10 tries, 500 ms base, capped; never after replay-unsafe output. Context overflow is not a retry: it goes to compaction | `docs/non-compaction-retry-policy.md:18-28, 52-65, 86` |
| Fallback | `retry.fallbackChains` keyed by role, exact model or `provider/*`; a switch lasts the rest of the turn; `fallbackRevertPolicy: cooldown-expiry` restores the primary when its block ends; `fallbackOn: any | usage-limit | except-usage-limit` | `docs/settings.md:662-722` |
| Shared limits | Per-provider in-flight limits shared by every omp process through the daemon | `PCA/daemon/modules/provider-slots.ts:1-20` |
| Local models | Ollama, LM Studio, llama.cpp discovery; tiny on-device models for titles, memory extraction and judging, one warm worker per machine. Measured on an M4 Max: titles in 15 to 60 ms after warm-up | `docs/local-models.md:81-84` |

## 6. Sessions, context, memory, rules, extensions

- **Sessions** are still JSONL trees. New entry types include `session_init` (enough to rebuild a subagent cold), `ttsr_injection`, `mode_change`, `credential_pin`, `reset_boundary` (`docs/session.md:127-144`). Images and large payloads go to a content-addressed blob store `~/.omp/agent/blobs/<sha256>`; each session has a sibling artifact folder (`docs/blob-artifact-architecture.md:21-50`). `/share` uploads an encrypted, redacted copy with the key in the link fragment.
- **Compaction is a chain**, tried in order `remote, snapcompact, handoff, shake, soft` (`docs/compaction.md:542`): the provider's own compaction; history printed onto PNG frames for vision models (no model call); a hand-off document written by a side request that reuses the live cache prefix (`docs/handoff-generation-pipeline.md:45-56`); "shake", which replaces large tool results by `local://N.log` references (no model call); the classic summary. A background summary is prepared before the threshold and committed instantly when it is crossed (`docs/compaction.md:543`). Old tool output beyond the newest 40k tokens is pruned, as are reads superseded by later reads.
- **Memory** has four backends: `local` (background extraction into `MEMORY.md` and generated skills), `hindsight` (remote), `mnemopi` (local SQLite with embeddings), `sharpshooter`. Recall is stored as a session entry so the prompt cache stays stable (`docs/memory.md:24-158`, `docs/mnemosyne-memory-backend.md:80-88`).
- **Stream rules ("TTSR").** A rule is a Markdown file with frontmatter: `condition` (regex), `astCondition`, `question` (asked of a judge model after the output), `scope`, `globs`, `agents`, `interruptMode`, `repeatMode` (`docs/rulebook-matching-pipeline.md:34-49`). The regex is matched against the stream as it arrives: assistant text and tool arguments by default. On a match the request is aborted at once, the partial output is discarded, a hidden message with the rule body is injected, and the turn is retried after 50 ms (`docs/ttsr-injection-lifecycle.md:130-158`). Repeat modes: `once`, `after-gap` (10 turns), `always`. Fired rules are recorded as session entries, so a `once` rule stays quiet after compaction. Rules without a condition are either always injected or listed by description and read on demand.
- **Other tools' files.** Project-level `.claude/` (CLAUDE.md, skills, commands, `.mcp.json`), `.codex/`, `opencode.json`, `.agents/` are read; home-directory config of other tools never is (`docs/context-files.md:57-70`). There is **no trust prompt**: `isProjectTrusted()` is "always `true`" (`docs/extensions.md:466`).
- **Hooks and extensions** are in-process TypeScript, as in pi. Added events include `tool_approval_requested`, `before_subagent_spawn`, `session_stop`, `ttsr_triggered`. A plugin marketplace reads `.claude-plugin/marketplace.json` too; the only install check is a shell-metacharacter denylist (`docs/plugin-manager-installer-plumbing.md:233-245`).
- **MCP.** Sessions never start servers; the daemon hosts them and shares them across sessions, stopping a shared server after 5 idle minutes (`docs/mcp-runtime-lifecycle.md:7-14`, `docs/mcp-config.md:125-130`). MCP tools become shell commands under `tools.commands`. omp as an MCP server: not found.

## 7. Remote use

| Topic | Finding | Source |
|---|---|---|
| ssh | No ssh tool. `ssh://host/path` works in read, write, edit, grep. Hosts come from `ssh.json` and `~/.ssh/config`. Runs the system `ssh` with `ControlMaster=auto`, `ControlPersist=3600`, `BatchMode=yes`. Text files up to 1 MiB; an edit patches a local mirror and checks the remote `cksum` before writing back. To run a remote command the model types `ssh host cmd` in `bash` | `PCA/ssh/connection-manager.ts:199-234`, `PCA/ssh/file-transfer.ts:218-242`, `PCA/internal-urls/ssh-protocol.ts:62, 469` |
| Agents on other hosts | Not found. Only files and commands |  |
| RPC mode | JSONL over stdio, one peer per process. A `ready` frame, chunked frames above 1 MiB, output spooled to disk under backpressure. The host can supply its own tools and URL schemes and answers UI requests (approvals arrive as a select); under `--no-ui` approvals fail closed | `docs/rpc.md:3-8, 38-78, 1352-1420, 1488-1545` |
| ACP | `omp acp` serves the Agent Client Protocol for editors: many sessions per process, file I/O and terminals through the editor, permission requests as editor dialogs | `PCA/modes/acp/acp-agent.ts:1047-1571` |
| SDKs | Go, Python and Rust clients with wire types generated from one schema; all spawn `omp --mode rpc`. The Rust client also takes any reader and writer. The TypeScript SDK is in-process | `sdk/rust/omp-rpc/README.md:6-14`, `docs/rpc.md:1837-1875`, `docs/sdk.md:19-31` |
| robomp | GitHub triage bot: a queue and workers that run `omp --mode rpc` in a git worktree per issue. Two containers; only a proxy container holds the GitHub token and has egress; a separate UID per run | `python/robomp/README.md:35-57` |
| Collab | The host is authoritative; guests receive structured session frames (no terminal bytes) and render them natively. AES-256-GCM per frame; the 32-byte key is in the link; a full link adds a 16-byte write token, a view link omits it. The relay sees room ids and ciphertext sizes | `docs/collab.md:111-124, 189-201` |

## 8. Safety

| Topic | Finding | Source |
|---|---|---|
| Approval | Tools are tiered `read`, `write`, `exec`. Modes: `always-ask`, `always-ask-cached`, `write`, and **`yolo` (default)**, which never prompts. Per-tool `allow | deny | prompt`, ordered globs for bash commands, folders that always prompt. The docs say approval is not containment, and `eval` bypasses the bash patterns | `docs/approval-mode.md:22-31, 72-99, 121` |
| Subagents | Forced to `yolo`; "the parent `task` approval is the authorization boundary"; a call that would need a prompt is rejected | `docs/approval-mode.md:217-219` |
| Sandbox | None. `omp-iso` gives a separate workspace, not confinement. The Linux seccomp filter only records which files a command changed and lets every call continue | `crates/iso/src/lib.rs:1-21`, `crates/shell/src/sys/spawn/unix/seccomp.rs:1-14` |
| Network | No restriction found |  |
| Secrets | Redaction is off by default. When on, values of secret-looking environment variables, configured secrets and token patterns are replaced in provider-bound messages by keyed placeholders, which are put back in tool arguments before a tool runs. System prompts are not redacted | `docs/secrets.md:3-31, 87-91` |
| Trust and supply chain | No project trust. Committed MCP definitions that run commands are trusted input. Plugins run in-process without signature checks. Install scripts check a SHA-256 | `docs/extensions.md:466`, `docs/mcp-config.md:270-275`, `README.md:47` |
| Prompt injection | Only prompt text telling the model that some content is untrusted; nothing structural found |  |
| Bounds | bash timeout 300 s default, output caps with spill, 32 concurrent subagents, depth 1, soft request budget, 20 cross-process wakes per 10 minutes | sections 2 and 3 |

## 9. Judged for Seam

Most valuable first. "Plan" cites `plans/areas/NN` by section or package.

| # | Idea | Where in oh-my-pi | What Seam's plan has today | Recommendation |
|---|---|---|---|---|
| 1 | Anchored edits: a content tag per file snapshot, line-addressed patch, refusal to edit unseen lines, proven-only repair of stale tags | `crates/edit`, `docs/tools/edit.md:67-80, 192-200` | 14 "Tools": `edit` by exact replacement; "a patch-format edit tool… if models do better" is Later; 14/A11 measures both | **Adapt.** Put hashline in A11's comparison as the second format. The snapshot and seen-lines store fits the journal (a `read` item already records what was shown). `crates/edit` is Rust and readable as a spec. The README's gains are unverified claims; measure before choosing |
| 2 | Mail semantics: receipt says how a message landed; `progress` versus answer; broadcasts and relays never draw an automatic reply; a per-peer wake budget that resets when a person types | `PCA/irc/irc-types.ts:7-45`, `PCA/irc/bus.ts:245-257`, `PCA/irc/mesh-link.ts:31-40` | 18 "Reports and wake": envelopes, receipts, urgency, wake claims; nothing on progress notes or agents waking each other in a loop | **Adopt the semantics, not the bus.** Add a message kind (`request`, `answer`, `progress`, `broadcast`) to `Envelope` (not `ask`: that name is the question to a person, `14/A12`), make `wait` hold for an answer through progress notes, and give wakes caused by agents a budget per pair. omp's bus is in memory and loses mail; Seam's journal already does that part better |
| 3 | References as the way agents hand over work: an addressable output per agent with field extraction, a transcript address, a scratch space shared by one agent tree | `PCA/internal-urls/agent-protocol.ts:1-19`, `docs/blob-artifact-architecture.md:44-50` | 14 "Context": attachments incl. "another thread's items by reference"; 18 `ArtifactRef`; no single address form that `read` and `search` accept | **Adapt.** One reference scheme for thread, item, final result (with a JSON path), artifact, pane and job, resolved by the broker with the reader's grants. Add a per-team artifact space as the answer to "send a file": a file is put there and mailed as a reference. Across nodes this needs area 20's transfer, which omp never had to solve |
| 4 | Copy-on-write workspaces with patch or branch merge, nested repositories handled, failed captures kept | `crates/iso/src/lib.rs:1-21`, `docs/tools/task.md:159-161, 236-237` | 18/T11: git worktrees, `WorktreeLease` | **Adapt.** Keep git worktrees as the default and add overlay or reflink backends behind `WorkspaceRef`; an overlay mount fits inside the sandbox's mount namespace. Do not copy `worktree.clone`'s default of carrying ignored files: it copies `.env` and credentials into every workspace (`docs/cli-reference.md:406-412`) |
| 5 | Model roles: profiles and agent files name `@smol`, `@slow`, `@review`; a role is a list with a level suffix | `PCA/config/model-roles.ts:56-91`, `docs/task-agent-discovery.md:55-78` | 15 "Scope": registry with "alias resolution"; profiles have `model` (16) | **Adopt.** Roles as user-defined aliases in the registry, each an ordered list. Shipped profiles (18 "Shipped role profiles") then name roles, and one config line retargets a whole team |
| 6 | Fallback chains with revert on cooldown, kept apart from retries and from overflow handling | `docs/settings.md:662-722`, `docs/non-compaction-retry-policy.md:18-28` | 15 "Retries and the scheduler": retries and limits per account; no fallback to another model | **Adopt** in the scheduler: a chain per role, a switch lasts the turn, the primary returns when its block ends. It must ask area 17 for a new reservation, since the fallback has another price |
| 7 | Advisor: a second model reads transcript deltas and files notes by severity; severity decides aside or steer; a guard removes noise and repeats | `docs/advisor-watchdog.md:151-194` | 18: `reviewer` profile, observers with cursors (`spawn --observer`) | **Adapt** as a shipped observer profile. Seam's two queues already are the delivery paths (nit to follow-up, blocker to steer). Take the guard and the "immune turns" rule. An advisor here must not get mutating tools, which omp allows |
| 8 | Stream rules: a regex over the live stream aborts the request, injects the rule and retries; fired rules are session entries | `docs/ttsr-injection-lifecycle.md:130-158`, `docs/rulebook-matching-pipeline.md:34-49` | 14 "The loop": five hook points, none during a stream; 14 "Commit rules" 2: deltas are not committed | **Adapt.** Rules as data inside the loop (not an extension hook: a deadline per delta is too slow). Because a partial answer is never committed, abort and retry leave the journal clean. Record each firing as an item. Rust's `regex` is linear-time already |
| 9 | Structured child results: a terminal tool, schema check, three reminders with forced tool choice last, incremental sections, strict or permissive | `docs/tools/task.md:133`, `PCA/prompts/tools/yield.md:10-15` | 18 "Jobs and workflows": delegate "optionally structured and schema-validated"; 14: a tool result can end the turn | **Adopt** the details: forced tool choice on the last reminder, partial sections readable while the child runs, an invalid payload kept and marked instead of lost |
| 10 | A finished subagent stays addressable: idle, then parked, revived by a message with its context | `docs/tools/task.md:135-140`, `PCA/irc/bus.ts:308-340` | 18: `respawn`, retained history; 14 Tests: idle thread under 1 MB | **Adopt** as the default behaviour of `send` to a finished native subagent. It is cheaper in Seam than in omp, since an idle thread is only journal state. A guest cannot be revived this way; say so per tier |
| 11 | Zero-cost context relief before any summary: replace big tool results by references, drop reads superseded by later reads, only where the cache prefix survives | `docs/compaction.md:219-223, 249-272` | 14 "Context": compaction with parts by origin; shell output already "shown in the transcript by reference" | **Adopt** as the first compaction step. Seam already stores output outside the transcript, so this is a view change with no model call and no origin-class risk |
| 12 | Git guard: refuse history- and tree-destroying git commands in a checkout other agents share, allow them in a private worktree, keep what is discarded | `docs/natives-shell-pty-process.md:53`, `crates/shell/src/git/guard.rs:59` | 17 "Rules and modes": rules over commands; 18: "protected branch checks" | **Adopt** as shipped broker rules keyed on "is this workspace leased to one agent": destructive git commands are refused in a shared checkout and allowed in a leased one |
| 13 | Soft budget: a wrap-up notice at N requests, a forced stop with partial result at 1.5 N | `docs/tools/task.md:202` | 17 "Budgets", 15: hard refusal at the cap | **Adopt.** A steer "wrap up and report" at a fraction of the cap turns a hard stop into a usable partial result |
| 14 | Named background services with a readiness probe (log pattern or port) and a notify pattern that turns matching lines into messages | `PCA/daemon/daemon-types.ts:10-15, 45-54`, `docs/tools/bash.md:29-33` | 14 `shell`: `background` returns a pane address; `pane wait` for a pattern | **Adapt.** Add `ready` and `notify` to background shell calls; the multiplexer already sees the bytes. Unit policy (`leases | persist`, idle grace, cap, restart) is a good shape for the node's own helper processes (MCP servers, extensions) |
| 15 | Rare tools as shell commands with `--help` from the schema, kept out of every request | `PCA/tools/tool-commands.ts:1-22` | 14 "Tools": `deferred` exposure; 18 parity row `call TOOL` | **Adapt, with care.** omp can do it because its shell is in-process. Seam's shell is a sandboxed process, so the command must be a `seam call` that reaches the node on a per-thread credential and passes the broker as that thread. Worth it only if deferred schemas prove costly in A11 |
| 16 | Credentials held by one host and used by others without handing over keys (broker, gateway) | `docs/auth-broker-gateway.md:3-9` | 15 "Credentials": handles, never keys; "cross-node scheduling" is Later | **Adapt at M5.** A node that holds the keys can run requests for other nodes of the mesh. Seam has the authenticated transport omp leaves to the operator. Decision O7 (API keys only) stands; the OAuth half is not needed |
| 17 | Several keys per provider with session affinity and scoped blocks | `packages/ai/src/auth/select.ts:159-196`, `rotation.ts:560-588` | 15: one credential per account in the scheduler | **Adapt later.** Affinity matters for prompt caches (a thread should stay on one key). Low priority with one owner |
| 18 | Model and provider quirks only as data, overlaps an error | `AGENTS.md:184-200`, `packages/catalog/src/compat/rules/README.md:311-325` | 15 "Wire families are code; providers are data", `Quirks` | **Already planned.** Take two rules: an ambiguous overlap fails the build, and tests assert the rule, not the generated catalog |
| 19 | Reviewer independence: a reviewer gets no memory of the implementer and no author hint | `docs/task-agent-discovery.md:42` | 18 `reviewer` scenario: "without an author hint" | **Adopt** as a profile property (what a reviewer may read of the author's thread) when memory arrives; the scenario already tests the spirit |
| 20 | Roster rows worth copying: current tool, requests, cost, context fill, stage; focusing an agent hands over the composer | `docs/agent-hub.md:26-31, 73-80`, `docs/tools/wait.md:28` | 26 overview, 18 `/agents`, 23 usage view | **Adopt** the row content. Seam's panes and views go further than the Hub |
| 21 | `wait` windows sized to the prompt-cache lifetime; cache warming only when it pays | `docs/tools/wait.md:20`, `docs/settings.md:1212` | 15 "Scope": cache warming is Later | **Adapt later.** Seam wakes on events, not timers, so only the warming half applies, and only once 15 has measured cache reads |
| 22 | Reversible secret placeholders in what the model sees | `docs/secrets.md:22-31` | 17 "Trust and secrets": node-held secrets never reach agents; nothing for secrets met in files or output | **Adapt later**, in the broker: redact in outbound requests, restore in tool arguments. It complements, not replaces, the sandbox |
| 23 | A delegator states how open the problem is (`solutionSpace`); effort follows from that | `docs/tools/task.md:51` | 18: spawn takes a profile with a level | **Adapt lightly.** An optional effort hint on spawn. Skip the judge model: it is a second request before every first request |
| 24 | Director mode: a lead with read-only tools that only directs workers | `docs/vibe-mode.md:3` | 14 Never: "a mode per role in code"; 18 `--lead-mode` | **Skip as a mode.** It is a profile in Seam: a lead whose tool list is `read`, `todo` and the team tools |
| 25 | Own bash engine and in-process coreutils | `crates/shell`, `crates/builtins` (646k lines) | 14 `shell`: a real process per call in a pane, exit status and output from the node | **Skip.** It contradicts the pane design and the sandbox (every command a confined process), and it is 646k lines to own. Its real gain, Windows without WSL, belongs to area 24 and can be revisited there |
| 26 | Printing old context onto images | `docs/compaction.md:227-237` | nothing | **Skip.** Needs a vision model, differs per provider, and mixes origin classes in one opaque block, which 14 "Context" forbids |
| 27 | Relay sharing with a key in the link | `docs/collab.md:111-124` | 13, 22, 20: several clients attach to one thread natively | **Skip.** Seam's own clients and mesh cover it. Keep one detail for a future guest viewer: a view link and a write token are different secrets |
| 28 | Memory backends | `docs/memory.md` | 14 Later: "automatic long-term memory across threads" | **Skip for version 1.** When it comes, store recall as an item (omp does) so it never moves the cache prefix |

## 10. Weak spots, seen from Seam

- **Safety by default is absent**: `yolo`, no sandbox, no trust, subagents unprompted, plugins in-process (section 8). Every collaboration feature above assumes agents of one user in one trust domain.
- **Nothing is durable between agents.** Mail lives in memory; the cross-process room "holds no mailbox"; a daemon restart or a closed terminal loses agents in flight. `--restore` re-runs unfinished subagent steps from session entries, which is recovery by replay, not by commit.
- **One machine.** The daemon listens locally; peers are addressed by pid. There is no notion of another host except `ssh://` paths.
- **Flat organisation.** Depth 1 by default, no board, no leads of leads, no workflows as data. Coordination rules are sentences in prompts.
- **Size and settings.** About 2 million lines; `docs/settings.md` is 1,403 lines; the agent loop is nine times pi's. Much of the growth is features Seam places in the node or the multiplexer once (background jobs, services, sharing, the hub).
- **Docs and code disagree in places** (tool counts, "LSP on every write", lines of Rust), so claims in the README should be read as marketing.

## Not checked

- Nothing was built or run. No performance claim was measured; the edit benchmark's numbers exist only in the README and a blog post that was not fetched.
- Sections 2 and 5 to 8 rest on scouts' reading; about thirty citations were confirmed by opening the file, the rest were not. Not confirmed in particular: the count of 57 ast-grep languages, the 27 usage readers, the ACP method list, robomp's container layout, the collab frame list.
- `docs/provider-quirks.md` (2,671 lines), `docs/rpc.md` beyond its overview, `docs/extensions.md` beyond a skim, `docs/models.md` beyond the roles and fallback parts.
- The Rust sources themselves beyond headers: `crates/shell` (the bash engine), `crates/edit` recovery logic, `crates/iso` backends, `crates/xfs` walker. The descriptions above are from the docs and module comments.
- `PCA/daemon/units.ts` and `server.ts` (2,762 and 592 lines): how the daemon authenticates clients, re-executes itself on upgrade and re-adopts processes.
- `PCA/thread/` (subagent worker threads and their RPC), `PCA/task/isolation-runner.ts` and `worktree.ts` (merge and recovery code), `PCA/task/workpool.ts`, `PCA/commit/` (the agentic commit splitter), `PCA/autoresearch/`, `PCA/goals/`, `PCA/skillshare/` (a skill registry client), `PCA/blob-broker/` (image hosting for providers), `ovnfs` (an external copy-on-write checkout daemon omp can use).
- `packages/tui` internals and the Tern Surface Protocol beyond one section; `packages/metaharness`; `packages/mnemopi`.
- Licences of the crates (the workspace says MIT, `Cargo.toml:33`; `crates/builtins` and `crates/shell` carry third-party notices) were not reviewed against Seam's dependency policy.
- The upstream relationship: which pi version omp forked from and how far the two have diverged was not established.
