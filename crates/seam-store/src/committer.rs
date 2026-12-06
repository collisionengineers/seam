use std::{
    collections::{HashMap, HashSet},
    future::Future,
    io,
    path::Path,
    sync::mpsc::{self, Receiver, Sender},
    time::{SystemTime, UNIX_EPOCH},
};

use futures_channel::oneshot;

use crate::{
    Error, Event, Proposal, Record,
    journal::{self, Journal},
};

const BATCH_LIMIT: usize = 64;

type Reply = oneshot::Sender<Result<u64, Error>>;

struct Submission {
    proposal: Proposal,
    reply: Reply,
}

/// Cloneable submission handle for actors and other concurrent producers.
#[derive(Clone)]
pub struct Proposer {
    sender: Sender<Submission>,
}

impl Proposer {
    /// Enqueues a proposal and returns its asynchronous reply.
    ///
    /// The future yields the committed journal sequence after sync and publication.
    /// Dropping the future does not cancel a queued proposal.
    ///
    /// # Errors
    ///
    /// The reply yields a conflict if a named revision changed, an error if
    /// the proposal cannot be recorded, or `store_fault` if the committer stopped.
    pub fn submit(&self, proposal: Proposal) -> impl Future<Output = Result<u64, Error>> + use<> {
        let (reply, result) = oneshot::channel();
        // If the committer has stopped, dropping the undelivered sender closes the reply.
        let _ = self.sender.send(Submission { proposal, reply });
        async move { result.await.unwrap_or(Err(Error::StoreFault)) }
    }
}

/// The exclusive owner of a node's journal writer and mutation queue.
pub struct Committer {
    journal: Journal,
    state: State,
    inbox: Receiver<Submission>,
}

impl Committer {
    /// Opens an existing journal directory and rebuilds revisions from its records.
    ///
    /// The caller must keep the node's exclusive home lock for this committer's
    /// entire lifetime. The supplied incarnation is written to every new record.
    /// This method performs blocking I/O.
    ///
    /// # Errors
    ///
    /// Returns an error if the directory cannot be read, the journal is invalid, or
    /// the active segment cannot be opened.
    pub fn open(directory: &Path, incarnation: u64) -> Result<(Self, Proposer), Error> {
        let mut state = State {
            incarnation,
            seq: 0,
            revisions: HashMap::new(),
        };
        let journal = Journal::open(directory, |record| state.replay(&record))?;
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

    /// Runs the single committer loop. Run this on a dedicated blocking thread.
    ///
    /// For each successful batch, `publish` receives records in order before any
    /// replies from that batch. The caller can update projections and publish
    /// events there. The loop drains and exits when all submission handles drop.
    ///
    /// # Errors
    ///
    /// Returns on the first write or sync error. Pending and future proposals
    /// receive `store_fault`. Any writes before the error have an uncertain outcome.
    pub fn run(self, publish: impl FnMut(&Record)) -> Result<(), Error> {
        let Self {
            mut journal,
            state,
            inbox,
        } = self;
        run_batches(
            state,
            inbox,
            |records| journal.append_and_sync(records.iter().map(|record| record.line.as_slice())),
            publish,
        )
    }
}

struct State {
    incarnation: u64,
    seq: u64,
    revisions: HashMap<String, u64>,
}

impl State {
    fn replay(&mut self, record: &Record) {
        self.seq = record.seq;
        for object in changed_objects(record) {
            *self.revisions.entry(object.to_owned()).or_default() += 1;
        }
    }

    fn stage(&self, batch: &mut Batch, proposal: Proposal) -> Result<u64, Error> {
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
        if proposal
            .events
            .iter()
            .any(|event| !proposal.expects.contains_key(&event.object))
        {
            return Err(Error::InvalidProposal(
                "changed object lacks an expected revision",
            ));
        }

        let seq = batch.seq.checked_add(1).ok_or(Error::SequenceExhausted)?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|time| u64::try_from(time.as_millis()).ok())
            .ok_or(Error::Clock)?;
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
        };
        let line = journal::encode(&record)?;

