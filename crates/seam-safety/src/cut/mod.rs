//! The cut of a child's capability set from its parent's, what it records, and the authority it
//! makes. The data types are `seam_proto::capabilities`'s; the policies are traits in
//! `policies`, and the one declaration of every field is read by the macro in `declare`. A field
//! added to a data struct there and not here fails to build.

mod declare;
mod policies;

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::Serialize;

use declare::cuttable;
use seam_proto::capabilities::{
    Budget, Capabilities, Depth, Fs, Hosts, Limit, McpTarget, Mode, Net, Outward, Principal, Roots,
    Rule, Spawn,
};

/// A set that is cut field by field, checked for containment the same way, and reported leaf by
/// leaf. Implemented for [`Capabilities`] and its parts by the one declaration at the top of this
/// module.
pub trait Cuttable: Sized {
    /// `self ∩ parent`: the set a child gets when it asks for `self` and its parent has `parent`.
    fn cut_from(&self, parent: &Self) -> Self;

    /// Whether every leaf of `self` is within `parent`'s: a child so cut permits nothing its
    /// parent does not. For depth that is one level less than the parent's, and for the spawn
    /// switch a depth above zero.
    fn is_within(&self, parent: &Self) -> bool;

    /// Whether every leaf of `self` permits only what `grant` permits: a request so answered got
    /// all it asked for. Unlike [`is_within`](Self::is_within) this is a plain inclusion; a
    /// request's depth is not worn down by one.
    fn is_part_of(&self, grant: &Self) -> bool;

    /// Whether `other`, an effective set, is narrower than `self`, the request, in `field`:
    /// whether `self` allows something in that leaf that `other` does not. `None` if `field` is
    /// not a leaf of this struct.
    fn narrowed_in(&self, other: &Self, field: Field) -> Option<bool>;
}

cuttable! {
    root Capabilities {
        /// The stricter of the two.
        mode (meet) as Mode: Mode,
        /// The parent's restrictions, then the child's, then the allows both have.
        rules (rules) as Rules: Vec<Rule>,
        fs (part {
            read (roots) as FsRead: Roots,
            write (roots) as FsWrite: Roots,
        }) as Fs: Fs,
        net (part {
            hosts (meet) as NetHosts: Hosts,
        }) as Net: Net,
        /// An allow-list.
        tools (meet) as Tools: BTreeSet<String>,
        /// Servers and tools, whole-server cut with one tool being that tool.
        mcp (meet) as Mcp: BTreeSet<McpTarget>,
        spawn (part {
            // Cut in this order: `may` looks at the depth it gets.
            max_depth (depth) as SpawnMaxDepth: Depth,
            may (and_if_positive(max_depth)) as SpawnMay: bool,
            max_children (meet) as SpawnMaxChildren: Limit,
            profiles (meet) as SpawnProfiles: BTreeSet<String>,
            nodes (meet) as SpawnNodes: BTreeSet<String>,
        }) as Spawn: Spawn,
        /// Only what both list; not listed means no, in every mode.
        outward (meet) as Outward: BTreeSet<Outward>,
        budget (part {
            tokens (meet) as BudgetTokens: Limit,
            cost (meet) as BudgetCost: Limit,
            wall_time (meet) as BudgetWallTime: Limit,
            processes (meet) as BudgetProcesses: Limit,
            memory (meet) as BudgetMemory: Limit,
        }) as Budget: Budget,
        answer_approvals_for (meet) as AnswerApprovalsFor: BTreeSet<Principal>,
    }
}

/// A capability set that an agent may act with: one that came out of the cut, or the ceiling a
/// person set for their own agent. It cannot be decoded: a set that arrived in a message is data,
/// [`Capabilities`], and confers nothing until it has been cut from an effective set.
///
/// ```compile_fail
/// let granted: seam_safety::EffectiveCapabilities = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct EffectiveCapabilities(Capabilities);

impl EffectiveCapabilities {
    /// The ceiling for an agent that has no parent: its own set, as the node resolved it from a
    /// person's configuration. Never for a set that arrived in a message.
    pub fn ceiling(set: Capabilities) -> Self {
        Self(set)
    }

    /// The set itself.
    pub fn set(&self) -> &Capabilities {
        &self.0
    }
}

/// On the wire a leaf is its path.
impl JsonSchema for Field {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        String::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        String::json_schema(generator)
    }
}

/// What `spawn` records: the set that was asked for, and the set that came out of cutting it
/// from the parent's. Both are kept so that the difference can be shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapabilityCut {
    /// What was asked for.
    pub requested: Capabilities,
    /// `requested ∩ parent`: what the child may act with.
    pub effective: EffectiveCapabilities,
}

