//! The thread model: each thread's own items, its place among forks, and the
//! operations that change it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use seam_base::ThreadId;
use seam_proto::item::{Item, ItemId, ItemKind};
use serde_json::Value;

use crate::error::Error;
use crate::journal::{Call, Journal, Prepared, Record, Reply};
use crate::operation::Operation;

/// How deep the values of a known kind may nest. The journal's decoder reads
/// 128 nested arrays and objects and no more, and the envelopes around a value
/// take some of them; an item past this limit could not be read back, so it is
/// refused before anything is written. An item of a kind this build does not
/// know is kept as its text and has no limit: text is read back as it is.
pub const MAX_VALUE_DEPTH: usize = 100;

/// The stride of the first jump in a thread's [`Ancestry`]; the others double.
const STRIDE: u64 = 16;

/// An own item whose tree has no own parent above it.
const NO_PARENT: u64 = u64::MAX;

/// Where a fork's history comes from: the origin thread, and the last item of
/// it that the fork shares. A fork holds this and nothing else of its origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fork {
    /// The thread whose history the fork starts with.
    pub origin: ThreadId,
    /// The last item of the origin that the fork shares.
    pub at: ItemId,
}

/// One thread: the items it committed itself, and the history it shares with
/// its origin if it is a fork.
///
/// A thread's active branch is the path from the root to its leaf. For a fork
/// that path runs through the origin's items up to the fork point and then
/// through the fork's own; the origin's items are read where they are, never
/// copied.
#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    id: ThreadId,
    profile: String,
    folder: String,
    fork: Option<Fork>,
    /// The items this thread committed; `items[i]` has position `i`.
    items: Vec<Item>,
    /// The last item of the active branch, where the next item goes.
    leaf: Option<ItemId>,
    /// The thread's revision as the journal last gave it: one per record that
    /// changed it. Counted by the journal, never here.
    revision: u64,
    /// The tree of the own items, indexed.
    ancestry: Ancestry,
    /// The sequence of the record that committed each own item:
    /// `committed_in[i]` for `items[i]`. Derived from the records alone, so a
    /// replayed tree has the same one. It is what lets a record the forest
    /// already holds be answered with what it did when it was applied
    /// ([`Threads::finish`]).
    committed_in: Vec<u64>,
}

impl Thread {
    /// The thread's ID.
    #[must_use]
    pub fn id(&self) -> ThreadId {
        self.id
    }

    /// The profile the thread runs with.
    #[must_use]
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// The folder the thread's tools work in.
    #[must_use]
    pub fn folder(&self) -> &str {
        &self.folder
    }

    /// Where the thread's history starts, if it is a fork.
    #[must_use]
    pub fn fork(&self) -> Option<Fork> {
        self.fork
    }

    /// The items this thread committed itself, in order. A fork's shared
    /// history is not here: it is in its origin.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The last item of the active branch. `None` only for a thread with no
    /// history at all.
    #[must_use]
    pub fn leaf(&self) -> Option<ItemId> {
        self.leaf
    }

    /// The thread's revision: how many journal records have changed it, as
    /// the journal counts them and gives them back with each record. The
    /// thread's next record is built against it.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The position of `item` if it is one of the thread's own items.
    fn own_position(&self, item: ItemId) -> Option<u64> {
        (item.thread() == self.id)
            .then_some(item.position())
            .filter(|p| *p < position(self.items.len()))
    }

    /// The parent of the first own item of the tree `position` is in: an item
    /// of another thread, the next one up a fork's history, or `None` for a
    /// thread that started with no history.
    fn shared_parent_above(&self, position: u64) -> Option<ItemId> {
        self.items[index(self.ancestry.root[index(position)])].parent
    }

    /// The own items record `sequence` committed: one run of positions, since
    /// a record's appends are applied together and records in sequence order,
    /// and empty if it committed none here.
    fn committed_range(&self, sequence: u64) -> Range<usize> {
        let start = self
            .committed_in
            .partition_point(|&committed| committed < sequence);
        let end =
            start + self.committed_in[start..].partition_point(|&committed| committed == sequence);
        start..end
    }
}

/// The tree of a thread's own items, indexed so that "is this own item an
/// ancestor of that one" costs a bounded number of steps whatever the thread's
/// length: each item's own parent, its depth below the first own item of its
/// tree, that first item, and jumps to its ancestors [`STRIDE`]·2^k levels up.
///
/// It is derived from the parents alone, so a replayed tree has the same one.
/// A question lifts the item to the depth asked for in jumps, then by at most
/// [`STRIDE`] - 1 single steps.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Ancestry {
    /// Each item's own parent, or [`NO_PARENT`].
    parent: Vec<u64>,
    /// Each item's depth below the first own item of its tree.
    depth: Vec<u64>,
    /// Each item's first own item.
    root: Vec<u64>,
    /// Where item `i`'s jumps start in `jumps`; it has [`levels`] of them.
    offsets: Vec<u64>,
    /// For each item, its ancestor [`STRIDE`]·2^k levels up, for each `k` it has.
    jumps: Vec<u64>,
}

/// How many jumps an item `depth` levels deep has: one for each stride up to
/// its depth.
fn levels(depth: u64) -> usize {
    usize::try_from(64 - (depth / STRIDE).leading_zeros()).unwrap_or(0)
}

/// A position as an index into the thread's own items.
fn index(position: u64) -> usize {
    usize::try_from(position).unwrap_or(usize::MAX)
}

/// The next position of a thread with `items` own items. A thread holds fewer
/// than 2^64 items.
fn position(items: usize) -> u64 {
    u64::try_from(items).unwrap_or(u64::MAX)
}

