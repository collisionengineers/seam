//! For the tests of other crates (the feature `test-support`): the journal's
//! conformance suite, generic over an implementation of [`Journal`], and the
//! journals that stand over an implementation where the contract needs a
//! fault. `seam-agent` runs the suite for [`MemoryJournal`]; the store's
//! adapter (14/A3) runs the same one.
//!
//! The suite owns no executor: its functions are `async`, and whoever calls
//! them supplies the waiting, so that it can run over a committer whose
//! replies are completed by another task. The crate's own tests drive it with
//! [`block_on`] over futures that are ready at the first poll, and with a
//! parking waker over ones that are not.

// Test code, wherever the feature compiles it: it asserts, and so it uses
// what the workspace forbids outside tests.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::missing_panics_doc)]

use std::collections::BTreeMap;
use std::future::Future;

use seam_base::{Incarnation, NodeId, ThreadId};
use seam_proto::item::{ItemId, ItemKind, Origin, User};

use crate::error::Error;
use crate::journal::{Journal, Prepared, Record, Reply};
use crate::operation::Operation;

/// Runs a future to its end without a runtime. It is for futures that are
/// ready at the first poll, as this crate's own journals are: one that is not
/// is polled again, up to a thousand times, and then declared stuck. The
/// waker is a no-op, so nothing can ever wake it: a future that waits for
/// another thread or task, as a real committer's reply does, needs the
/// caller's own executor.
///
/// # Panics
///
/// If the future is not ready after a thousand polls.
#[must_use]
pub fn block_on<F: Future>(future: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    const POLLS: usize = 1_000;
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..POLLS {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
    panic!("a future did not complete in {POLLS} polls: it waits for a wake that nothing gives");
}

/// A journal with keys over any implementation, for the trees' own tests, as
/// the committer's second rule has them (`plans/areas/11-node-and-store.md`):
/// a record under a key it retained, with the same fingerprint, is answered
/// with the first reply and nothing is written; the same key with another
/// fingerprint is [`Error::KeyReused`]. A key is scoped to the principal, the
/// method and the key, as the store scopes it. An implementation may keep
/// keys itself; the conformance suite tries one that does directly, and this
/// one is for trying the trees over any other.
#[derive(Debug)]
pub struct Keyed<J> {
    /// The journal it writes to.
    pub inner: J,
    /// The principal, the method, the key, the fingerprint and the first reply.
    retained: BTreeMap<(String, String, String), (String, Reply)>,
}

impl<J> Keyed<J> {
    /// Over `inner`, with no key retained yet.
    #[must_use]
    pub fn new(inner: J) -> Self {
        Self {
            inner,
            retained: BTreeMap::new(),
        }
    }
}

impl<J: Journal> Journal for Keyed<J> {
    async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error> {
        let Some(call) = &prepared.call else {
            return self.inner.append(prepared).await;
        };
        let scope = (
            call.principal.clone(),
            call.method.clone(),
            call.key.clone(),
        );
        if let Some((fingerprint, reply)) = self.retained.get(&scope) {
            if fingerprint != &call.fingerprint {
                return Err(Error::KeyReused {
                    key: call.key.clone(),
                });
            }
            return Ok(Reply::Retained(reply.record().clone()));
        }
        let reply = self.inner.append(prepared).await?;
        self.retained
            .insert(scope, (call.fingerprint.clone(), reply.clone()));
        Ok(reply)
    }

    async fn replay(&self, since: u64) -> Result<Vec<Record>, Error> {
        self.inner.replay(since).await
    }
}

/// How a [`Faulty`] journal fails the next record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Writes it, then answers [`Error::Unknown`]: the record is durable and
    /// the caller cannot know it.
    Written,
    /// Answers [`Error::Unknown`] before anything is written: the record is
    /// not in the journal, and the caller cannot know that either.
    NotWritten,
}

/// A journal over any implementation that fails the next record on cue with
/// [`Error::Unknown`], as a committer whose sync fails does: after that one
/// record it answers as the implementation does again.
#[derive(Debug)]
pub struct Faulty<J> {
    /// The journal it writes to.
    pub inner: J,
    /// The fault of the next record, if one is armed.
    fault: Option<Fault>,
}

impl<J> Faulty<J> {
    /// Over `inner`, failing nothing.
    #[must_use]
    pub fn new(inner: J) -> Self {
        Self { inner, fault: None }
    }

    /// The next record fails with `fault`.
    pub fn fail_next_with(&mut self, fault: Fault) {
        self.fault = Some(fault);
    }
}

impl<J: Journal> Journal for Faulty<J> {
    async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error> {
        match self.fault.take() {
            None => self.inner.append(prepared).await,
            Some(Fault::NotWritten) => Err(Error::Unknown {
                why: "injected: not written".to_owned(),
            }),
            Some(Fault::Written) => {
                self.inner.append(prepared).await?;
                Err(Error::Unknown {
                    why: "injected: written, the answer lost".to_owned(),
                })
            }
        }
    }

    async fn replay(&self, since: u64) -> Result<Vec<Record>, Error> {
        self.inner.replay(since).await
    }
}

