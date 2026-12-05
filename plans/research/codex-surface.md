# Codex surface — app-server protocol + tools, and a pi comparison

Exact inventory. All paths relative to `references/codex/codex-rs/`. v1 (`app-server-protocol/src/protocol/v1.rs`) ignored per task; `initialize` re-uses v1 types. Experimental marking = the `#[experimental("…")]` attribute in `common.rs`. Wire method names are the `"…"` strings in `common.rs` (`client_request_definitions!` at common.rs:530, `server_request_definitions!` at :1952, `server_notification_definitions!` at :2100). One name could not be traced to a definition site and is marked.

## 1. App-server methods

### 1.1 Initialize and config (client → server requests)

| Method (wire) | Does | Params (main) | Response | Experimental | Path |
|---|---|---|---|---|---|
| `initialize` | Handshake: client info + capability opt-ins (`experimentalApi`, `requiredHumanApproval`, `optOutNotificationMethods`, MCP extensions) | `clientInfo{name,title,version}`, `capabilities` | `userAgent`, `$CODEX_HOME` path, more | — | common.rs:531, v1.rs:29-78 |
| `config/read` | Effective config (optionally per-cwd layers) | `includeLayers`, `cwd` | config value tree | — | common.rs:~1470, v2/config.rs:392 |
| `config/value/write` | Write one config key | `keyPath`, `value`, `mergeStrategy`, `filePath`, `expectedVersion` | ok | — | v2/config.rs:1211 |
| `config/batchWrite` | Multiple edits, optional hot-reload | `edits[]`, `filePath`, `expectedVersion`, `reloadRuntimeSettings` | ok | — | v2/config.rs:1225 |
| `configRequirements/read` | Config schema requirements | — | requirements | — | common.rs tests:2689 |
| `config/mcpServer/reload` | Re-scan MCP servers | `{}` | `{}` | — | v2/mcp.rs:313 |
| `externalAgentConfig/detect`, `/import`, `/import/recordHistory`, `/import/readHistories` | Detect+import other agents' configs | `includeHome`, `cwds` | detection/import results | — | v2/config.rs:1018 |
| `server/diagnostics` | Process-local, content-free diagnostics | — | diagnostics | **exp** | common.rs:538 |
| `windowsSandbox/setupStart`, `windowsSandbox/readiness` | Prepare Windows sandbox | `mode`, `cwd` | setup result | — | v2/windows_sandbox.rs:45 |

### 1.2 Threads (client → server)

