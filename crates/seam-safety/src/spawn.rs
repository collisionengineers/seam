//! Spawning children.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cut::Cut;

/// `spawn` in the capability set: whether an agent may start children, how many, and which
/// profiles and nodes it may give them. Every number is cut to the smaller of the two.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Spawn {
    /// Whether it may spawn at all; a child gets it only if both say yes.
    pub may: bool,
    /// The most children at once; `None` is no limit.
    pub max_children: Option<u64>,
    /// The most levels below it; `None` is no limit.
    pub max_depth: Option<u64>,
    /// The profiles it may give a child; not listed means none.
    pub profiles: BTreeSet<String>,
    /// The nodes it may start a child on; not listed means none.
    pub nodes: BTreeSet<String>,
}

impl Cut for Spawn {
    fn cut_from(&self, parent: &Self) -> Self {
        Spawn {
            may: self.may.cut_from(&parent.may),
            max_children: self.max_children.cut_from(&parent.max_children),
            max_depth: self.max_depth.cut_from(&parent.max_depth),
            profiles: self.profiles.cut_from(&parent.profiles),
            nodes: self.nodes.cut_from(&parent.nodes),
        }
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.may.is_within(&parent.may)
            && self.max_children.is_within(&parent.max_children)
            && self.max_depth.is_within(&parent.max_depth)
            && self.profiles.is_within(&parent.profiles)
            && self.nodes.is_within(&parent.nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smaller_number_and_only_what_both_list() {
        let asked = Spawn {
            may: true,
            max_children: Some(8),
            max_depth: Some(3),
            profiles: ["worker", "reviewer"].map(String::from).into(),
            nodes: ["here", "there"].map(String::from).into(),
        };
        let parent = Spawn {
            may: true,
            max_children: Some(4),
            max_depth: None,
            profiles: ["worker"].map(String::from).into(),
            nodes: ["there"].map(String::from).into(),
        };
        assert_eq!(
            asked.cut_from(&parent),
            Spawn {
                may: true,
                max_children: Some(4),
                max_depth: Some(3),
                profiles: ["worker"].map(String::from).into(),
                nodes: ["there"].map(String::from).into(),
            }
        );
        assert!(asked.cut_from(&parent).is_within(&parent));
        assert!(!asked.is_within(&parent));

        let no = Spawn {
            may: false,
            ..asked.clone()
        };
        let cut = no.cut_from(&asked);
        assert!(!cut.may && cut.max_children == Some(8));
        // No limit cut by no limit is no limit; but a limit cut by no limit is the limit.
        assert_eq!(
            Spawn {
                max_depth: None,
                ..asked.clone()
            }
            .cut_from(&asked)
            .max_depth,
            Some(3)
        );
    }
}
