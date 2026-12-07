//! The cut of a capability set in Seam: how a child's set is cut from its parent's, and the
//! authority it makes ([plans/areas/17-safety.md], "Principals and capabilities").
//!
//! The capability set's data types and schema are in `seam_proto::capabilities`: clients receive
//! the set in `hello` and must be able to read it. This crate holds only the cut for now. Rules
//! and their engine, the command parser, approvals, budgets by reservation and the audit log are
//! later packages of area 17.
//!
//! The declaration at the top of [`cut`] names every field and every nested field once, with its
//! policy; the cut, the containment check and the reporting are generated from that one
//! declaration, so no field can be mentioned without being cut. A field added to a data struct in
//! `seam-proto` and not there fails to build.
//!
//! A child's set is cut from its parent's field by field, so that an agent cannot give what it
//! does not have, however the request is phrased. What a spawn records is [`CapabilityCut`]; the
//! set an agent may act with is an [`EffectiveCapabilities`], which only the cut makes: a set
//! decoded from the wire is data and confers nothing.
//!
//! ```
//! use seam_proto::capabilities::{
//!     Budget, Capabilities, Depth, Fs, Hosts, Limit, Mode, Net, Outward, Roots, Spawn,
//! };
//! use seam_safety::{CapabilityCut, EffectiveCapabilities};
//!
//! let parent = EffectiveCapabilities::ceiling(Capabilities {
//!     mode: Mode::Edit,
//!     rules: Vec::new(),
//!     fs: Fs { read: ["/work".parse().unwrap()].into(), write: ["/work".parse().unwrap()].into() },
//!     net: Net { hosts: Hosts::List(["example.com".to_owned()].into()) },
//!     tools: ["read".to_owned(), "write".to_owned()].into(),
//!     mcp: Default::default(),
//!     spawn: Spawn {
//!         may: true,
//!         max_children: Limit::Finite(4),
//!         max_depth: Depth::new(Limit::Finite(2)),
//!         profiles: Default::default(),
//!         nodes: Default::default(),
//!     },
//!     outward: [Outward::Push].into(),
//!     budget: Budget {
//!         tokens: Limit::Finite(1_000_000),
//!         cost: Limit::Unlimited,
//!         wall_time: Limit::Unlimited,
//!         processes: Limit::Finite(64),
//!         memory: Limit::Finite(1 << 30),
//!     },
//!     answer_approvals_for: Default::default(),
//! });
//!
//! let mut requested = parent.set().clone();
//! requested.mode = Mode::Bypass; // asks for more than the parent has
//! requested.outward = [Outward::Merge].into();
//! let cut = CapabilityCut::cut(requested, &parent);
//! assert_eq!(cut.effective.set().mode, Mode::Edit); // the stricter of the two
//! assert!(cut.effective.set().outward.is_empty()); // push ∩ merge is nothing
//! assert_eq!(cut.effective.set().spawn.max_depth, Depth::new(Limit::Finite(1))); // one less
//! ```

pub mod cut;

pub use cut::{CapabilityCut, Cuttable, EffectiveCapabilities, Field};