| Method | Does | Params | Response | Exp | Path |
|---|---|---|---|---|---|
| `thread/start` | New thread | `useSearchMcp` (exp), `model`, `modelProvider`, cwd/env, more | `thread`, `model`, `modelProvider`, `serviceTier`, `disabledPluginIds` | — | v2/thread.rs:64,200 |
| `thread/resume` | Resume persisted thread | `threadId`, `useSearchMcp` (exp), history overrides (UNSTABLE) | thread+turns | — | v2/thread.rs:383 |
| `thread/fork` | Fork a thread at a point | `threadId`, `useSearchMcp` (exp) | new thread | — | v2/thread.rs:583 |
| `thread/archive` / `thread/unarchive` | Archive/unarchive | `threadId` | ok | — | v2/thread.rs:765 |
| `thread/delete` | Delete (+exp saved side chats) | `threadId`, `savedSideChatIds` (exp) | ok | partially | v2/thread.rs:777 |
| `thread/unsubscribe` | Stop following thread updates | `threadId` | ok | — | v2/thread.rs:793 |
| `thread/name/set` | Rename | `threadId`, `name` | ok | — | v2/thread.rs:856 |
| `thread/list` | List persisted threads, paginated | `includeAttachedThreads`, `currentAccountOnly`, `cursor`, filters | `data[]`, `readStates` (exp), `nextCursor` | partially | v2/thread.rs:1490,1676 |
| `thread/loaded/list` | Threads currently in memory | `cursor`, `limit` | ids | — | v2/thread.rs:1801 |
| `thread/read` | Read a thread | `threadId`, `includeTurns` (deprecated full hydration) | `thread`, `readState` (exp) | partially | v2/thread.rs:1847 |
| `thread/turns/list` | Page turns | `threadId`, `cursor`, `limit`, `sortDirection` | `data[]` (Turn), cursors | — | v2/thread.rs:1984,2003 |
| `thread/items/list` | Page items | `threadId`, `turnId?`, `cursor` (item anchor), `sortDirection` | `data[]` (ThreadItemEntry), `nextCursor`, `backwardsCursor` | — | v2/thread.rs:2018,2125 |
| `thread/items/read` | Read item content | item ids | item contents | **exp** | common.rs (list) |
| `thread/search`, `/stream`, `/cancel`, `/stream/cancel`, `thread/searchOccurrences` | Search history | query, cursors | results + `thread/search/partial` notifs | **exp** | v2/thread.rs:1589 |
| `thread/metadata/update` | Patch metadata (project id, git info) | `threadId`, `projectId` (exp) | ok | partially | v2/thread.rs:1106 |
| `thread/goal/set` / `goal/get` / `goal/clear` | Thread goal (objective+status) | `threadId`, `objective`, `status`, `origin` | goal | — | v2/thread.rs:931 |
| `thread/queue/add,list,update,delete,reorder,start` | Queued user input for the thread | queue entries | queue state | **exp** | common.rs list |
| `thread/attachment/add,list,remove`, `thread/attachmentOwner/list` | Attachments (type, identityKey, payload JSON) | `threadId`, `attachmentType`, `identityKey`, `payload` | ok/list | — | v2/thread_attachment.rs:26 |
| `thread/section/move`, `threadSection/create,update,delete,list` | Organize threads into sections | `threadId`, section ids | ok/list | — | v2/thread.rs:1173,1404 |
| `thread/settings/update` | Per-thread settings | settings patch | ok | **exp** | common.rs list |
| `thread/memoryMode/set`, `thread/memory/read`, `memory/status`, `memory/reset` | Memory feature | `threadId`, mode | status | **exp** | v2/memory.rs:37 |
| `thread/sample`, `thread/sample/cancel` | Sample the model without committing a turn (provisional deltas via `thread/sample/textDelta`) | `threadId`, `expectedTurnId`, `allowInProgressTurn`, `prompt` | sample result | **exp** | v2/thread_sample.rs:15 |
| `thread/prediction/request` | Prediction updates | — | — | **exp** | v2/thread_prediction.rs |
| `thread/compact/start` | Start compaction | `threadId` | ok | — | v2/thread.rs:1260 |
| `rollout/compress` | Compress rollout storage | `()` | `{}` | **exp** | common.rs:775 |
| `thread/revert` | Drop a turn and everything after | `threadId`, `beforeTurnId` | ok | — | v2/thread.rs:1375 |
| `thread/inject_items` | Append raw Responses items to history | `threadId`, `items[]` | ok | — | v2/thread.rs:1942 |
| `thread/shellCommand` | Run a shell one-liner on the *server host*, unsandboxed (pipes/redirects preserved) | `threadId`, `command`, `timeoutMs` | output | — | v2/thread.rs:1272 |
| `thread/approveGuardianDeniedAction` | Human overrides a guardian denial | `threadId`, `event` (GuardianAssessmentEvent) | ok | — | v2/thread.rs:1295 |
| `thread/guardianReview` | Dry-run guardian assessment of a tool call | `threadId`, `toolCall`, `rootEvidence` | assessment | **exp** | v2/thread.rs:1877 |
| `thread/backgroundTerminals/list,clean,terminate` | Manage background PTY sessions | `threadId` | list | **exp** | v2/thread.rs:1347 |
| `thread/prepareApprovedPlan` | Persist an approved plan | `threadId`, `markdown`, `attachmentPath` | ok | **exp** | v2/thread.rs:1957 |
| `project/list,read,create,import,update,move,delete` + `project/changed` notif | Project grouping of threads | project fields | projects | **exp** | v2/project.rs:195 |

### 1.3 Turns (client → server)

| Method | Does | Params | Response | Exp | Path |
|---|---|---|---|---|---|
| `turn/start` | Begin a turn (drives everything) | `threadId`, `input: UserInput[]` (text w/ textElements, Image, LocalImage, Audio, LocalAudio), `disabledPluginIds`, `clientUserMessageId`, `environmentId`, `rootTurnId` | `turn` | — | v2/turn.rs:181,321 |
| `turn/steer` | Inject input mid-turn | `threadId`, `input`, `clientUserMessageId`, metadata map | `turnId` | — | v2/turn.rs:330,366 |
| `turn/interrupt` | Stop a turn | `threadId`, `turnId` | `{}` | — | v2/turn.rs:373,381 |
| `turn/settings/update` | Change settings mid-turn | settings | ok | **exp** | v2/turn.rs:42 |
| `review/start` | Code-review turn | `threadId`, `target` (`uncommittedChanges`, `baseBranch`, `commit`, …), `delivery` (inline or separate thread) | `turn`, `reviewThreadId` | — | v2/review.rs:17,31,40 |

### 1.4 Files, processes, exec (client → server)

