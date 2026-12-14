//! The journal a thread's tree is committed to: the trait the tree needs, and
//! an in-memory one.
//!
//! # The trait and the store
//!
//! The node's journal is `plans/areas/11-node-and-store.md`'s. No adapter is
//! built in this package (that is 14/A3). This table says, for each part of
//! the trait, the item of `seam-store` it maps to, by name, or the issue that
//! adds what is missing. It is written against `seam-store` as it stands, and
//! the final review of this package checks it against that code.
//!
//! | Here | `seam-store` |
//! |---|---|
//! | [`Call`]: `principal`, `method` and `key`, the call's identity | `CallKey { key, principal, method }`: the key is scoped to all three (the committer's second rule), and a call with an empty field is `InvalidProposal` |
//! | [`Call::fingerprint`] | `KeyedCall.fingerprint`: a digest of the request the caller sent, made by the node and compared for equality on a retry |
//! | [`Prepared::call`] | `Proposal.call: Option<KeyedCall>`, which also carries `result`. A tree call's result is a function of its record, so the trait has no stored result of its own; what a protocol method returns is 14/A3's to put there |
//! | [`Prepared::expects`]: each thread's revision, 0 for a thread not yet committed; for a fork also the origin's | `Proposal.expects`, the thread's ID as the object name. An object changes revision once per record that changes it, and every event's object must be in `expects` (`InvalidProposal` otherwise) |
//! | [`Prepared::changes`] and [`Prepared::operations`] | one `Change { object, kind, payload }` per operation, its payload the operation's value; the object's revision moves once whatever the number. A thread in `changes` with no operation has no event, and a record of no operation at all is `InvalidProposal`: for such a thread the adapter sends a change of its own kind, which is 14/A3's to define |
//! | [`Record::time`]: milliseconds since the Unix epoch | the record's `time`, the same type and unit |
//! | [`Record::revisions`] | not in the store's `Record`: the committer's own table, one step per record that changes the object, rebuilt at open (`State::replay` in `committer.rs`). The adapter counts the same way over the records it reads |
//! | [`Reply::Written`] with the record | `CommitResult { seq, result }` of a new commit. Of the record, the sequence is the reply's; `time` and `operations` are the record at that sequence, which the committer hands to `publish` of `Committer::run` before the reply of its batch is sent, and which `seam_store::scan` reads back; `revisions` are counted as above |
//! | [`Reply::Retained`] with the record already there | the committer's answer to a retained key: `CommitResult` with the original sequence, nothing appended, the key looked up before `expects` is checked. The record is read back from the journal at that sequence with `seam_store::scan`. **The store cannot say which of the two it was**: issue #83 (`CommitResult` says whether the reply was retained), needed by the adapter of 14/A3 |
//! | A key still retained after a restart | the key table rebuilt from the journal alone at open (`State::replay`), keys kept for `KEY_RETENTION` |
//! | [`Error::Conflict`], [`Error::KeyReused`], [`Error::InvalidRecord`] | the committer's `Conflict`, `KeyReused` and `InvalidProposal` |
//! | [`Error::Unknown`]: the record may or may not be durable | `StoreFault`: after a write or sync fails the committer stops and answers every waiting and later proposal so (the committer's sixth rule), and a reply dropped with the committer reads the same. Which of its records were written before the fault cannot be read off the reply: reading the journal back settles it |
//! | [`Journal::replay`]: the records after a sequence, in order | `seam_store::scan` and `ReadOnly::scan`: every record from the first in sequence order, stopping at the first that fails (a torn record at the end, cut off when the committer opens; a damaged one elsewhere), which is [`Error::Corrupt`] at that sequence. No reader starts at a sequence: the adapter skips to `since`, and passes every record before it anyway to count revisions |
//! | An item of a kind this build does not keep, held as its text | `Change.payload` is a `serde_json::Value`, which loses the text: issue #84 (a raw payload form), until which the adapter keeps such an item out of the store |
//! | Everything else `seam-store` answers | [`Error::Store`] |

use std::collections::{BTreeMap, BTreeSet};

use seam_base::ThreadId;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::error::Error;
use crate::operation::Operation;

