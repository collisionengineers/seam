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
reference documentation. `seam_llm::schemas()` lists every exported schema for `10/P6` (`xtask
schema`) to pick up.

- Unknown fields on structs and known tagged variants are ignored (`plans/areas/10-protocol.md`,
  "Messages", rule 2).
- Open string enums (`FamilyId`, `ImageDetail`, `CacheTtl`, `StopReason`, `ApiErrorCode`) keep
  values this build does not know in an `Unknown` variant made only through `from_wire`.
- Tagged enums (`Block` and `StreamEvent`) keep unknown `"kind"` objects verbatim as `RawJson` in
  their `Unknown` variant, so a newer build's block or event kind round-trips byte-for-byte.
- `RawJson` fields (`ToolSpec.parameters`, `ToolUseBlock.input`, `ProviderData.opaque`,
  `ApiError.details`, `Done.raw_usage`, and the raw payload of `UnknownBlock` /
  `UnknownStreamEvent`) keep the exact JSON text they arrived as. Decode types that contain them
  directly from JSON text (`serde_json::from_str`, `from_slice`, `from_reader`, or a `&RawValue`),
  **never** via `serde_json::from_value`.
- Floating-point fields (`Request.temperature` and the fields of `Cost`) must be finite; non-finite
  values (`NaN`, `±∞`) are refused during serialization instead of silently turning into JSON
  `null`.
