//! Property tests of the capability set: the "done when" of 17/F1, that a set cut from a parent is
//! within the parent for random sets, and that no field escapes the cut.
//!
//! The oracle here never calls the crate's cut or containment check: it computes every leaf of the
//! expected cut on its own, from the spelling of paths and the ruling on rules, and asks of each
//! leaf whether it permits what the parent permits. So weakening or dropping any one per-field
//! check in the crate fails here, not just the check that uses it.

use std::collections::BTreeSet;
use std::ops::Range;

use proptest::prelude::*;
use schemars::schema_for;
use seam_proto::capabilities::{
    Budget, Capabilities, Depth, Effect, Fs, Hosts, Limit, Matcher, McpTarget, Mode, Net, Outward,
    Root, Roots, Rule, Spawn,
};
use seam_safety::{CapabilityCut, Cuttable, EffectiveCapabilities, Field};

/// Roots of a `/` tree, so that pairs with one under the other come up.
const UNIX_ROOTS: [&str; 10] = [
    "/", "/a", "/a/b", "/a/b/c", "/a/c", "/ab", "/b", "/b/c", "/x", "/x/y",
];
/// The same tree in drive and share spellings.
const WINDOWS_ROOTS: [&str; 8] = [
    "C:\\",
    "C:\\a",
    "C:\\a\\b",
    "c:/a/b/c",
    "C:\\a\\c",
    "D:\\b",
    "\\\\server\\share\\",
    "\\\\server\\share\\a\\b",
];
/// Sample paths: every root above, and a few more below them.
const SAMPLES: [&str; 22] = [
    "/",
    "/a",
    "/a/b",
    "/a/b/c",
    "/a/b/c/d",
    "/a/c",
    "/ab",
    "/b",
    "/b/c",
    "/x",
    "/x/y",
    "/x/y/z",
    "/x/z",
    "C:\\",
    "C:\\a",
    "C:\\a\\b",
    "C:\\a\\b\\c",
    "C:\\a\\b\\c\\d",
    "C:\\a\\c",
    "D:\\b",
    "\\\\server\\share\\",
    "\\\\server\\share\\a\\b\\c",
];
/// What Windows rewrites when it opens a name: a trailing dot or space, `...`, `CON`, an
/// alternate data stream. F1 keeps them as spellings like any other: accepted, and in a cut only
/// ever narrowing (their meaning is 17/F3's).
const WIN32_REWRITES: [&str; 6] = [
    "C:\\work.\\x",
    "C:\\work \\x",
    "C:\\work\\...\\x",
    "C:\\work\\.. \\x",
    "C:\\work\\CON\\x",
    "C:\\work\\file:stream",
];
/// Anchors as generated: the three kinds of root written right and wrong, with the separators
/// mixed and the two device namespaces.
const ANCHORS: [&str; 22] = [
    "",
    "/",
    "//",
    "a/",
    "./",
    "C:",
    "C:\\",
    "c:/",
    "D:/",
    "\\",
    "\\a",
    "\\\\",
    "\\\\server",
    "\\\\server\\share",
    "\\\\server/share",
    "\\\\s\\s\\",
    "\\\\?",
    "\\\\?/",
    "\\\\.",
    "\\\\./",
    "\\\\..\\s",
    "\\\\s\\.",
];
/// Components as generated: names, the dropped (`.` and empty) and the refused (`..`), and what
/// Win32 rewrites.
const COMPONENTS: [&str; 13] = [
    "a",
    "b",
    "",
    ".",
    "..",
    "...",
    "?",
    "C:",
    "x.",
    "x ",
    "CON",
    "file:stream",
    "a\\b",
];
const SEPARATORS: [&str; 2] = ["/", "\\"];

const NAMES: [&str; 6] = ["read", "write", "shell", "search", "ask", "todo"];
const MCP: [&str; 4] = ["docs", "git", "nope", "org"];
const TOOLS: [&str; 4] = ["search", "commit", "fetch", "x"];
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

fn root(pool: &'static [&str]) -> impl Strategy<Value = Root> {
    // Spelled any way: the type normalises.
    from(pool)
        .prop_map(|spelling| Root::new(&spelling))
        .prop_filter_map("a root", Result::ok)
}

fn roots(pool: &'static [&str]) -> impl Strategy<Value = Roots> {
    prop::collection::vec(root(pool), 0..4).prop_map(|roots| roots.into_iter().collect())
}

fn any_roots() -> impl Strategy<Value = Roots> {
    (
        roots(UNIX_ROOTS.as_slice()),
        roots(WINDOWS_ROOTS.as_slice()),
        roots(WIN32_REWRITES.as_slice()),
    )
        .prop_map(|(a, b, c)| {
            a.iter()
                .cloned()
                .chain(b.iter().cloned())
                .chain(c.iter().cloned())
                .collect()
        })
}

