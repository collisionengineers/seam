# seam-safety

What it is for: what a principal may do. For now the capability set only: the type, the cut of a
child's set from its parent's, requested against effective, and serialisation
([17 · Safety, "Principals and capabilities"](../../plans/areas/17-safety.md)). Rules and their
engine, approvals, budgets by reservation and the audit log join it in later packages of area 17.

Two crates share the work:

- `seam-proto`'s `capabilities` module holds the data types, as they travel (serde) and as their
  schema (schemars), because clients receive the set in `hello`. Nothing in them is assumed: every
  limit is stated (`5` or `"unlimited"`), unknown fields are refused, a root has one spelling, an
  MCP match is one of two explicit forms. A restriction this build does not understand is a decode
  error, never a silently wider set.
- `cut/` here: the declaration at the top of `cut/mod.rs` names every field, nested ones included,
  with its policy; the macro in `cut/declare.rs` generates the cut, the containment check and the
  reporting from it, so a field cannot be mentioned without being cut. `EffectiveCapabilities` is
  the set an agent may act with; only the cut makes one, so a decoded snapshot confers nothing.

Dependencies: `seam-proto` (the data types), `schemars` and `serde` (the leaf and the grant);
`proptest` and `serde_json` for the tests.

Must never depend on: the node, the store, the bus, the tools, or anything that does I/O. It is pure:
it compares sets, it opens nothing. The principal is a plain string until `seam-base` gives it a
type.

Tests: beside the code, in `src/` (one example per field, from the plan's definition and the
wire); the property tests in `tests/capabilities.rs`, with an oracle that computes every leaf of
the cut on its own and never calls the crate's cut or containment check, so that weakening any
one per-field check fails a test. `tests/capabilities.proptest-regressions` holds the seeds of
failures found on the way.

Adding a field to `Capabilities` or a part of it (`seam-proto`'s `capabilities`): name it with a
policy in the declaration at the top of `cut/mod.rs`, or nothing builds. Policies are traits in `cut/policies.rs`; a field's type
decides which exist for it.
