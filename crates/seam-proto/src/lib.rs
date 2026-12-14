//! The Seam protocol (`plans/areas/10-protocol.md`): the types every client,
//! extension and node speaks. This crate does no I/O.
//!
//! So far: [`Cursor`], the protocol [`Error`], [`hello`], the capability set
//! ([`capabilities`]) and the framing of a byte stream ([`frame`] and [`mux`]).
//! IDs and addresses come from `seam-base`.

mod open_enum;

pub mod capabilities;
mod cursor;
mod error;
pub mod frame;
pub mod hello;
pub mod mux;
mod raw;

pub use cursor::{Cursor, CursorParts, UnreadableCursor};
pub use error::{
    ConflictData, Error, ErrorCode, ErrorData, LimitData, LimitKind, UnknownErrorCode,
    UnknownLimitKind, UnsupportedData, VersionMismatchData,
};
pub use raw::RawJson;
