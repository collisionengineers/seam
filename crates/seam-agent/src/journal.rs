//! The journal a thread's tree is committed to: the trait the tree needs, and
//! an in-memory one.

use std::collections::BTreeMap;

use seam_base::ThreadId;

use crate::error::Error;
use crate::operation::Operation;

/// One committed operation, read back from the journal.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The record's sequence in the journal.
    pub sequence: u64,
    /// What it did.
    pub operation: Operation,
}

/// What the journal answers an operation with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// Written as a new record, at this sequence.
    Written(u64),
    /// Not written: the journal keeps idempotency keys
    /// (`plans/areas/11-node-and-store.md`, the committer's third rule), and
    /// the operation came under one it had retained. It answers with the
    /// sequence of the record that already holds the operation, and the
    /// caller changes nothing.
    Retained(u64),
}

impl Reply {
    /// The sequence of the record that holds the operation, whether it was
    /// written now or was already there.
    #[must_use]
    pub const fn sequence(self) -> u64 {
        match self {
            Self::Written(sequence) | Self::Retained(sequence) => sequence,
        }
    }

    /// Whether the journal already held the operation and wrote nothing.
    #[must_use]
    pub const fn replayed(self) -> bool {
        matches!(self, Self::Retained(_))
    }
}

/// Where a thread's operations are kept.
///
/// The node's journal is `plans/areas/11-node-and-store.md`'s; this is the part
/// the tree needs of it. An implementation commits one operation as one record
/// and reads records back in sequence order.
///
/// **The boundary for a retained key.** A journal that keeps idempotency keys
/// answers an operation under a retained key with [`Reply::Retained`] and
/// writes nothing; the tree then changes nothing, so the live tree is always
/// what the journal holds. The keys are the implementation's: how an operation
/// comes under one (the call's key, principal and fingerprint) is not this
/// trait's, and an implementation may resolve keys before an operation ever
/// reaches it, answering `Written` for whatever it does write.
pub trait Journal {
    /// Commits `operation` to its thread, if every thread in `expects` is still
    /// at the revision named for it. A thread nothing was committed to has
    /// revision zero. Returns the record's sequence, or [`Reply::Retained`]
    /// when the journal already held the operation under a retained key.
    ///
    /// A thread at another revision is a [`Error::Conflict`]; nothing is
    /// written. The operation is committed whole or not at all.
    ///
    /// # Errors
    ///
    /// [`Error::Conflict`] if a thread in `expects` is at another revision;
    /// [`Error::Store`] if the record was not written: that error always means
    /// the journal is unchanged.
    fn append(
        &mut self,
        expects: &BTreeMap<ThreadId, u64>,
        operation: &Operation,
    ) -> Result<Reply, Error>;
    // The errors are documented above; the section belongs to the trait method.

    /// Every committed operation, in sequence order.
    ///
    /// # Errors
    ///
    /// [`Error::Store`] if the journal cannot be read; [`Error::Corrupt`] for
    /// a record that cannot be decoded.
    fn replay(&mut self) -> Result<Vec<Record>, Error>;
}

/// A journal in memory, for tests and for a host with no store.
///
/// Each operation is kept as the JSON text it was written as, so reading one
/// back goes through the same decoding a file would. It keeps no keys: every
/// operation is written.
#[derive(Debug, Default)]
pub struct MemoryJournal {
    /// The records, as written; `records[i]` has sequence `i + 1`.
    records: Vec<String>,
    /// The revision of every thread something was committed to.
    revisions: BTreeMap<ThreadId, u64>,
    /// The sequence of the last record written.
    sequence: u64,
}

impl MemoryJournal {
    /// An empty journal.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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

    /// The revision of `thread`: how many records have changed it. Zero for a
    /// thread nothing was committed to.
    #[must_use]
    pub fn revision(&self, thread: ThreadId) -> u64 {
        self.revisions.get(&thread).copied().unwrap_or(0)
    }

    /// The bytes of record `sequence`, as written.
    #[must_use]
    pub fn record_bytes(&self, sequence: u64) -> Option<usize> {
        let index = usize::try_from(sequence.checked_sub(1)?).ok()?;
        self.records.get(index).map(String::len)
    }

    /// The text of record `sequence`, as written.
    #[must_use]
    pub fn record_text(&self, sequence: u64) -> Option<&str> {
        let index = usize::try_from(sequence.checked_sub(1)?).ok()?;
        self.records.get(index).map(String::as_str)
    }
}

impl Journal for MemoryJournal {
    fn append(
        &mut self,
        expects: &BTreeMap<ThreadId, u64>,
        operation: &Operation,
    ) -> Result<Reply, Error> {
        for (thread, revision) in expects {
            let current = self.revision(*thread);
            if current != *revision {
                return Err(Error::Conflict {
                    thread: *thread,
                    current,
                });
            }
        }
        let text = serde_json::to_string(operation).map_err(|why| Error::Store {
            why: why.to_string(),
        })?;
        self.sequence += 1;
        self.records.push(text);
        let revision = self.revisions.entry(operation.thread()).or_insert(0);
        *revision += 1;
        Ok(Reply::Written(self.sequence))
    }

    fn replay(&mut self) -> Result<Vec<Record>, Error> {
        let mut records = Vec::with_capacity(self.records.len());
        for (index, text) in self.records.iter().enumerate() {
            let sequence = u64::try_from(index)
                .ok()
                .and_then(|index| index.checked_add(1))
                .ok_or_else(|| Error::Store {
                    why: "a record's sequence does not fit".to_owned(),
                })?;
            let operation = serde_json::from_str(text).map_err(|cause| Error::Corrupt {
                sequence,
                cause: Box::new(cause),
            })?;
            records.push(Record {
                sequence,
                operation,
            });
        }
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(n: u64) -> Operation {
        use seam_base::{Incarnation, NodeId};
        Operation::Start {
            thread: ThreadId::new(NodeId(1), Incarnation(1), n),
            profile: "worker".to_owned(),
            folder: "/work".to_owned(),
        }
    }

    #[test]
    fn a_revision_above_the_current_one_is_a_conflict_too() {
        // The check is equality, not order: an operation built against a
        // revision the thread never had is refused like a stale one.
        let mut journal = MemoryJournal::new();
        let thread = start(1).thread();
        journal
            .append(&BTreeMap::new(), &start(1))
            .expect("written");
        let ahead = BTreeMap::from([(thread, 5)]);
        let error = journal
            .append(&ahead, &start(2))
            .err()
            .unwrap_or_else(|| panic!("accepted a revision never reached"));
        assert!(
            matches!(error, Error::Conflict { thread: t, current: 1 } if t == thread),
            "{error}"
        );
        assert_eq!(journal.len(), 1);
    }

    #[test]
    fn a_record_that_cannot_be_read_is_corrupt_at_its_sequence_and_stops_the_replay() {
        // A journal with a record that is not an operation: reading back says
        // which, and gives nothing after it.
        let mut journal = MemoryJournal::new();
        journal
            .append(&BTreeMap::new(), &start(1))
            .expect("written");
        journal.records.push("{not an operation".to_owned());
        journal.records.push("{\"op\":\"branch\"}".to_owned());
        assert_eq!(journal.len(), 3);
        let error = journal.replay().err().unwrap_or_else(|| panic!("read"));
        assert!(
            matches!(error, Error::Corrupt { sequence: 2, .. }),
            "{error}"
        );
        assert!(error.to_string().contains("record 2"), "{error}");
    }
}
