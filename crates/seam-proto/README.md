# seam-proto

What it is for: the Seam protocol ([10 · The protocol](../../plans/areas/10-protocol.md)). Today it
holds the base types: the cursor, the protocol error, `hello` and the capability set
(`capabilities`, the data of `seam-proto`'s `hello.granted` for agents; the cut of a child's set
is `seam-safety`'s). Framing, codecs, dispatch and schema generation arrive with their own
packages. IDs and addresses are in `seam-base`.

Must never depend on: any crate of this workspace other than `seam-base`, and nothing that does I/O.

Tests: `tests/`.

Every public wire type derives the JSON Schema, and its doc comment is its reference documentation.
Unknown fields are ignored, with one exception: the capability set, which is a ceiling, refuses
what it does not understand (a limit left out or a restriction it cannot read would be a wider
set than the one that was sent). A string enum keeps a value it does not know as `Unknown`, so
that a newer peer does not break an older one.

`Error.data` is `RawJson`: the text that arrived is the text that leaves. So `Error` is decoded
from the message text: `serde_json`'s `from_str`,
`from_slice` or `from_reader`, or a `&RawValue` or `Box<RawValue>` cut from it.

- **Never from a `serde_json::Value`.** `from_value` succeeds and changes the data without an error:
  a number can lose digits and an object's keys are reordered. A dispatcher that reads the envelope
  keeps the rest as `RawValue`.
- Through `#[serde(untagged)]`, an internally tagged enum or `#[serde(flatten)]`, decoding fails
  with an error.