/// The conformance suite of [`Journal`], as the trees need it. Each function
/// takes a way to make an empty journal of the implementation and checks one
/// part of the contract; an implementation passes the suite when each returns
/// without a panic. The functions are `async` and own no executor: the caller
/// awaits them on its own, as the real committer needs.
pub mod conformance {
    use std::collections::{BTreeMap, BTreeSet};

    use seam_base::ThreadId;

    use super::{Fault, Faulty, at, branch, fork, say, start, thread};
    use crate::error::Error;
    use crate::journal::{Call, Journal, Prepared};
    use crate::operation::Operation;
    use crate::tree::{Applied, Committed, Thread, Threads};

    /// The journal counts a thread's revisions, one per record that changes
    /// it, answers with them and carries them in every record read back; the
    /// tree takes them from there.
    pub async fn revisions_come_from_the_journal<J: Journal>(make: &mut dyn FnMut() -> J) {
        let mut journal = make();
        let mut forest = Threads::new();
        let (t1, t2) = (thread(1), thread(2));
        let applied = written(&mut forest, &mut journal, &[start(1)], None).await;
        assert_eq!(applied.sequence, 1);
        assert_eq!(applied.items, []);
        assert_eq!(applied.revisions, map([(t1, 1)]));
        assert_eq!(forest.get(t1).map(Thread::revision), Some(1));
        let applied = written(&mut forest, &mut journal, &[say(1, None, "one")], None).await;
        assert_eq!((applied.sequence, applied.items), (2, vec![at(1, 0)]));
        assert_eq!(applied.revisions, map([(t1, 2)]));
        let applied = written(&mut forest, &mut journal, &[branch(1, at(1, 0))], None).await;
        assert_eq!(applied.revisions, map([(t1, 3)]));
        // A fork changes the new thread only: its record carries the fork's
        // revision and not the origin's.
        let applied = written(&mut forest, &mut journal, &[fork(2, 1, at(1, 0))], None).await;
        assert_eq!(applied.revisions, map([(t2, 1)]));
        assert_eq!(forest.get(t1).map(Thread::revision), Some(3));
        // A record of three operations moves the revision once.
        let applied = written(
            &mut forest,
            &mut journal,
            &[
                say(1, Some(at(1, 0)), "two"),
                say(1, Some(at(1, 1)), "three"),
                branch(1, at(1, 1)),
            ],
            None,
        )
        .await;
        assert_eq!(applied.items, [at(1, 1), at(1, 2)]);
        assert_eq!(applied.revisions, map([(t1, 4)]));
        assert_eq!(forest.get(t1).map(Thread::revision), Some(4));

        // Read back, each record carries the revision it answered, at its
        // sequence, with a time that never goes back.
        let records = journal.replay(0).await.expect("read");
        let revisions: Vec<BTreeMap<ThreadId, u64>> = records
            .iter()
            .map(|record| record.revisions.clone())
            .collect();
        assert_eq!(
            revisions,
            [
                map([(t1, 1)]),
                map([(t1, 2)]),
                map([(t1, 3)]),
                map([(t2, 1)]),
                map([(t1, 4)]),
            ]
        );
        assert_eq!(
            records
                .iter()
                .map(|record| record.sequence)
                .collect::<Vec<_>>(),
            [1, 2, 3, 4, 5]
        );
        assert!(records.windows(2).all(|pair| pair[0].time <= pair[1].time));
        assert_eq!(records[4].operations.len(), 3);
        assert_eq!(records[4].time, applied.time);
        assert_eq!(Threads::replay(&journal).await.expect("replay"), forest);
    }