| Method | Does | Params | Response | Exp | Path |
|---|---|---|---|---|---|
| `fs/readFile` | Read file | `path` (absolute) | base64 data | — | v2/fs.rs:15 |
| `fs/writeFile` | Write file | `path`, `dataBase64` | ok | — | v2/fs.rs:53 |
| `fs/createDirectory` | Mkdir | `path`, `recursive` | ok | — | v2/fs.rs:70 |
| `fs/getMetadata` | Stat | `path` | metadata | — | v2/fs.rs:88 |
| `fs/readDirectory` | List dir | `path` | entries | — | v2/fs.rs:119 |
| `fs/remove` | Delete | `path`, `recursive`, `force` | ok | — | v2/fs.rs:150 |
| `fs/copy` | Copy | `sourcePath`, `destinationPath`, `recursive` | ok | — | v2/fs.rs:171 |
| `fs/watch` / `fs/unwatch` | Watch paths | `watchId` (connection-scoped), `path` | ok; `fs/changed` notif | — | v2/fs.rs:191,211,226 |
| `command/exec` | One-off buffered or streaming command | `command[]` argv, `processId?` (client-supplied, enables tty/streaming/follow-ups), `tty`, `streamStdin`, `streamStdoutStderr`, `outputBytesCap`, `disableOutputCap`, `timeoutMs`, `disableTimeout`, `cwd`, `env`, `size`, `sandboxPolicy` or `permissionProfile` (exp) | `exitCode`, `stdout`, `stderr` | mostly | v2/command_exec.rs:30-131 |
| `command/exec/write` | Write stdin of a running exec | `processId`, `deltaBase64`, `closeStdin` | `{}` | — | v2/command_exec.rs:133 |
| `command/exec/terminate`, `/resize` | Kill / resize PTY | `processId`, `size` | `{}` | — | v2/command_exec.rs:155 |
| `process/spawn` | Long-lived process (generic, exp) | `command[]`, `processHandle` (connection-scoped), `cwd`, `pty`, stream flags | `{}` | **exp** | v2/process.rs:28 |
| `process/writeStdin`, `process/kill`, `process/resizePty` | Drive spawned process | `processHandle`, `deltaBase64`, `closeStdin` | `{}` | **exp** | v2/process.rs:101 |
| `fuzzyFileSearch` | One-shot fuzzy file search | `query`, `roots[]`, `cancellationToken` | matches | — | common.rs:1659,2021 |
| `fuzzyFileSearch/sessionStart,sessionUpdate,sessionStop` | Incremental search sessions | `sessionId`, query | matches | **exp** | common.rs:1664-1670 |

### 1.5 Models, account, providers (client → server)

| Method | Does | Params | Response | Exp | Path |
|---|---|---|---|---|---|
| `model/list` | Available models | `modelProvider?`, `cursor`, `limit` | `data[]` (Model: id, displayName, description, upgrade info), `nextCursor` | — | v2/model.rs:77,163,222 |
| `modelProvider/list`, `/config/write`, `/default/set`, `/capabilities/read` | Provider management | provider settings patch / `providerId` | summaries | — | v2/model_provider.rs:11,241,255 |
| `experimentalFeature/list`, `experimentalFeature/enablement/set` | Feature flags | `cursor`, `limit`, `threadId` | features (name, stage) | — | v2/experimental_feature.rs:10,43 |
| `permissionProfile/list` | Permission profiles | `cursor`, `limit` | profiles | — | v2/permissions.rs:391,418 |
| `collaborationMode/list` | Collaboration-mode masks | — | `data[]` | **exp** | v2/collaboration_mode.rs:43 |
| `account/read` | Current account | — | `account`, `userId`, `requiresOpenaiAuth`, `workspaceRouting` (exp) | — | v2/account.rs:629 |
| `account/login/start`, `account/login/cancel`, `account/logout` | Auth flows | — | `apiKey{}` or `chatgpt{…}` union | — | v2/account.rs:159,210 |
| `account/chatgptAuthTokens/refresh` | External-host token refresh (UNSTABLE) | `reason`, workspace hint | tokens | **exp** | v2/account.rs:320 |
| `account/gatewayOAuth/read,login,cancel` + `account/gatewayOAuth/changed` notif | Gateway OAuth | `modelProvider?`, `target?` | status | — | v2/account.rs:756 |
| `account/bedrock/discover,setup,checkGovCloudRequirements`, `account/gcp/setup` | Cloud provider setup | — | — | **exp** | v2/bedrock.rs, v2/gcp.rs |
| `accountSession/list`, `accountSession/switch` | Multi-account sessions | `refreshWorkspaceMetadata`; `sessionId`, `accountId` | sessions | **exp** | v2/account.rs:225,240 |
| `account/rateLimits/read`, `account/rateLimitResetCredit/consume`, `account/usage/read` | Usage | `threadId?` | `RateLimitSnapshot`, usage | — | v2/account.rs:356,481 |
| `account/securitySetup/read`, `account/voiceSettings/read,write`, `account/workspaceMessages/read`, `account/sendAddCreditsNudgeEmail` | Misc account | — | — | partially | v2/account.rs:586 |
| `getAuthStatus` | Auth status | — | status | — | v1.rs:194 |
| `getConversationSummary` | Summarize a rollout/thread | `rolloutPath` or `threadId` | summary | — | v1.rs:92 |
| `gitDiffToRemote` | Diff vs remote | `cwd` | diff | — | v1.rs:188 |

### 1.6 MCP, skills, plugins, apps, hooks (client → server)

