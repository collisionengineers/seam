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
sequence of operations and of records of one to three operations replays to the
same trees, checked against a plain model kept from the operations alone; a fork
and its origin never see each other's later items; whatever was acknowledged
replays byte for byte. `tests/fork_cost.rs` measures a fork at 1 000 and 50 000
items, at the origin's leaf and at an item of an inherited history, and what
preparing a record of two operations costs beside a host of other long threads.
The journal's contract is one suite, `src/testing.rs`, run for `MemoryJournal`
and exported for the tests of other crates (below).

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
derived from the parents alone, so a replayed tree has the same one. Beside each
item a thread holds the sequence of the record that committed it, eight bytes,
derived the same way; it is how a journal answer that arrives after the record
was already read back is answered with what that record did, instead of being
applied again. The cost of a fork is measured at both sizes in
`tests/fork_cost.rs`, at an inherited item as well as at the origin's leaf.

**An origin outlives its forks.** A fork reads its shared history where it was
committed. No thread is ever unloaded, deleted or archived while a fork's
history runs through one of its items: [`tree::Threads::is_shared`] says whether
one does, and whatever unloads or purges a thread one day (a snapshot loader, a
history purge) must ask. Today nothing is ever removed, so nothing breaks; the
rule binds what is built later.

## The journal

A **record** carries one or more [`operation::Operation`]s, applied all or none,
as commit rule 4 of area 14 needs (a turn's end and what follows from it are
one record). Each operation of a record is checked as the ones before it in the
record would have left the trees, so an item may follow the item committed just
before it in the same record, and a fork may be taken at that item. The
checking is done on a draft that copies only what the record touches: the
threads it changes, and of those only what it appends to them, never an item
they already hold. So preparing a record costs in proportion to what the record
touches, not to the host. Measured in `tests/fork_cost.rs` (debug build), beside
twenty other threads of 5 000 items: a one-operation `prepare` takes 2.4 µs and
a two-operation one 3.5 µs, the record's own thread at 1 000 or at 50 000 items
alike. The copy of the whole host that the first version made took 39 ms there,
at every turn's end of every agent on the node.

**The changes contract.** Every operation's thread is among
[`journal::Prepared::changes`], and every thread in `changes` was started, by the
trees before the record or by the record itself. The trees check it where a
record is built ([`tree::Threads::prepare`]), the journal where it accepts one,
and the trees again where one is read back; a record that breaks it is refused
there ([`tree::Error::InvalidRecord`]), never acknowledged and found at replay.

