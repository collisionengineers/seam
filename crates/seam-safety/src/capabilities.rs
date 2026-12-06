//! The capability set, the cut of a child's set from its parent's, and the record of one.
//!
//! Adding a field to [`Capabilities`]: the compiler stops at every literal and pattern marked
//! "no `..`" below, and at the generator in `tests/capabilities.rs`, until the field is named
//! there. Name it and cut it with its type's `Cut`; never copy it through. Then add a variant to
//! [`Field`]: a test fails until the schema of `Capabilities` and `Field::ALL` agree.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::{Fs, Net};
use crate::budget::Budget;
use crate::cut::Cut;
use crate::mode::Mode;
use crate::outward::Outward;
use crate::rule::Rule;
use crate::spawn::Spawn;

/// A principal, as `plans/areas/10-protocol.md` names them (`person:alex@desktop`,
/// `agent:team/name`). A plain string until that area gives principals their type.
pub type Principal = String;

/// What a principal may do: the capability set of "Principals and capabilities" in
/// `plans/areas/17-safety.md`.
///
/// A child's set is cut from its parent's with [`CapabilityCut::cut`], field by field, so that an
/// agent cannot give what it does not have. There is no `Default`: every value names every field,
/// so that a new field cannot slip past a cut unnoticed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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
    /// The MCP servers and tools it may call, as `server` or `server/tool`; not listed means no.
    pub mcp: BTreeSet<String>,
    /// Spawning children.
    pub spawn: Spawn,
    /// The outward actions it may take; each is opt-in and not listed means no, in every mode.
    pub outward: BTreeSet<Outward>,
    /// What it may spend.
    pub budget: Budget,
    /// The principals it may answer approvals for.
    pub answer_approvals_for: BTreeSet<Principal>,
}

impl Capabilities {
    /// `self ∩ parent`, field by field: the set a child gets when it asks for `self` and its parent
    /// has `parent`.
    ///
    /// Per field, as the plan defines it: `mode` is the stricter of the two; `rules` are the
    /// parent's followed by this set's; `fs` and `net` are intersections; `tools`, `mcp`, `outward`
    /// and the spawn allow-lists are intersections; every number in `budget` and `spawn` is the
    /// smaller one.
    pub fn cut_from(&self, parent: &Capabilities) -> Capabilities {
        // no `..`
        Capabilities {
            mode: self.mode.cut_from(&parent.mode),
            rules: self.rules.cut_from(&parent.rules),
            fs: self.fs.cut_from(&parent.fs),
            net: self.net.cut_from(&parent.net),
            tools: self.tools.cut_from(&parent.tools),
            mcp: self.mcp.cut_from(&parent.mcp),
            spawn: self.spawn.cut_from(&parent.spawn),
            outward: self.outward.cut_from(&parent.outward),
            budget: self.budget.cut_from(&parent.budget),
            answer_approvals_for: self
                .answer_approvals_for
                .cut_from(&parent.answer_approvals_for),
        }
    }

    /// Whether every field of `self` is within `parent`'s: `self ⊆ parent`. A set cut from `parent`
    /// always is.
    pub fn is_within(&self, parent: &Capabilities) -> bool {
        // no `..`
        let Capabilities {
            mode,
            rules,
            fs,
            net,
            tools,
            mcp,
            spawn,
            outward,
            budget,
            answer_approvals_for,
        } = self;
        // no `..`
        let Capabilities {
            mode: parent_mode,
            rules: parent_rules,
            fs: parent_fs,
            net: parent_net,
            tools: parent_tools,
            mcp: parent_mcp,
            spawn: parent_spawn,
            outward: parent_outward,
            budget: parent_budget,
            answer_approvals_for: parent_answer_approvals_for,
        } = parent;
        mode.is_within(parent_mode)
            && rules.is_within(parent_rules)
            && fs.is_within(parent_fs)
            && net.is_within(parent_net)
            && tools.is_within(parent_tools)
            && mcp.is_within(parent_mcp)
            && spawn.is_within(parent_spawn)
            && outward.is_within(parent_outward)
            && budget.is_within(parent_budget)
            && answer_approvals_for.is_within(parent_answer_approvals_for)
    }

