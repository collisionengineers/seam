# oh-my-pi (omp): providers, logins, secrets

Read-only research from `references/oh-my-pi`. Paths are relative to that directory. Abbreviations: `PA` = `packages/ai/src`, `PC` = `packages/catalog/src`, `RULES` = `PC/compat/rules`. No client-id or secret value is reproduced.

The biggest finding for the plan: this tree no longer has the Gemini CLI or Antigravity Code Assist providers. `google-gemini-cli` and `google-antigravity` are retired (`RULES/runtime/behavior.kdl:58-60`, `packages/ai/CHANGELOG.md:188`). No `cloudcode-pa`, `loadCodeAssist` or daily/sandbox host exists in the source any more (grep over `PA`, `PC` and `packages/coding-agent/src` found only changelog and icon references). The replacement is `antigravity-cli`, which runs Google's own `agy` binary over ACP.

## A. Provider breadth

### A1. Providers

There are 114 auth rule files and 102 catalog provider files (`RULES/auth/*.kdl`, `RULES/providers/*.kdl` with `default-model`). Env vars are from `docs/providers.md:94-194`; base URLs are from `PC/provider-models/openai-compat.ts` at the line given. "†" marks providers I believe pi lacks; that is from memory of pi, not checked in this tree.

I did not write one row per provider for the roughly 60 plain API-key hosts; they are in the grouped table after this one.

| Provider id | Wire API | Base URL | Env var | Login kind |
|---|---|---|---|---|
| `anthropic` | anthropic-messages | `api.anthropic.com` (`:5271`) | `ANTHROPIC_OAUTH_TOKEN`, `ANTHROPIC_API_KEY` | OAuth code + PKCE; 1-year token variant; API key |
| `openai` | openai-responses | `api.openai.com/v1` (`:884`) | `OPENAI_API_KEY` | API key |
| `openai-codex` | openai-codex-responses | `chatgpt.com/backend-api` (`PC/wire/codex.ts:5`) | `OPENAI_CODEX_OAUTH_TOKEN` | OAuth code + PKCE; device variant |
| `azure` | azure-openai-responses | user resource | `AZURE_OPENAI_API_KEY` | API key |
| `google` | google-generative-ai | `generativelanguage.googleapis.com/v1beta` (`:5274`) | `GEMINI_API_KEY` | API key |
| `google-vertex` | google-vertex (also anthropic / openai-completions per model, `:5164-5185`) | `{location}-aiplatform.googleapis.com` | `GOOGLE_CLOUD_API_KEY` or ADC | ADC file, service account, metadata server |
| `antigravity-cli` † | antigravity-acp | none: subprocess `agy acp` | none | runs `agy acp --login`, exports the Google grant |
| `amazon-bedrock` | bedrock-converse-stream | `bedrock-runtime.{region}.amazonaws.com` | `AWS_BEARER_TOKEN_BEDROCK`, AWS chain | SigV4 or bearer |
| `bedrock-mantle` † | openai-responses | `bedrock-mantle.{region}.api.aws/openai/v1` (`:3220`) | same | SigV4 or bearer |
| `github-copilot` | openai-completions, plus responses and anthropic per model | `api.githubcopilot.com` (`:5094`) | `COPILOT_GITHUB_TOKEN` | OAuth device |
| `cursor` † | cursor-agent | `api2.cursor.sh` (`PC/wire/cursor.ts:8`) | `CURSOR_ACCESS_TOKEN` | browser deep link + poll |
| `kiro` † | kiro-api | `runtime.{region}.kiro.dev` (`PC/wire/kiro.ts:38`) | `KIRO_API_KEY`, `KIRO_API_REGION` | AWS OIDC device, social device, `ksk_` key |
| `devin` † (`devin-cli`, `devin-windsurf` store as `devin`) | devin-agent | `api.devin.ai` | `DEVIN_API_KEY` | OAuth code + PKCE; adopt CLI file; Windsurf sign-in |
| `factory-droid` † | factory-droid-agent | `api.factory.ai`, `api.eu.factory.ai` (`PC/wire/factory-droid.ts:70-71`) | none | WorkOS device code |
| `gitlab-duo` † / `gitlab-duo-agent` † | anthropic or openai proxied / gitlab-duo-agent | `gitlab.com` | `GITLAB_TOKEN` | OAuth code + PKCE; PAT |
| `apple` † | apple-foundation-models | `local://apple-foundation-models` | none | local, keyless |
| `ollama` † / `ollama-cloud` † | openai-responses (implicit) / ollama-chat | `127.0.0.1:11434` / `ollama.com` (`:5418`) | `OLLAMA_API_KEY` / `OLLAMA_CLOUD_API_KEY` | local / key |
| `lm-studio` †, `llama.cpp` †, `vllm` † | openai-completions (llama.cpp: responses) | `127.0.0.1:1234/v1`, `:8080` | `LM_STUDIO_API_KEY`, `LLAMA_CPP_API_KEY`, `VLLM_API_KEY` | local, key optional |
| `openrouter` | openrouter | `openrouter.ai/api/v1` (`:2350`) | `OPENROUTER_API_KEY` | PKCE browser flow that mints a key; paste |
| `xai` / `xai-oauth` † | openai-responses | `api.x.ai/v1` | `XAI_API_KEY` / `XAI_OAUTH_TOKEN` | key / OAuth device |
| `zai` (+ `zai-coding-plan` † stored as `zai`), `zhipu-coding-plan` † | anthropic-messages + openai-completions | `api.z.ai/api/anthropic`, `.../api/coding/paas/v4` (`:5096-5099`); `open.bigmodel.cn/api/coding/paas/v4` | `ZAI_API_KEY`, `ZHIPU_API_KEY` | coding-plan key; ZCode-style OAuth that mints a key |
| `kimi-code` / `kimi-code-global` †, `moonshot` † | openai-completions or anthropic per model | `api.kimi.com/coding/v1`, `api.kimi.ai/coding/v1`, `api.moonshot.ai/v1` | `KIMI_API_KEY`, `KIMI_CODE_GLOBAL_API_KEY`, `MOONSHOT_API_KEY` | OAuth device; key |
| `minimax`, `minimax-cn`, `minimax-code` †, `minimax-code-cn` † | anthropic-messages | `api.minimax.io/anthropic`, `api.minimaxi.com/anthropic` (`:5354-5411`) | `MINIMAX_*_API_KEY` | token-plan key |
| `qwen-portal` †, `alibaba-coding-plan` †, `alibaba-token-plan` † | openai-completions | `portal.qwen.ai/v1`, `coding-intl.dashscope.aliyuncs.com/v1` | `QWEN_OAUTH_TOKEN`, `ALIBABA_*` | pasted token or key; token plan also takes a pasted browser Cookie header for quota |
| `muse-code` † / `meta` † | openai-responses | `api.meta.ai/v1` | none / `MODEL_API_KEY` | device code that mints a key / key |
| `mistral` | openai-completions | `api.mistral.ai/v1` | `MISTRAL_API_KEY` | key, or Vibe browser sign-in that mints a key |
| `snowflake` † | anthropic-messages | account URL `/api/v2/cortex` | `SNOWFLAKE_PAT` + `SNOWFLAKE_ACCOUNT` | OAuth (local-application client) |
| `cloudflare-ai-gateway` †, `cloudflare-workers-ai` † | anthropic / runner | `gateway.ai.cloudflare.com/v1/<acct>/<gw>/…` | `CLOUDFLARE_*` | multi-field key prompt |
| `opencode-zen`, `opencode-go` † | four APIs per model (`:5075-5081`) | `opencode.ai/inference[/go]` | `OPENCODE_API_KEY` | key |
| `vercel-ai-gateway`, `zenmux` †, `umans` †, `kilo` † | anthropic-messages / mixed / anthropic / completions | `ai-gateway.vercel.sh`, `zenmux.ai/api`, `api.code.umans.ai`, `api.kilo.ai/api/gateway` | `AI_GATEWAY_API_KEY`, `ZENMUX_API_KEY`, `UMANS_AI_CODING_PLAN_API_KEY`, `KILO_API_KEY` | key (kilo: device auth) |
| `perplexity` † (search tool, not a chat provider) | none | `www.perplexity.ai` | `PERPLEXITY_API_KEY` | macOS app session borrow, browser cookie, email OTP |

