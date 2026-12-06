//! The capability set of Seam: what a principal may do, how a child's set is cut from its
//! parent's, and how the set travels ([plans/areas/17-safety.md], "Principals and capabilities").
//!
//! This crate holds only the capability set for now. Rules and their engine, the command parser,
//! approvals, budgets by reservation and the audit log are later packages of area 17.
//!
//! A child's set is cut from its parent's field by field, so that an agent cannot give what it
//! does not have, however the request is phrased. The cut is [`Capabilities::cut_from`]; the
//! record a spawn keeps of the requested and the effective set is [`CapabilityCut`].
//!
//! ```
//! use seam_safety::{Budget, Capabilities, CapabilityCut, Fs, Hosts, Mode, Net, Outward, Roots, Spawn};
//!
//! let parent = Capabilities {
//!     mode: Mode::Edit,
//!     rules: Vec::new(),
//!     fs: Fs { read: Roots::from(["/work"]), write: Roots::from(["/work"]) },
//!     net: Net { hosts: Hosts::List(["example.com".to_owned()].into()) },
//!     tools: ["read".to_owned(), "write".to_owned()].into(),
//!     mcp: Default::default(),
//!     spawn: Spawn {
//!         may: true,
//!         max_children: Some(4),
//!         max_depth: Some(2),
//!         profiles: Default::default(),
//!         nodes: Default::default(),
//!     },
//!     outward: [Outward::Push].into(),
//!     budget: Budget {
//!         tokens: Some(1_000_000),
//!         cost: None,
//!         wall_time: None,
//!         processes: Some(64),
//!         memory: Some(1 << 30),
//!     },
//!     answer_approvals_for: Default::default(),
//! };
//!
//! let mut requested = parent.clone();
//! requested.mode = Mode::Bypass; // asks for more than the parent has
//! requested.outward = [Outward::Merge].into();
//! let cut = CapabilityCut::cut(requested, &parent);
//! assert_eq!(cut.effective.mode, Mode::Edit); // the stricter of the two
//! assert!(cut.effective.outward.is_empty()); // push ∩ merge is nothing
//! assert!(cut.effective.is_within(&parent));
//! ```

mod access;
mod budget;
mod capabilities;
mod cut;
mod mode;
mod outward;
mod rule;
mod spawn;

pub use access::{Fs, Hosts, Net, Roots};
pub use budget::Budget;
pub use capabilities::{Capabilities, CapabilityCut, Field, Principal};
pub use mode::Mode;
pub use outward::Outward;
pub use rule::{Effect, Matcher, Rule};
pub use spawn::Spawn;