| Method | Does | Params | Response | Exp | Path |
|---|---|---|---|---|---|
| `mcpServerStatus/list` | Server inventory, paginated | `cursor`, `limit`, detail level | `data[]` (McpServerStatus: name, environmentId, runtimeStatus, pluginId), `nextCursor` | — | v2/mcp.rs:51,88,121 |
| `mcpServer/tool/call` | Call an MCP tool directly | `threadId`, `server`, `environmentId?`, `tool`, args | `content[]`, `structuredContent`, `isError`, `_meta` | — | v2/mcp.rs:227,245 |
| `mcpServer/resource/read` | Read an MCP resource | `threadId?`, `_meta`, app fields | resource content | — | v2/mcp.rs:131 |
| `mcpServer/oauth/login` | OAuth login for a server | `name`, `environmentId?`, `threadId?`, strategy | ok; `mcpServer/oauthLogin/completed` notif | — | v2/mcp.rs:323 |
| `mcpServer/event/stream/start,stop` + `mcpServer/event/stream/notification` | Subscribe to MCP events | server | events | **exp** | v2/mcp.rs |
| `skills/list` | Discover skills per cwd | `cwds[]`, `forceRefresh` | `data[]` (cwd, `skills[]` (SkillMetadata), errors) | — | v2/plugin.rs:21,553 |
| `skills/extraRoots/set` | Add skill roots | `extraRoots[]` | ok | — | v2/plugin.rs:41 |
| `skills/config/write` | Enable/disable skills | `path` or `name` selector | ok | — | v2/plugin.rs:939 |
| `hooks/list` | List hooks per cwd | cwds | entries (hooks, warnings) | — | v2/hook.rs (HooksListEntry :562) |
| `marketplace/add,remove,upgrade` | Manage plugin marketplaces | `source`, `refName`, `sparsePaths` | ok | — | v2/plugin.rs:72 |
| `plugin/list`, `plugin/read`, `plugin/installed`, `plugin/reconcile` | Inventory | `cwds?`, filters | marketplaces, featured ids | — | v2/plugin.rs:132,182 |
| `plugin/install`, `plugin/uninstall`, `plugin/search` (exp) | Install lifecycle | `marketplacePath`/`remoteMarketplaceName`, attempt id | progress | partially | v2/plugin.rs:959 |
| `plugin/skill/read` | Read a plugin's skill | marketplace+plugin+skill names | content | — | v2/plugin.rs:272 |
| `plugin/share/save,updateTargets,list,checkout,delete` | Share plugins | `pluginPath`, `discoverability` | ok | — | v2/plugin.rs:288 |
| `app/read`, `app/list`, `app/installed` + `app/list/updated` notif | "Apps" (connectors) | `appIds[]` (≤100), `cursor` | apps | — | v2/apps.rs:12,176 |
| `remoteControl/enable,disable,status/read,pairing/start,pairing/status,client/list,client/revoke` + `remoteControl/status/changed` notif | Remote control of this server from elsewhere | `ephemeral` | status, pairing codes | **exp** | v2/remote_control.rs:9 |
| `environment/add`, `environment/info`, `environment/status` + connected/disconnected notifs | Attach a remote exec environment (exec-server over WebSocket) | `environmentId`, `execServerUrl`, `authBearerToken?` | shell info, cwd, status | **exp** | v2/environment.rs:38,91,110 |
| `feedback/upload`, `feedback/save` | Feedback | `classification`, `reason?`; save adds a ZIP path | ok | — | v2/feedback.rs:12,41 |
| `userVerification/status,enroll,delete,verify,cancel` | WebAuthn-style local verification (exp) | `challenge`, `title`, `description` | proof/status | **exp** | v2/user_verification.rs:95,141 |
| `attestation/generate` (server→client) | Client attestation token | `{}` | token | **exp** | v2/attestation.rs:10 |
| `mock/experimentalMethod` | Test hook | — | — | **exp** | common.rs list |
| `getConversationSummary`-family legacy names (`getConversationSummary`, `gitDiffToRemote`, `getAuthStatus`) | — | — | — | — | v1.rs:92,188,194 |

### 1.7 Server → client requests (9)

| Method | When sent | Fields | Possible answers | Exp | Path |
|---|---|---|---|---|---|
| `item/commandExecution/requestApproval` | A command needs approval | `kind` (`command`/`humanCommand`/`writeStdin`), `threadId`, `turnId`, `itemId`, `startedAtMs`, `approvalId?` | `decision`: `accept`, `acceptForSession`, `acceptWithExecpolicyAmendment{execpolicyAmendment}`, `applyNetworkPolicyAmendment{networkPolicyAmendment}`, `decline` (turn continues), `cancel` (turn interrupted) | — | item.rs:1678,1692,1768; decisions item.rs:71-96 |
| `item/fileChange/requestApproval` | A patch needs approval | `threadId`, `turnId`, `itemId`, `startedAtMs`, `reason?`, unstable root grant | `accept`, `acceptForSession`, `decline`, `cancel` | — | item.rs:1775,1793; decisions item.rs:120-131 |
| `item/permissions/requestApproval` | More FS/network permissions requested | `threadId`, `turnId`, `itemId`, `environmentId?`, `startedAtMs`, `cwd`, `reason?`, `permissions` (profile) | `permissions` (granted subset), `scope` (`turn`/`session`), `strictAutoReview?` | — | permissions.rs:846,872; scope :860 |
| `item/tool/requestUserInput` | Tool asks the user questions | `threadId`, `turnId`, `itemId`, `questions[]` (id, header, question, options?, `isOther`, `isSecret`), `isBlocking` | `answers: {questionId: {answers[]}}` | **exp** | item.rs:1986,2001,2053 |
| `mcpServer/elicitation/request` | MCP server elicits | `threadId`, `turnId?`, `serverName`, `environmentId?`, request union: `form{message,requestedSchema}`, `url{message,url,elicitationId}`, `openai/userVerification{title,description,challenge}`, `openaiForm`/`openaiForm` legacy | `action`: `accept`/`decline`/`cancel` + `content?` + `_meta?` | — | v2/mcp.rs:457,827,941; action :417 |
| `item/tool/call` (DynamicToolCall) | Client-registered dynamic tool invoked | `supportedResultFormat?` (`structuredContent`), `threadId`, `turnId`, `callId`, `namespace?`, `tool`, `arguments` | `contentItems[]` (text/image/structured), `success` | — | item.rs:1807,1825,1834 |
| `account/chatgptAuthTokens/refresh` | Token expiry (external-host mode) | `reason` | tokens | **exp** | common.rs:1992 |
| `attestation/generate` | Upstream wants attestation | `{}` | token | **exp** | common.rs:1998 |
| `hooks`-driven human approval (`humanCommand` kind) | Hook demands a fresh human decision | via commandExecution approval kind `humanCommand` | accept/decline/cancel only | — | item.rs:1681-1684 |

