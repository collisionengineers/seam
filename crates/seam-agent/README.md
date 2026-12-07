# seam-agent

What it is for: the agent core
([01 · Architecture, "The crates"](../../plans/01-architecture.md#the-crates);
[14 · The agent core](../../plans/areas/14-agent-core.md)). Today it holds the
thread model only: item and thread types, the tree operations (append, branch,
fork by reference, active branch) and the journal trait. The loop, the queues,
tools, context and compaction arrive with their own packages.

Must never depend on: the store, the node or any client crate. It depends on a
trait for the journal ([`journal::Journal`]) and will depend on one for the
broker, so that `seam exec` and tests can host it. It does no I/O.

Tests: `tests/`. `tests/tree.rs` has the property tests of the package: any
sequence of operations replays to the same trees, checked against a plain model
kept from the operations alone; a fork and its origin never see each other's
later items; whatever was acknowledged replays byte for byte.
`tests/fork_cost.rs` measures a fork at 1 000 and 50 000 items, at the origin's
leaf and at an item of an inherited history.

## The thread model

A thread is a tree of immutable items ([`seam_proto::item`]). Every item has an
ID: the thread that committed it and its position there. A thread holds only
the items it committed itself. A **fork** is a new thread whose history is its
origin's up to one item, by reference: it holds a pointer and a position
([`tree::Fork`]), copies nothing, and neither thread can change what the other
sees, because items are immutable and each thread only ever appends under items
in its own history. The **active branch** is the path from the root to a
thread's leaf; **branching** moves the leaf to an older item and the next item
continues from there. Nothing is deleted.

Whether an item is in a thread's history is answered without walking the
history. Each thread indexes its own items' tree ([`tree::Thread`]: every item's
own parent, its depth, and jumps to its ancestors 16·2^k levels up), so "is this
item the fork point or above it" costs a bounded number of jumps and at most 15
single steps, whatever the thread's length. A fork's history may run through
several threads (a fork of a fork); the question goes from fork point to fork
point, once per thread on the path, and never from item to item. The index is
derived from the parents alone, so a replayed tree has the same one. The cost of
a fork is measured at both sizes in `tests/fork_cost.rs`, at an inherited item
as well as at the origin's leaf.

**An origin outlives its forks.** A fork reads its shared history where it was
committed. No thread is ever unloaded, deleted or archived while a fork's
history runs through one of its items: [`tree::Threads::is_shared`] says whether
one does, and whatever unloads or purges a thread one day (a snapshot loader, a
history purge) must ask. Today nothing is ever removed, so nothing breaks; the
rule binds what is built later.

## The journal

One [`operation::Operation`] is one journal record. [`tree::Threads::commit`]
checks an operation against the trees as they are, hands it to the journal
with the revisions it was built against (the thread's, and for a fork the
origin's too), and changes the tree only after the journal has the record.
[`tree::Threads::replay`] applies the records in sequence order and gets the
same trees.

**What is written can be read back.** An operation whose item nests deeper than
[`tree::MAX_VALUE_DEPTH`] (100) is refused before the journal: the journal's
decoder stops at 128 nested arrays and objects. An item of a kind this build
does not know is kept as its JSON text and has no such limit, and whatever was
acknowledged replays byte for byte (`whatever_was_acknowledged_replays_byte_for_byte`).

The trait maps onto the committer of
[11 · The node and the store](../../plans/areas/11-node-and-store.md) like
this:

| Here ([`journal::Journal`]) | `seam-store` |
|---|---|
| `expects`: the thread's revision, 0 for a thread not yet committed; for a fork also the origin's | `Proposal { expects }`, with the thread's ID as the object name; an object changes revision once per record that changes it |
| the operation | one `Change { object: the thread, kind: the operation's name, payload: the operation }` |
| [`journal::Reply::Written`] with the sequence | the sequence `submit` answers with |
| [`journal::Reply::Retained`] with the sequence of the record already there | the committer's answer to a retained idempotency key (S2b): the original sequence, and nothing appended |
| [`tree::Error::Conflict`] | the committer's `conflict` |
| `replay` | the journal read back in sequence order, each record's thread change decoded as an operation |

**The boundary for a retained key.** The tree applies an operation only when
the journal says it was written *now*. A journal that keeps idempotency keys
answers an operation under a retained key with [`journal::Reply::Retained`], and
the tree changes nothing: the live tree is always what the journal holds, also
on a replayed keyed call. The keys are the implementation's, since the trait
has none: how an operation comes under a key (the call's key, principal and
fingerprint) is left to the host and the adapter, and a host that resolves a
retained key before it builds an operation never reaches `commit` with it.
`a_key_the_journal_retained_changes_nothing_and_the_trees_stay_what_the_journal_holds`
is the test of this boundary.

[`journal::MemoryJournal`] keeps each record as the JSON text it was written
as, so reading back goes through the same decoding a file would. It keeps no
keys: every operation is written.