impl Ancestry {
    /// Indexes an item appended under `parent`, when that is one of the
    /// thread's own items.
    fn push(&mut self, parent: Option<u64>) {
        let item = position(self.depth.len());
        let (depth, root) = match parent {
            None => (0, item),
            Some(parent) => (self.depth[index(parent)] + 1, self.root[index(parent)]),
        };
        self.parent.push(parent.unwrap_or(NO_PARENT));
        self.depth.push(depth);
        self.root.push(root);
        self.offsets.push(position(self.jumps.len()));
        let mut below: Option<u64> = None;
        for k in 0..levels(depth) {
            let target = match below {
                None => self.steps(item, STRIDE),
                Some(below) => self.jump(below, k - 1),
            };
            self.jumps.push(target);
            below = Some(target);
        }
    }

    /// The item's ancestor [`STRIDE`]·2^k levels up, which it has.
    fn jump(&self, position: u64, k: usize) -> u64 {
        self.jumps[index(self.offsets[index(position)]) + k]
    }

    /// `steps` single parent steps up from an item at least that deep.
    fn steps(&self, mut position: u64, steps: u64) -> u64 {
        for _ in 0..steps {
            position = self.parent[index(position)];
        }
        position
    }

    /// The ancestor of `position` `up` levels up, `up` being at most its depth.
    fn lifted(&self, mut position: u64, mut up: u64) -> u64 {
        while up >= STRIDE {
            let k = levels(up) - 1;
            position = self.jump(position, k);
            up -= STRIDE << k;
        }
        self.steps(position, up)
    }

    /// Whether `ancestor` is `of` itself or above it in the same own tree.
    fn ancestor_or_self(&self, ancestor: u64, of: u64) -> bool {
        let (depth, of_depth) = (self.depth[index(ancestor)], self.depth[index(of)]);
        depth <= of_depth && self.lifted(of, of_depth - depth) == ancestor
    }
}

/// Every thread of one host, so that a fork can walk into its origin's items.
/// A tree changes only through [`Threads::finish`] and
/// [`Threads::catch_up`], after the journal has the record; [`Threads::replay`]
/// builds the same trees from the journal again. A record is checked whole
/// before any of it is applied, so a record that does not hold leaves every
/// tree as it was.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Threads {
    threads: BTreeMap<ThreadId, Thread>,
    /// The sequence of the last record applied.
    applied: u64,
    /// The threads with a record whose outcome is unknown, and the sequence
    /// after which that record would be.
    unsettled: BTreeMap<ThreadId, u64>,
    /// The records applied while a thread was unsettled: past a record that
    /// may be in the journal, so they are skipped when it is read back.
    past: BTreeSet<u64>,
}

/// What a record did to the trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// The journal sequence of the record.
    pub sequence: u64,
    /// When the journal committed it.
    pub time: u64,
    /// The items its operations appended, in their order.
    pub items: Vec<ItemId>,
    /// The revision of each thread the record changed, as it is after the
    /// record: what its next record is built against.
    pub revisions: BTreeMap<ThreadId, u64>,
}

/// What became of a record the trees checked and the journal answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    /// The journal wrote its record and the trees changed, or had already
    /// changed: they held the record by the time its answer came
    /// ([`Threads::finish`]), and this is what it did when it was applied.
    Written(Applied),
    /// The journal already held the record, under a key it keeps, and
    /// answered with the sequence of that record. Nothing was written and the
    /// trees did not change: they hold that record if they were built from
    /// the journal since it was written, or wrote it themselves.
    Retained {
        /// The sequence of the record that already holds the call.
        sequence: u64,
    },
}

/// Whether an item is in a thread's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Visibility {
    /// One of the thread's own items.
    Own,
    /// On the history the thread shares with its origin.
    Shared,
    /// Not loaded anywhere.
    Absent,
    /// Loaded, but in another thread's tree, or on a branch of the origin the
    /// thread does not share.
    Elsewhere,
}

/// The changes contract of a record ([`Prepared::changes`]): every operation's
/// thread is among `changes`, and every thread in `changes` is started, by
/// what `started` says or by an operation of the record itself. The trees
/// check it where a record is built, the journal where it accepts one, and
/// the trees again where one is read back.
pub(crate) fn check_contract(
    operations: &[Operation],
    changes: &BTreeSet<ThreadId>,
    started: impl Fn(ThreadId) -> bool,
) -> Result<(), Error> {
    if let Some(thread) = operations
        .iter()
        .map(Operation::thread)
        .find(|thread| !changes.contains(thread))
    {
        return Err(Error::InvalidRecord {
            why: format!("thread {thread} is changed by an operation but not among the changes"),
        });
    }
    for thread in changes {
        let starts = operations.iter().any(|op| {
            matches!(op, Operation::Start { thread: t, .. } | Operation::Fork { thread: t, .. } if t == thread)
        });
        if !starts && !started(*thread) {
            return Err(Error::InvalidRecord {
                why: format!("no record started thread {thread}"),
            });
        }
    }
    Ok(())
}

impl Threads {
    /// No threads.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A thread, if it is loaded.
    #[must_use]
    pub fn get(&self, thread: ThreadId) -> Option<&Thread> {
        self.threads.get(&thread)
    }

