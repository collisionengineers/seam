# seam-base

What it is for: what other Seam crates share
([01 · Architecture, "The crates"](../../plans/01-architecture.md#the-crates)). Today it holds object
IDs and the addresses people type ([10 · The protocol](../../plans/areas/10-protocol.md),
"Addresses"). Time, paths and the layout arithmetic arrive with the packages that need them.

Must never depend on: any other crate of this workspace. It does no I/O.

Tests: `tests/`.

## Wire forms

All of these are JSON strings. Only one spelling of each is accepted.

| Type | Form | Example |
|---|---|---|
| `NodeId` | `node_` and 16 lower-case hex digits | `node_00000000000000ab` |
| `SessionId`, `WindowId`, `PaneId`, `ThreadId`, `ClientId` | prefix (`ses`, `win`, `pane`, `thr`, `cli`), the node's 16 hex digits, incarnation, counter | `pane_00000000000000ab_3_17` |
| `Address` | `session:window.pane`, `team/agent` or `#task`, each optionally after `@node/` | `@rowan/main:1.0` |

A name inside an address, a node's name included, is not empty and has no white space, control
character, format character (bidirectional overrides, zero-width characters, the byte order mark)
or `@ / : . #`. The schemas publish these forms as patterns.
