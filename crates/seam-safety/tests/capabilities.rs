//! Property tests of the capability set: the "done when" of 17/F1, that a set cut from a parent is
//! within the parent for random sets, and that no field escapes the cut.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use schemars::schema_for;
use seam_safety::{
    Budget, Capabilities, CapabilityCut, Effect, Field, Fs, Hosts, Matcher, Mode, Net, Outward,
    Roots, Rule, Spawn,
};

/// Sample paths: absolute, the last one spelled with `..`. They are checked against roots and
/// never used as roots.
const ABSOLUTE: [&str; 12] = [
    "/",
    "/a",
    "/a/b",
    "/a/b/c",
    "/a/c",
    "/ab",
    "/b",
    "/b/c",
    "/x",
    "/x/y",
    "/x/y/z",
    "/a/b/../d",
];
/// Absolute paths, comparable.
const COMPARABLE: [&str; 11] = [
    "/", "/a", "/a/b", "/a/b/c", "/a/c", "/ab", "/b", "/b/c", "/x", "/x/y", "/x/y/z",
];
/// Spellings a cut cannot compare: relative, or with `..` in them.
const UNCOMPARABLE: [&str; 7] = ["", ".", "a", "a/b", "./a", "/a/../b", "/a/./b"];
/// Relative spellings only: a set of these is cut to nothing, whatever the parent has.
const RELATIVE: [&str; 4] = ["", ".", "a", "a/b"];

const NAMES: [&str; 6] = ["read", "write", "shell", "search", "ask", "todo"];
const MCP: [&str; 4] = ["docs", "docs/search", "git", "git/commit"];
const HOST_NAMES: [&str; 5] = [
    "example.com",
    "api.example.com",
    "localhost",
    "crates.io",
    "org",
];
const WORDS: [&str; 5] = ["git", "status", "rm", "-rf", "src"];
const GLOBS: [&str; 3] = ["*.toml", "/work/**", "src/**/*.rs"];
const REASONS: [&str; 3] = ["", "ask a person", "never"];
const PROFILES: [&str; 4] = ["lead", "worker", "reviewer", "planner"];
const NODES: [&str; 3] = ["here", "there", "rowan"];

fn from(pool: &'static [&str]) -> impl Strategy<Value = String> {
    (0..pool.len()).prop_map(move |i| pool[i].to_owned())
}

fn names(pool: &'static [&str], size: Range<usize>) -> impl Strategy<Value = BTreeSet<String>> {
    prop::collection::btree_set(from(pool), size)
}

fn roots(pool: &'static [&str]) -> impl Strategy<Value = Roots> {
    prop::collection::vec(from(pool), 0..4).prop_map(|paths| {
        paths
            .into_iter()
            .map(PathBuf::from)
            .collect::<BTreeSet<_>>()
            .into()
    })
}

/// Roots a cut can compare.
fn comparable_roots() -> impl Strategy<Value = Roots> {
    roots(COMPARABLE.as_slice())
}

/// Roots of any spelling, including ones a cut cannot compare.
fn any_roots() -> impl Strategy<Value = Roots> {
    (comparable_roots(), roots(UNCOMPARABLE.as_slice())).prop_map(|(a, b)| {
        a.iter()
            .map(Path::to_path_buf)
            .chain(b.iter().map(Path::to_path_buf))
            .collect()
    })
}

fn fs(
    read: impl Strategy<Value = Roots> + 'static,
    write: impl Strategy<Value = Roots> + 'static,
) -> impl Strategy<Value = Fs> {
    (read, write).prop_map(|(read, write)| Fs { read, write })
}

fn hosts() -> impl Strategy<Value = Hosts> {
    prop_oneof![
        Just(Hosts::All).boxed(),
        Just(Hosts::None).boxed(),
        names(HOST_NAMES.as_slice(), 0..3)
            .prop_map(Hosts::List)
            .boxed(),
    ]
}