    /// Whether `self` and `other` differ in `field`.
    pub(crate) fn differs_in(&self, other: &Capabilities, field: Field) -> bool {
        match field {
            Field::Mode => self.mode != other.mode,
            Field::Rules => self.rules != other.rules,
            Field::Fs => self.fs != other.fs,
            Field::Net => self.net != other.net,
            Field::Tools => self.tools != other.tools,
            Field::Mcp => self.mcp != other.mcp,
            Field::Spawn => self.spawn != other.spawn,
            Field::Outward => self.outward != other.outward,
            Field::Budget => self.budget != other.budget,
            Field::AnswerApprovalsFor => self.answer_approvals_for != other.answer_approvals_for,
        }
    }
}

/// One field of [`Capabilities`], named as it is on the wire.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    /// `mode`.
    Mode,
    /// `rules`.
    Rules,
    /// `fs`.
    Fs,
    /// `net`.
    Net,
    /// `tools`.
    Tools,
    /// `mcp`.
    Mcp,
    /// `spawn`.
    Spawn,
    /// `outward`.
    Outward,
    /// `budget`.
    Budget,
    /// `answer_approvals_for`.
    AnswerApprovalsFor,
}

impl Field {
    /// Every field, in the order of `Capabilities`.
    pub const ALL: [Field; 10] = [
        Field::Mode,
        Field::Rules,
        Field::Fs,
        Field::Net,
        Field::Tools,
        Field::Mcp,
        Field::Spawn,
        Field::Outward,
        Field::Budget,
        Field::AnswerApprovalsFor,
    ];

    /// The field's name as it is on the wire.
    pub const fn name(self) -> &'static str {
        match self {
            Field::Mode => "mode",
            Field::Rules => "rules",
            Field::Fs => "fs",
            Field::Net => "net",
            Field::Tools => "tools",
            Field::Mcp => "mcp",
            Field::Spawn => "spawn",
            Field::Outward => "outward",
            Field::Budget => "budget",
            Field::AnswerApprovalsFor => "answer_approvals_for",
        }
    }
}

/// What `spawn` records: the set that was asked for and the set that came out of cutting it from
/// the parent's. Both are kept so that the difference can be shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityCut {
    /// What was asked for.
    pub requested: Capabilities,
    /// `requested ∩ parent`: what the child actually has.
    pub effective: Capabilities,
}

impl CapabilityCut {
    /// Cuts `requested` from `parent`.
    pub fn cut(requested: Capabilities, parent: &Capabilities) -> Self {
        let effective = requested.cut_from(parent);
        debug_assert!(
            effective.is_within(parent),
            "a cut is always within the parent's set"
        );
        debug_assert!(
            effective.is_within(&requested),
            "a cut is always within the requested set"
        );
        Self {
            requested,
            effective,
        }
    }