Plain API-key hosts (all †, except `groq`, `cerebras`, `huggingface`, which pi has). All are `openai-completions` unless noted, with env `<ID>_API_KEY` unless noted:

- **Inference hosts:** `groq`, `cerebras`, `sambanova`, `together`, `fireworks`, `firepass`, `deepinfra`, `novita`, `nvidia`, `huggingface` (`HF_TOKEN`), `baseten`, `chutes`, `gmi-cloud`, `coreweave` (`WANDB_API_KEY`), `modal`, `modular`, `scaleway`, `verda`, `siliconflow`, `siliconflow-cn`, `venice`, `synthetic`, `nanogpt`, `aimlapi`, `qianfan`, `stepfun`, `deepseek`, `inception`, `helmcode`, `coralbricks`, `arkanecloud`, `aiand`, `refuseless`, `yolo-auto`, `charm-hyper`, `wafer-serverless`, `otari`.
- **Responses-API hosts:** `sakana`, `abliteration`.
- **Gateways and plans:** `litellm`, `bifrost`, `cline-pass`, `commandcode` (three APIs by model family, `docs/providers.md:66`), `singularityapi-dev`, `singularityapi-tech`, `xiaomi` and `xiaomi-token-plan-{sgp,ams,cn}`.
- **Judge-only:** `liquid`, `nace`, `typesafe`.

Base URLs for these are at `PC/provider-models/openai-compat.ts:964-5940`.

### A2. How a provider is defined

| Layer | What it holds | Source |
|---|---|---|
| `RULES/providers/<id>.kdl` | Catalog entry (`default-model`, `env`, `base-url`, `discovery`, `seed` rows with `bundle=always/fallback/empty/never`) plus host quirks | `RULES/README.md:473-551` |
| `RULES/auth/<id>.kdl` | Display name, env fallback, declarative `login` (`oauth-code`, `device-code`, `api-key`, `custom hook=`), `refresh`, `store-as`, `login-warning` | `RULES/README.md:380-400` |
| `RULES/classes`, `taxonomy`, `runtime` | Model-line truths, identity, heuristics | `RULES/README.md:5-11` |
| `PC/compat/rules.json` | Compiled, committed output of `bun run gen:compat`; a test fails on drift | `RULES/README.md:17-26` |
| Code half | A model-manager factory per provider, nothing else | `PC/provider-models/descriptors.ts:1-10, 106-199` |
| Descriptor shape | `providerId`, `createModelManagerOptions`, `defaultModel`, `allowUnauthenticated`, `dynamicModelsAuthoritative`, `catalogDiscovery`, `skipCrossProviderReferenceFills` | `PC/provider-models/descriptor-types.ts:25-44` |
| Login engines | Generic interpreters for the KDL flows; hooks for the rest | `PA/registry/engine/{oauth-code,device-code,api-key,refresh}.ts`, `PA/registry/hooks/` |

A rule selects by `class`, `provider`, `on`, `on-api`, `family`, `revision`, `models`, `on-upstream` (`RULES/README.md:183-190`). It sets axes from a closed vocabulary in `PC/compat/axes.ts` (93 directives); unknown directives are compile errors (`RULES/README.md:206-214`).

