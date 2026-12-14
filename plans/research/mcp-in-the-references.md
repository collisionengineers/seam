# MCP in the reference sources and in tmux-controller

What Codex, pi, oh-my-pi, opencode and tmux-controller's own MCP server implement, with paths. Collected by a research helper on 2026-12-06. Unreviewed: the MCP study checks it and folds it into [mcp.md](mcp.md).

Prefixes, to keep rows short (each expands to an absolute path):
`CX` = `/home/pguser/projects/seam/references/codex/codex-rs`, `PI` = `/home/pguser/projects/seam/references/pi/packages`, `OMP` = `/home/pguser/projects/seam/references/oh-my-pi/packages/coding-agent/src/mcp`, `OC` = `/home/pguser/projects/seam/references/opencode/packages`, `TMC` = `/home/pguser/projects/tmux-controller`.

Three things to know first:
- **`codex mcp-server` is not in this snapshot.** There is no such subcommand in `CX/cli/src/main.rs` (`Subcommand` enum, about L150-235) and no `mcp-server` crate; only a comment mentions it (`CX/codex-mcp/src/elicitation.rs:434`).
- **The rmcp source is not on disk.** PKCE and protected-resource discovery for ordinary Codex logins happen inside rmcp, so those rows are marked as not verifiable locally.
- **Line numbers are from grep or computed from offsets.** Where I cite a symbol instead of a line, the line was not pinned.

## A. Protocol versions and SDK

| Codebase | SDK | Versions | Path |
|---|---|---|---|
| Codex | `rmcp` `=3.6.0`, git rev `b11a40d8…` | — | `CX/Cargo.toml:495`, `CX/Cargo.lock:13841` |
| Codex | — | `initialize` proposes `V_2025_06_18` | `CX/codex-mcp/src/rmcp_client.rs:1495` (`mcp_initialize_request_params`) |
| Codex | — | `McpProtocolMode::{Legacy, V20260728, DiscoverLocalStdio}`; modern mode prefers `2026-07-28` with `2025-06-18` as legacy fallback | `CX/rmcp-client/src/protocol_mode.rs:18-45` |
| Codex | — | Mode chosen by feature `mcp_2026_07_28` (under development, default off); `codex_apps_mcp_2026_07_28` for the hosted Apps server | `CX/core/src/config/mod.rs:2229`, `CX/features/src/lib.rs:1924,1966` |
| Codex | — | Stdio servers opt in with env `CODEX_MCP_PROTOCOL_VERSION=2026-07-28` | `CX/rmcp-client/src/protocol_mode.rs:48-62` |
| Codex | — | Accepts rmcp `ProtocolVersion::KNOWN_VERSIONS`; uses rmcp's `HEADER_MCP_PROTOCOL_VERSION` | `CX/rmcp-client/src/http_client_adapter.rs:50,1329` |
| pi | none (own client; deps only `pi-schema`, `cross-spawn`) | `LATEST_PROTOCOL_VERSION = "2025-11-25"`; accepts `2025-06-18`, `2025-03-26`, `2024-11-05`; `STATELESS_PROTOCOL_VERSION = "2026-07-28"` | `PI/mcp/package.json`, `PI/mcp/src/protocol/types.ts:4,9,16` |
| pi | — | `auto`: `initialize` first, `server/discover` only if rejected; sends `MCP-Protocol-Version` | `PI/mcp/src/client.ts` (`initializeOrDiscover`, L371), `PI/mcp/src/transports/streamable-http.ts:437` |
| oh-my-pi | none (own client) | Session speaks `2026-07-28`; host legacy adapter negotiates `2025-11-25` | `OMP/protocol.ts:16,22` |
| opencode | `@modelcontextprotocol/client`, `/core`, `/server` 2.4.0 (client is patched) | Config `protocol`: `legacy` / `auto` (default) / `2026-07-28` | `OC/core/package.json:133-135`, `/home/pguser/projects/seam/references/opencode/package.json:179`, `OC/schema/src/mcp.ts:20-23` |
| opencode | — | `auto` probes then falls back to legacy | `OC/core/src/mcp/client.ts:1153` (`negotiation`), `:573-582`, `:601-614` |

