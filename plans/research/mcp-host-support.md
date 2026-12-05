# MCP: what each host supports (fetched 2026-12-05)

Collected from the hosts' own documentation and source by a research helper. Unreviewed: the MCP study checks it and folds it into [mcp.md](mcp.md).

Fetched 2026-12-05. "n/v" means not verified: no primary source found. Bracketed tags map to the exact URLs listed at the end, because full URLs in every cell would not fit the length limit.

Three things to know before reading the table:
- **No core-feature matrix exists any more.** `modelcontextprotocol.io/clients` now serves the intro page, so only the extension matrix [M1] is available.
- **Cursor's docs now describe "Grok Build".** `cursor.com/docs/context/mcp` redirects to `docs.grok.com`; the config paths are still `.cursor/mcp.json`.
- **Confidence differs by source.** I read the raw text myself for [A1] (second half), [A2], [M1], [G3], [P2], [O4] and [V1]. [O1], [O2], [G1], [P1], [V2], [V3] and [U1] came through the fetch tool's summariser, so treat their quoted wording as close but unchecked.

## Feature by host

| Feature | Claude Code | Claude Desktop / claude.ai | Codex CLI (ChatGPT noted) | Antigravity | Gemini CLI | opencode | VS Code / Copilot | Cursor ("Grok Build") |
|---|---|---|---|---|---|---|---|---|
| Transports | stdio, `http` (recommended), `sse` ("deprecated"), `ws` [A1] | Remote: Streamable HTTP; legacy HTTP+SSE "being deprecated" [A4]. Desktop local: stdio [A6] | stdio, Streamable HTTP; SSE not mentioned [O1] | stdio, Streamable HTTP; "legacy HTTP+SSE ... aren't supported" [G1] | stdio (`command`), SSE (`url`), Streamable HTTP (`httpUrl`) [G2] | stdio (local), Streamable HTTP (remote); SSE not mentioned [P1] | stdio, `http`, legacy `sse` [V1][V3] | stdio, SSE, Streamable HTTP [U1] |
| Speaks 2026-07-28? | Yes. v2 runtime "adds MCP protocol revision 2026-07-28"; default from v2.1.232 (v2.1.274 without feature flags); stdio default from 2.1.292 [A1][A2] | n/v for the hosted client. Auth follows specs up to 2025-11-25 [A4]. Claude Code negotiates 2026-07-28 with claude.ai connectors (2.1.295) [A2] | n/v in docs. An open user issue (codex-cli 0.170.0) names a `mcp_2026_07_28` flag [O3] | n/v | n/v | Yes. `protocol: auto` (default) probes 2026-07-28, falls back to `legacy` (up to 2025-11-25) [P1] | Not stated. Docs call sampling and roots "deprecated in MCP 2026-07-28" [V1] | n/v |
| Tools | Yes [A1] | Yes [A4] | Yes [O1] | Yes [G1] | Yes [G2] | Yes [P1] | Yes [V1] | Yes [U1] |
| `outputSchema` / `structuredContent` | `structuredContent` since 2.0.21 [A2]; `outputSchema` n/v | n/v | n/v. ChatGPT: `structuredContent` is "concise data the model can inspect" [O5] | n/v | n/v | Source reads `outputSchema` but omits it from SDK validation [P2] | n/v | n/v |
| `tools/list_changed` | Yes. Interactive: refetches tools, prompts, resources. `-p`/SDK: "refreshes only the tool list" [A1] | n/v | Gap. Open issue: flag `mcp_tool_list_changed`; no refresh on 2026-07-28 HTTP [O3] | Yes: "automatically re-fetches `tools/list`" [G1] | Source registers tool, resource and prompt list-changed handlers [G3] | Source: "Tools are relisted on connect, list_changed..." [P2] | Editor client "supports dynamic tool discovery"; "verify tool-list changes in each target" client [V1] | n/v |
| Resources | `@server:protocol://path` mentions, plus list/read tools [A1] | Supported, text and binary [A4]; surfacing n/v | n/v | IDE: "resources and tools ... automatically available" [G1] | `@server://resource/path`; `list_mcp_resources`, `read_mcp_resource` [G2][G4] | Tools `list_mcp_resources`, `read_mcp_resource` [P1] | Copilot sessions: read for MCP Apps only. Local harness (deprecated): "MCP: Browse Resources", Add Context [V1] | "Supported" [U1] |
| Resource subscriptions | "Claude doesn't yet support" [A4] | Same [A4] | n/v | n/v | n/v | n/v | Local harness: "supports resource updates" [V1] | n/v |
| Prompts | `/servername:promptname (MCP)` or `/mcp__servername__promptname` [A1] | Supported [A4]; surfacing n/v | n/v | n/v | Slash commands [G2] | Commands `<server>:<prompt>` [P1] | Local harness `/mcp.<server>.<prompt>`; "isn't exposed in Copilot sessions" [V1] | "Supported" [U1] |
| Completion | n/v | n/v | n/v | n/v | n/v | n/v | Prompt arguments and resource-template parameters, Local harness [V1] | n/v |
| Roots | `roots/list` including added directories, plus `roots/list_changed` (2.1.203) [A2]; "served outside the cloud" [A1] | n/v | n/v | n/v | Source handles `ListRootsRequest` [G3] | Legacy connections only [P2] | "Deprecated in MCP"; editor client provides workspace folders [V1] | "Supported" [U1] |
| Sampling (and with tools) | "Claude doesn't yet support" [A4] | Same [A4] | n/v | n/v | n/v (no handler in [G3]) | n/v | Supported "during an active turn with per-server approval"; with tools n/v [V1] | Not listed [U1] |
| Elicitation, form | Yes [A1] | n/v | Yes, behind `approval_policy.granular.mcp_elicitations`, otherwise "auto-rejected" [O2] | n/v | n/v (no handler in [G3]) | Yes: "a form or a link" [P1] | Yes; cancelled in Autopilot [V1] | "Supported", mode not stated [U1] |
| Elicitation, URL | Yes on 2026-07-28 connections; on older revisions for user-configured servers from v2.1.287. Form only toward claude.ai connectors [A1] | n/v | n/v | n/v | n/v | Yes (link) [P1] | Yes [V1] | n/v |
| Tasks | Tasks extension, v2.1.304+, needs a 2026-07-28 connection [A1]; checked in [M1] | Claude (web) checked; Desktop blank [M1] | Codex n/v; ChatGPT blank [M1] | n/v | n/v | Blank [M1] | Blank [M1] | Blank [M1] |
| MCP Apps (`ui://`) | Not rendered; UI resources are hidden from `@` and resource lists [A1]; blank in [M1] | Yes, web and Desktop [M1][A6] | Codex n/v; ChatGPT checked [M1] | The app renders `ui://` views; the CLI uses plain-text `content` [G1] | n/v | Blank [M1] | "Experimental" [V1][V2]; checked [M1] | "Supported" [U1]; checked [M1] |
| OAuth | DCR; CIMD auto-discovered (2.1.81); pre-registered `--client-id`, `--client-secret`, `--callback-port`; static headers; `headersHelper` [A1][A2] | DCR, CIMD, Anthropic-held credentials, user-entered client id/secret, static headers, Enterprise Managed Auth; no `client_credentials` [A5] | DCR and CIMD (`auto`); pre-registered `oauth.client_id`; `bearer_token_env_var` [O1][O2] | Manual `oauth.clientId`, then CIMD, then DCR [G1] | Discovery plus DCR "if supported"; `clientId`; `google_credentials` [G2]; CIMD n/v | Pre-registered `client_id`, then CIMD, then DCR [P1] | Configured client id, then saved registration, then CIMD, then DCR; built-in GitHub and Entra [V1] | DCR as public client; static `auth.CLIENT_ID` / `CLIENT_SECRET` [U1] |
| Server `instructions` | Loaded at session start; cut at 4,096 characters [A1] | n/v | Read; "keep the first 512 characters self-contained" [O1] | Cached as `instructions.md` [G1] | "appended to the system instructions" [G2] | Added to the system prompt in `<mcp_instructions>` [P1] | n/v | n/v |
| Progress | Shown; resets the idle timeout, not the wall-clock `timeout` [A1][A2] | n/v | n/v | n/v | Source registers a handler [G3] | Token sent, callback is a no-op [P2] | n/v | n/v |
| Logging | n/v | n/v | n/v | n/v | n/v | n/v | n/v | n/v |
| Tool search / deferred loading | On by default; `ENABLE_TOOL_SEARCH`; server `alwaysLoad`; tool `_meta["anthropic/alwaysLoad"]` [A1] | n/v | `omit_tools_from` = `direct`, `deferred` (tool search) or `code_mode` [O2] | "all enabled MCP tools are lazy-loaded", called through `call_mcp_tool` [G1] | n/v | Code Mode on by default; `codemode: false` exposes tools directly [P1] | n/v | n/v |
| Output limits, timeouts | 25,000 tokens (`MAX_MCP_OUTPUT_TOKENS`); over 50,000 characters saved to a file; 16 MiB per response; tool timeout default "about 28 hours" (`MCP_TOOL_TIMEOUT`); idle 5 min remote, 30 min stdio; `MCP_TIMEOUT` for startup [A1] | "~150,000 characters"; "240 seconds per tool call" [A4] | Startup 10 s; tool 60 s; `tools.<tool>.output_token_limit` [O1][O2] | 5 min to connect and list; 3 min per call; `timeoutSeconds` [G1] | `timeout` default 600,000 ms [G2] | Startup 30 s; catalog 30 s; execution 12 h [P1] | n/v | n/v |
| Server push wakes the model | Channels (research preview): `claude/channel` capability plus `--channels`; the event "arrives in the session you already have open". Not registered on 2026-07-28 connections [A1][A3] | n/v | Codex n/v; ChatGPT Events "Webhook" [M1] | n/v | n/v | Events extension "Push" [M1] | n/v | n/v |

