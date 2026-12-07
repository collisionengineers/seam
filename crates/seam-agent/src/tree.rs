//! The thread model: each thread's own items, its place among forks, and the
//! operations that change it.

use std::collections::BTreeMap;

use seam_base::ThreadId;
use seam_proto::item::{Item, ItemId, ItemKind};
use serde_json::Value;

use crate::error::Error;
use crate::journal::{Journal, Reply};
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
    /// How many journal records have changed this thread.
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

    /// How many journal records have changed this thread. The thread's next
    /// operation is built against this revision.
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
/// A tree changes only through [`Threads::commit`], after the journal has the
/// record; [`Threads::replay`] builds the same trees from the journal again.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Threads {
    threads: BTreeMap<ThreadId, Thread>,
}

/// What a committed operation did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// The journal sequence of the record.
    pub sequence: u64,
    /// The thread that changed.
    pub thread: ThreadId,
    /// The thread's revision now: what its next operation is built against.
    pub revision: u64,
    /// The item an append committed, with the ID the thread gave it.
    pub item: Option<ItemId>,
}

/// What became of an operation [`Threads::commit`] accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    /// The journal wrote its record and the trees changed.
    Written(Applied),
    /// The journal already held the operation, under a key it keeps, and
    /// answered with the sequence of that record. Nothing was written and the
    /// trees did not change: they hold that record if they were built from the
    /// journal since it was written, or wrote it themselves.
    Retained {
        /// The sequence of the record that already holds the operation.
        sequence: u64,
    },
}