fn rule() -> impl Strategy<Value = Rule> {
    (
        prop_oneof![Just(Effect::Allow), Just(Effect::Ask), Just(Effect::Deny)],
        prop_oneof![
            from(NAMES.as_slice()).prop_map(Matcher::Tool).boxed(),
            prop::collection::vec(from(WORDS.as_slice()), 0..3)
                .prop_map(Matcher::CommandPrefix)
                .boxed(),
            from(GLOBS.as_slice()).prop_map(Matcher::PathGlob).boxed(),
            from(HOST_NAMES.as_slice()).prop_map(Matcher::Host).boxed(),
            (
                from(MCP.as_slice()),
                prop::option::of(from(WORDS.as_slice()))
            )
                .prop_map(|(server, tool)| Matcher::Mcp { server, tool })
                .boxed(),
        ],
        from(REASONS.as_slice()),
    )
        .prop_map(|(effect, matcher, reason)| Rule {
            effect,
            matcher,
            reason,
        })
}

fn spawn() -> impl Strategy<Value = Spawn> {
    (
        any::<bool>(),
        prop::option::of(any::<u64>()),
        prop::option::of(any::<u64>()),
        names(PROFILES.as_slice(), 0..3),
        names(NODES.as_slice(), 0..2),
    )
        .prop_map(|(may, max_children, max_depth, profiles, nodes)| Spawn {
            may,
            max_children,
            max_depth,
            profiles,
            nodes,
        })
}

fn budget() -> impl Strategy<Value = Budget> {
    (
        prop::option::of(any::<u64>()),
        prop::option::of(any::<u64>()),
        prop::option::of(any::<u64>()),
        prop::option::of(any::<u64>()),
        prop::option::of(any::<u64>()),
    )
        .prop_map(|(tokens, cost, wall_time, processes, memory)| Budget {
            tokens,
            cost,
            wall_time,
            processes,
            memory,
        })
}

fn capabilities_with(files: impl Strategy<Value = Fs>) -> impl Strategy<Value = Capabilities> {
    (
        (0..5u8).prop_map(|i| Mode::ALL[usize::from(i)]),
        prop::collection::vec(rule(), 0..4),
        files,
        hosts().prop_map(|hosts| Net { hosts }),
        names(NAMES.as_slice(), 0..5),
        names(MCP.as_slice(), 0..3),
        spawn(),
        prop::collection::btree_set((0..7u8).prop_map(|i| Outward::ALL[usize::from(i)]), 0..5),
        budget(),
        names(HOST_NAMES.as_slice(), 0..3),
    )
        .prop_map(
            |(mode, rules, fs, net, tools, mcp, spawn, outward, budget, answer_approvals_for)| {
                Capabilities {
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
                }
            },
        )
}

/// Any set, including roots a cut cannot compare.
fn capabilities() -> impl Strategy<Value = Capabilities> {
    capabilities_with(fs(any_roots(), any_roots()))
}