/// The caller's request behind a record that came under a key: what the
/// node's journal keeps of a call
/// (`plans/areas/11-node-and-store.md`, "The store": `call?: { key,
/// principal, method, fingerprint, result }`), without its result, which is
/// the record.
///
/// A call's identity is the store's (`seam_store::CallKey`): the principal,
/// the method and the key together. The same key under two methods is two
/// calls, and a journal that keeps keys keeps them apart. The method cannot
/// be inferred from the operations, since different methods may produce the
/// same one, so the caller names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Call {
    /// Who asked, as the node authenticated them.
    pub principal: String,
    /// The protocol method the call is, by its canonical name.
    pub method: String,
    /// The key the caller chose, unique within `principal` and `method`.
    pub key: String,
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
    /// and every operation's thread is among them. This is the changes
    /// contract: the trees check it where a record is built, a journal where
    /// it accepts one, and a record that breaks it is refused there
    /// ([`Error::InvalidRecord`]), not found at replay.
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
///
/// What a reply carries, and where an adapter gets each part. The sequence is
/// the store's (`seam_store::CommitResult::seq`). `time` and `operations` are
/// the record at that sequence: for a written record, the one the committer
/// published, since it publishes before it answers; for a retained call, read
/// from the journal at the reply's sequence, with `seam_store::scan`.
/// `revisions` are counted one per record that changes the thread, up to and
/// including this one. The store also keeps a stored result with a keyed
/// call; the trait needs none: the result of a tree call is a function of its
/// record, and what a protocol method returns is 14/A3's to put in the
/// store's result. Which of the two a reply was, the store cannot say yet
/// (issue #83).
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
/// the journal holds. The key is looked up before `expects` is checked, as
/// the committer's second rule has it: a repeated call is answered with what
/// the first one did, whatever the revisions are now. How a call comes under a
/// key is the caller's: the record carries the call's principal, method, key
/// and fingerprint, and the journal decides with them whether it wrote.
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
    /// in its `expects` is still at the revision named for it. A record whose
    /// `changes` do not cover its operations, or name a thread nothing
    /// started, is refused before anything else is looked at.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidRecord`] if the record breaks its changes contract.
    /// [`Error::KeyReused`] if the call's key was retained for another
    /// fingerprint: nothing is written. [`Error::Conflict`] if a thread in
    /// `expects` is at another revision: nothing is written. [`Error::Store`]
    /// if the record was not written: the journal is unchanged.
    /// [`Error::Unknown`] if the journal cannot say whether the record is
    /// durable: it may or may not be in the journal.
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
/// own text. It keeps keys as the committer does, scoped to the principal,
/// the method and the key: a record under a retained key is answered with the
/// record that holds the call and nothing is written, and the key with another
/// fingerprint is [`Error::KeyReused`]. A record's call is in its text, so
/// that the keys are rebuilt from the records alone when the journal is
/// opened again ([`MemoryJournal::reopen`]). Its clock is a counter, one
/// millisecond per record from where it is set, so that records read back
/// with the time they were given.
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
    /// The keys retained, and the sequence of the record that holds each.
    keys: BTreeMap<Scope, Retained>,
}

/// What a key is scoped to: the store's `CallKey`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Scope {
    principal: String,
    method: String,
    key: String,
}

impl Scope {
    fn of(call: &Call) -> Self {
        Self {
            principal: call.principal.clone(),
            method: call.method.clone(),
            key: call.key.clone(),
        }
    }
}

/// A key the journal retained.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Retained {
    fingerprint: String,
    /// The sequence of the record that holds the call.
    sequence: u64,
}

