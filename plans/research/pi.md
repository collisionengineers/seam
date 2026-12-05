# pi (`references/pi`) — research note

TypeScript monorepo, npm workspaces (`package.json` workspaces: `packages/*`, `apps/*`). Not one product: a **library stack** (`agent`, `ai`, `tui`, `schema`…) plus one CLI product (`coding-agent`) plus two big experimental apps (`p2`, `p4`) built on a third platform (`chord`/`durable`). All claims below carry paths; sizes are non-test source lines counted with `find -name '*.ts' -not -name '*.test.ts' | xargs wc -l`.

## 1. What it is — the parts and how they talk

Layering (from each package's `package.json` dependencies):

```
schema ─┬─→ ai ─→ agent ──────────────→ coding-agent (the `pi` CLI)
telemetry ─┘   ↑                          │  uses: tui, codemode, mcp
               └── chord ─→ durable ─→ env (remote exec, has its own Rust daemon)
apps: p2 (deprecated UI) / p4 (server+workers) built on chord+durable+coding-agent libs
```

- Processes: `pi` CLI runs one Node process per session; the TUI, agent loop, tools and extensions all live in that process (docs/how-pi-works.md "Extensions execute inside that process").
- Out of process: MCP servers (spawned stdio / HTTP), bash tools (child procs, `src/core/exec.ts`), subagents (separate `pi` processes, example extension only), codemode scripts (worker thread per execution, `packages/codemode`).
- Files on disk: everything under `~/.pi/agent/` — `settings.json`, `models.json`, `auth.json`, `mcp.json`, `trust.json`, `extensions/`, `skills/`, `prompts/`, `themes/`, `tools/`, `bin/`, `sessions/` (`src/config.ts:626-686`, verified against the live `~/.pi/agent` on this machine). Sessions are JSONL files in per-cwd dirs (`--home-pguser--/…jsonl`).
- p4 runs a different topology: a background server (supervised, unix socket) that forks one worker per session; clients (web page, native shells) talk to the server over sockets/HTTP (`apps/p4/README.md`).

## 2. The map

| Component | Path | Size (src lines) | What it does | Depends on |
|---|---|---|---|---|
| schema | `packages/schema` | 4.9k | JSON Schema builders + compile-once validation, no `eval`, 8.5KB gz | — |
| telemetry | `packages/telemetry` | 1.6k | Vendor-neutral span/counter contracts, explicit contexts, NOOP default, no globals | — |
| ai | `packages/ai` | 34.6k | Unified LLM API: models, providers, streaming, auth/OAuth, cost, images, classifiers | schema, telemetry, vendor SDKs (openai, anthropic, google, aws) |
| agent | `packages/agent` | 2.5k | The agent loop: state, tool exec, events, queues | ai |
| tui | `packages/tui` | 20.4k | Terminal UI framework, differential rendering, editor, components; per-OS napi native modules | (marked, get-east-asian-width) |
| codemode | `packages/codemode` | 3.1k | QuickJS(WASM) sandbox running model-written JS that can only call injected tools | quickjs-wasi |
| mcp | `packages/mcp` | 5.8k | Minimal MCP client, own JSON-RPC; stdio + Streamable HTTP + in-memory transports | — |
| coding-agent | `packages/coding-agent` | 96.3k | The `pi` CLI: tools, sessions, settings, extensions, skills, themes, 4 modes, SDK, RPC | agent, ai, tui, codemode, mcp, schema (+ chalk, diff, yaml, jiti…) |
| chord | `packages/chord` | 86k | Object platform: hosts/objects/references, documents+transactions, jobs, links, plugin hot-reload, sqlite store, web+tui surfaces, react bindings | schema, telemetry |
| durable | `packages/durable` | 36.6k | Durable agent harness: persist-before-show, resume, signals, task graph, subagents | chord, ai, codemode |
| env | `packages/env` | 2.7k TS + **11.2k Rust** (`daemon/`) | Remote execution env over SSH; `pi-env` Rust daemon speaks framed stdio protocol | chord, durable |
| evals | `packages/evals` | 2.6k | Behavioral evals (vitest-evals, docker isolation, docs-lift) | — |
| app p2 | `apps/p2` | ~145k | Self-hosted web UI over chord plugins. **Deprecated prototype** ("will be gone soon") | everything |
| app p4 | `apps/p4` | ~178k | "One Pi per person": background server, session workers, `p4` command, web page | everything |
| shells | `apps/p2-mac` (Swift), `apps/p4-mac`, `apps/p4-windows` (C#/WinUI3+WebView2) | small | Native menu-bar/window shells embedding the web UI, sign-in via owner links | — |

ai's internal split: `src/api/*` (wire protocols per API family: `anthropic-messages.ts`, `openai-responses.ts`, `openai-completions.ts`, `google-generative-ai.ts`, `bedrock-converse-stream.ts`, `mistral-conversations.ts`, …, `.lazy.ts` variants for load-on-demand), `src/providers/*` (~70 provider+`.models.ts` catalog pairs: anthropic, openai, openai-codex, google, google-vertex, azure, bedrock, github-copilot, openrouter, cloudflare-workers-ai, groq, deepseek, xai, moonshotai, zai, minimax, together, fireworks, cerebras, hermes/ling/qwen/xiaomi "token-plan" variants, faux for tests), `src/auth/*` (OAuth flows, credential store, resolution), `src/models.ts` (`createModels`/`Models` registry, `calculateCost` at models.ts:1289, `getSupportedThinkingLevels`:1318), `src/models.generated.ts` (generated static catalog), `src/images.ts` + `image-models.ts` (image gen/classifier APIs).

## 3. What we must keep (smallest useful core first)

- **The agent loop's contract** (`packages/agent/src/types.ts`): `AgentState` (systemPrompt, model, thinkingLevel, tools, messages, isStreaming, streamingMessage, pendingToolCalls), `AgentMessage = Message | custom (declaration-merging extensible)`, `AgentTool {execute(toolCallId, params, signal, onUpdate) → AgentToolResult{content, details, structuredContent, isError, terminate}}`, and the 10 event types (agent_start/end, turn_start/end, message_start/update/end, tool_execution_start/update/end).
- **Queues**: steering (inject after current assistant turn finishes its tools) vs follow-up (inject only when the agent would stop), each drainable "all" or "one-at-a-time" (`types.ts` QueueMode, `agent.ts:308-346`). Abort returns queued input to the editor (docs/how-pi-works.md).
- **Tool-batch execution modes**: sequential vs parallel (preflight in order, execute concurrently, `tool_execution_end` in completion order but persisted toolResult messages in assistant source order) with per-tool `executionMode` override; one sequential tool in a batch serializes the batch (`packages/agent/src/agent-loop.ts:540/592`, agent README).
- **Hooks at every joint**: `beforeToolCall` (block + reason), `afterToolCall` (field-wise override of result), `finishTurn` (`{action:"continue"|"end"}`), `prepareRequest` (swap context/model/thinking before every request), `prepareNextTurn`, `transformContext`, `convertToLlm`, `getApiKey` (dynamic OAuth refresh) — all in `types.ts`.
- **Batches can early-terminate**: `terminate: true` on every finalized result in a batch ends the run without another LLM call (`agent-loop.ts:690`).
- **Tool-change announcement**: when active tools differ from what's declared in the transcript's system message, a system message announcing adds/removals is injected (`agent-loop.ts:342 declareToolChanges`).
- **Sessions as append-only JSONL trees** (`coding-agent/src/core/session-manager.ts`): every entry has `id`/`parentId` (v3, `CURRENT_SESSION_VERSION`); the leaf defines the active branch; `branch()` reparents the leaf to an older entry to fork in place; fork/clone copy history to a new file; entries typed: session header, message, model_change, thinking_level_change, usage, compaction, branch_summary, custom, label, session_info, custom_message, context_edit. Context is rebuilt by tree traversal (`buildSessionProjection`:546).
- **Compaction + branch summarization** (`src/core/compaction/compaction.ts`, 1.1k lines): auto-trigger `contextTokens > contextWindow − reserveTokens` (default 16k), checked between turns and before prompts; compact-and-retry recovery on provider overflow / `stopReason:"length"`; summaries are persisted entries, originals stay; branch summarization on `/tree` navigation; prompt-cache writes disabled for one-off summary requests (docs/compaction.md).
- **System prompt as replaceable sections**: `buildSystemPromptSections` → preamble + XML-tagged named sections; stored as `SystemMessage.sections` in the transcript; `diffSystemPromptSections` patches only what changed (src/core/system-prompt.ts:127-216). Changing prompt = append a system message, never re-send everything.
- **Context-file discovery**: `AGENTS.override.md`, `AGENTS.md`, `CLAUDE.md` per directory up the tree (`src/core/resource-loader.ts:215`).
- **The unified model surface**: one `streamSimple`/`stream`/`complete` API over all providers, thinking levels `off|minimal|low|medium|high|xhigh|max` clamped per model, usage+cost accounting per message and per turn, stopReason taxonomy incl. `aborted`, streaming tool-call args via partial JSON.
- **Auth resolution order**: env keys (`env-api-keys.ts`) → credential store (`auth.json`) → per-provider OAuth (github-copilot, qwen, openai-codex, etc., `src/auth/oauth/`), with `getApiKey` re-resolved each request for short-lived tokens.
- **The extension point surface** (coding-agent `src/core/extensions/types.ts`, `ExtensionAPI` at :1647): register tools/commands/shortcuts/flags/message-renderers/entry-renderers/tool-renderers/providers/MCP servers/virtual models; subscribe to ~40 typed events (session lifecycle, context, provider request/headers/response/stream, agent/turn/message/tool, model_select, input, user_bash, project_trust); `ui` context (select/confirm/input/notify/widgets aboveEditor/belowEditor, custom editor factory, working indicators, terminal input interception); `exec`, `sendMessage`, `sendUserMessage`, `appendEntry`, active-tool management.
- **Skills**: `SKILL.md` frontmatter (name ≤64 chars, description ≤1024, `disable-model-invocation`), discovered globally + project + nested, .gitignore-aware (`src/core/skills.ts`); full instructions loaded on demand (how-pi-works.md).
- **Prompt templates**: markdown files with frontmatter (name/description/argumentHint), expanded before they become user messages, bash-style arg parsing (`src/core/prompt-templates.ts`).
- **Four modes over one AgentSession** (`src/modes/`): interactive (TUI), print (`runPrintMode`), json (JSONL event stream), rpc (JSONL command/response/event protocol, `rpc-types.ts`), plus SDK (`createAgentSession`, `src/core/sdk.ts:191` → `AgentSession` class, 4.6k lines, the full facade).
- **TUI mechanics**: differential rendering, CSI 2026 synchronized output, main-screen vs alt-screen renderers behind one `TUI` interface, application-owned scrollback in alt screen, bracketed paste with markers for large pastes, mouse regions, inline images (Kitty/iTerm2 protocols) (`packages/tui/README.md`, `src/tui-main-screen.ts:271`).
- **Project trust**: first-touch decision before loading project settings/resources; declining skips `.pi/*` resources; explicit list of protected paths (docs/security.md).

## 4. What we can drop

- All of `chord` (86k) and `durable` (36.6k) for v1: a distributed object platform with hot plugin reload, principals, Cloudflare Workers targets, web surfaces, react bindings, sync outboxes — far beyond our needs; keep only their *ideas* (jobs, task graph, persist-before-show).
- `apps/p2` entirely (self-declared prototype, being removed) and the native shell apps (Swift/WinUI) — our desktop app plan differs.
- Multi-provider breadth: ~70 provider files, Bedrock/Vertex/cloudflare/token-plan variants, images + classifier APIs, browser usage, bun paths. Keep the *shape* (provider trait + catalog + auth resolution), implement 2-3 providers.
- `evals`, `export-html`, `bug-report*`, `session-share`, `voice-server` (p2), mermaid/highlight extras, `lovely-mermaid`, `photon` image deps.
- `jiti`/TS-extension loading (needs a loader because TS) — Rust will have a different extension story (see Open questions).
- npm package manager (`package-manager-cli.ts`, pi-packages npm/git distribution) in the form given; we need our own distribution story anyway.
- Legacy: session v1/v2 migration (`migrateSessionEntries`), `legacy-api-aliases.ts`, `bun-oauth.ts`, `pi-test.*` wrappers.

## 5. Ideas worth taking

1. **The loop is tiny; the product is hooks.** `packages/agent` is 2.5k lines; `coding-agent` is 96k. Everything that makes pi pi is (a) the event/hook contract and (b) what hangs off it. A Rust core of similar size with the same hook joints (`beforeToolCall`, `afterToolCall`, `finishTurn`, `prepareRequest`, `prepareNextTurn`, `transformContext`) buys the same customizability.
2. **Sessions as trees, not lists.** Append-only JSONL with id/parentId makes fork/branch/undo/retry nearly free and crash-safe; compaction and branch summaries are just more entry types, never deletions (session-manager.ts:989-1615).
3. **System prompt as diffable sections** carried in system *messages* inside the transcript: mid-session prompt/tool changes reach the model without rewriting history, and extensions can patch one section (system-prompt.ts:216).
4. **Steering vs follow-up as two explicit queues** with drain modes — exactly the lead/worker interaction primitive we need, already proven here.
5. **Tool exposure taxonomy**: `direct | model-only | codemode | deferred | hidden`, annotations (readOnly/destructive/idempotent/openWorld), namespaces, loadouts with `prepareLoadout` deltas (`extensions/types.ts:543-674`) — a clean model for permission-ish and UI-ish tool control without a permission system.
6. **Codemode**: nested tool calls happen inside a sandbox script; the LLM sees only the final output — big context savings, and a natural fit for swarm-style orchestration later.
7. **One AgentSession, four faces** (interactive/print/json/rpc) + in-process SDK: every integration (IDE, desktop app, our future server) can reuse the exact same session object; the RPC protocol is 200 lines of types and needs no socket.
8. **`terminate` hints + `finishTurn{action:"end"}`**: tools decide loop continuation — how a subagent/task tool cleanly ends a run.
9. **Faux provider** (ai/src/providers/faux.ts) for deterministic tests; evals run real-model suites in docker with paired arms.
10. **pi-env's Rust daemon** (11.2k lines, already Rust, `packages/env/daemon/`): framed stdio protocol over ssh, token sync line, SHA-256-verified deploy, fd-like `listFiles` semantics — a working head start for our ssh/remote-exec layer, readable as a spec (env/docs/protocol.md, semantics.md).
11. **p4's shape** (one server per machine, session workers, socket trust = OS user, supervised restart) is the closest prior art to our "server that owns agents" goal — its README is a requirements doc for us (`apps/p4/README.md`).
12. **TUI as a library with two renderers** (main/alt screen) and app-owned scrolling — our multiplexer panes will need exactly this split.

## 6. Weak spots (for "one of many agents under a lead")

- **No sub-agents in the core**: only a 1.4k-line *example extension* spawning `pi` subprocesses with hand-rolled streaming/abort (examples/extensions/subagent/index.ts). No first-class child sessions, no parent tool-loop integration.
- **No permissions/approvals**: docs/security.md states plainly there is no per-tool approval; tools run with the OS user's powers; project trust only gates resource loading, not tool calls. No permission modes, no allow/deny per tool at exec time (only static allow/denylists at startup, sdk.ts tools/excludeTools).
- **No sandboxing**: deferred entirely to "run it in a container" (docs/containerization.md); nothing in-process.
- **No background work / no server**: a session dies with its terminal. The fix exists only in p4, which requires adopting the whole chord platform (86k lines) and Node.
- **No messaging between agents, no teams, no task board, no workflows, no profiles** — none of tmc's core concepts exist in pi itself.
- **Extensions share one process** with full privileges and one event bus; a bad extension crashes or corrupts everything; no isolation boundary, and loading is TS-specific (jiti).
- **Node process model**: one thread per session, async I/O for tool streaming; CPU-heavy rendering/compaction can jank the TUI; no per-tool resource limits (codemode has a timeout only).
- **Queue semantics are per-agent only**: no cross-agent delivery; `steer` into a busy agent is fine, but there is no mailbox that survives a restart.
- **The `Models` layer is TS-object-heavy**: `createModels`/`MutableModels` with live refresh, generated catalogs, per-provider SDK deps — in Rust we want static data + thin per-API adapters instead (models.generated.ts pattern is the keepable part).

## 7. Open questions

1. Extension language for our Rust harness: pi's breadth (renderers, UI, providers) vs a smaller contract — do we need renderer registration in v1, or only tools/commands/events?
2. Do we adopt the tree-session format verbatim (id/parentId JSONL) so tmc sessions and harness sessions interoperate?
3. Which durable ideas (persist-before-show resume, task graph, gates) belong in the core vs a later plan?
4. Is p4's session-worker-per-session topology (fork per session) right for us, or do we keep N sessions in one server process with cheap task isolation?

## Seen in passing

- `~/.pi/agent/sessions` on this machine confirms the on-disk format live (v3 header + typed entries).
- pi has docs for tmux integration (`docs/tmux.md`) — worth reading by whoever maps our tmux features.
- pi's own contributor rules live in `AGENTS.md` at the repo root.