## B. Client capabilities declared

| Codebase | Construction | Path |
|---|---|---|
| Codex | `ClientCapabilities::default()`, then `capabilities.elicitation = Some(...)`; `experimental["codex/network-policy-meta"]` for trusted ChatGPT servers; `capabilities.extensions` from the app-server client | `CX/codex-mcp/src/rmcp_client.rs:1465-1495` |
| Codex | Elicitation is `ElicitationCapability::new().with_form(FormElicitationCapability::new()).with_url(UrlElicitationCapability::new())` when feature `auth_elicitation` is on (stable, default on), else empty `{}` | `CX/core/src/config/mod.rs:2154-2161`, `CX/features/src/lib.rs:2548` |
| Codex | Extensions allowed through: `openai/form`, `openai/elicitation`, `openai/standard-form-input`, `io.modelcontextprotocol/ui` | `CX/codex-mcp/src/client_capabilities.rs:58-88`, `CX/protocol/src/mcp.rs:27-33` |
| Codex | Roots, sampling, tasks: not declared. `LoggingClientHandler` implements no `create_message` or `list_roots` | `CX/rmcp-client/src/logging_client_handler.rs:40-141` |
| pi | Only roots: `if (options.roots && capabilities.roots === undefined) capabilities.roots = {}`; the agent passes `roots: [{uri: cwd}]` | `PI/mcp/src/client.ts:294-295`, `PI/coding-agent/src/extensions/mcp/runtime.ts:397-406` |
| oh-my-pi | Legacy: `capabilities: { roots: { listChanged: false } }` | `OMP/host/legacy-session.ts:15-19` |
| oh-my-pi | Modern, per request: `"roots/list": { roots: {} }`, `"elicitation/create": { elicitation: { form: {} } }` | `OMP/protocol.ts:62-65`, `OMP/client.ts:549-581` |
| opencode | `elicitation: { form: {}, url: {} }`, `roots: {}` (off for shared connections), extensions for MCP Events and skills, `listChanged` handlers for tools, prompts, resources | `OC/core/src/mcp/client.ts:435-455` |

## C. Elicitation

| Step (Codex) | Fact | Path |
|---|---|---|
| Receive | Handles `ServerRequest::ElicitRequest`, custom `elicitation/create`, `openai/form`, `openai/elicitation/create` | `CX/rmcp-client/src/elicitation_client_service.rs:39-41,215-316` |
| Cancellation | Server `CancelledNotification` returns `Cancel` for the pending elicitation | same file, `:318-350` |
| Policy | `make_sender`: tool-suggestion kind and missing authority decline | `CX/codex-mcp/src/elicitation.rs:427`, `:485-503` |
| Auto-accept | `Accept` with `{}` when `mcp_permission_prompt_is_auto_approved && can_auto_accept_elicitation` | `:573-584` |
| Auto-decline | `elicitation_is_rejected_by_policy`: `AskForApproval::Never` or granular without `allows_mcp_elicitations()` | `:610`, `:712-719` |
| Reviewer | Optional `ElicitationReviewer` (guardian); `strict_auto_review` meta forces a review or declines | `:66-72`, `:521-571`, `:618-629` |
| Core event | `EventMsg::ElicitationRequest(ElicitationRequestEvent)`; answer via `Op::ResolveElicitation` | `CX/protocol/src/approvals.rs:425,480,497`, `CX/protocol/src/protocol.rs:849,1701` |
| App-server | Server request `mcpServer/elicitation/request`, forwarded with `threadId`, `turnId`, `serverName` | `CX/app-server-protocol/src/protocol/common.rs:1975`, `CX/app-server/src/bespoke_event_handling.rs:919` |
| Request modes | `McpServerElicitationRequest` tagged by `mode`: `form`, `url` (`url`, `elicitationId`), `openai/form`, `openaiForm`, `openai/userVerification` | `CX/app-server-protocol/src/protocol/v2/mcp.rs:827-873` |
| Response | `{ action: accept / decline / cancel, content, _meta }` | `:417-420`, `:941` |
| TUI | Form view; URL mode opens a link view | `CX/tui/src/bottom_pane/mcp_server_elicitation.rs`, `CX/tui/src/bottom_pane/app_link_view.rs:88-90` |
| `notifications/elicitation/complete` | not found | — |

