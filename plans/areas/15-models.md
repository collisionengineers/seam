# 15 · Models: `seam-llm`

One model layer for every agent in the node: providers, streaming, the model registry, thinking levels, usage and cost, prompt caching, retries and a shared scheduler, credentials, the fake provider for tests, and recording and replay of model streams. When it is finished, every thread on a node streams from Anthropic, OpenAI or any OpenAI-compatible server (z.ai, DeepSeek, OpenRouter, Ollama, vLLM) through one `Request` type and one `StreamEvent` type, twenty agents on one key do not hit the limit together, every token every agent spends is known, and budgets (area 17) stop a subtree within one request. Conventions: see the first paragraph of the Design in [12](12-multiplexer.md). Depends on `seam-base` only (`../01-architecture.md` "The crates"); it never touches the store, the bus or the protocol, which `seam-agent` does. The fake provider is an M0 deliverable ([04](../04-roadmap.md)).

## Scope

| In version 1 | Later | Never |
|---|---|---|
| `Family` trait and three wire families: `AnthropicMessages`, `OpenAiResponses`, `OpenAiChat` (OpenAI-compatible: z.ai, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio), with streaming, tools, reasoning, usage and error taxonomy | `GoogleGemini` (next), Bedrock, Vertex, Azure variants, Mistral | vendor SDKs; per-provider code where a table row does |
| One `Request`, one `Message` model with opaque provider data kept for round trips, one `StreamEvent` | multimodal output (audio, video) | |
| Model registry as data with user overrides, capability queries, alias resolution | remote catalog refresh (opt-in), virtual models | a generated catalog in code |
| Thinking levels `off … max` mapped per family and model, clamped | per-tool reasoning controls | |
| Usage per message and per turn with cost from the registry; cache read and write counted; sums for 23's usage view | | |
| Prompt caching: Anthropic breakpoints, OpenAI automatic caching with `prompt_cache_key`, compat where supported | cache warming (pi's idle refresh) | |
| Retries with the providers' own signals, a scheduler per account with priority classes, shared by every thread of a node, with the budget gate area 17 hooks into | cross-node scheduling (area 20) | |
| Credentials: environment, the node's secret store ([11](11-node-and-store.md) S7), per-thread scoped handles; `seam exec` resolves without a node | subscription logins (OAuth): the owner's decision, terms of service | keys in the environments of tools or extensions |
| The fake provider, a `faux` family with scripted streams, for unit, end-to-end and client tests | recorded fixtures of real threads | a default test that needs a network or a paid model |
| Recording (opt-in) and replay of raw streams; `seam llm replay` | a public corpus of recordings | |

## Design

**Wire families are code; providers are data.** pi serves about seventy providers from seven API adapters (`../research/pi.md` §2; `references/pi/packages/ai/src/api/`, `providers/`). We do the same.

```rust
pub trait Family: Send + Sync {
    fn id(&self) -> FamilyId;                                   // AnthropicMessages | OpenAiResponses | OpenAiChat | Faux
    fn build(&self, req: &Request, model: &Model, auth: &Credential) -> HttpRequest;   // URL, headers, JSON body
    async fn stream(&self, body: ByteStream, out: Sender<StreamEvent>) -> Result<Done>;
    fn errors(&self, status: u16, headers: &Headers, body: &[u8]) -> ApiError;         // taxonomy and retry hints
    fn usage(&self, raw: &JsonValue) -> Usage;                   // the provider's usage block, whatever its shape
}
```

`Provider { id, name, family, base_url, auth: AuthScheme, headers, quirks: Quirks }` and `Model { id, name, aliases, provider, context_window, max_output, inputs, tools, parallel_tools, reasoning: Option<Reasoning>, thinking_level_map, prices: Option<Prices { input, output, cache_read, cache_write, per_million, as_of }>, compat }` come from the registry. `Quirks` is pi's `compat` idea (`references/pi/packages/ai/catalog/README.md`): `reasoning_param: None | OpenAiEffort | ThinkingObject | OllamaThink`, `stream_usage: bool`, `reasoning_fields: [&str]` (`openai-completions-reasoning.ts` reads `reasoning_content`, `reasoning`, `reasoning_text` in that order), `supports_cache_control`, `store: bool`, `system_as_user: bool`.

**Request and messages.** `Request { model: ModelRef, system: Vec<SystemSection { name, text }>, messages: Vec<Message>, tools: Vec<ToolSpec>, tool_choice, thinking: Option<Thinking>, max_tokens, stop, temperature, cache: CachePolicy, metadata: Metadata { thread, turn, call }, stream: true }`. `Message { role: User | Assistant, content: Vec<Block> }`, `Block = Text | Thinking { text, signature: Option<String>, opaque: Option<Value> } | ToolUse { id, name, input: Value } | ToolResult { tool_use_id, content: Vec<Block>, is_error } | Image { media, data, detail }`. Opaque provider data travels tagged, not untouched: every `Thinking` and reasoning block carries `(provider, model, account)` and the prefix it belongs to; when a fork, a compaction, a model change or an account change breaks that lineage, the family adapts or drops the block as pi does (`references/pi/packages/ai/src/api/transform-messages.ts:128`, `openai-responses-shared.ts:874`), and tool call and result ids are normalized per family so every pair survives a fork.

**One streaming event.** pi's `AssistantMessageEvent` (`references/pi/packages/ai/src/types.ts:857-872`) without the carried partial message: `StreamEvent = Start { model, request_id } | TextStart { i } | TextDelta { i, delta } | TextEnd { i } | ThinkingStart { i } | ThinkingDelta { i, delta } | ThinkingSignature { i, delta } | ThinkingEnd { i } | ToolUseStart { i, id, name } | ToolInputDelta { i, delta } | ToolUseEnd { i } | Usage(Usage) | Stop { reason: StopReason } | Error(ApiError)`; `StopReason = EndTurn | ToolUse | MaxTokens | StopSequence | Refusal | ContentFilter | Overflow | Other(String)` (overflow is marked by the family from the provider's message, as pi's `overflow.ts` does, so area 14 can compact and retry once). Families also emit `Done { raw_usage, stop_raw }` at the end for the recorder. Deltas are coalesced per loop turn before they reach the bus ([11](11-node-and-store.md) "The bus").

**Thinking levels.** `Thinking = Off | Minimal | Low | Medium | High | Xhigh | Max`. The registry states per model which levels exist and how each maps (`thinking_level_map`, `null` = absent), and `clamp` goes up from the requested level, then down (`references/pi/packages/ai/src/models.ts:1318-1345`). Families translate: Anthropic adaptive-thinking models take an effort level, older ones a `budget_tokens` (`anthropic-messages.ts:475-495`); Responses takes `reasoning.effort` of the same names plus `reasoning.summary` (`openai-responses.ts:141`); chat completions per quirk (`reasoning_effort`, a `thinking` object, or nothing when the model always reasons and the stream carries `reasoning_content`). `seam-llm` never guesses a level: an unmapped level is an error at request build time.

**Usage, cost and reservations.** `Usage { input, output, cache_read, cache_write, reasoning, cost: Option<Cost { input, output, cache_read, cache_write, total }>, known: bool }` per message and summed per turn; cost from `Prices` (`models.ts:1289` is pi's); a model without prices gives `None`, shown as unknown, never as zero. Family `usage()` maps the providers' usage blocks, including Anthropic's 1-hour cache writes (`anthropic-messages.ts:859,1002-1005`) and Responses' cached and reasoning tokens. `seam-agent` writes usage into the thread's log as a `usage` item; area 11's projections sum it for 23's usage view. **Reservations are 17's** (`17/F9`, taken in the committer): `seam-llm` asks for one per *billable attempt* (each retry is a new attempt with its own reservation), sends the request only when it is granted, reports the reconciled usage back when the stream ends, and releases the rest. A model without prices cannot be reserved under a hard currency cap and is refused there, and allowed under a token cap with its cost unknown. A stream that ends without a usage trailer releases an estimate and marks the attempt `known: false`.

**Prompt caching.** `CachePolicy { breakpoints: System | SystemAndTools | LastTurns(n), ttl: None | 1h, one_off: bool }`. Anthropic: `cache_control: { type: "ephemeral" }` on the last system block, the tool block and the last n message boundaries (`anthropic-messages.ts:97-105, 1381`); one-off requests such as compaction summaries disable cache writes. Responses: automatic; we send `prompt_cache_key = thread lineage id` (a fork keeps its parent's id) so a thread's requests land on one cache. Compat endpoints: only with `supports_cache_control`. Forks of a thread keep the prefix where the family keeps the lineage (above); what is actually read from cache is measured and written down, not promised.

**Retries and the scheduler.** One `Scheduler` per node, keyed by account (provider and credential). Retry policy as the providers' SDKs have it (`references/pi/packages/ai/src/utils/provider-retry.ts:32-75`): retry 408, 409, 429 and 5xx unless `x-should-retry: false`; honour `retry-after-ms`, then `retry-after` (seconds or a date), capped; otherwise `0.5 s · 2^attempt` up to 8 s, with jitter; at most 6 attempts; `overloaded_error` is retryable; a response that already streamed is not retried transparently but ends with `Error`. Limits: `Limiter { inflight, requests_per_min, tokens_per_min }` per account, configured and then learned from `anthropic-ratelimit-*` and `x-ratelimit-*` headers and from 429s. Queueing: a request has a class (`Lead`, `Interactive`, `Worker`, `Batch`, from the profile) and a thread; the highest class runs first, round-robin within a class, and a request that waited longer than 2 s is promoted (so a flood of workers never starves a lead's steer, vision 7). **Budget gate:** before a request is admitted the scheduler obtains 17's reservation for the attempt (per billable attempt, retries included); a refusal returns `Error { budget_exceeded }` at once, which is how a subtree stops within one request (`17/F9`); 17 owns the reservations and the committer serialises competing siblings, 15 only consumes them. Every request has a deadline and a cancel token; a cancelled request leaves the queue at once. Observability: `llm/snapshot { accounts: [{ provider, inflight, queued, limits, last_error }] }` and events `llm/event { kind: queued | started | retried | limited | finished | refused }`.

**Credentials.** `AuthScheme = None | Env(names) | Store(secret) | Oauth(flow)`, resolved per request in that order (pi's `references/pi/packages/ai/src/env-api-keys.ts`), so a rotated key is picked up without a restart. The secret store is 11's (`state/secrets/`, 0600, encrypted with an OS keyring key where one exists; `seam secret set | list | rm`); `seam-llm` receives a `Credential` handle from the node, never the key: handles are per thread, carry the account id for the scheduler, and are dropped with the thread. `seam exec` ([14](14-agent-core.md)) has no node and resolves from the environment and the same store files through `seam-store`, never from a running node. A profile names a secret; it never contains one. Subscription logins (Claude Pro, ChatGPT) are designed for (`Oauth(flow)`) but not shipped in version 1: the owner decides whether providers' terms allow a harness to use them.

**The fake provider.** A `faux` family whose `stream` is driven by a script: `[[turn]] match = "<regex on the last user text>", reply = text | tool_call | error { status } | overload, usage = { … }, deltas = "slow" | "fast" | "cut-after(n)"` (`references/pi/packages/ai/src/providers/faux.ts` is the model). It powers the loop tests (14), the end-to-end suite, the client snapshots and the scheduler tests, and costs nothing. It is built in M0, before any real family.

**Recording and replay.** A `Transport` trait (`Http` for real, `Recorded` for replay, `Recording` for both) sits under the families. With `SEAM_LLM_RECORD=<dir>` every request (headers redacted) and response body is written to `<dir>/<family>/<n>.ndjson`; `Recorded` answers from such a directory by request order. `seam llm replay <file>` runs the family over a recording and prints the normalized `StreamEvent`s, so adapters are tested against real wire formats without a network: the golden is the event list. Recordings contain prompts, so they are opt-in and never committed with real content; committed corpora are made with synthetic prompts.

## Better because the layers are one

- One scheduler sees every thread of a node, so a lead's steering call jumps its workers' queued requests and twenty agents on one key back off together (vision 7); today each CLI retries alone.
- Usage is exact per turn and per thread before it reaches mail or the board, so budgets stop a subtree at a number the node measured (vision 7, 29).
- A fork keeps the cached prefix (vision 4) because the thread log and the request builder share one message model.
- Recordings of model streams next to the record of panes make a whole run reproducible (vision 21).

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| L1 | Types: `Request`, `Message`, `Block`, `StreamEvent`, `Usage`, `StopReason`, `ApiError`, `ModelRef`; serde and schema derives | llm, base | `10/P1` | round-trip property tests; the schema is exported and documented |
| L2 | The fake provider: scripts, timing, errors, usage; fixtures for areas 14, 17, 18 and the clients | llm | L1 | the agent loop's test suite runs on `faux` alone; `cut-after(n)` reproduces a mid-stream cut deterministically; M0 exit |
| L3 | `Transport` trait, `Http` over `hyper` + `rustls`, SSE reader (comments, multi-line data, `event:`), JSON streaming decoder, `Recording` and `Recorded` | llm | L1 | unit tests for SSE edge cases from recorded bodies; `fuzz/llm_sse` for 10 min clean; no allocation per byte |
| L4 | Usage and cost: `Family::usage` per family on fixture JSON, `Prices`, sums per turn, cache breakpoints policy, the reservation requests and reconciliations 17 consumes | llm | L1 | a recorded Anthropic usage block yields `cache_read` equal to the body's value; a model without prices yields `cost: None`; sums equal the per-turn items to the token (23/V5); a stream without a usage trailer marks the attempt unknown and releases its estimate |
| L5 | Scheduler: limiters, header learning, priority classes with ageing, deadlines, cancel, retry policy, the reservation gate per attempt, `llm/snapshot` and `llm/event` | llm, proto | L1, L4, `17/F9` | property tests: inflight never exceeds a limit; a `Lead` request passes 100 queued `Worker`s within one slot; `retry-after` is honoured to the millisecond; a cancelled request leaves no task; a refused reservation returns `budget_exceeded` before any byte is sent; two siblings near a hard cap get one admission, and a retry asks for its own reservation |
| L6 | `AnthropicMessages`: messages, tools, adaptive and budget thinking with signatures, `cache_control`, `betas`, usage with 1-hour cache, `overloaded_error`, rate-limit headers | llm | L3, L4 | a recorded session (synthetic prompts) replays to the golden events; a thinking block round-trips through a second request unchanged |
| L7 | `OpenAiResponses`: items, function calls with argument deltas, reasoning items and summaries, `prompt_cache_key`, usage | llm | L3, L4 | recorded replay to golden; a reasoning item survives a round trip |
| L8 | `OpenAiChat` with `Quirks`: tool-call deltas, `stream_options.include_usage` when `stream_usage`, every `reasoning_param`, `reasoning_fields`, system-as-user; registry rows for z.ai, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio | llm | L3, L4 | one recorded replay per quirk; `seam models probe --provider ollama` streams from a local server (opt-in) |
| L9 | Registry: `assets/models/models.toml` (versioned by date), user `models.toml`, merge, alias resolution, capability queries, `seam models list \| show \| probe`; `xtask models` from an upstream catalog | llm, `seam`, xtask | L1, `16/C1` | `seam models show glm-5.4` prints family, levels, prices and their date; an unknown alias is a clear error; load under 5 ms |
| L10 | Thinking levels: maps, `clamp`, per-family translation, errors on unmapped levels | llm | L6, L7, L8 | property test of `clamp` against pi's rule; every registry model's levels build a request without error |
| L11 | Credentials: `AuthScheme` resolution, handles from the node's secret store, `seam exec` resolution, `seam models auth status` | llm, store, `seam` | L9, `11/S7` | a key rotated in the store is used by the next request; no tool or extension process can read a key (a test lists every handle's privileges); `seam exec` works with only an environment key |
| L12 | Replay tooling: `seam llm replay`, redaction, the committed corpus per family with synthetic prompts | llm, `seam` | L6, L7, L8 | replaying a recording produces byte-identical normalized events; `Authorization` and cookie headers are absent from the file |
| L13 | `GoogleGemini`: SSE stream, function declarations, thought signatures, usage | llm | L7 | recorded replay to golden |
| L14 | Budgets and wakeups: memory per in-flight stream, idle timers, adapter overhead | llm | L5 | 50 concurrent streams on one account under 20 MB; no timer runs when the queue is empty; adapter overhead under 5% of stream wall time |

Cross-references from other plans: `14/A2` needs L1 and L2; `14/A11` (two real providers) needs L6 and L7; `17/F9` needs L4 and L5; `23/V5` needs L4.

## Tests

- **Unit and property**: SSE and JSON decoders, request builders per family (golden bodies), `clamp`, cost sums, scheduler invariants, retry delays (`retry-after` parsing, exponential cap, jitter bounds), budget refusals.
- **Corpus** (`tests/corpus/llm/<family>/`): recordings made with synthetic prompts, one per feature (tools, thinking, cache, error, overload, 429, cut stream); replayed in CI.
- **End to end**: the whole node on `faux`: a thread with tool calls, a compaction on overflow, a lead with ten workers under one account (scheduler), a budget stopping a subtree within one request.
- **Interop** (opt-in, needs keys): one tiny prompt per family against the real API, nightly, with cost under one cent.
- **Fuzz**: `llm_sse`, `llm_json_stream`.
- **Performance**: `benches/llm/{sse,anthropic_events}`; L14's budgets.

## Documentation

Book pages: "Models and providers" (registry, adding a provider or a local server), "Thinking levels", "Costs and usage", "Prompt caching: what is and is not promised", "Rate limits and the scheduler", "Credentials", "Recording and replaying model streams", "Adding a wire family". Built-in help: `seam models`, `seam secret`, `seam llm`. Agent skill text: `assets/skills/models.md` (which model for which role, what a thinking level costs, how to read usage).

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| Providers change their wire formats often; pi refreshes its catalog continuously (`references/pi/packages/ai/catalog/README.md`) | the registry is data with a date; `xtask models` regenerates prices and ids from an upstream catalog; interop runs nightly |
| One event type could lose what a provider needs to continue a thread (signatures, encrypted reasoning) | opaque `provider_data` on every block; L6 and L7 round-trip tests |
| z.ai and DeepSeek thinking parameters differ by model and by API version | L8 probes against each; kept as `Quirks` rows with a date, never as code branches |
| Subscription logins may violate providers' terms | the owner's decision; the `Oauth` scheme exists but is not shipped |
| Starvation of low classes under sustained load | ageing promotion at 2 s; a scheduler test with 1,000 queued requests |
| Price data is stale | every price has `as_of`; sums show the date |
| Cache hit rates are promised by nobody | measured per family in `14/A11`, including across a fork, and written into the book as observations, not guarantees |
| Replay of opaque reasoning across a model or account change | lineage tags on every block and the families' adapt-or-drop rules; L6 and L7 round-trip tests include a model change |
