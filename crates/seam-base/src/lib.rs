//! The base crate of Seam: what every other crate may depend on.
//!
//! [`id`] holds the IDs of objects, [`address`] the paths people type
//! (`plans/areas/10-protocol.md`, "Addresses"). All of them travel as JSON strings.

pub mod address;
mod error;
pub mod id;
mod wire;

pub use address::{Address, Name, Target};
pub use error::Error;
pub use id::{ClientId, Incarnation, NodeId, PaneId, SessionId, ThreadId, WindowId};