/// A set whose roots a cut can compare.
fn clean_capabilities() -> impl Strategy<Value = Capabilities> {
    capabilities_with(fs(comparable_roots(), comparable_roots()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// The "done when" of the issue: effective ⊆ parent, for random sets.
    #[test]
    fn the_effective_set_is_within_the_parent(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested, &parent);
        prop_assert!(cut.effective.is_within(&parent));
    }

    /// The cut is of both: effective ⊆ requested too.
    #[test]
    fn the_effective_set_is_within_the_request(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested, &parent);
        prop_assert!(cut.effective.is_within(&cut.requested));
    }

    /// A child's child is within its grandparent: capabilities only shrink down the tree.
    #[test]
    fn a_grandchild_is_within_its_grandparent(
        grandparent in capabilities(),
        parent in capabilities(),
        requested in capabilities(),
    ) {
        let child = parent.cut_from(&grandparent);
        let grandchild = requested.cut_from(&child);
        prop_assert!(grandchild.is_within(&grandparent));
        prop_assert!(grandchild.is_within(&parent));
        prop_assert!(grandchild.is_within(&requested));
    }

    /// Cutting a set from itself, or cutting a cut again, changes nothing.
    #[test]
    fn cutting_twice_changes_nothing(requested in clean_capabilities(), parent in clean_capabilities()) {
        prop_assert_eq!(parent.cut_from(&parent), parent.clone());
        let once = requested.cut_from(&parent);
        prop_assert_eq!(once.cut_from(&parent), once.clone());
        prop_assert_eq!(requested.cut_from(&once), once);
    }

    /// Every field meets the same either way, except the order of the rules, which is the
    /// parent's first: the cut of `a` from `b` and of `b` from `a` hold the same rules as a set.
    #[test]
    fn the_cut_is_the_same_either_way_except_the_order_of_rules(
        a in capabilities(),
        b in capabilities(),
    ) {
        let ab = a.cut_from(&b);
        let ba = b.cut_from(&a);
        prop_assert_eq!(ab.mode, ba.mode);
        prop_assert_eq!(ab.fs, ba.fs);
        prop_assert_eq!(ab.net, ba.net);
        prop_assert_eq!(ab.tools, ba.tools);
        prop_assert_eq!(ab.mcp, ba.mcp);
        prop_assert_eq!(ab.spawn, ba.spawn);
        prop_assert_eq!(ab.outward, ba.outward);
        prop_assert_eq!(ab.budget, ba.budget);
        prop_assert_eq!(ab.answer_approvals_for, ba.answer_approvals_for);
        prop_assert!(ab.rules.iter().all(|r| ba.rules.contains(r)));
        prop_assert!(ba.rules.iter().all(|r| ab.rules.contains(r)));
    }

    /// A path is allowed only if both allow it: the cut is exact for comparable roots.
    #[test]
    fn a_path_is_allowed_only_if_both_allow_it(
        requested in clean_capabilities(),
        parent in clean_capabilities(),
        sample in from(ABSOLUTE.as_slice()),
    ) {
        let cut = requested.cut_from(&parent);
        let sample = Path::new(&sample);
        for (asked, ceiling, effective) in [
            (&requested.fs.read, &parent.fs.read, &cut.fs.read),
            (&requested.fs.write, &parent.fs.write, &cut.fs.write),
        ] {
            prop_assert_eq!(
                effective.allows(sample),
                asked.allows(sample) && ceiling.allows(sample)
            );
        }
    }

    /// Whatever the spelling of the roots, a cut never allows a path that one of the two does not.
    #[test]
    fn a_cut_never_allows_more_than_either(
        requested in capabilities(),
        parent in capabilities(),
        sample in from(ABSOLUTE.as_slice()),
    ) {
        let cut = requested.cut_from(&parent);
        let sample = Path::new(&sample);
        if cut.fs.read.allows(sample) {
            prop_assert!(requested.fs.read.allows(sample) && parent.fs.read.allows(sample));
        }
        if cut.fs.write.allows(sample) {
            prop_assert!(requested.fs.write.allows(sample) && parent.fs.write.allows(sample));
        }
    }

    /// Relative roots never reach a cut.
    #[test]
    fn a_relative_root_is_never_cut(
        requested in capabilities_with(fs(roots(RELATIVE.as_slice()), roots(RELATIVE.as_slice()))),
        parent in capabilities(),
    ) {
        let cut = requested.cut_from(&parent);
        prop_assert!(cut.fs.read.is_empty() && cut.fs.write.is_empty());
    }

    /// A host is reachable only if both allow it.
    #[test]
    fn a_host_is_reachable_only_if_both_allow_it(
        requested in capabilities(),
        parent in capabilities(),
        host in from(HOST_NAMES.as_slice()),
    ) {
        let cut = requested.cut_from(&parent);
        prop_assert_eq!(
            cut.net.hosts.allows(&host),
            requested.net.hosts.allows(&host) && parent.net.hosts.allows(&host)
        );
    }

    /// What a cut narrows: `narrowed_fields` names exactly the fields that differ.
    #[test]
    fn narrowed_fields_are_the_fields_that_differ(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested, &parent);
        let requested = serde_json::to_value(&cut.requested).unwrap();
        let effective = serde_json::to_value(&cut.effective).unwrap();
        for field in Field::ALL {
            prop_assert_eq!(
                cut.narrowed_fields().contains(&field),
                requested[field.name()] != effective[field.name()]
            );
        }
        prop_assert_eq!(cut.narrowed_fields().is_empty(), cut.requested == cut.effective);
    }

    /// The set survives the wire: text and JSON value round trips, and the keys are the fields.
    #[test]
    fn the_set_survives_the_wire(set in capabilities()) {
        let text = serde_json::to_string(&set).unwrap();
        prop_assert_eq!(serde_json::from_str::<Capabilities>(&text).unwrap(), set.clone());
        let value = serde_json::to_value(&set).unwrap();
        let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut names: Vec<&str> = Field::ALL.into_iter().map(Field::name).collect();
        names.sort_unstable();
        prop_assert_eq!(keys, names);
        prop_assert_eq!(serde_json::from_value::<Capabilities>(value.clone()).unwrap(), set.clone());
        let cut = CapabilityCut::cut(set.clone(), &set);
        let cut_text = serde_json::to_string(&cut).unwrap();
        prop_assert_eq!(serde_json::from_str::<CapabilityCut>(&cut_text).unwrap(), cut);
    }
}