/// The text a record is kept as.
#[derive(Serialize, Deserialize)]
struct Text {
    time: u64,
    changes: BTreeSet<ThreadId>,
    /// Each operation as its own text.
    operations: Vec<Box<RawValue>>,
    /// The call the record answers, if it came under a key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    call: Option<Call>,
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
            keys: BTreeMap::new(),
        }
    }

    /// Opens the journal again from what it stored: the records' texts alone,
    /// with every thread's revisions and the retained keys rebuilt from them,
    /// as a store's tables are at open. The clock goes on one millisecond
    /// after the last record.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] for a record that cannot be decoded, at its
    /// sequence.
    pub fn reopen(&self) -> Result<Self, Error> {
        let mut journal = Self {
            records: self.records.clone(),
            sequence: 0,
            time: 0,
            revisions: BTreeMap::new(),
            keys: BTreeMap::new(),
        };
        journal.rebuild()?;
        Ok(journal)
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

    /// Rebuilds every table from the records' texts alone.
    fn rebuild(&mut self) -> Result<(), Error> {
        self.revisions.clear();
        self.keys.clear();
        self.sequence = 0;
        for index in 0..self.records.len() {
            let (sequence, text) = self.text(index)?;
            self.sequence = sequence;
            self.time = text.time.saturating_add(1);
            for thread in &text.changes {
                self.bump(*thread);
            }
            if let Some(call) = text.call {
                self.keys.insert(
                    Scope::of(&call),
                    Retained {
                        fingerprint: call.fingerprint,
                        sequence,
                    },
                );
            }
        }
        Ok(())
    }

    /// Record `index` (zero based) from its text, with its sequence.
    fn text(&self, index: usize) -> Result<(u64, Text), Error> {
        let sequence = u64::try_from(index)
            .ok()
            .and_then(|index| index.checked_add(1))
            .ok_or_else(|| Error::Store {
                why: "a record's sequence does not fit".to_owned(),
            })?;
        let text = serde_json::from_str(&self.records[index]).map_err(|why| Error::Corrupt {
            sequence,
            cause: Box::new(std::io::Error::other(why.to_string())),
        })?;
        Ok((sequence, text))
    }

    /// The records after `since` and not after `until`, their revisions
    /// counted again from the first record, as a journal's table is rebuilt
    /// from the journal alone.
    fn read_between(&self, since: u64, until: u64) -> Result<Vec<Record>, Error> {
        let mut revisions: BTreeMap<ThreadId, u64> = BTreeMap::new();
        let mut records = Vec::new();
        for index in 0..self.records.len() {
            let (sequence, text) = self.text(index)?;
            if sequence > self.sequence {
                return Err(Error::Store {
                    why: "a record's sequence does not fit".to_owned(),
                });
            }
            let corrupt = |why: String| Error::Corrupt {
                sequence,
                cause: Box::new(std::io::Error::other(why)),
            };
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
                if sequence == until {
                    break;
                }
            }
        }
        Ok(records)
    }

    /// The records after `since`.
    fn read(&self, since: u64) -> Result<Vec<Record>, Error> {
        self.read_between(since, u64::MAX)
    }

    /// The record at `sequence`, as it was written and with the revisions it
    /// answered.
    fn record_at(&self, sequence: u64) -> Result<Record, Error> {
        self.read_between(
            sequence.checked_sub(1).ok_or(Error::Store {
                why: "no record has a sequence before the first".to_owned(),
            })?,
            sequence,
        )?
        .pop()
        .ok_or(Error::Store {
            why: format!("no record {sequence} in the journal"),
        })
    }

    /// Moves `thread`'s revision by one and answers it.
    fn bump(&mut self, thread: ThreadId) -> u64 {
        let revision = self.revisions.entry(thread).or_insert(0);
        *revision += 1;
        *revision
    }
}

