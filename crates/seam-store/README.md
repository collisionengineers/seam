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

`scan` visits the verified prefix in order and reports the first failure. It
changes nothing. Beside a live committer it can see records that are not synced
yet; limiting it to the published sequence is left to `11/S5`.

## Durability

- **Group commit, sync before answer.** Up to 64 waiting proposals are written
  and covered by one sync. Revisions, publication and replies follow it.
- **`store_fault`.** The first failed write or sync, of the journal or of a blob,
  stops every mutation until the store is opened again. Nothing is retried. The
  committer cuts the unsynced bytes of the failed batch off the segment: after a
  failed sync Linux keeps them readable but may never write them, and a restart
  would build new commits on them.
- **Torn tail.** An unterminated last line of the last segment that can be the
  start of a record is cut off at open, and the cut is synced. If the sync at
  open fails, the segment is written over itself, so that the next start's sync
  covers every byte. An empty last segment is created anew for the same reason.
- **Damage.** Anything else that fails verification changes nothing:
  `seam_store::open` returns a read-only store on the verified prefix. This
  includes a complete record with a wrong checksum at the very end, and what a
  power cut leaves if it wrote a later part of an unsynced batch and not an
  earlier one.
- **Blobs.** `Committer::blobs` stores content under its SHA-256: temporary
  name, sync, rename, folder sync, and only then returns the name, so a record
  can only name a durable blob. A temporary file left by a stopped process and a
  blob no record names are for the sweep, which does not exist yet.
- **Repair.** `examine` is what a person is shown, `repair` is `seam store
  repair`: it ends the journal at the verified prefix and keeps all it takes out
  in `*.damaged` files. There is no `seam` binary yet; these are library calls.

Not covered: a second failure while the committer cleans up after the first (the
process killed between the failed sync and the cut, or the cut itself failing),
and a disk that reports a sync as done and loses the data. The caller creates the
journal and blob folders and makes those folders themselves durable.

## Boundaries

Incarnation management is `11/S2c`; the incarnation is supplied when opening the
committer.

Must never depend on node or client crates. The private `files` module is the
temporary home of file operations until `seam-sys` exists (issue 52). The
temporary object, event, sequence, revision, time and incarnation
representations are local while the base and protocol types are built.

## Tests

Tests live beside the code. `src/durability.rs` runs scenarios on the faulty disk
of `src/files/sim.rs`, which keeps apart what is visible and what is durable and
can fail, tear or drop any one of the store's writes and syncs.
