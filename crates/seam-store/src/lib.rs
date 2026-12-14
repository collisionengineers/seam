//! The node's append-only journal and single committer.

mod blobs;
mod calls;
mod committer;
#[cfg(test)]
mod durability;
mod files;
mod journal;
mod recovery;

use std::{io, path::PathBuf};

use seam_proto::ErrorCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub use blobs::{BlobId, Blobs};
pub use calls::KEY_RETENTION;
pub use committer::{Committer, Proposer};
pub use journal::scan;
pub use recovery::{
    Damage, Opened, ReadOnly, Repaired, Report, Unreadable, examine, open, open_with_key_retention,
    repair, run_repair,
};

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

/// The caller's idempotency key within one authenticated principal and method.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CallKey {
    /// Caller-chosen key.
    pub key: String,
    /// Authenticated caller, supplied by the node.
    pub principal: String,
    /// Canonical protocol method name.
    pub method: String,
}

/// Metadata and result that commit atomically with the effects of a keyed call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyedCall {
    /// Scoped key for this call.
    #[serde(flatten)]
    pub scope: CallKey,
    /// Stable digest of the canonical request, supplied by the node.
    ///
    /// Digest only the method and parameters the caller sent, including any
    /// caller-supplied `expect`. Exclude values the node reads or generates
    /// while serving the call, such as observed revisions, timestamps, and IDs.
    pub fingerprint: String,
    /// Proposed result on submission and authoritative result after commit.
    pub result: Value,
}

impl KeyedCall {
    fn has_identity(&self) -> bool {
        !self.scope.key.is_empty()
            && !self.scope.principal.is_empty()
            && !self.scope.method.is_empty()
            && !self.fingerprint.is_empty()
    }
}

/// The result returned after a new commit or on replay of a retained key.
#[derive(Debug, Clone, PartialEq)]
pub struct CommitResult {
    /// Sequence of the original commit.
    pub seq: u64,
    /// The stored result of a keyed call. An unkeyed commit has no stored result.
    pub result: Option<Value>,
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
    /// Original call metadata and exact result for a keyed commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<KeyedCall>,
}

/// The durable changes to make if the expected revisions still match.
#[derive(Debug)]
pub struct Proposal {
    /// Revisions used to decide the change, including every object it changes.
    ///
    /// An object with no committed changes has revision zero. Each commit affecting it
    /// increases its revision by one. These expectations validate new calls.
    /// Any `expect` sent by the caller is fingerprinted as a request parameter.
    pub expects: std::collections::BTreeMap<String, u64>,
    /// One or more changes to commit atomically, in order.
    pub events: Vec<Change>,
    /// Optional keyed call. A matching retry returns the original result.
    pub call: Option<KeyedCall>,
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
    /// A retained key was submitted with a different request fingerprint.
    #[error("key_reused: idempotency key was used with other parameters")]
    KeyReused,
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
    /// The scanner stopped at a record with an unsupported journal format version.
    #[error("segment {segment:08}, byte {offset}: unsupported version")]
    UnsupportedVersion {
        /// Segment containing the unsupported record.
        segment: u64,
        /// Byte offset of the start of the unsupported record.
        offset: u64,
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

impl Error {
    /// Returns the stable protocol code for a revision conflict, key reuse or
    /// stopped committer. Other errors describe local validation or journal failures.
    pub fn protocol_code(&self) -> Option<ErrorCode> {
        match self {
            Self::Conflict { .. } => Some(ErrorCode::Conflict),
            Self::KeyReused => Some(ErrorCode::KeyReused),
            Self::StoreFault => Some(ErrorCode::StoreFault),
            _ => None,
        }
    }
}