### A3. Wire protocols

Line counts are from `wc -l`.

| API id | Adapter | Lines | Transport notes |
|---|---|---|---|
| anthropic-messages | `PA/providers/anthropic.ts` | 5293 | HTTP + SSE; own client, no SDK (`anthropic-client.ts`, 355) |
| openai-completions | `openai-completions.ts` | 3452 | HTTP + SSE |
| openai-responses | `openai-responses.ts` | 2107 (+ `openai-shared.ts` 4840) | HTTP + SSE; optional websocket (`responses-websocket-connection.ts`, 688) |
| openrouter | none | 0 | Dispatches to the responses adapter, or completions when `PI_OPENROUTER_RESPONSES=0` (`PA/stream.ts:539-558`) |
| openai-codex-responses | `openai-codex-responses.ts` | 4790 | Websocket first, SSE fallback |
| azure-openai-responses | `azure-openai-responses.ts` | 416 | Thin variant of responses |
| bedrock-converse-stream | `amazon-bedrock.ts` | 1712 | Bespoke: SigV4 (`aws-sigv4.ts`, 223) + `vnd.amazon.eventstream` (`aws-eventstream.ts`, 272); no AWS SDK (`amazon-bedrock.ts:1-8`) |
| google-generative-ai | `google.ts` | 55 (+ `google-shared.ts` 1394) | HTTP + SSE |
| google-vertex | `google-vertex.ts` | 149 | Thin variant of the above; own ADC code (`google-auth.ts`, 381) |
| google-interactions | `google-interactions.ts` | 847 | `…/interactions:createPerUserQuota` (`:58-63`); no provider rule references it |
| kiro-api | `kiro/stream.ts` | 527 (+ transform 365) | Bespoke: `x-amz-json-1.0` request, AWS event stream reply (`:28, 150`) |
| ollama-chat | `ollama.ts` | 787 | `/api/chat` NDJSON (`:593`) |
| cursor-agent | `cursor.ts` | 5280 (+ `agent.proto` 4565) | Bespoke: Connect-RPC protobuf over HTTP/2, HTTP/1 SSE fallback (`:997-1051`) |
| devin-agent | `devin.ts` | 977 (+ vendored protos) | Bespoke: Connect protobuf (`:315, 613`) |
| factory-droid-agent | `factory-droid.ts` | 815 (+ `gemini.ts` 642) | Wraps the anthropic/openai/gemini formats against Factory's proxy |
| gitlab-duo-agent | `gitlab-duo-workflow.ts` | 3163 | Bespoke: workflow websocket (`:44, 194`) |
| antigravity-acp | `antigravity-cli.ts` | 125 (+ `host.ts` 1098) | Bespoke: child process speaking ACP |
| apple-foundation-models | `apple-foundation-models.ts` | 401 | In-process Swift bridge (`:1-4`) |

### A4. Quirk fields

The key list sits at the head of `PC/models.json` (byte offset 0, about 150 keys); the directive table is `PC/compat/axes.ts`. Grouped, with one line each:

| Group | Fields | Meaning |
|---|---|---|
| Anthropic identity | `injectClaudeCodeInstruction`, `escapeBuiltinToolNames`, `allowAnthropicHeaderOverrides`, `officialEndpoint`, `firstPartyProvider`, `signingEndpoint` | Whether the Claude Code disguise applies on this host |
| Thinking replay | `replayUnsignedThinking`, `requiresThinkingEnabled`, `stripThinkingHistory`, `replayReasoningContent`, `includeEncryptedReasoning`, `reasoningOpaqueReplay`, `filterReasoningHistory` | What reasoning must or must not be resent |
| Reasoning request | `thinkingFormat`, `reasoningEffortMap`, `omitReasoningEffort`, `reasoningDisableMode`, `supportsReasoningEffort`, `disableReasoningWithTools`, `disableReasoningOnToolChoice` | How effort is expressed, and when it must be dropped |
| Tools | `disableStrictTools`, `toolStrictMode`, `supportsToolChoice`, `supportsForcedToolChoice`, `supportsNamedToolChoice`, `supportsParallelToolCalls`, `splitToolCalls`, `requiresToolResultId`, `requiresToolResultName`, `requiresMistralToolIds`, `usesOpenAIToolCallIdLimit`, `rejectRootObjectUnion`, `tool-call-name-charset`, `tool-call-name-max-length` | Schema strictness, id shape, tool-choice support |
| Message order | `foldUserAfterToolResult`, `requiresAssistantAfterToolResult`, `requiresAssistantContentForToolCalls`, `supportsDeveloperRole`, `supportsMultipleSystemMessages`, `supportsMidConversationSystem` | Turn-order rules of the host |
| Limits | `maxTokensField`, `alwaysSendMaxTokens`, `clampOutputToModelMax`, `omit-max-output-tokens`, `max-tokens-ceiling`, `request-body-byte-limit`, `inline-image-byte-budget`, `image-count-budget` | Output and body caps |
| Caching | `promptCacheMode`, `promptCacheMinimumTokens`, `promptCacheMaximumCheckpoints`, `supportsPromptCacheKey`, `supportsLongCacheRetention`, `cacheControlFormat` | Cache breakpoints and retention |
| Streaming | `supportsUsageInStreaming`, `streamIdleTimeoutMs`, `reasoningDeltasMayBeCumulative`, `emptyLengthFinishIsContextError`, `harmonyLeakMitigation`, `stripDeepseekSpecialTokens`, `supports-websockets` | Stream repair and timeouts |
| State | `storeResponses`, `supportsStore`, `connectionBoundNativeHistory`, `strictResponsesPairing` | Server-side storage behavior |
| Cost and context | `cost-patch`, `long-context-cost`, `service-tier-cost`, `time-based-cost`, `context-window-authoritative`, `limits-patch` | Pricing and window overrides (`RULES/README.md:216-230`) |