/// A spelling with the separators mixed: an anchor, then 0 to 4 components, each behind zero or
/// one separator of either kind (`\\?` + `/` + `C:` is `\\?/C:`), with or without a trailing one.
/// Every way of writing a root, and of failing to.
fn spelled() -> impl Strategy<Value = String> {
    (
        from(ANCHORS.as_slice()),
        prop::collection::vec(
            (
                prop::collection::vec(from(SEPARATORS.as_slice()), 0..1),
                from(COMPONENTS.as_slice()),
            ),
            0..4,
        ),
        prop::collection::vec(from(SEPARATORS.as_slice()), 0..1),
    )
        .prop_map(|(anchor, components, trailing)| {
            let mut spelling = anchor;
            for (separators, component) in components {
                spelling.push_str(&separators.concat());
                spelling.push_str(&component);
            }
            spelling.push_str(&trailing.concat());
            spelling
        })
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

fn limit() -> impl Strategy<Value = Limit> {
    prop_oneof![
        Just(Limit::Unlimited).boxed(),
        (0..4u64).prop_map(Limit::Finite).boxed(),
        any::<u64>().prop_map(Limit::Finite).boxed(),
    ]
}

fn depth() -> impl Strategy<Value = Depth> {
    limit().prop_map(Depth::new)
}

fn target() -> impl Strategy<Value = McpTarget> {
    prop_oneof![
        from(MCP.as_slice()).prop_map(McpTarget::Server).boxed(),
        (from(MCP.as_slice()), from(TOOLS.as_slice()))
            .prop_map(|(server, tool)| McpTarget::Tool { server, tool })
            .boxed(),
    ]
}

fn rule() -> impl Strategy<Value = Rule> {
    (
        prop_oneof![Just(Effect::Allow), Just(Effect::Ask), Just(Effect::Deny)],
        prop_oneof![
            from(NAMES.as_slice()).prop_map(Matcher::Tool).boxed(),
            (
                from(WORDS.as_slice()),
                prop::collection::vec(from(WORDS.as_slice()), 0..2),
            )
                .prop_map(|(program, args)| Matcher::CommandPrefix { program, args })
                .boxed(),
            from(GLOBS.as_slice()).prop_map(Matcher::PathGlob).boxed(),
            from(HOST_NAMES.as_slice()).prop_map(Matcher::Host).boxed(),
            target().prop_map(Matcher::Mcp).boxed(),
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
        limit(),
        depth(),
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
    (limit(), limit(), limit(), limit(), limit()).prop_map(
        |(tokens, cost, wall_time, processes, memory)| Budget {
            tokens,
            cost,
            wall_time,
            processes,
            memory,
        },
    )
}

fn capabilities() -> impl Strategy<Value = Capabilities> {
    (
        (0..5u8).prop_map(|i| Mode::ALL[usize::from(i)]),
        prop::collection::vec(rule(), 0..4),
        (any_roots(), any_roots()),
        hosts().prop_map(|hosts| Net { hosts }),
        names(NAMES.as_slice(), 0..5),
        prop::collection::btree_set(target(), 0..3),
        spawn(),
        prop::collection::btree_set((0..7u8).prop_map(|i| Outward::ALL[usize::from(i)]), 0..5),
        budget(),
        names(HOST_NAMES.as_slice(), 0..3),
    )
        .prop_map(
            |(
                mode,
                rules,
                (read, write),
                net,
                tools,
                mcp,
                spawn,
                outward,
                budget,
                answer_approvals_for,
            )| Capabilities {
                mode,
                rules,
                fs: Fs { read, write },
                net,
                tools,
                mcp,
                spawn,
                outward,
                budget,
                answer_approvals_for,
            },
        )
}

// ---- The oracle: every leaf computed from scratch, with no call into the crate's cut.

/// The anchor and segments of a spelling, as the test reads them.
fn parts(spelling: &str) -> (String, Vec<&str>) {
    if let Some(after) = spelling.strip_prefix("\\\\") {
        let mut it = after.split('\\');
        let server = it.next().unwrap_or_default();
        let share = it.next().unwrap_or_default();
        return (
            format!("share:{server}/{share}"),
            it.filter(|s| !s.is_empty()).collect(),
        );
    }
    if let Some(after) = spelling.strip_prefix('/') {
        return (
            "/".to_owned(),
            after.split('/').filter(|s| !s.is_empty()).collect(),
        );
    }
    (
        format!("{}:", &spelling[..2]),
        spelling[3..]
            .split('\\')
            .filter(|s| !s.is_empty())
            .collect(),
    )
}

/// Whether `path` is under `root`, by spelling.
fn under(root: &str, path: &str) -> bool {
    let (root_anchor, root_parts) = parts(root);
    let (path_anchor, path_parts) = parts(path);
    root_anchor == path_anchor && path_parts.starts_with(&root_parts[..])
}

fn oracle_allows(roots: &Roots, path: &str) -> bool {
    roots.iter().any(|root| under(root.as_str(), path))
}

fn oracle_roots(asked: &Roots, ceiling: &Roots) -> Roots {
    let mut common = BTreeSet::new();
    for a in asked.iter() {
        for b in ceiling.iter() {
            if under(b.as_str(), a.as_str()) {
                common.insert(a.clone());
            } else if under(a.as_str(), b.as_str()) {
                common.insert(b.clone());
            }
        }
    }
    common.into()
}

fn oracle_hosts(asked: &Hosts, ceiling: &Hosts) -> Hosts {
    match (asked, ceiling) {
        (Hosts::All, _) => ceiling.clone(),
        (_, Hosts::All) => asked.clone(),
        (Hosts::None, _) | (_, Hosts::None) => Hosts::None,
        (Hosts::List(a), Hosts::List(b)) => Hosts::List(a.intersection(b).cloned().collect()),
    }
}

fn oracle_host_allows(hosts: &Hosts, host: &str) -> bool {
    match hosts {
        Hosts::All => true,
        Hosts::None => false,
        Hosts::List(list) => list.contains(host),
    }
}

/// Whether a target is within a grant: a tool is within its server; anything within itself.
fn target_within(target: &McpTarget, grant: &McpTarget) -> bool {
    match (target, grant) {
        (McpTarget::Tool { server, tool }, McpTarget::Server(s)) => server == s && !tool.is_empty(),
        _ => target == grant,
    }
}

fn oracle_mcp(asked: &BTreeSet<McpTarget>, ceiling: &BTreeSet<McpTarget>) -> BTreeSet<McpTarget> {
    let mut common = BTreeSet::new();
    for a in asked {
        for b in ceiling {
            // The deeper of the two when one covers the other.
            if target_within(a, b) {
                common.insert(a.clone());
            } else if target_within(b, a) {
                common.insert(b.clone());
            }
        }
    }
    common
}

/// The ruling on rules: the parent's asks and denies, then the child's asks and denies, then the
/// allows both have; nothing twice.
fn oracle_rules(asked: &[Rule], ceiling: &[Rule]) -> Vec<Rule> {
    let mut out: Vec<Rule> = Vec::new();
    for rule in ceiling {
        if rule.effect != Effect::Allow && !out.contains(rule) {
            out.push(rule.clone());
        }
    }
    for rule in asked {
        let both = rule.effect != Effect::Allow || ceiling.contains(rule);
        if both && !out.contains(rule) {
            out.push(rule.clone());
        }
    }
    out
}

fn min(a: Limit, b: Limit) -> Limit {
    if a <= b { a } else { b }
}

fn oracle_depth(asked: Depth, ceiling: Depth) -> Depth {
    let one_less = match ceiling.limit() {
        Limit::Unlimited => Limit::Unlimited,
        Limit::Finite(0) => Limit::Finite(0),
        Limit::Finite(n) => Limit::Finite(n - 1),
    };
    Depth::new(min(asked.limit(), one_less))
}

/// The whole cut, leaf by leaf.
fn oracle_cut(requested: &Capabilities, parent: &Capabilities) -> Capabilities {
    let max_depth = oracle_depth(requested.spawn.max_depth, parent.spawn.max_depth);
    Capabilities {
        mode: if requested.mode <= parent.mode {
            requested.mode
        } else {
            parent.mode
        },
        rules: oracle_rules(&requested.rules, &parent.rules),
        fs: Fs {
            read: oracle_roots(&requested.fs.read, &parent.fs.read),
            write: oracle_roots(&requested.fs.write, &parent.fs.write),
        },
        net: Net {
            hosts: oracle_hosts(&requested.net.hosts, &parent.net.hosts),
        },
        tools: requested
            .tools
            .intersection(&parent.tools)
            .cloned()
            .collect(),
        mcp: oracle_mcp(&requested.mcp, &parent.mcp),
        spawn: Spawn {
            max_depth,
            may: requested.spawn.may && parent.spawn.may && max_depth.limit().is_positive(),
            max_children: min(requested.spawn.max_children, parent.spawn.max_children),
            profiles: requested
                .spawn
                .profiles
                .intersection(&parent.spawn.profiles)
                .cloned()
                .collect(),
            nodes: requested
                .spawn
                .nodes
                .intersection(&parent.spawn.nodes)
                .cloned()
                .collect(),
        },
        outward: requested
            .outward
            .intersection(&parent.outward)
            .copied()
            .collect(),
        budget: Budget {
            tokens: min(requested.budget.tokens, parent.budget.tokens),
            cost: min(requested.budget.cost, parent.budget.cost),
            wall_time: min(requested.budget.wall_time, parent.budget.wall_time),
            processes: min(requested.budget.processes, parent.budget.processes),
            memory: min(requested.budget.memory, parent.budget.memory),
        },
        answer_approvals_for: requested
            .answer_approvals_for
            .intersection(&parent.answer_approvals_for)
            .cloned()
            .collect(),
    }
}

/// Whether `child` is within `parent` as a capability set, leaf by leaf, each asked directly:
/// does it permit anything the parent does not?
fn oracle_within(child: &Capabilities, parent: &Capabilities) -> Vec<Field> {
    let mut escapes = Vec::new();
    if child.mode > parent.mode {
        escapes.push(Field::Mode);
    }
    let allows_are_parents = child
        .rules
        .iter()
        .all(|r| r.effect != Effect::Allow || parent.rules.contains(r));
    let restrictions_kept = parent
        .rules
        .iter()
        .all(|r| r.effect == Effect::Allow || child.rules.contains(r));
    if !(allows_are_parents && restrictions_kept) {
        escapes.push(Field::Rules);
    }
    for (field, below, above) in [
        (Field::FsRead, &child.fs.read, &parent.fs.read),
        (Field::FsWrite, &child.fs.write, &parent.fs.write),
    ] {
        if below
            .iter()
            .any(|r| !above.iter().any(|a| under(a.as_str(), r.as_str())))
        {
            escapes.push(field);
        }
    }
    if !hosts_cover(&parent.net.hosts, &child.net.hosts) {
        escapes.push(Field::NetHosts);
    }
    if child.tools.iter().any(|t| !parent.tools.contains(t)) {
        escapes.push(Field::Tools);
    }
    for target in &child.mcp {
        if !parent.mcp.iter().any(|grant| target_within(target, grant)) {
            escapes.push(Field::Mcp);
        }
    }
    if child.spawn.may && !(parent.spawn.may && parent.spawn.max_depth.limit().is_positive()) {
        escapes.push(Field::SpawnMay);
    }
    if child.spawn.max_depth.limit() > parent.spawn.max_depth.limit().minus_one() {
        escapes.push(Field::SpawnMaxDepth);
    }
    if child.spawn.max_children > parent.spawn.max_children {
        escapes.push(Field::SpawnMaxChildren);
    }
    if !child.spawn.profiles.is_subset(&parent.spawn.profiles) {
        escapes.push(Field::SpawnProfiles);
    }
    if !child.spawn.nodes.is_subset(&parent.spawn.nodes) {
        escapes.push(Field::SpawnNodes);
    }
    if !child.outward.is_subset(&parent.outward) {
        escapes.push(Field::Outward);
    }
    if child.budget.tokens > parent.budget.tokens {
        escapes.push(Field::BudgetTokens);
    }
    if child.budget.cost > parent.budget.cost {
        escapes.push(Field::BudgetCost);
    }
    if child.budget.wall_time > parent.budget.wall_time {
        escapes.push(Field::BudgetWallTime);
    }
    if child.budget.processes > parent.budget.processes {
        escapes.push(Field::BudgetProcesses);
    }
    if child.budget.memory > parent.budget.memory {
        escapes.push(Field::BudgetMemory);
    }
    if !child
        .answer_approvals_for
        .is_subset(&parent.answer_approvals_for)
    {
        escapes.push(Field::AnswerApprovalsFor);
    }
    escapes.sort_unstable();
    escapes.dedup();
    escapes
}

/// Whether `part` permits only what `grant` permits, leaf by leaf, as plain inclusion: the
/// relation a request stands in to what it was given. Only depth and the spawn switch differ from
/// `oracle_within`, where a child is one level below its parent.
fn oracle_included(part: &Capabilities, grant: &Capabilities) -> Vec<Field> {
    let mut escapes = Vec::new();
    if part.mode > grant.mode {
        escapes.push(Field::Mode);
    }
    if part
        .rules
        .iter()
        .any(|r| r.effect == Effect::Allow && !grant.rules.contains(r))
    {
        escapes.push(Field::Rules);
    }
    for (field, below, above) in [
        (Field::FsRead, &part.fs.read, &grant.fs.read),
        (Field::FsWrite, &part.fs.write, &grant.fs.write),
    ] {
        if below
            .iter()
            .any(|r| !above.iter().any(|a| under(a.as_str(), r.as_str())))
        {
            escapes.push(field);
        }
    }
    if !hosts_cover(&grant.net.hosts, &part.net.hosts) {
        escapes.push(Field::NetHosts);
    }
    if !grant.tools.is_superset(&part.tools) {
        escapes.push(Field::Tools);
    }
    if part
        .mcp
        .iter()
        .any(|t| !grant.mcp.iter().any(|g| target_within(t, g)))
    {
        escapes.push(Field::Mcp);
    }
    if part.spawn.may && !grant.spawn.may {
        escapes.push(Field::SpawnMay);
    }
    if part.spawn.max_depth.limit() > grant.spawn.max_depth.limit() {
        escapes.push(Field::SpawnMaxDepth);
    }
    if part.spawn.max_children > grant.spawn.max_children {
        escapes.push(Field::SpawnMaxChildren);
    }
    if !grant.spawn.profiles.is_superset(&part.spawn.profiles) {
        escapes.push(Field::SpawnProfiles);
    }
    if !grant.spawn.nodes.is_superset(&part.spawn.nodes) {
        escapes.push(Field::SpawnNodes);
    }
    if !grant.outward.is_superset(&part.outward) {
        escapes.push(Field::Outward);
    }
    if part.budget.tokens > grant.budget.tokens {
        escapes.push(Field::BudgetTokens);
    }
    if part.budget.cost > grant.budget.cost {
        escapes.push(Field::BudgetCost);
    }
    if part.budget.wall_time > grant.budget.wall_time {
        escapes.push(Field::BudgetWallTime);
    }
    if part.budget.processes > grant.budget.processes {
        escapes.push(Field::BudgetProcesses);
    }
    if part.budget.memory > grant.budget.memory {
        escapes.push(Field::BudgetMemory);
    }
    if !grant
        .answer_approvals_for
        .is_superset(&part.answer_approvals_for)
    {
        escapes.push(Field::AnswerApprovalsFor);
    }
    escapes
}

/// The leaves in which the request lost something: `narrowed_fields`, computed on its own.
fn oracle_narrowed(requested: &Capabilities, effective: &Capabilities) -> BTreeSet<Field> {
    let mut narrowed = BTreeSet::new();
    if requested.mode > effective.mode {
        narrowed.insert(Field::Mode);
    }
    if requested
        .rules
        .iter()
        .any(|r| r.effect == Effect::Allow && !effective.rules.contains(r))
    {
        narrowed.insert(Field::Rules);
    }
    for (field, below, above) in [
        (Field::FsRead, &requested.fs.read, &effective.fs.read),
        (Field::FsWrite, &requested.fs.write, &effective.fs.write),
    ] {
        if below
            .iter()
            .any(|r| !above.iter().any(|a| under(a.as_str(), r.as_str())))
        {
            narrowed.insert(field);
        }
    }
    if !hosts_cover(&effective.net.hosts, &requested.net.hosts) {
        narrowed.insert(Field::NetHosts);
    }
    if !effective.tools.is_superset(&requested.tools) {
        narrowed.insert(Field::Tools);
    }
    if requested
        .mcp
        .iter()
        .any(|t| !effective.mcp.iter().any(|g| target_within(t, g)))
    {
        narrowed.insert(Field::Mcp);
    }
    if requested.spawn.may && !effective.spawn.may {
        narrowed.insert(Field::SpawnMay);
    }
    if requested.spawn.max_depth.limit() > effective.spawn.max_depth.limit() {
        narrowed.insert(Field::SpawnMaxDepth);
    }
    if requested.spawn.max_children > effective.spawn.max_children {
        narrowed.insert(Field::SpawnMaxChildren);
    }
    if !effective
        .spawn
        .profiles
        .is_superset(&requested.spawn.profiles)
    {
        narrowed.insert(Field::SpawnProfiles);
    }
    if !effective.spawn.nodes.is_superset(&requested.spawn.nodes) {
        narrowed.insert(Field::SpawnNodes);
    }
    if !effective.outward.is_superset(&requested.outward) {
        narrowed.insert(Field::Outward);
    }
    if requested.budget.tokens > effective.budget.tokens {
        narrowed.insert(Field::BudgetTokens);
    }
    if requested.budget.cost > effective.budget.cost {
        narrowed.insert(Field::BudgetCost);
    }
    if requested.budget.wall_time > effective.budget.wall_time {
        narrowed.insert(Field::BudgetWallTime);
    }
    if requested.budget.processes > effective.budget.processes {
        narrowed.insert(Field::BudgetProcesses);
    }
    if requested.budget.memory > effective.budget.memory {
        narrowed.insert(Field::BudgetMemory);
    }
    if !effective
        .answer_approvals_for
        .is_superset(&requested.answer_approvals_for)
    {
        narrowed.insert(Field::AnswerApprovalsFor);
    }
    narrowed
}

/// Whether every host `asked` reaches, `granted` reaches.
fn hosts_cover(granted: &Hosts, asked: &Hosts) -> bool {
    match asked {
        Hosts::All => *granted == Hosts::All,
        Hosts::None => true,
        Hosts::List(list) => list.iter().all(|host| oracle_host_allows(granted, host)),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// The "done when" of the issue, with an oracle: the effective set permits nothing, leaf by
    /// leaf, that the parent does not.
    #[test]
    fn the_effective_set_is_within_the_parent(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested, &EffectiveCapabilities::ceiling(parent.clone()));
        prop_assert!(oracle_within(cut.effective.set(), &parent).is_empty());
        prop_assert!(cut.effective.set().is_within(&parent));
    }

    /// The cut is of both: the effective set permits only what the requested set permits, as a
    /// plain inclusion (a request's depth is not a parent's).
    #[test]
    fn the_effective_set_is_within_the_request(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested.clone(), &EffectiveCapabilities::ceiling(parent.clone()));
        prop_assert!(oracle_included(cut.effective.set(), &requested).is_empty());
        prop_assert!(cut.effective.set().is_part_of(&requested));
        // And nothing of what it permits is lost by asking again for it.
        prop_assert!(cut.effective.set().cut_from(&parent).is_part_of(cut.effective.set()));
    }

    /// Every leaf of the cut is the oracle's leaf.
    #[test]
    fn every_leaf_of_the_cut_is_the_oracle_s(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested.clone(), &EffectiveCapabilities::ceiling(parent.clone()));
        prop_assert_eq!(cut.effective.set(), &oracle_cut(&requested, &parent));
    }

    /// What is reported as narrowed is what the request lost, leaf by leaf, and nothing else.
    #[test]
    fn narrowed_fields_are_the_leaves_the_request_lost(requested in capabilities(), parent in capabilities()) {
        let cut = CapabilityCut::cut(requested.clone(), &EffectiveCapabilities::ceiling(parent.clone()));
        prop_assert_eq!(cut.narrowed_fields(), oracle_narrowed(&requested, cut.effective.set()));
    }

    /// What `is_within` and `is_part_of` say, the oracle says: for the two sets, and for the cut
    /// of either by the other, in both relations.
    #[test]
    fn containment_agrees_with_the_oracle(requested in capabilities(), parent in capabilities()) {
        prop_assert_eq!(requested.is_within(&parent), oracle_within(&requested, &parent).is_empty());
        prop_assert_eq!(parent.is_within(&requested), oracle_within(&parent, &requested).is_empty());
        prop_assert_eq!(requested.is_part_of(&parent), oracle_included(&requested, &parent).is_empty());
        prop_assert_eq!(parent.is_part_of(&requested), oracle_included(&parent, &requested).is_empty());
        let both = requested.cut_from(&parent);
        prop_assert_eq!(both.is_within(&parent), oracle_within(&both, &parent).is_empty());
        prop_assert_eq!(both.is_part_of(&requested), oracle_included(&both, &requested).is_empty());
        let back = both.cut_from(&requested);
        prop_assert!(back.is_part_of(&both) && back.is_within(&requested));
    }

    /// A child's child is within every ancestor, and depth wears down by one a level.
    #[test]
    fn a_grandchild_is_within_its_grandparent(
        grandparent in capabilities(),
        parent in capabilities(),
        requested in capabilities(),
    ) {
        let child = parent.cut_from(&grandparent);
        let grandchild = requested.cut_from(&child);
        for ancestor in [&grandparent, &parent] {
            prop_assert!(oracle_within(&grandchild, ancestor).is_empty(), "{ancestor:?}");
        }
        prop_assert!(oracle_included(&grandchild, &requested).is_empty());
        // The grandchild's depth is one less than its parent's, which is one less than the
        // grandparent's or the request's, whichever is smaller.
        let one_less = |d: Depth| match d.limit() {
            Limit::Unlimited => Limit::Unlimited,
            Limit::Finite(n) => Limit::Finite(n.saturating_sub(1)),
        };
        let child_depth = Depth::new(min(parent.spawn.max_depth.limit(), one_less(grandparent.spawn.max_depth)));
        prop_assert_eq!(child.spawn.max_depth, child_depth);
        prop_assert_eq!(grandchild.spawn.max_depth, Depth::new(min(requested.spawn.max_depth.limit(), one_less(child_depth))));
    }

    /// Each leaf's containment check on its own: a set that is the parent's except for one leaf,
    /// widened, is not within the parent, in both relations, whatever the other leaves say. This
    /// is what catches a `within` that always says yes: random pairs escape in some other leaf too
    /// often to show it.
    #[test]
    fn a_single_widened_leaf_is_caught(parent in capabilities(), leaf in 0..19u8, bump in 0..3u8) {
        let mut child = parent.clone();
        let widened = match Field::ALL[usize::from(leaf)] {
            Field::Mode => {
                child.mode = Mode::ALL[(parent.mode as usize + 1).min(4)];
                child.mode != parent.mode
            }
            Field::Rules => {
                child.rules.push(Rule { effect: Effect::Allow, matcher: Matcher::Tool("zzz".to_owned()), reason: String::new() });
                true
            }
            Field::FsRead => {
                child.fs.read = [Root::new("/zzz-widened").unwrap_or_else(|e| panic!("{e}"))].into_iter().chain(parent.fs.read.iter().cloned()).collect();
                true
            }
            Field::FsWrite => {
                child.fs.write = [Root::new("C:\\zzz").unwrap_or_else(|e| panic!("{e}"))].into_iter().chain(parent.fs.write.iter().cloned()).collect();
                true
            }
            Field::NetHosts => match &parent.net.hosts {
                Hosts::All => false,
                Hosts::None => {
                    child.net.hosts = Hosts::List(["zzz.example".to_owned()].into());
                    true
                }
                Hosts::List(list) => {
                    let mut list = list.clone();
                    list.insert("zzz.example".to_owned());
                    child.net.hosts = Hosts::List(list);
                    true
                }
            },
            Field::Tools => child.tools.insert("zzz".to_owned()),
            Field::Mcp => child.mcp.insert(McpTarget::Server("zzz".to_owned())),
            Field::SpawnMaxDepth => {
                child.spawn.max_depth = Depth::new(match parent.spawn.max_depth.limit() {
                    Limit::Unlimited => return Ok(()),
                    Limit::Finite(n) => Limit::Finite(n + u64::from(bump) + 1),
                });
                true
            }
            Field::SpawnMay => {
                child.spawn.may = true;
                true
            }
            Field::SpawnMaxChildren => {
                child.spawn.max_children = match parent.spawn.max_children {
                    Limit::Unlimited => return Ok(()),
                    Limit::Finite(n) => Limit::Finite(n + u64::from(bump) + 1),
                };
                true
            }
            Field::SpawnProfiles => child.spawn.profiles.insert("zzz".to_owned()),
            Field::SpawnNodes => child.spawn.nodes.insert("zzz".to_owned()),
            Field::Outward => child.outward.insert(Outward::ALL[usize::from(bump % 7)]),
            Field::BudgetTokens | Field::BudgetCost | Field::BudgetWallTime | Field::BudgetProcesses | Field::BudgetMemory => {
                let bigger = || if bump == 0 { Limit::Unlimited } else { Limit::Finite(u64::MAX - u64::from(bump)) };
                match Field::ALL[usize::from(leaf)] {
                    Field::BudgetTokens => child.budget.tokens = bigger(),
                    Field::BudgetCost => child.budget.cost = bigger(),
                    Field::BudgetWallTime => child.budget.wall_time = bigger(),
                    Field::BudgetProcesses => child.budget.processes = bigger(),
                    Field::BudgetMemory => child.budget.memory = bigger(),
                    _ => unreachable!(),
                }
                [child.budget.tokens > parent.budget.tokens, child.budget.cost > parent.budget.cost, child.budget.wall_time > parent.budget.wall_time, child.budget.processes > parent.budget.processes, child.budget.memory > parent.budget.memory].into_iter().any(|b| b)
            }
            Field::AnswerApprovalsFor => child.answer_approvals_for.insert("zzz".to_owned()),
        };
        prop_assume!(widened);
        prop_assert_eq!(child.is_within(&parent), oracle_within(&child, &parent).is_empty(), "{:?}", Field::ALL[usize::from(leaf)]);
        prop_assert_eq!(child.is_part_of(&parent), oracle_included(&child, &parent).is_empty(), "{:?}", Field::ALL[usize::from(leaf)]);
    }

    /// Cutting a cut again by the same parent changes nothing.
    #[test]
    fn cutting_twice_changes_nothing(requested in capabilities(), parent in capabilities()) {
        let once = requested.cut_from(&parent);
        prop_assert_eq!(once.cut_from(&parent), once);
    }

    /// Every field but the order of the rules and the wearing of depth meets the same either way.
    #[test]
    fn the_cut_is_the_same_either_way_except_the_order_of_rules(a in capabilities(), b in capabilities()) {
        let ab = a.cut_from(&b);
        let ba = b.cut_from(&a);
        prop_assert_eq!(ab.mode, ba.mode);
        prop_assert_eq!(ab.fs, ba.fs);
        prop_assert_eq!(ab.net, ba.net);
        prop_assert_eq!(ab.tools, ba.tools);
        prop_assert_eq!(ab.mcp, ba.mcp);
        prop_assert_eq!(ab.spawn.max_children, ba.spawn.max_children);
        prop_assert_eq!(ab.spawn.profiles, ba.spawn.profiles);
        prop_assert_eq!(ab.spawn.nodes, ba.spawn.nodes);
        prop_assert_eq!(ab.outward, ba.outward);
        prop_assert_eq!(ab.budget, ba.budget);
        prop_assert_eq!(ab.answer_approvals_for, ba.answer_approvals_for);
        prop_assert!(ab.rules.iter().all(|r| ba.rules.contains(r)));
        prop_assert!(ba.rules.iter().all(|r| ab.rules.contains(r)));
    }

    /// A path is allowed only if both allow it, by spelling, on either kind of root, and on the
    /// spellings Windows rewrites.
    #[test]
    fn a_path_is_allowed_only_if_both_allow_it(
        requested in capabilities(),
        parent in capabilities(),
        sample in from(SAMPLES.as_slice()).prop_union(from(WIN32_REWRITES.as_slice())),
    ) {
        let cut = requested.cut_from(&parent);
        let path = Root::new(&sample).unwrap();
        for (asked, ceiling, effective) in [
            (&requested.fs.read, &parent.fs.read, &cut.fs.read),
            (&requested.fs.write, &parent.fs.write, &cut.fs.write),
        ] {
            prop_assert_eq!(
                effective.lexical_allows(&path),
                asked.lexical_allows(&path) && ceiling.lexical_allows(&path)
            );
            prop_assert_eq!(oracle_allows(effective, &sample), effective.lexical_allows(&path));
        }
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

    /// A tool, an outward action, a profile, a node or a principal is granted only if both grant it.
    #[test]
    fn a_list_entry_is_granted_only_if_both_grant_it(
        requested in capabilities(),
        parent in capabilities(),
        name in from(NAMES.as_slice()),
        outward in (0..7u8),
        profile in from(PROFILES.as_slice()),
        node in from(NODES.as_slice()),
    ) {
        let cut = requested.cut_from(&parent);
        let outward = Outward::ALL[usize::from(outward)];
        prop_assert_eq!(cut.tools.contains(&name), requested.tools.contains(&name) && parent.tools.contains(&name));
        prop_assert_eq!(cut.outward.contains(&outward), requested.outward.contains(&outward) && parent.outward.contains(&outward));
        prop_assert_eq!(cut.spawn.profiles.contains(&profile), requested.spawn.profiles.contains(&profile) && parent.spawn.profiles.contains(&profile));
        prop_assert_eq!(cut.spawn.nodes.contains(&node), requested.spawn.nodes.contains(&node) && parent.spawn.nodes.contains(&node));
        for target in requested.mcp.union(&parent.mcp) {
            let covered = |set: &BTreeSet<McpTarget>| set.iter().any(|g| target_within(target, g));
            prop_assert_eq!(covered(&cut.mcp), covered(&requested.mcp) && covered(&parent.mcp));
        }
    }

    /// Whatever is accepted encodes to a form that decodes to the same root: alone, on the wire,
    /// in a set and through a cut, for every anchor and component with the separators mixed.
    /// The final review found `\\?/C:/work`: accepted, written as `\\?\C:\work`, which the decoder
    /// refused, so a cut that kept it could not be loaded back.
    #[test]
    fn whatever_encodes_also_decodes(spelling in spelled()) {
        if let Ok(root) = Root::new(&spelling) {
            let again = Root::new(root.as_str());
            prop_assert_eq!(again.as_ref(), Ok(&root), "{}", spelling);
            let wire = serde_json::to_string(&root).unwrap();
            let shown = |text: &str| serde_json::from_str::<Root>(text).map_err(|err| err.to_string());
            prop_assert_eq!(shown(&wire), Ok(root.clone()), "{}", spelling);
            let fs = Fs {
                read: Roots::from([root.clone()]),
                write: Roots::new(),
            };
            let cut = fs.cut_from(&fs);
            prop_assert_eq!(cut.clone(), fs, "{}", spelling);
            let wire = serde_json::to_string(&cut).unwrap();
            let shown = |text: &str| serde_json::from_str::<Fs>(text).map_err(|err| err.to_string());
            prop_assert_eq!(shown(&wire), Ok(cut), "{}", spelling);
        }
    }

    /// The set survives the wire, and the wire carries every field.
    #[test]
    fn the_set_survives_the_wire(set in capabilities()) {
        let text = serde_json::to_string(&set).unwrap();
        prop_assert_eq!(serde_json::from_str::<Capabilities>(&text).unwrap(), set.clone());
        let value = serde_json::to_value(&set).unwrap();
        let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        let top: BTreeSet<&str> = Field::ALL.iter().map(|f| f.name().split('.').next().unwrap()).collect();
        prop_assert_eq!(keys, top.into_iter().collect::<Vec<_>>());
        prop_assert_eq!(serde_json::from_value::<Capabilities>(value.clone()).unwrap(), set);
        for field in Field::ALL {
            let mut at = &value;
            for part in field.name().split('.') {
                at = &at[part];
                prop_assert!(!at.is_null(), "{} is a leaf", field.name());
            }
        }
    }
}

/// The structural half of "no field escapes the cut": every top-level field of the struct has a
/// leaf, every leaf's path leads into the wire form, and nothing is optional or ignorable.
#[test]
fn every_field_of_the_struct_is_a_leaf_and_nothing_is_assumed() {
    let schema = serde_json::to_value(schema_for!(Capabilities)).unwrap();
    let properties: BTreeSet<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let required: BTreeSet<&str> = schema["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(properties, required, "every field is required");
    assert_eq!(schema["additionalProperties"], serde_json::json!(false));
    let top: BTreeSet<&str> = Field::ALL
        .iter()
        .map(|f| f.name().split('.').next().unwrap())
        .collect();
    assert_eq!(
        top, properties,
        "every field has a leaf, and every leaf is under a field"
    );

    // The parts too: every field required, unknown fields refused.
    for ty in ["Budget", "Spawn", "Fs", "Net", "Rule"] {
        let part = &schema["$defs"][ty];
        let properties: BTreeSet<&str> = part["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let required: BTreeSet<&str> = part["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(properties, required, "{ty}: every field is required");
        assert_eq!(
            part["additionalProperties"],
            serde_json::json!(false),
            "{ty}: no unknown fields"
        );
    }
    // The leaves of the parts are exactly the leaves the declaration reports.
    let part_leaves: BTreeSet<String> = Field::ALL
        .iter()
        .filter(|f| f.name().contains('.'))
        .map(|f| f.name().to_owned())
        .collect();
    let mut from_schema = BTreeSet::new();
    for (ty, field) in [
        ("Budget", "budget"),
        ("Spawn", "spawn"),
        ("Fs", "fs"),
        ("Net", "net"),
    ] {
        for key in schema["$defs"][ty]["properties"]
            .as_object()
            .unwrap()
            .keys()
        {
            from_schema.insert(format!("{field}.{key}"));
        }
    }
    assert_eq!(part_leaves, from_schema);
}

/// The names on the wire, pinned by the schema and by the one hand-written schema.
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
    // Two explicit forms: a server, or a tool of one; neither reads as the other.
    let targets = serde_json::to_value(schema_for!(McpTarget)).unwrap();
    let forms = targets["oneOf"].as_array().unwrap();
    assert!(
        forms.iter().any(|f| f["properties"]["server"].is_object()
            && f["required"] == serde_json::json!(["server"]))
    );
    assert!(forms.iter().any(
        |f| f["properties"]["tool"]["properties"]["server"].is_object()
            && f["properties"]["tool"]["required"] == serde_json::json!(["server", "tool"])
    ));
    // Roots is the list of roots itself, not an object with a field.
    let roots = serde_json::to_value(schema_for!(Roots)).unwrap();
    assert_eq!(roots["type"], "array");
    // A limit is a whole number or the string "unlimited": never null, never missing.
    let limit = serde_json::to_value(schema_for!(Limit)).unwrap();
    assert_eq!(
        limit["oneOf"],
        serde_json::json!([
            { "type": "integer", "format": "uint64", "minimum": 0 },
            { "type": "string", "const": "unlimited" },
        ])
    );
    let depth = serde_json::to_value(schema_for!(Depth)).unwrap();
    assert!(
        depth["oneOf"] == limit["oneOf"] || depth["$ref"] == serde_json::json!("#/$defs/Limit"),
        "a depth is a limit: {depth}"
    );
    // The rule's match is "match", and a command prefix needs a program.
    let rule = serde_json::to_value(schema_for!(Rule)).unwrap();
    assert!(rule["properties"]["match"].is_object() && rule["properties"].get("matcher").is_none());
    let matcher = serde_json::to_value(schema_for!(Matcher)).unwrap();
    let prefix = matcher["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["properties"]["command_prefix"].is_object())
        .unwrap();
    assert_eq!(
        prefix["properties"]["command_prefix"]["properties"]["program"]["minLength"],
        1
    );
    // A leaf is its path on the wire, and an effective set is not a wire type at all.
    assert_eq!(
        serde_json::to_value(schema_for!(Field)).unwrap()["type"],
        "string"
    );
    let effective = serde_json::to_value(schema_for!(EffectiveCapabilities)).unwrap();
    assert!(effective["$ref"].is_string() || effective["properties"].is_object());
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

/// Nothing on the wire is assumed: omission, misspelling and explicit unlimited are three
/// different things, and only the last decodes.
#[test]
fn the_wire_assumes_nothing() {
    let set = serde_json::to_value(crate_fixture()).unwrap();
    let mut missing = set.clone();
    missing["budget"].as_object_mut().unwrap().remove("tokens");
    assert!(serde_json::from_value::<Budget>(missing["budget"].clone()).is_err());
    let mut misspelt = set.clone();
    misspelt["budget"]["token"] = misspelt["budget"]["tokens"].clone();
    misspelt["budget"].as_object_mut().unwrap().remove("tokens");
    assert!(serde_json::from_value::<Budget>(misspelt["budget"].clone()).is_err());
    let mut null = set.clone();
    null["budget"]["tokens"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<Budget>(null["budget"].clone()).is_err());
    let mut unlimited = set.clone();
    unlimited["budget"]["tokens"] = serde_json::json!("unlimited");
    assert_eq!(
        serde_json::from_value::<Budget>(unlimited["budget"].clone())
            .unwrap()
            .tokens,
        Limit::Unlimited
    );
    // The whole set with an unknown restriction is refused, never read wider.
    let mut extra = set.clone();
    extra["on_ask"] = serde_json::json!("deny");
    assert!(serde_json::from_value::<Capabilities>(extra).is_err());
    // A root that is not anchored, or a match with a missing tool, is refused.
    assert!(serde_json::from_str::<Root>("\"work\"").is_err());
    assert!(serde_json::from_str::<Matcher>("{\"mcp\":{\"tool\":{\"server\":\"docs\"}}}").is_err());
    assert!(
        serde_json::from_str::<Matcher>("{\"mcp\":{\"server\":\"docs\",\"tool\":\"x\"}}").is_err()
    );
}

/// Windows rewrites a trailing dot or space, `...`, `CON` and an alternate data stream when it
/// opens a name. F1 keeps them as spellings like any other: accepted and kept as written, distinct
/// from what they would become, so a cut by the rewritten form is empty and never the reverse. What
/// they open is 17/F3's, beneath the parent's handle (the final review's note).
#[test]
fn win32_rewrites_are_accepted_and_only_narrow() {
    let files = |spelling: &str| Fs {
        read: Roots::from([Root::new(spelling).unwrap_or_else(|err| panic!("{err}"))]),
        write: Roots::new(),
    };
    let work = files("C:\\work");
    let work_x = files("C:\\work\\x");
    for given in WIN32_REWRITES {
        let odd = files(given);
        let root = odd.read.iter().next().unwrap();
        assert_eq!(root.as_str(), given, "kept as written");
        assert_eq!(
            serde_json::from_str::<Fs>(&serde_json::to_string(&odd).unwrap()).unwrap(),
            odd
        );
        // Not the name it would become: a cut with `C:\work\x` is empty either way round.
        assert!(odd.cut_from(&work_x).read.is_empty(), "{given}");
        assert!(work_x.cut_from(&odd).read.is_empty(), "{given}");
        // Under `C:\work` by spelling, as any other root: the cut keeps it when it is under, and
        // nothing when it is not; either way only what both allow.
        let expected = if work.read.lexical_allows(root) {
            odd.read.clone()
        } else {
            Roots::new()
        };
        assert_eq!(odd.cut_from(&work).read, expected, "{given}");
        assert_eq!(work.cut_from(&odd).read, expected, "{given}");
    }
    assert_eq!(
        files("C:\\work\\...")
            .cut_from(&work)
            .read
            .iter()
            .next()
            .unwrap()
            .as_str(),
        "C:\\work\\..."
    );
    assert!(files("C:\\work.").cut_from(&work).read.is_empty());
}

fn crate_fixture() -> Capabilities {
    Capabilities {
        mode: Mode::Ask,
        rules: Vec::new(),
        fs: Fs {
            read: [Root::new("/work").unwrap_or_else(|err| panic!("{err}"))].into(),
            write: Roots::new(),
        },
        net: Net { hosts: Hosts::None },
        tools: BTreeSet::new(),
        mcp: BTreeSet::new(),
        spawn: Spawn {
            may: false,
            max_children: Limit::Finite(0),
            max_depth: Depth::new(Limit::Finite(0)),
            profiles: BTreeSet::new(),
            nodes: BTreeSet::new(),
        },
        outward: BTreeSet::new(),
        budget: Budget {
            tokens: Limit::Finite(1),
            cost: Limit::Finite(1),
            wall_time: Limit::Finite(1),
            processes: Limit::Finite(1),
            memory: Limit::Finite(1),
        },
        answer_approvals_for: BTreeSet::new(),
    }
}
