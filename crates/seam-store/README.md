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

The journal uses numbered files starting at `00000001.tmcj`. Supported record
formats live in one version table (`journal::FORMATS`), ordered from oldest to
newest so there is one place that defines supported versions; `encode` selects
the matching entry (version 1 for unkeyed commits, version 2 for keyed commits)
and `decode` and torn-tail classification accept all entries. A version 1 line
consists of the ASCII version, eight hex digits for the JSON byte length, eight
hex digits for the `CRC-32C` of those JSON bytes, and the compact UTF-8 JSON
object, separated by single ASCII spaces and terminated by LF. Version 2 adds a
keyed record's `call` metadata and covers the version byte `"2"` followed by the
JSON in `CRC-32C`. A record has up to 4 MiB of JSON. The scanner checks the
version before any other field. An unsupported version leaves the verified
prefix available for reads and prevents opening for writes. S2a recovery and
repair must leave unsupported or malformed version headers untouched: this build
cannot tell a damaged version header from a newer format, so `repair`,
`run_repair` and the read-only notice refuse both and change no file. A record of
a supported version with a bad body, checksum or call metadata is ordinary damage,
and the bytes its header claims by its length are that record's, a line feed
among them or not; only a line that starts where a record is expected and has an
unsupported or malformed version token is a version problem. One function
(`Report::version_problem`) decides, for the notice, `examine`, `repair` and
`run_repair` alike.

Each record gets the next sequence, starting at one. Its events share that
sequence and timestamp and keep their order within the record. Consumers advance
a cursor only after the entire record. The committer rolls the segment before a
record would pass 64 MiB. It syncs the old segment before creating its successor
and syncs the directory before appending to the new segment. It syncs the active
segment before publishing the batch. On open it rewrites and syncs the replayed
active segment and syncs the directory before accepting proposals, so even pages
left in the OS cache after an earlier uncleaned failed sync are durable before
new commits build on them.

`scan` visits the verified prefix in order and reports the first failure. It
changes nothing. Beside a live committer it can see records that are not synced
yet; limiting it to the published sequence is left to `11/S5`.

## Durability

- **Group commit, sync before answer.** Up to 64 waiting proposals are written
  and covered by one sync. Revisions, publication and replies follow it.
- **`store_fault`.** A coordinated fault gate shared by the committer and all
  `Blobs` handles stops every mutation on the first failed write or sync. No
  batch is published or acknowledged once a journal or blob write or sync has
  failed, even if the failure races with an in-flight batch. Nothing is retried.
  Unsynced bytes of a failed batch are truncated off the active segment.
  The gate is checked before each publication and before each reply, so a fault
  recorded at any point (also inside a publish callback, or by a blob write on
  another thread) publishes nothing further and answers every proposal not yet
  answered with `store_fault`, also where its record is already synced.
  `store_fault` therefore means "not known": after the restart, a keyed retry
  returns what was really committed, and an unkeyed caller re-reads the state.
- **Torn tail.** An unterminated last line of the last segment whose non-NUL
  bytes are a valid prefix of a supported record format (including trailing NUL
  padding to a block boundary, or trailing NULs alone) is cut off at open,
  rewritten and synced. An empty last segment is removed and created anew so the
  directory sync covers its entry.
- **Damage and unsupported or malformed versions.** Any other verification
  failure — interior corruption, missing segment ranges, impossible prefixes at
  EOF, a complete last record with a bad checksum, an unpersisted zero hole
  before later out-of-order bytes, or an unsupported or malformed format
  version — changes nothing: `seam_store::open` returns `Opened::ReadOnly` on
  the verified prefix (whose `ReadOnly::proposer` answers mutations and keyed
  retries with `store_fault`), with `ReadOnly::notice` naming the stopping point
  and next step.
- **Finishing a repair uses the journal as found.** A record that verifies is
  never removed, moved out or cut off: the stored offset is used only where the
  bytes are still the damage it was written for. An existing `*.damaged` copy or
  staging name is never overwritten (its own earlier result is recognised by its
  bytes, otherwise a new name is taken). A `repair.pending` that is found when
  every segment verifies and nothing is half done is removed with a synced
  removal and nothing else changes; `seam store repair --apply` is always safe.
- **Repair never changes journal bytes in place.** The verified prefix of the
  damaged segment is written to a new file and synced; the original takes a
  free `*.damaged` name (never over an existing one); the new file takes the
  segment's name; the folder is synced; `repair.pending` is removed and the
  folder synced again. `repair.pending` is stored whole before anything it
  names exists, and nothing it names is required. A retry relies on no name it
  did not make durable itself: every attempt begins by listing the directory
  and putting back every `*.moving` (the one transit name there is; if the base
  name is taken as well, repair stops and names both files); it stores
  `repair.pending` again; and it renews every file it finds and keeps (renamed
  away and back, and synced, because a failed folder sync drops waiting renames
  while their names stay visible) before it creates or places anything. A file
  the repair itself moved goes back through the name it came from when that is
  free, so that the removal of the old name is durable too. A file under the
  staging name is judged by its bytes against the verified prefix: the prefix
  is used; a shorter beginning is removed; the prefix and more is the segment
  itself and is placed; anything else is renamed to the next free `*.N.unknown`
  and never removed. The attempt that finishes reports every `*.damaged` and
  `*.unknown` it finds by listing, and looks at the journal again before it
  removes `repair.pending`: harm in the repaired segment is an error. Names
  reserved for repair: `repair.pending`, `repair.pending.tmp`, `*.repair`,
  `*.moving`, `*.damaged`, `*.unknown`. A foreign file under one of them may
  stop repair with an error that names it; it is never overwritten or removed.
  At every point the original bytes exist whole under
  the segment's name or under `*.damaged`. A claimed record length is believed
  only as far as nothing inside it is a record of its own (a whole record, or a
  well formed header of an unsupported version), and never beyond the largest
  record the store writes. The output of `repair --apply` states the last
  sequence the journal now holds.
