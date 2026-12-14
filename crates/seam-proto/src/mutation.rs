//! The atomic boundary between a protocol mutation and the journal (rule 5).
//! The store adapter and the canonical fingerprint algorithm belong to P3a.

use std::collections::BTreeMap;

use crate::{Error, RawJson};

/// The identity and fingerprint of a keyed call. The node builds this after
/// authorisation. These are the four fields of `seam_agent::journal::Call`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// Authenticated principal, never taken from untrusted parameters.
    pub principal: String,
    /// Canonical method name.
    pub method: String,
    /// Nonempty caller key, scoped to the principal and method.
    pub key: String,
    /// Digest of canonical method and parameters as sent, including a caller's
    /// `expect`. Exclude observed revisions, generated IDs and timestamps.
    pub fingerprint: String,
}

/// One atomic proposal. The adapter supplies the representation of a change.
/// A create or send always has a call, other changes may be unkeyed.
#[derive(Debug)]
pub struct Mutation<C> {
    /// Maps to the scope and fingerprint of `seam_store::KeyedCall`.
    pub call: Option<Call>,
    /// Revisions to compare, including one for each changed object, as in
    /// `seam_store::Proposal.expects`. A new object starts at zero.
    pub expects: BTreeMap<String, u64>,
    /// Nonempty, in commit order, as in `seam_store::Proposal.events`.
    pub changes: Vec<C>,
    /// Proposed method result. A keyed record stores this with the changes.
    pub result: RawJson,
}

/// The authoritative answer. A retained call returns the original pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committed {
    /// Journal sequence of the original commit.
    pub sequence: u64,
    /// The original method result, including a possible JSON null.
    pub result: RawJson,
}

/// Implemented by the store. Run these steps serially with other proposals.
/// Use by generic type only. Like the store's `Proposer::submit`, the future
/// owns its submission and does not borrow the handle across an await.
///
/// 1. Check the retained key first. A match returns the stored answer without
///    another publication, even if the expectations are now stale. A different
///    fingerprint gives `key_reused`.
/// 2. For a new or expired key compare every expectation. A mismatch gives
///    `conflict` with [the object and current revision](crate::ConflictData).
/// 3. Commit the changes, key and result in one record. Advance each changed
///    object once. Sync and publish in commit order before answering.
///
/// Rejections reserve no key. The retention window is the one in `hello`.
pub trait Commit {
    /// One change in the store's representation.
    type Change;

    /// Submit one proposal, without holding a lock while waiting.
    ///
    /// # Errors
    ///
    /// `key_reused` or `conflict` as above. A `store_fault` leaves the outcome
    /// uncertain. Reconcile it before assuming that nothing was written.
    fn commit(
        &self,
        mutation: Mutation<Self::Change>,
    ) -> impl Future<Output = Result<Committed, Error>> + Send + use<Self>;
}