### 1.8 Server → client notifications (~90; main ones listed, full names from common.rs:2100-2350)

Lifecycle/state: `thread/started`, `thread/status/changed` (`notLoaded`/`idle`/`systemError`/`active{activeFlags: waitingOnApproval|waitingOnUserInput}`), `thread/archived`, `thread/deleted`, `thread/unarchived`, `thread/closed`, `thread/reverted`, `thread/name/updated`, `thread/goal/updated`, `thread/goal/cleared`, `thread/section/changed`, `thread/attachment/updated`, `skills/changed`, `thread/tokenUsage/updated`, `thread/compacted`, `error` (`error{willRetry,threadId,turnId}`), `warning`, `configWarning`, `guardianWarning`, `deprecationNotice`.

Turns/items: `turn/started`, `turn/completed`, `turn/diff/updated`, `turn/plan/updated` (`explanation`, `plan[] {step, status: pending|inProgress|completed}`), `item/started` (`item: ThreadItem`, threadId, turnId, startedAtMs), `item/completed`, `item/agentMessage/delta`, `item/plan/delta`, `item/reasoning/textDelta`, `item/reasoning/summaryTextDelta`, `item/reasoning/summaryPartAdded`, `item/commandExecution/outputDelta`, `item/commandExecution/terminalInteraction` (stdin echoed), `item/fileChange/outputDelta` (deprecated), `item/fileChange/patchUpdated`, `item/mcpToolCall/progress`, `item/autoApprovalReview/started|completed` (guardian), `rawResponseItem/completed`, `rawResponse/completed`.

Exec/process: `command/exec/outputDelta` (`processId`, `stream: stdout|stderr`, `deltaBase64`, `capReached?`), `process/outputDelta`, `process/exited` (exitCode, buffered output) — both exp.

Account/model/MCP: `account/updated`, `account/rateLimits/updated`, `account/gatewayOAuth/changed`, `model/rerouted`, `model/verification`, `model/safetyBuffering/updated`, `modelProvider/authRecoveryStarted|Completed`, `mcpServer/startupStatus/updated` (`starting|ready|failed|cancelled`, duration), `mcpServer/oauthLogin/completed`, `mcpServer/event/stream/notification` (exp), `app/list/updated`.

Misc: `fs/changed` (watchId, changedPaths), `fuzzyFileSearch/sessionUpdated|sessionCompleted`, `hook/started`, `hook/completed` (`run: HookRunSummary{id, eventName (preModelRequest, postModelRequest, preToolUse, permissionRequest, postToolUse, preCompact, postCompact, sessionStart, sessionEnd, userPromptSubmit, subagentStart, subagentStop, stop, interrupt), handlerType: command|mcpTool|prompt|agent, executionMode, scope, sourcePath, status…}`), `thread/readState/changed` (exp), `thread/queue/changed` (exp), `thread/search/partial` (exp), `thread/sample/textDelta` (exp), `thread/prediction/updated` (exp), realtime family (all exp): `thread/realtime/started, itemAdded, item/started, item/transcript/delta, item/completed, transcript/delta, transcript/done, outputAudio/delta, sdp, error, closed`. Also `windows/worldWritableWarning`, `windowsSandbox/setupCompleted`, `externalAgentConfig/import/progress|completed`.

### 1.9 `ThreadItem` payload variants (v2/item.rs:319-529; every item carries id + status + threadId/turnId via ItemStarted/Completed)

