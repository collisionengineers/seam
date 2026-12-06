# seam-safety

What it is for: what a principal may do. For now the capability set only: the type, the cut of a
child's set from its parent's, requested against effective, and serialisation
([17 · Safety, "Principals and capabilities"](../../plans/areas/17-safety.md)). Rules and their
engine, approvals, budgets by reservation and the audit log join it in later packages of area 17.

Dependencies: `serde` (the set travels on the protocol and into the journal) and `schemars` (every
protocol type derives its schema). Property tests use `proptest` and `serde_json`.

Must never depend on: the node, the store, the bus, the tools, or anything that does I/O. It is pure:
it compares sets, it opens nothing. Until `seam-proto` exists it depends on no other crate of the
workspace; the principal is a plain string until 10/P1 gives it a type.

Tests: beside the code, in `src/` (one example per field, from the plan's definition); the property
tests in `tests/capabilities.rs`: a set cut from a parent is within the parent for random sets, the
cut is exact for paths and hosts, serialisation round-trips, and the schema lists every field of
`Field`.

Adding a field to `Capabilities`: the compiler stops at every `..`-free literal and pattern in
`src/capabilities.rs` and in the test generator until it is named there. Cut it with its type's
`Cut` (implement that for the type, with a test from the plan's definition); never copy it through.
Then add a `Field` variant: `tests/capabilities.rs` fails until schema and `Field::ALL` agree.