    /// A record carries one or more operations, applied all or none: each is
    /// checked as the ones before it would have left the trees, and one that
    /// does not hold refuses the whole record, at the trees or at the journal.
    pub async fn several_operations_are_one_record_all_or_none<J: Journal>(
        make: &mut dyn FnMut() -> J,
    ) {
        let mut journal = make();
        let mut forest = Threads::new();
        let t1 = thread(1);
        // Three operations, the second and the third built on the first: one
        // record, one sequence, one step of the revision.
        let applied = written(
            &mut forest,
            &mut journal,
            &[start(1), say(1, None, "one"), say(1, Some(at(1, 0)), "two")],
            None,
        )
        .await;
        assert_eq!(applied.sequence, 1);
        assert_eq!(applied.items, [at(1, 0), at(1, 1)]);
        assert_eq!(applied.revisions, map([(t1, 1)]));
        assert_eq!(forest.get(t1).map(|t| t.items().len()), Some(2));
        assert_eq!(journal.replay(0).await.expect("read").len(), 1);

        // One that does not hold, at the end, refuses the whole record before
        // the journal: the first would have held alone.
        let (before, records) = (forest.clone(), 1);
        let error = commit(
            &mut forest,
            &mut journal,
            &[say(1, Some(at(1, 1)), "three"), branch(1, at(9, 0))],
            None,
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("accepted a record with a branch to nothing"));
        assert!(
            matches!(error, Error::NoSuchItem { item } if item == at(9, 0)),
            "{error}"
        );
        assert_eq!(forest, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);
        // And one that is refused only as the second of the record.
        let error = commit(&mut forest, &mut journal, &[start(2), start(2)], None)
            .await
            .err()
            .unwrap_or_else(|| panic!("started a thread twice in one record"));
        assert!(
            matches!(error, Error::AlreadyStarted { thread: t } if t == thread(2)),
            "{error}"
        );
        assert_eq!(forest, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);

        // The journal refuses the whole record too: built against a revision
        // the thread is not at, though the first operation alone would hold,
        // nothing is written.
        let mut prepared = forest
            .prepare(
                &[say(1, Some(at(1, 1)), "three"), branch(1, at(1, 1))],
                None,
            )
            .expect("holds");
        prepared.expects.insert(t1, 7);
        let error = journal
            .append(&prepared)
            .await
            .err()
            .unwrap_or_else(|| panic!("accepted a revision never reached"));
        assert!(
            matches!(error, Error::Conflict { thread, current: 1 } if thread == t1),
            "{error}"
        );
        assert_eq!(forest, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);

        // A record that breaks the changes contract is refused by the journal
        // before anything is written, not found at replay.
        let mut prepared = forest
            .prepare(&[say(1, Some(at(1, 1)), "three")], None)
            .expect("holds");
        prepared.changes.clear();
        let error = journal
            .append(&prepared)
            .await
            .err()
            .unwrap_or_else(|| panic!("accepted a record whose changes cover no operation"));
        assert!(matches!(error, Error::InvalidRecord { .. }), "{error}");
        prepared.changes.insert(thread(7));
        let error = journal
            .append(&prepared)
            .await
            .err()
            .unwrap_or_else(|| panic!("accepted a record that changes a thread never started"));
        assert!(matches!(error, Error::InvalidRecord { .. }), "{error}");
        assert_eq!(forest, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);

        // Now it holds, as a whole.
        let applied = written(
            &mut forest,
            &mut journal,
            &[say(1, Some(at(1, 1)), "three"), branch(1, at(1, 1))],
            None,
        )
        .await;
        assert_eq!((applied.sequence, applied.items), (2, vec![at(1, 2)]));
        assert_eq!(applied.revisions, map([(t1, 2)]));
        assert_eq!(forest.get(t1).and_then(Thread::leaf), Some(at(1, 1)));
        assert_eq!(Threads::replay(&journal).await.expect("replay"), forest);
    }

    /// A record may change a thread without a tree operation: the journal
    /// moves the revision all the same, and the tree follows the journal, by
    /// the reply it applies or by reading the journal back, so that the next
    /// proposal is not a conflict.
    pub async fn a_record_without_a_tree_operation_moves_the_revision<J: Journal>(
        make: &mut dyn FnMut() -> J,
    ) {
        let mut journal = make();
        let t1 = thread(1);
        let mut live = Threads::new();
        written(&mut live, &mut journal, &[start(1)], None).await;
        // A second host that holds what the journal holds.
        let mut other = Threads::replay(&journal).await.expect("replay");

        let touching = || Prepared {
            expects: map([(t1, 1)]),
            changes: BTreeSet::from([t1]),
            operations: Vec::new(),
            call: None,
        };
        let reply = journal.append(&touching()).await.expect("written");
        assert_eq!(reply.record().revisions, map([(t1, 2)]));
        assert!(reply.record().operations.is_empty());
        // The host that applies the journal's answer as it comes: the tree's
        // revision follows, and its next proposal is not a conflict.
        let applied = match live.finish(touching(), Ok(reply)).expect("applied") {
            Committed::Written(applied) => applied,
            committed => panic!("{committed:?}"),
        };
        assert_eq!(applied.revisions, map([(t1, 2)]));
        assert_eq!(live.get(t1).map(Thread::revision), Some(2));
        assert_eq!(live.get(t1).map(|t| t.items().len()), Some(0));
        let applied = written(&mut live, &mut journal, &[say(1, None, "one")], None).await;
        assert_eq!(applied.sequence, 3);

        // The host that did not see it proposes against the old revision and
        // is refused; reading the journal back moves its revision, and the
        // next proposal, built against what it then holds, is not a conflict.
        let (before, records) = (other.clone(), journal.replay(0).await.expect("read").len());
        let error = commit(&mut other, &mut journal, &[say(1, None, "one")], None)
            .await
            .err()
            .unwrap_or_else(|| panic!("accepted a stale proposal"));
        assert!(
            matches!(error, Error::Conflict { thread, current: 3 } if thread == t1),
            "{error}"
        );
        assert_eq!(other, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);
        let applied = other.catch_up(&journal).await.expect("read back");
        assert_eq!(applied.len(), 2);
        assert_eq!(applied[0].revisions, map([(t1, 2)]));
        assert!(applied[0].items.is_empty());
        assert_eq!(other.get(t1).map(Thread::revision), Some(3));
        assert_eq!(other.get(t1).map(|t| t.items().len()), Some(1));
        let applied = written(
            &mut other,
            &mut journal,
            &[say(1, Some(at(1, 0)), "two")],
            None,
        )
        .await;
        assert_eq!(applied.sequence, 4);

        // The record read back says what it did: no operation, the revision.
        let records = journal.replay(0).await.expect("read");
        assert_eq!(records[1].operations, []);
        assert_eq!(records[1].revisions, map([(t1, 2)]));
        assert_eq!(records[2].revisions, map([(t1, 3)]));
        assert_eq!(records[3].revisions, map([(t1, 4)]));
        live.catch_up(&journal).await.expect("read back");
        assert_eq!(Threads::replay(&journal).await.expect("replay"), live);
        assert_eq!(live, other);
    }

