//! The agent core of Seam: threads, the loop, tools, context and compaction
//! (`plans/areas/14-agent-core.md`).
//!
//! So far: the thread model. A thread is a tree of immutable
//! [`seam_proto::item::Item`]s. [`Operation`] is what the journal holds for a
//! tree, [`Journal`] is where it goes, and [`Threads`] is every tree of one
//! host, changed only through [`Threads::commit`]: an operation that does not
//! hold against the trees is refused before anything is written, and a tree
//! changes only after the journal has the record.
//!
//! This crate depends on a trait for the journal, never on the store or the
//! node, so that `seam exec` and tests can host it. It does no I/O.

mod error;
pub mod journal;
pub mod operation;
pub mod tree;

pub use error::Error;
pub use journal::{Journal, MemoryJournal, Record, Reply};
pub use operation::Operation;
pub use tree::{Applied, Committed, Fork, MAX_VALUE_DEPTH, Thread, Threads};