    /// How many threads are loaded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.threads.len()
    }

    /// Whether no thread is loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.threads.is_empty()
    }

    /// The sequence of the last record these trees hold. Zero for none.
    #[must_use]
    pub fn applied(&self) -> u64 {
        self.applied
    }

    /// Whether `thread` has a record whose outcome is unknown
    /// ([`Error::Unknown`]): it refuses every further operation until the
    /// journal has been read back from the sequence answered, which
    /// [`Threads::catch_up`] does.
    #[must_use]
    pub fn unsettled(&self, thread: ThreadId) -> Option<u64> {
        self.unsettled.get(&thread).copied()
    }

    /// An item of any loaded thread, by its ID.
    #[must_use]
    pub fn item(&self, id: ItemId) -> Option<&Item> {
        let position = usize::try_from(id.position()).ok()?;
        self.threads.get(&id.thread())?.items.get(position)
    }

    /// The active branch of `thread`: its items from the root to the leaf.
    /// For a fork, the first part of the path is its origin's items.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownThread`] if the thread is not loaded;
    /// [`Error::NoSuchItem`] if a parent on the path is not loaded.
    pub fn active_branch(&self, thread: ThreadId) -> Result<Vec<&Item>, Error> {
        let leaf = self
            .get(thread)
            .ok_or(Error::UnknownThread { thread })?
            .leaf();
        let Some(leaf) = leaf else {
            return Ok(Vec::new());
        };
        self.path(leaf)?
            .iter()
            .map(|id| self.item(*id).ok_or(Error::NoSuchItem { item: *id }))
            .collect()
    }

    /// Whether `thread` may continue from `item`, or fork there: the item is
    /// one of the thread's own, or on the history the thread shares with its
    /// origin. The answer costs the same whatever the lengths of the histories
    /// on the path, and however many forks deep the item is.
    ///
    /// # Errors
    ///
    /// Why not: [`Error::UnknownThread`], [`Error::NoSuchItem`] or
    /// [`Error::NotVisible`].
    pub fn check_visible(&self, thread: ThreadId, item: ItemId) -> Result<(), Error> {
        match self.visibility(thread, item)? {
            Visibility::Own | Visibility::Shared => Ok(()),
            Visibility::Absent => Err(Error::NoSuchItem { item }),
            Visibility::Elsewhere => Err(Error::NotVisible { thread, item }),
        }
    }

    /// Whether a loaded fork's history runs through an item of `thread`: a
    /// fork of it, or of a thread whose history does. Such a thread must stay
    /// loaded while the fork does, since the fork reads its items where they
    /// are (the crate's README, "The thread model").
    #[must_use]
    pub fn is_shared(&self, thread: ThreadId) -> bool {
        self.threads
            .values()
            .filter(|model| model.id != thread)
            .any(|model| {
                let Some(mut current) = model.fork().map(|fork| fork.at) else {
                    return false;
                };
                while current.thread() != thread {
                    let Some(owner) = self.get(current.thread()) else {
                        return false;
                    };
                    let Some(at) = owner.own_position(current) else {
                        return false;
                    };
                    match owner.shared_parent_above(at) {
                        Some(parent) => current = parent,
                        None => return false,
                    }
                }
                true
            })
    }

    /// The IDs of the items from the root down to `leaf`.
    fn path(&self, leaf: ItemId) -> Result<Vec<ItemId>, Error> {
        let mut path = Vec::new();
        let mut current = Some(leaf);
        while let Some(id) = current {
            path.push(id);
            current = self.item(id).ok_or(Error::NoSuchItem { item: id })?.parent;
        }
        path.reverse();
        Ok(path)
    }

    /// Whether `item` is in `thread`'s history.
    fn visibility(&self, thread: ThreadId, item: ItemId) -> Result<Visibility, Error> {
        let model = self.get(thread).ok_or(Error::UnknownThread { thread })?;
        if item.thread() == thread {
            return Ok(if model.own_position(item).is_some() {
                Visibility::Own
            } else {
                Visibility::Absent
            });
        }
        // The history the thread shares: from its fork point up to the root,
        // through the threads that committed each part of it. The item has to
        // be the fork point or above it, in the thread that committed it; the
        // walk goes from fork to fork, never from item to item.
        let Some(mut current) = model.fork().map(|fork| fork.at) else {
            return Ok(self.loaded(item));
        };
        loop {
            let owner = self
                .get(current.thread())
                .ok_or(Error::NoSuchItem { item: current })?;
            let Some(at) = owner.own_position(current) else {
                return Err(Error::NoSuchItem { item: current });
            };
            if current.thread() == item.thread() {
                return Ok(match owner.own_position(item) {
                    Some(position) if owner.ancestry.ancestor_or_self(position, at) => {
                        Visibility::Shared
                    }
                    Some(_) => Visibility::Elsewhere,
                    None => Visibility::Absent,
                });
            }
            match owner.shared_parent_above(at) {
                Some(parent) => current = parent,
                None => return Ok(self.loaded(item)),
            }
        }
    }

    fn loaded(&self, item: ItemId) -> Visibility {
        if self.item(item).is_some() {
            Visibility::Elsewhere
        } else {
            Visibility::Absent
        }
    }

    /// Checks `operations` against the trees as they are, and says what the
    /// journal is to write: the revisions they were built against (each
    /// thread's, and for a fork the origin's too), the threads they change,
    /// the operations themselves and the call they answer. Nothing changes
    /// here; the journal is asked with the result ([`Journal::append`]) and
    /// the trees change only in [`Threads::finish`], once the journal has the
    /// record.
    ///
    /// The operations of one record are applied all or none, so each is
    /// checked as the ones before it in the record would have left the trees:
    /// an item may follow the item committed just before it in the same
    /// record, and a fork may be taken at that item. The checking copies only
    /// what the record touches, the threads it changes and the items it
    /// appends to them, so a record of several operations costs in proportion
    /// to that, whatever else the host holds.
    ///
    /// # Errors
    ///
    /// [`Error::Unsettled`] if a thread the record changes, or a fork's
    /// origin, has a record whose outcome is unknown;
    /// [`Error::UnknownThread`], [`Error::AlreadyStarted`],
    /// [`Error::NeedsParent`], [`Error::NoSuchItem`], [`Error::NotVisible`] or
    /// [`Error::PayloadTooDeep`] if an operation does not hold: nothing is
    /// written.
    pub fn prepare(
        &self,
        operations: &[Operation],
        call: Option<&Call>,
    ) -> Result<Prepared, Error> {
        for op in operations {
            self.settled(op)?;
        }
        let mut draft = Draft::new(self);
        for op in operations {
            draft.check(op)?;
        }
        let prepared = Prepared {
            expects: self.expectations(operations),
            changes: operations.iter().map(Operation::thread).collect(),
            operations: operations.to_vec(),
            call: call.cloned(),
        };
        // The changes contract holds by construction here: `changes` is the
        // operations' threads, and each operation was checked against a
        // thread that is there or that the record starts. It is checked all
        // the same, so that a record that breaks it is refused where it is
        // built.
        check_contract(&prepared.operations, &prepared.changes, |thread| {
            draft.exists(thread)
        })?;
        Ok(prepared)
    }

    /// Whether every thread the record depends on is settled.
    fn settled(&self, op: &Operation) -> Result<(), Error> {
        let origin = match op {
            Operation::Fork { origin, .. } => Some(*origin),
            _ => None,
        };
        for thread in [Some(op.thread()), origin].into_iter().flatten() {
            if let Some(since) = self.unsettled.get(&thread) {
                return Err(Error::Unsettled {
                    thread,
                    since: *since,
                });
            }
        }
        Ok(())
    }

    /// The revisions `operations` were built against: each one's thread's,
    /// and for a fork the origin's too, since the fork was decided from the
    /// origin's tree.
    fn expectations(&self, operations: &[Operation]) -> BTreeMap<ThreadId, u64> {
        let mut expects = BTreeMap::new();
        for op in operations {
            expects.insert(op.thread(), self.revision_of(op.thread()));
            if let Operation::Fork { origin, .. } = op {
                expects.insert(*origin, self.revision_of(*origin));
            }
        }
        expects
    }

    fn revision_of(&self, thread: ThreadId) -> u64 {
        self.get(thread).map_or(0, Thread::revision)
    }

    /// Prepares `operations`, writes them to `journal` as one record and
    /// applies what the journal says: nothing is in a tree that is not in the
    /// journal, and a record the journal already holds changes nothing.
    ///
    /// The trees and the journal are held across the await: this is for a
    /// host that owns both and no other task commits in between. A host that
    /// shares them uses the two phases, [`Threads::prepare`] and
    /// [`Threads::finish`], and releases the trees before the journal is
    /// awaited. Others may still have committed in between; then the record
    /// is read back with what came before it.
    ///
    /// # Errors
    ///
    /// What [`Threads::prepare`] answers: nothing is written. What
    /// [`Threads::finish`] answers.
    pub async fn commit<J: Journal>(
        &mut self,
        journal: &mut J,
        operations: &[Operation],
        call: Option<&Call>,
    ) -> Result<Committed, Error> {
        let prepared = self.prepare(operations, call)?;
        let reply = journal.append(&prepared).await;
        // Records were committed by others in between: the journal is read
        // back from what these trees hold, and the record applied with them.
        if let Ok(Reply::Written(record)) = &reply
            && record.sequence > self.applied + 1
        {
            let sequence = record.sequence;
            let applied = self.catch_up(journal).await?;
            return match applied.iter().find(|applied| applied.sequence == sequence) {
                Some(applied) => Ok(Committed::Written(applied.clone())),
                None => Err(Error::Store {
                    why: format!("record {sequence} is not in the journal after it was written"),
                }),
            };
        }
        self.finish(prepared, reply)
    }

    /// Applies the journal's answer to a record the trees prepared. A record
    /// the journal wrote is applied whole, once: if the trees hold it already,
    /// because [`Threads::catch_up`] got there first while the answer was on
    /// its way, nothing is applied again and the caller gets what the record
    /// did when it was applied. A record the journal already held changes
    /// nothing. A record whose outcome is unknown is not applied and leaves
    /// its threads refusing further operations until [`Threads::catch_up`].
    ///
    /// # Errors
    ///
    /// The journal's error, as it was; [`Error::Behind`] for a record that
    /// does not follow the ones these trees hold; [`Error::Corrupt`] for a
    /// written record that does not hold against the trees as they are, or
    /// that is not what these trees applied at its sequence.
    pub fn finish(
        &mut self,
        prepared: Prepared,
        reply: Result<Reply, Error>,
    ) -> Result<Committed, Error> {
        let Prepared { changes, .. } = prepared;
        match reply {
            Ok(Reply::Written(record)) => {
                if record.sequence > self.applied + 1 {
                    return Err(Error::Behind {
                        applied: self.applied,
                        sequence: record.sequence,
                    });
                }
                if record.sequence <= self.applied {
                    return Ok(Committed::Written(self.outcome_of(&record)?));
                }
                Ok(Committed::Written(self.apply_record(record)?))
            }
            Ok(Reply::Retained(record)) => Ok(Committed::Retained {
                sequence: record.sequence,
            }),
            Err(error @ Error::Unknown { .. }) => {
                // It may or may not be in the journal, after everything these
                // trees hold: reading back from there settles it.
                let since = self.applied;
                for thread in &changes {
                    self.unsettled.insert(*thread, since);
                }
                Err(error)
            }
            Err(error) => Err(error),
        }
    }

    /// What `record` did when these trees applied it, which they hold
    /// already: the items it appended, each at its position, and the
    /// revisions it gave. A record that is not what was applied at its
    /// sequence does not hold.
    fn outcome_of(&self, record: &Record) -> Result<Applied, Error> {
        let sequence = record.sequence;
        let invalid = |cause: Error| Error::Corrupt {
            sequence,
            cause: Box::new(cause),
        };
        let mut items = Vec::new();
        let mut appended: BTreeMap<ThreadId, usize> = BTreeMap::new();
        for op in &record.operations {
            let Operation::Append { thread, .. } = op else {
                continue;
            };
            let model = self.get(*thread).ok_or_else(|| {
                invalid(Error::Store {
                    why: format!("no thread {thread}"),
                })
            })?;
            // The record's appends to a thread are one run of positions.
            let committed = model.committed_range(sequence);
            let so_far = appended.entry(*thread).or_insert(0);
            let at = committed.start.saturating_add(*so_far);
            if at >= committed.end {
                return Err(invalid(Error::Store {
                    why: format!("record {sequence} did not append to thread {thread}"),
                }));
            }
            items.push(ItemId::new(*thread, position(at)));
            *so_far += 1;
        }
        for (thread, so_far) in appended {
            let committed = self
                .get(thread)
                .map_or(0, |model| model.committed_range(sequence).len());
            if committed != so_far {
                return Err(invalid(Error::Store {
                    why: format!(
                        "record {sequence} appended {committed} items to thread {thread}, not {so_far}"
                    ),
                }));
            }
        }
        Ok(Applied {
            sequence,
            time: record.time,
            items,
            revisions: record.revisions.clone(),
        })
    }

    /// Rebuilds every tree from the journal's records in sequence order, each
    /// checked against the trees as they stand: the same trees a host that
    /// committed them live holds.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] for a record that does not hold, with the sequence
    /// of the record; the journal's own errors otherwise.
    pub async fn replay<J: Journal>(journal: &J) -> Result<Self, Error> {
        let mut trees = Self::new();
        trees.catch_up(journal).await?;
        Ok(trees)
    }

    /// Applies what the journal holds that these trees do not, in sequence
    /// order and each checked whole against the trees as they stand before
    /// any of it is applied: the records after the last one applied and, while
    /// a thread's record's outcome is unknown, after that record too, so that
    /// it is applied if it is in the journal and is not if it is not. A thread
    /// is settled by it. Answers what was applied, in order.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] for a record that does not hold, with the sequence
    /// of the record; the journal's own errors otherwise. The records before
    /// it stay applied, and the threads stay as they were: a record that does
    /// not hold changes nothing, so reading again meets the same record and
    /// answers the same error.
    pub async fn catch_up<J: Journal>(&mut self, journal: &J) -> Result<Vec<Applied>, Error> {
        // Past the earliest uncertain record, what was applied while a thread
        // was unsettled is known: it is skipped.
        let since = self
            .unsettled
            .values()
            .copied()
            .min()
            .unwrap_or(self.applied);
        let mut applied = Vec::new();
        for record in journal.replay(since).await? {
            if self.past.contains(&record.sequence) {
                continue;
            }
            applied.push(self.apply_record(record)?);
        }
        self.unsettled.clear();
        self.past.clear();
        Ok(applied)
    }

    /// Applies one record these trees do not hold yet. The whole of it is
    /// checked first, every operation against the trees as the ones before it
    /// in the record leave them and every revision against a thread that is
    /// started, and only then is any of it applied: a record that does not
    /// hold changes nothing, so the trees are exactly as they were and the
    /// next reading meets the same record.
    fn apply_record(&mut self, record: Record) -> Result<Applied, Error> {
        let sequence = record.sequence;
        let invalid = |cause: Error| Error::Corrupt {
            sequence,
            cause: Box::new(cause),
        };
        let mut draft = Draft::new(self);
        for op in &record.operations {
            draft.check(op).map_err(invalid)?;
        }
        let changes: BTreeSet<ThreadId> = record.revisions.keys().copied().collect();
        check_contract(&record.operations, &changes, |thread| draft.exists(thread))
            .map_err(invalid)?;
        drop(draft);
        let items = self
            .publish(&record.operations, sequence)
            .map_err(invalid)?;
        // Every thread of the revisions is there: the contract said so.
        for (thread, revision) in &record.revisions {
            if let Some(model) = self.threads.get_mut(thread) {
                model.revision = *revision;
            }
        }
        self.applied = self.applied.max(sequence);
        if !self.unsettled.is_empty() {
            self.past.insert(sequence);
        }
        Ok(Applied {
            sequence,
            time: record.time,
            items,
            revisions: record.revisions,
        })
    }

    /// Applies a checked record to the trees, every operation in order as the
    /// draft took it, each item numbered as it was there. Nothing here can
    /// fail once the operations were checked; the error is the path of an
    /// operation on a thread that is not there, which no checked record has.
    fn publish(&mut self, operations: &[Operation], sequence: u64) -> Result<Vec<ItemId>, Error> {
        let mut items = Vec::new();
        for op in operations {
            items.extend(self.apply(op, sequence)?);
        }
        Ok(items)
    }

    /// Carries out an operation that holds against the trees as they are. The
    /// thread's revision is not touched: the record's gives it. The item, if
    /// one is appended, is the record's `sequence`.
    fn apply(&mut self, op: &Operation, sequence: u64) -> Result<Option<ItemId>, Error> {
        match op {
            Operation::Start {
                thread,
                profile,
                folder,
            } => {
                self.threads.insert(
                    *thread,
                    Thread {
                        id: *thread,
                        profile: profile.clone(),
                        folder: folder.clone(),
                        fork: None,
                        items: Vec::new(),
                        leaf: None,
                        revision: 0,
                        ancestry: Ancestry::default(),
                        committed_in: Vec::new(),
                    },
                );
                Ok(None)
            }
            Operation::Fork {
                thread,
                origin,
                at,
                profile,
                folder,
            } => {
                self.threads.insert(
                    *thread,
                    Thread {
                        id: *thread,
                        profile: profile.clone(),
                        folder: folder.clone(),
                        fork: Some(Fork {
                            origin: *origin,
                            at: *at,
                        }),
                        items: Vec::new(),
                        leaf: Some(*at),
                        revision: 0,
                        ancestry: Ancestry::default(),
                        committed_in: Vec::new(),
                    },
                );
                Ok(None)
            }
            Operation::Append {
                thread,
                parent,
                origin,
                kind,
                ..
            } => {
                let own_parent = parent
                    .filter(|parent| parent.thread() == *thread)
                    .map(ItemId::position);
                let model = self
                    .threads
                    .get_mut(thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?;
                // A thread holds fewer than 2^64 items.
                let position = position(model.items.len());
                let id = ItemId::new(*thread, position);
                model.items.push(Item {
                    id,
                    parent: *parent,
                    origin: origin.clone(),
                    body: kind.clone(),
                });
                model.ancestry.push(own_parent);
                model.committed_in.push(sequence);
                model.leaf = Some(id);
                Ok(Some(id))
            }
            Operation::Branch { thread, to } => {
                let model = self
                    .threads
                    .get_mut(thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?;
                model.leaf = Some(*to);
                Ok(None)
            }
        }
    }
}

/// Where an own item of a thread on its way through a record is: one the
/// forest holds, or one the record appends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// An item the forest holds: its position.
    Live(usize),
    /// An item the record appends: its index among the record's appends to
    /// the thread.
    New(usize),
}