| Other | Elicitation | Path |
|---|---|---|
| pi | Not supported: an unhandled server request gets method-not-found; a stateless input request without a handler throws | `PI/mcp/src/client.ts` (`handleRequest`, `answerInputRequests` L722), `PI/coding-agent/docs/mcp.md:115` |
| oh-my-pi | Form mode only, and only as a modern `input_required` ask; URL mode throws; accept / decline / cancel | `OMP/client.ts:612-640`, `OMP/elicitation.ts:89-107` |
| opencode | Form and URL; `elicitation/create` handler; URL forms settled by `notifications/elicitation/complete` (legacy only); actions seen are accept and cancel, no decline found | `OC/core/src/mcp/client.ts:501-508`, `OC/core/src/mcp/index.ts:785-860` |

## D. Tasks

| Codebase | Finding | Path |
|---|---|---|
| Codex | `tasks/*`, `taskSupport`, `CreateTaskResult`: not found. It does handle 2026-07-28 `input_required` multi-round results for `tools/call` and `resources/read` (bounded by `DEFAULT_MRTR_MAX_ROUNDS`) | `CX/rmcp-client/src/request_input.rs:122-212` |
| pi | Only the type `taskSupport?: "forbidden" / "optional" / "required"`; no `tasks/*` calls. Handles `input_required` | `PI/mcp/src/protocol/types.ts:112`, `PI/mcp/src/protocol/stateless.ts:51-74` |
| oh-my-pi | Same: type only, plus `input_required` | `OMP/types.ts:240`, `OMP/protocol.ts:89,123` |
| opencode | not found in `OC/core/src/mcp/*.ts` | — |

## E. MCP Apps

| Codebase | Finding | Path |
|---|---|---|
| Codex | Reads the tool's `_meta.ui.resourceUri`, then `ui/resourceUri`, then `openai/outputTemplate` (`get_mcp_app_resource_uri`) | `CX/core/src/mcp_tool_call.rs:1528-1529,2465-2482` |
| Codex | Surfaces `mcpAppUi` (`resourceUri`, `preferredModelDisplayMode` inline / fullscreen) and `mcpAppResourceUri` on tool-call items | `CX/core/src/mcp_tool_call.rs:2415-2432`, `CX/app-server-protocol/src/protocol/v2/item.rs:436-437`, `CX/app-server/README.md` ("MCP App UI", about L165) |
| Codex | Passes the client's `io.modelcontextprotocol/ui` extension (`mimeTypes: ["text/html;profile=mcp-app"]`) through to servers; feature `enable_mcp_apps` is default off; rendering is left to the app-server client | `CX/codex-mcp/src/rmcp_client.rs:1883-1921` (test), `CX/features/src/lib.rs:1918` |
| pi | Filtered out: `ui://` and `profile=mcp-app` resources are omitted | `PI/coding-agent/src/extensions/mcp/resources.ts:51`, `PI/coding-agent/docs/mcp.md:275` |
| oh-my-pi, opencode | not found | — |

## F. OAuth for remote servers