impl Journal for MemoryJournal {
    async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error> {
        // The changes contract, before anything else is looked at.
        let starts = |thread: ThreadId| {
            prepared.operations.iter().any(|op| {
                matches!(op, Operation::Start { thread: t, .. } | Operation::Fork { thread: t, .. } if *t == thread)
            })
        };
        crate::tree::check_contract(&prepared.operations, &prepared.changes, |thread| {
            self.revisions.contains_key(&thread) || starts(thread)
        })?;
        // A retained key is answered before the revisions are checked, as the
        // committer's second rule has it.
        if let Some(call) = &prepared.call {
            let scope = Scope::of(call);
            if let Some(retained) = self.keys.get(&scope) {
                if retained.fingerprint != call.fingerprint {
                    return Err(Error::KeyReused {
                        key: call.key.clone(),
                    });
                }
                return Ok(Reply::Retained(self.record_at(retained.sequence)?));
            }
        }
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
            call: prepared.call.clone(),
        };
        let text = serde_json::to_string(&text).map_err(|why| Error::Store {
            why: why.to_string(),
        })?;
        self.sequence += 1;
        self.records.push(text);
        self.time += 1;
        if let Some(call) = &prepared.call {
            self.keys.insert(
                Scope::of(call),
                Retained {
                    fingerprint: call.fingerprint.clone(),
                    sequence: self.sequence,
                },
            );
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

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

    /// Runs one part of the suite over futures ready at the first poll.
    #[allow(unused_must_use, reason = "the parts return nothing")]
    fn suite(future: impl Future<Output = ()>) {
        testing::block_on(future);
    }

    #[test]
    fn memory_journal_passes_the_conformance_suite() {
        let mut make = MemoryJournal::new;
        let mut reopen = |journal: &MemoryJournal| journal.reopen().expect("reopened");
        suite(conformance::revisions_come_from_the_journal(&mut make));
        suite(conformance::several_operations_are_one_record_all_or_none(
            &mut make,
        ));
        suite(conformance::a_record_without_a_tree_operation_moves_the_revision(&mut make));
        suite(conformance::only_what_was_written_is_applied(
            &mut make,
            &mut reopen,
        ));
        suite(conformance::a_conflict_above_and_below_the_current_revision(&mut make));
        suite(
            conformance::an_unknown_outcome_settles_the_thread_until_the_journal_is_read_back(
                &mut make,
            ),
        );
        suite(conformance::replay_since_gives_the_records_after_it(
            &mut make,
        ));
        // The one the suite cannot set up itself: a record that cannot be
        // decoded, between two that can.
        let mut journal = MemoryJournal::new();
        let mut forest = Threads::new();
        testing::block_on(forest.commit(&mut journal, &[start(1)], None)).expect("written");
        assert_eq!(journal.plant_undecodable(), 2);
        testing::block_on(journal.append(&touching(&[], &[thread(1)]))).expect("written");
        suite(
            conformance::an_undecodable_record_stops_the_replay_at_its_sequence(
                &mut journal,
                &mut forest,
                2,
            ),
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

    #[test]
    fn a_record_that_breaks_the_changes_contract_is_refused_and_nothing_is_written() {
        let mut journal = MemoryJournal::new();
        testing::block_on(journal.append(&touching(&[start(1)], &[thread(1)]))).expect("written");
        // An operation's thread is not among the changes.
        let error = testing::block_on(journal.append(&touching(&[start(2)], &[thread(1)])))
            .err()
            .unwrap_or_else(|| panic!("accepted a record that changes thread 2 and says thread 1"));
        assert!(
            matches!(&error, Error::InvalidRecord { why } if why.contains(&thread(2).to_string())),
            "{error}"
        );
        // The changes name a thread nothing started.
        let error = testing::block_on(journal.append(&touching(&[], &[thread(7)])))
            .err()
            .unwrap_or_else(|| panic!("accepted a record that changes a thread never started"));
        assert!(
            matches!(&error, Error::InvalidRecord { why } if why.contains(&thread(7).to_string())),
            "{error}"
        );
        assert_eq!(journal.len(), 1);
        // A thread the record starts itself is started.
        testing::block_on(journal.append(&touching(&[start(2)], &[thread(2)]))).expect("written");
        assert_eq!(journal.len(), 2);
    }

    #[test]
    fn the_same_key_under_two_methods_is_two_calls() {
        // The second GPT review's finding: the store scopes a key to the
        // principal, the method and the key, and the journal could not say
        // which method a call was.
        let mut journal = MemoryJournal::new();
        testing::block_on(journal.append(&touching(&[start(1)], &[thread(1)]))).expect("written");
        let call = Call {
            principal: "person:test".to_owned(),
            method: "turn/start".to_owned(),
            key: "turn/7/1".to_owned(),
            fingerprint: "one request".to_owned(),
        };
        let mut prepared = touching(&[], &[thread(1)]);
        prepared.call = Some(call.clone());
        let reply = testing::block_on(journal.append(&prepared)).expect("written");
        assert_eq!(reply.sequence(), 2);
        // The same call again: retained, answered with the record at 2, as
        // it was written and with the revisions it answered.
        let reply = testing::block_on(journal.append(&prepared)).expect("retained");
        assert!(reply.retained());
        assert_eq!((reply.sequence(), reply.record().time), (2, 1));
        assert_eq!(reply.record().revisions, BTreeMap::from([(thread(1), 2)]));
        assert_eq!(journal.len(), 2);
        // The same principal and key under another method: another call.
        let steered = Call {
            method: "turn/steer".to_owned(),
            ..call.clone()
        };
        let mut prepared = touching(&[], &[thread(1)]);
        prepared.call = Some(steered);
        let reply = testing::block_on(journal.append(&prepared)).expect("written");
        assert_eq!(reply.sequence(), 3);
        assert_eq!(journal.len(), 3);
        // The key with another request, under the first method: refused.
        let mut prepared = touching(&[], &[thread(1)]);
        prepared.call = Some(Call {
            fingerprint: "another request".to_owned(),
            ..call
        });
        let error = testing::block_on(journal.append(&prepared))
            .err()
            .unwrap_or_else(|| panic!("took another request under the key"));
        assert!(
            matches!(&error, Error::KeyReused { key } if key == "turn/7/1"),
            "{error}"
        );
        // Opened again from what it stored, the journal still knows the key.
        let mut reopened = journal.reopen().expect("reopened");
        let mut prepared = touching(&[], &[thread(1)]);
        prepared.call = Some(Call {
            principal: "person:test".to_owned(),
            method: "turn/start".to_owned(),
            key: "turn/7/1".to_owned(),
            fingerprint: "one request".to_owned(),
        });
        let reply = testing::block_on(reopened.append(&prepared)).expect("retained");
        assert_eq!(reply.sequence(), 2);
        assert_eq!(reopened.len(), 3);
        assert_eq!(reopened.revision(thread(1)), 3);
        assert_eq!(
            testing::block_on(reopened.replay(0)).expect("read").len(),
            3
        );
    }
}