/// An item a record appends to a thread: where it hangs in the thread's own
/// tree, so that later operations of the record can be checked against it as
/// if it were committed.
#[derive(Debug, Clone, Copy)]
struct Appended {
    /// The item it continues.
    parent: Option<ItemId>,
    /// Its own parent, if that is one of the thread's own items.
    own_parent: Option<u64>,
    /// Its depth below the first own item of its tree, and that first item.
    depth: u64,
    root: u64,
}

/// A thread as the record leaves it so far: what the record added to a thread
/// of the forest, or a thread the record started.
#[derive(Debug)]
enum DraftThread<'a> {
    /// A thread of the forest, with what the record adds to it.
    Existing {
        live: &'a Thread,
        leaf: Option<ItemId>,
        appended: Vec<Appended>,
    },
    /// A thread the record starts or forks, with what it adds to it. Its
    /// profile and folder stay in its operation, which publishes them.
    Fresh {
        fork: Option<Fork>,
        leaf: Option<ItemId>,
        appended: Vec<Appended>,
    },
}

impl<'a> DraftThread<'a> {
    /// How many own items the thread had before the record.
    fn before(&self) -> usize {
        match self {
            Self::Existing { live, .. } => live.items.len(),
            Self::Fresh { .. } => 0,
        }
    }

