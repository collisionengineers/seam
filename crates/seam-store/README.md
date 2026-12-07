# seam-store

The node's authoritative journal and single committer. The API follows
[11 · The node and the store](../../plans/areas/11-node-and-store.md#the-store).

`Committer::open` verifies the journal and rebuilds revisions and retained keys.
Hold the node's exclusive home lock and use its existing journal directory for
the lifetime of the committer. Run it on a blocking thread. Actors use cloneable
`Proposer` handles, whose futures resolve after publication. The committer checks
keys before revisions in arrival order, including changes already staged in the
batch. Every changed object needs an expectation, and events need a nonempty
object and kind. Each object advances one revision per commit that changes it,
including commits with multiple events for that object.

An ordinary RPC key is scoped to the authenticated principal and method. The
node supplies that identity and a digest of the canonical method and parameters
as sent by the caller, including any caller-supplied `expect`. The digest
excludes values the node reads or generates while serving the call, such as
observed revisions, timestamps, and IDs.
A retained key with the same fingerprint returns the original sequence and
stored result, including a JSON null, without appending. A different fingerprint
returns `key_reused`. Both checks see commits staged in the current batch.
A rejected proposal reserves no key, so a retry is evaluated afresh.

The retention window defaults to 24 hours from the original commit. A replay
keeps the original deadline under the same retention setting. Use
`Committer::open_with_key_retention` to supply the window in seconds and
advertise the same value in `hello`. After expiry, an ordinary retry is
evaluated as a new call and may commit again or conflict. Clients should
re-read the affected state before retrying outside the window. Reopening uses
the current clock with the latest recorded time as its floor. Expiry observed
without a subsequent commit can be reversed by a clock correction and restart.
Mesh settlement, pinning, and
`dedupe_window_expired` for age-verifiable retries belong to
[N10](../../plans/areas/20-mesh-network.md#work-packages).

Memory for the interim key table grows with the number and size of live entries.
Reviewer runs with a million retained keys and small results used about
1.5–1.6 GB peak RSS, including the revisions and replay state. Retained results
with larger payloads use more memory. Until S5 provides a bounded key table in
`redb`, only `seam-store` can create keys.

The journal uses numbered files starting at `00000001.tmcj`. A version 1 line
consists of the ASCII version, eight hex digits for the JSON byte length, eight
hex digits for the CRC-32C of those JSON bytes, and the compact UTF-8 JSON object,
separated by single ASCII spaces and terminated by LF. A record has up to 4 MiB
of JSON. Version 2 adds a keyed record's `call` metadata and covers the version
byte followed by the JSON in CRC-32C. The current reader accepts version 1
unkeyed and version 2 keyed records in the same segment. The scanner checks the
version before any other field. An unsupported version leaves the verified
prefix available for reads and prevents opening for writes. S2a recovery and
repair must leave unsupported or malformed version headers untouched.

Each record gets the next sequence, starting at one. Its events share that
sequence and timestamp and keep their order within the record. Consumers advance
a cursor only after the entire record. The committer rolls the segment
before a record would pass 64 MiB. It syncs the old segment before creating its
successor and syncs the directory before appending to the new segment. It syncs
the active segment before publishing the batch. On open it syncs the replayed
active segment and the directory before accepting proposals.

`scan` visits the verified prefix in order and reports the first failure.
Opening for writes requires a clean journal. Truncation and repair are S2a,
and incarnation management is S2c.
The incarnation is supplied when opening the committer.

Must never depend on node or client crates. The private `files` module is the
temporary home of platform-specific file operations until `seam-sys` exists.
The temporary object, event, sequence, revision, time and incarnation
representations are local while the base and protocol types are built.

Tests live beside the journal and committer code.