    /// The tree applies only what the journal wrote, for a journal that keeps
    /// keys, driven directly with nothing in front of it: a record under a
    /// retained key is answered with that record and nothing is written, so
    /// the trees change nothing; the key is still retained after the journal
    /// is opened again from what it stored (`reopen`); the same principal and
    /// key under another method is another call; a key reused for another
    /// request is refused; and a tree that holds less than the journal learns
    /// nothing from a retained answer.
    pub async fn only_what_was_written_is_applied<J: Journal>(
        make: &mut dyn FnMut() -> J,
        reopen: &mut dyn FnMut(&J) -> J,
    ) {
        let mut journal = make();
        let mut live = Threads::new();
        let t1 = thread(1);
        written(
            &mut live,
            &mut journal,
            &[start(1), say(1, None, "root")],
            None,
        )
        .await;
        // A host that holds the first record only.
        let mut behind = Threads::replay(&journal).await.expect("replay");
        let call = Call {
            principal: "person:test".to_owned(),
            method: "turn/start".to_owned(),
            key: "turn/7/1".to_owned(),
            fingerprint: "say keyed under 1:0".to_owned(),
        };
        // An operation that still holds once it is applied, so that the trees
        // let the second call through to the journal.
        let op = say(1, Some(at(1, 0)), "keyed");
        let first = written(
            &mut live,
            &mut journal,
            std::slice::from_ref(&op),
            Some(&call),
        )
        .await;
        assert_eq!((first.sequence, first.items), (2, vec![at(1, 1)]));
        // The same call again: retained, answered with that record as it was
        // written, with the revisions it answered; nothing applied, nothing
        // written.
        let before = live.clone();
        let records = journal.replay(0).await.expect("read").len();
        let committed = commit(
            &mut live,
            &mut journal,
            std::slice::from_ref(&op),
            Some(&call),
        )
        .await
        .expect("the journal answers");
        assert_eq!(committed, Committed::Retained { sequence: 2 });
        assert_eq!(live, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);
        let reply = journal
            .append(
                &live
                    .prepare(std::slice::from_ref(&op), Some(&call))
                    .expect("holds"),
            )
            .await
            .expect("the journal answers");
        assert!(reply.retained());
        assert_eq!((reply.sequence(), reply.record().time), (2, first.time));
        assert_eq!(reply.record().revisions, map([(t1, 2)]));
        assert_eq!(reply.record().operations, std::slice::from_ref(&op));

        // After the journal is opened again from what it stored, the same
        // call on a tree built from it: retained, and the trees as they were.
        let mut journal = reopen(&journal);
        let mut again = Threads::replay(&journal).await.expect("replay");
        assert_eq!(again, live);
        let committed = commit(
            &mut again,
            &mut journal,
            std::slice::from_ref(&op),
            Some(&call),
        )
        .await
        .expect("the journal answers");
        assert_eq!(committed, Committed::Retained { sequence: 2 });
        assert_eq!(again, live);
        // The same principal and key under another method: another call,
        // written.
        let steered = Call {
            method: "turn/steer".to_owned(),
            ..call.clone()
        };
        let applied = written(
            &mut again,
            &mut journal,
            std::slice::from_ref(&op),
            Some(&steered),
        )
        .await;
        assert_eq!((applied.sequence, applied.items), (3, vec![at(1, 2)]));
        // The key with another request, under the first method: refused,
        // nothing written.
        let reused = Call {
            fingerprint: "say other under 1:0".to_owned(),
            ..call.clone()
        };
        let (before, records) = (again.clone(), journal.replay(0).await.expect("read").len());
        let error = commit(
            &mut again,
            &mut journal,
            &[say(1, Some(at(1, 0)), "other")],
            Some(&reused),
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("took another request under the key"));
        assert!(
            matches!(&error, Error::KeyReused { key } if key == "turn/7/1"),
            "{error}"
        );
        assert_eq!(again, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);
        // Another principal may use the key: written.
        let theirs = Call {
            principal: "person:other".to_owned(),
            ..call.clone()
        };
        let applied = written(
            &mut again,
            &mut journal,
            &[say(1, Some(at(1, 0)), "one")],
            Some(&theirs),
        )
        .await;
        assert_eq!(applied.sequence, 4);
        // An operation that does not hold against the trees is refused by
        // them before the journal is asked, key or no key.
        let (before, records) = (again.clone(), journal.replay(0).await.expect("read").len());
        let fresh = Call {
            key: "turn/7/2".to_owned(),
            ..call.clone()
        };
        let error = commit(&mut again, &mut journal, &[start(1)], Some(&fresh))
            .await
            .err()
            .unwrap_or_else(|| panic!("started twice under a key"));
        assert!(
            matches!(error, Error::AlreadyStarted { thread } if thread == t1),
            "{error}"
        );
        assert_eq!(again, before);
        assert_eq!(journal.replay(0).await.expect("read").len(), records);
        // A tree that holds less than the journal learns nothing from a
        // retained answer: the record is in the journal, and reading it back
        // is how the tree gets it.
        let before = behind.clone();
        let committed = commit(
            &mut behind,
            &mut journal,
            std::slice::from_ref(&op),
            Some(&call),
        )
        .await
        .expect("the journal answers");
        assert_eq!(committed, Committed::Retained { sequence: 2 });
        assert_eq!(behind, before);
        assert_eq!(behind.get(t1).map(|t| t.items().len()), Some(1));
        behind.catch_up(&journal).await.expect("read back");
        assert_eq!(behind, again);
        assert_eq!(Threads::replay(&journal).await.expect("replay"), again);
        assert_eq!(live.get(t1).map(|t| t.items().len()), Some(2));
    }