    /// How many own items it has as the record leaves it.
    fn len(&self) -> usize {
        self.before() + self.appended().len()
    }

    fn appended(&self) -> &[Appended] {
        match self {
            Self::Existing { appended, .. } | Self::Fresh { appended, .. } => appended,
        }
    }

    fn appended_mut(&mut self) -> &mut Vec<Appended> {
        match self {
            Self::Existing { appended, .. } | Self::Fresh { appended, .. } => appended,
        }
    }

    fn leaf(&self) -> Option<ItemId> {
        match self {
            Self::Existing { leaf, .. } | Self::Fresh { leaf, .. } => *leaf,
        }
    }

    fn set_leaf(&mut self, to: Option<ItemId>) {
        match self {
            Self::Existing { leaf, .. } | Self::Fresh { leaf, .. } => *leaf = to,
        }
    }

    fn fork(&self) -> Option<Fork> {
        match self {
            Self::Existing { live, .. } => live.fork,
            Self::Fresh { fork, .. } => *fork,
        }
    }

    /// Where own position `position` is, if the thread has it as the record
    /// leaves it.
    fn place(&self, position: u64) -> Option<Place> {
        let position = usize::try_from(position).ok()?;
        match self {
            Self::Existing { live, appended, .. } => {
                if position < live.items.len() {
                    Some(Place::Live(position))
                } else {
                    (position - live.items.len() < appended.len())
                        .then(|| Place::New(position - live.items.len()))
                }
            }
            Self::Fresh { appended, .. } => {
                (position < appended.len()).then_some(Place::New(position))
            }
        }
    }

