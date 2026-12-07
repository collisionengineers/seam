//! The agent core of Seam: threads, the loop, tools, context and compaction
//! (`plans/areas/14-agent-core.md`).
//!
//! So far: the thread model. A thread is a tree of immutable
//! [`seam_proto::item::Item`]s. [`Operation`] is what the journal holds for a
//! tree, [`Journal`] is where it goes, and [`Threads`] is every tree of one
//! host, changed only after the journal has the record: an operation that
//! does not hold against the trees is refused before anything is written
//! ([`Threads::prepare`]), and a record is applied as the journal gives it
//! back ([`Threads::finish`], [`Threads::catch_up`]).
//!
//! This crate depends on a trait for the journal, never on the store or the
//! node, so that `seam exec` and tests can host it. It does no I/O, and it
//! takes no asynchronous runtime: the journal's methods return futures, and
//! whoever awaits them supplies the waiting.

mod error;
pub mod journal;
pub mod operation;
pub mod tree;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use error::Error;
pub use journal::{Call, Journal, MemoryJournal, Prepared, Record, Reply};
pub use operation::Operation;
pub use tree::{Applied, Committed, Fork, MAX_VALUE_DEPTH, Thread, Threads};
