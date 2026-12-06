//! The cursor of a subscription (`plans/areas/10-protocol.md`, "Attach").

use schemars::JsonSchema;
use seam_base::Incarnation;
use serde::{Deserialize, Serialize};

/// The format of the text inside a cursor.
const FORMAT: &str = "1";

/// A position in the events of one subscription. Opaque to clients: keep it and
/// give it back as `since`. It survives a node restart.
///
/// Any string is accepted off the wire. A node answers `resync` for a cursor it
/// cannot serve, including one it cannot read.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Cursor(String);

/// The text of a [`Cursor`] is not in a format this build writes. This is not a
/// protocol error: the node answers such a cursor with `resync`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unreadable cursor")]
pub struct UnreadableCursor;

/// What is inside a [`Cursor`]. For the node that issues and serves cursors;
/// clients have no use for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorParts {
    /// The incarnation of the node that issued the cursor.
    pub incarnation: Incarnation,
    /// The journal sequence the holder has seen everything up to.
    pub sequence: u64,
    /// The subscription's filter, in whatever text the object's owner gives it;
    /// `None` for an unfiltered subscription.
    pub filter: Option<String>,
}

impl Cursor {
    /// The cursor that holds `parts`.
    #[must_use]
    pub fn new(parts: &CursorParts) -> Self {
        let CursorParts {
            incarnation,
            sequence,
            filter,
        } = parts;
        let mut text = format!("{FORMAT}.{}.{sequence}", incarnation.0);
        if let Some(filter) = filter {
            text.push('.');
            text.push_str(filter);
        }
        Self(text)
    }

    /// Reads what is inside.
    ///
    /// # Errors
    ///
    /// [`UnreadableCursor`] if this is not a cursor in a format this build
    /// writes.
    pub fn parts(&self) -> Result<CursorParts, UnreadableCursor> {
        self.read().ok_or(UnreadableCursor)
    }

    fn read(&self) -> Option<CursorParts> {
        // The filter comes last, so it may hold anything, dots included.
        let mut fields = self.0.splitn(4, '.');
        if fields.next()? != FORMAT {
            return None;
        }
        let incarnation = Incarnation(number(fields.next()?)?);
        let sequence = number(fields.next()?)?;
        let filter = fields.next().map(str::to_owned);
        Some(CursorParts {
            incarnation,
            sequence,
            filter,
        })
    }
}

/// A decimal number in the only spelling [`Cursor::new`] writes.
fn number(text: &str) -> Option<u64> {
    text.parse::<u64>()
        .ok()
        .filter(|value| value.to_string() == text)
}