### A5. Model metadata

| Topic | Finding | Source |
|---|---|---|
| Bundled catalog | `PC/models.json`, 1.3 MB, single line, columnar | file size from `ls -la` |
| Generator | `bun scripts/generate-models.ts` (`gen:models`) | `packages/catalog/package.json:81` |
| Upstream reference | A zstd JSON catalog at `catalog.stencil.so` (the constant is still named `MODELS_DEV_URL`) | `PC/provider-models/openai-compat.ts:87`; `packages/catalog/scripts/generate-models.ts:273-277` |
| Per-provider discovery | Each provider's `/models` endpoint; an authoritative discovery replaces reference rows | `generate-models.ts:577-578`; `PC/discovery/openai-compatible.ts:142` |
| Runtime cache | SQLite `<agent-dir>/models.db`; TTL 2 h; non-authoritative retry 5 min; strategies `online`, `offline`, `online-if-uncached` | `PC/model-cache.ts:417`; `PC/model-manager.ts:18-24` |
| Bespoke discovery | Codex `/models?client_version=`, Cursor protobuf, Devin, Factory, GitLab, Kiro `ListAvailableModels` | `PC/discovery/*.ts`; `PC/wire/codex.ts:30-34` |
| Ollama | `/api/tags` for the list, `/api/show` for context length | `PC/provider-models/ollama.ts:94, 123` |
| LM Studio, llama.cpp | `/v1/models`; LM Studio also native `/api/v1/models` for loaded context | `docs/models.md:667-706` |
| Spoofed client versions | Pinned Claude Code and Codex versions are bumped by `bun run check-spoofed-versions --update` | `PA/providers/claude-code-fingerprint.ts:12-13`; `PC/wire/codex.ts:25-28` |

### A6. Custom and local providers

| Item | Finding | Source |
|---|---|---|
| File | `~/.omp/agent/models.yml` (or `.yaml`); a legacy `models.json` is migrated | `docs/models.md:18-33` |
| Provider fields | `baseUrl`, `apiKey`, `api`, `headers`, `authHeader`, `auth` (`apiKey`/`none`/`oauth`), `discovery`, `modelOverrides`, `models[]` | `docs/models.md:65-100, 438-441` |
| `apiKey` value | Env var name if set, else literal; `!cmd` runs a shell command | `docs/providers.md:70` |
| Allowed chat `api` | 8 of the 18: the HTTP-JSON ones only | `docs/models.md:349-358` |
| Discovery types | `ollama`, `llama.cpp`, `lm-studio`, `openai-models-list`, `proxy`, `litellm`, `openrouter` | `docs/models.md:440` |
| Example | Keyless local proxy with `auth: none` | `docs/providers.md:412-425` |

## B. Logins

### B7. API key resolution

| Order | Source | Citation |
|---|---|---|
| 1 | Runtime override (`--api-key`) | `PA/auth/cascade.ts:173, 241-243` |
| 2 | `models.yml` `apiKey` (beats stored OAuth on purpose) | `docs/providers.md:36` |
| 3 | Stored OAuth, refreshed, ranked and rotated | `docs/providers.md:37` |
| 4 | Key saved by `/login` | `docs/providers.md:38` |
| 5 | Extension config fallback | `PA/auth/cascade.ts:116-118` |
| 6 | Env var, including four `.env` files | `PA/env-api-key.ts:30-59`; `docs/providers.md:228-234` |
| 7 | Other stored API key | `docs/providers.md:41` |

Env names come from the provider KDL `env` line; computed resolvers cover Foundry, the AWS chain and Vertex ADC (`PA/registry/hooks/env.ts:23-38`).

### B8. OAuth and subscription logins

**Anthropic Claude Pro/Max**

| Aspect | Finding | Source |
|---|---|---|
| Flow | Auth code + PKCE, local callback on port 54545 `/callback`, or pasted code | `RULES/auth/anthropic.kdl:6-18` |
| URLs | Authorize `claude.ai/oauth/authorize`; token `api.anthropic.com/v1/oauth/token` (JSON) | `anthropic.kdl:9, 19` |
| Scopes | Six: `org:create_api_key`, `user:profile`, `user:inference`, `user:sessions:claude_code`, `user:mcp_servers`, `user:file_upload` | `anthropic.kdl:13-14` |
| Client id | `anthropic.kdl:8`, base64 ("so secret scanners stay quiet", `:7`); no secret | — |
| Stored | access, refresh, expires, refresh-expires, account id, email, org id and name, scope | `anthropic.kdl:22-34` |
| Refresh | `platform.claude.com/v1/oauth/token`, with an axios User-Agent, 5 minutes before expiry; `invalid_grant` ends the login | `anthropic.kdl:39-58` |
| Grant lifetime | About 30 days regardless of rotation | `PA/registry/oauth/anthropic-constants.ts:1-13` |
| 1-year variant | Sends `expires_in`; stores no refresh token | `RULES/auth/anthropic-long-lived.kdl:9-45` |
| Request URL | `/v1/messages?beta=true` | `PA/providers/anthropic.ts:1767` |
| Headers | `Authorization: Bearer`, `User-Agent: claude-cli/<ver> (external, cli)`, `x-app: cli`, `anthropic-dangerous-direct-browser-access`, `X-Stainless-*`, `X-Claude-Code-Session-Id`, per-turn `x-claude-code-*` | `PA/providers/anthropic-headers.ts:252-270, 340-357`; `claude-code-fingerprint.ts:37-39` |
| Betas | Claude Code's list in its order, starting `claude-code-20250219`, `oauth-2025-04-20` | `anthropic-headers.ts:125-153` |
| System prompt | Block 0 is an `x-anthropic-billing-header:` line; block 1 is the Claude Code identity line | `anthropic.ts:3088-3095`; `claude-code-fingerprint.ts:85-87` |
| Billing attestation | A version suffix hashed from the first user message, and a `cch` value computed over the body and patched in before send; salt and seed are plain constants at `anthropic.ts:457, 464` | `anthropic.ts:452-501` |
| Tool names | Prefixed with `_` on the wire, except four built-ins | `claude-code-fingerprint.ts:80`; `anthropic-identity.ts:148-160` |
| `metadata.user_id` | JSON of `device_id`, `account_uuid`, `session_id`; rebound when a pooled credential rotates | `anthropic-identity.ts:91-146` |
| TLS | Node's default cipher list via a custom https fetch | `anthropic-http-options.ts:13, 108-131`; `cowork-fetch.ts:1-4` |
| Version drift | Adopts the minimum version from a `claude_code_version_too_old` rejection | `claude-code-fingerprint.ts:52-77` |