    /// The item `place` continues.
    fn parent(&self, place: Place) -> Option<ItemId> {
        match (self, place) {
            (Self::Existing { live, .. }, Place::Live(p)) => live.items[p].parent,
            (_, Place::New(i)) => self.appended().get(i).and_then(|item| item.parent),
            (Self::Fresh { .. }, Place::Live(_)) => None,
        }
    }

    /// The own parent of `place`, if it is one of the thread's own items.
    fn own_parent(&self, place: Place) -> Option<u64> {
        match (self, place) {
            (Self::Existing { live, .. }, Place::Live(p)) => {
                let parent = live.ancestry.parent[p];
                (parent != NO_PARENT).then_some(parent)
            }
            (_, Place::New(i)) => self.appended().get(i).and_then(|item| item.own_parent),
            (Self::Fresh { .. }, Place::Live(_)) => None,
        }
    }

    /// The depth of `place` below the first own item of its tree, and that
    /// first item.
    fn depth_root(&self, place: Place) -> (u64, u64) {
        match (self, place) {
            (Self::Existing { live, .. }, Place::Live(p)) => {
                (live.ancestry.depth[p], live.ancestry.root[p])
            }
            (_, Place::New(i)) => self
                .appended()
                .get(i)
                .map_or((0, 0), |item| (item.depth, item.root)),
            (Self::Fresh { .. }, Place::Live(_)) => (0, 0),
        }
    }
}

/// A thread as the record leaves it so far: one of the forest, or a draft of
/// one the record touches.
#[derive(Debug, Clone, Copy)]
enum View<'d, 'a> {
    Live(&'a Thread),
    Draft(&'d DraftThread<'a>),
}

impl View<'_, '_> {
    fn leaf(&self) -> Option<ItemId> {
        match self {
            Self::Live(live) => live.leaf,
            Self::Draft(draft) => draft.leaf(),
        }
    }

