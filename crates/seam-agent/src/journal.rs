//! The journal a thread's tree is committed to: the trait the tree needs, and
//! an in-memory one.

use std::collections::{BTreeMap, BTreeSet};

use seam_base::ThreadId;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::error::Error;
use crate::operation::Operation;

/// The caller's request behind a record that came under a key: what the
/// node's journal keeps of a call
/// (`plans/areas/11-node-and-store.md`, "The store": `call?: { key,
/// principal, method, fingerprint, result }`), without its method, which is
/// the record's operations, and without its result, which is the record.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Call {
    /// The key the caller chose, unique within `principal`.
    pub key: String,
    /// Who asked, as the node authenticated them.
    pub principal: String,
    /// A digest of the request the caller sent, as the node made it: the same
    /// request gives the same fingerprint. A key sent with another
    /// fingerprint is refused by a journal that keeps keys
    /// ([`Error::KeyReused`]).
    pub fingerprint: String,
}

/// What one record does, as the trees checked it and as the journal is asked
/// to write it ([`crate::tree::Threads::prepare`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Prepared {
    /// The revisions the record was built against, per thread: the journal
    /// refuses the record if any of them is not the thread's revision now. A
    /// thread nothing was committed to has revision zero.
    pub expects: BTreeMap<ThreadId, u64>,
    /// The threads the record changes. The journal moves each one's revision
    /// by exactly one, whether or not the record holds an operation for it,
    /// and every operation's thread is among them.
    pub changes: BTreeSet<ThreadId>,
    /// The tree operations, in order; applied all or none.
    pub operations: Vec<Operation>,
    /// The call the record answers, if it came under a key.
    pub call: Option<Call>,
}

/// One record of the journal.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The record's sequence in the journal.
    pub sequence: u64,
    /// When it was committed: milliseconds since the Unix epoch, as the
    /// store's records carry it.
    pub time: u64,
    /// What it does, in order.
    pub operations: Vec<Operation>,
    /// The revision of each thread it changed, as it is after the record. The
    /// journal counts a thread's revisions, one per record that changes it;
    /// the tree takes them from here and never counts them itself.
    pub revisions: BTreeMap<ThreadId, u64>,
}

/// What the journal answers a record with.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// Written as a new record.
    Written(Record),
    /// Not written: the journal keeps idempotency keys (`plans/areas/11-node-and-store.md`,
    /// the committer's second rule), and the record came under one it had
    /// retained, with the same fingerprint. It answers with the record that
    /// already holds the call, and the caller changes nothing.
    Retained(Record),
}

impl Reply {
    /// The record: the one written, or the one already there.
    #[must_use]
    pub const fn record(&self) -> &Record {
        match self {
            Self::Written(record) | Self::Retained(record) => record,
        }
    }

    /// The sequence of that record.
    #[must_use]
    pub fn sequence(&self) -> u64 {
        self.record().sequence
    }

    /// Whether the journal already held the record and wrote nothing.
    #[must_use]
    pub const fn retained(&self) -> bool {
        matches!(self, Self::Retained(_))
    }
}

/// Where a thread's operations are kept.
///
/// The node's journal is `plans/areas/11-node-and-store.md`'s; this is the
/// part the tree needs of it. An implementation commits one [`Prepared`] as
/// one record and reads records back in sequence order.
///
/// **Revisions are the journal's.** Every thread has a revision that grows by
/// one with each record that changes it, named in [`Prepared::changes`]; a
/// thread nothing was committed to has revision zero. The journal checks
/// [`Prepared::expects`] against them, answers with the new revisions
/// ([`Record::revisions`]) and gives the same ones when the record is read
/// back. A record may change a thread without holding an operation for it:
/// its revision moves all the same, and the tree follows.
///
/// **The boundary for a retained key.** A journal that keeps idempotency keys
/// answers a record under a retained key with [`Reply::Retained`] and writes
/// nothing; the tree then changes nothing, so the live tree is always what
/// the journal holds. How a call comes under a key is the caller's: the
/// record carries the call's key, principal and fingerprint, and the journal
/// decides with them whether it wrote.
///
/// The trait is asynchronous and used by generic type, never as a trait
/// object: an implementation does what waiting it needs inside its methods,
/// and holds no lock across an await.
// The trait is used by generic type only, never as a trait object, so whether
// an implementation's futures are `Send` is that implementation's, and the
// caller sees it: nothing is gained by writing the methods as `impl Future`.
#[allow(async_fn_in_trait)]
pub trait Journal {
    /// Commits `prepared` as one record, whole or not at all, if every thread
    /// in its `expects` is still at the revision named for it.
    ///
    /// # Errors
    ///
    /// [`Error::Conflict`] if a thread in `expects` is at another revision:
    /// nothing is written. [`Error::KeyReused`] if the call's key was
    /// retained for another fingerprint: nothing is written.
    /// [`Error::Store`] if the record was not written: the journal is
    /// unchanged. [`Error::Unknown`] if the journal cannot say whether the
    /// record is durable: it may or may not be in the journal.
    async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error>;

