//! The policies a field can have, one trait each. The declaration in `declare.rs` names one per
//! field, and the field's type decides which policies exist for it: `Mode` has only `Meet`,
//! `Vec<Rule>` only `RulesCut`, `Depth` only `DepthCut`, `bool` only `MayCut`. So a field can be
//! given a weaker policy only by changing an implementation here, where the oracle in
//! `tests/capabilities.rs` sees it: it computes every leaf of the cut on its own and compares.

use std::collections::BTreeSet;

use crate::capabilities::{Depth, Limit};
use crate::capabilities::{Effect, Hosts, McpTarget, Mode, Roots, Rule};

/// `meet`: the most that both allow. The smaller of two ordered values; the intersection of two
/// sets.
pub trait Meet: Sized {
    /// `self ∩ ceiling`.
    fn meet(&self, ceiling: &Self) -> Self;

    /// Whether `self ⊆ ceiling`: a child so cut is within its parent.
    fn within(&self, ceiling: &Self) -> bool;

    /// Whether everything `self` allows, `grant` allows: a request so answered got all it asked
    /// for. The same as [`within`](Self::within) here.
    fn is_part_of(&self, grant: &Self) -> bool;
}

impl Meet for Mode {
    /// The stricter of the two.
    fn meet(&self, ceiling: &Self) -> Self {
        *self.min(ceiling)
    }

    fn within(&self, ceiling: &Self) -> bool {
        self <= ceiling
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self <= grant
    }
}

impl Meet for Limit {
    /// The smaller number; `Unlimited` is the greatest.
    fn meet(&self, ceiling: &Self) -> Self {
        *self.min(ceiling)
    }

    fn within(&self, ceiling: &Self) -> bool {
        self <= ceiling
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self <= grant
    }
}

impl Meet for Hosts {
    /// `all` with anything is that thing; `none` with anything is `none`; two lists keep what both
    /// list.
    fn meet(&self, ceiling: &Self) -> Self {
        match (self, ceiling) {
            (Hosts::All, _) => ceiling.clone(),
            (_, Hosts::All) => self.clone(),
            (Hosts::None, _) | (_, Hosts::None) => Hosts::None,
            (Hosts::List(asked), Hosts::List(listed)) => {
                Hosts::List(asked.intersection(listed).cloned().collect())
            }
        }
    }

    /// `none` is within everything, `all` only within `all`, a list within what lists all of it.
    /// An empty list is `none`.
    fn within(&self, ceiling: &Self) -> bool {
        match (self, ceiling) {
            (Hosts::All, Hosts::All) | (Hosts::None, _) | (Hosts::List(_), Hosts::All) => true,
            (Hosts::All, _) => false,
            (Hosts::List(asked), Hosts::None) => asked.is_empty(),
            (Hosts::List(asked), Hosts::List(listed)) => asked.is_subset(listed),
        }
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.within(grant)
    }
}

impl Meet for BTreeSet<String> {
    /// An allow-list: only what both list. Not listed means no.
    fn meet(&self, ceiling: &Self) -> Self {
        self.intersection(ceiling).cloned().collect()
    }

    fn within(&self, ceiling: &Self) -> bool {
        self.is_subset(ceiling)
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.is_subset(grant)
    }
}

impl Meet for BTreeSet<McpTarget> {
    /// A real intersection: a whole server cut with one tool of that server is that tool; a tool
    /// cut with its server is the tool; unrelated servers give nothing.
    fn meet(&self, ceiling: &Self) -> Self {
        let mut common = BTreeSet::new();
        for asked in self {
            for listed in ceiling {
                if let Some(both) = asked.intersection(listed) {
                    common.insert(both);
                }
            }
        }
        common
    }

    /// Whether every server or tool this grants is covered by one of the ceiling's.
    fn within(&self, ceiling: &Self) -> bool {
        self.iter()
            .all(|asked| ceiling.iter().any(|listed| listed.includes(asked)))
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.within(grant)
    }
}

impl Meet for BTreeSet<crate::capabilities::Outward> {
    /// Only what both list. Not listed means no, in every mode.
    fn meet(&self, ceiling: &Self) -> Self {
        self.intersection(ceiling).copied().collect()
    }

    fn within(&self, ceiling: &Self) -> bool {
        self.is_subset(ceiling)
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.is_subset(grant)
    }
}

/// `rules`: a child can never gain an `allow` its parent does not have.
///
/// The cut keeps every `ask` and `deny` rule of the parent (always inherited), then the child's
/// own `ask` and `deny` rules (narrowing is always allowed), then an `allow` rule only when the
/// same rule is in both the request and the parent. A parent's `allow` that the child did not ask
/// for is not forced onto the child. A rule identical to one already kept is not repeated.
pub trait RulesCut: Sized {
    /// The parent's asks and denies, then the child's asks and denies, then the allows both have.
    fn meet(&self, ceiling: &Self) -> Self;

