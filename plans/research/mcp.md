# MCP as of 2026-12-06: the specification, its extensions, and what Seam must build

Study for the plan set. Builds on [mcp-host-support.md](mcp-host-support.md) and [mcp-in-the-references.md](mcp-in-the-references.md); neither is repeated here.

## 0. Sources and notation

| Tag | Expands to | Checked at |
|---|---|---|
| `[R:page]` | `https://modelcontextprotocol.io/specification/R/page`, where `R` is `24`=2024-11-05, `25a`=2025-03-26, `25b`=2025-06-18, `25c`=2025-11-25, `26`=2026-07-28, `dr`=draft | repo `modelcontextprotocol/modelcontextprotocol` `docs/specification/R/page.mdx`, commit `e1effa0` (2026-12-03) |
| `[schema R]` | `https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/R/schema.ts` | same commit |
| `[SEP n]` | `https://github.com/modelcontextprotocol/modelcontextprotocol/tree/main/seps` (file `n-*.md`) | same commit |
| `[ext]` | `https://modelcontextprotocol.io/extensions/overview` | same commit |
| `[tasks]` | `https://github.com/modelcontextprotocol/ext-tasks/blob/main/specification/2026-07-28/tasks.md` | `cc9aaac` (2026-11-04) |
| `[apps]` | `https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx` | `87bcdc8` (2026-11-25) |
| `[events]` | `https://github.com/modelcontextprotocol/ext-events/blob/main/specification/beta/events/events.mdx` | `c77b843` (2026-11-20) |
| `[skills]` | `https://github.com/modelcontextprotocol/ext-skills/tree/main/specification/beta` | `c040fe2` (2026-11-29) |
| `[card]` | `https://github.com/modelcontextprotocol/ext-server-card` | `28db12c` (2026-11-19) |
| `[xauth]` | `https://github.com/modelcontextprotocol/ext-auth/tree/main/specification` | `f5f610f` (2026-12-04) |
| `[registry]` | `https://modelcontextprotocol.io/registry/about`; API `https://github.com/modelcontextprotocol/registry/tree/main/docs/reference/api` | `0a04a16` (2026-12-01) |
| `[rmcp]` | `https://github.com/modelcontextprotocol/rust-sdk` | `3725772` (2026-12-03), version 3.12.1 |
| `[conf]` | `https://github.com/modelcontextprotocol/conformance` | `96a6f94` (2026-11-10) |
| `[matrix]` | `https://modelcontextprotocol.io/extensions/client-matrix` | spec repo commit above |
| `[CC]` | `https://code.claude.com/docs/en/mcp.md` and `https://raw.githubusercontent.com/anthropics/claude-code/main/CHANGELOG.md` | fetched 2026-12-06 |

**Newest revision: `2026-07-28`, confirmed.** No later dated revision exists; `draft` differs by CIMD moving to draft `-03` and optional `_meta` restored on input-request types `[dr:changelog]`. The next release is targeted at late March 2027, then every March and September (`[SEP 3398]`, status "Accepted"). All the headline claims in the host note hold: stateless, `server/discover`, `input_required`, sampling and roots deprecated, tasks, apps and events as extensions `[26:changelog]` `[ext]`.