    /// The records after sequence `since`, in sequence order. A record that
    /// cannot be decoded stops the reading at its sequence, and nothing after
    /// it is given.
    ///
    /// # Errors
    ///
    /// [`Error::Store`] if the journal cannot be read; [`Error::Corrupt`] for
    /// a record that cannot be decoded, at its sequence.
    async fn replay(&self, since: u64) -> Result<Vec<Record>, Error>;
}

/// A journal in memory, for tests and for a host with no store.
///
/// Each record is kept as the JSON text it was written as, so reading one
/// back goes through the same decoding a file would: each operation from its
/// own text. It keeps no keys: every record is written. Its clock is a
/// counter, one millisecond per record from where it is set, so that records
/// read back with the time they were given.
#[derive(Debug, Default)]
pub struct MemoryJournal {
    /// The records, as written; `records[i]` has sequence `i + 1`.
    records: Vec<String>,
    /// The sequence of the last record written.
    sequence: u64,
    /// The time of the next record, in milliseconds since the epoch.
    time: u64,
    /// The revision of every thread a record has changed.
    revisions: BTreeMap<ThreadId, u64>,
}

/// The text a record is kept as.
#[derive(Serialize, Deserialize)]
struct Text {
    time: u64,
    changes: BTreeSet<ThreadId>,
    /// Each operation as its own text.
    operations: Vec<Box<RawValue>>,
}

impl MemoryJournal {
    /// An empty journal, whose first record is at time zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty journal whose first record is at `time`.
    #[must_use]
    pub fn starting_at(time: u64) -> Self {
        Self {
            records: Vec::new(),
            sequence: 0,
            time,
            revisions: BTreeMap::new(),
        }
    }

    /// How many records are committed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether nothing is committed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The sequence of the last record, zero for none.
    #[must_use]
    pub fn last(&self) -> u64 {
        self.sequence
    }

    /// The time of the next record.
    #[must_use]
    pub fn time(&self) -> u64 {
        self.time
    }

    /// Sets the time of the next record.
    pub fn set_time(&mut self, time: u64) {
        self.time = time;
    }

    /// The revision of `thread`: how many records have changed it. Zero for a
    /// thread nothing was committed to.
    #[must_use]
    pub fn revision(&self, thread: ThreadId) -> u64 {
        self.revisions.get(&thread).copied().unwrap_or(0)
    }

    /// The bytes of record `sequence`, as written.
    #[must_use]
    pub fn record_bytes(&self, sequence: u64) -> Option<usize> {
        self.record_text(sequence).map(str::len)
    }

    /// The text of record `sequence`, as written.
    #[must_use]
    pub fn record_text(&self, sequence: u64) -> Option<&str> {
        let index = usize::try_from(sequence.checked_sub(1)?).ok()?;
        self.records.get(index).map(String::as_str)
    }

    /// Adds a record that cannot be decoded, after the ones there are, and
    /// answers its sequence: the case a torn or foreign record gives.
    pub fn plant_undecodable(&mut self) -> u64 {
        self.records.push("{not a record".to_owned());
        self.sequence += 1;
        self.sequence
    }

    /// The records after `since`. Their revisions are counted again from the
    /// first record, as a journal's table is rebuilt from the journal alone.
    fn read(&self, since: u64) -> Result<Vec<Record>, Error> {
        let mut revisions: BTreeMap<ThreadId, u64> = BTreeMap::new();
        let mut records = Vec::new();
        for (index, text) in self.records.iter().enumerate() {
            let sequence = u64::try_from(index)
                .ok()
                .and_then(|index| index.checked_add(1))
                .filter(|sequence| *sequence <= self.sequence)
                .ok_or_else(|| Error::Store {
                    why: "a record's sequence does not fit".to_owned(),
                })?;
            let corrupt = |why: String| Error::Corrupt {
                sequence,
                cause: Box::new(std::io::Error::other(why)),
            };
            let text: Text = serde_json::from_str(text).map_err(|why| corrupt(why.to_string()))?;
            let operations = text
                .operations
                .iter()
                .map(|raw| serde_json::from_str(raw.get()).map_err(|why| corrupt(why.to_string())))
                .collect::<Result<Vec<Operation>, Error>>()?;
            for thread in &text.changes {
                *revisions.entry(*thread).or_insert(0) += 1;
            }
            if sequence > since {
                let revisions = text
                    .changes
                    .iter()
                    .map(|thread| (*thread, revisions[thread]))
                    .collect();
                records.push(Record {
                    sequence,
                    time: text.time,
                    operations,
                    revisions,
                });
            }
        }
        Ok(records)
    }
}

