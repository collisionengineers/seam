# seam-proto

What it is for: the Seam protocol ([10 · The protocol](../../plans/areas/10-protocol.md)). Today it
holds the base types (the cursor, the protocol error, `hello` and `capabilities`, the data of
`seam-proto`'s `hello.granted` for agents; the cut of a child's set is `seam-safety`'s), the
[`item`]s of an agent's thread ([14 · The agent core](../../plans/areas/14-agent-core.md), "Data")
and the framing of a byte stream: `frame` is the frame format and its decoder, `mux` the streams of
one connection and their flow control. Both take bytes and give bytes. `message` holds the control
envelopes, `dispatch` the typed routes and per-connection writer, and `mutation` the journal
interface. Schema generation follows in P6. IDs and addresses are in `seam-base`.

Must never depend on: any crate of this workspace other than `seam-base`, and nothing that does I/O.

Tests: `tests/`, and beside the code for what only the inside can reach. `tests/exchange.rs` moves
1 GiB each way over 16 streams through a 64 KiB pipe; `tests/fuzz.rs` holds the fuzz targets, run
for long by `cargo xtask fuzz`.

## Driving a connection

After hello, construct a `dispatch::Connection` with the agreed limits, each side's capabilities
and a monotonic clock. The two ends have the same API. Define a `Method` for each operation,
including its permission. Register the requests and notifications accepted from this peer
separately in `Routes`. Each dispatch checks required features and asks the front to check the
permission against the target in the original parameters. A notification cannot invoke a request.
The caller supplies the authenticated principal. Per-object authorisation belongs to the front.

- Read with `receive` and pass complete control messages to `dispatch`. The peer's ID is independent
  of our own. A `Call` goes to the handler and to the publisher. Feed publications in commit order
  to `publish` on each interested connection, including the origin. Only that connection waits for
  the reply, and later events of the same object stay behind the waiting event. An independent
  question never needs answering before a response can go out.
- `cancel` withdraws an unsent call or stops waiting for a sent one. Once a frame has started, its
  message finishes. A cancelled ID is never reused. A caller that needs to learn what committed
  follows rule 5. There is no cancellation method on the wire.
- The connection reserves 64 replies separately from 64 ordinary control messages and tracks up to
  64 outbound requests. Check `has_room` for inbound calls and retry a refused enqueue in order.
  A subscription here is a slot for accounting and object order. P4 handles lag and resync.
  `max_json_depth` counts open objects and arrays, including the envelope. A message dropped by
  the mux for size has no usable ID. Its local `limit_exceeded` leaves the connection open.
- Drive `write` until zero. The callback returns bytes actually accepted by the transport. Resume
  on readiness, credit or new work, and call `check` at `deadline` even if the socket never wakes.
  On a terminal error drop the transport. A stream has one queued chunk of at most 256 KiB.
  The writer keeps one continuation at a time, either one data frame, one framed control message,
  or a batch of up to one credit or reset per stream.

`tests/dispatch.rs` drives this API with an in-memory transport and an injected clock. The
[JSONL transcripts](../../tests/protocol/) are wire messages in order. For unknown methods and
capabilities they are one request and its reply. The other two are two requests followed by two
replies. In the cancellation transcript the caller cancels the first after sending both.
`small_events_to_ten_subscribers` is an opt-in release measurement of JSON encoding, scheduling
and framing on one thread.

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
