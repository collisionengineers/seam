# seam-llm

What it is for: the model layer of Seam ([15 · Models](../../plans/areas/15-models.md)). Today it
holds the wire types and the fake provider. The wire types are `Request`, `Message`, `Block`,
`StreamEvent`, `Usage`, `Cost`, `StopReason`, `Done`, `ApiError`, `ModelRef`, `FamilyId` and
`RawJson`, together with their serde implementations and JSON Schema exports (L1). L2 adds what a
model stream is, the `Provider` and `ResponseStream` traits the agent loop, the scheduler and the
wire families share, and `faux`, the scripted fake provider that plays data files through them for
tests. The HTTP transport, wire families, registry, usage/cost calculation and scheduler arrive
with packages L3 to L25.

Must never depend on: any crate of this workspace other than `seam-base`. It never touches the
store, the bus or `seam-proto`. It takes no asynchronous runtime: `Provider::stream` returns a
boxed future and `ResponseStream` is polled, so whoever awaits supplies the waiting (a `tokio`
runtime in the node, a no-op waker in a test). The fake provider's futures are ready at the first
poll.

Tests: `tests/` (`wire.rs` for exact JSON shapes and version compatibility, `schema.rs` for
exported JSON Schemas, `round_trip.rs` for property tests, `faux.rs` for the fake provider and
its fixtures). The unit tests of the fake provider's own pieces are beside the code in
`src/faux/`.

## Wire rules

Every public wire type derives or implements `schemars::JsonSchema`, and its doc comment is its
reference documentation (written as wire-format reference text with no Rust API names or rustdoc
link syntax). The traits of L2 (`Provider`, `ResponseStream`) are Rust interfaces, not wire types,
and travel on no wire. `seam_llm::schemas()` lists every exported schema for `10/P6` (`xtask schema`) to
pick up, exporting `Usage` as `llm_usage` (`LlmUsage`) and `RawJson` as `llm_raw_json`
(`LlmRawJson`) so schema names cannot collide with `seam-proto`.

- Unknown fields on structs and known tagged variants (including `ToolChoice` and
  `CacheBreakpoints`) are ignored without parsing their numbers (`plans/areas/10-protocol.md`,
  "Messages", rule 2).
- Open string enums (`FamilyId`, `ImageDetail`, `CacheTtl`, `StopReason`, `ApiErrorCode`) keep
  values this build does not know in an `Unknown` variant. `Role` is closed (`user` and `assistant`
  only, per `plans/areas/15-models.md`).
- Tagged enums (`Block` and `StreamEvent`) keep unknown `"kind"` objects verbatim as `RawJson` in
  their `Unknown` variant, expose any valid `provider_data` lineage carried on the wire for
  adapt-or-drop checks, and include an open catch-all branch in their exported JSON Schemas.
- `ThinkingBlock` requires full `Lineage` (`family`, `provider`, `model`, `account`, `prefix`) on
  `provider_data` whenever `signature` is present, enforced in Rust types, serde and JSON Schema.
- `Block` and `ToolResultBlock` enforce the same `MAX_BLOCK_DEPTH` nesting limit (32 levels) on
  both encoding and decoding.
- `Request` is streaming-only (`stream` defaults to `true` when omitted; `false` is refused by the
  encoder, decoder and schema).
- `RawJson` fields (`ToolSpec.parameters`, `ToolUseBlock.input`, `ProviderData.opaque`,
  `ApiError.details`, `Done.raw_usage`, and the raw payload of `UnknownBlock` /
  `UnknownStreamEvent`) keep the exact JSON text they arrived as. Decode types that contain them
  directly from JSON text (`serde_json::from_str`, `from_slice`, `from_reader`, or a `&RawValue`),
  **never** via `serde_json::from_value`.
- Floating-point fields (`Request.temperature` and the fields of `Cost`) must be finite; non-finite
  values (`NaN`, `±∞`) are refused during serialization instead of silently turning into JSON
  `null`.
- Types that narrow or condition fail closed: `ToolChoice`, `Lineage` and `ProviderData` refuse any
  unknown field (without parsing its number), and `ToolChoice` refuses a field of another variant.
  A request lists the capabilities its newer fields need in `requires`; this build knows none, so a
  non-empty list is refused as `unsupported`.
- Every exported type is read from a JSON object only (never the array form). Integers are written
  without a fraction or an exponent. These and the nesting limit are the only places where a
  schema accepts what the decoder refuses; the schema descriptions say so.
- An unknown block or event has `Provenance` `Absent`, `Readable` or `Unreadable`; its bytes are
  kept in every case, and a repeated `provider_data` is refused.

## The fake provider (`faux`)

`seam_llm::faux::{Faux, Script}` ([module documentation](src/faux/mod.rs) is the reference). A
`Script` is a JSON data file with `turns`; for every request the first unspent turn whose `match`
(a regular expression) matches the last user text answers with `thinking`, `reply`, `tool_calls`,
then `usage` and `stop`; `error` refuses the request at once when it is alone and ends the stream
after the content otherwise; `once` spends a turn after one answer; `deltas` is `fast` (a delta
every 10 ms) or `slow` (every 100 ms) on a virtual clock that never waits; `cut_after` cuts the
stream after n events and ends it with a transport error, the same way every run. An unknown field
in a script is refused when the provider is built (`ScriptError`), so a misspelt key fails the test
that uses it and nothing plays by accident.

The fixtures in `fixtures/faux/` are conversations the areas that test against the provider start
from: `greeting` (text, slow and thinking turns, a fallback), `tool-batch` (two tool calls in one
answer, then the results), `errors` (429 once then success, overload, 401, context overflow, budget
exceeded, an error after half an answer), `cut` (a cut stream then the retry), `compaction`
(overflow then success), `budget` (a lead spawning two workers, with the usage and cost of each
answer, for area 17) and `slow-stream` (a long slow answer for client snapshots).

What a loop test has: `Faux::open` for a stream without boxing, `Provider::stream` for the boxed
trait object, `FauxStream::next_event` for the next event with its due time,
`ResponseStream::next_due` for the due time through the trait, `seam_llm::faux::drive` to run a
stream to its end with no runtime, and `Faux::requests` for the requests the loop built, in order.

`tests/faux.rs` proves the package's "done when": a whole conversation (a question, a batch of
two tool calls, the results, the answer) runs on `faux` alone through `Provider` with a no-op
waker; `cut_after` gives the same events on every run for every n; the same script gives the same
sequence whatever the polling; time is virtual; errors, usage, cost and stop reasons are the
script's; and a lead with two workers on one provider spend a known sum.

## Errors

`ApiError` is the error of a model call: it travels on the wire with a stable code and retry hints.
`faux::ScriptError` is the fake provider's own, for a script that cannot be played; it is found
when the provider is built, before any request, and never travels.