- **A repair that was started is finished first.** While `repair.pending`
  exists, `open` and `Committer::open` start read-only (`ReadOnly::notice` names
  `seam store repair --apply`) and `examine` reports the pending repair as
  `run_repair` without `--apply` does. `repair.pending` is only written whole
  (temporary name, sync, rename, directory sync), also when a failed repair puts
  it back. The reasons in it are the journal's own constants (`journal::REASONS`).
- **Blobs.** `Committer::blobs` stores content under its `SHA-256`: temporary
  name, sync, rename, folder sync, and only then returns the name (provided no
  store fault occurred concurrently), so a record can only name a durable blob.
  Orphan temporary files and unreferenced blobs are left for the sweep.
- **Stop and repair contract (`seam store repair`).** When the node starts
  read-only, `ReadOnly::notice` instructs the operator either to upgrade `seam`
  (when the stopping reason is `unsupported format version`) or to stop the node
  and run `seam store repair`. `run_repair` is the library implementation of
  that command:
  - healthy or torn-only journal: prints `journal is healthy; nothing to repair.`
    and writes nothing;
  - damaged journal with `apply = false` (`seam store repair`): prints the
    verified sequence, every unreadable record span and missing segment range
    (`Unreadable::MissingSegments { first, last }`), any stranded readable
    sequences, and the `seam store repair --apply` instruction, writing nothing;
  - damaged journal with `apply = true` (`seam store repair --apply`): validates
    that target segments are writable before changing any filenames, copies the
    damaged segment, records durable pending-repair state so retries continue to
    report the repair until all segment cuts and directory updates are durable,
    sets removed data aside in `*.damaged` files, and prints the repaired
    sequence and set-aside filenames;
  - unsupported or malformed version token (`3`, `10`, `v2`, `02`) anywhere at or
    after the stopping point: prints upgrade guidance, returns
    `Error::UnsupportedVersion` and modifies nothing on disk. What an operator
    does when the header really is damaged is not decided here (#90).

## Boundaries

Incarnation management is `11/S2c` (#20); the incarnation is supplied when
opening the committer. The `seam` CLI binary (`11/S1` #16, `03/X2` #3) and
`seam-node` (`11/S3` #22, `11/S4` #23) do not exist yet, so `run_repair`,
`examine`, `repair`, `open`, `open_with_key_retention` and `ReadOnly::notice`
are library entry points here.

Must never depend on node or client crates. The private `files` module is the
temporary home of file operations until `seam-sys` exists (#52). The temporary
object, event, sequence, revision, time and incarnation representations are
local while the base and protocol types are built.

## Tests

Tests live beside the code. `src/durability.rs` runs fault matrices and
regressions on the simulated disk in `src/files/sim.rs`.
`src/durability/cross_version.rs` is the cross-version proof of ruling N39:
frozen version 1 and version 2 records in one segment, restart and rollover;
every torn prefix of a version 1 and of a version 2 record; unknown and
malformed versions; and a fault matrix over a keyed workload (every operation
failed, torn, killed or crashed, each followed by a restart or a power cut, with
the callers' replies delivered or lost) whose oracle is that an answered key
replays its sequence and stored result, and that a key names one record.

**What `files::sim` models:**
- separate visible (OS cache) and durable (platter) contents and directory
  entries;
- short successful `write` calls (exercising the shared `write_all` continuation
  loop on every multi-byte write) and short writes followed by an I/O error
  (`Tear`, `Crash`);
- lost file and directory syncs (`Fail`, `Tear`, `Crash`) that clear the pending
  dirty state while leaving unpersisted bytes or names visible until a power
  cut, so a subsequent `fsync` without rewriting or re-dirtying does not persist
  them;
- process termination before (`Kill`) or midway through (`Crash`) any create,
  append, rewrite, truncate, rename, remove, file sync or directory sync,
  skipping user-space cleanup;
- clean power cuts, prefix-torn power cuts, out-of-order persistence of unsynced
  writes (a later write reaching disk while an earlier unsynced range leaves
  zeros), and partial persistence of unsynced directory changes (a subset of
  renames/creates surviving an interrupted or torn directory sync).

**What `files::sim` does not model:**
- storage media or firmware that reports `fsync` success and later drops or
  alters those durable bytes (media bit-rot is caught on read by `CRC-32C` and
  opens read-only);
- concurrent writers violating the exclusive home lock (`11/S1`);
- durable creation of the parent `journal/` and `blobs/` directories (`11/S1`);
- kernel- and hardware-level `fsync` / Windows `FILE_FLAG_BACKUP_SEMANTICS`
  execution below `std::fs::File::sync_all` (both builds execute the same
  `files.rs` call sites).
