//! What the journal holds for a thread: one change to one thread's tree is
//! one [`Operation`], and one record holds one or more of them.

use std::collections::BTreeMap;

use seam_base::ThreadId;
use seam_proto::item::{ItemId, ItemKind, Origin};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

/// One change to one thread's tree. A journal record holds one or more
/// operations, applied all or none; applied in sequence order, the records
/// of every thread rebuild every tree.
///
/// On the wire the tag is `op`. The record is read back from its JSON text, so
/// that an item of a kind this build does not keep keeps that text
/// ([`ItemKind`]); only `serde_json` reads it, as it reads an item.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    /// Starts a thread with no history.
    Start {
        /// The thread that starts. Its ID was issued elsewhere; starting it
        /// twice is refused.
        thread: ThreadId,
        /// The profile it runs with.
        profile: String,
        /// The folder its tools work in.
        folder: String,
    },
    /// Starts a thread whose history is `origin`'s up to `at`, by reference.
    /// Nothing is copied, whatever the origin's length, and nothing the origin
    /// commits later is in the fork.
    Fork {
        /// The thread that starts.
        thread: ThreadId,
        /// The thread whose history the fork starts with.
        origin: ThreadId,
        /// The last item of the origin that the fork shares. The fork's active
        /// branch ends here until it commits an item of its own.
        at: ItemId,
        /// The profile the fork runs with.
        profile: String,
        /// The folder its tools work in.
        folder: String,
    },
    /// Commits an item under `parent`, which becomes the active branch's
    /// leaf. `parent` is the thread's own item or one on the history it
    /// shares; `None` only for a thread with no history at all.
    Append {
        /// The thread that commits.
        thread: ThreadId,
        /// The item this one continues.
        parent: Option<ItemId>,
        /// Where the item's content came from.
        origin: Origin,
        /// What the item says.
        kind: ItemKind,
    },
    /// Continues from an older item: the active branch now ends at `to`, and
    /// the items after it on the old branch stay in the tree.
    Branch {
        /// The thread that continues.
        thread: ThreadId,
        /// The item the thread continues from: its own, or one on the history
        /// it shares.
        to: ItemId,
    },
}

impl Operation {
    /// The thread that changes. A fork changes the new thread only: it reads
    /// its origin and expects its revision, but commits nothing to it.
    #[must_use]
    pub fn thread(&self) -> ThreadId {
        match self {
            Self::Start { thread, .. }
            | Self::Fork { thread, .. }
            | Self::Append { thread, .. }
            | Self::Branch { thread, .. } => *thread,
        }
    }
}

impl<'de> Deserialize<'de> for Operation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The operation as its text, then its tag and its members from that
        // text, each read from its own: the item's kind is not decoded through
        // a value, so an unknown kind keeps its text. The members may come in
        // any order.
        let raw = Box::<RawValue>::deserialize(deserializer)
            .map_err(|why| D::Error::custom(format!("an operation: {why}")))?;
        let members: BTreeMap<String, Box<RawValue>> =
            serde_json::from_str(raw.get()).map_err(D::Error::custom)?;
        let op: String = member(&members, "op")?;
        Ok(match op.as_str() {
            "start" => Self::Start {
                thread: member(&members, "thread")?,
                profile: member(&members, "profile")?,
                folder: member(&members, "folder")?,
            },
            "fork" => Self::Fork {
                thread: member(&members, "thread")?,
                origin: member(&members, "origin")?,
                at: member(&members, "at")?,
                profile: member(&members, "profile")?,
                folder: member(&members, "folder")?,
            },
            "append" => Self::Append {
                thread: member(&members, "thread")?,
                parent: member(&members, "parent")?,
                origin: member(&members, "origin")?,
                kind: member(&members, "kind")?,
            },
            "branch" => Self::Branch {
                thread: member(&members, "thread")?,
                to: member(&members, "to")?,
            },
            other => {
                return Err(D::Error::custom(format!(
                    "unknown variant `{other}`, expected one of `start`, `fork`, `append`, `branch`"
                )));
            }
        })
    }
}

/// One member of the operation's text, decoded from that member's own text,
/// or the error a missing field gives.
fn member<T, Error>(members: &BTreeMap<String, Box<RawValue>>, key: &str) -> Result<T, Error>
where
    T: serde::de::DeserializeOwned,
    Error: serde::de::Error,
{
    let raw = members
        .get(key)
        .ok_or_else(|| Error::custom(format!("missing field `{key}`")))?;
    serde_json::from_str(raw.get()).map_err(|why| Error::custom(format!("{key}: {why}")))
}
