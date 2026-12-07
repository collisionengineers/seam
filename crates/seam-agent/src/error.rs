//! What can go wrong in this crate.

use seam_base::ThreadId;
use seam_proto::item::ItemId;

/// What can go wrong in this crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No thread with this ID is loaded: none was started here, or it is not
    /// in this forest.
    #[error("no thread {thread}")]
    UnknownThread {
        /// The thread that is not loaded.
        thread: ThreadId,
    },
    /// A thread with this ID is already started. An ID is never issued twice.
    #[error("thread {thread} is already started")]
    AlreadyStarted {
        /// The thread that exists.
        thread: ThreadId,
    },
    /// The thread already has a first item or a fork point, so a new item
    /// needs a parent.
    #[error("thread {thread} already has a first item: the new one needs a parent")]
    NeedsParent {
        /// The thread that is not empty.
        thread: ThreadId,
    },
    /// No item with this ID is loaded.
    #[error("no item {item}")]
    NoSuchItem {
        /// The item that is not loaded.
        item: ItemId,
    },
    /// The item exists, but it is not in this thread's history, so the thread
    /// may not continue from it or fork there.
    #[error("item {item} is not in the history of thread {thread}")]
    NotVisible {
        /// The thread that asked.
        thread: ThreadId,
        /// The item it asked about.
        item: ItemId,
    },
    /// The item's payload nests deeper than [`crate::tree::MAX_VALUE_DEPTH`]
    /// levels, which the journal could not read back. Nothing is written.
    #[error(
        "thread {thread}: the item's payload nests deeper than {limit} levels, which the journal could not read back"
    )]
    PayloadTooDeep {
        /// The thread that asked.
        thread: ThreadId,
        /// The limit.
        limit: usize,
    },
    /// The journal refused the operation: the thread is at another revision
    /// than the one the operation was built against. Read it again and decide
    /// again.
    #[error("thread {thread} is at revision {current}, not the expected one")]
    Conflict {
        /// The thread that changed.
        thread: ThreadId,
        /// Its revision now.
        current: u64,
    },
    /// A record read back from the journal does not hold against the records
    /// before it.
    #[error("journal record {sequence} does not hold against what came before it")]
    Corrupt {
        /// The sequence of the record.
        sequence: u64,
        /// Why it does not hold.
        #[source]
        cause: Box<dyn std::error::Error + Send + Sync>,
    },
    /// The journal could not be read or written.
    #[error("the journal could not be used: {why}")]
    Store {
        /// What went wrong.
        why: String,
    },
}