    fn fork(&self) -> Option<Fork> {
        match self {
            Self::Live(live) => live.fork,
            Self::Draft(draft) => draft.fork(),
        }
    }

    /// Where own position `position` is, if the thread has it.
    fn place(&self, position: u64) -> Option<Place> {
        match self {
            Self::Live(live) => usize::try_from(position)
                .ok()
                .filter(|p| *p < live.items.len())
                .map(Place::Live),
            Self::Draft(draft) => draft.place(position),
        }
    }

    /// The item `place` continues.
    fn parent(&self, place: Place) -> Option<ItemId> {
        match (self, place) {
            (Self::Live(live), Place::Live(p)) => live.items[p].parent,
            (Self::Draft(draft), place) => draft.parent(place),
            (Self::Live(_), Place::New(_)) => None,
        }
    }

    /// The own parent of `place`, if it is one of the thread's own items.
    fn own_parent(&self, place: Place) -> Option<u64> {
        match (self, place) {
            (Self::Live(live), Place::Live(p)) => {
                let parent = live.ancestry.parent[p];
                (parent != NO_PARENT).then_some(parent)
            }
            (Self::Draft(draft), place) => draft.own_parent(place),
            (Self::Live(_), Place::New(_)) => None,
        }
    }

    /// The depth of `place` below the first own item of its tree, and that
    /// first item.
    fn depth_root(&self, place: Place) -> Option<(u64, u64)> {
        match (self, place) {
            (Self::Live(live), Place::Live(p)) => {
                Some((live.ancestry.depth[p], live.ancestry.root[p]))
            }
            (Self::Draft(draft), place) => Some(draft.depth_root(place)),
            (Self::Live(_), Place::New(_)) => None,
        }
    }

    /// Whether `ancestor` is `of` itself or above it in the thread's own
    /// tree. Two items the forest holds take the indexed jumps; an item the
    /// record appends is lifted by its own parents until it reaches one the
    /// forest holds, and takes the jumps from there.
    fn ancestor_or_self(&self, ancestor: Place, of: Place) -> bool {
        if let (Self::Live(live), Place::Live(a), Place::Live(o)) = (self, ancestor, of) {
            return live.ancestry.ancestor_or_self(a as u64, o as u64);
        }
        let mut of = of;
        loop {
            if of == ancestor {
                return true;
            }
            match of {
                // An item the record appends is never above one the forest
                // holds.
                Place::Live(o) => {
                    return match (self, ancestor) {
                        (Self::Live(live), Place::Live(a)) => {
                            live.ancestry.ancestor_or_self(a as u64, o as u64)
                        }
                        (Self::Draft(draft), Place::Live(a)) => draft
                            .existing()
                            .is_some_and(|live| live.ancestry.ancestor_or_self(a as u64, o as u64)),
                        (_, Place::New(_)) => false,
                    };
                }
                Place::New(_) => {
                    let Some(parent) = self.own_parent(of) else {
                        return false;
                    };
                    let Some(place) = self.place(parent) else {
                        return false;
                    };
                    of = place;
                }
            }
        }
    }

    /// The item above the first own item of `at`'s tree: an item of another
    /// thread, the next one up a fork's history, or `None` for a tree that
    /// starts with no history.
    fn shared_parent_above(&self, at: Place) -> Option<ItemId> {
        let (_, root) = self.depth_root(at)?;
        self.place(root).and_then(|root| self.parent(root))
    }
}

impl<'a> DraftThread<'a> {
    /// The thread of the forest this is a draft of.
    fn existing(&self) -> Option<&'a Thread> {
        match self {
            Self::Existing { live, .. } => Some(live),
            Self::Fresh { .. } => None,
        }
    }
}

/// A record on its way into the trees: checked whole against the trees as its
/// own earlier operations would leave them, and applied whole or not at all.
///
/// It copies only what the record touches: the threads it changes, and of
/// those only what it adds to them, never an item they already hold. So
/// checking a record costs in proportion to what the record touches, whatever
/// else the host holds. Nothing live changes until [`Threads::publish`],
/// which cannot fail once every operation was checked.
#[derive(Debug)]
struct Draft<'a> {
    /// The trees as they are.
    forest: &'a Threads,
    /// The threads the record touches, as its earlier operations leave them.
    threads: BTreeMap<ThreadId, DraftThread<'a>>,
}

impl<'a> Draft<'a> {
    fn new(forest: &'a Threads) -> Self {
        Self {
            forest,
            threads: BTreeMap::new(),
        }
    }

    /// The thread as the record leaves it so far: a draft of it if the record
    /// touches it, else the forest's.
    fn get(&self, thread: ThreadId) -> Option<View<'_, 'a>> {
        match self.threads.get(&thread) {
            Some(draft) => Some(View::Draft(draft)),
            None => self.forest.get(thread).map(View::Live),
        }
    }

    fn exists(&self, thread: ThreadId) -> bool {
        self.get(thread).is_some()
    }

