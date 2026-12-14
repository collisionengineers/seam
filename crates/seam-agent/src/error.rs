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
    /// The journal refused the record: a thread it was built against is at
    /// another revision than the one named for it, below or above. Read the
    /// journal again and decide again.
    #[error("thread {thread} is at revision {current}, not the expected one")]
    Conflict {
        /// The thread that changed.
        thread: ThreadId,
        /// Its revision now.
        current: u64,
    },
    /// The record came under a key the journal had retained for another
    /// request. Nothing is written.
    #[error("idempotency key {key} was used with another request")]
    KeyReused {
        /// The key, as the caller sent it.
        key: String,
    },
    /// The record does not hold together: an operation's thread is not among
    /// the record's changes, or its changes name a thread that nothing
    /// started. The trees build no such record and refuse one before the
    /// journal is asked; a journal refuses one before anything is written.
    /// Read back, it is [`Error::Corrupt`] at its sequence.
    #[error("the record does not hold together: {why}")]
    InvalidRecord {
        /// What is wrong with it.
        why: String,
    },
    /// The journal could not say whether the record is durable: it may or
    /// may not be in the journal. Every thread the record changes refuses
    /// further operations ([`Error::Unsettled`]) until the journal has been
    /// read back from there.
    #[error("the outcome of the record is unknown: {why}")]
    Unknown {
        /// What went wrong.
        why: String,
    },
    /// The thread has a record whose outcome is unknown ([`Error::Unknown`]):
    /// it refuses every further operation, and no fork is taken from it,
    /// until the journal has been read back from sequence `since`
    /// ([`crate::tree::Threads::catch_up`]), which settles it. Other threads
    /// go on.
    #[error(
        "thread {thread} has a record whose outcome is unknown: read the journal back from sequence {since} before committing to it again"
    )]
    Unsettled {
        /// The thread that waits.
        thread: ThreadId,
        /// The sequence after which the record would be.
        since: u64,
    },
    /// The journal answered with a record that does not follow the ones
    /// these trees hold: others were committed in between, which these
    /// trees cannot know. The record is in the journal;
    /// [`crate::tree::Threads::catch_up`] applies it with what came before
    /// it.
    #[error(
        "the journal wrote record {sequence}, but these trees hold it up to {applied}: read the rest back"
    )]
    Behind {
        /// The last sequence these trees hold.
        applied: u64,
        /// The sequence the journal answered with.
        sequence: u64,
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