Two extension-matrix facts apply to every host: the Client Credentials and Enterprise Auth columns are blank for all of them [M1]. Anthropic separately documents its own "Enterprise Managed Auth" for connectors [A5].

## Host-specific limits for a server author

**Claude Code** [A1]
- Tool names are `mcp__<server>__<tool>`; plugin servers use `mcp__plugin_<plugin>_<server>__<tool>`, with characters outside `A-Za-z0-9_-` replaced by `_`.
- A tool whose full name exceeds 128 characters is left out of what Claude sees.
- There is no fixed per-server tool cap ("the practical limit is your context window budget").
- Tool descriptions are cut at 4,096 characters when loaded upfront and 16,384 when loaded through tool search.
- `_meta["anthropic/maxResultSizeChars"]` raises the file-save threshold for one tool, up to 500,000 characters.
- Error text over about 11,000 characters keeps only the first and last 5,000.
- A config entry with `url` but no `type` is skipped.
- `taskId` allows at most 1,024 printable ASCII characters.

**claude.ai and Desktop**
- Directory tool names "must be 64 characters or fewer"; every tool needs a `title` plus `readOnlyHint` or `destructiveHint` [A7].
- Claude uses only the first `authorization_servers` entry, and a `401` is required to start sign-in [A5].
- OAuth endpoints get 10 seconds, refresh requests 30 seconds [A5].
- Anthropic's egress range is `160.79.104.0/21` [A5].