**Revisions are the journal's.** Every thread has a revision that grows by one
with each record that changes it; a thread nothing was committed to has
revision zero. The trees never count: [`tree::Threads::prepare`] says which
revisions a record was built against ([`journal::Prepared::expects`]) and
which threads it changes ([`journal::Prepared::changes`]), the journal refuses
a record built against any other revision ([`tree::Error::Conflict`], below or
above), and answers a written record with the new revisions
([`journal::Record::revisions`]), which the trees take as they are when they
apply it. A record may change a thread without holding an operation for it (a
call the node answers on a thread's object alone): its revision moves all the
same, and the tree follows the journal, by the reply it applies or by reading
the journal back.

**Two phases.** [`tree::Threads::prepare`] checks a record against the trees
as they are and answers what the journal is to write; [`Journal::append`] is
awaited with the trees released; [`tree::Threads::finish`] applies the journal's
answer. A record is applied once: if the trees hold it already, because
[`tree::Threads::catch_up`] got there first while the journal's answer was on
its way, `finish` applies nothing and answers with what the record did when it
was applied, read back from the items it committed. A host that owns both uses
[`tree::Threads::commit`], which does the three in one call. The trait's methods
return futures; the crate takes no asynchronous runtime, and whoever awaits
supplies the waiting.

**What is written can be read back.** An operation whose item nests deeper than
[`tree::MAX_VALUE_DEPTH`] (100) is refused before the journal: the journal's
decoder stops at 128 nested arrays and objects. An item of a kind this build
does not know is kept as its JSON text and has no such limit, and whatever was
acknowledged replays byte for byte (`whatever_was_acknowledged_replays_byte_for_byte`).

The trait maps onto the committer of
[11 · The node and the store](../../plans/areas/11-node-and-store.md). The
table that says, for each part of the trait, the item of `seam-store` it maps
to, by name, or the issue that adds what is missing, is in the module
documentation of [`journal`]: the call's identity and the fingerprint, the reply
and where an adapter gets each part of it, `Written` and `Retained`, an unknown
outcome, publication and `replay`, time and revisions. It is written against
`seam-store` as it stands, and no adapter is built here (that is 14/A3).

**A retained key.** The tree applies a record only when the journal says it was
written *now*. A journal that keeps idempotency keys answers a record under a
retained key with [`journal::Reply::Retained`], and the tree changes nothing:
the live tree is always what the journal holds, also on a replayed keyed call.
A key reused with another fingerprint is [`tree::Error::KeyReused`]. A call's
identity is the store's ([`journal::Call`]): the principal, the method and the
key together, so the same key under two methods is two calls. How a call comes
under a key (who assigns it, how the fingerprint is made) is the host's: area
11's committer does it, and `testing::Keyed` does it over any keyless journal for
the trees' own tests.

**An unknown outcome.** When the journal answers [`tree::Error::Unknown`], the
record may or may not be durable. The tree applies nothing, and every thread
the record changes refuses further operations ([`tree::Error::Unsettled`]), and
no fork is taken from such a thread, until the journal has been read back from
there ([`tree::Threads::catch_up`]): the record is then applied if it is in the
journal and is not if it is not. The other threads go on meanwhile; what they
commit past the uncertain record is applied and remembered, so that reading
back skips it.

**Reading back.** [`tree::Threads::replay`] builds the trees from the journal
and [`tree::Threads::catch_up`] applies what the journal holds that the trees
do not. Others may commit to the journal between a record the trees hold and
the next one a host commits: then the journal's answer does not follow what the
trees hold, [`tree::Threads::finish`] refuses it with [`tree::Error::Behind`]
(the record is in the journal), and reading back applies it with what came
before it; [`tree::Threads::commit`] does that by itself. A record read back
is checked whole before any of it is applied, every operation against the trees
as the record's earlier operations leave them and every revision against a
thread that is started; one that does not hold is [`tree::Error::Corrupt`] at
its sequence and changes nothing, so the trees are exactly as they were and the
next reading answers the same error. A record that cannot be decoded stops the
reading at its sequence, and nothing after it is given.

**What an adapter must not do.** The adapter that maps this trait onto
`seam-store` (14/A3) hands each operation to the store as a `Change` whose
payload is the operation's value. It must not pass an item of a kind this build
does not know through that value: re-encoding it through `serde_json::Value`
loses what the item keeps as text (a number's digits, an exponent, the order of
fields), and what was acknowledged would no longer replay byte for byte. Until
`seam-store` carries a payload byte for byte (issue #84, a raw payload form), the
adapter keeps such an item out of the store, or the thread that committed one
is not served through the store: which of the two is 14/A3's to decide, and its
tests show it.

[`journal::MemoryJournal`] keeps each record as the JSON text it was written
as, so reading back goes through the same decoding a file would: each operation
from its own text. It keeps keys as the committer does, scoped to the principal,
the method and the key, and rebuilds them from the records alone when it is
opened again ([`journal::MemoryJournal::reopen`]). Its clock is a counter.

## The conformance suite

`src/testing.rs` is behind the feature `test-support` and, for the crate's own
tests, `cfg(test)`. It holds:

- `conformance`: the journal's contract as the trees need it, each part an
  `async` function generic over an implementation of [`Journal`], taking a way
  to make an empty journal: revisions from the journal; several operations one
  record, all or none; a record without a tree operation moving the revision;
  only what was written applied, against a retained key, driving the
  implementation itself and also after the journal is opened again from what it
  stored (the caller passes the way to reopen it), with the same key under two
  methods as two calls; a conflict above and below the current revision; an
  unknown outcome settling its thread until the journal is read back;
  `replay(since)`; and an undecodable record stopping the reading at its
  sequence (that one takes a journal already holding the record).
- `Keyed` and `Faulty`: journals over any implementation, with idempotency keys
  and with `Unknown` on cue, for the parts of the contract the trees' own tests
  need over a journal that keeps no keys or fails on no cue.
- `block_on`: drives the crate's own futures without a runtime; they are ready
  at the first poll. Its waker is a no-op, so it cannot drive a future that
  another task makes ready.

The suite owns no executor. Its functions are `async`, and the caller awaits
them on its own: the store's adapter (14/A3) runs it over the real committer,
whose replies are completed by another task, on whatever executor it has.
`seam-agent = { workspace = true, features = ["test-support"] }` under
`[dev-dependencies]`, then each `seam_agent::testing::conformance::…` function
from a `#[test]` that awaits it. The crate's own tests run it over
[`journal::MemoryJournal`] with `block_on`, and over a journal whose replies
become ready from another thread after a delay on a waker that thread wakes.