    /// The fields in which the effective set is narrower than the requested one.
    pub fn narrowed_fields(&self) -> BTreeSet<Field> {
        Field::ALL
            .into_iter()
            .filter(|field| self.requested.differs_in(&self.effective, *field))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::{Hosts, Roots};
    use crate::rule::{Effect, Matcher};

    fn everything_the_plan_lists() -> Capabilities {
        Capabilities {
            mode: Mode::Auto,
            rules: vec![Rule {
                effect: Effect::Deny,
                matcher: Matcher::Tool("shell".to_owned()),
                reason: "no shell for a reviewer".to_owned(),
            }],
            fs: Fs {
                read: Roots::from(["/work"]),
                write: Roots::new(),
            },
            net: Net {
                hosts: Hosts::List(["example.com".to_owned()].into()),
            },
            tools: ["read".to_owned(), "search".to_owned()].into(),
            mcp: ["docs".to_owned()].into(),
            spawn: Spawn {
                may: true,
                max_children: Some(2),
                max_depth: Some(1),
                profiles: ["worker".to_owned()].into(),
                nodes: ["here".to_owned()].into(),
            },
            outward: [Outward::Push].into(),
            budget: Budget {
                tokens: Some(1_000_000),
                cost: None,
                wall_time: None,
                processes: Some(64),
                memory: Some(1 << 30),
            },
            answer_approvals_for: ["agent:team/lead".to_owned()].into(),
        }
    }

    #[test]
    fn a_child_gets_only_what_it_and_its_parent_both_allow() {
        let parent = everything_the_plan_lists();
        let mut asked = parent.clone();
        asked.mode = Mode::Bypass;
        asked.rules.push(Rule {
            effect: Effect::Allow,
            matcher: Matcher::Tool("shell".to_owned()),
            reason: "I would like a shell".to_owned(),
        });
        asked.fs.read = Roots::from(["/work/src", "/etc"]);
        asked.fs.write = Roots::from(["/work"]);
        asked.net.hosts = Hosts::All;
        asked.tools.insert("shell".to_owned());
        asked.mcp.clear();
        asked.spawn.max_children = Some(5);
        asked.spawn.profiles.insert("reviewer".to_owned());
        asked.outward = [Outward::Push, Outward::Merge].into();
        asked.budget.tokens = Some(2_000_000);
        asked.answer_approvals_for.clear();

        let cut = CapabilityCut::cut(asked, &parent);
        let effective = &cut.effective;
        assert_eq!(effective.mode, Mode::Auto); // the stricter of the two
        // The parent's rules first, then the child's; the denial is still there.
        assert_eq!(effective.rules.len(), 2);
        assert_eq!(effective.rules[0], parent.rules[0]);
        assert_eq!(effective.fs.read, Roots::from(["/work/src"])); // /etc is out
        assert_eq!(effective.fs.write, Roots::new()); // the parent has no write roots
        assert_eq!(effective.net.hosts, parent.net.hosts); // all ∩ a list is the list
        assert_eq!(effective.tools, parent.tools); // shell is not the parent's to give
        assert!(effective.mcp.is_empty());
        assert_eq!(effective.spawn.max_children, Some(2));
        assert_eq!(effective.spawn.profiles, ["worker".to_owned()].into());
        assert_eq!(effective.outward, [Outward::Push].into());
        assert_eq!(effective.budget.tokens, Some(1_000_000));
        assert!(effective.answer_approvals_for.is_empty());

        assert!(effective.is_within(&parent));
        assert!(effective.is_within(&cut.requested));
        // What the child asked for beyond the parent, field by field. Rules and mcp are not
        // narrowed: the parent's rules are added, and an empty list cut is the same empty list.
        assert_eq!(
            cut.narrowed_fields(),
            [
                Field::Mode,
                Field::Fs,
                Field::Net,
                Field::Tools,
                Field::Spawn,
                Field::Outward,
                Field::Budget,
            ]
            .into()
        );
    }

    #[test]
    fn nothing_narrowed_means_the_set_was_within() {
        let parent = everything_the_plan_lists();
        let cut = CapabilityCut::cut(parent.clone(), &parent);
        assert_eq!(cut.effective, parent);
        assert!(cut.narrowed_fields().is_empty());

        let mut within = parent.clone();
        within.mode = Mode::Plan;
        within.tools.remove("search");
        within.spawn.max_children = Some(1);
        let cut = CapabilityCut::cut(within.clone(), &parent);
        assert_eq!(cut.effective, within);
        assert!(cut.narrowed_fields().is_empty());
    }

    #[test]
    fn within_goes_down_the_tree() {
        let root = everything_the_plan_lists();
        let mut middle = root.clone();
        middle.mode = Mode::Edit;
        let mut leaf = middle.clone();
        leaf.mode = Mode::Ask;
        leaf.tools.remove("search");
        assert!(leaf.is_within(&middle) && middle.is_within(&root) && leaf.is_within(&root));
        assert!(!middle.is_within(&leaf));
        // Rules only add, so a child's extra ask is within the parent and still there.
        let mut asked = leaf.clone();
        asked.rules.push(Rule {
            effect: Effect::Ask,
            matcher: Matcher::PathGlob("/work/*.toml".to_owned()),
            reason: "config edits".to_owned(),
        });
        let cut = CapabilityCut::cut(asked, &leaf);
        assert_eq!(cut.effective.rules.len(), 2);
        assert!(cut.effective.is_within(&leaf));
    }

    #[test]
    fn the_names_on_the_wire_are_the_fields() {
        let set = everything_the_plan_lists();
        let value: serde_json::Value = serde_json::to_value(&set).unwrap();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        let mut names: Vec<&str> = Field::ALL.into_iter().map(Field::name).collect();
        names.sort_unstable();
        assert_eq!(keys, names);
        // Field itself by name.
        assert_eq!(
            serde_json::to_string(&Field::AnswerApprovalsFor).unwrap(),
            "\"answer_approvals_for\""
        );
        assert_eq!(serde_json::to_string(&Field::Mcp).unwrap(), "\"mcp\"");
        // Unknown fields are ignored (10, rule 2).
        let json = serde_json::to_string(&set).unwrap();
        let with_extra = json.replacen('{', "{\"extra\":1,", 1);
        assert_eq!(
            serde_json::from_str::<Capabilities>(&with_extra).unwrap(),
            set
        );
    }
}
