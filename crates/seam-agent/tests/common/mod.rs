//! Threads and operations, written shortly.

#![allow(dead_code)]

use std::future::Future;

use seam_agent::{Applied, Call, Committed, Error, Journal, Operation, Threads};
use seam_base::{Incarnation, NodeId, ThreadId};
use seam_proto::item::{CallId, ItemId, ItemKind, Origin, ToolCall, ToolState, UnknownItem, User};
use serde_json::Value;

/// Thread number `n` of the test node.
pub fn thread(n: u64) -> ThreadId {
    ThreadId::new(NodeId(0xab), Incarnation(1), n)
}

/// The item at `position` of thread `n`.
pub fn at(n: u64, position: u64) -> ItemId {
    ItemId::new(thread(n), position)
}

pub fn start(n: u64) -> Operation {
    Operation::Start {
        thread: thread(n),
        profile: "worker".to_owned(),
        folder: "/work".to_owned(),
    }
}

pub fn start_as(n: u64, profile: &str, folder: &str) -> Operation {
    Operation::Start {
        thread: thread(n),
        profile: profile.to_owned(),
        folder: folder.to_owned(),
    }
}

pub fn fork(n: u64, origin: u64, at: ItemId) -> Operation {
    fork_as(n, origin, at, "worker", "/work")
}

pub fn fork_as(n: u64, origin: u64, at: ItemId, profile: &str, folder: &str) -> Operation {
    Operation::Fork {
        thread: thread(n),
        origin: thread(origin),
        at,
        profile: profile.to_owned(),
        folder: folder.to_owned(),
    }
}

/// A user item saying `text`, under `parent`.
pub fn say(n: u64, parent: Option<ItemId>, text: &str) -> Operation {
    say_as(n, parent, Origin::Person, text)
}

/// A user item saying `text`, under `parent`, of the origin class `origin`.
pub fn say_as(n: u64, parent: Option<ItemId>, origin: Origin, text: &str) -> Operation {
    Operation::Append {
        thread: thread(n),
        parent,
        origin,
        kind: ItemKind::User(User {
            text: text.to_owned(),
            attachments: vec![],
            from: "person:test".to_owned(),
        }),
    }
}

/// A tool call record under `parent`, with `arguments` and `state`.
pub fn call(n: u64, parent: Option<ItemId>, arguments: Value, state: ToolState) -> Operation {
    Operation::Append {
        thread: thread(n),
        parent,
        origin: Origin::Agent,
        kind: ItemKind::ToolCall(ToolCall {
            call: CallId("c1".to_owned()),
            name: "read".to_owned(),
            arguments,
            state,
            links: vec![],
        }),
    }
}

/// An item of a kind this build does not know, from the JSON text of its kind.
///
/// # Panics
///
/// If `text` names a kind this build knows, or is not an item's kind.
pub fn unknown(text: &str) -> ItemKind {
    match UnknownItem::from_text(text.to_owned()) {
        Ok(unknown) => ItemKind::Unknown(unknown),
        Err(why) => panic!("{text}: {why}"),
    }
}

/// An array nested `depth` deep around `null`. Built without `json!`, whose
/// temporaries are dropped one level at a time and overflow the stack on a
/// value this deep; such a value is leaked by the test that makes it, for the
/// same reason.
pub fn nested(depth: usize) -> Value {
    (0..depth).fold(Value::Null, |inner, _| Value::Array(vec![inner]))
}

pub fn branch(n: u64, to: ItemId) -> Operation {
    Operation::Branch {
        thread: thread(n),
        to,
    }
}

/// The IDs of the items from the root down to `leaf`, from each item's parent.
pub fn root_to(forest: &seam_agent::Threads, leaf: ItemId) -> Vec<ItemId> {
    let mut path = vec![leaf];
    let mut current = forest.item(leaf).and_then(|item| item.parent);
    while let Some(id) = current {
        path.push(id);
        current = forest.item(id).and_then(|item| item.parent);
    }
    path.reverse();
    path
}

/// The IDs on a thread's active branch.
pub fn active(forest: &seam_agent::Threads, n: u64) -> Vec<ItemId> {
    forest
        .active_branch(thread(n))
        .unwrap_or_else(|why| panic!("thread {n}: {why}"))
        .iter()
        .map(|item| item.id)
        .collect()
}

/// The positions of the items on a thread's active branch, written as
/// `thread:position`.
pub fn shown(forest: &seam_agent::Threads, n: u64) -> Vec<String> {
    active(forest, n)
        .iter()
        .map(|id| {
            let thread = id.thread().counter();
            format!("{thread}:{}", id.position())
        })
        .collect()
}

/// Runs one of the crate's futures: they are ready at the first poll.
pub fn block_on<F: Future>(future: F) -> F::Output {
    seam_agent::testing::block_on(future)
}

/// Commits `operations` as one record and applies what the journal says.
pub fn commit(
    forest: &mut Threads,
    journal: &mut impl Journal,
    operations: &[Operation],
    call: Option<&Call>,
) -> Result<Committed, Error> {
    block_on(forest.commit(journal, operations, call))
}

/// A commit that must have written its record: what it did.
pub fn ok_record(
    forest: &mut Threads,
    journal: &mut impl Journal,
    operations: &[Operation],
) -> Applied {
    match commit(forest, journal, operations, None) {
        Ok(Committed::Written(applied)) => applied,
        Ok(Committed::Retained { sequence }) => panic!("retained at {sequence}"),
        Err(why) => panic!("{operations:?}: {why}"),
    }
}

/// One operation, written: what it did.
pub fn ok(forest: &mut Threads, journal: &mut impl Journal, op: &Operation) -> Applied {
    ok_record(forest, journal, std::slice::from_ref(op))
}

/// Every tree, read back from the journal.
pub fn replay(journal: &impl Journal) -> Threads {
    block_on(Threads::replay(journal)).unwrap_or_else(|why| panic!("{why}"))
}

/// The journal's records, all of them.
pub fn records(journal: &impl Journal) -> Vec<seam_agent::Record> {
    block_on(journal.replay(0)).unwrap_or_else(|why| panic!("{why}"))
}