    /// A record built against a revision the thread is not at is a conflict,
    /// whether the revision is below the current one or above it; nothing is
    /// written and nothing changes, and reading the journal back is how a
    /// stale host decides again.
    pub async fn a_conflict_above_and_below_the_current_revision<J: Journal>(
        make: &mut dyn FnMut() -> J,
    ) {
        let mut journal = make();
        let (t1, t2) = (thread(1), thread(2));
        let mut live = Threads::new();
        written(&mut live, &mut journal, &[start(1)], None).await;
        written(&mut live, &mut journal, &[say(1, None, "one")], None).await;
        assert_eq!(live.get(t1).map(Thread::revision), Some(2));
        let records = journal.replay(0).await.expect("read").len();
        for expected in [1_u64, 5] {
            let mut prepared = live
                .prepare(&[say(1, Some(at(1, 0)), "two")], None)
                .expect("holds");
            prepared.expects.insert(t1, expected);
            let error = journal
                .append(&prepared)
                .await
                .err()
                .unwrap_or_else(|| panic!("accepted revision {expected}"));
            assert!(
                matches!(error, Error::Conflict { thread, current: 2 } if thread == t1),
                "{error}"
            );
            assert_eq!(journal.replay(0).await.expect("read").len(), records);
        }
        // A host that did not see the second record proposes against the
        // first revision. Replaying cannot stop half way, so a forest that
        // holds the start only is built here against a journal of its own
        // that holds the same first record.
        let mut behind = Threads::new();
        {
            let mut first = make();
            written(&mut behind, &mut first, &[start(1)], None).await;
        }
        let before = behind.clone();
        let error = commit(&mut behind, &mut journal, &[say(1, None, "two")], None)
            .await
            .err()
            .unwrap_or_else(|| panic!("accepted a stale proposal"));
        assert!(
            matches!(error, Error::Conflict { thread, current: 2 } if thread == t1),
            "{error}"
        );
        assert_eq!(behind, before);
        assert_eq!(behind.applied(), 1);
        behind.catch_up(&journal).await.expect("read back");
        assert_eq!(behind.get(t1).map(Thread::revision), Some(2));
        // A fork is decided from the origin's tree, so it expects the origin's
        // revision too: one from a host at the origin's old revision is
        // refused on the origin, and nothing changes in the fork's thread.
        written(
            &mut live,
            &mut journal,
            &[say(1, Some(at(1, 0)), "three")],
            None,
        )
        .await;
        let before = behind.clone();
        let error = commit(&mut behind, &mut journal, &[fork(2, 1, at(1, 0))], None)
            .await
            .err()
            .unwrap_or_else(|| panic!("forked from a stale origin"));
        assert!(
            matches!(error, Error::Conflict { thread, current: 3 } if thread == t1),
            "{error}"
        );
        assert_eq!(behind, before);
        assert!(behind.get(t2).is_none());
        assert_eq!(journal.replay(0).await.expect("read").len(), records + 1);
        // What holds: built against the revisions the threads are at.
        behind.catch_up(&journal).await.expect("read back");
        let applied = written(&mut behind, &mut journal, &[fork(2, 1, at(1, 0))], None).await;
        assert_eq!(applied.revisions, map([(t2, 1)]));
        live.catch_up(&journal).await.expect("read back");
        assert_eq!(behind, live);
    }