**Codex**
- The source uses the delimiter `__` and refers to the `mcp__` prefix [O4].
- Input schemas over 5,000 bytes are compacted (`tool_input_schema_max_bytes`) [O2].

**Gemini CLI** [G2]
- Tool names are `mcp_{serverName}_{toolName}`; names over 63 characters are "truncated with middle replacement".
- Invalid characters become `_`.
- Avoid underscores in server names, because the policy parser splits on the first one.
- Identical names: the last registered tool overwrites the earlier one.

**Antigravity** [G1]
- Eager tools are named `mcp_<serverName>_<toolName>`; lazy tools go through `call_mcp_tool`.

**opencode** [P1]
- Tools are named `<server>_<tool>`, with characters outside letters, digits, `_` and `-` replaced by `_`.
- Calls carry `_meta["ai.opencode/sessionID"]`.

**VS Code and Cursor**
- No tool-count or name-length limit appears in the pages I fetched (n/v).

## Configuration

- **Claude Code** [A1]: `.mcp.json` (project) or `~/.claude.json` (user and local).
  - stdio: `{"mcpServers":{"x":{"command":"...","args":[],"env":{}}}}`
  - HTTP: `{"type":"http","url":"...","headers":{"Authorization":"Bearer ..."}}`
  - CLI: `claude mcp add --transport http|sse|stdio`
- **Claude Desktop**: `claude_desktop_config.json`, opened from Settings > Developer > Edit Config, with `mcpServers` holding `command` and `args` [A6]. Remote servers are added as custom connectors by URL, with OAuth or request headers [A5].
- **Codex** [O1][O2]: `~/.codex/config.toml`, or `.codex/config.toml` in trusted projects.
  - stdio: `[mcp_servers.x]` with `command`, `args`, `env`, `cwd`
  - HTTP: `url`, `bearer_token_env_var`, `http_headers`, `env_http_headers`
