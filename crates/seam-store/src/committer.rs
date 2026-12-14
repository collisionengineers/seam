use std::{
    collections::{HashMap, HashSet},
    future::Future,
    io,
    path::Path,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use futures_channel::oneshot;

use crate::{
    Blobs, CallKey, CommitResult, Error, Event, KEY_RETENTION, Proposal, Record,
    calls::{CallTable, RetainedCall},
    journal::{self, Journal},
};

const BATCH_LIMIT: usize = 64;

type Reply = oneshot::Sender<Result<CommitResult, Error>>;

/// Coordinates the shared `store_fault` transition between the journal committer
/// and concurrent blob writers. Never held across I/O or caller callbacks.
#[derive(Debug, Clone, Default)]
pub(crate) struct FaultGate(Arc<Mutex<bool>>);

impl FaultGate {
    pub(crate) fn is_faulted(&self) -> bool {
        match self.0.lock() {
            Ok(guard) => *guard,
            Err(poisoned) => *poisoned.into_inner(),
        }
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.is_faulted() {
            Err(Error::StoreFault)
        } else {
            Ok(())
        }
    }

    /// Trips the fault flag. Returns `true` if this call was the first to trip it.
    pub(crate) fn trip(&self) -> bool {
        let mut guard = match self.0.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let first = !*guard;
        *guard = true;
        first
    }

    /// Runs `commit` atomically with verifying that the store has not faulted.
    pub(crate) fn if_healthy<T>(&self, commit: impl FnOnce() -> T) -> Result<T, Error> {
        let guard = match self.0.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if *guard {
            Err(Error::StoreFault)
        } else {
            Ok(commit())
        }
    }
}

pub(crate) struct Submission {
    proposal: Proposal,
    reply: Reply,
}

/// Cloneable submission handle for actors and other concurrent producers.
#[derive(Clone)]
pub struct Proposer {
    sender: Sender<Submission>,
}

impl Proposer {
    pub(crate) fn faulted() -> Self {
        let (sender, _) = mpsc::channel();
        Self { sender }
    }

    /// Enqueues a proposal and returns its asynchronous reply.
    ///
    /// The future yields the original journal sequence and stored result after
    /// the commit has synced and been published.
    /// Dropping the future does not cancel a queued proposal.
    ///
    /// # Errors
    ///
    /// Returns `key_reused` if a retained key has a different fingerprint,
    /// `conflict` if a named revision changed for a new call, or `store_fault`
    /// if the committer stopped. A proposal that cannot be recorded also fails.
    pub fn submit(
        &self,
        proposal: Proposal,
    ) -> impl Future<Output = Result<CommitResult, Error>> + use<> {
        let (reply, result) = oneshot::channel();
        // If the committer has stopped, dropping the undelivered sender closes the reply.
        let _ = self.sender.send(Submission { proposal, reply });
        async move { result.await.unwrap_or(Err(Error::StoreFault)) }
    }
}

/// The exclusive owner of a node's journal writer and mutation queue.
pub struct Committer {
    pub(crate) journal: Journal,
    pub(crate) state: State,
    pub(crate) inbox: Receiver<Submission>,
}

impl Committer {
    /// Opens an existing journal directory with the default key retention window.
    ///
    /// The caller must keep the node's exclusive home lock for this committer's
    /// entire lifetime. The supplied incarnation is written to every new record.
    /// A torn record at the end of the journal is cut off, and the active
    /// segment and directory are synced before proposals are accepted. Damage
    /// anywhere else is an error that changes nothing; [`crate::open`] turns it
    /// into a read-only store. This method performs blocking I/O.
    ///
    /// # Errors
    ///
    /// Returns an error if the clock is invalid, the journal cannot be read or
    /// verified, or the active segment or directory cannot be opened and synced.
    pub fn open(directory: &Path, incarnation: u64) -> Result<(Self, Proposer), Error> {
        Self::open_with_key_retention(directory, incarnation, KEY_RETENTION.as_secs())
    }

    /// Opens the journal and rebuilds revisions and retained keys before accepting proposals.
    ///
    /// Use the same value for `hello.key_retention_seconds`. It applies both to
    /// keys recovered at open and to new commits. As with [`Self::open`], keep
    /// the node's exclusive home lock while this committer owns the journal.
    /// A torn record of a supported format at the end of the journal is cut off,
    /// and the active segment and directory are synced before proposals are
    /// accepted. Damage or an unsupported or malformed version anywhere else is
    /// an error that changes nothing; [`crate::open_with_key_retention`] turns
    /// it into a read-only store. This method performs blocking I/O.
    ///
    /// # Errors
    ///
    /// Returns an error if the clock is invalid, the journal cannot be read or
    /// verified, or the active segment or directory cannot be opened and synced.
    pub fn open_with_key_retention(
        directory: &Path,
        incarnation: u64,
        key_retention_seconds: u64,
    ) -> Result<(Self, Proposer), Error> {
        Self::open_at(
            directory,
            incarnation,
            unix_millis().ok_or(Error::Clock)?,
            key_retention_seconds,
        )
    }

    pub(crate) fn open_at(
        directory: &Path,
        incarnation: u64,
        time: u64,
        key_retention_seconds: u64,
    ) -> Result<(Self, Proposer), Error> {
        // A repair that was started is finished before anything is written.
        if let Some(damage) = crate::recovery::pending_damage(directory)? {
            return Err(damage.into_error());
        }
        let fault = FaultGate::default();
        let mut state = State {
            incarnation,
            seq: 0,
            time,
            revisions: HashMap::new(),
            calls: CallTable::new(key_retention_seconds),
            fault: fault.clone(),
        };
        let journal = Journal::open_with_fault(directory, fault, |record| state.replay(record))?;
        let (sender, inbox) = mpsc::channel();
        Ok((
            Self {
                journal,
                state,
                inbox,
            },
            Proposer { sender },
        ))
    }

    /// A writer of blobs into the existing folder `directory`, sharing this
    /// committer's `store_fault` stop.
    #[must_use]
    pub fn blobs(&self, directory: &Path) -> Blobs {
        Blobs::new(directory, self.state.fault.clone())
    }

    /// Runs the single committer loop. Run this on a dedicated blocking thread.
    ///
    /// For each successful batch, `publish` receives records in order before any
    /// replies from that batch. The caller can update projections and publish
    /// events there. The loop drains and exits when all submission handles drop.
    ///
    /// # Errors
    ///
    /// Returns on the first write or sync error, here or in [`Blobs::put`].
    /// Pending and future proposals receive `store_fault`, and only a new
    /// [`Committer::open`] writes again. Any writes before the error have an
    /// uncertain outcome.
    pub fn run(self, publish: impl FnMut(&Record)) -> Result<(), Error> {
        let Self {
            mut journal,
            state,
            inbox,
        } = self;
        run_batches(
            state,
            inbox,
            unix_millis,
            |records| journal.append_and_sync(records.iter().map(|record| record.line.as_slice())),
            publish,
        )
    }
}

pub(crate) struct State {
    incarnation: u64,
    seq: u64,
    time: u64,
    revisions: HashMap<String, u64>,
    calls: CallTable,
    /// Coordinated fault gate set by the first failed write or sync.
    pub(crate) fault: FaultGate,
}

impl State {
    fn replay(&mut self, record: Record) {
        self.seq = record.seq;
        for object in changed_objects(&record) {
            *self.revisions.entry(object.to_owned()).or_default() += 1;
        }
        self.advance_time(record.time);
        if let Some(call) = record.call {
            self.calls.replay(call, record.seq, record.time, self.time);
        }
    }

    fn advance_time(&mut self, time: u64) {
        self.time = self.time.max(time);
        self.calls.expire(self.time);
    }

    fn stage(&self, batch: &mut Batch, proposal: Proposal) -> Result<CommitResult, Error> {
        if let Some(call) = &proposal.call {
            if !call.has_identity() {
                return Err(Error::InvalidProposal(
                    "keyed call identity must be nonempty",
                ));
            }
            if let Some(retained) = batch
                .calls
                .get(&call.scope)
                .or_else(|| self.calls.get(&call.scope))
            {
                return retained.retry(&call.fingerprint);
            }
        }

        // The staged revision for an object takes precedence over the durable revision.
        for (object, expected) in &proposal.expects {
            let current = self.revision(batch, object);
            if current != *expected {
                return Err(Error::Conflict {
                    object: object.clone(),
                    current,
                });
            }
        }

        if proposal.events.is_empty() {
            return Err(Error::InvalidProposal("commit contains no events"));
        }
        for event in &proposal.events {
            if event.object.is_empty() || event.kind.is_empty() {
                return Err(Error::InvalidProposal(
                    "event object and kind must be nonempty",
                ));
            }
            if !proposal.expects.contains_key(&event.object) {
                return Err(Error::InvalidProposal(
                    "changed object lacks an expected revision",
                ));
            }
        }

        let seq = batch.seq.checked_add(1).ok_or(Error::SequenceExhausted)?;
        let time = self.time;
        let record = Record {
            seq,
            incarnation: self.incarnation,
            time,
            events: proposal
                .events
                .into_iter()
                .map(|event| Event {
                    seq,
                    time,
                    object: event.object,
                    kind: event.kind,
                    payload: event.payload,
                })
                .collect(),
            call: proposal.call,
        };
        let line = journal::encode(&record)?;
        let reply = CommitResult {
            seq,
            result: record.call.as_ref().map(|call| call.result.clone()),
        };

        for object in changed_objects(&record) {
            let next = self.revision(batch, object) + 1;
            batch.revisions.insert(object.to_owned(), next);
        }
        if let Some(call) = &record.call {
            batch.calls.insert(
                call.scope.clone(),
                self.calls.retained(call, reply.clone(), time),
            );
        }
        batch.seq = seq;
        batch.records.push(StagedRecord { record, line });
        Ok(reply)
    }

    fn revision(&self, batch: &Batch, object: &str) -> u64 {
        batch
            .revisions
            .get(object)
            .or_else(|| self.revisions.get(object))
            .copied()
            .unwrap_or(0)
    }
}

pub(crate) fn unix_millis() -> Option<u64> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(elapsed.as_millis()).ok()
}

