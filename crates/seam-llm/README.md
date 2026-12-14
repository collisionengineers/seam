# seam-llm

What it is for: the model layer of Seam ([15 · Models](../../plans/areas/15-models.md)). Today it
holds the wire types only: `Request`, `Message`, `Block`, `StreamEvent`, `Usage`, `Cost`,
`StopReason`, `Done`, `ApiError`, `ModelRef`, `FamilyId` and `RawJson`, together with their serde
implementations and JSON Schema exports. The fake provider, HTTP transport, wire families,
registry, usage/cost calculation and scheduler arrive with packages L2 to L25.

Must never depend on: any crate of this workspace other than `seam-base`. It never touches the
store, the bus or `seam-proto`, and package L1 does no I/O and has no async code.

Tests: `tests/` (`wire.rs` for exact JSON shapes and version compatibility, `schema.rs` for
exported JSON Schemas, `round_trip.rs` for property tests).

## Wire rules

Every public type derives or implements `schemars::JsonSchema`, and its doc comment is its
reference documentation (written as wire-format reference text with no Rust API names or rustdoc
link syntax). `seam_llm::schemas()` lists every exported schema for `10/P6` (`xtask schema`) to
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