| Variant | Fields (main) |
|---|---|
| `userMessage` | `id`, `clientId?`, `content: UserInput[]` |
| `hookPrompt` | `id`, `fragments[]` |
| `agentMessage` | `id`, `content[]`, `moderation?` |
| `functionCallOutput` | call output |
| `plan` (exp-marked doc) | plan steps content (authoritative copy arrives via `turn/plan/updated`) |
| `reasoning` | reasoning content |
| `commandExecution` | `id`, `pluginId?`, `scriptPath?`, `command`, `cwd`, `processId?` (PTY), `source`, `status`, `commandActions[]`, `aggregatedOutput?`, `exitCode?`, `durationMs?` |
| `fileChange` | `id`, `changes[] {path, kind: PatchChangeKind, diff}`, `status` |
| `mcpToolCall` | `id`, `server`, `environmentId?`, `tool`, arguments, results, `mcpAppUi/context`, `durationMs?` |
| `dynamicToolCall` | `id`, `namespace?`, `tool`, `arguments`, `status`, `contentItems?`, `success?`, `durationMs?` |
| `collabAgentToolCall` | `id`, `tool` (spawnAgent|sendInput|resumeAgent|wait|closeAgent|sendMessage|followupTask|interruptAgent|listAgents), `status`, `senderThreadId`, `receiverThreadIds[]`, `prompt?`, `model?`, `reasoningEffort?`, `agentsStates{}` |
| `subAgentActivity` | `id`, `kind` (started|interacted|interrupted|completed), `agentThreadId`, `agentPath`, `model?`, `reasoningEffort?` |
| `webSearch` | WebSearchItem |
| `imageView` | `id`, `path` |
| `sleep` | SleepItem |
| `imageGeneration` | ImageGenerationItem |
| `enteredReviewMode` / `exitedReviewMode` | `id`, `review` |
| `contextCompaction` | `id` |

## 2. Tools the model can call

Registry/dispatch: `core/src/tools/registry.rs` (ToolName registry, `ToolExecutor` trait: `tool_name()`/`spec()`/`handle()`), `core/src/tools/spec_plan.rs` (which tools get built per model/config), tool types in `tools/src/tool_spec.rs` (`Function`, `Namespace`, `ToolSearch`, `WebSearch`, `Freeform` with Lark-grammar input), payload kinds `tools/src/tool_payload.rs` (`Function{arguments}`, `ToolSearch{…}`, `Custom{input}` = freeform raw text).

### 2.1 Shell / unified exec

| Tool | Params | Behavior | Approval/sandbox | Truncation | Path |
|---|---|---|---|---|---|
| `exec_command` | `cmd` (req), `workdir?`, `tty?` (true allocates PTY), `yieldTimeMs?` (default 10000, 250-30000), `maxOutputTokens?` (default 10000, policy-capped), `shell?`, `login?`, `environmentId?`, plus approval params `sandbox_permissions` (`use_default`|`with_additional_permissions`|`require_escalated`), `justification`, `prefix_rule` | Runs command; if it outlives `yieldTimeMs`, returns a numeric `session_id` for ongoing interaction; output schema `{chunkId?, wallTimeSeconds, exitCode?, sessionId?, originalTokenCount, output}` | Per-thread `AskForApproval` (`untrusted`/`on-request`/`granular`/`never`, protocol/src/protocol.rs:1186) + `SandboxPolicy` (`danger-full-access`, `read-only{network}`, `external-sandbox`, `workspace-write{writableRoots, network}`); escalation via approval request; sandbox backends: macOS Seatbelt, Linux seccomp (`linux-sandbox/`), Windows restricted token / MXC (`windows-sandbox-rs`) | Token/byte policy from model info (`TruncationPolicy::Bytes|Tokens`, protocol/src/protocol.rs:3913); middle-truncation `truncate_middle_chars` | core/src/tools/handlers/shell_spec.rs:11-63,216-245; handlers/unified_exec/{exec_command,preparation,write_stdin}.rs; default 10k tokens unified_exec.rs:114 |
| `write_stdin` | `sessionId` (req), `chars?` (empty = poll), `yieldTimeMs?` (250-30000 write, 5000-300000 poll), `maxOutputTokens?` | Writes to a running unified-exec session's PTY stdin and returns recent output; the model polls by calling with empty `chars` | Same sandbox/approval as the session; `writeStdin` approval kind exists for input-time approval | same policy | shell_spec.rs:96-138; unified_exec/write_stdin.rs |
| (client-facing twin) `command/exec` family | see 1.4 | The app-server exposes the same long-running capability to *clients* with base64 stdin/stdout streaming | client approves via `item/commandExecution/requestApproval` | `outputBytesCap` per stream | v2/command_exec.rs:30-143 |

### 2.2 Patching, planning, misc

