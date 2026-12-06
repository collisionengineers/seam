//! Object IDs: a prefix for the kind, then the node's id, its incarnation and a
//! counter (`plans/areas/10-protocol.md`, "Addresses").
//!
//! The text form is `pane_00000000000000ab_3_17`. Issuing IDs, and saving the
//! counter so that none is issued twice, is the store's job.

use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::wire::string_wire;

/// How often a node has started. It grows on every start and on a restore from
/// backup (`plans/areas/11-node-and-store.md`, "Incarnation and attempts").
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Incarnation(pub u64);

/// The stable, random ID of a node: `node_` and 16 lower-case hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u64);

impl NodeId {
    /// The prefix of the text form.
    pub const PREFIX: &'static str = "node";
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{:016x}", Self::PREFIX, self.0)
    }
}

impl FromStr for NodeId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        after_prefix(text, Self::PREFIX)
            .and_then(node_digits)
            .ok_or_else(|| invalid(Self::PREFIX, text))
    }
}

string_wire!(
    NodeId,
    "^node_[0-9a-f]{16}$",
    "The stable ID of a node: `node_` and 16 lower-case hex digits."
);

fn invalid(kind: &'static str, text: &str) -> Error {
    Error::Id {
        kind,
        text: text.to_owned(),
    }
}

fn after_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.strip_prefix(prefix)?.strip_prefix('_')
}

fn node_digits(text: &str) -> Option<NodeId> {
    let canonical =
        text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !canonical {
        return None;
    }
    u64::from_str_radix(text, 16).ok().map(NodeId)
}

/// A decimal number in its only spelling: no sign, no leading zero.
fn number(text: &str) -> Option<u64> {
    let canonical = !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    if !canonical {
        return None;
    }
    text.parse().ok()
}

fn object_parts(text: &str, prefix: &str) -> Option<(NodeId, Incarnation, u64)> {
    let mut parts = after_prefix(text, prefix)?.split('_');
    let node = node_digits(parts.next()?)?;
    let incarnation = Incarnation(number(parts.next()?)?);
    let counter = number(parts.next()?)?;
    parts
        .next()
        .is_none()
        .then_some((node, incarnation, counter))
}

macro_rules! object_id {
    ($(#[$doc:meta])* $name:ident, $prefix:literal, $what:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name {
            node: NodeId,
            incarnation: Incarnation,
            counter: u64,
        }

        impl $name {
            /// The prefix of the text form.
            pub const PREFIX: &'static str = $prefix;

            /// The ID that `node` issued during `incarnation` as number `counter`.
            #[must_use]
            pub const fn new(node: NodeId, incarnation: Incarnation, counter: u64) -> Self {
                Self { node, incarnation, counter }
            }

            /// The node that issued the ID: the home of the object.
            #[must_use]
            pub const fn node(self) -> NodeId {
                self.node
            }

            /// The incarnation of the node that issued the ID.
            #[must_use]
            pub const fn incarnation(self) -> Incarnation {
                self.incarnation
            }

            /// The counter value the ID was issued with.
            #[must_use]
            pub const fn counter(self) -> u64 {
                self.counter
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let Self { node, incarnation, counter } = *self;
                write!(f, "{}_{:016x}_{}_{counter}", Self::PREFIX, node.0, incarnation.0)
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(text: &str) -> Result<Self, Error> {
                object_parts(text, Self::PREFIX)
                    .map(|(node, incarnation, counter)| Self::new(node, incarnation, counter))
                    .ok_or_else(|| invalid(Self::PREFIX, text))
            }
        }

        string_wire!(
            $name,
            // The pattern cannot say that the two numbers fit in 64 bits.
            concat!("^", $prefix, "_[0-9a-f]{16}_(0|[1-9][0-9]*)_(0|[1-9][0-9]*)$"),
            concat!(
                "The ID of ", $what, ": `", $prefix,
                "_`, the node's 16 hex digits, `_`, its incarnation, `_`, a counter. ",
                "Both numbers are below 2^64."
            )
        );
    };
}

object_id!(
    /// The ID of a session.
    SessionId,
    "ses",
    "a session"
);
object_id!(
    /// The ID of a window.
    WindowId,
    "win",
    "a window"
);
object_id!(
    /// The ID of a pane.
    PaneId,
    "pane",
    "a pane"
);
object_id!(
    /// The ID of an agent's thread.
    ThreadId,
    "thr",
    "a thread"
);
object_id!(
    /// The ID of one client's connection to a node.
    ClientId,
    "cli",
    "a client connection"
);