impl CapabilityCut {
    /// Cuts `requested` from `parent`. The effective set is within both; that is a property the
    /// tests hold for random sets, not something to check at a spawn.
    pub fn cut(requested: Capabilities, parent: &EffectiveCapabilities) -> Self {
        let effective = requested.cut_from(parent.set());
        Self {
            requested,
            effective: EffectiveCapabilities(effective),
        }
    }

    /// The leaves in which the effective set is narrower than the requested one: where the child
    /// asked for something it did not get.
    pub fn narrowed_fields(&self) -> BTreeSet<Field> {
        // Every `Field` is a leaf of the root or of a part, so the answer is never `None`.
        Field::ALL
            .iter()
            .filter(|field| self.requested.narrowed_in(self.effective.set(), **field) == Some(true))
            .copied()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cut::policies::Meet;
    use seam_proto::capabilities::{Effect, Matcher, Root};

    fn root(s: &str) -> Root {
        Root::new(s).unwrap()
    }

    fn roots(list: &[&str]) -> Roots {
        list.iter().map(|s| root(s)).collect()
    }

    fn rule(effect: Effect, matcher: Matcher) -> Rule {
        Rule {
            effect,
            matcher,
            reason: String::new(),
        }
    }

    fn allow_shell() -> Rule {
        rule(Effect::Allow, Matcher::Tool("shell".to_owned()))
    }

    fn deny_shell() -> Rule {
        rule(Effect::Deny, Matcher::Tool("shell".to_owned()))
    }

    fn ask_write() -> Rule {
        rule(Effect::Ask, Matcher::Tool("write".to_owned()))
    }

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
                read: [Root::new("/work").ok()].into_iter().flatten().collect(),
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

    fn effective(set: Capabilities) -> EffectiveCapabilities {
        EffectiveCapabilities::ceiling(set)
    }

    #[test]
    fn a_child_gets_only_what_it_and_its_parent_both_allow() {
        let parent = set();
        let mut asked = parent.clone();
        asked.mode = Mode::Bypass;
        asked.rules.push(allow_shell());
        asked.fs.read = roots(&["/work/src", "/etc"]);
        asked.fs.write = roots(&["/work"]);
        asked.net.hosts = Hosts::All;
        asked.tools.insert("shell".to_owned());
        asked.mcp = [McpTarget::Tool {
            server: "docs".to_owned(),
            tool: "search".to_owned(),
        }]
        .into();
        asked.spawn.max_children = Limit::Finite(5);
        asked.spawn.profiles.insert("reviewer".to_owned());
        asked.outward = [Outward::Push, Outward::Merge].into();
        asked.budget.tokens = Limit::Finite(2_000_000);
        asked.answer_approvals_for.clear();

        let cut = CapabilityCut::cut(asked, &effective(parent.clone()));
        let effective = cut.effective.set();
        assert_eq!(effective.mode, Mode::Auto); // the stricter of the two
        // The parent's denial is kept; the child's allow of the same tool is not the parent's to give.
        assert_eq!(effective.rules, parent.rules);
        assert_eq!(effective.fs.read, roots(&["/work/src"])); // /etc is out
        assert_eq!(effective.fs.write, Roots::new()); // the parent has no write roots
        assert_eq!(effective.net.hosts, parent.net.hosts); // all ∩ a list is the list
        assert_eq!(effective.tools, parent.tools); // shell is not the parent's to give
        assert_eq!(
            effective.mcp,
            [McpTarget::Tool {
                server: "docs".to_owned(),
                tool: "search".to_owned(),
            }]
            .into()
        ); // the parent's whole server, cut to the tool asked for
        assert_eq!(effective.spawn.max_children, Limit::Finite(2));
        assert_eq!(effective.spawn.max_depth, Depth::new(Limit::Finite(2))); // one less
        assert!(effective.spawn.may); // still above zero
        assert_eq!(effective.spawn.profiles, ["worker".to_owned()].into());
        assert_eq!(effective.outward, [Outward::Push].into());
        assert_eq!(effective.budget.tokens, Limit::Finite(1_000_000));
        assert!(effective.answer_approvals_for.is_empty());

        assert!(effective.is_within(&parent));
        assert!(effective.is_within(&cut.requested));
        // Every leaf the child asked more in than it got: the allow the parent did not have, the
        // write roots, the one level of depth, and so on. An empty list asked and got is not one.
        assert_eq!(
            cut.narrowed_fields(),
            [
                Field::Mode,
                Field::Rules,
                Field::FsRead,
                Field::FsWrite,
                Field::NetHosts,
                Field::Tools,
                Field::SpawnMaxDepth,
                Field::SpawnMaxChildren,
                Field::SpawnProfiles,
                Field::Outward,
                Field::BudgetTokens,
            ]
            .into()
        );
    }

    #[test]
    fn a_child_never_gains_an_allow_its_parent_does_not_have() {
        // The regression both reviews asked for: no parent rules, the child adds an allow.
        let mut plain = set();
        plain.rules.clear();
        plain.spawn.max_depth = Depth::new(Limit::Unlimited); // so that depth is not what narrows
        let mut asked = plain.clone();
        asked.rules = vec![rule(
            Effect::Allow,
            Matcher::CommandPrefix {
                program: "touch".to_owned(),
                args: Vec::new(),
            },
        )];
        let cut = CapabilityCut::cut(asked.clone(), &effective(plain.clone()));
        assert!(
            cut.effective.set().rules.is_empty(),
            "an allow the parent does not have is not given"
        );
        assert!(cut.effective.set().is_within(&plain));
        assert!(
            !asked.is_within(&plain),
            "a set with that allow is not within the parent"
        );
        assert_eq!(cut.narrowed_fields(), [Field::Rules].into());

        // The parent's ask and deny are inherited even when the child asked for nothing.
        let mut strict = plain.clone();
        strict.rules = vec![deny_shell(), ask_write()];
        let mut asked = plain.clone();
        asked.rules = vec![allow_shell()];
        let cut = CapabilityCut::cut(asked, &effective(strict.clone()));
        assert_eq!(cut.effective.set().rules, vec![deny_shell(), ask_write()]);
        assert!(cut.narrowed_fields().contains(&Field::Rules));

        // An allow both have is kept, once; the parent's restriction comes first.
        let mut generous = plain.clone();
        generous.rules = vec![allow_shell(), ask_write()];
        let mut asked = plain.clone();
        asked.rules = vec![allow_shell(), ask_write()];
        let cut = CapabilityCut::cut(asked, &effective(generous.clone()));
        assert_eq!(cut.effective.set().rules, vec![ask_write(), allow_shell()]);
        assert!(cut.narrowed_fields().is_empty());
        // A parent's allow the child did not ask for is not forced on the child.
        let cut = CapabilityCut::cut(plain.clone(), &effective(generous.clone()));
        assert_eq!(
            cut.effective.set().rules,
            vec![ask_write()],
            "only the restriction is inherited"
        );
        assert!(cut.effective.set().is_within(&generous));
        assert!(cut.narrowed_fields().is_empty());

        // The child's own asks and denies narrow freely, after the parent's; an identical rule is
        // not repeated; the parent's allow that was not asked for is not forced on the child.
        let mut asked = plain.clone();
        asked.rules = vec![deny_shell(), ask_write(), deny_shell()];
        let cut = CapabilityCut::cut(asked, &effective(generous.clone()));
        assert_eq!(cut.effective.set().rules, vec![ask_write(), deny_shell()]);
        assert!(cut.narrowed_fields().is_empty());
        assert!(cut.effective.set().is_within(&generous));
        assert!(
            !generous.is_within(cut.effective.set()),
            "the parent's allow is not the child's"
        );
    }

    #[test]
    fn depth_shrinks_down_the_tree() {
        let mut root = set();
        root.spawn.max_depth = Depth::new(Limit::Finite(3));
        root.spawn.max_children = Limit::Unlimited;
        let mut level = effective(root.clone());
        for expected in [2, 1] {
            let mut asked = level.set().clone();
            asked.spawn.max_depth = Depth::new(Limit::Unlimited); // asks for more than it gets
            let cut = CapabilityCut::cut(asked, &level);
            level = cut.effective;
            assert_eq!(
                level.set().spawn.max_depth,
                Depth::new(Limit::Finite(expected))
            );
            assert!(level.set().spawn.may, "may, while the depth is above zero");
            assert!(level.set().is_within(&root));
        }
        // Depth zero: the next cut may not spawn, whatever it asks.
        let mut asked = level.set().clone();
        asked.spawn.max_depth = Depth::new(Limit::Unlimited);
        let cut = CapabilityCut::cut(asked, &level);
        assert!(!cut.effective.set().spawn.may);
        assert_eq!(
            cut.effective.set().spawn.max_depth,
            Depth::new(Limit::Finite(0))
        );
        assert!(cut.narrowed_fields().contains(&Field::SpawnMay));
        assert!(!cut.effective.set().spawn.may && cut.effective.set().is_within(level.set()));
        // A hand-made set that may spawn at depth zero is within nothing.
        let mut contradiction = cut.effective.set().clone();
        contradiction.spawn.may = true;
        assert!(!contradiction.is_within(&root));
        // Unlimited is not worn down.
        let mut endless = set();
        endless.spawn.max_depth = Depth::new(Limit::Unlimited);
        let asked = endless.clone();
        assert_eq!(
            CapabilityCut::cut(asked, &effective(endless))
                .effective
                .set()
                .spawn
                .max_depth,
            Depth::new(Limit::Unlimited)
        );
    }

    #[test]
    fn the_mcp_grants_intersect() {
        let server = |s: &str| McpTarget::Server(s.to_owned());
        let tool = |s: &str, t: &str| McpTarget::Tool {
            server: s.to_owned(),
            tool: t.to_owned(),
        };
        let grants = |list: &[McpTarget]| list.iter().cloned().collect::<BTreeSet<_>>();
        assert_eq!(
            grants(&[server("docs"), server("git")]).meet(&grants(&[
                tool("docs", "search"),
                tool("git", "commit"),
                tool("nope", "x")
            ])),
            grants(&[tool("docs", "search"), tool("git", "commit")])
        );
        assert_eq!(
            grants(&[tool("docs", "search")]).meet(&grants(&[server("docs")])),
            grants(&[tool("docs", "search")])
        );
        assert_eq!(
            grants(&[server("a")]).meet(&grants(&[server("b")])),
            grants(&[])
        );
        assert!(grants(&[tool("docs", "search")]).within(&grants(&[server("docs")])));
        assert!(!grants(&[server("docs")]).within(&grants(&[tool("docs", "search")])));
        assert!(server("docs").includes(&tool("docs", "search")));
        assert!(!tool("docs", "search").includes(&server("docs")));
    }

    #[test]
    fn nothing_narrowed_means_the_set_was_within() {
        let parent = set();
        let cut = CapabilityCut::cut(parent.clone(), &effective(parent.clone()));
        // Everything is the parent's to give, except one level of depth, which it keeps.
        let mut expected = parent.clone();
        expected.spawn.max_depth = Depth::new(Limit::Finite(2));
        assert_eq!(cut.effective.set(), &expected);
        assert_eq!(cut.narrowed_fields(), [Field::SpawnMaxDepth].into());

        let mut within = parent.clone();
        within.mode = Mode::Plan;
        within.tools.remove("search");
        within.spawn.max_children = Limit::Finite(1);
        within.spawn.max_depth = Depth::new(Limit::Finite(2));
        let cut = CapabilityCut::cut(within.clone(), &effective(parent.clone()));
        assert_eq!(cut.effective.set(), &within);
        assert!(cut.narrowed_fields().is_empty());
        // Inheriting the parent's restrictions is not a narrowing when they were asked for; an
        // allow the parent did not have is one.
        let mut asked = within.clone();
        asked.rules = vec![allow_shell()];
        let cut = CapabilityCut::cut(asked, &effective(parent));
        assert_eq!(cut.narrowed_fields(), [Field::Rules].into());
    }

    #[test]
    fn every_leaf_is_reported_by_its_path() {
        let names: Vec<&str> = Field::ALL.iter().map(|f| f.name()).collect();
        assert_eq!(
            names,
            [
                "mode",
                "rules",
                "fs.read",
                "fs.write",
                "net.hosts",
                "tools",
                "mcp",
                "spawn.max_depth",
                "spawn.may",
                "spawn.max_children",
                "spawn.profiles",
                "spawn.nodes",
                "outward",
                "budget.tokens",
                "budget.cost",
                "budget.wall_time",
                "budget.processes",
                "budget.memory",
                "answer_approvals_for",
            ]
        );
        // Each path indexes the wire form, and the set has no leaf that is not reported.
        let value: serde_json::Value = serde_json::to_value(set()).unwrap();
        for field in Field::ALL {
            let mut at = &value;
            for part in field.name().split('.') {
                at = &at[part];
                assert!(!at.is_null(), "{} is a leaf of the set", field.name());
            }
        }
        assert_eq!(
            serde_json::to_string(&Field::SpawnMaxDepth).unwrap(),
            "\"spawn.max_depth\""
        );
        assert_eq!(
            serde_json::to_value(Field::ALL)
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            Field::ALL.len()
        );
        assert_eq!(Field::ALL[Field::SpawnMay as usize], Field::SpawnMay);
    }
}