    /// A record whose outcome is unknown settles nothing: its threads refuse
    /// every further operation, and no fork is taken from them, until the
    /// journal has been read back; the other threads go on. Reading back
    /// settles them, with the record if it is in the journal and without it
    /// if it is not.
    pub async fn an_unknown_outcome_settles_the_thread_until_the_journal_is_read_back<
        J: Journal,
    >(
        make: &mut dyn FnMut() -> J,
    ) {
        for fault in [Fault::Written, Fault::NotWritten] {
            let mut journal = Faulty::new(make());
            let (t1, t5) = (thread(1), thread(5));
            let mut forest = Threads::new();
            written(&mut forest, &mut journal, &[start(1)], None).await;
            written(&mut forest, &mut journal, &[start(5)], None).await;
            assert_eq!(forest.applied(), 2);
            // The third record's outcome is unknown.
            journal.fail_next_with(fault);
            let error = commit(&mut forest, &mut journal, &[say(1, None, "one")], None)
                .await
                .err()
                .unwrap_or_else(|| panic!("answered"));
            assert!(matches!(error, Error::Unknown { .. }), "{error}");
            assert_eq!(forest.get(t1).map(|t| t.items().len()), Some(0));
            assert_eq!(forest.unsettled(t1), Some(2));
            assert_eq!(forest.applied(), 2);
            // The thread refuses every further operation, before the trees'
            // own rules are reached, and no fork is taken from it.
            for op in [
                say(1, None, "again"),
                say(1, Some(at(1, 0)), "under it"),
                branch(1, at(1, 0)),
                fork(3, 1, at(1, 0)),
            ] {
                let before = forest.clone();
                let error = commit(&mut forest, &mut journal, std::slice::from_ref(&op), None)
                    .await
                    .err()
                    .unwrap_or_else(|| panic!("accepted {op:?}"));
                assert!(
                    matches!(error, Error::Unsettled { thread, since: 2 } if thread == t1),
                    "{op:?}: {error}"
                );
                assert_eq!(forest, before);
            }
            // The other threads go on. The uncertain record was durable, so
            // theirs does not follow the ones these trees hold: committing it
            // reads the journal back, the uncertain one is applied with it,
            // and the thread is settled. It was not, so theirs follows
            // directly, and the thread waits.
            let durable = usize::from(fault == Fault::Written);
            let applied = written(
                &mut forest,
                &mut journal,
                &[say(5, None, "elsewhere")],
                None,
            )
            .await;
            assert_eq!(applied.sequence, 3 + durable as u64);
            assert_eq!(forest.unsettled(t5), None);
            assert_eq!(forest.get(t1).map(|t| t.items().len()), Some(durable));
            assert_eq!(
                forest.get(t1).map(Thread::revision),
                Some(1 + durable as u64)
            );
            assert_eq!(
                forest.unsettled(t1),
                if durable == 1 { None } else { Some(2) }
            );
            // Nothing was written for the refused ones: the two starts, the
            // uncertain one if it was durable, and the last.
            assert_eq!(journal.replay(0).await.expect("read").len(), 3 + durable);
            // Reading the journal back settles the thread, or finds it
            // settled: nothing more is applied, the threads are as they were,
            // and nothing is refused now.
            let (before, applied_before) = (forest.get(t1).map(Thread::revision), forest.applied());
            let applied = forest.catch_up(&journal).await.expect("read back");
            assert!(applied.is_empty(), "{applied:?}");
            assert_eq!(forest.unsettled(t1), None);
            assert_eq!(forest.applied(), applied_before);
            assert_eq!(forest.get(t1).map(Thread::revision), before);
            if fault == Fault::Written {
                assert_eq!(forest.get(t1).map(|t| t.items().len()), Some(1));
                assert_eq!(forest.get(t1).map(Thread::revision), Some(2));
                let applied = written(
                    &mut forest,
                    &mut journal,
                    &[say(1, Some(at(1, 0)), "two")],
                    None,
                )
                .await;
                assert_eq!(applied.sequence, 5);
            } else {
                assert_eq!(forest.get(t1).map(|t| t.items().len()), Some(0));
                assert_eq!(forest.get(t1).map(Thread::revision), Some(1));
                let applied =
                    written(&mut forest, &mut journal, &[say(1, None, "one")], None).await;
                assert_eq!(applied.sequence, 4);
            }
            // The two phases, with the journal's error handed to `finish`:
            // the thread is marked the same way, and read back the same way.
            let applied_before = forest.applied();
            journal.fail_next_with(fault);
            let prepared = forest.prepare(&[branch(1, at(1, 0))], None).expect("holds");
            let error = journal
                .append(&prepared)
                .await
                .err()
                .unwrap_or_else(|| panic!("answered"));
            assert!(matches!(error, Error::Unknown { .. }), "{error}");
            let error = forest.finish(prepared, Err(error)).expect_err("applied");
            assert!(matches!(error, Error::Unknown { .. }), "{error}");
            assert_eq!(forest.unsettled(t1), Some(applied_before));
            // The thread is as it was: the uncertain record is not applied.
            assert_eq!(
                forest.get(t1).map(Thread::revision),
                Some(2 + durable as u64)
            );
            let refused = commit(&mut forest, &mut journal, &[say(1, None, "…")], None)
                .await
                .err()
                .unwrap_or_else(|| panic!("accepted"));
            assert!(matches!(refused, Error::Unsettled { .. }), "{refused}");
            let applied = forest.catch_up(&journal).await.expect("read back");
            assert_eq!(applied.len(), durable);
            assert_eq!(forest.unsettled(t1), None);
            assert_eq!(
                Threads::replay(&journal).await.expect("replay"),
                forest,
                "{fault:?}"
            );
        }
    }

