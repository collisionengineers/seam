# seam-store

The node's authoritative journal and single committer. The API follows
[11 · The node and the store](../../plans/areas/11-node-and-store.md#the-store).

`Committer::open` verifies the journal and rebuilds revisions. Hold the node's
exclusive home lock and use its existing journal directory for the lifetime of
the committer. Run it on a blocking thread. Actors use cloneable `Proposer`
handles, whose futures resolve after publication. The committer checks revisions
in arrival order, including the changes already staged in the batch. Every
changed object needs an expectation, and events need a nonempty object and kind.
Each object advances one revision per commit that changes it, including commits
with multiple events for that object.

The journal uses numbered files starting at `00000001.tmcj`. A version 1 line
consists of the ASCII version, eight hex digits for the JSON byte length, eight
hex digits for the CRC-32C of those JSON bytes, and the compact UTF-8 JSON object,
separated by single ASCII spaces and terminated by LF. A record has up to 4 MiB
of JSON. Each record gets the next sequence, starting at one. Its events share
that sequence and timestamp and keep their order within the record. Consumers
advance a cursor only after the entire record. The committer rolls the segment
before a record would pass 64 MiB. It syncs the old segment before creating its
successor and syncs the directory before appending to the new segment. It syncs
the active segment before publishing the batch. On open it syncs the replayed
active segment and the directory before accepting proposals.

`scan` visits the verified prefix in order and reports the first failure.
Opening for writes requires a clean journal. Truncation and repair are S2a,
keyed-call metadata and lookup are S2b, and incarnation management is S2c.
The incarnation is supplied when opening the committer.

Must never depend on node or client crates. The private `files` module is the
temporary home of platform-specific file operations until `seam-sys` exists.
The temporary object, event, sequence, revision, time and incarnation
representations are local while the base and protocol types are built.

Tests live beside the journal and committer code.