impl Journal for MemoryJournal {
    async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error> {
        for (thread, revision) in &prepared.expects {
            let current = self.revision(*thread);
            if current != *revision {
                return Err(Error::Conflict {
                    thread: *thread,
                    current,
                });
            }
        }
        // Each operation as its own text, so that a kind this build does not
        // keep keeps it.
        let operations = prepared
            .operations
            .iter()
            .map(serde_json::to_string)
            .collect::<Result<Vec<String>, _>>()
            .map_err(|why| Error::Store {
                why: why.to_string(),
            })?
            .into_iter()
            .map(RawValue::from_string)
            .collect::<Result<Vec<Box<RawValue>>, _>>()
            .map_err(|why| Error::Store {
                why: why.to_string(),
            })?;
        let text = Text {
            time: self.time,
            changes: prepared.changes.clone(),
            operations,
        };
        let text = serde_json::to_string(&text).map_err(|why| Error::Store {
            why: why.to_string(),
        })?;
        self.sequence += 1;
        self.records.push(text);
        self.time += 1;
        let revisions = prepared
            .changes
            .iter()
            .map(|thread| (*thread, self.bump(*thread)))
            .collect();
        Ok(Reply::Written(Record {
            sequence: self.sequence,
            time: self.time - 1,
            operations: prepared.operations.clone(),
            revisions,
        }))
    }

    async fn replay(&self, since: u64) -> Result<Vec<Record>, Error> {
        self.read(since)
    }
}

impl MemoryJournal {
    /// Moves `thread`'s revision by one and answers it.
    fn bump(&mut self, thread: ThreadId) -> u64 {
        let revision = self.revisions.entry(thread).or_insert(0);
        *revision += 1;
        *revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, conformance};
    use crate::tree::Threads;

    fn thread(n: u64) -> ThreadId {
        seam_base::ThreadId::new(seam_base::NodeId(1), seam_base::Incarnation(1), n)
    }

    fn start(n: u64) -> Operation {
        Operation::Start {
            thread: thread(n),
            profile: "worker".to_owned(),
            folder: "/work".to_owned(),
        }
    }

    fn touching(operations: &[Operation], changes: &[ThreadId]) -> Prepared {
        Prepared {
            expects: BTreeMap::new(),
            changes: changes.iter().copied().collect(),
            operations: operations.to_vec(),
            call: None,
        }
    }

    #[test]
    fn memory_journal_passes_the_conformance_suite() {
        let mut make = MemoryJournal::new;
        conformance::revisions_come_from_the_journal(&mut make);
        conformance::several_operations_are_one_record_all_or_none(&mut make);
        conformance::a_record_without_a_tree_operation_moves_the_revision(&mut make);
        conformance::only_what_was_written_is_applied(&mut make);
        conformance::a_conflict_above_and_below_the_current_revision(&mut make);
        conformance::an_unknown_outcome_settles_the_thread_until_the_journal_is_read_back(
            &mut make,
        );
        conformance::replay_since_gives_the_records_after_it(&mut make);
        // The one the suite cannot set up itself: a record that cannot be
        // decoded, between two that can.
        let mut journal = MemoryJournal::new();
        let mut forest = Threads::new();
        testing::block_on(forest.commit(&mut journal, &[start(1)], None)).expect("written");
        assert_eq!(journal.plant_undecodable(), 2);
        testing::block_on(journal.append(&touching(&[], &[thread(1)]))).expect("written");
        conformance::an_undecodable_record_stops_the_replay_at_its_sequence(
            &mut journal,
            &mut forest,
            2,
        );
    }

    #[test]
    fn a_record_is_kept_as_the_text_it_was_written_as() {
        let mut journal = MemoryJournal::starting_at(1_000);
        let prepared = touching(&[start(1)], &[thread(1)]);
        let reply = testing::block_on(journal.append(&prepared)).expect("written");
        let record = reply.record();
        assert_eq!((record.sequence, record.time), (1, 1_000));
        assert_eq!(record.revisions, BTreeMap::from([(thread(1), 1)]));
        assert_eq!(
            journal.record_text(1),
            Some(
                "{\"time\":1000,\"changes\":[\"thr_0000000000000001_1_1\"],\"operations\":[{\"op\":\"start\",\"thread\":\"thr_0000000000000001_1_1\",\"profile\":\"worker\",\"folder\":\"/work\"}]}"
            )
        );
        // The clock moves one millisecond per record.
        let reply =
            testing::block_on(journal.append(&touching(&[], &[thread(1)]))).expect("written");
        assert_eq!((reply.sequence(), reply.record().time), (2, 1_001));
        assert_eq!(reply.record().operations, []);
        assert_eq!(reply.record().revisions, BTreeMap::from([(thread(1), 2)]));
        let records = testing::block_on(journal.replay(0)).expect("read");
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].revisions, BTreeMap::from([(thread(1), 2)]));
    }
}