| Tool | Params | Behavior | Approval/sandbox | Path |
|---|---|---|---|---|
| `apply_patch` | FREEFORM tool: raw Lark-grammar text as `input`, optional `*** Environment ID:` line (multi-env) | Applies file edits atomically; grammar (`core/assets/tools/apply_patch.lark`): `*** Begin Patch` … hunks `*** Add File:` / `*** Delete File:` / `*** Update File:` (+`*** Move to:`, `@@` context, `+`/`-`/` ` lines, `*** End of File`) … `*** End Patch` | `FileChange/requestApproval` server request → accept/acceptForSession/decline/cancel; sandboxed by workspace-write roots | core/src/tools/handlers/apply_patch.rs:291-296, apply_patch_spec.rs:9-25, apply-patch/src/{parser,file_update}.rs |
| `update_plan` | `plan[] {step, status}`, `explanation?` | Updates the task plan (max 1 step in_progress); surfaced as `Plan` item + `turn/plan/updated` | None (UI-only) | core/src/tools/handlers/plan_spec.rs:43-57 |
| `view_image` | `path`, optional detail | Loads a local image for visual inspection; returns `high`/`original` detail hint | read-only | core/src/tools/handlers/view_image_spec.rs:16-41 |
| `get_context_remaining` | — | Remaining context window | none | core/src/tools/handlers/get_context_remaining_spec.rs:10 |
| `new_context` (`new_context_window_spec.rs:8` names `new_context`) | — | Start a fresh context window | none | core/src/tools/handlers/new_context_window_spec.rs:8-12 |
| `wait_for_environment` | environment id | Wait for an attached environment to be ready | none | core/src/tools/handlers/wait_for_environment.rs:21,88 |
| `clock.curr_time` (namespace `clock`) | — | Current UTC time | none | core/src/tools/handlers/current_time.rs:24-25 |
| `clock.sleep` (namespace `clock`) | `durationMs` (1..12h) | Sleep | none | core/src/tools/handlers/sleep.rs:26-28 |
| `codex_settings.list/update` (namespace `codex_settings`) | key/value | Read/update settings; deferred (only callable inside a code-mode cell) | none | core/src/tools/handlers/config.rs:153-162 |
| `list_available_plugins_to_install` | — | Plugins available to install | none | tools/src/tool_discovery.rs:7 |
| `request_plugin_install` | plugin name | Asks the user to install a plugin (approval UI) | user consent | core/src/tools/handlers/request_plugin_install_spec.rs:102 |
| `request_permissions` | `reason?`, `environmentId?`, `permissions` (profile) | Ask user for extra FS/network permissions; grants apply for the turn or session | `item/permissions/requestApproval` | shell_spec.rs:140-166 |
| `request_user_input` / `send_message_to_user_async` | questions / message | Structured ask / async message to user | **exp** on the protocol side | core/src/tools/handlers/request_user_input_spec.rs:9; send_message_to_user_async.rs:23 |
| `web_search` (hosted) | `externalWebAccess`, `indexedWebAccess`, `filters`, `userLocation`, `searchContextSize`, `searchContentTypes` | Provider-native web search (Responses API tool type), or standalone | network policy | tools/src/tool_spec.rs:37-58; core/src/tools/hosted_spec.rs |
| `tool_search` | `query` | BM25 over deferred tool metadata; exposes matching tools for the next call; MCP tool discovery always goes through it | none | tools/src/tool_discovery.rs:5; core/src/tools/handlers/tool_search_spec.rs:94 |
| MCP tools | namespaced, legacy prefix `mcp__<server>__<tool>` (protocol/src/mcp.rs:57-61) | Exposed as `Namespace` specs; defer_loading supported (tools/src/responses_api.rs:21) | MCP approvals ride elicitations (mcp.rs comment at item.rs:86-88); fine-grained perms from `sftp-server`-style handler names (v2/mcp.rs) | core/src/tools/handlers/mcp.rs, mcp_resource.rs (`list_mcp_resources`, `list_mcp_resource_templates`, `read_mcp_resource`) |
| Code-mode tools | scripts in QuickJS-like runtime calling tools | code-mode cells; settings tools only callable there | — | core/src/tools/code_mode/, code-mode/ crate |

### 2.3 Multi-agent tools (v1 namespace `multi_agent_v1`, tools/src/handlers/multi_agents_spec.rs:14,93; v2 flat tools in multi_agents_v2/; both versions exist, `MultiAgentVersion::Disabled|V1|V2|V3` protocol/src/protocol.rs:3552)

| Tool | Params (main) | Behavior | Path |
|---|---|---|---|
| `spawn_agent` | `message` or `items`, `agentType?`, `forkContext?` (fork thread history), `model?`, `reasoningEffort?`; v2: `taskName` (required), `agentType`, model overrides, `serviceTier?` | Spawns a sub-agent (separate thread) inheriting provider/approval/sandbox/cwd; returns `agentId`+`nickname` (v1) or `taskName` (v2) | multi_agents_spec.rs:82-110,129-170,640-671; v2/spawn.rs:35 |
| `send_input` | `target` (agent id), `message`, `interrupt?` | Message an existing agent; `interrupt=true` redirects work immediately | multi_agents_spec.rs:199-213 |
| `send_message` | `target` (task name), `message` | Queue a message; **does not trigger a turn** | multi_agents_spec.rs:228-240; v2/send_message.rs:13 |
| `followup_task` | `target`, `message` | Follow-up task; triggers a turn if idle, delivers at message boundaries if running | multi_agents_spec.rs:261-271; v2/followup_task.rs:13 |
| `wait_agent` | `targets[]` (v1) / mailbox mode (v2: waits for any live agent update, ends early on steered user input), `timeoutMs` | Block until final status or mailbox update; returns summary, not content | multi_agents_spec.rs:298-321; v2/wait.rs:24 |
| `resume_agent` | `id` | Resume a finished/interrupted agent | multi_agents_spec.rs:281-287; v2/resume_agent.rs |
| `list_agents` | `pathPrefix?` | List live agents in the thread tree | multi_agents_spec.rs:321-336; v2/list_agents.rs:9 |
| `close_agent` | `target` | Close agent + descendants; returns previous status | multi_agents_spec.rs:347-356 |
| `stop_agent` | `target` | Stop current turn, release execution slot (v2 path-addressed workers) | multi_agents_spec.rs:376-381; v2/interrupt_agent.rs:12-20 (Interrupt/Stop enum) |
| `interrupt_agent` | `target` | Interrupt current turn; agent stays available | multi_agents_spec.rs:394-399 |
| `SubAgentActivity` item + `agent-message-board-*` crates | — | Parent sees child activity as items; a message board relays cross-agent mail | item.rs:487-499; agent-message-board-client/, agent-message-board-host/ |