- **Antigravity** [G1]: `~/.gemini/config/mcp_config.json` or `<workspace>/.agents/mcp_config.json`.
  - stdio: `mcpServers` with `command`, `args`, `env`
  - Remote: `serverUrl` (`url` also works) plus `headers`; `httpUrl` and `sseUrl` are unsupported
- **Gemini CLI** [G2]: `~/.gemini/settings.json` or `.gemini/settings.json`.
  - stdio: `mcpServers` with `command`, `args`, `env`, `cwd`
  - HTTP: `httpUrl` plus `headers`; SSE: `url`
- **opencode** [P1]: `opencode.jsonc`, servers under `mcp.servers`.
  - Local: `{"type":"local","command":[...],"environment":{}}`
  - Remote: `{"type":"remote","url":"...","headers":{}}`
  - Variables use `{env:NAME}`; `disabled: true` keeps a server configured but unconnected
- **VS Code** [V3]: portable `.mcp.json` or `~/.copilot/mcp-config.json` with `mcpServers`.
  - stdio: `type: "stdio"`, `command`, `args`, `env`
  - HTTP: `type: "http"` or `"sse"`, `url`, `headers`, `oauthClientId`
  - Editor-managed `.vscode/mcp.json` uses the top-level key `servers` and is described as the deprecated Local format
- **Cursor** [U1]: `.cursor/mcp.json` or `~/.cursor/mcp.json`.
  - stdio: `mcpServers` with `command`, `args`, `env`
  - Remote: `url` plus `headers`

## URLs fetched

- [A1] https://code.claude.com/docs/en/mcp
- [A2] https://raw.githubusercontent.com/anthropics/claude-code/main/CHANGELOG.md (top entry 2.1.337)
- [A3] https://code.claude.com/docs/en/channels
- [A4] https://claude.com/docs/connectors/building
- [A5] https://claude.com/docs/connectors/building/authentication
- [A6] https://claude.com/docs/connectors/building/mcp-apps/getting-started
- [A7] https://claude.com/docs/connectors/building/review-criteria
- [M1] https://modelcontextprotocol.io/extensions/client-matrix and https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/docs/extensions/client-matrix.mdx
- [O1] https://learn.chatgpt.com/docs/extend/mcp?surface=cli (redirect from https://developers.openai.com/codex/mcp)
- [O2] https://learn.chatgpt.com/docs/config-file/config-reference (redirect from https://developers.openai.com/codex/config-reference)
- [O3] https://github.com/openai/codex/issues/62681 (opened 2026-11-20, open, user-reported, no maintainer reply)
- [O4] https://raw.githubusercontent.com/openai/codex/main/codex-rs/codex-mcp/src/mcp/mod.rs
- [O5] https://developers.openai.com/apps-sdk/build/mcp-server
- [G1] https://antigravity.google/docs/mcp
- [G2] https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/mcp-server.md
- [G3] https://raw.githubusercontent.com/google-gemini/gemini-cli/main/packages/core/src/tools/mcp-client.ts
- [G4] https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/mcp-resources.md
- [P1] https://opencode.ai/docs/mcp-servers/
- [P2] https://raw.githubusercontent.com/anomalyco/opencode/dev/packages/core/src/mcp/client.ts
- [V1] https://code.visualstudio.com/api/extension-guides/ai/mcp and https://raw.githubusercontent.com/microsoft/vscode-docs/main/api/extension-guides/ai/mcp.md
- [V2] https://code.visualstudio.com/docs/copilot/customization/mcp-servers (page dated 12/2/2026)
- [V3] https://code.visualstudio.com/docs/copilot/reference/mcp-configuration (page dated 12/2/2026)
- [U1] https://docs.grok.com/build/agents-window/mcp (redirect from https://cursor.com/docs/context/mcp)

Fetched but not cited:
- https://modelcontextprotocol.io/clients and `/clients.md` (both serve the intro page)
- https://modelcontextprotocol.io/llms.txt
- https://raw.githubusercontent.com/anomalyco/opencode/dev/packages/core/src/mcp/index.ts
- https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/changelogs/index.md
- https://api.github.com/repos/anomalyco/opencode/contents/packages/core/src/mcp?ref=dev (directory listing)