**Eras** (spec's words `[26:basic/versioning]`): *legacy* = `initialize` handshake (2025-11-25 and earlier); *modern* = per-request metadata (2026-07-28 on); *dual-era* = both.

## 1. Revisions, negotiation, compatibility

### 1.1 What each revision changed

| Revision | Added | Changed | Removed / deprecated | Source |
|---|---|---|---|---|
| 2024-11-05 | JSON-RPC base; `initialize`; stdio and HTTP+SSE; tools, resources (templates, subscribe), prompts, completion, logging, pagination, ping, progress, cancellation; client roots and sampling | — | — | `[24:basic/lifecycle]` `[24:basic/transports]` `[schema 2024-11-05]` |
| 2025-03-26 | OAuth 2.1 authorization; Streamable HTTP; JSON-RPC batching; tool annotations; audio content; progress `message`; `completions` capability | HTTP+SSE replaced | HTTP+SSE deprecated | `[25a:changelog]` |
| 2025-06-18 | structured tool output (`outputSchema`, `structuredContent`); elicitation (form); resource links; `title`; `_meta` on more types; completion `context`; `MCP-Protocol-Version` header | server is an OAuth *resource* server with RFC 9728 metadata; clients must send RFC 8707 `resource`; lifecycle SHOULD → MUST | **batching removed** | `[25b:changelog]` |
| 2025-11-25 | OIDC discovery; icons; incremental scope via `WWW-Authenticate`; tool-name guidance; titled and multi-select enums, defaults; **URL elicitation**; sampling `tools`/`toolChoice`; Client ID Metadata Documents; **experimental core tasks**; SSE polling (server may disconnect) | input validation errors are tool errors; JSON Schema 2020-12 default; 403 for bad `Origin` | `includeContext` `thisServer`/`allServers` soft-deprecated | `[25c:changelog]` |
| 2026-07-28 | `server/discover` (servers MUST); per-request `_meta`; `subscriptions/listen`; `input_required` multi round-trip (MRTR); required `resultType`; `Mcp-Method`, `Mcp-Name`, `x-mcp-header`; required `ttlMs`+`cacheScope` caching; `extensions` capability; OTel `_meta` keys; RFC 9207 `iss`; error codes `-32020..-32022`; any JSON Schema 2020-12 keyword, `structuredContent` any JSON value | resource-not-found `-32002` → `-32602`; deterministic `tools/list` order (SHOULD); credentials keyed by issuer; tasks moved to an extension and redesigned | **removed:** `initialize`/`initialized`, sessions and `Mcp-Session-Id`, HTTP GET stream, `resources/(un)subscribe`, `ping`, `logging/setLevel`, `roots/list_changed`, `Last-Event-ID` resumability, `tasks/list`, `tasks/result`, `notifications/elicitation/complete`, `elicitationId`, server-initiated JSON-RPC requests. **Deprecated:** roots, sampling, logging, DCR, HTTP+SSE | `[26:changelog]` `[26:deprecated]` |

Deprecation policy: at least 12 months; roots, sampling, logging, DCR are removable in the first revision on or after 2027-07-28. HTTP+SSE is removable "three months after SEP-2596 reaches Final"; the SEP is Final (date it became Final not verified) `[26:deprecated]` `[SEP 2596]`.

### 1.2 Negotiation

| | Legacy (`[25c:basic/lifecycle]`) | Modern (`[26:basic/versioning]`, `[26:basic/index]`, `[26:server/discover]`) |
|---|---|---|
| How | client sends `initialize{protocolVersion, capabilities, clientInfo}`; server answers with the same version or another it supports; client disconnects if unsupported; client sends `notifications/initialized` | every request carries `_meta["io.modelcontextprotocol/protocolVersion"]` and `…/clientCapabilities` (required), `…/clientInfo` (SHOULD), `…/logLevel` (optional) |
| Mismatch | server counter-proposes | `-32022 UnsupportedProtocolVersion` with `data.supported`, `data.requested`; HTTP 400 |
| Missing capability | peer simply does not use it | `-32021 MissingRequiredClientCapability` with `data.requiredCapabilities`; HTTP 400 |
| Server facts | in `InitializeResult` | `server/discover` → `supportedVersions`, `capabilities`, `instructions`, identity in `_meta`; client MAY call it |
| State | per connection or session | **none**: "Servers MUST NOT rely on prior requests over the same connection"; connection ≠ conversation; cross-call state uses explicit handles |
| Malformed | — | missing required `_meta` → `-32602` (HTTP 400) |

### 1.3 Interop with earlier peers

| Topic | Rule | Source |
|---|---|---|
| Dual-era server | `_meta` request → stateless; `initialize` → legacy semantics for that stdio process or HTTP session; may serve both at once on one endpoint | `[26:basic/versioning]` |
| Modern-only server | SHOULD name supported versions in its error to `initialize` (legacy clients cannot fall forward); HTTP GET/DELETE → 405; ignore `Mcp-Session-Id` and `Last-Event-ID` | `[26:basic/versioning]` `[26:basic/transports/streamable-http]` |
| Dual-era client, stdio | probe `server/discover` first. `DiscoverResult` or a recognised modern error → modern. **Any other error or timeout** → `initialize`. MUST NOT key on one error code | `[26:basic/transports/stdio]` |
| Dual-era client, HTTP | send a modern request; on 400 read the body: modern error → stay modern; otherwise `initialize` | `[26:basic/transports/streamable-http]` |
| Old HTTP+SSE server | if POST fails 400/404/405 without a modern error body: GET the URL, expect an `endpoint` SSE event first, then use that transport | same |
| Old HTTP+SSE clients | server keeps hosting the old SSE endpoint and POST endpoint beside the MCP endpoint | same; `[24:basic/transports]` |
| Era cache | per process (stdio) or origin (HTTP); may persist; re-probe on failure | `[26:basic/versioning]` |
| `MCP-Protocol-Version` | 2025-06-18+: client MUST send on HTTP after init; absent → server assumes `2025-03-26`; invalid → 400. 2026: every POST, MUST equal the body's `_meta` value (`HeaderMismatch -32020`) | `[25b:basic/transports]` `[26:basic/transports/streamable-http]` |
| Batching | 2025-03-26: implementations **MUST accept** batches (MAY send). Removed 2025-06-18 | `[25a:basic/index]` `[25b:changelog]` |
| `resultType` | absent = `complete`; unknown value = invalid | `[26:basic/index]` |
| Old error codes | accept `-32002`; `-32042` (URL elicitation required) is 2025-11-25 only | `[26:basic/index]` |
| Sessions (2025-03-26..11-25) | server MAY issue `MCP-Session-Id` at init; client echoes it; 404 → new `initialize`; client SHOULD DELETE | `[25c:basic/transports]` |
| Disconnect | legacy: NOT a cancel (send `notifications/cancelled`). **Modern HTTP: closing the response stream IS the cancel** | `[25c:basic/transports]` `[26:basic/patterns/cancellation]` |

### 1.4 "Support for the earlier protocol": the exact duties

The spec requires none of it ("MAY"); the owner does. Support all five dated revisions.

| Duty | Seam server | Seam client |
|---|---|---|
| Versions | 2026-07-28 stateless; `initialize` for 2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05, answering with the requested one | prefer 2026-07-28; probe and fall back as in 1.3; propose 2025-11-25 and accept any of the four |
| Transports | stdio; Streamable HTTP in both shapes on one `/mcp` (modern POST-only; legacy with `MCP-Session-Id`, GET stream, DELETE, `Last-Event-ID` optional since resumability is MAY); old HTTP+SSE endpoints if 2024-11-05 HTTP hosts matter | stdio; Streamable HTTP both shapes; HTTP+SSE fallback |
| Batching | accept batches on 2025-03-26 connections only | accept batches from 2025-03-26 servers |
| Server → client requests | legacy: real `elicitation/create` (2025-06-18+), `roots/list`, `sampling/createMessage` on the stream; modern: the same payloads inside `InputRequiredResult` | answer both forms with one handler |
| Notifications | legacy: unsolicited `list_changed`, `resources/updated` after `resources/subscribe`; modern: only via `subscriptions/listen` | both |
| Tasks | modern: tasks extension. Legacy 2025-11-25 core tasks (`tasks/result`, `tasks/list`, `execution.taskSupport`) are a **separate wire protocol** | same split |
| URL elicitation | 2025-11-25: `elicitationId`, optional `elicitation/complete`, `-32042`. 2026: neither | same |
| Shape | omit fields the revision lacks (`structuredContent` < 06-18, annotations < 03-26, icons < 11-25); never rely on `resultType` from legacy peers | tolerate absence |
| HTTP+SSE note | `[rmcp]` README: "ships no legacy HTTP+SSE client or server transport". Seam writes it or leaves that cell open | |

## 2. Features

### 2.1 Server features

| Feature | Methods and notifications | Server capability | Per revision | Source (2026 unless said) |
|---|---|---|---|---|
| Tools | `tools/list`, `tools/call`, `notifications/tools/list_changed` | `tools{listChanged?}` | annotations 03-26 (`title`, `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`; untrusted); `outputSchema`/`structuredContent`/resource links 06-18; icons 11-25; 2026: any 2020-12 keyword, any JSON result, `x-mcp-header`, list MUST NOT vary per connection but MAY vary by the request's authorization | `[26:server/tools]` `[schema 2026-07-28]` |
| Tool names | — | — | SHOULD be 1–128 chars of `A-Za-z0-9_-.`, case-sensitive, unique (11-25 on; character list as in the page) | `[26:server/tools]` `[SEP 986]` |
| Errors | `isError` result for execution and input-validation errors; JSON-RPC error for protocol faults | — | validation → `isError` since 11-25 | `[25c:changelog]` |
| Resources | `resources/list`, `/read`, `/templates/list`, `list_changed`, `updated` | `resources{subscribe?, listChanged?}` | legacy `resources/(un)subscribe`; 2026 `subscriptions/listen{resourceSubscriptions}`; content annotations `audience`, `priority`, `lastModified`; MUST NOT return empty `contents` for a missing resource | `[26:server/resources]` |
| Prompts | `prompts/list`, `/get`, `list_changed` | `prompts{listChanged?}` | list MUST NOT vary per connection | `[26:server/prompts]` |
| Completion | `completion/complete` (`ref/prompt`, `ref/resource`); max 100 values | `completions` (from 03-26) | `context` from 06-18 | `[26:server/utilities/completion]` |
| Logging (**deprecated**) | `notifications/message`; legacy `logging/setLevel` | `logging` | 2026: only for requests that set `_meta …/logLevel` | `[26:server/utilities/logging]` |
| Pagination | opaque `cursor`/`nextCursor` on the four list calls | — | server picks page size; an empty page with a cursor is not the end | `[26:server/utilities/pagination]` |
| Caching | `ttlMs`, `cacheScope` `public`/`private` | — | 2026 only; MUST on discover, lists, `resources/read` | `[26:server/utilities/caching]` |
| Subscriptions | `subscriptions/listen` → `acknowledged`, then notifications tagged `…/subscriptionId`; server ends with an empty result; server `notifications/cancelled` only for this | per item above | 2026 only; progress and logs never travel on it | `[26:basic/patterns/subscriptions]` |
| Progress | `_meta.progressToken` → `notifications/progress` (increasing) | none | legacy both directions; 2026 server → client only | `[26:basic/patterns/progress]` |
| Cancellation | `notifications/cancelled` (stdio) or stream close (2026 HTTP) | none | not used for tasks (`tasks/cancel`) | `[26:basic/patterns/cancellation]` `[tasks]` |
| Ping | `ping` | none | legacy only | `[26:changelog]` |
| Icons | `icons[]{src, mimeType?, sizes?, theme?}` on implementation, tool, prompt, resource | — | HTTPS or `data:` only; fetch without credentials; renderers support PNG and JPEG | `[26:basic/index]` |
| Schemas | 2020-12 default; no automatic network `$ref`; bound composition depth/time | — | — | `[26:basic/index]` |

### 2.2 Client features

| Feature | Method | Client capability | Rules | Source |
|---|---|---|---|---|
| Roots (**deprecated**) | `roots/list` (MRTR in 2026) | `roots{}`; legacy `roots{listChanged?}` | `file://` URIs; `list_changed` legacy only | `[26:client/roots]` `[25c:client/roots]` |
| Sampling (**deprecated**) | `sampling/createMessage` | `sampling{tools?, context?}` | `tools` from 11-25; no tool request without the flag | `[26:client/sampling]` |
| Elicitation | `elicitation/create` | `elicitation{form?, url?}`; `{}` = form only | 06-18 form; 11-25 adds url | `[26:client/elicitation]` `[25c:client/elicitation]` |
| Extensions | — | `extensions{id: settings}` | both sides; optional, off by default | `[26:basic/versioning]` `[ext]` |
| Experimental | — | `experimental{…}` | non-standard | `[schema 2026-07-28]` |

### 2.3 Elicitation in detail `[26:client/elicitation]`

| Topic | Rule |
|---|---|
| Form schema | `requestedSchema`: flat object. Properties: string (formats `email`, `uri`, `date`, `date-time`), number/integer, boolean, single-select enum (titled or not), multi-select enum (the only array). No nesting. Defaults SHOULD be pre-filled |
| Answers | `action`: `accept` (form: `content`; url: none), `decline`, `cancel` |
| Secrets | server MUST NOT ask for passwords, API keys, tokens, payment data in form mode; MUST use URL mode |
| URL mode, client | no prefetch; no open without consent; show the full URL; open where client and model cannot inspect; highlight domain; warn on Punycode; show which server asks |
| URL mode, server | no PII or credentials or pre-authentication in the URL; HTTPS; verify the user who opens it is the user who asked (phishing); not for authorizing the MCP client itself; third-party tokens never pass through the client |
| Completion | 2026: `accept` means consent only; the client retries the original request (SHOULD offer manual retry/cancel); server correlates through `requestState` or its own store. 2025-11-25: `elicitationId` + optional `notifications/elicitation/complete`, and `-32042` error listing URL elicitations `[25c:client/elicitation]` |
| Binding | server MUST bind to client and user identity |

**MRTR** `[26:basic/patterns/mrtr]`: `InputRequiredResult{inputRequests?, requestState?}` (at least one). Retry = new id, same params, plus `inputResponses` and the echoed `requestState`. `requestState` is attacker-controlled: integrity-protect (HMAC/AEAD) if it affects anything, include expiry/principal/request binding against replay, enforce one-time use server-side. Only permitted on `prompts/get`, `resources/read`, `tools/call` (the page's supported-request list), and never with input types the client did not declare.

### 2.4 Tasks

| | 2025-11-25 core, experimental `[25c:basic/utilities/tasks]` | `io.modelcontextprotocol/tasks` on 2026-07-28 `[tasks]` `[SEP 2663]` |
|---|---|---|
| Status | core | extension, **Beta, destination Core** `[ext]` |
| Capability | server `tasks{list?, cancel?, requests.tools.call}`; client `tasks{list?, cancel?, requests.{sampling.createMessage, elicitation.create}}`; per tool `execution.taskSupport` = `forbidden`/`optional`/`required` | `extensions["io.modelcontextprotocol/tasks"] = {}` on both sides |
| Who decides | requestor augments the request | **server alone**, per call; never for a client that did not declare it on that request (`-32021` if it cannot serve otherwise) |
| Which requests | `tools/call` to servers; sampling and elicitation to clients | `tools/call` only (more may follow) |
| Create | `CreateTaskResult` | `resultType: "task"`; only after the task is durable (`tasks/get` resolves) |
| Fields | `taskId, status, statusMessage?, createdAt, lastUpdatedAt, ttl, pollInterval?` | `taskId, status, statusMessage?, createdAt, lastUpdatedAt, ttlMs (nullable), pollIntervalMs?` |
| States | `working`, `input_required`, `completed`, `failed`, `cancelled` | same; `completed` carries `result` (even with `isError`); `failed` only for JSON-RPC errors, carries `error` |
| Methods | `tasks/get`, `tasks/result` (blocks), `tasks/list`, `tasks/cancel` | `tasks/get`, `tasks/update{inputResponses}`, `tasks/cancel` (ack only, cooperative, no guarantee) |
| Push | `notifications/tasks/status` | `subscriptions/listen{taskIds}` → `notifications/tasks` (full task). No progress or log notifications for tasks |
| Input | via `tasks/result` stream | `inputRequests` in `tasks/get`; keys unique for the task's life; partial answers allowed |
| HTTP | — | `Mcp-Name` = `taskId` on `tasks/*` |
| Security | — | unguessable ids; authorize every call; no list; input requests get the same trust as direct ones |
| TTL | requested/granted | server MAY fail or purge after it; clients SHOULD persist ids |

### 2.5 MCP Apps `[apps]` (stable 2026-01-26; SEP-1865 Final)

| Topic | Fact |
|---|---|
| Identifier / capability | `io.modelcontextprotocol/ui`; client settings `{mimeTypes: ["text/html;profile=mcp-app"]}` (required) |
| Resource | `ui://…`, that MIME type, HTML5, `text` or `blob`; may be omitted from `resources/list` |
| Link | tool `_meta.ui.resourceUri` (flat `ui/resourceUri` deprecated); `_meta.ui.visibility` ⊆ `model`, `app` (default both). Host MUST hide app-only tools from the model and MUST reject app calls to tools without `app`; no cross-server app-only calls |
| Resource metadata | `_meta.ui`: `csp{connectDomains, resourceDomains, frameDomains, baseUriDomains}`, `permissions{camera, microphone, geolocation, clipboardWrite}`, `domain`, `prefersBorder` |
| Rendering | sandboxed iframe; a web host MUST use a different-origin sandbox proxy (`allow-scripts allow-same-origin`) |
| Channel | JSON-RPC over `postMessage`; the view acts as an MCP client: `ui/initialize` → `ui/notifications/initialized`, `tools/call`, `resources/read`, `notifications/message`, `ping` |
| View → host | `ui/open-link`, `ui/message`, `ui/request-display-mode` (`inline`, `fullscreen`, `pip`), `ui/update-model-context`, `ui/notifications/size-changed` |
| Host → view | `tool-input`, `tool-input-partial`, `tool-result`, `tool-cancelled`, `host-context-changed` (all `ui/notifications/…`), `ui/resource-teardown` |
| Data | `content` for the model, `structuredContent` for the view (not added to model context), `_meta` not for the model |
| Security | default CSP `default-src 'none'; script/style 'self' 'unsafe-inline'; img/media 'self' data:; connect-src 'none'`; MUST NOT allow undeclared domains; log CSP; validate and log view messages; host may gate view tool calls |
| Degradation | tools MUST still return useful `content` |
| SDK | `@modelcontextprotocol/ext-apps` (repo `package.json` 2.1.0). Rust: only a community crate (`rmcp-apps`, listed in the `[rmcp]` README) — quality not verified |
| Next | `specification/draft` (status Draft) adds app-provided tools and a single-iframe option |

### 2.6 Events `[events]` `[SEP 3415]` (Beta, destination not stated; needs 2026-07-28 or later)

| Topic | Fact |
|---|---|
| Capability | `extensions["io.modelcontextprotocol/events"]`, server `{listChanged?}`; client may send `{}`. No `events/*` to a server that has not advertised it |
| Methods | `events/list` (types with `inputSchema`, `payloadSchema`, delivery modes); `events/poll`; `events/stream` (one long request per subscription, server heartbeat MUST); `events/subscribe` / `unsubscribe` (webhook) |
| Occurrence | `{eventId, name, timestamp, data, cursor}`; opaque cursor, `truncated: true` marks a gap; replay optional per type |
| Webhook | `https` only; client supplies the `whsec_` HMAC secret; Standard Webhooks signature headers + `X-MCP-Subscription-Id`; TTL granted as `refreshBefore` (nullable); verification handshake; SSRF checks MUST; authenticated principal MUST; retries with backoff |
| State | the **client** owns the subscription list and cursors |
| Trust | payloads are untrusted data |
| Not covered | the extension says what is delivered, not that any model wakes |

### 2.7 Other extensions, registry, discovery

| Item | Status | Fact | Source |
|---|---|---|---|
| Extension lifecycle | — | Experimental → Beta → Stable (or Core); disabled by default; identifier stable across stages; third parties use their own reverse-domain prefix | `[ext]` `[SEP 3392]` `[SEP 2133]` |
| Skills over MCP `io.modelcontextprotocol/skills` | Beta | Agent Skills as resources (`skill://…/SKILL.md`); `skills/list`, `skills/get`, optional `resources/directory/read` (`directoryRead`); server MUST also declare `resources` | `[skills]` |
| Server cards | listed Beta in `[ext]`; the repo README says Experimental | static JSON at `<url>/server-card`; domain discovery via `/.well-known/ai-catalog.json`; advisory only, never authoritative for security | `[card]` `docs/discovery.md` |
| Registry | **preview** | metadata (`server.json`), reverse-DNS names verified by GitHub or DNS; REST `/v0.1/servers`, `/v0.1/publish`; meant for aggregators (pull about hourly); **no private servers** | `[registry]` |
| Experimental repos | — | interceptors, variants, tool annotations, file uploads, filesystems | `[ext]` |
| Roadmap (updated 2026-11-16) | not spec | server-initiated events; Streamable HTTP over stdio; DPoP; agent identity; tool-result redesign; progressive discovery | `https://modelcontextprotocol.io/development/roadmap` |

### 2.8 Hosts (corrections and additions to the host note)

Sample checked and confirmed: matrix rows `[matrix]`; Claude Code tasks ≥ v2.1.304 on 2026 connections, 25,000-token output default, 4,096-character cuts, channels not registered on 2026 connections, URL elicitation on 2026 `[CC]`; claude.ai: no subscriptions or sampling, 240 s per call, ~150,000 characters, first `authorization_servers` entry only, no `client_credentials` (`https://claude.com/docs/connectors/building.md`, `…/building/authentication.md`). From the references note, against **current public main/dev** (not the study's snapshot): opencode declares `elicitation{form,url}` and `roots` (`anomalyco/opencode` `packages/core/src/mcp/client.ts:437-440`); Codex `initialize` proposes 2025-06-18 and has a 2026 mode (`openai/codex` `codex-rs/codex-mcp/src/rmcp_client.rs:1495`, `rmcp-client/src/protocol_mode.rs:32-42`); pi's latest/stateless constants (`earendil-works/pi` `packages/mcp/src/protocol/types.ts:4-16`). The nine worker tool names match the ones this session's `tmc` server exposes. No claim sampled was wrong.

| Addition | Source |
|---|---|
| Skills column the host note omits: Claude web, Claude Code, VS Code ✓; ChatGPT partial | `[matrix]` |
| Claude Code **starts on a finished MCP task unprompted when idle**; task questions open a dialog (≤ 16 keys per task; answering later needs 2.1.324); `claude -p` gets no tasks; Agent SDK/stream-json need `CLAUDE_AUTO_BACKGROUND_TASKS=1`; subagents wait; a stdio server dies with Claude Code, so its tasks end unless the work lives elsewhere | `[CC]` "MCP tasks" |

## 3. Authorization

HTTP only; optional; stdio takes credentials from the environment `[26:basic/authorization]`.

### 3.1 Evolution

| Revision | Model | Source |
|---|---|---|
| 2025-03-26 | MCP server is (or fronts) the authorization server: metadata at `<origin>/.well-known/oauth-authorization-server`, default `/authorize`, `/token`, `/register`; PKCE required; DCR SHOULD | `[25a:basic/authorization]` |
| 2025-06-18 | resource server separated; RFC 9728 metadata; RFC 8707 `resource` | `[25b:changelog]` |
| 2025-11-25 | OIDC discovery; CIMD recommended; scope challenge and step-up; `WWW-Authenticate` optional with well-known fallback | `[25c:changelog]` |
| 2026-07-28 | `iss` validation; credentials bound to issuer; DCR deprecated, `application_type` required | `[26:changelog]` |

### 3.2 Client (log in to remote servers)

| Must / should | Source |
|---|---|
| Parse `WWW-Authenticate` on 401; RFC 9728: use `resource_metadata`, else `/.well-known/oauth-protected-resource/<path>`, then root | `[26:basic/authorization/authorization-server-discovery]` |
| AS metadata: try RFC 8414 and OIDC well-knowns (path-insertion, then appending, for issuers with a path); `issuer` MUST equal the one used | same |
| Registration order: pre-registered → CIMD (if `client_id_metadata_document_supported`) → DCR (`registration_endpoint`, with `application_type`, `native` for loopback) → ask the user | `[26:basic/authorization/client-registration]` |
| CIMD: host a JSON document at an HTTPS URL with a path; `client_id` = that URL; `client_name`, `redirect_uris`; optional `private_key_jwt` | same |
| Persist credentials per issuer; never reuse across issuers; re-register on change | same |
| PKCE S256; **refuse** if `code_challenge_methods_supported` is absent | `[26:basic/authorization/security-considerations]` |
| `resource=<canonical server URI>` on authorization and token requests, always | `[26:basic/authorization]` |
| Validate `iss` per the table (reject if advertised and absent; exact string compare if present), also on error responses | same |
| Scopes: challenge `scope` first, else `scopes_supported`; on 403 `insufficient_scope` step up with the **union**, bounded retries | same |
| `Authorization: Bearer` on every request, never in the query; redirect URIs loopback or HTTPS; refresh tokens optional (`offline_access` if offered) | same |
| 2025-03-26 servers: fall back to origin metadata, then default endpoints | `[25a:basic/authorization]` |

### 3.3 Server (exposed over HTTP)

| Must / should | Source |
|---|---|
| Serve RFC 9728 metadata with `authorization_servers`; advertise it by header or well-known | `[26:basic/authorization/authorization-server-discovery]` |
| Validate every token, including audience = this server; 401 for invalid; never accept or pass through others' tokens | `[26:basic/authorization]` `[…/security-considerations]` |
| 403 with `error="insufficient_scope", scope, resource_metadata`; all needed scopes in one challenge; no `offline_access` in challenges | `[26:basic/authorization]` |
| Validate `Origin` (403), bind localhost when local | `[26:basic/transports/streamable-http]` |
| Authorization server (external or own): OAuth 2.1, RFC 8414 or OIDC, exact redirect match, PKCE metadata; SHOULD CIMD and `iss` | `[26:basic/authorization]` `[…/security-considerations]` |

claude.ai needs a 401 to start sign-in and uses only the first `authorization_servers` entry (`https://claude.com/docs/connectors/building/authentication.md`).

### 3.4 Auth extensions

| Extension | Stage | Fact | Source |
|---|---|---|---|
| `…/oauth-client-credentials` | Stable | machine-to-machine; JWT bearer assertion (recommended) or secret; `resource` sent | `[xauth]` `stable/`, `https://modelcontextprotocol.io/extensions/auth/oauth-client-credentials` |
| `…/enterprise-managed-authorization` | Stable | SSO at the org IdP → token exchange for an ID-JAG → JWT-bearer grant at the MCP AS, no per-server consent screen | `https://modelcontextprotocol.io/extensions/auth/enterprise-managed-authorization` |
| DPoP; workload identity federation | experimental | sender-constrained tokens; workload grant | `[xauth]` `experimental/` |

## 4. Transports

| | stdio | Streamable HTTP, 2025-03-26..11-25 | Streamable HTTP, 2026-07-28 | HTTP+SSE, 2024-11-05 |
|---|---|---|---|---|
| Framing | newline JSON-RPC; stdout protocol only; stderr free | one endpoint; POST, optional GET stream | one endpoint, POST only; JSON or per-request SSE | GET SSE (`endpoint` event) + POST |
| Session | the process (legacy) / none (modern) | optional `MCP-Session-Id`, DELETE | none | the SSE connection |
| Resume | — | event ids + `Last-Event-ID` (MAY); polling since 11-25 | none: re-issue with a new id | none |
| Headers | none | `MCP-Protocol-Version` (06-18+) | `MCP-Protocol-Version`, `Mcp-Method`, `Mcp-Name`, `Mcp-Param-*` (base64 sentinel `=?base64?…?=`); clients MUST mirror `x-mcp-header`, drop invalid tools | — |
| Server → client | requests (legacy) / MRTR | requests on SSE streams | notifications on the request's stream only; MRTR; `subscriptions/listen` (comment keep-alives; `X-Accel-Buffering: no`) | `message` events |
| Cancel | `notifications/cancelled` | `notifications/cancelled` | close the stream | `notifications/cancelled` |
| Shutdown | close stdin, wait, SIGTERM, SIGKILL | DELETE | — | close |
| Source | `[26:basic/transports/stdio]` | `[25c:basic/transports]` | `[26:basic/transports/streamable-http]` | `[24:basic/transports]` |

Nothing newer is specified. The 2026 stdio page says its framing works unchanged over a Unix socket or TCP stream and custom transports SHOULD reuse it — relevant to the mesh. "HTTP over stdio" is roadmap only. Claude Code also accepts a `ws` transport, which is not in the spec (host note [A1]).

## For Seam

### (a) Work packages for "full MCP"

Today's plan: `19` says the node negotiates `initialize`, `tools/list`, `tools/call` over stdio and Streamable HTTP; `16/C11` is a client with tools, resources, prompts, `list_changed`; `16`'s scope table puts **"MCP OAuth, sampling, roots" under Later**. None of the plan files names 2026-07-28 behaviour, tasks, apps, or elicitation over MCP (searched `plans/areas` and the numbered plans). MCP-1…MCP-14 are proposals.

| Package | Side | What | Exists | Done when |
|---|---|---|---|---|
| MCP-1 protocol core | both | one `seam-mcp` wire crate: all five revisions, dual-era negotiation, `_meta`, `resultType`, error codes, batching (03-26), schema 2020-12 with `$ref` and depth limits. Decide `rmcp` or own (see below) | missing (`19/G1` is guest types) | transcript fixtures for each revision × side pass; `[conf]` client and server suites pass in CI at a pinned version |
| MCP-2 server transports | server | stdio; Streamable HTTP modern and legacy on one `/mcp`; routing headers; `Origin`; HTTP+SSE if wanted | partial: `19/G3` | the same role fixtures pass modern, legacy and (if built) SSE; header mismatch → `-32020`; legacy session expiry → re-init |
| MCP-3 tool surface | server | 36 names; `server/discover`; `instructions` (first 512 chars self-contained); annotations, `title`, `outputSchema`, icons; caching with `cacheScope:"private"`; list varies only by credential | partial: `19/G3`, `18/T12` | golden listings per role and revision; legacy schema test unchanged; two tokens get different lists on one connection |
| MCP-4 retry safety | server | closing a modern stream cancels: a cancelled `agent_wait` frees only the wait; a committed mutation stays; re-issued mutations deduplicated or reported | partial: `19` row D (resume seat) | kill the stream during `agent_spawn` and `agent_wait`; re-issue; no second worker, no lost mail |
| MCP-5 resources, prompts, completion, subscriptions | server | `seam://` resources (thread, report, task, artifact, log), templates, prompts for the lead skills, completion of agent and task ids, progress, `subscriptions/listen` and legacy subscribe | missing (only opt-in `seam_native_*` tools) | Claude Code `@`-mentions a report; a subscriber gets `updated`; another seat is refused |
| MCP-6 tasks, server | server | `agent_wait`, `delegate`, `swarm`, `workflow_run` (and `workflow_resume`) answer as tasks when the request declares the extension, else today's result; 2025-11-25 core tasks for legacy clients that ask | missing | task survives node restart; `tasks/get/update/cancel` over both transports; a non-declaring client sees byte-identical legacy behaviour |
| MCP-7 elicitation, server | server | approvals and `question`s raised as form elicitation (MRTR, task `input_required`, or legacy request); URL mode for logins and anything secret; signed `requestState` | missing (`17` has the approval object) | decline, cancel, replayed and tampered `requestState`, and a stale approval all fail closed |
| MCP-8 client core | client | dual-era; stdio, HTTP, SSE fallback; tools, resources, templates, prompts, completion, pagination bounds, cache hints, `list_changed`/listen, progress, cancel, `x-mcp-header`; legacy roots and sampling for old servers, off by default | partial: `16/C11` | `[conf]` client suite; fixture servers of each era; sampling refused unless a profile enables it |
| MCP-9 elicitation, client | client | form and URL, routed to the owning agent's approval inbox, TUI and desktop forms; policy per profile; legacy completion notification | missing | each field type renders and validates; URL shown in full, never prefetched; unattended agent declines |
| MCP-10 tasks, client | client | declare the extension; persist task ids; poll or listen; `input_required` into the inbox; completion wakes the agent | missing | restart node mid-task; result still delivered once to the right thread |
| MCP-11 OAuth client | client | all of 3.2, token store, `seam mcp login`, remote/headless login, client-credentials and enterprise extensions; publish a CIMD document | missing (**deferred in `16`**) | `[conf] --suite auth`; step-up; issuer mix-up rejected; no token in logs or model context |
| MCP-12 resource server | server | all of 3.3 for `/mcp` on remote links; decide which authorization server (node-issued, external, or both); local seat tokens remain for stdio and paired leads | partial: `19` "scoped short-lived HTTP tokens" (no OAuth discovery) | claude.ai or `claude mcp add --transport http` logs in through discovery; wrong-audience token → 401 |
| MCP-13 Apps | both | server: `ui://` views for team tree, inbox, job board; client/host: desktop renders third-party apps in a sandbox; terminal shows `content` and offers "open in desktop" | missing | Claude Desktop renders a Seam view; the desktop host passes a CSP and visibility test with a hostile fixture app |
| MCP-14 events and skills | both | Events: Seam types (turn ended, mail, approval, job done) by poll/push/webhook; client turns events into wakes under a policy. Skills: serve and consume `skill://` | missing | cursor resume after restart; forged signature and SSRF URL refused; a skill served by Seam loads in a host that declares the extension |

**SDK choice.** `[rmcp]` implements 2026-07-28, the legacy versions, discover probing, MRTR, tasks, routing headers, OAuth (CIMD, enterprise, client-credentials JWT features). It ships **no HTTP+SSE** transport; I found no Events support in `crates/rmcp/src`; Apps is community only. Recommendation: use `rmcp`, pinned, behind Seam's own trait, and write Events, Apps and (if kept) SSE ourselves. Codex pins `rmcp` too (references note).

### (b) Seam objects on MCP, and where Seam can be better

| Seam | Standard face | Better inside Seam |
|---|---|---|
| Job (`job/*`), wait, workflow run | task: running → `working`; waiting on a person → `input_required`; done with a failed outcome → `completed` + `isError`; engine fault → `failed`; `tasks/cancel` → cooperative cancel; `pollIntervalMs` from node load | task tree with parents and budgets; `list`; streamed output and logs (the extension forbids progress on tasks); pause/resume; dependencies; verified cancel with a final report; dynamic workflows that add steps at run time. Expose via `com.<seam domain>/…` extension, never by altering standard fields |
| Approval and question | form elicitation; URL mode for credentials; `decline` ≠ `cancel` ≠ timeout | command/diff previews, grant scopes, multiple eligible approvers, delegation, expiry. An MCP `accept` is an answer from that host's user, not proof of who it was: only a grant the seat may already give |
| Wake-ups and mail | (1) task completion — Claude Code wakes itself; (2) Events for hosts that have them; (3) `subscriptions/listen` on `seam://inbox` for data only; (4) Claude channels on a legacy connection; (5) unread hints | durable per-recipient routing, receipts, exactly-once claim. Between Seam nodes use the native protocol, not MCP |
| View pane | MCP App `ui://seam/…` fed by `structuredContent`, actions as `app`-only tools | native cell-grid and block views, live streams, splitting and docking; an App is an HTML snapshot with tool calls. An HTML view cannot be shown in a terminal pane |
| Extension views and third-party Apps | Seam desktop as Apps host | one approval and audit path for app-initiated calls |
| Skills and profiles | skills extension | pins, trust and groups from `18/T14a` |
| Node over the mesh | stdio framing over a stream, or Streamable HTTP | mesh identity instead of OAuth between own nodes; OAuth for outsiders |

**Design points to settle in the plan**

1. **Stateless against seats.** A modern request carries no session: the seat comes from the credential (bearer token over HTTP; for stdio the launcher's environment). Tool lists may differ by credential, not by connection or earlier calls `[26:server/tools]`. That a per-process stdio credential counts is my reading, not spec text.
2. **Role-scoped lists** stay legal; anything that today changes a list because of an earlier call does not.
3. **Claude Code: tasks or channels, not both on one registration.** Tasks need 2026-07-28; channels are not registered there `[CC]`. Prefer tasks; keep the mod's wake as it is.
4. **A stdio `seam mcp` dies with its host**, so task state must live in the node (it does), and `ttlMs` should be hours or `null`.
5. **Plan wording to change:** `19` "Negotiate `initialize`…" and row D "an MCP notification cannot wake its model" (add the task path); `16/C11` negotiation and scope table; `16` risk "pin the protocol version negotiated" (pin the *set*).

### (c) Honest limits

| Cannot be promised | Why | Source |
|---|---|---|
| A host renders Apps | Claude Code, opencode: no; Antigravity CLI shows text; Claude web/Desktop, VS Code, ChatGPT, Cursor yes | `[matrix]`, host note |
| A host uses tasks | only Claude web, Claude Code among the large hosts; Desktop, Codex, VS Code, Cursor, opencode blank; Claude Code needs a recent version, a 2026 connection, an interactive session and Anthropic's enablement | `[matrix]` `[CC]` |
| A host answers elicitation | optional; Codex auto-rejects under some policies, VS Code cancels in Autopilot, `claude -p` cancels task questions | host note, `[CC]` |
| An idle outside model wakes | no core mechanism; only host features (Claude Code tasks/channels) or Events where supported (opencode push; ChatGPT, others webhook) | `[matrix]` `[events]` |
| Waiting longer than the host's timeout | claude.ai 240 s, Codex 60 s default; area 19 caps Desktop waits at 45 s | host note, `19` |
| Cancel really stops work | cooperative in tasks; ignorable for requests | `[tasks]` `[26:basic/patterns/cancellation]` |
| Full output or all tools reach the model | host truncation, tool search, name-length cuts | host note |
| Resource subscriptions, sampling in Claude | "doesn't yet support" | claude.com connectors page |
| Third-party logins work everywhere | server's AS may offer neither CIMD nor DCR; user must register a client | `[26:basic/authorization/client-registration]` |
| Stability of extensions | Tasks, Events, Skills are Beta; next core revision about March 2027 | `[ext]` `[SEP 3398]` |
| Registry as a private catalogue | preview, public servers only | `[registry]` |

**Not verified:** any live interop (nothing was run); `[conf]` scenario coverage per feature; the date SEP-2596 became Final; Events support in any Rust library; host behaviour beyond the documents cited; whether any 2024-11-05-only HTTP host the owner uses still exists.

**Owner's decisions:** (1) build the HTTP+SSE transport, deprecated and absent from `rmcp`? (My recommendation: client fallback yes, server no until a real host needs it — this narrows "support for the earlier protocol".) (2) Offer deprecated roots, sampling and logging as a client? (Recommendation: yes, for old servers, off by default.) (3) Which authorization server fronts the node's remote `/mcp`?
