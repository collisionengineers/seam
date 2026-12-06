//! The node's append-only journal and single committer.

mod committer;
mod files;
mod journal;

use std::{io, path::PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub use committer::{Committer, Proposer};
pub use journal::scan;

/// A proposed change to one object.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Identifier of the object that changes.
    pub object: String,
    /// Name of the change.
    pub kind: String,
    /// Data for the change.
    pub payload: Value,
}

/// A change ordered by the committer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Journal sequence of the commit containing this event.
    pub seq: u64,
    /// Commit time in milliseconds since the Unix epoch.
    pub time: u64,
    /// Identifier of the object that changed.
    pub object: String,
    /// Name of the change.
    pub kind: String,
    /// Data for the change.
    pub payload: Value,
}

/// One atomic commit recovered from disk or published after sync.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// Consecutive node-wide commit sequence, starting at one.
    pub seq: u64,
    /// Node incarnation supplied by the caller that opens the committer.
    pub incarnation: u64,
    /// Commit time in milliseconds since the Unix epoch.
    pub time: u64,
    /// Changes delivered in this order at this journal sequence.
    pub events: Vec<Event>,
}

/// The durable changes to make if the expected revisions still match.
#[derive(Debug)]
pub struct Proposal {
    /// Revisions read while deciding the change, including every object it changes.
    ///
    /// An object with no committed changes has revision zero. Each commit affecting it
    /// increases its revision by one.
    pub expects: std::collections::BTreeMap<String, u64>,
    /// One or more changes to commit atomically, in order.
    pub events: Vec<Change>,
}

/// A proposal rejection, journal format error, or I/O failure.
#[derive(Debug, Error)]
pub enum Error {
    /// An object changed after the caller read it.
    #[error("conflict on {object}: current revision {current}")]
    Conflict {
        /// Object whose expected revision failed.
        object: String,
        /// Revision at the point the proposal was checked.
        current: u64,
    },
    /// The proposal cannot form a valid commit.
    #[error("invalid proposal: {0}")]
    InvalidProposal(&'static str),
    /// No sequence number remains.
    #[error("journal sequence exhausted")]
    SequenceExhausted,
    /// The system time cannot be represented as a journal timestamp.
    #[error("system time is outside the journal timestamp range")]
    Clock,
    /// The committer is no longer accepting mutations.
    #[error("store_fault: committer unavailable")]
    StoreFault,
    /// The segment filename is invalid.
    #[error("invalid journal segment name: {}", .0.display())]
    SegmentName(PathBuf),
    /// An earlier segment is missing.
    #[error("missing journal segment {expected:08} before {found:08}")]
    SegmentGap {
        /// First missing segment number.
        expected: u64,
        /// First segment found after the gap.
        found: u64,
    },
    /// A record failed validation. The scanner stopped at its start.
    #[error("segment {segment:08}, byte {offset}: {reason}")]
    InvalidRecord {
        /// Segment number containing the error.
        segment: u64,
        /// Byte offset of the start of the invalid record.
        offset: u64,
        /// The failed format check.
        reason: &'static str,
    },
    /// Failure serializing a record.
    #[error("encoding journal record: {0}")]
    Encode(#[from] serde_json::Error),
    /// Failure opening, reading, writing or syncing the journal.
    #[error("journal I/O: {0}")]
    Io(#[from] io::Error),
}
