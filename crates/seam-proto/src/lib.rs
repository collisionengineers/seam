//! The Seam protocol (`plans/areas/10-protocol.md`): the types every client,
//! extension and node speaks. This crate does no I/O.
//!
//! So far: [`Cursor`], the protocol [`Error`] and [`hello`]. IDs and addresses
//! come from `seam-base`.

mod open_enum;

mod cursor;
mod error;
pub mod hello;
mod raw;

pub use cursor::{Cursor, CursorParts, UnreadableCursor};
pub use error::{
    ConflictData, Error, ErrorCode, ErrorData, LimitData, LimitKind, UnknownErrorCode,
    UnknownLimitKind, UnsupportedData, VersionMismatchData,
};
pub use raw::RawJson;
