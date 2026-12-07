//! The capability set as data: what a principal may do, as it travels in `hello`
//! and is stored ([`super::hello::HelloResult::capability_set`]; 17, "Principals and
//! capabilities").
//!
//! These types are the wire form (serde) and the schema (schemars); the cut of a child's set from
//! its parent's is `seam-safety`'s, which names every field of these structs in one declaration
//! and fails to build when one is added there and not here.
//!
//! Nothing here is assumed: every limit is stated, unknown fields are refused, a root or a match
//! that this build does not understand is a decode error. A restriction that is dropped silently
//! would be a wider set than the one that was sent. (This is the one place in the protocol where
//! unknown fields are not ignored: a set is a ceiling, and a ceiling one has not understood is
//! none.) Decoding one confers nothing: whether an agent may act with a set is `seam-safety`'s
//! `EffectiveCapabilities`, which only the cut makes.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod budget;
mod fs;
mod mode;
mod net;
mod outward;
mod rule;
mod spawn;

pub use budget::Budget;
pub use fs::{Fs, InvalidRoot, Root, Roots};
pub use mode::Mode;
pub use net::{Hosts, Net};
pub use outward::Outward;
pub use rule::{Effect, Matcher, McpTarget, Rule};
pub use spawn::{Depth, Limit, Spawn};

/// A principal, as `plans/areas/10-protocol.md` names them (`person:alex@desktop`,
/// `agent:team/name`). A plain string until that area gives principals their type.
pub type Principal = String;

/// What a principal may do: the capability set of "Principals and capabilities" in
/// `plans/areas/17-safety.md`.
///
/// A child's set is cut from its parent's field by field (`seam-safety`'s `CapabilityCut`), so
/// that an agent cannot give what it does not have. There is no `Default`: every value names
/// every field. Decoding one confers nothing: authority is an `EffectiveCapabilities`, which
/// only the cut makes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    /// The named rule set that sets the defaults.
    pub mode: Mode,
    /// Extra allow / ask / deny rules on top of the mode's.
    pub rules: Vec<Rule>,
    /// Files.
    pub fs: Fs,
    /// Network.
    pub net: Net,
    /// The tools it may call, by name; not listed means no.
    pub tools: BTreeSet<String>,
    /// The MCP servers and tools it may call; not listed means no.
    pub mcp: BTreeSet<McpTarget>,
    /// Spawning children.
    pub spawn: Spawn,
    /// The outward actions it may take; each is opt-in and not listed means no, in every mode.
    pub outward: BTreeSet<Outward>,
    /// What it may spend.
    pub budget: Budget,
    /// The principals it may answer approvals for.
    pub answer_approvals_for: BTreeSet<Principal>,
}

#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    /// One set with every field filled, as the tests start from.
    pub(crate) fn set() -> Capabilities {
        Capabilities {
            mode: Mode::Auto,
            rules: vec![Rule {
                effect: Effect::Deny,
                matcher: Matcher::Tool("shell".to_owned()),
                reason: "no shell for a reviewer".to_owned(),
            }],
            fs: Fs {
                read: [Root::new("/work").unwrap()].into(),
                write: Roots::new(),
            },
            net: Net {
                hosts: Hosts::List(["example.com".to_owned()].into()),
            },
            tools: ["read".to_owned(), "search".to_owned()].into(),
            mcp: [McpTarget::Server("docs".to_owned())].into(),
            spawn: Spawn {
                may: true,
                max_children: Limit::Finite(2),
                max_depth: Depth::new(Limit::Finite(3)),
                profiles: ["worker".to_owned()].into(),
                nodes: ["here".to_owned()].into(),
            },
            outward: [Outward::Push].into(),
            budget: Budget {
                tokens: Limit::Finite(1_000_000),
                cost: Limit::Unlimited,
                wall_time: Limit::Unlimited,
                processes: Limit::Finite(64),
                memory: Limit::Finite(1 << 30),
            },
            answer_approvals_for: ["agent:team/lead".to_owned()].into(),
        }
    }

    #[test]
    fn every_field_is_stated_and_nothing_else() {
        let set = set();
        let text = serde_json::to_string(&set).unwrap();
        assert_eq!(serde_json::from_str::<Capabilities>(&text).unwrap(), set);
        // A field left out is an error, in every part.
        for dropped in [
            "mode",
            "rules",
            "fs",
            "net",
            "tools",
            "mcp",
            "spawn",
            "outward",
            "budget",
            "answer_approvals_for",
        ] {
            let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
            value.as_object_mut().unwrap().remove(dropped);
            assert!(
                serde_json::from_value::<Capabilities>(value).is_err(),
                "{dropped}"
            );
        }
        let mut spawn: serde_json::Value =
            serde_json::from_str("{\"may\":true,\"max_depth\":1,\"profiles\":[],\"nodes\":[]}")
                .unwrap();
        spawn["max_children"] = serde_json::json!(1);
        assert!(serde_json::from_value::<Spawn>(spawn).is_ok());
        // An unknown field is an error: a restriction this build does not understand is not dropped.
        let with_extra = text.replacen('{', "{\"network\":\"all\",\"on_ask\":\"deny\",", 1);
        assert!(serde_json::from_str::<Capabilities>(&with_extra).is_err());
        assert!(serde_json::from_str::<Net>("{\"hosts\":\"all\",\"dns\":\"x\"}").is_err());
    }

    #[test]
    fn the_names_on_the_wire_are_the_fields() {
        let value: serde_json::Value = serde_json::to_value(set()).unwrap();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "answer_approvals_for",
                "budget",
                "fs",
                "mcp",
                "mode",
                "net",
                "outward",
                "rules",
                "spawn",
                "tools"
            ]
        );
        let spawn = &value["spawn"];
        assert_eq!(spawn["max_depth"], serde_json::json!(3));
        assert_eq!(value["mcp"], serde_json::json!([{"server": "docs"}]));
        assert_eq!(
            value["rules"][0]["match"],
            serde_json::json!({"tool": "shell"})
        );
        assert_eq!(value["budget"]["cost"], serde_json::json!("unlimited"));
    }
}