| Item | Codex | Path |
|---|---|---|
| Entry points | `codex mcp login` → `run_login` → `perform_oauth_login_retry_without_scopes` → `perform_oauth_login`; app-server uses `perform_oauth_login_return_url` | `CX/cli/src/mcp_cmd.rs:541`, `CX/cli/src/mcp_login.rs:45`, `CX/rmcp-client/src/perform_oauth_login.rs:112,236` |
| Metadata discovery | `AuthorizationManager::resolve_metadata()` in rmcp | `CX/rmcp-client/src/oauth_discovery.rs:21-39` |
| Protected-resource metadata | Explicit probing only in the enterprise path; otherwise inside rmcp, not verifiable locally | `CX/rmcp-client/src/ema_resource.rs:259-265` |
| Registration | `McpOAuthClientRegistration::{Auto, Cimd, Dcr}`; CIMD offered when `client_id_metadata_document_supported` and auth method `none`; document `https://chatgpt.com/oauth/codex/client.json`; pre-registered `oauth_client_id` also supported | `CX/rmcp-client/src/oauth_client_registration.rs:20-125`, `CX/config/src/mcp_types.rs:360` |
| PKCE | Inside rmcp (`AuthorizationSession`); not verifiable locally | — |
| `resource` parameter | Appended from config `oauth_resource` | `CX/rmcp-client/src/perform_oauth_login.rs:742-746`, `CX/config/src/mcp_types.rs:309` |
| Scopes | `resolve_oauth_scopes(explicit, configured, discovered)`; one retry without scopes | `CX/codex-mcp/src/mcp/auth.rs:150,162,196` |
| Callback | Default `http://127.0.0.1/callback`, ephemeral port; keys `mcp_oauth_callback_port`, `mcp_oauth_callback_url`; per-server path `/callback/{id}` | `CX/rmcp-client/src/oauth_callback.rs:75`, `CX/config/src/config_toml.rs:327,333` |
| Storage | `mcp_oauth_credentials_store` = auto / file / keyring / disabled; keyring service `"Codex MCP Credentials"`; file `CODEX_HOME/.credentials.json` | `CX/config/src/config_toml.rs:323`, `CX/rmcp-client/src/oauth.rs:17,105,118-120` |

| Other | OAuth facts | Path |
|---|---|---|
| pi | RFC 9728 discovery (`discoverProtectedResourceMetadata`), RFC 8414 / OIDC, PKCE S256, `resource`, DCR (`registerClient`), CIMD `https://pi.dev/oauth/client.json`, `clientRegistration` auto / cimd / dcr, loopback `127.0.0.1` with `callbackPort`; tokens in `~/.pi/agent/mcp-auth.json` | `PI/mcp/src/oauth/discovery.ts:70,119`, `PI/mcp/src/oauth/flow.ts:181-211,259`, `PI/mcp/src/oauth/client-settings.ts:146-151`, `PI/coding-agent/src/extensions/mcp/oauth.ts:72` |
| oh-my-pi | RFC 9728 and well-known probing, PKCE S256, `resource`, DCR; default callback port 3000; credentials in `AuthStorage` under `mcp_oauth:profile:<profile>:<url>`; CIMD not found | `OMP/oauth-discovery.ts:380,487-512`, `OMP/oauth-flow.ts:33,107,512-513,720-741` |
| opencode | SDK `OAuthClientProvider`; `discoverOAuthServerInfo`; CIMD `https://opencode.ai/oauth/opencode/client.json`; DCR via `clientMetadata`; PKCE through `codeVerifier`; RFC 8707 `selectResource`; config `oauth.scope`, `callback_port`, `redirect_uri`; stored in the database via `Credential` | `OC/core/src/mcp/oauth.ts:37,137,178-235`, `OC/schema/src/mcp.ts:48-50`, `OC/core/src/credential.ts:8-12` |

## G. Transports

| Codebase | stdio | Streamable HTTP | Legacy HTTP+SSE | Session id | `Last-Event-ID` | Path |
|---|---|---|---|---|---|---|
| Codex | yes | yes | Rejected for agent plugins; no fallback found | `Mcp-Session-Id`; 404 → `SessionExpired404` → re-initialize | Sent on GET; 405 → `ServerDoesNotSupportSse` | `CX/config/src/mcp_types.rs:688-703`, `CX/rmcp-client/src/http_client_adapter.rs:79,523,908-970`, `CX/rmcp-client/src/rmcp_client.rs:2104,2276`, `CX/codex-mcp/src/agent_plugin_config.rs:144` |
| pi | yes | yes | Not supported | yes; 404 → `McpSessionExpiredError` | yes | `PI/mcp/src/transports/streamable-http.ts:436-452,487-521,572-579`, `PI/coding-agent/docs/mcp.md:66` |
| oh-my-pi | yes | yes | Yes, as a configured `sse` transport (2024-11-05) | yes | yes | `OMP/host/sse-upstream.ts:1-6`, `OMP/host/peers.ts:85,1043`, `OMP/host/http-upstream.ts:175,400,430` |
| opencode | yes (`McpStdio`) | `StreamableHTTPClientTransport` | `SSEClientTransport` not found | SDK; `terminateSession()` on close | SDK-internal, not found in repo code | `OC/core/src/mcp/client.ts:561-571,589,639` |

