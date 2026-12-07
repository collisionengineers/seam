//! The thread model: each thread's own items, its place among forks, and the
//! operations that change it.

use std::collections::{BTreeMap, BTreeSet};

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
/// builds the same trees from the journal again.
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
    /// The journal wrote its record and the trees changed.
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
    /// a record of one operation, the common case, against the trees as they
    /// are; a record of several, against a copy of them that takes the
    /// operations one by one.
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
        // Checked before anything is copied: an item that nests too deep to
        // be read back nests too deep to be cloned one level at a time.
        match operations {
            [] => {}
            [op] => self.check(op)?,
            _ => {
                let mut scratch = self.clone();
                for op in operations {
                    scratch.check(op)?;
                    scratch.apply(op).map_err(|why| Error::Store {
                        why: why.to_string(),
                    })?;
                }
            }
        }
        Ok(Prepared {
            expects: self.expectations(operations),
            changes: operations.iter().map(Operation::thread).collect(),
            operations: operations.to_vec(),
            call: call.cloned(),
        })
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
    /// the journal wrote is applied whole; one it already held changes
    /// nothing; a record whose outcome is unknown is not applied and leaves
    /// its threads refusing further operations until
    /// [`Threads::catch_up`].
    ///
    /// # Errors
    ///
    /// The journal's error, as it was; [`Error::Behind`] for a record that
    /// does not follow the ones these trees hold; [`Error::Corrupt`] for a
    /// written record that does not hold against the trees as they are.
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
    /// order and each checked against the trees as they stand: the records
    /// after the last one applied and, while a thread's record's outcome is
    /// unknown, after that record too, so that it is applied if it is in the
    /// journal and is not if it is not. A thread is settled by it. Answers
    /// what was applied, in order.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] for a record that does not hold, with the sequence
    /// of the record; the journal's own errors otherwise. The records before
    /// it stay applied, and the threads stay as they were.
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

    /// Applies one record these trees do not hold yet: each of its operations
    /// checked against the trees as they stand, then carried out; then the
    /// revisions it gives.
    fn apply_record(&mut self, record: Record) -> Result<Applied, Error> {
        let sequence = record.sequence;
        let invalid = |cause: Error| Error::Corrupt {
            sequence,
            cause: Box::new(cause),
        };
        for thread in record.operations.iter().map(Operation::thread) {
            if !record.revisions.contains_key(&thread) {
                return Err(invalid(Error::Store {
                    why: format!("thread {thread} is changed but has no revision"),
                }));
            }
        }
        let mut items = Vec::new();
        for op in &record.operations {
            self.check(op).map_err(invalid)?;
            items.extend(self.apply(op).map_err(invalid)?);
        }
        for (thread, revision) in &record.revisions {
            match self.threads.get_mut(thread) {
                Some(model) => model.revision = *revision,
                None => {
                    return Err(invalid(Error::Store {
                        why: format!("no record started thread {thread}"),
                    }));
                }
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

    /// Whether `op` holds against the trees as they are.
    fn check(&self, op: &Operation) -> Result<(), Error> {
        match op {
            Operation::Start { thread, .. } | Operation::Fork { thread, .. } => {
                if self.threads.contains_key(thread) {
                    return Err(Error::AlreadyStarted { thread: *thread });
                }
            }
            Operation::Append { thread, .. } | Operation::Branch { thread, .. } => {
                if !self.threads.contains_key(thread) {
                    return Err(Error::UnknownThread { thread: *thread });
                }
            }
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
                let model = self
                    .get(*thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?;
                match parent {
                    None if model.leaf().is_none() => {}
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
        Ok(())
    }

    /// Carries out an operation that holds against the trees as they are. The
    /// thread's revision is not touched: the record's gives it.
    fn apply(&mut self, op: &Operation) -> Result<Option<ItemId>, Error> {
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
                // A thread holds fewer than 2^64 items.
                let position = position(self.items_len(*thread));
                let id = ItemId::new(*thread, position);
                let own_parent = parent
                    .filter(|parent| parent.thread() == *thread)
                    .map(ItemId::position);
                let model = self
                    .threads
                    .get_mut(thread)
                    .ok_or(Error::UnknownThread { thread: *thread })?;
                model.items.push(Item {
                    id,
                    parent: *parent,
                    origin: origin.clone(),
                    body: kind.clone(),
                });
                model.ancestry.push(own_parent);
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

    fn items_len(&self, thread: ThreadId) -> usize {
        self.get(thread).map_or(0, |model| model.items.len())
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