**OpenAI Codex / ChatGPT**

| Aspect | Finding | Source |
|---|---|---|
| Flow | Auth code + PKCE, callback `localhost:1455/auth/callback`, fallback port 1457 only | `RULES/auth/openai-codex.kdl:4-18` |
| URLs | `auth.openai.com/oauth/authorize` and `/oauth/token` (form) | `openai-codex.kdl:6, 19` |
| Scopes | `openid profile email offline_access api.connectors.read api.connectors.invoke`; authorize param `originator` is `omp` | `openai-codex.kdl:7-13` |
| Client id | `openai-codex.kdl:5`, plain | — |
| Device variant | `auth.openai.com/api/accounts/deviceauth/usercode` and `/token`; user page `/codex/device` | `PA/registry/oauth/openai-codex.ts:19-22` |
| Account id | `chatgpt_account_id` claim of the access or id token | `openai-codex.ts:53-71`; `PC/wire/codex.ts:95-102` |
| Refresh | Same token URL, with a `refresh_reason` param | `openai-codex.kdl:27-33` |
| Request URL | `chatgpt.com/backend-api/codex/responses` | `PA/providers/openai-codex-responses.ts:4347-4353` |
| Websocket | Yes, by default: the same URL with the scheme changed to `wss://`; `OpenAI-Beta: responses_websockets=2026-02-06` on the handshake only; SSE fallback; `PI_CODEX_WEBSOCKET` overrides | `openai-codex-responses.ts:3453-3468, 4268-4273`; `PA/utils/websocket.ts:2-10`; `PC/wire/codex.ts:69` |
| Headers | `chatgpt-account-id`, `originator: omp`, `version`, `User-Agent: omp/<ver>`, `session-id`, `x-client-request-id`, `x-codex-routing-hint`, residency, `x-codex-window-id`, turn metadata | `openai-codex-responses.ts:4233-4312`; `packages/utils/src/dirs.ts:38` |
| Body | `store: false`, `parallel_tool_calls: false`, `include: reasoning.encrypted_content`; `instructions` moved into a leading developer message | `PA/providers/openai-codex/request-transformer.ts:373-385, 416, 451, 578-580` |
| Attestation | On Apple-silicon macOS, sends `x-oai-attestation` built from an Apple DeviceCheck token under Codex's bundle id | `packages/coding-agent/src/live/attestation.ts:3, 82-91` |

**GitHub Copilot**

| Aspect | Finding | Source |
|---|---|---|
| Flow | Device code at `https://<domain>/login/device/code` and `/login/oauth/access_token`; scope `read:user` | `PA/registry/oauth/github-copilot.ts:47, 92-104` |
| Client id | Two, plain, at `github-copilot.ts:35-36`: OpenCode's app on github.com, the Copilot CLI app on enterprise hosts (reason at `:1-12`) | — |
| Token exchange | None. The GitHub token is the bearer; expiry is set 10 years out | `github-copilot.ts:217-237` |
| Base URL | `api.githubcopilot.com`, or `endpoints.api` from `copilot_internal/user`, or `copilot-api.<enterprise>` | `PC/wire/github-copilot.ts:201-220, 275-280` |
| Headers | `User-Agent` and `Editor-Version: copilot/<ver>`, `Copilot-Integration-Id: copilot-developer-cli`, `Openai-Intent`, `X-GitHub-Api-Version`, `X-Initiator`, `X-Interaction-Type`, `Copilot-Vision-Request` | `PC/wire/github-copilot.ts:10-53`; `PA/providers/github-copilot-headers.ts:372-381` |
| Chat identity | Chat defaults to `copilot-chat`, with a one-shot retry as the CLI id, because some orgs block CLI clients | `PC/wire/github-copilot.ts:27-36` |
| Model enablement | POST `/models/<id>/policy` for every model after login | `github-copilot.ts:251-302` |

**Google**

| Provider | Finding | Source |
|---|---|---|
| Gemini CLI, Antigravity (Code Assist) | Removed. Antigravity was paused first "since Google may restrict accounts" | `packages/catalog/CHANGELOG.md:241, 467`; `packages/ai/CHANGELOG.md:188` |
| `antigravity-cli` | omp downloads `agy` from Google's manifest (or `PI_AGY_PATH`), runs `agy acp --login` in a private directory, scrapes the `accounts.google.com` URL, exports the grant to its own store | `PA/providers/antigravity-cli/binary.ts:1, 29-31`; `PA/registry/oauth/antigravity-cli.ts:1, 160-180` |
| Its refresh | `oauth2.googleapis.com/token` with agy's client id (plain, `credentials.ts:23`) and client secret (base64, `credentials.ts:24`) | `PA/providers/antigravity-cli/credentials.ts:215-236` |
| Vertex | ADC only: env file, gcloud user file, metadata server; service account, authorized user, impersonation | `PA/providers/google-auth.ts:7-9, 23-57` |

