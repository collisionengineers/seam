# seam-proto

What it is for: the Seam protocol ([10 · The protocol](../../plans/areas/10-protocol.md)). Today it
holds the base types (the cursor, the protocol error, `hello` and `capabilities`, the data of
`seam-proto`'s `hello.granted` for agents; the cut of a child's set is `seam-safety`'s), the
[`item`]s of an agent's thread ([14 · The agent core](../../plans/areas/14-agent-core.md), "Data")
and the framing of a byte stream: `frame` is the frame format and its decoder, `mux` the streams of
one connection and their flow control. Both take bytes and give bytes. Dispatch, with the write
scheduler, arrives with its own package. `schema` lists every wire type once (adding one is a line there)
and `reference` turns the list into the generated reference, without I/O. IDs and addresses are in
`seam-base`.

Must never depend on: any crate of this workspace other than `seam-base`, and nothing that does I/O.

Tests: `tests/`, and beside the code for what only the inside can reach. `tests/exchange.rs` moves
1 GiB each way over 16 streams through a 64 KiB pipe; `tests/fuzz.rs` holds the fuzz targets, run
for long by `cargo xtask fuzz`. `tests/generated.rs` compares the committed JSON Schemas and pages in
`docs/src/reference/protocol/` with what the types produce; `cargo xtask schema` writes them.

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

An item's kind is tagged `kind`. A kind this build does not know is kept as [`item::UnknownItem`]:
the JSON text of the kind as it arrived, so that a newer node's new kinds pass through an older
client with nothing lost (not a digit of a number, not an exponent, not the order of a field,
however deep it nests). So are the nested tagged kinds of a known item: a tool call's state, its
links, a system change ([`item::UnknownVariant`]). An unknown item is made only by decoding or by
[`item::UnknownItem::from_text`], which refuses every kind this build knows, so nothing is ever
written under a known tag with another kind's payload. A known kind is decoded into its type and
written again from it: numbers keep their value but not their spelling, fields this build does not
know are dropped, and the fields come in the type's order. `tests/items.rs` holds all of this.

Decoding an item, an operation on one, or any of these kinds needs `serde_json`: the kind is read
from its text, as a `RawJson` is, and from a value it is an error, never a loss.