    /// The draft of a thread the record appends to or continues: one it
    /// already has, the forest's thread, or one the record started. `None`
    /// if neither the forest nor the record has it, which no checked
    /// operation does.
    fn entry(&mut self, thread: ThreadId) -> Option<&mut DraftThread<'a>> {
        if !self.threads.contains_key(&thread) {
            let live = self.forest.get(thread)?;
            let existing = DraftThread::Existing {
                live,
                leaf: live.leaf,
                appended: Vec::new(),
            };
            self.threads.insert(thread, existing);
        }
        self.threads.get_mut(&thread)
    }

    /// Whether `item` is in `thread`'s history, as the record leaves the
    /// trees: the same walk as [`Threads::visibility`], over the forest and
    /// the draft together.
    fn visibility(&self, thread: ThreadId, item: ItemId) -> Result<Visibility, Error> {
        let view = self.get(thread).ok_or(Error::UnknownThread { thread })?;
        if item.thread() == thread {
            return Ok(if view.place(item.position()).is_some() {
                Visibility::Own
            } else {
                Visibility::Absent
            });
        }
        let Some(mut current) = view.fork().map(|fork| fork.at) else {
            return Ok(self.loaded(item));
        };
        loop {
            let owner = current.thread();
            let view = self.get(owner).ok_or(Error::NoSuchItem { item: current })?;
            let Some(at) = view.place(current.position()) else {
                return Err(Error::NoSuchItem { item: current });
            };
            if owner == item.thread() {
                return Ok(match view.place(item.position()) {
                    Some(position) if view.ancestor_or_self(position, at) => Visibility::Shared,
                    Some(_) => Visibility::Elsewhere,
                    None => Visibility::Absent,
                });
            }
            match view.shared_parent_above(at) {
                Some(parent) => current = parent,
                None => return Ok(self.loaded(item)),
            }
        }
    }

    /// Whether an item is loaded in any thread, as the record leaves them.
    fn loaded(&self, item: ItemId) -> Visibility {
        if self
            .get(item.thread())
            .is_some_and(|view| view.place(item.position()).is_some())
        {
            Visibility::Elsewhere
        } else {
            Visibility::Absent
        }
    }

    fn check_visible(&self, thread: ThreadId, item: ItemId) -> Result<(), Error> {
        match self.visibility(thread, item)? {
            Visibility::Own | Visibility::Shared => Ok(()),
            Visibility::Absent => Err(Error::NoSuchItem { item }),
            Visibility::Elsewhere => Err(Error::NotVisible { thread, item }),
        }
    }

    /// Whether `op` holds against the trees as the record's earlier
    /// operations leave them, and, if it does, takes it into the draft.
    fn check(&mut self, op: &Operation) -> Result<(), Error> {
        let thread = op.thread();
        match op {
            Operation::Start { .. } | Operation::Fork { .. } if self.exists(thread) => {
                return Err(Error::AlreadyStarted { thread });
            }
            Operation::Append { .. } | Operation::Branch { .. } if !self.exists(thread) => {
                return Err(Error::UnknownThread { thread });
            }
            _ => {}
        }
        match op {
            Operation::Start { .. } => {}
            Operation::Fork { origin, at, .. } => self.check_visible(*origin, *at)?,
            Operation::Append {
                thread,
                parent,
                kind,
                ..
            } => {
                let has_history = self.get(*thread).is_some_and(|view| view.leaf().is_some());
                match parent {
                    None if !has_history => {}
                    None => return Err(Error::NeedsParent { thread: *thread }),
                    Some(parent) => self.check_visible(*thread, *parent)?,
                }
                // What the journal could not read back is never written.
                if value_depth(kind) > MAX_VALUE_DEPTH {
                    return Err(Error::PayloadTooDeep {
                        thread: *thread,
                        limit: MAX_VALUE_DEPTH,
                    });
                }
            }
            Operation::Branch { thread, to } => self.check_visible(*thread, *to)?,
        }
        self.record(op)
    }

    /// Takes a checked operation into the draft. The error is the path of an
    /// operation on a thread that is not there, which no checked operation
    /// is.
    fn record(&mut self, op: &Operation) -> Result<(), Error> {
        match op {
            Operation::Start { thread, .. } => {
                self.threads.insert(
                    *thread,
                    DraftThread::Fresh {
                        fork: None,
                        leaf: None,
                        appended: Vec::new(),
                    },
                );
                Ok(())
            }
            Operation::Fork {
                thread, origin, at, ..
            } => {
                self.threads.insert(
                    *thread,
                    DraftThread::Fresh {
                        fork: Some(Fork {
                            origin: *origin,
                            at: *at,
                        }),
                        leaf: Some(*at),
                        appended: Vec::new(),
                    },
                );
                Ok(())
            }
            Operation::Append { thread, parent, .. } => {
                let entry = self
                    .entry(*thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?;
                // A thread holds fewer than 2^64 items.
                let position = position(entry.len());
                let own_parent = parent
                    .filter(|parent| parent.thread() == *thread)
                    .map(ItemId::position);
                let (depth, root) = own_parent.and_then(|parent| entry.place(parent)).map_or(
                    (0, position),
                    |parent| {
                        let (depth, root) = entry.depth_root(parent);
                        (depth + 1, root)
                    },
                );
                entry.appended_mut().push(Appended {
                    parent: *parent,
                    own_parent,
                    depth,
                    root,
                });
                entry.set_leaf(Some(ItemId::new(*thread, position)));
                Ok(())
            }
            Operation::Branch { thread, to } => {
                self.entry(*thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?
                    .set_leaf(Some(*to));
                Ok(())
            }
        }
    }
}

/// How deep the values of a known kind nest. An item of a kind this build does
/// not know is kept as its text and counts as nothing.
fn value_depth(kind: &ItemKind) -> usize {
    let ItemKind::ToolCall(call) = kind else {
        return 0;
    };
    let result = match &call.state {
        seam_proto::item::ToolState::Completed { result } => depth(result),
        _ => 0,
    };
    depth(&call.arguments).max(result)
}

/// How many arrays and objects a value nests, counted without recursing, so
/// that a value built deep does not overflow the stack here.
fn depth(value: &Value) -> usize {
    let mut deepest = 0;
    let mut stack = vec![(value, 1_usize)];
    while let Some((value, at)) = stack.pop() {
        match value {
            Value::Array(items) => {
                deepest = deepest.max(at);
                stack.extend(items.iter().map(|item| (item, at + 1)));
            }
            Value::Object(fields) => {
                deepest = deepest.max(at);
                stack.extend(fields.values().map(|item| (item, at + 1)));
            }
            _ => {}
        }
    }
    deepest
}