Agent status (`AgentStatus`, protocol/src/protocol.rs:2064-2077): `pendingInit`, `running`, `interrupted`, `completed(finalMessage?)`, `errored(msg)`, `shutdown`, `notFound`.

## 3. pi comparison (brief)

### 3.1 pi built-in tools (`references/pi/packages/coding-agent/src/core/tools/`)

| Tool | Params | Truncation | Path |
|---|---|---|---|
| `bash` | `command`, `timeout?` (seconds; max 2^31-1 ms) | 2000 lines / 50 KB (`DEFAULT_MAX_LINES/BYTES`, tools/truncate.ts:11-12); full output to a temp file (`full_output_path`); structured output capped 1 MiB | tools/bash.ts:22-25,397 |
| `read` | `path`, `offset?`, `limit?` | 2000 lines / 50 KB; per-line 50 KB cap; resume via `offset` | tools/read.ts:170-178,239 |
| `edit` | `path`, `edits[]{oldText,newText}` (exact match) | n/a (diff-based) | tools/edit.ts:21-33 |
| `write` | `path`, `content` | n/a | tools/write.ts:11-12 |
| `grep` | `pattern`, `path?`, `ignoreCase?`, more | 2000 lines / 50 KB | tools/grep.ts:21-29,233 |
| `find` | pattern, `path?`, `limit?` (default 1000) | 1000 results / 50 KB | tools/find.ts:42,291 |
| `ls` | `path?`, `limit?` (default 500) | 500 entries / 50 KB | tools/ls.ts:22,59-61 |
| `powershell` (Windows) | like bash | same truncation | tools/powershell.ts:60 |
| MCP tools, extension tools, codemode tool, classifiers/image models | via extensions (`ExtensionAPI.registerTool`, core/extensions/types.ts:1706) | tool-defined | — |

pi approval model: no per-tool approval; `beforeToolCall` hook can block (packages/agent/src/types.ts); startup allow/denylists (`tools`/`excludeTools`, core/sdk.ts:75-100); docs/security.md states trust is OS-level/container-level.

### 3.2 System prompt sizes

| | pi | Codex |
|---|---|---|
| Base instructions file | inline in `src/core/system-prompt.ts` | `protocol/src/prompts/base_instructions/default.md` (**275 lines, 20,751 chars**; file is 20,903 bytes on disk) |
| Contents | ~1-sentence preamble ("You are a coding assistant running inside pi…", system-prompt.ts:166) + tool list + rules (built from per-tool guidelines + 2 fixed lines) + docs pointers + project context + skills + cwd, as named XML sections | Full persona + AGENTS.md spec + autonomy/persistence + planning guidance + editing constraints + `apply_patch` grammar + sandbox/approvals explanation + final-answer style |
| Model-specific templates | none (one prompt, `customPrompt` override) | per-model `instructions_template` in `models-manager/models.json`: gpt-6.2 25,933 chars/194 lines, gpt-6.1 21,175, gpt-5.6 17,730, gpt-5.5 21,459; plus legacy files `core/gpt_5_2_prompt.md` (21,652 chars, 298 lines), `core/gpt-5.2-codex_prompt.md` (7,589 chars, 80 lines), `core/gpt_5_1_prompt.md` (24,204 chars, 331 lines), `core/gpt_5_codex_prompt.md` (6,647 chars, 68 lines) — current entry point is `BASE_INSTRUCTIONS` = `models-manager/prompt.md` (20,903 bytes, same text as protocol default) included at models-manager/src/model_info.rs:17 |
| Delta mechanism | `diffSystemPromptSections` patches only changed sections mid-session (system-prompt.ts:216) | `BaseInstructions{text, provenance: custom|model{model}}` persisted with the rollout; personality section stripped for `personality: none` (models-manager/src/model_info.rs:50-90) |

**Ratio**: Codex's base prompt is ~165× pi's preamble by characters; pi compensates by pushing tool docs into tool descriptions and leaving guidance to extensions/skills.

## 4. Not checked / uncertain

- Exact param lists for ~40 niche requests (sections list, realtime, bedrock/gcp setup, userVerification enroll flow) — struct names verified, per-field details not read.
- Whether `wait_agent` v1 takes `targets[]` only from the *namespace* variant vs the v2 flat tool (both exist; spec file shows two `wait_agent` constructors).
- Which tools are enabled by default per model (`spec_plan.rs` logic partially read: unified-exec gated by `Feature::UnifiedExec`; apply_patch by `model_info.apply_patch_tool_type`).
- `exec-server` / remote environments full request set (only `environment/add|info|status` read).
- legacy `v1.rs` request set beyond `initialize`/`getAuthStatus`/`getConversationSummary`/`gitDiffToRemote`.