**Others**

| Provider | Flow, endpoints, request identity | Client id location | Source |
|---|---|---|---|
| Cursor | Browser to `cursor.com/loginDeepControl` with a PKCE challenge and uuid; poll `api2.cursor.sh/auth/poll`; refresh at `/oauth/token`. Headers `x-cursor-client-type: cli`, `x-cursor-client-version`, `x-ghost-mode` | `PA/registry/oauth/cursor.ts:11`, plain | `cursor.ts:7-9, 30-44, 131`; `PC/wire/cursor.ts:27-30` |
| Kiro / Amazon Q | (a) Registers a public OIDC client named "Kiro CLI" at `oidc.<region>.amazonaws.com`, then device grant; (b) social device flow at `prod.us-east-1.auth.desktop.kiro.dev`; (c) `ksk_` key. Scopes `codewhisperer:*`. Refresh at the OIDC `/token` or the social `/refreshToken`. Headers copy kiro-cli 3.2.0 AWS SDK user agents | Dynamic; id and secret stored in the credential row (`PA/registry/oauth/types.ts:45-46`) | `PA/registry/oauth/kiro.ts:47-52, 225-267, 391-415`; `PC/wire/kiro-cli.ts:2, 87-131` |
| Qwen | No OAuth flow: paste a token or key, validated against `portal.qwen.ai/v1` | none | `RULES/auth/qwen-portal.kdl:3-8` |
| Kimi Code | Device code at `auth.kimi.com` or `auth.kimi.ai`. Requests send `User-Agent: KimiCLI/<omp version>`, `X-Msh-*` device headers and a persisted device id | `RULES/auth/kimi-code.kdl:5`, plain | `kimi-code.kdl:4-18`; `PA/registry/oauth/kimi.ts:32-72` |
| z.ai coding plan | Key paste; or ZCode's auth-code flow (no PKCE) using a `zcode://` redirect that omp registers temporarily, then mints a durable key | `RULES/auth/zai-coding-plan.kdl:5`, plain | `zai-coding-plan.kdl:4-33`; `PA/registry/oauth/zai.ts:1-10` |
| MiniMax | Token-plan key paste, validated on `api.minimax.io/anthropic` | none | `RULES/auth/minimax-code.kdl:3-8` |
| OpenRouter | PKCE with no client registration; callback port 54549; exchange at `/api/v1/auth/keys` returns a durable key | none | `RULES/auth/openrouter.kdl:3-31` |
| xAI Grok | Device code at `auth.x.ai/oauth2/device/code`; token endpoint from OIDC discovery, pinned to `*.x.ai`; requests go to `api.x.ai/v1` as `omp/<ver>` | `RULES/auth/xai-oauth.kdl:7`, plain | `xai-oauth.kdl:6-28`; `PA/registry/oauth/xai-oauth.ts:9-12, 22-30`; `PA/providers/openai-shared.ts:393-395` |
| Perplexity | Reads the legacy Mac app's `authToken` via `defaults read`; or host-browser cookie; or email OTP against `www.perplexity.ai/api/auth/*`; sends the Mac app's user agent | none | `PA/registry/oauth/perplexity.ts:12-13, 76-89, 127-227` |
| Devin | Auth code + PKCE at `app.devin.ai/auth/cli/continue`, port 59653 | none | `RULES/auth/devin.kdl:4-31` |
| Factory Droid | WorkOS device code | `RULES/auth/factory-droid.kdl:6`, plain | `factory-droid.kdl:5-27` |
| GitLab Duo | Auth code + PKCE; the agent variant uses GitLab's VS Code app and a pasted `vscode://` callback | `RULES/auth/gitlab-duo.kdl:7`, `gitlab-duo-agent.kdl:6`, plain | `gitlab-duo-agent.kdl:5-18` |
| Muse Code (Meta) | Device code at `auth.meta.com`, then mints a key | `RULES/auth/muse-code.kdl:6`, plain | `muse-code.kdl:5-28` |
| Mistral | Vibe CLI's browser sign-in mints a normal API key | none | `PA/registry/oauth/mistral-vibe.ts:1-10` |
| Snowflake | OAuth with the built-in local-application client | `PA/registry/oauth/snowflake.ts:9`, plain | `docs/providers.md:208` |

Refresh tokens bound to a device key (DPoP, RFC 9449) are supported (`PA/registry/oauth/dpop.ts:1-9`).

### B9. Other tools' credential files

| Source | Read? | Citation |
|---|---|---|
| `~/.codex/auth.json`, `~/.claude/.credentials.json`, macOS Keychain "Claude Code-credentials", `~/.gemini/oauth_creds.json`, `gh` `hosts.yml`, Cursor sqlite | No reads found in `PA`, `PC`, `packages/coding-agent/src` or `packages/utils/src`. The paths appear only in a list of secret files to protect and a cache fingerprint | `packages/coding-agent/src/exec/file-change-privacy.ts:85-124`; `packages/coding-agent/src/tools/github-cache.ts:270-272` |
| Devin CLI `credentials.toml` | Yes, adopted as a `devin` key | `PA/registry/oauth/devin-cli.ts:1-5, 27-39` |
| Perplexity Mac app defaults | Yes | `PA/registry/oauth/perplexity.ts:76-89` |
| CLIProxyAPI-style JSON | Yes, by explicit `omp auth-broker import` (`claude`→`anthropic`, `codex`→`openai-codex`) | `docs/auth-broker-gateway.md:65` |
| gcloud ADC, `~/.aws` profiles and SSO cache | Yes | `PA/providers/google-auth.ts:89-96`; `PA/providers/aws-credentials.ts:450` |
| `agy` | Run with a private directory; "never swaps the user's global agy/keychain account" | `RULES/auth/antigravity-cli.kdl:1-4` |

