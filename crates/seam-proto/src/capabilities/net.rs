//! Network: the hosts an agent may reach.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Network: `net` in the capability set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Net {
    /// The hosts the agent may reach. A hard ceiling in every mode: a mode's "ask" never makes an
    /// unlisted host reachable (17, "Rules and modes").
    pub hosts: Hosts,
}

/// The hosts an agent may reach: all of them, none, or a list of names.
///
/// Names are compared as written; one canonical host grammar for policy and enforcement is
/// 17/F8's. An empty list means `none`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Hosts {
    /// Every host.
    All,
    /// No host.
    None,
    /// Only the hosts named.
    List(BTreeSet<String>),
}

impl Hosts {
    /// Whether `host` is in the set.
    pub fn allows(&self, host: &str) -> bool {
        match self {
            Hosts::All => true,
            Hosts::None => false,
            Hosts::List(hosts) => hosts.contains(host),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_on_the_wire() {
        assert_eq!(serde_json::to_string(&Hosts::All).unwrap(), "\"all\"");
        assert_eq!(serde_json::to_string(&Hosts::None).unwrap(), "\"none\"");
        let list = Hosts::List(["a".to_owned()].into());
        assert_eq!(serde_json::to_string(&list).unwrap(), "{\"list\":[\"a\"]}");
        assert_eq!(
            serde_json::from_str::<Hosts>("{\"list\":[\"a\"]}").unwrap(),
            list
        );
        assert_eq!(
            serde_json::from_str::<Net>("{\"hosts\":\"none\"}").unwrap(),
            Net { hosts: Hosts::None }
        );
        // Nothing is assumed: a missing or unknown key, or a form that is not one of the three.
        assert!(serde_json::from_str::<Net>("{}").is_err());
        assert!(serde_json::from_str::<Net>("{\"hosts\":\"all\",\"ports\":[80]}").is_err());
        assert!(serde_json::from_str::<Hosts>("{\"list\":{}}").is_err());
        assert!(serde_json::from_str::<Hosts>("\"ANY\"").is_err());
        assert!(serde_json::from_str::<Hosts>("{\"list\":[\"a\"],\"more\":[]}").is_err());
    }

    #[test]
    fn membership() {
        assert!(Hosts::All.allows("anything") && !Hosts::None.allows("anything"));
        let list = Hosts::List(["a".to_owned()].into());
        assert!(list.allows("a") && !list.allows("b"));
        assert!(!Hosts::List(BTreeSet::new()).allows("a"));
    }
}