## H. Other features

| Feature | Codex | pi | oh-my-pi | opencode |
|---|---|---|---|---|
| `structuredContent` / `outputSchema` | yes (`CX/core/src/mcp_tool_call.rs:1198`, `CX/tools/src/output_schema.rs:20`) | yes (`PI/coding-agent/src/extensions/mcp/tools.ts:104,143`) | yes (`OMP/tool-bridge.ts:435`) | yes (`OC/core/src/mcp/client.ts:908,1163`) |
| Tool annotations | Used for approvals (`CX/core/src/mcp_tool_call.rs:1904-1906`) | Hints passed on (`tools.ts:109-118`) | `readOnlyHint` (`OMP/tool-bridge.ts:928`) | Passed through (`client.ts:909`) |
| Resources list / read / templates | yes (`CX/rmcp-client/src/rmcp_client.rs:998,1036,1076`; model tools in `CX/core/src/tools/handlers/mcp_resource.rs:45-51`) | yes (`PI/mcp/src/client.ts:515-551`) | yes (`OMP/client.ts:684-730`) | yes (`client.ts:933-946`) |
| Resource subscribe | not found | 2026 `subscriptions/listen` only (`client.ts:633`) | yes (`OMP/host/peers.ts:813,840`) | not found |
| Prompts | not found | not found | yes (`OMP/client.ts:784-805`) | yes (`client.ts:927,951`) |
| Completion, `logging/setLevel` | not found | not found (stateless `logLevel` in meta) | not found | not found |
| Logging notifications | Logged via tracing (`CX/rmcp-client/src/logging_client_handler.rs:99`) | Written to `mcp.log` (`runtime.ts:407`) | not found | not found |
| Progress | Logged only (`logging_client_handler.rs:63`); `item/mcpToolCall/progress` is defined but I found no emit site | `onProgress` (`client.ts:755,877`) | yes (`OMP/progress.ts`) | `onprogress: () => {}` (`client.ts:970`) |
| Cancellation | yes (`CX/rmcp-client/src/request_cancellation.rs`) | yes (`client.ts:923-932`) | yes (`OMP/link.ts:40`) | Via abort signal (SDK) |
| `list_changed` | Tools revision tracked; acted on only with feature `mcp_tool_list_changed` (default off) (`CX/rmcp-client/src/tool_list_changes.rs:20-40`) | Tools (`runtime.ts:420`) | Tools, prompts, resources (`OMP/host/endpoint.ts:107-119`) | Tools, prompts, resources (`client.ts:451-454,1017-1028`) |
| Sampling | not found | not found | Type only (`OMP/types.ts:199`) | not found |
| Roots | not found | yes (`client.ts:309`) | yes | yes (`client.ts:464`) |
| Pagination | `collect_paginated`, capped at 100 pages / 2048 items (`CX/codex-mcp/src/pagination.rs:9-15`) | `listAll`, duplicate-cursor guard (`client.ts:577-586`) | `listAll` (`OMP/client.ts:529`) | SDK |
| Tool search / deferred | `tool_search` (`CX/core/src/tools/spec_plan.rs:440`) | `deferred` and `codemode` exposure (`PI/coding-agent/docs/mcp.md:224-225`) | not checked | not checked |

## I. Codex as server, and app-server MCP surface

`codex mcp-server`, `ElicitRequest` for exec or patch approvals: not found. The one MCP server crate is `CX/message-board-mcp` (`ServerCapabilities::builder().enable_tools().build()`, `src/lib.rs:159`; `structuredContent` and `is_error` at `:131-138`; tool names such as `list_threads`, `read_thread`, `read_post` in `CX/message-board/src/tools/selection.rs:63-66`); it does not use elicitation.

All definitions are in `CX/app-server-protocol/src/protocol/common.rs`; handlers are dispatched at `CX/app-server/src/message_processor.rs:1947-1985` into `CX/app-server/src/request_processors/mcp_processor.rs`.