### B10. Usage and quota readers

| Provider | Source of limits | Citation |
|---|---|---|
| Anthropic | `GET /api/oauth/usage` with the OAuth beta; response headers `anthropic-ratelimit-unified-<window>-utilization` and `-reset` | `PA/usage/claude.ts:205-216, 755-770` |
| Codex | `chatgpt.com/backend-api/wham/usage`; headers `x-codex-primary-*` and `x-codex-secondary-*` (`used-percent`, `window-minutes`, `reset-at`) | `PA/usage/openai-codex.ts:30`; `PA/providers/openai-codex/response-handler.ts:53-60` |
| Copilot | `api.github.com/copilot_internal/user`; billing API for premium requests | `PA/usage/github-copilot.ts:191, 205` |
| Cursor | `DashboardService/GetPlanInfo`, `cursor.com/api/usage-summary`, legacy `/auth/usage` | `PA/usage/cursor.ts:64, 563, 587` |
| Kiro | `AmazonCodeWhispererService.GetUsageLimits` | `PA/usage/kiro.ts:2, 222` |
| z.ai | `/api/monitor/usage/quota/limit`, `/model-usage` | `PA/usage/zai.ts:15-17` |
| Kimi | `/coding/v1/usages` | `PA/usage/kimi.ts:272` |
| xAI Grok | `cli-chat-proxy.grok.com/v1/billing` | `PA/registry/oauth/xai-oauth.ts:12-14` |
| Factory | `/api/billing/limits` | `PA/usage/factory-droid.ts:133` |
| Alibaba token plan | Console JSON API using the pasted browser cookie | `PA/usage/alibaba-token-plan.ts:18-27` |
| Others | OpenCode Go `/zen/go/v1/usage`, Synthetic `/v2/quotas`, Umans `/v1/usage`, ClinePass `/users/me/plan/usage-limits`; also Devin, MiniMax, Muse, Venice, LiteLLM, Ollama, Charm, Command Code | `PA/usage/registry.ts:3-23` and each file's head |

Reports are cached 5 minutes with ±25% jitter; the last good value is kept 24 hours (`docs/auth-broker-gateway.md:265-267`; `PA/auth/sqlite-credential-store.ts:53`).

### B11. Several credentials

- **Pool:** one row per provider and identity; Anthropic and Codex key identity by organization, so one email can hold two accounts (`docs/providers.md:37`; `RULES/auth/anthropic.kdl:3`).
- **Affinity:** a session pins its account while warm; pins persist so other processes resume them (`PA/auth/affinity.ts:1-30`; `PA/auth/select.ts:159-196`).
- **Blocks:** stored in `auth_credential_blocks`, keyed by credential, provider key and scope; a block lasts to the reset time in the 429 (`PA/auth/sqlite-credential-store.ts:1230-1238`; `PA/auth/blocks.ts:1-10`).
- **Ranking:** per-provider strategies use the usage report; an account whose allowance is spent is marked as drawing on paid overage (`PA/usage/registry.ts:26-83`; `PA/auth/rank.ts:1-30`).

### B12. Terms of service, bans, risk

| Text | Source |
|---|---|
| "Paused Google Antigravity, since Google may restrict accounts that use it outside its own apps" | `packages/catalog/CHANGELOG.md:467` |
| "Resumed Google Antigravity behind a login warning instead of pausing it" | `packages/catalog/CHANGELOG.md:434` |
| "Removed the paused Google Antigravity provider (`google-antigravity`) and the Gemini CLI Cloud Code Assist transport (`google-gemini-cli`)." | `packages/ai/CHANGELOG.md:188` |
| "Google explicitly supports ACP-compatible editors, but its guidance on third-party coding agents is inconsistent. This provider uses the official agy CLI over ACP with your Antigravity login." | `RULES/auth/antigravity-cli.kdl:8` |
| Login prompt: "use at your own risk … Type \"yes\" to accept the risk and continue"; code comment: "a login the provider's own terms put at risk" | `PA/auth/oauth.ts:88-96` |
| "`auth.unpausedProviders` … to re-enable paused providers such as Google Antigravity at your own risk" | `packages/coding-agent/CHANGELOG.md:1327` |
| A `disabled` auth rule pauses a provider everywhere while keeping stored logins | `packages/ai/CHANGELOG.md:506` |
| Copilot: enterprise orgs "block the CLI app's broad historic grant" | `PA/registry/oauth/github-copilot.ts:4-9` |

No comparable warning exists on the Anthropic or Codex logins. The only `login-warning` in the auth rules is the Antigravity one.

## C. Secrets

### C13. Token storage

| Aspect | Finding | Source |
|---|---|---|
| File | `~/.omp/agent/agent.db` (SQLite, WAL); directory 0700, file chmod 0600, chmod failure ignored | `docs/providers.md:43`; `PA/auth/sqlite-credential-store.ts:672-682, 1050` |
| Table | `auth_credentials(id, provider, credential_type, data, salt, disabled_cause, identity_key, created_at, updated_at)` | `sqlite-credential-store.ts:1206-1217` |
| Other tables | `auth_credential_blocks`, `auth_credential_refresh_leases`, `auth_change_revision`, `usage_history`, `clients`, `client_usage`, `cache` | `sqlite-credential-store.ts:1021-1026, 1058-1110, 1230-1247` |
| Cipher | AES-256-GCM on the `data` column; per-row 16-byte salt; HKDF-SHA256 derives the key and nonce from a 32-byte master key | `PA/auth/credential-cipher.ts:1-12, 56-82` |
| Master key | OS vault via `Bun.secrets`, service `sh.omp.agent`, name `credential-key`; one key per machine | `credential-cipher.ts:28, 139-159` |
| No vault | Rows stay plaintext. Headless hosts (SSH, CI, Linux without a display) never use the vault; unsigned macOS builds skip it to avoid password prompts | `credential-cipher.ts:8-10, 88-99, 172-177` |
| Moving machines | `omp auth key` prints the key; `omp auth key -` installs one and re-seals | `docs/providers.md:47` |