/// The variants of a schema that are plain strings, in order: what an enum looks like on the wire.
/// Empty if the schema has no such variants, which the callers' comparisons then fail on.
fn string_variants(schema: &serde_json::Value) -> Vec<String> {
    schema["oneOf"]
        .as_array()
        .map(|variants| {
            variants
                .iter()
                .filter(|variant| variant["type"] == "string")
                .filter_map(|variant| variant["const"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The structural half of "no field escapes the cut": the schema of `Capabilities`, which is
/// derived from the struct, and `Field::ALL`, which the cut is checked against, must agree. A
/// field added to the struct without a `Field` variant fails here, and so does a variant without
/// a field.
#[test]
fn every_field_of_the_struct_is_a_field_variant_and_no_other() {
    let schema = serde_json::to_value(schema_for!(Capabilities)).unwrap();
    let properties: BTreeSet<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let variants: BTreeSet<&str> = Field::ALL.into_iter().map(Field::name).collect();
    assert_eq!(properties, variants);
    assert_eq!(properties.len(), Field::ALL.len());

    // And `Field` has every variant on the wire, by the same name.
    let field_schema = serde_json::to_value(schema_for!(Field)).unwrap();
    assert_eq!(
        string_variants(&field_schema)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        variants
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
    );
}

/// The names on the wire, pinned by the schema.
#[test]
fn the_schema_pins_the_names() {
    let modes = serde_json::to_value(schema_for!(Mode)).unwrap();
    assert_eq!(
        string_variants(&modes),
        ["plan", "ask", "edit", "auto", "bypass"]
    );
    let outward = serde_json::to_value(schema_for!(Outward)).unwrap();
    assert_eq!(
        string_variants(&outward),
        [
            "push",
            "merge",
            "pull_request",
            "publish",
            "install",
            "cloud",
            "other_node"
        ]
    );
    let effects = serde_json::to_value(schema_for!(Effect)).unwrap();
    assert_eq!(string_variants(&effects), ["allow", "ask", "deny"]);
    let hosts = serde_json::to_value(schema_for!(Hosts)).unwrap();
    assert_eq!(string_variants(&hosts), ["all", "none"]);
    assert!(
        hosts["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["properties"]["list"].is_object())
    );
    // Roots is the list of roots itself, not an object with a field.
    let roots = serde_json::to_value(schema_for!(Roots)).unwrap();
    assert_eq!(roots["type"], "array");
    // Every limit is a number or null, never defaulted: unlimited is said, not assumed.
    let budget = serde_json::to_value(schema_for!(Budget)).unwrap();
    for limit in ["tokens", "cost", "wall_time", "processes", "memory"] {
        assert_eq!(
            budget["properties"][limit]["type"],
            serde_json::json!(["integer", "null"])
        );
        assert!(budget["properties"][limit].get("default").is_none());
    }
    let cost = budget["properties"]["cost"]["description"]
        .as_str()
        .unwrap();
    assert!(cost.contains("millionths"), "{cost}");
}