| Kind | Method | Line |
|---|---|---|
| Client request | `mcpServer/oauth/login` (params `name`, `threadId`, `clientRegistration` auto / cimd / dcr, `scopes`, `timeoutSecs`; returns `authorizationUrl`, `loginId`) | 1357 |
| Client request | `config/mcpServer/reload` | 1363 |
| Client request | `mcpServerStatus/list` | 1369 |
| Client request | `mcpServer/resource/read` | 1375 |
| Client request (experimental) | `mcpServer/event/stream/start`, `mcpServer/event/stream/stop` | 1382, 1389 |
| Client request | `mcpServer/tool/call` | 1395 |
| Client request (experimental) | `thread/increment_elicitation`, `thread/decrement_elicitation` | 635, 644 |
| Server request | `mcpServer/elicitation/request` | 1975 |
| Notification | `item/mcpToolCall/progress` | 2170 |
| Notification | `mcpServer/oauthLogin/completed` | 2171 |
| Notification | `mcpServer/startupStatus/updated` | 2172 |
| Notification (experimental) | `mcpServer/event/stream/notification` | 2174 |
| Initialize capability | `mcpServerOpenaiFormElicitation` (legacy), `extensions` | `CX/app-server-protocol/src/protocol/v1.rs:65,73` |

## J. `TMC/src/mcp.ts`

| Item | Fact | Path |
|---|---|---|
| SDK | `@modelcontextprotocol/sdk` `^1.32.2` (installed 1.32.2), `zod ^4.6.7` | `TMC/package.json:22,24` |
| Protocol | Not set in code; SDK `LATEST_PROTOCOL_VERSION = '2025-11-25'`, also supports `2025-06-18`, `2025-03-26`, `2024-11-05`, `2024-10-07` | `TMC/node_modules/@modelcontextprotocol/sdk/dist/esm/types.js:2-4` |
| Transport | stdio only (`StdioServerTransport`) | `TMC/src/mcp.ts:313,801` |
| Server | `new McpServer({ name: 'tmc', version: '0.2.0' }, { instructions })` | `:187-197` |
| Capabilities | None explicit; the SDK registers `tools: { listChanged: true }` | `TMC/node_modules/@modelcontextprotocol/sdk/dist/esm/server/mcp.js:112-116` |
| Tools | 36: `msg_send`, `worktree_commit`, `msg_inbox`, `task_list`, `task_add`, `task_claim`, `task_update`, `team_status`, `agent_read`, `team_create`, `team_shutdown`, `team_name`, `team_refresh`, `agent_spawn`, `agent_send`, `agent_wait`, `agent_respawn`, `agent_redeliver`, `agent_interrupt`, `agent_kill`, `agent_approve`, `delegate`, `swarm`, `job_status`, `profiles_list`, `survey`, `resources`, `leftovers`, `settings_open`, `workflows_list`, `workflow_run`, `workflow_status`, `workflow_resume`, `workflow_cancel`, `host_check`, `host_drift` | `:213-787` |
| Role scoping | Teammate without `canSpawn`: the first 9 (through `agent_read`), then connects and returns | `:176-183`, `:312-315` |
| Role scoping | Teammate with `canSpawn`: 29 (all but the lead-only 7) | — |
| Role scoping | Lead-only: `agent_approve`, `survey`, `resources`, `leftovers`, `settings_open`, `host_check`, `host_drift` | `:461`, `:581,613,630`, `:766,785` |
| Role scoping | Lead tools without a `team` argument gain a `host` argument and are routed through `onHost` | `:200-205` |
| `structuredContent` | Yes, via the `text(t, structured)` helper and in `host_drift` | `:42`, `:797` |
| `isError` | Yes | `:72,117,127,129,516,717` |
| `_meta` | Only `{ 'antigravity/alwaysLoad': true }` on tool definitions when `TMC_HARNESS=agy` | `:209` |
| `outputSchema`, annotations, progress, logging, resources, prompts, elicitation, sampling, tasks | not found (tools do set `title`) | — |
