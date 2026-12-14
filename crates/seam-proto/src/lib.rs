//! The Seam protocol (`plans/areas/10-protocol.md`): the types every client,
//! extension and node speaks. This crate does no I/O.
//!
//! So far: [`Cursor`], the protocol [`Error`], [`hello`], the capability set
//! ([`capabilities`]), the framing of a byte stream ([`frame`] and [`mux`]),
//! [`message`] envelopes, [`dispatch`] and the write scheduler, the [`mutation`]
//! interface and the [`item`]s of a thread. IDs and addresses come from `seam-base`.

mod open_enum;
mod tagged;

pub mod capabilities;
mod cursor;
pub mod dispatch;
mod error;
pub mod frame;
pub mod hello;
pub mod item;
pub mod message;
pub mod mutation;
pub mod mux;
mod raw;

pub use cursor::{Cursor, CursorParts, UnreadableCursor};
pub use error::{
    ConflictData, Error, ErrorCode, ErrorData, LimitData, LimitKind, UnknownErrorCode,
    UnknownLimitKind, UnsupportedData, VersionMismatchData,
};
pub use raw::RawJson;