    /// `replay(since)` gives the records after `since`, in sequence order,
    /// and nothing else; a forest catching up from where it holds gets the
    /// rest and the same trees as one replayed from the start.
    pub async fn replay_since_gives_the_records_after_it<J: Journal>(make: &mut dyn FnMut() -> J) {
        let mut journal = make();
        let mut live = Threads::new();
        let first = written(&mut live, &mut journal, &[start(1)], None).await;
        // A forest that holds the first record only.
        let mut partial = Threads::replay(&journal).await.expect("replay");
        let last = written(&mut live, &mut journal, &[say(1, None, "one")], None).await;
        written(&mut live, &mut journal, &[branch(1, at(1, 0))], None).await;

        let all = journal.replay(0).await.expect("read");
        assert_eq!(all.len(), 3);
        assert_eq!(
            all.iter().map(|record| record.sequence).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        // The record read back is the one the journal answered with.
        assert_eq!(all[0].revisions, first.revisions);
        assert_eq!(all[1].time, last.time);
        assert_eq!(all[1].revisions, last.revisions);
        assert_eq!(all[1].operations, [say(1, None, "one")]);
        for (since, expected) in [(0, 3_usize), (1, 2), (2, 1), (3, 0), (10, 0)] {
            let records = journal.replay(since).await.expect("read");
            assert_eq!(records.len(), expected, "since {since}");
            assert!(records.iter().all(|record| record.sequence > since));
            assert_eq!(
                records
                    .iter()
                    .map(|record| record.sequence)
                    .collect::<Vec<_>>(),
                (since + 1..=3).collect::<Vec<_>>(),
                "since {since}"
            );
        }
        // Catching up from where it holds gets a forest the rest, and the
        // same trees as a replay from the start.
        assert_eq!(partial.applied(), 1);
        let applied = partial.catch_up(&journal).await.expect("read back");
        assert_eq!(applied.len(), 2);
        assert_eq!(partial, live);
        assert_eq!(Threads::replay(&journal).await.expect("replay"), live);
        // With nothing to read, nothing changes.
        let applied = partial.catch_up(&journal).await.expect("read back");
        assert!(applied.is_empty());
        assert_eq!(partial, live);
    }

    /// A record that cannot be decoded stops the reading at its sequence,
    /// and nothing after it is given; a forest is built from what is before
    /// it and no further, and one that holds the records before it keeps
    /// them. `journal` holds an undecodable record at `at` and a record after
    /// it; `forest` holds the records before `at`.
    pub async fn an_undecodable_record_stops_the_replay_at_its_sequence<J: Journal>(
        journal: &mut J,
        forest: &mut Threads,
        at: u64,
    ) {
        assert_eq!(forest.applied(), at - 1, "the forest holds what is before");
        for since in 0..at {
            let error = journal
                .replay(since)
                .await
                .err()
                .unwrap_or_else(|| panic!("read past record {at}"));
            assert!(
                matches!(error, Error::Corrupt { sequence, .. } if sequence == at),
                "since {since}: {error}"
            );
            assert!(
                error.to_string().contains(&format!("record {at}")),
                "{error}"
            );
            assert!(std::error::Error::source(&error).is_some());
        }
        let error = Threads::replay(journal)
            .await
            .err()
            .unwrap_or_else(|| panic!("built trees past record {at}"));
        assert!(
            matches!(error, Error::Corrupt { sequence, .. } if sequence == at),
            "{error}"
        );
        let before = forest.clone();
        let error = forest
            .catch_up(journal)
            .await
            .err()
            .unwrap_or_else(|| panic!("caught up past record {at}"));
        assert!(
            matches!(error, Error::Corrupt { sequence, .. } if sequence == at),
            "{error}"
        );
        assert_eq!(forest, &before);
        assert_eq!(forest.applied(), at - 1);
    }

    /// Commits `operations` to `journal` as one record and applies what the
    /// journal says.
    ///
    /// # Errors
    ///
    /// What [`Threads::commit`] answers.
    pub async fn commit<J: Journal>(
        forest: &mut Threads,
        journal: &mut J,
        operations: &[Operation],
        call: Option<&Call>,
    ) -> Result<Committed, Error> {
        forest.commit(journal, operations, call).await
    }

    /// A commit that must have written its record.
    pub async fn written<J: Journal>(
        forest: &mut Threads,
        journal: &mut J,
        operations: &[Operation],
        call: Option<&Call>,
    ) -> Applied {
        match commit(forest, journal, operations, call).await {
            Ok(Committed::Written(applied)) => applied,
            Ok(Committed::Retained { sequence }) => panic!("retained at {sequence}"),
            Err(why) => panic!("{operations:?}: {why}"),
        }
    }

    /// A map of the pairs.
    pub fn map<const N: usize>(pairs: [(ThreadId, u64); N]) -> BTreeMap<ThreadId, u64> {
        pairs.into_iter().collect()
    }
}

/// Thread number `n` of the test node.
pub fn thread(n: u64) -> ThreadId {
    ThreadId::new(NodeId(0xab), Incarnation(1), n)
}

/// The item at `position` of thread `n`.
pub fn at(n: u64, position: u64) -> ItemId {
    ItemId::new(thread(n), position)
}

/// A thread that starts with no history.
pub fn start(n: u64) -> Operation {
    Operation::Start {
        thread: thread(n),
        profile: "worker".to_owned(),
        folder: "/work".to_owned(),
    }
}

/// A user item saying `text`, under `parent`.
pub fn say(n: u64, parent: Option<ItemId>, text: &str) -> Operation {
    Operation::Append {
        thread: thread(n),
        parent,
        origin: Origin::Person,
        kind: ItemKind::User(User {
            text: text.to_owned(),
            attachments: vec![],
            from: "person:test".to_owned(),
        }),
    }
}

/// A fork of `origin` at `at`.
pub fn fork(n: u64, origin: u64, at: ItemId) -> Operation {
    Operation::Fork {
        thread: thread(n),
        origin: thread(origin),
        at,
        profile: "worker".to_owned(),
        folder: "/work".to_owned(),
    }
}

/// Thread `n` continues from `to`.
pub fn branch(n: u64, to: ItemId) -> Operation {
    Operation::Branch {
        thread: thread(n),
        to,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Duration;

    use super::conformance::written;
    use super::*;
    use crate::journal::MemoryJournal;
    use crate::tree::Threads;

    /// Runs a future to its end with a waker that unparks this thread, so
    /// that one made ready from another thread completes.
    fn park_on<F: Future>(future: F) -> F::Output {
        struct Parker(std::thread::Thread);
        impl Wake for Parker {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
            fn wake_by_ref(self: &Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = Waker::from(Arc::new(Parker(std::thread::current())));
        let mut context = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::park(),
            }
        }
    }

    /// A flag a thread sets after a delay, which wakes whoever waits for it.
    #[derive(Default)]
    struct Signal(Mutex<SignalState>);

    #[derive(Default)]
    struct SignalState {
        set: bool,
        waker: Option<Waker>,
    }

    /// Becomes ready when a thread sets its signal, after `delay`.
    struct Later(Arc<Signal>);

    impl Future for Later {
        type Output = ();

        fn poll(self: std::pin::Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
            let mut state = self.0.0.lock().unwrap();
            if state.set {
                Poll::Ready(())
            } else {
                state.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }

    fn later(delay: Duration) -> Later {
        let signal = Arc::new(Signal::default());
        let from_thread = signal.clone();
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            let waker = {
                let mut state = from_thread.0.lock().unwrap();
                state.set = true;
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        Later(signal)
    }

    /// A journal whose answers become ready from another thread after a
    /// delay, as a committer's replies do: a oneshot the committer thread
    /// completes after the sync.
    struct Delayed<J> {
        inner: J,
        delay: Duration,
    }

    impl<J: Journal> Journal for Delayed<J> {
        async fn append(&mut self, prepared: &Prepared) -> Result<Reply, Error> {
            let answer = self.inner.append(prepared).await;
            later(self.delay).await;
            answer
        }

        async fn replay(&self, since: u64) -> Result<Vec<Record>, Error> {
            let answer = self.inner.replay(since).await;
            later(self.delay).await;
            answer
        }
    }

    #[test]
    fn the_suite_runs_on_the_callers_executor_over_a_journal_that_answers_from_another_thread() {
        // The second reviews' finding: the suite spun on a no-op waker, so a
        // journal whose replies are completed by another task, as the real
        // committer's are, could not pass it. The functions are awaited on a
        // waker the other thread wakes.
        const DELAY: Duration = Duration::from_millis(1);
        let mut make = || Delayed {
            inner: MemoryJournal::new(),
            delay: DELAY,
        };
        let mut reopen = |journal: &Delayed<MemoryJournal>| Delayed {
            inner: journal.inner.reopen().expect("reopened"),
            delay: journal.delay,
        };
        park_on(conformance::revisions_come_from_the_journal(&mut make));
        park_on(conformance::several_operations_are_one_record_all_or_none(
            &mut make,
        ));
        park_on(conformance::a_record_without_a_tree_operation_moves_the_revision(&mut make));
        park_on(conformance::only_what_was_written_is_applied(
            &mut make,
            &mut reopen,
        ));
        park_on(conformance::a_conflict_above_and_below_the_current_revision(&mut make));
        park_on(
            conformance::an_unknown_outcome_settles_the_thread_until_the_journal_is_read_back(
                &mut make,
            ),
        );
        park_on(conformance::replay_since_gives_the_records_after_it(
            &mut make,
        ));
        // The one the suite cannot set up itself: a record that cannot be
        // decoded, between two that can.
        park_on(async {
            let mut journal = make();
            let mut forest = Threads::new();
            written(&mut forest, &mut journal, &[start(1)], None).await;
            assert_eq!(journal.inner.plant_undecodable(), 2);
            journal
                .append(&Prepared {
                    expects: BTreeMap::new(),
                    changes: [thread(1)].into_iter().collect(),
                    operations: Vec::new(),
                    call: None,
                })
                .await
                .expect("written");
            conformance::an_undecodable_record_stops_the_replay_at_its_sequence(
                &mut journal,
                &mut forest,
                2,
            )
            .await;
        });
    }
}
