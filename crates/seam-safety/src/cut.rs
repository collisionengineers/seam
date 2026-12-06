//! The cut, field by field. Not public: the two functions on it are
//! [`Capabilities::cut_from`](crate::Capabilities::cut_from) and
//! [`Capabilities::is_within`](crate::Capabilities::is_within).
//!
//! Every field of a capability set has a type that implements [`Cut`], and the meaning of "cut" for
//! that field, as `plans/areas/17-safety.md` defines it, lives in that implementation. A new field
//! of `Capabilities` has to have such a type before it can be cut at all.

use std::collections::BTreeSet;

use crate::rule::Rule;

/// A value that is cut from a parent's value of the same type.
pub(crate) trait Cut: Sized {
    /// The most that `self` (what was asked for) and `parent` (the ceiling) both allow.
    fn cut_from(&self, parent: &Self) -> Self;

    /// Whether everything `self` allows, `parent` allows too: `self ⊆ parent`.
    fn is_within(&self, parent: &Self) -> bool;
}

impl Cut for bool {
    /// A switch the child gets only if both say yes. `false` is within everything.
    fn cut_from(&self, parent: &Self) -> Self {
        *self && *parent
    }

    fn is_within(&self, parent: &Self) -> bool {
        !self || *parent
    }
}

impl Cut for Option<u64> {
    /// A ceiling: the smaller number wins, and `None` is no limit, the greatest value of all.
    fn cut_from(&self, parent: &Self) -> Self {
        match (self, parent) {
            (None, limit) | (limit, None) => *limit,
            (Some(asked), Some(ceiling)) => Some(*asked.min(ceiling)),
        }
    }

    fn is_within(&self, parent: &Self) -> bool {
        match (self, parent) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(asked), Some(ceiling)) => asked <= ceiling,
        }
    }
}

impl<T: Clone + Ord> Cut for BTreeSet<T> {
    /// An allow-list: only what both list. Not listed means no.
    fn cut_from(&self, parent: &Self) -> Self {
        self.intersection(parent).cloned().collect()
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.is_subset(parent)
    }
}

impl Cut for Vec<Rule> {
    /// The parent's rules followed by this set's own; a rule that is already there is not repeated.
    ///
    /// So a child can add denials and asks, and whatever it adds cannot undo a parent's rule:
    /// deny beats ask beats allow whatever the order, and the parent's rules are all still there.
    fn cut_from(&self, parent: &Self) -> Self {
        let mut rules = Vec::with_capacity(parent.len() + self.len());
        rules.extend(parent.iter().cloned());
        for rule in self {
            if !rules.contains(rule) {
                rules.push(rule.clone());
            }
        }
        rules
    }

    /// Whether every rule of the parent's is still among this set's.
    fn is_within(&self, parent: &Self) -> bool {
        parent.iter().all(|rule| self.contains(rule))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::{Effect, Matcher};

    fn rule(effect: Effect, tool: &str) -> Rule {
        Rule {
            effect,
            matcher: Matcher::Tool(tool.to_owned()),
            reason: String::new(),
        }
    }

    #[test]
    fn a_switch_needs_both() {
        assert!(true.cut_from(&true));
        assert!(!true.cut_from(&false));
        assert!(!false.cut_from(&true));
        assert!(!false.cut_from(&false));
        assert!(false.is_within(&false) && false.is_within(&true));
        assert!(true.is_within(&true) && !true.is_within(&false));
    }

    #[test]
    fn the_smaller_ceiling_wins_and_no_limit_is_the_greatest() {
        assert_eq!(Some(5).cut_from(&Some(3)), Some(3));
        assert_eq!(Some(3).cut_from(&Some(5)), Some(3));
        assert_eq!(None.cut_from(&Some(5)), Some(5));
        assert_eq!(Some(5).cut_from(&None), Some(5));
        assert_eq!(None.cut_from(&None), None);
        assert!(Some(5).is_within(&None) && Some(5).is_within(&Some(5)));
        assert!(!None.is_within(&Some(5)) && !Some(6).is_within(&Some(5)));
    }

    #[test]
    fn an_allow_list_keeps_only_what_both_list() {
        let a: BTreeSet<u8> = [1, 2, 3].into();
        let b: BTreeSet<u8> = [2, 3, 4].into();
        assert_eq!(a.cut_from(&b), [2, 3].into());
        assert!(a.cut_from(&b).is_within(&a));
        assert!(a.cut_from(&b).is_within(&b));
        assert!(!a.is_within(&b) && BTreeSet::from([2u8, 3]).is_within(&a));
    }

    #[test]
    fn the_parents_rules_come_first_and_are_all_kept() {
        let allow = rule(Effect::Allow, "shell");
        let deny = rule(Effect::Deny, "shell");
        let ask = rule(Effect::Ask, "write");
        let asked = vec![allow.clone(), ask.clone()];
        let parent = vec![deny.clone(), allow.clone()];
        // The parent's two rules first, then only what the child adds.
        assert_eq!(asked.cut_from(&parent), vec![deny, allow.clone(), ask]);
        // The child cannot allow what the parent denies: the denial is still in the cut.
        assert!(
            asked
                .cut_from(&parent)
                .contains(&rule(Effect::Deny, "shell"))
        );
        // Every rule of the parent's still there, so the cut is within the parent.
        assert!(asked.cut_from(&parent).is_within(&parent));
        assert!(!asked.is_within(&parent));
        // Cutting a set from itself adds nothing.
        assert_eq!(parent.cut_from(&parent), parent);
    }

    #[test]
    fn deny_beats_ask_beats_allow() {
        assert!(Effect::Allow < Effect::Ask && Effect::Ask < Effect::Deny);
    }
}