### C14. Broker and gateway

| Aspect | Finding | Source |
|---|---|---|
| Broker | HTTP on `127.0.0.1:8765`; bearer token in a 0600 file; holds the store; sweeps every 60 s and refreshes tokens within 5 minutes of expiry | `docs/auth-broker-gateway.md:5, 59` |
| What a client gets | A snapshot with access tokens and API keys; every refresh token is replaced by a sentinel. Clients ask `POST /v1/credential/:id/refresh` | `docs/auth-broker-gateway.md:3, 43, 76-78` |
| Sync | SSE stream of deltas, or long poll with a generation ETag (wait up to 30 s) | `docs/auth-broker-gateway.md:74-77, 107-124` |
| Client cache | Encrypted file, key = SHA-256 of the broker token, TTL 1 h; lets a client start while the broker is down | `docs/auth-broker-gateway.md:284-288` |
| Gateway | A broker client that proxies chat, messages, responses and media routes, so clients hold no provider token. Per-client tokens are stored as SHA-256 digests with model and account grants; the file is re-read every 10 s | `docs/auth-broker-gateway.md:5-6, 165, 172-194` |
| Transport security | Left to the operator | `docs/auth-broker-gateway.md:9` |

Concurrent refresh without the broker (`PA/auth/refresh.ts`):

| Mechanism | Detail | Lines |
|---|---|---|
| In-process | One in-flight promise per credential id | `refresh.ts:172-176` |
| Cross-process | A lease row per credential in `auth_credential_refresh_leases` (owner, expiry); TTL 15 s, renewed every 5 s, waiters poll every 50 ms | `refresh.ts:64-67`; `sqlite-credential-store.ts:611-638` |
| Re-read | The row is re-read before and again after taking the lease; a token a peer just rotated is adopted, not re-exchanged | `refresh.ts:475-477, 502-504, 606` |
| Save | Compare-and-set against the data that was read | `refresh.ts:689-690`; `sqlite-credential-store.ts:1964-1986` |
| After the exchange | The caller stops waiting at 10 s, but the exchange runs on (backstop 60 s) and the save is retried for 60 s, because the old refresh token is already spent | `refresh.ts:68-86` |
| Stalled owner | A process that takes over a lapsed lease and gets the refresh token rejected hands the lease back and fails as transient; it does not disable the login, because the stalled owner may still be saving the successor | `refresh.ts:88-91, 772-800` |
| Shutdown | Exit waits up to 125 s for in-flight refreshes | `refresh.ts:92-98`; `docs/auth-broker-gateway.md:60` |
| Re-mint cooldown | A token minted in the last 5 minutes is reused on auth recovery | `refresh.ts:56-63` |

When the server rotates the refresh token and two processes race: the lease makes one of them exchange; the other waits, re-reads and adopts. If the winner dies after the exchange but before the save, the token is lost and the login needs redoing; the long save window and shutdown wait exist to narrow that gap.

## Not checked

- Whether pi lacks the providers marked †; that is from memory, not from a pi tree.
- The contents of `models.json` and `rules.json` beyond their headers; no per-provider model counts.
- Base URLs for the hosts listed only by id in the grouped list (line range given, not each line).
- `PA/auth-broker/*.ts` and `PA/auth-gateway/*.ts` code: section C14 on the broker and gateway rests on the doc, apart from the refresher header and the usage TTL constant.
- `PA/registry/oauth/callback-server.ts` (bind address, state checks) and the generic engines.
- `PA/auth/select.ts`, `rotation.ts`, `resets.ts` in detail; B11 leans on file headers and the existing note.
- Devin, GitLab Duo, Factory, Snowflake, Kilo, Xiaomi and Cloudflare request-time headers.
- Which provider, if any, uses `google-interactions`; no rule file names it.
- Whether the Anthropic TLS options amount to real fingerprint mimicry; only the cipher-list line was read.
- The Kiro social client id and the `kiroCliOidcHeaders` values.

## Things that surprised me

- The Gemini CLI and Antigravity Code Assist logins are gone; the project paused, resumed with a warning, then removed them over account-restriction risk.
- The Anthropic disguise goes well past headers: a computed billing attestation patched into the body, per-turn attribution headers, a derived device id, and adopting a newer Claude Code version when the server demands one.
- Codex is the opposite: omp identifies honestly (`originator: omp`, `omp/<ver>`), yet on Apple-silicon Macs it sends a DeviceCheck attestation under Codex's bundle id.
- Copilot needs no session-token exchange here; the GitHub OAuth token is the bearer, and the github.com login uses OpenCode's OAuth app.
- The Antigravity path downloads and runs Google's binary, and ships that binary's client secret (base64) to refresh tokens itself.
- Login flows are data: most are a KDL block read by three generic engines, with hooks only for the odd ones.
- Encryption at rest is off on any headless host, so over SSH, in CI and on display-less Linux tokens are plaintext in a 0600 file.
- The refresh code treats "exchanged but not yet saved" as the main hazard and spends most of its complexity there.

---
Collected from `references/oh-my-pi` by a research helper on 2026-12-06. Unreviewed: the providers-and-logins study checks it and builds on it.