fn changed_objects(record: &Record) -> HashSet<&str> {
    record
        .events
        .iter()
        .map(|event| event.object.as_str())
        .collect()
}

pub(crate) struct StagedRecord {
    pub(crate) record: Record,
    pub(crate) line: Vec<u8>,
}

#[derive(Default)]
struct Batch {
    seq: u64,
    revisions: HashMap<String, u64>,
    calls: HashMap<CallKey, RetainedCall>,
    records: Vec<StagedRecord>,
}

pub(crate) fn run_batches(
    mut state: State,
    inbox: Receiver<Submission>,
    mut clock: impl FnMut() -> Option<u64>,
    mut append_and_sync: impl FnMut(&[StagedRecord]) -> io::Result<()>,
    mut publish: impl FnMut(&Record),
) -> Result<(), Error> {
    while let Ok(first) = inbox.recv() {
        if state.fault.is_faulted() {
            drop(inbox);
            return Err(Error::StoreFault);
        }
        let time = clock();
        if let Some(time) = time {
            state.advance_time(time);
        }
        let mut batch = Batch {
            seq: state.seq,
            ..Batch::default()
        };
        let mut replies = Vec::new();
        for Submission { proposal, reply } in
            std::iter::once(first).chain(inbox.try_iter().take(BATCH_LIMIT - 1))
        {
            let result = time
                .ok_or(Error::Clock)
                .and_then(|_| state.stage(&mut batch, proposal));
            replies.push((reply, result));
        }
        if state.fault.is_faulted() {
            drop(inbox);
            return Err(Error::StoreFault);
        }

        if !batch.records.is_empty() {
            // Failure drops the batch's replies and the inbox, closing every reply
            // as store_fault without making any tentative state visible.
            if let Err(error) = append_and_sync(&batch.records) {
                let first_fault = state.fault.trip();
                drop(inbox);
                return if first_fault {
                    Err(error.into())
                } else {
                    Err(Error::StoreFault)
                };
            }
            let fault = state.fault.clone();
            let seq = batch.seq;
            let revisions = batch.revisions;
            let calls = batch.calls;
            if let Err(error) = fault.if_healthy(|| {
                state.seq = seq;
                state.revisions.extend(revisions);
                for (key, call) in calls {
                    state.calls.insert(key, call);
                }
            }) {
                drop(inbox);
                return Err(error);
            }
            for entry in &batch.records {
                // A fault recorded while an earlier record was published (a
                // blob write failing in a callback or on another thread) stops
                // the rest. Records already synced are "not known" to callers.
                if let Err(error) = state.fault.check() {
                    drop(inbox);
                    return Err(error);
                }
                publish(&entry.record);
            }
        } else if state.fault.is_faulted() {
            drop(inbox);
            return Err(Error::StoreFault);
        }
        for (reply, result) in replies {
            // Checked before each reply, atomically with sending it. On a fault
            // the remaining replies are dropped, which answers `store_fault`.
            if let Err(error) = state.fault.if_healthy(|| {
                let _ = reply.send(result);
            }) {
                drop(inbox);
                return Err(error);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod idempotency_tests;

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        pin::pin,
        sync::Barrier,
        task::{Context, Poll, Waker},
        thread,
    };

    use serde_json::json;
    use tempfile::tempdir;

    use super::*;
    use crate::Change;

    pub(super) fn proposal(object: &str, expected: u64, winner: usize) -> Proposal {
        Proposal {
            expects: [(object.to_owned(), expected)].into(),
            events: vec![Change {
                object: object.to_owned(),
                kind: "claim".to_owned(),
                payload: json!(winner),
            }],
            call: None,
        }
    }

    pub(super) fn ready(
        future: impl Future<Output = Result<CommitResult, Error>>,
    ) -> Result<CommitResult, Error> {
        let Poll::Ready(result) = pin!(future).poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("committer returned without replying");
        };
        result
    }

    #[test]
    fn a_thousand_concurrent_pairs_conflict_within_the_same_batches() {
        const PAIRS: usize = 1000;
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 12).unwrap();
        let barrier = Barrier::new(2);

        // Both producers race to enqueue each pair before either can enqueue the
        // next pair. Preload the queue so neither proposal misses its batch.
        let (left, right) = thread::scope(|scope| {
            let enqueue = |claimant| {
                (0..PAIRS)
                    .map(|index| {
                        let response =
                            proposer.submit(proposal(&format!("task-{index}"), 0, claimant));
                        barrier.wait();
                        response
                    })
                    .collect::<Vec<_>>()
            };
            let left = scope.spawn(move || enqueue(1));
            let right = enqueue(2);
            (left.join().unwrap(), right)
        });
        drop(proposer);

        let Committer {
            mut journal,
            state,
            inbox,
        } = committer;
        let mut batches = Vec::new();
        let mut published = Vec::new();
        run_batches(
            state,
            inbox,
            unix_millis,
            |records| {
                batches.push(records.len());
                journal.append_and_sync(records.iter().map(|record| record.line.as_slice()))
            },
            |record| published.push(record.clone()),
        )
        .unwrap();

        let pairs_per_batch = BATCH_LIMIT / 2;
        let expected_batches: Vec<_> = (0..PAIRS)
            .step_by(pairs_per_batch)
            .map(|start| (PAIRS - start).min(pairs_per_batch))
            .collect();
        assert_eq!(batches, expected_batches);
        assert_eq!(published.len(), PAIRS);
        for (index, (left, right)) in left.into_iter().zip(right).enumerate() {
            let (winner, committed, error) = match (ready(left), ready(right)) {
                (Ok(committed), Err(error)) => (1, committed, error),
                (Err(error), Ok(committed)) => (2, committed, error),
                pair => panic!("expected one winner for pair {index}, got {pair:?}"),
            };
            let object = format!("task-{index}");
            assert!(
                matches!(error, Error::Conflict { object: failed, current: 1 } if failed == object)
            );
            assert_eq!(committed.seq, index as u64 + 1);
            assert_eq!(published[index].seq, committed.seq);
            assert_eq!(committed.result, None);
            assert_eq!(published[index].events[0].object, object);
            assert_eq!(published[index].events[0].payload, json!(winner));
        }

        let mut recovered = Vec::new();
        journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, published);
    }

    #[test]
    fn replies_wait_for_sync_and_ordered_publication() {
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
        let first = RefCell::new(Box::pin(proposer.submit(proposal("task", 0, 1))));
        let stale = RefCell::new(Box::pin(proposer.submit(proposal("task", 0, 2))));
        let second = RefCell::new(Box::pin(proposer.submit(proposal("task", 1, 2))));
        drop(proposer);

        let check_pending = || {
            for response in [&first, &stale, &second] {
                assert!(
                    response
                        .borrow_mut()
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                        .is_pending()
                );
            }
        };
        let synced = Cell::new(false);
        let mut published = Vec::new();
        run_batches(
            committer.state,
            committer.inbox,
            unix_millis,
            |batch| {
                check_pending();
                assert!(batch.iter().map(|entry| entry.record.seq).eq([1, 2]));
                synced.set(true);
                Ok(())
            },
            |record| {
                assert!(synced.get());
                check_pending();
                published.push(record.seq);
            },
        )
        .unwrap();

        assert_eq!(published, [1, 2]);
        assert_eq!(ready(first.into_inner()).unwrap().seq, 1);
        assert!(matches!(
            ready(stale.into_inner()),
            Err(Error::Conflict { current: 1, .. })
        ));
        assert_eq!(ready(second.into_inner()).unwrap().seq, 2);
    }

    #[test]
    fn sync_error_closes_staged_queued_and_future_replies() {
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
        let staged = proposer.submit(proposal("task", 0, 1));
        let queued: Vec<_> = (0..BATCH_LIMIT)
            .map(|index| proposer.submit(proposal(&format!("queued-{index}"), 0, 2)))
            .collect();
        let failure = run_batches(
            committer.state,
            committer.inbox,
            unix_millis,
            |_| Err(io::Error::other("test sync failed")),
            |_| panic!("published a commit after a sync error"),
        );
        assert!(matches!(failure, Err(Error::Io(_))));
        assert!(matches!(ready(staged), Err(Error::StoreFault)));
        assert!(
            queued
                .into_iter()
                .all(|reply| matches!(ready(reply), Err(Error::StoreFault)))
        );
        let later = proposer.submit(proposal("another", 0, 3));
        assert!(matches!(ready(later), Err(Error::StoreFault)));
    }

    #[test]
    fn rejected_records_do_not_consume_a_sequence() {
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
        let mut oversize = proposal("task", 0, 1);
        oversize.events[0].payload = json!("x".repeat(4 * 1024 * 1024));
        let mut too_deep = proposal("task", 0, 2);
        too_deep.events[0].payload =
            (0..121).fold(serde_json::Value::Null, |inner, _| json!([inner]));
        let bad_size = proposer.submit(oversize);
        let bad_depth = proposer.submit(too_deep);
        let valid = proposer.submit(proposal("task", 0, 3));
        drop(proposer);

        let mut published = Vec::new();
        committer
            .run(|record| published.push(record.clone()))
            .unwrap();
        assert!(matches!(
            ready(bad_size),
            Err(Error::InvalidProposal("record exceeds 4 MiB of JSON"))
        ));
        assert!(matches!(
            ready(bad_depth),
            Err(Error::InvalidProposal("payload nesting exceeds 120 levels"))
        ));
        assert_eq!(ready(valid).unwrap().seq, 1);
        assert_eq!(published.len(), 1);

        let mut recovered = Vec::new();
        journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, published);
    }

    #[test]
    fn empty_object_or_kind_is_rejected() {
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
        let empty_object = proposer.submit(proposal("", 0, 1));
        let mut empty_kind = proposal("task", 0, 2);
        empty_kind.events[0].kind.clear();
        let empty_kind = proposer.submit(empty_kind);
        drop(proposer);
        committer
            .run(|_| panic!("published an event with an empty object or kind"))
            .unwrap();
        for reply in [empty_object, empty_kind] {
            assert!(matches!(
                ready(reply),
                Err(Error::InvalidProposal(
                    "event object and kind must be nonempty"
                ))
            ));
        }
    }

    #[test]
    fn torn_tail_cannot_bury_the_next_acknowledged_commit() {
        use std::{fs::OpenOptions, io::Write};

        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
        let first = proposer.submit(proposal("task", 0, 1));
        drop(proposer);
        let mut acknowledged = Vec::new();
        committer
            .run(|record| acknowledged.push(record.clone()))
            .unwrap();
        assert_eq!(ready(first).unwrap().seq, 1);

        let mut torn = acknowledged[0].clone();
        torn.seq = 2;
        torn.events[0].seq = 2;
        let torn = journal::encode(&torn).unwrap();
        let path = directory.path().join("00000001.tmcj");
        let mut file = OpenOptions::new().append(true).open(&path).unwrap();
        let offset = file.metadata().unwrap().len();
        file.write_all(&torn[..torn.len() - 10]).unwrap();
        drop(file);

        let (committer, proposer) = Committer::open(directory.path(), 2).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().len(), offset);
        let next = proposer.submit(proposal("task", 1, 3));
        drop(proposer);
        committer
            .run(|record| acknowledged.push(record.clone()))
            .unwrap();
        assert_eq!(ready(next).unwrap().seq, 2);

        let _reopened = Committer::open(directory.path(), 3).unwrap();
        let mut recovered = Vec::new();
        journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, acknowledged);
    }

    #[test]
    fn replay_restores_every_changed_object_and_continues_sequence() {
        let directory = tempdir().unwrap();
        let (committer, proposer) = Committer::open(directory.path(), 3).unwrap();
        let mut multi = proposal("turn", 0, 1);
        multi.expects.insert("mail".to_owned(), 0);
        multi.events.push(multi.events[0].clone());
        multi.events.extend(proposal("mail", 0, 1).events);

        let original = proposer.submit(multi);
        drop(proposer);
        committer.run(|_| {}).unwrap();
        assert_eq!(ready(original).unwrap().seq, 1);

        let (committer, proposer) = Committer::open(directory.path(), 4).unwrap();
        let stale_turn = proposer.submit(proposal("turn", 0, 2));
        let mut dependent = proposal("new", 0, 2);
        dependent.expects.insert("mail".to_owned(), 0);
        let stale_mail = proposer.submit(dependent);
        let mut unchecked = proposal("new", 0, 2);
        unchecked.expects.clear();
        let invalid = proposer.submit(unchecked);
        let next = proposer.submit(proposal("turn", 1, 2));
        drop(proposer);

        let mut published = Vec::new();
        committer
            .run(|record| published.push(record.clone()))
            .unwrap();
        for stale in [stale_turn, stale_mail] {
            assert!(matches!(
                ready(stale),
                Err(Error::Conflict { current: 1, .. })
            ));
        }
        assert!(matches!(ready(invalid), Err(Error::InvalidProposal(_))));
        assert_eq!(ready(next).unwrap().seq, 2);
        assert_eq!(published.len(), 1);
        assert_eq!(published[0].incarnation, 4);

        let mut records = Vec::new();
        journal::scan(directory.path(), |record| records.push(record)).unwrap();
        assert_eq!(records[0].events.len(), 3);
        assert_eq!(records[0].incarnation, 3);
        assert_eq!(records[1..], published);
    }
}