    /// Whether the child's allows are all the parent's, and the parent's asks and denies are all
    /// the child's. The same relation says whether a request got all it asked for.
    fn within(&self, ceiling: &Self) -> bool;

    /// Whether every `allow` of the request's is among the grant's: the request was allowed
    /// nothing it is not allowed now. Not the same as [`within`](Self::within): a restriction
    /// inherited on top of the request narrows nothing the request asked for.
    fn is_part_of(&self, grant: &Self) -> bool;
}

impl RulesCut for Vec<Rule> {
    fn meet(&self, ceiling: &Self) -> Self {
        let mut cut: Vec<Rule> = Vec::new();
        for rule in ceiling {
            if rule.effect != Effect::Allow && !cut.contains(rule) {
                cut.push(rule.clone());
            }
        }
        for rule in self {
            let wanted = match rule.effect {
                Effect::Allow => ceiling.contains(rule),
                Effect::Ask | Effect::Deny => true,
            };
            if wanted && !cut.contains(rule) {
                cut.push(rule.clone());
            }
        }
        cut
    }

    fn within(&self, ceiling: &Self) -> bool {
        let allows_are_parents = self
            .iter()
            .all(|rule| rule.effect != Effect::Allow || ceiling.contains(rule));
        let restrictions_are_kept = ceiling
            .iter()
            .all(|rule| rule.effect == Effect::Allow || self.contains(rule));
        allows_are_parents && restrictions_are_kept
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.iter()
            .all(|rule| rule.effect != Effect::Allow || grant.contains(rule))
    }
}

/// `roots`: a path is allowed only if both sets allow it.
pub trait RootsCut: Sized {
    /// For every pair of roots with one under the other, the deeper one.
    fn meet(&self, ceiling: &Self) -> Self;

    /// Whether every root of `self` is under a root of the ceiling's. The same relation says
    /// whether a request got all it asked for.
    fn within(&self, ceiling: &Self) -> bool;

    /// Whether every root of `self` is under a root of the grant's.
    fn is_part_of(&self, grant: &Self) -> bool;
}

impl RootsCut for Roots {
    fn meet(&self, ceiling: &Self) -> Self {
        let mut common = BTreeSet::new();
        for asked in self.iter() {
            for listed in ceiling.iter() {
                if asked.lexically_contains(listed) {
                    common.insert(listed.clone());
                } else if listed.lexically_contains(asked) {
                    common.insert(asked.clone());
                }
            }
        }
        Roots::from(common)
    }

    fn within(&self, ceiling: &Self) -> bool {
        self.iter().all(|root| ceiling.lexical_allows(root))
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.iter().all(|root| grant.lexical_allows(root))
    }
}

/// `depth`: the smaller of what was asked for and one less than the parent's, so that depth
/// shrinks down the tree.
pub trait DepthCut: Sized {
    /// `min(self, ceiling - 1)`.
    fn meet(&self, ceiling: &Self) -> Self;

    /// Whether `self ≤ ceiling - 1`: a child's depth is one less than its parent's.
    fn within(&self, ceiling: &Self) -> bool;

    /// Whether `self ≤ grant`: the request got all the levels it asked for. Not the same as
    /// [`within`](Self::within), which is the parent-to-child step.
    fn is_part_of(&self, grant: &Self) -> bool;
}

impl DepthCut for Depth {
    fn meet(&self, ceiling: &Self) -> Self {
        Depth::new(self.limit().min(ceiling.limit().minus_one()))
    }

    fn within(&self, ceiling: &Self) -> bool {
        self.limit() <= ceiling.limit().minus_one()
    }

    fn is_part_of(&self, grant: &Self) -> bool {
        self.limit() <= grant.limit()
    }
}

/// `and_if_positive(depth)`: a switch the child gets only if both say yes and the depth it has is
/// above zero; a set with depth zero may not spawn.
pub trait MayCut: Sized {
    /// `requested && ceiling && depth is above zero`.
    fn meet(requested: &Self, ceiling: &Self, depth: &Depth) -> Self;

    /// `!self || (ceiling && depth is above zero)`.
    fn within(&self, ceiling: &Self, depth: &Depth) -> bool;

    /// `!requested || grant`: the request got the switch it asked for.
    fn is_part_of(requested: &Self, grant: &Self, depth: &Depth) -> bool;
}

impl MayCut for bool {
    fn meet(requested: &Self, ceiling: &Self, depth: &Depth) -> Self {
        *requested && *ceiling && depth.limit().is_positive()
    }

    fn within(&self, ceiling: &Self, depth: &Depth) -> bool {
        !self || (*ceiling && depth.limit().is_positive())
    }

    fn is_part_of(requested: &Self, grant: &Self, _depth: &Depth) -> bool {
        !requested || *grant
    }
}