        for object in changed_objects(&record) {
            let next = self.revision(batch, object) + 1;
            batch.revisions.insert(object.to_owned(), next);
        }
        batch.seq = seq;
        batch.records.push(StagedRecord { record, line });
        Ok(seq)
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

fn changed_objects(record: &Record) -> HashSet<&str> {
    record
        .events
        .iter()
        .map(|event| event.object.as_str())
        .collect()
}

struct StagedRecord {
    record: Record,
    line: Vec<u8>,
}

#[derive(Default)]
struct Batch {
    seq: u64,
    revisions: HashMap<String, u64>,
    records: Vec<StagedRecord>,
}

fn run_batches(
    mut state: State,
    inbox: Receiver<Submission>,
    mut append_and_sync: impl FnMut(&[StagedRecord]) -> io::Result<()>,
    mut publish: impl FnMut(&Record),
) -> Result<(), Error> {
    while let Ok(first) = inbox.recv() {
        let mut batch = Batch {
            seq: state.seq,
            ..Batch::default()
        };
        let mut replies = Vec::new();
        for Submission { proposal, reply } in
            std::iter::once(first).chain(inbox.try_iter().take(BATCH_LIMIT - 1))
        {
            replies.push((reply, state.stage(&mut batch, proposal)));
        }

        if !batch.records.is_empty() {
            // Failure drops the batch's replies and the inbox, closing every reply
            // as store_fault without making any tentative state visible.
            if let Err(error) = append_and_sync(&batch.records) {
                drop(inbox);
                return Err(error.into());
            }
            state.seq = batch.seq;
            state.revisions.extend(batch.revisions);
            for entry in &batch.records {
                publish(&entry.record);
            }
        }
        for (reply, result) in replies {
            let _ = reply.send(result);
        }
    }
    Ok(())
}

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

    fn proposal(object: &str, expected: u64, winner: usize) -> Proposal {
        Proposal {
            expects: [(object.to_owned(), expected)].into(),
            events: vec![Change {
                object: object.to_owned(),
                kind: "claim".to_owned(),
                payload: json!(winner),
            }],
        }
    }

    fn ready(future: impl Future<Output = Result<u64, Error>>) -> Result<u64, Error> {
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
            |records| {
                batches.push(records.len());
                journal.append_and_sync(records.iter().map(|record| record.line.as_slice()))
            },
            |record| published.push(record.clone()),
        )
        .unwrap();

        assert_eq!(batches, [vec![32; PAIRS / 32], vec![PAIRS % 32]].concat());
        assert_eq!(published.len(), PAIRS);
        for (index, (left, right)) in left.into_iter().zip(right).enumerate() {
            let (winner, seq, error) = match (ready(left), ready(right)) {
                (Ok(seq), Err(error)) => (1, seq, error),
                (Err(error), Ok(seq)) => (2, seq, error),
                pair => panic!("expected one winner for pair {index}, got {pair:?}"),
            };
            let object = format!("task-{index}");
            assert!(
                matches!(error, Error::Conflict { object: failed, current: 1 } if failed == object)
            );
            assert_eq!(seq, index as u64 + 1);
            assert_eq!(published[index].seq, seq);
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
        assert_eq!(ready(first.into_inner()).unwrap(), 1);
        assert!(matches!(
            ready(stale.into_inner()),
            Err(Error::Conflict { current: 1, .. })
        ));
        assert_eq!(ready(second.into_inner()).unwrap(), 2);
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
        assert_eq!(ready(original).unwrap(), 1);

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
        assert_eq!(ready(next).unwrap(), 2);
        assert_eq!(published.len(), 1);
        assert_eq!(published[0].incarnation, 4);

        let mut records = Vec::new();
        journal::scan(directory.path(), |record| records.push(record)).unwrap();
        assert_eq!(records[0].events.len(), 3);
        assert_eq!(records[0].incarnation, 3);
        assert_eq!(records[1..], published);
    }
}