/// What an operation does once it holds. [`Threads::plan`] makes it against
/// the trees as they are; [`Threads::apply`] carries it out after the journal
/// has the record.
#[derive(Debug)]
enum Plan<'a> {
    Start {
        thread: ThreadId,
        profile: &'a str,
        folder: &'a str,
    },
    Fork {
        thread: ThreadId,
        origin: ThreadId,
        at: ItemId,
        profile: &'a str,
        folder: &'a str,
    },
    Append {
        item: Item,
    },
    Branch {
        thread: ThreadId,
        to: ItemId,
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

    /// Checks `op` against the trees as they are, commits it to `journal`, and
    /// only then changes the tree: nothing is in a tree that is not in the
    /// journal. An operation the journal already holds changes nothing.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownThread`], [`Error::AlreadyStarted`],
    /// [`Error::NeedsParent`], [`Error::NoSuchItem`], [`Error::NotVisible`] or
    /// [`Error::PayloadTooDeep`] if the operation does not hold against the
    /// trees: nothing is written. [`Error::Conflict`] or [`Error::Store`] from
    /// the journal: nothing changes.
    pub fn commit<J: Journal>(
        &mut self,
        journal: &mut J,
        op: &Operation,
    ) -> Result<Committed, Error> {
        let plan = self.plan(op)?;
        let expects = self.expectations(op);
        match journal.append(&expects, op)? {
            Reply::Written(sequence) => Ok(Committed::Written(self.apply(plan, sequence)?)),
            Reply::Retained(sequence) => Ok(Committed::Retained { sequence }),
        }
    }

    /// Rebuilds every tree from the journal's records in sequence order, each
    /// checked against the trees as they stand.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] for a record that does not hold, with the sequence
    /// of the record; the journal's own errors otherwise.
    pub fn replay<J: Journal>(journal: &mut J) -> Result<Self, Error> {
        let mut trees = Self::new();
        for record in journal.replay()? {
            let sequence = record.sequence;
            let plan = trees
                .plan(&record.operation)
                .map_err(|cause| Error::Corrupt {
                    sequence,
                    cause: Box::new(cause),
                })?;
            trees
                .apply(plan, sequence)
                .map_err(|cause| Error::Corrupt {
                    sequence,
                    cause: Box::new(cause),
                })?;
        }
        Ok(trees)
    }

    /// Whether `op` holds against the trees as they are, and what it will do.
    fn plan<'a>(&self, op: &'a Operation) -> Result<Plan<'a>, Error> {
        match op {
            Operation::Start {
                thread,
                profile,
                folder,
            } => {
                if self.threads.contains_key(thread) {
                    return Err(Error::AlreadyStarted { thread: *thread });
                }
                Ok(Plan::Start {
                    thread: *thread,
                    profile,
                    folder,
                })
            }
            Operation::Fork {
                thread,
                origin,
                at,
                profile,
                folder,
            } => {
                if self.threads.contains_key(thread) {
                    return Err(Error::AlreadyStarted { thread: *thread });
                }
                self.check_visible(*origin, *at)?;
                Ok(Plan::Fork {
                    thread: *thread,
                    origin: *origin,
                    at: *at,
                    profile,
                    folder,
                })
            }
            Operation::Append {
                thread,
                parent,
                origin,
                kind,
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
                // A thread holds fewer than 2^64 items.
                let position = position(model.items().len());
                Ok(Plan::Append {
                    item: Item {
                        id: ItemId::new(*thread, position),
                        parent: *parent,
                        origin: origin.clone(),
                        body: kind.clone(),
                    },
                })
            }
            Operation::Branch { thread, to } => {
                if self.get(*thread).is_none() {
                    return Err(Error::UnknownThread { thread: *thread });
                }
                self.check_visible(*thread, *to)?;
                Ok(Plan::Branch {
                    thread: *thread,
                    to: *to,
                })
            }
        }
    }

    /// The revisions `op` was built against: its thread's, and for a fork the
    /// origin's, since the fork was decided from the origin's tree.
    fn expectations(&self, op: &Operation) -> BTreeMap<ThreadId, u64> {
        let mut expects = BTreeMap::new();
        expects.insert(op.thread(), self.revision_of(op.thread()));
        if let Operation::Fork { origin, .. } = op {
            expects.insert(*origin, self.revision_of(*origin));
        }
        expects
    }

    fn revision_of(&self, thread: ThreadId) -> u64 {
        self.get(thread).map_or(0, Thread::revision)
    }

    /// Carries out a plan that holds, once its record is in the journal.
    fn apply(&mut self, plan: Plan<'_>, sequence: u64) -> Result<Applied, Error> {
        let (thread, item) = match plan {
            Plan::Start {
                thread,
                profile,
                folder,
            } => {
                self.threads.insert(
                    thread,
                    Thread {
                        id: thread,
                        profile: profile.to_owned(),
                        folder: folder.to_owned(),
                        fork: None,
                        items: Vec::new(),
                        leaf: None,
                        revision: 1,
                        ancestry: Ancestry::default(),
                    },
                );
                (thread, None)
            }
            Plan::Fork {
                thread,
                origin,
                at,
                profile,
                folder,
            } => {
                self.threads.insert(
                    thread,
                    Thread {
                        id: thread,
                        profile: profile.to_owned(),
                        folder: folder.to_owned(),
                        fork: Some(Fork { origin, at }),
                        items: Vec::new(),
                        leaf: Some(at),
                        revision: 1,
                        ancestry: Ancestry::default(),
                    },
                );
                (thread, None)
            }
            Plan::Append { item } => {
                let thread = item.id.thread();
                let id = item.id;
                let own_parent = item
                    .parent
                    .filter(|parent| parent.thread() == thread)
                    .map(ItemId::position);
                let model = self
                    .threads
                    .get_mut(&thread)
                    .ok_or(Error::UnknownThread { thread })?;
                model.items.push(item);
                model.ancestry.push(own_parent);
                model.leaf = Some(id);
                model.revision += 1;
                (thread, Some(id))
            }
            Plan::Branch { thread, to } => {
                let model = self
                    .threads
                    .get_mut(&thread)
                    .ok_or(Error::UnknownThread { thread })?;
                model.leaf = Some(to);
                model.revision += 1;
                (thread, None)
            }
        };
        Ok(Applied {
            sequence,
            thread,
            revision: self.revision_of(thread),
            item,
        })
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
