//! The tree: the scenario of a fork, everything that is refused, the journal's
//! conflict, what the journal holds, and the properties of the package.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error as _;

use common::*;
use proptest::prelude::*;
use seam_agent::testing::Keyed;
use seam_agent::{
    Applied, Call, Committed, Error, Fork, Journal, MemoryJournal, Operation, Prepared, Record,
    Thread, Threads,
};
use seam_base::ThreadId;
use seam_proto::item::{ItemId, ItemKind, Origin, ToolState, UnknownItem};
use serde_json::{Value, json};

/// What a commit that wrote a record says it did.
fn written(committed: Result<Committed, Error>) -> Applied {
    match committed {
        Ok(Committed::Written(applied)) => applied,
        Ok(Committed::Retained { sequence }) => panic!("retained at {sequence}"),
        Err(why) => panic!("{why}"),
    }
}

/// `op` does not hold: `forest` and `journal` are as they were.
fn refused(
    forest: &mut Threads,
    journal: &mut MemoryJournal,
    op: &Operation,
    expected: impl FnOnce(&Error) -> bool,
) {
    let (before, records) = (forest.clone(), journal.len());
    let error = match commit(forest, journal, std::slice::from_ref(op), None) {
        Ok(Committed::Written(applied)) => panic!("accepted {op:?}: {applied:?}"),
        Ok(Committed::Retained { sequence }) => panic!("retained {op:?} at {sequence}"),
        Err(error) => error,
    };
    assert!(expected(&error), "{op:?}: {error}");
    assert_eq!(forest, &before, "{op:?} changed the trees");
    assert_eq!(journal.len(), records, "{op:?} was written");
}

/// A record of several operations does not hold: `forest` and `journal` are
/// as they were.
fn refused_record(
    forest: &mut Threads,
    journal: &mut MemoryJournal,
    operations: &[Operation],
    expected: impl FnOnce(&Error) -> bool,
) {
    let (before, records) = (forest.clone(), journal.len());
    let error = match commit(forest, journal, operations, None) {
        Ok(Committed::Written(applied)) => panic!("accepted {operations:?}: {applied:?}"),
        Ok(Committed::Retained { sequence }) => panic!("retained {operations:?} at {sequence}"),
        Err(error) => error,
    };
    assert!(expected(&error), "{operations:?}: {error}");
    assert_eq!(forest, &before, "{operations:?} changed the trees");
    assert_eq!(journal.len(), records, "{operations:?} was written");
}

fn is_unknown_thread(n: u64) -> impl FnOnce(&Error) -> bool {
    move |error| matches!(error, Error::UnknownThread { thread: t } if *t == thread(n))
}

#[test]
fn a_fork_shares_its_origins_history_by_reference() {
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    ok(&mut forest, &mut journal, &start(1));
    ok(&mut forest, &mut journal, &say(1, None, "one"));
    ok(&mut forest, &mut journal, &say(1, Some(at(1, 0)), "two"));
    ok(&mut forest, &mut journal, &say(1, Some(at(1, 1)), "three"));
    assert_eq!(shown(&forest, 1), ["1:0", "1:1", "1:2"]);

    // The fork's history is the origin's up to the fork point, and it holds
    // none of it: a pointer and a position.
    ok(&mut forest, &mut journal, &fork(2, 1, at(1, 1)));
    let b = forest.get(thread(2)).expect("the fork");
    assert_eq!(
        b.fork(),
        Some(Fork {
            origin: thread(1),
            at: at(1, 1)
        })
    );
    assert!(b.items().is_empty());
    assert_eq!(b.leaf(), Some(at(1, 1)));
    assert_eq!(shown(&forest, 2), ["1:0", "1:1"]);
    let origin = forest.get(thread(1)).expect("the origin");
    for (shared, original) in forest
        .active_branch(thread(2))
        .expect("the fork")
        .iter()
        .zip(origin.items())
    {
        assert!(std::ptr::eq(*shared, original), "a copy");
    }

    // Each goes its own way, and neither sees the other.
    ok(&mut forest, &mut journal, &say(2, Some(at(1, 1)), "from b"));
    ok(&mut forest, &mut journal, &say(1, Some(at(1, 2)), "four"));
    assert_eq!(shown(&forest, 1), ["1:0", "1:1", "1:2", "1:3"]);
    assert_eq!(shown(&forest, 2), ["1:0", "1:1", "2:0"]);

    // The origin branches at the fork point: a sibling of the fork's leaf,
    // which the fork does not see.
    ok(&mut forest, &mut journal, &branch(1, at(1, 1)));
    ok(&mut forest, &mut journal, &say(1, Some(at(1, 1)), "five"));
    assert_eq!(shown(&forest, 1), ["1:0", "1:1", "1:4"]);
    assert_eq!(shown(&forest, 2), ["1:0", "1:1", "2:0"]);

    // The fork branches inside the shared history; nothing is deleted.
    ok(&mut forest, &mut journal, &branch(2, at(1, 0)));
    ok(
        &mut forest,
        &mut journal,
        &say(2, Some(at(1, 0)), "from b again"),
    );
    assert_eq!(shown(&forest, 2), ["1:0", "2:1"]);
    assert_eq!(forest.get(thread(2)).expect("the fork").items().len(), 2);

    // A fork of the fork, at an item of the first origin: one pointer, however
    // many levels up the item is.
    ok(&mut forest, &mut journal, &fork(3, 2, at(1, 1)));
    assert_eq!(shown(&forest, 3), ["1:0", "1:1"]);
    assert_eq!(
        forest.get(thread(3)).and_then(Thread::fork),
        Some(Fork {
            origin: thread(2),
            at: at(1, 1)
        })
    );
    // ... and one at an item of the fork itself.
    ok(&mut forest, &mut journal, &fork(4, 2, at(2, 1)));
    assert_eq!(shown(&forest, 4), ["1:0", "2:1"]);
    ok(&mut forest, &mut journal, &say(4, Some(at(2, 1)), "from d"));
    assert_eq!(shown(&forest, 4), ["1:0", "2:1", "4:0"]);
    assert_eq!(shown(&forest, 2), ["1:0", "2:1"]);

    // Every item kept where it was committed.
    assert_eq!(forest.len(), 4);
    assert_eq!(forest.get(thread(1)).map(|t| t.items().len()), Some(5));
    assert_eq!(journal.len(), 14);

    // The journal alone gives the same trees.
    let replayed = replay(&journal);
    assert_eq!(replayed, forest);
    assert_eq!(replayed.get(thread(4)).map(Thread::revision), Some(2));
    assert_eq!(replayed.applied(), 14);

    // Whose history is shared: the first origin by every fork down the line,
    // the fork by its own forks, and the last fork by nobody.
    assert!(forest.is_shared(thread(1)));
    assert!(forest.is_shared(thread(2)));
    assert!(!forest.is_shared(thread(4)));
    assert!(!forest.is_shared(thread(99)));
}

#[test]
fn what_an_append_comes_back_with() {
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    let applied = ok(&mut forest, &mut journal, &start_as(1, "worker", "/work"));
    assert_eq!(applied.sequence, 1);
    assert_eq!(applied.revisions, BTreeMap::from([(thread(1), 1)]));
    assert_eq!(applied.items, []);
    assert_eq!(forest.get(thread(1)).map(Thread::revision), Some(1));
    let applied = ok(&mut forest, &mut journal, &say(1, None, "one"));
    assert_eq!((applied.sequence, applied.time), (2, 1));
    assert_eq!(applied.revisions, BTreeMap::from([(thread(1), 2)]));
    assert_eq!(applied.items, [at(1, 0)]);
    assert_eq!(
        forest.item(at(1, 0)).map(|i| (i.parent, i.origin.clone())),
        Some((None, Origin::Person))
    );
    // Positions are the thread's own, one per item, whatever else was committed.
    ok(
        &mut forest,
        &mut journal,
        &fork_as(2, 1, at(1, 0), "reviewer", "/other"),
    );
    let applied = ok(&mut forest, &mut journal, &say(1, Some(at(1, 0)), "two"));
    assert_eq!(applied.items, [at(1, 1)]);
    let applied = ok(&mut forest, &mut journal, &say(2, Some(at(1, 0)), "three"));
    assert_eq!(applied.items, [at(2, 0)]);
    assert_eq!(applied.sequence, 5);
    assert_eq!(applied.revisions, BTreeMap::from([(thread(2), 2)]));
    let applied = ok(&mut forest, &mut journal, &branch(1, at(1, 0)));
    assert_eq!((applied.sequence, applied.items.len()), (6, 0));
    assert_eq!(applied.revisions, BTreeMap::from([(thread(1), 4)]));
    assert_eq!(forest.applied(), 6);

    // A thread keeps the profile and folder it started with, and so does a
    // fork: its own, not its origin's.
    let (origin, forked) = (
        forest.get(thread(1)).expect("the origin"),
        forest.get(thread(2)).expect("the fork"),
    );
    assert_eq!((origin.profile(), origin.folder()), ("worker", "/work"));
    assert_eq!((forked.profile(), forked.folder()), ("reviewer", "/other"));

    // Every origin class is kept as the item's, a fork's copies included.
    let classes = [
        Origin::Person,
        Origin::Project,
        Origin::Tool,
        Origin::Agent,
        Origin::Node,
        Origin::from_wire("web"),
    ];
    let first = forest.get(thread(1)).map_or(0, |t| t.items().len() as u64);
    for (n, class) in classes.iter().enumerate() {
        // Each under the item before it, or under the thread's last item.
        let parent = Some(at(1, if n > 0 { first + n as u64 - 1 } else { 1 }));
        ok(
            &mut forest,
            &mut journal,
            &say_as(1, parent, class.clone(), "class"),
        );
        assert_eq!(
            forest
                .item(at(1, first + n as u64))
                .map(|i| i.origin.clone()),
            Some(class.clone())
        );
    }
    let last = first + classes.len() as u64 - 1;
    ok(&mut forest, &mut journal, &fork(3, 1, at(1, last)));
    assert!(forest.is_shared(thread(1)));
    let replayed = replay(&journal);
    for (n, class) in classes.iter().enumerate() {
        let position = first + n as u64;
        assert_eq!(
            forest.item(at(1, position)).map(|i| i.origin.clone()),
            Some(class.clone())
        );
        assert_eq!(
            replayed.item(at(1, position)).map(|i| i.origin.clone()),
            Some(class.clone())
        );
    }
    assert_eq!(replayed, forest);
}

#[test]
fn what_does_not_hold_is_refused_and_nothing_is_written() {
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    for op in [
        start(1),
        say(1, None, "one"),
        say(1, Some(at(1, 0)), "two"),
        say(1, Some(at(1, 1)), "three"),
        fork(2, 1, at(1, 1)),
        say(1, Some(at(1, 2)), "four"),
        start(5),
        say(5, None, "elsewhere"),
    ] {
        ok(&mut forest, &mut journal, &op);
    }
    let records = journal.len();

    refused(
        &mut forest,
        &mut journal,
        &say(3, Some(at(1, 1)), "…"),
        is_unknown_thread(3),
    );
    refused(
        &mut forest,
        &mut journal,
        &branch(3, at(1, 1)),
        is_unknown_thread(3),
    );
    refused(
        &mut forest,
        &mut journal,
        &fork(3, 9, at(1, 1)),
        is_unknown_thread(9),
    );
    refused(
        &mut forest,
        &mut journal,
        &start(1),
        |error| matches!(error, Error::AlreadyStarted { thread: t } if *t == thread(1)),
    );
    // The ID of the fork is taken, by the fork.
    refused(
        &mut forest,
        &mut journal,
        &fork(2, 1, at(1, 1)),
        |error| matches!(error, Error::AlreadyStarted { thread: t } if *t == thread(2)),
    );

    // An item that is not loaded.
    refused(
        &mut forest,
        &mut journal,
        &fork(3, 1, at(7, 0)),
        |error| matches!(error, Error::NoSuchItem { item: i } if *i == at(7, 0)),
    );
    refused(
        &mut forest,
        &mut journal,
        &say(2, Some(at(1, 9)), "…"),
        |error| matches!(error, Error::NoSuchItem { item: i } if *i == at(1, 9)),
    );
    refused(
        &mut forest,
        &mut journal,
        &branch(1, at(1, 9)),
        |error| matches!(error, Error::NoSuchItem { item: i } if *i == at(1, 9)),
    );
    // An item of the fork itself, asked for as the origin's: the thread it
    // names is the one that committed it.
    refused(
        &mut forest,
        &mut journal,
        &say(2, Some(at(2, 0)), "…"),
        |error| matches!(error, Error::NoSuchItem { item: i } if *i == at(2, 0)),
    );

    // A fork has a history: its first own item needs a parent.
    refused(
        &mut forest,
        &mut journal,
        &say(2, None, "…"),
        |error| matches!(error, Error::NeedsParent { thread: t } if *t == thread(2)),
    );

    // The origin's later item, and a sibling of the fork point: not the fork's.
    let not_visible = |n: u64, item: ItemId| move |error: &Error| matches!(error, Error::NotVisible { thread: t, item: i } if *t == thread(n) && *i == item);
    refused(
        &mut forest,
        &mut journal,
        &say(2, Some(at(1, 3)), "…"),
        not_visible(2, at(1, 3)),
    );
    refused(
        &mut forest,
        &mut journal,
        &branch(2, at(1, 3)),
        not_visible(2, at(1, 3)),
    );
    refused(
        &mut forest,
        &mut journal,
        &say(2, Some(at(1, 2)), "…"),
        not_visible(2, at(1, 2)),
    );
    // Another thread's item, in a thread that is loaded.
    refused(
        &mut forest,
        &mut journal,
        &say(2, Some(at(5, 0)), "…"),
        not_visible(2, at(5, 0)),
    );
    refused(
        &mut forest,
        &mut journal,
        &fork(3, 5, at(1, 0)),
        not_visible(5, at(1, 0)),
    );
    // The origin is a fork: an item of its own origin that it does not share is
    // not the new fork's either.
    refused(
        &mut forest,
        &mut journal,
        &fork(3, 2, at(1, 3)),
        not_visible(2, at(1, 3)),
    );
    // One may not fork at an item of the thread that is forking.
    refused(
        &mut forest,
        &mut journal,
        &fork(1, 1, at(1, 1)),
        |error| matches!(error, Error::AlreadyStarted { thread: t } if *t == thread(1)),
    );

    assert_eq!(journal.len(), records);

    // What holds: the fork continues at its fork point, and the origin
    // continues there too.
    ok(&mut forest, &mut journal, &say(2, Some(at(1, 1)), "from b"));
    ok(&mut forest, &mut journal, &branch(1, at(1, 1)));
    ok(&mut forest, &mut journal, &say(1, Some(at(1, 1)), "five"));
    // A fork may be taken at any committed item of the origin, on the active
    // branch or off it.
    ok(&mut forest, &mut journal, &fork(3, 1, at(1, 2)));
    assert_eq!(shown(&forest, 3), ["1:0", "1:1", "1:2"]);
    assert_eq!(journal.len(), records + 4);

    // Forks of forks see the whole path they share, and nothing else of it:
    // the inherited items are theirs, an item off the path in any thread on
    // it is not.
    ok(&mut forest, &mut journal, &fork(6, 3, at(1, 1)));
    assert_eq!(shown(&forest, 6), ["1:0", "1:1"]);
    ok(&mut forest, &mut journal, &say(6, Some(at(1, 1)), "six"));
    ok(&mut forest, &mut journal, &fork(7, 6, at(6, 0)));
    assert_eq!(shown(&forest, 7), ["1:0", "1:1", "6:0"]);
    // 1:2 is 3's fork point, which 7 does not reach through 6's; 2:0 is in a
    // thread off the path altogether; 6:0 is on it.
    refused(
        &mut forest,
        &mut journal,
        &say(7, Some(at(1, 2)), "…"),
        not_visible(7, at(1, 2)),
    );
    refused(
        &mut forest,
        &mut journal,
        &say(7, Some(at(2, 0)), "…"),
        not_visible(7, at(2, 0)),
    );
    ok(&mut forest, &mut journal, &say(7, Some(at(1, 1)), "seven"));
    assert_eq!(shown(&forest, 7), ["1:0", "1:1", "7:0"]);
    ok(&mut forest, &mut journal, &branch(7, at(6, 0)));
    assert_eq!(shown(&forest, 7), ["1:0", "1:1", "6:0"]);
    assert!(forest.is_shared(thread(1)) && forest.is_shared(thread(6)));
    assert_eq!(journal.len(), records + 4 + 5);
    assert_eq!(replay(&journal), forest);
}

#[test]
fn a_stale_revision_is_a_conflict_and_nothing_changes() {
    // One journal and two hosts: the second decides against a revision the
    // first has passed.
    let mut journal = MemoryJournal::new();
    let mut first = Threads::new();
    ok(&mut first, &mut journal, &start(1));
    ok(&mut first, &mut journal, &say(1, None, "one"));
    assert_eq!(journal.revision(thread(1)), 2);

    let mut stale = Threads::new();
    let error = commit(&mut stale, &mut journal, &[start(1)], None)
        .err()
        .unwrap_or_else(|| {
            panic!("started twice");
        });
    assert!(
        matches!(error, Error::Conflict { thread: t, current: 2 } if t == thread(1)),
        "{error}"
    );
    assert!(stale.is_empty());
    assert_eq!(journal.len(), 2);

    // Reading the journal back is how it decides again.
    let mut second = replay(&journal);
    assert_eq!(second, first);

    // A fork is decided from the origin's tree, so it expects the origin's
    // revision too.
    ok(&mut first, &mut journal, &say(1, Some(at(1, 0)), "two"));
    let (before, records) = (second.clone(), journal.len());
    let error = commit(&mut second, &mut journal, &[fork(2, 1, at(1, 0))], None)
        .err()
        .unwrap_or_else(|| panic!("forked from a stale origin"));
    assert!(
        matches!(error, Error::Conflict { thread: t, current: 3 } if t == thread(1)),
        "{error}"
    );
    assert_eq!(second, before);
    assert_eq!(journal.len(), records);

    // What the second read again is what the first has: the fork commits to
    // the new thread only, and the origin's revision is still the one it had.
    // Reading back from where it holds does the same.
    let applied = block_on(second.catch_up(&journal)).expect("the journal holds");
    assert_eq!(applied.len(), 1);
    assert_eq!(second, first);
    let origin_revision = journal.revision(thread(1));
    ok(&mut second, &mut journal, &fork(2, 1, at(1, 0)));
    assert_eq!(journal.revision(thread(1)), origin_revision);
    assert_eq!(journal.revision(thread(2)), 1);
    assert_eq!(second.get(thread(2)).map(Thread::revision), Some(1));
    ok(&mut first, &mut journal, &say(1, Some(at(1, 1)), "three"));
    assert_eq!(journal.revision(thread(1)), origin_revision + 1);
}

#[test]
fn a_value_the_journal_could_not_read_back_is_refused_and_nothing_is_written() {
    // A known kind's values are read back as numbers, arrays and objects, and
    // the decoder stops at 128 nested ones. An item past the limit is refused
    // before the journal; one at the limit is written and reads back the same.
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    ok(&mut forest, &mut journal, &start(1));
    let limit = seam_agent::MAX_VALUE_DEPTH;
    let too_deep = call(
        1,
        None,
        nested(limit + 1),
        ToolState::Started { attempt: 1 },
    );
    refused(&mut forest, &mut journal, &too_deep, |error| {
        matches!(
            error,
            Error::PayloadTooDeep { thread: t, limit: l } if *t == thread(1) && *l == limit
        )
    });
    let too_deep = call(
        1,
        None,
        json!({}),
        ToolState::Completed {
            result: nested(limit + 1),
        },
    );
    refused(&mut forest, &mut journal, &too_deep, |error| {
        matches!(error, Error::PayloadTooDeep { .. })
    });
    assert_eq!(journal.len(), 1, "only the start was written");

    // Measuring the depth does not recurse: a walk that recursed would
    // overflow the stack on a value this deep. (The value itself is dropped
    // level by level, so it is leaked rather than dropped here.)
    let way_too_deep = call(1, None, nested(200_000), ToolState::Started { attempt: 1 });
    refused(&mut forest, &mut journal, &way_too_deep, |error| {
        matches!(error, Error::PayloadTooDeep { .. })
    });
    std::mem::forget(way_too_deep);

    let at_limit = call(1, None, nested(limit), ToolState::Started { attempt: 1 });
    let applied = ok(&mut forest, &mut journal, &at_limit);
    assert_eq!(applied.items, [at(1, 0)]);
    let at_limit = call(
        1,
        Some(at(1, 0)),
        json!({ "a": [[[]]] }),
        ToolState::Completed {
            result: nested(limit),
        },
    );
    ok(&mut forest, &mut journal, &at_limit);
    let replayed = replay(&journal);
    assert_eq!(replayed, forest);

    // An item of a kind this build does not know is kept as its text, which
    // is read back as it is: however deep it nests, nothing is lost.
    let deep = format!(
        "{{\"kind\":\"future\",\"payload\":{}}}",
        (0..500).fold("null".to_owned(), |inner, _| format!("[{inner}]"))
    );
    let before = journal.len();
    ok(
        &mut forest,
        &mut journal,
        &say_as(1, Some(at(1, 1)), Origin::Node, "n"),
    );
    let op = Operation::Append {
        thread: thread(1),
        parent: Some(at(1, 2)),
        origin: Origin::from_wire("future_origin"),
        kind: unknown(&deep),
    };
    let applied = ok(&mut forest, &mut journal, &op);
    assert_eq!(applied.items, [at(1, 3)]);
    let ItemKind::Unknown(unknown) = &forest.item(at(1, 3)).expect("the item").body else {
        panic!("not unknown");
    };
    assert_eq!(unknown.text(), deep);
    assert!(
        journal
            .record_text(applied.sequence)
            .expect("text")
            .contains(&deep)
    );
    assert_eq!(journal.len(), before + 2);
    let replayed = replay(&journal);
    let ItemKind::Unknown(again) = &replayed.item(at(1, 3)).expect("the item").body else {
        panic!("not unknown");
    };
    assert_eq!(again.text(), deep);
    assert_eq!(replayed, forest);
}

#[test]
fn a_key_the_journal_retained_changes_nothing_and_the_trees_stay_what_the_journal_holds() {
    // The GPT review's case: a keyed call answered by a retained key gave the
    // tree the sequence of the first record, and the tree applied the item a
    // second time: live had one item more than the journal. The journal now
    // says which it was, and the tree changes nothing on a retained answer.
    let mut journal = Keyed::new(MemoryJournal::new());
    let mut live = Threads::new();
    ok(&mut live, &mut journal.inner, &start(1));
    ok(&mut live, &mut journal.inner, &say(1, None, "root"));
    // A host that holds the first two records only.
    let mut behind = replay(&journal.inner);
    let call = Call {
        key: "turn/7/1".to_owned(),
        principal: "person:test".to_owned(),
        method: "turn/start".to_owned(),
        fingerprint: "say keyed under 1:0".to_owned(),
    };
    let keyed = say(1, Some(at(1, 0)), "keyed");
    let first = written(commit(
        &mut live,
        &mut journal,
        std::slice::from_ref(&keyed),
        Some(&call),
    ));
    assert_eq!((first.sequence, first.items), (3, vec![at(1, 1)]));
    let committed = commit(
        &mut live,
        &mut journal,
        std::slice::from_ref(&keyed),
        Some(&call),
    )
    .expect("the journal answers");
    assert_eq!(committed, Committed::Retained { sequence: 3 });
    assert_eq!(live.get(thread(1)).map(|t| t.items().len()), Some(2));
    assert_eq!(live.get(thread(1)).map(Thread::revision), Some(3));
    assert_eq!(journal.inner.len(), 3);
    assert_eq!(replay(&journal.inner), live);

    // The same principal and key under another method is another call, as
    // the store scopes a key to the principal, the method and the key: it is
    // written, not answered with the first call's record.
    let steered = Call {
        method: "turn/steer".to_owned(),
        ..call.clone()
    };
    let second = written(commit(
        &mut live,
        &mut journal,
        std::slice::from_ref(&keyed),
        Some(&steered),
    ));
    assert_eq!((second.sequence, second.items), (4, vec![at(1, 2)]));
    assert_eq!(
        commit(
            &mut live,
            &mut journal,
            std::slice::from_ref(&keyed),
            Some(&steered),
        )
        .expect("the journal answers"),
        Committed::Retained { sequence: 4 }
    );
    assert_eq!(journal.inner.len(), 4);
    assert_eq!(replay(&journal.inner), live);

    // After a restart the same call again: retained, and the trees as they
    // were rebuilt stay as the journal has them.
    let mut again = replay(&journal.inner);
    assert_eq!(
        commit(
            &mut again,
            &mut journal,
            std::slice::from_ref(&keyed),
            Some(&call)
        )
        .expect("the journal answers"),
        Committed::Retained { sequence: 3 }
    );
    assert_eq!(again, live);

    // Another call, under its own key: written, then retained, and not
    // applied a second time.
    let branched = branch(1, at(1, 0));
    let other = Call {
        key: "turn/7/2".to_owned(),
        ..call.clone()
    };
    written(commit(
        &mut live,
        &mut journal,
        std::slice::from_ref(&branched),
        Some(&other),
    ));
    let before = live.clone();
    assert_eq!(
        commit(
            &mut live,
            &mut journal,
            std::slice::from_ref(&branched),
            Some(&other)
        )
        .expect("the journal answers"),
        Committed::Retained { sequence: 5 }
    );
    assert_eq!(live, before);
    assert_eq!(replay(&journal.inner), live);

    // The same key with another request: refused, nothing written.
    let reused = Call {
        fingerprint: "say other under 1:0".to_owned(),
        ..call.clone()
    };
    let (before, records) = (live.clone(), journal.inner.len());
    let error = commit(
        &mut live,
        &mut journal,
        &[say(1, Some(at(1, 0)), "other")],
        Some(&reused),
    )
    .err()
    .unwrap_or_else(|| panic!("took another request under the key"));
    assert!(
        matches!(&error, Error::KeyReused { key } if key == "turn/7/1"),
        "{error}"
    );
    assert_eq!(live, before);
    assert_eq!(journal.inner.len(), records);

    // A tree that never applied the records learns nothing from a retained
    // answer: the records are in the journal, and reading it back is how a
    // tree gets them. (A tree that has applied a start or a fork refuses the
    // second by its own rules before the journal is asked, and a tree without
    // the thread refuses the operation altogether: a host answers a retained
    // key before it builds an operation, so neither reaches this path.)
    assert_eq!(behind.get(thread(1)).map(|t| t.items().len()), Some(1));
    for (op, sequence, call) in [
        (&keyed, 3, &call),
        (&keyed, 4, &steered),
        (&branched, 5, &other),
    ] {
        assert_eq!(
            commit(
                &mut behind,
                &mut journal,
                std::slice::from_ref(op),
                Some(call)
            )
            .expect("the journal answers"),
            Committed::Retained { sequence }
        );
    }
    assert_eq!(behind.get(thread(1)).map(|t| t.items().len()), Some(1));
    assert_eq!(behind.get(thread(1)).and_then(Thread::leaf), Some(at(1, 0)));
    let applied = block_on(behind.catch_up(&journal)).expect("read back");
    assert_eq!(
        applied.iter().map(|a| a.sequence).collect::<Vec<_>>(),
        [3, 4, 5]
    );
    assert_eq!(behind, live);
    assert_eq!(replay(&journal.inner), live);
}

/// A journal with fixed records, to replay what was never checked: each
/// thread's revision counted as the journal counts it, once per record that
/// changes it, whatever the record holds for it.
struct Scripted(Vec<Record>);

impl Scripted {
    /// A record for each of `operations`.
    fn one_each(operations: &[Operation]) -> Self {
        Self::records(operations.iter().map(|op| vec![op.clone()]).collect())
    }

    /// One record for each group of operations, in order.
    fn records(records: Vec<Vec<Operation>>) -> Self {
        let mut counted: BTreeMap<ThreadId, u64> = BTreeMap::new();
        Self(
            records
                .into_iter()
                .enumerate()
                .map(|(index, operations)| {
                    let changed: BTreeSet<ThreadId> =
                        operations.iter().map(Operation::thread).collect();
                    let revisions = changed
                        .iter()
                        .map(|thread| {
                            let revision = counted.entry(*thread).or_insert(0);
                            *revision += 1;
                            (*thread, *revision)
                        })
                        .collect();
                    Record {
                        sequence: index as u64 + 1,
                        time: index as u64,
                        operations,
                        revisions,
                    }
                })
                .collect(),
        )
    }
}

impl Journal for Scripted {
    async fn append(&mut self, _prepared: &Prepared) -> Result<Reply, Error> {
        Err(Error::Store {
            why: "scripted".to_owned(),
        })
    }

    async fn replay(&self, since: u64) -> Result<Vec<Record>, Error> {
        Ok(self
            .0
            .iter()
            .filter(|record| record.sequence > since)
            .cloned()
            .collect())
    }
}

use seam_agent::Reply;

#[test]
fn a_record_that_does_not_hold_is_corrupt_at_its_sequence() {
    let records = [
        start(1),
        say(1, None, "one"),
        // Never started.
        say(2, Some(at(1, 0)), "two"),
    ];
    let journal = Scripted::one_each(&records);
    let error = block_on(Threads::replay(&journal))
        .err()
        .unwrap_or_else(|| panic!("accepted"));
    assert!(
        matches!(error, Error::Corrupt { sequence: 3, .. }),
        "{error}"
    );
    assert!(error.to_string().contains("record 3"), "{error}");
    assert!(std::error::Error::source(&error).is_some());

    // A fork whose origin is not in the journal.
    let journal = Scripted::one_each(&[start(1), fork(2, 9, at(9, 0))]);
    let error = block_on(Threads::replay(&journal))
        .err()
        .unwrap_or_else(|| panic!("accepted"));
    assert!(
        matches!(error, Error::Corrupt { sequence: 2, .. }),
        "{error}"
    );

    // A record read back as what was written, with the revision it answered.
    let mut journal = MemoryJournal::new();
    let mut forest = Threads::new();
    ok(&mut forest, &mut journal, &start(1));
    let applied = ok(&mut forest, &mut journal, &say(1, None, "one"));
    let read = common::records(&journal);
    assert_eq!(read.len(), 2);
    assert_eq!(read[1].operations, [say(1, None, "one")]);
    assert_eq!(read[1].revisions, applied.revisions);
    assert_eq!(read[1].time, applied.time);
}

#[test]
fn a_record_committed_by_others_in_between_is_read_back_with_what_came_before_it() {
    // Two hosts, one journal: the second commits a record the first never
    // saw. The first's next record does not follow the ones it holds, so
    // `finish` refuses to apply it alone and says how far it holds; reading
    // the journal back applies the other's record and its own, in order.
    let mut journal = MemoryJournal::new();
    let mut first = Threads::new();
    ok(&mut first, &mut journal, &start(1));
    ok(&mut first, &mut journal, &say(1, None, "one"));
    let mut second = replay(&journal);
    ok(&mut second, &mut journal, &fork(5, 1, at(1, 0)));
    ok(
        &mut second,
        &mut journal,
        &say(5, Some(at(1, 0)), "from the fork"),
    );
    assert_eq!(first.applied(), 2);
    assert_eq!(second.applied(), 4);

    // The two phases: the journal wrote it; these trees are behind it.
    let prepared = first
        .prepare(&[say(1, Some(at(1, 0)), "two")], None)
        .expect("holds");
    let reply = block_on(journal.append(&prepared)).expect("written");
    assert_eq!(reply.sequence(), 5);
    let error = first
        .finish(prepared, Ok(reply))
        .err()
        .unwrap_or_else(|| panic!("applied a record past a gap"));
    assert!(
        matches!(
            error,
            Error::Behind {
                applied: 2,
                sequence: 5
            }
        ),
        "{error}"
    );
    assert_eq!(first.applied(), 2);
    let applied = block_on(first.catch_up(&journal)).expect("read back");
    assert_eq!(
        applied.iter().map(|a| a.sequence).collect::<Vec<_>>(),
        [3, 4, 5]
    );
    assert_eq!(applied[2].items, [at(1, 1)]);
    block_on(second.catch_up(&journal)).expect("read back");
    assert_eq!(first, second);

    // In one call: read back, and answered with what the record did.
    let committed =
        commit(&mut first, &mut journal, &[branch(1, at(1, 1))], None).expect("committed");
    let Committed::Written(applied) = &committed else {
        panic!("{committed:?}");
    };
    assert_eq!(applied.sequence, 6);
    ok(&mut second, &mut journal, &start(9));
    let committed = commit(
        &mut first,
        &mut journal,
        &[say(1, Some(at(1, 1)), "three")],
        None,
    )
    .expect("committed");
    let Committed::Written(applied) = &committed else {
        panic!("{committed:?}");
    };
    assert_eq!((applied.sequence, &applied.items), (8, &vec![at(1, 2)]));
    assert_eq!(first.applied(), 8);
    block_on(second.catch_up(&journal)).expect("read back");
    assert_eq!(first, second);
    assert_eq!(replay(&journal), first);
}

#[test]
fn a_written_reply_the_forest_already_holds_applies_nothing_and_answers_what_the_record_did() {
    // The second GPT review's interleaving. Threads 1 to 3 start in one
    // record and thread 1's root is appended. Three more records, one per
    // thread, are written in order, and the last is finished first: the trees
    // are behind it, and reading the journal back applies all three. Then the
    // other answers arrive. Each applied its record a second time, so thread
    // 1 had one item more than the journal. Now nothing is applied again, and
    // each caller gets what its record did when it was applied.
    let mut journal = MemoryJournal::new();
    let mut live = Threads::new();
    ok_record(&mut live, &mut journal, &[start(1), start(2), start(3)]);
    ok(&mut live, &mut journal, &say(1, None, "root"));
    let a = live
        .prepare(&[say(1, Some(at(1, 0)), "A")], None)
        .expect("holds");
    let b = live.prepare(&[say(2, None, "B")], None).expect("holds");
    let c = live.prepare(&[say(3, None, "C")], None).expect("holds");
    let reply_a = block_on(journal.append(&a)).expect("written");
    let reply_b = block_on(journal.append(&b)).expect("written");
    let reply_c = block_on(journal.append(&c)).expect("written");
    assert_eq!(
        (reply_a.sequence(), reply_b.sequence(), reply_c.sequence()),
        (3, 4, 5)
    );
    // Finished out of order: the last is behind what the trees hold.
    let error = live
        .finish(c, Ok(reply_c))
        .err()
        .unwrap_or_else(|| panic!("applied past a gap"));
    assert!(
        matches!(
            error,
            Error::Behind {
                applied: 2,
                sequence: 5
            }
        ),
        "{error}"
    );
    let applied = block_on(live.catch_up(&journal)).expect("read back");
    assert_eq!(
        applied.iter().map(|a| a.sequence).collect::<Vec<_>>(),
        [3, 4, 5]
    );
    assert_eq!(applied[0].items, [at(1, 1)]);
    assert_eq!(applied[1].items, [at(2, 0)]);
    // The first record's answer arrives: nothing is applied again, and what
    // it did is answered, the record as applied.
    let before = live.clone();
    let committed = live.finish(a, Ok(reply_a)).expect("applied once");
    assert_eq!(committed, Committed::Written(applied[0].clone()));
    assert_eq!(live, before);
    // And the second's, a record back.
    let committed = live.finish(b, Ok(reply_b)).expect("applied once");
    assert_eq!(committed, Committed::Written(applied[1].clone()));
    assert_eq!(live, before);
    assert_eq!(live.get(thread(1)).map(|t| t.items().len()), Some(2));
    assert_eq!(live.get(thread(2)).map(|t| t.items().len()), Some(1));
    assert_eq!(shown(&live, 1), ["1:0", "1:1"]);
    assert_eq!(shown(&live, 2), ["2:0"]);
    // The live forest is the journal's, item for item.
    assert_eq!(replay(&journal), live);

    // A written reply for a record the trees did not apply as it says does
    // not hold: one that appends to a thread the record at that sequence did
    // not, and one that appends more than it did.
    let revisions = BTreeMap::from([(thread(2), 1)]);
    for operations in [
        vec![say(2, Some(at(1, 0)), "not what was written")],
        vec![
            say(1, Some(at(1, 0)), "A"),
            say(1, Some(at(1, 1)), "one too many"),
        ],
    ] {
        let error = live
            .finish(
                b_prepared(&operations),
                Ok(Reply::Written(Record {
                    sequence: 3,
                    time: 0,
                    operations,
                    revisions: revisions.clone(),
                })),
            )
            .err()
            .unwrap_or_else(|| panic!("answered a record that was not applied"));
        assert!(
            matches!(error, Error::Corrupt { sequence: 3, .. }),
            "{error}"
        );
        assert_eq!(live, before);
    }
}

/// A `Prepared` for `operations`, as if the trees had checked it.
fn b_prepared(operations: &[Operation]) -> Prepared {
    Prepared {
        expects: BTreeMap::new(),
        changes: operations.iter().map(Operation::thread).collect(),
        operations: operations.to_vec(),
        call: None,
    }
}

#[test]
fn a_record_that_does_not_hold_changes_nothing_and_is_met_again() {
    // Both second reviews found it: a record read back was applied operation
    // by operation, so one that did not hold at its second operation left the
    // first in the trees while `applied` stayed, and the next reading met the
    // first operation's refusal instead of the real cause. The whole record
    // is checked before any of it is applied.
    //
    // The GPT review's: the second operation branches to nothing. The forest
    // holds the first record, as a host would that committed it.
    let mut forest = Threads::new();
    let applied = block_on(forest.catch_up(&Scripted::records(vec![vec![start(1)]])))
        .expect("the first record holds");
    assert_eq!(applied.len(), 1);
    let journal = Scripted::records(vec![
        vec![start(1)],
        vec![say(1, None, "one"), branch(1, at(1, 999))],
    ]);
    let before = forest.clone();
    for _ in 0..2 {
        let error = block_on(forest.catch_up(&journal))
            .err()
            .unwrap_or_else(|| panic!("applied a record that does not hold"));
        assert!(
            matches!(error, Error::Corrupt { sequence: 2, .. }),
            "{error}"
        );
        assert_eq!(forest, before, "the trees changed");
        assert_eq!(forest.get(thread(1)).map(|t| t.items().len()), Some(0));
        assert_eq!(forest.applied(), 1);
        let cause = error
            .source()
            .and_then(|cause| cause.downcast_ref::<Error>());
        assert!(
            matches!(cause, Some(Error::NoSuchItem { item }) if *item == at(1, 999)),
            "{error}"
        );
    }
    // The Claude review's: the second operation is on a thread never started,
    // and the record's revisions say it was. The cause is that, both times,
    // and not the first operation's refusal.
    let journal = Scripted::records(vec![vec![start(9), say(10, None, "x")]]);
    let mut forest = Threads::new();
    for _ in 0..2 {
        let error = block_on(forest.catch_up(&journal))
            .err()
            .unwrap_or_else(|| panic!("accepted"));
        assert!(
            matches!(error, Error::Corrupt { sequence: 1, .. }),
            "{error}"
        );
        assert!(forest.is_empty());
        let cause = error
            .source()
            .and_then(|cause| cause.downcast_ref::<Error>());
        assert!(
            matches!(cause, Some(Error::UnknownThread { thread: t }) if *t == thread(10)),
            "{error}"
        );
    }
    assert!(block_on(Threads::replay(&journal)).is_err());
    // A revision naming a thread no operation started.
    let mut journal = Scripted::records(vec![vec![start(1)]]);
    journal.0[0].revisions.insert(thread(7), 1);
    let mut forest = Threads::new();
    for _ in 0..2 {
        let error = block_on(forest.catch_up(&journal))
            .err()
            .unwrap_or_else(|| panic!("accepted a revision for a thread never started"));
        assert!(
            matches!(error, Error::Corrupt { sequence: 1, .. }),
            "{error}"
        );
        assert!(forest.is_empty());
    }
}

#[test]
fn a_turn_ends_in_one_record() {
    // Commit rule 4 of area 14: a turn's end and what follows from it are one
    // record. Each operation is checked as the ones before it left the trees,
    // so the usage follows the final item and a fork may be taken at that
    // item; the revision moves once; and one that does not hold refuses all.
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    ok(&mut forest, &mut journal, &start(1));
    ok(&mut forest, &mut journal, &say(1, None, "one"));
    // The usage follows the final item of the same record, so it holds; one
    // under an item no operation of the record commits does not, and the
    // whole record is refused, the final item with it.
    refused_record(
        &mut forest,
        &mut journal,
        &[
            say(1, Some(at(1, 0)), "final"),
            say(1, Some(at(1, 2)), "usage"),
        ],
        |error| matches!(error, Error::NoSuchItem { item } if *item == at(1, 2)),
    );
    assert_eq!(journal.len(), 2);
    let applied = ok_record(
        &mut forest,
        &mut journal,
        &[
            say(1, Some(at(1, 0)), "final"),
            say(1, Some(at(1, 1)), "usage"),
            branch(1, at(1, 1)),
            fork(2, 1, at(1, 1)),
        ],
    );
    assert_eq!(applied.sequence, 3);
    assert_eq!(applied.items, [at(1, 1), at(1, 2)]);
    assert_eq!(
        applied.revisions,
        BTreeMap::from([(thread(1), 3), (thread(2), 1)])
    );
    // The fork was taken at the final item, which the record committed, on
    // the branch the record moved the thread to.
    assert_eq!(shown(&forest, 2), ["1:0", "1:1"]);
    assert_eq!(shown(&forest, 1), ["1:0", "1:1"]);
    assert_eq!(journal.len(), 3);
    assert_eq!(records(&journal)[2].operations.len(), 4);
    assert_eq!(replay(&journal), forest);
}

#[test]
fn an_operation_reads_back_from_its_text_whatever_the_order_of_its_fields() {
    // The record is read from its text, so that an item of an unknown kind
    // keeps it. The tag comes first when this build writes; a record with the
    // tag elsewhere is read all the same, and a field that is missing is named.
    let text = r#"{"thread":"thr_00000000000000ab_1_7","op":"append","kind":{"kind":"future","n":1e400},"parent":null,"origin":"future_origin"}"#;
    let operation: Operation = serde_json::from_str(text).expect("an operation");
    let Operation::Append {
        thread: t, kind, ..
    } = &operation
    else {
        panic!("not an append: {operation:?}");
    };
    assert_eq!(*t, thread(7));
    assert_eq!(
        serde_json::to_string(kind).expect("JSON"),
        r#"{"kind":"future","n":1e400}"#
    );
    for (text, expected) in [
        (r#"{"op":"append"}"#, "missing field `thread`"),
        (
            r#"{"op":"start","thread":"thr_00000000000000ab_1_7"}"#,
            "missing field `profile`",
        ),
        (
            r#"{"op":"rewind","thread":"thr_00000000000000ab_1_7"}"#,
            "unknown variant `rewind`",
        ),
        (
            r#"{"op":"append","thread":"thr_00000000000000ab_1_7","parent":null,"origin":"node","kind":7}"#,
            "kind: the kind of an item",
        ),
    ] {
        let error = serde_json::from_str::<Operation>(text)
            .err()
            .unwrap_or_else(|| panic!("accepted {text}"));
        assert!(error.to_string().contains(expected), "{text}: {error}");
    }
}

/// A plain model of the trees, kept from the operations alone and never from
/// the trees: an oracle for everything a tree holds.
#[derive(Debug, Default, Clone, PartialEq)]
struct Model {
    threads: BTreeMap<ThreadId, ModelThread>,
    items: BTreeMap<ItemId, (Option<ItemId>, Origin, ItemKind)>,
}

#[derive(Debug, Clone, PartialEq)]
struct ModelThread {
    profile: String,
    folder: String,
    fork: Option<Fork>,
    own: Vec<ItemId>,
    leaf: Option<ItemId>,
    revision: u64,
}

impl Model {
    /// What a record does, from its operations alone: each one in order, and
    /// then one step of the revision of every thread it changes, whether or
    /// not the record holds an operation for it.
    fn apply_record(&mut self, operations: &[Operation]) {
        for op in operations {
            self.apply(op);
        }
        for thread in operations
            .iter()
            .map(Operation::thread)
            .collect::<BTreeSet<_>>()
        {
            self.threads
                .get_mut(&thread)
                .unwrap_or_else(|| panic!("{thread} was never started"))
                .revision += 1;
        }
    }

    /// What an operation does, from the operation alone.
    fn apply(&mut self, op: &Operation) {
        match op {
            Operation::Start {
                thread,
                profile,
                folder,
            } => {
                self.threads.insert(
                    *thread,
                    ModelThread {
                        profile: profile.clone(),
                        folder: folder.clone(),
                        fork: None,
                        own: Vec::new(),
                        leaf: None,
                        revision: 0,
                    },
                );
            }
            Operation::Fork {
                thread,
                origin,
                at,
                profile,
                folder,
            } => {
                self.threads.insert(
                    *thread,
                    ModelThread {
                        profile: profile.clone(),
                        folder: folder.clone(),
                        fork: Some(Fork {
                            origin: *origin,
                            at: *at,
                        }),
                        own: Vec::new(),
                        leaf: Some(*at),
                        revision: 0,
                    },
                );
            }
            Operation::Append {
                thread,
                parent,
                origin,
                kind,
            } => {
                let model = self
                    .threads
                    .get_mut(thread)
                    .unwrap_or_else(|| panic!("{thread} was never started"));
                let id = ItemId::new(*thread, model.own.len() as u64);
                model.own.push(id);
                model.leaf = Some(id);
                self.items
                    .insert(id, (*parent, origin.clone(), kind.clone()));
            }
            Operation::Branch { thread, to } => {
                let model = self
                    .threads
                    .get_mut(thread)
                    .unwrap_or_else(|| panic!("{thread} was never started"));
                model.leaf = Some(*to);
            }
        }
    }

    /// Whether `forest` is exactly this: every thread, every item, every
    /// field, read one by one.
    fn check(&self, forest: &Threads) -> Result<(), TestCaseError> {
        prop_assert_eq!(forest.len(), self.threads.len());
        for (thread, model) in &self.threads {
            let actual = forest.get(*thread).unwrap_or_else(|| panic!("no {thread}"));
            prop_assert_eq!(actual.profile(), model.profile.as_str());
            prop_assert_eq!(actual.folder(), model.folder.as_str());
            prop_assert_eq!(actual.fork(), model.fork);
            prop_assert_eq!(actual.leaf(), model.leaf);
            prop_assert_eq!(actual.revision(), model.revision);
            prop_assert_eq!(actual.items().len(), model.own.len(), "{}", thread);
            for (position, id) in model.own.iter().enumerate() {
                let item = forest.item(*id).unwrap_or_else(|| panic!("no {id}"));
                let (parent, origin, kind) = self
                    .items
                    .get(id)
                    .unwrap_or_else(|| panic!("{id} is not in the model"));
                prop_assert_eq!(item.id, *id);
                prop_assert_eq!(id.position(), position as u64);
                prop_assert_eq!(item.parent, *parent, "{}", id);
                prop_assert_eq!(&item.origin, origin, "{}", id);
                prop_assert_eq!(&item.body, kind, "{}", id);
            }
        }
        Ok(())
    }
}

/// Threads that are started by hand: the roots of every tree.
fn any_root() -> impl Strategy<Value = u64> {
    1..=4_u64
}

/// Threads only a fork may take, so that a fork finds its ID free.
fn any_fresh() -> impl Strategy<Value = u64> {
    5..=12_u64
}

fn any_thread() -> impl Strategy<Value = u64> {
    1..12_u64
}

fn any_text() -> impl Strategy<Value = String> {
    "[a-z ]{0,24}"
}

fn any_origin() -> impl Strategy<Value = Origin> {
    prop_oneof![
        Just(Origin::Person),
        Just(Origin::Project),
        Just(Origin::Tool),
        Just(Origin::Agent),
        Just(Origin::Node),
        "[a-z_]{1,8}".prop_map(Origin::from_wire),
    ]
}

/// A JSON value a few levels deep.
fn any_value() -> impl Strategy<Value = Value> {
    any_value_in(3)
}

fn any_value_in(depth: u32) -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(depth, 12, 3, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            proptest::collection::vec((any::<String>(), inner), 0..4)
                .prop_map(|entries| Value::Object(entries.into_iter().collect())),
        ]
    })
}

/// An item of the low positions, which are the ones most often committed.
fn low_item() -> impl Strategy<Value = ItemId> {
    (any_thread(), 0..3_u64).prop_map(|(n, position)| at(n, position))
}

/// An item of twelve threads and nine positions, mostly the low positions,
/// which are the ones most often committed.
fn any_item() -> impl Strategy<Value = ItemId> {
    prop_oneof![
        low_item(),
        low_item(),
        (any_thread(), 0..9_u64).prop_map(|(n, position)| at(n, position)),
    ]
}

fn any_start() -> impl Strategy<Value = Operation> {
    (any_root(), any_text(), any_text())
        .prop_map(|(n, profile, folder)| start_as(n, &profile, &folder))
}

fn any_fork() -> impl Strategy<Value = Operation> {
    (
        any_fresh(),
        any_thread(),
        any_item(),
        any_text(),
        any_text(),
    )
        .prop_map(|(n, origin, at, profile, folder)| fork_as(n, origin, at, &profile, &folder))
}

fn any_append() -> impl Strategy<Value = Operation> {
    (
        any_thread(),
        proptest::option::of(any_item()),
        any_origin(),
        any_text(),
    )
        .prop_map(|(n, parent, origin, text)| say_as(n, parent, origin, &text))
}

/// An operation over twelve threads: mostly appends, with starts, forks and
/// branches mixed in. Many do not hold; that is part of the point.
fn any_operation() -> impl Strategy<Value = Operation> {
    prop_oneof![
        any_start(),
        any_fork(),
        any_fork(),
        any_append(),
        any_append(),
        any_append(),
        (any_thread(), any_item()).prop_map(|(n, to)| branch(n, to)),
    ]
}

fn fail(error: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

/// What a test does next, in terms of the trees as they stand. It is resolved
/// against them just before it is committed, so that most of what it does
/// holds, and branches and forks land on older items as well as on leaves.
#[derive(Debug, Clone)]
enum Decision {
    Start(u64),
    /// Fork `new` from `origin`. An even `back` takes an item of the origin's
    /// active branch; an odd one one of the origin's own items, which may be
    /// off that branch.
    Fork {
        new: u64,
        origin: u64,
        back: u8,
    },
    /// Append to `thread` under an item of its active branch: `back` steps
    /// back from the leaf; no parent when the thread has no history.
    Append {
        thread: u64,
        back: u8,
        text: String,
        origin: Origin,
    },
    /// Continue `thread` from an item `back` steps back from its leaf.
    Branch {
        thread: u64,
        back: u8,
    },
}

fn any_decision() -> impl Strategy<Value = Decision> {
    prop_oneof![
        any_root().prop_map(Decision::Start),
        (any_fresh(), any_thread(), any::<u8>()).prop_map(|(new, origin, back)| Decision::Fork {
            new,
            origin,
            back
        }),
        (any_fresh(), any_thread(), any::<u8>()).prop_map(|(new, origin, back)| Decision::Fork {
            new,
            origin,
            back
        }),
        (any_thread(), any::<u8>(), any_text(), any_origin()).prop_map(
            |(thread, back, text, origin)| Decision::Append {
                thread,
                back,
                text,
                origin
            }
        ),
        (any_thread(), any::<u8>(), any_text(), any_origin()).prop_map(
            |(thread, back, text, origin)| Decision::Append {
                thread,
                back,
                text,
                origin
            }
        ),
        (any_thread(), any::<u8>()).prop_map(|(thread, back)| Decision::Branch { thread, back }),
    ]
}

/// The item `back` steps back from the leaf of `thread`'s active branch; the
/// leaf itself for zero. `None` while the thread has no history.
fn stepped_back(forest: &Threads, thread: u64, back: u8) -> Option<ItemId> {
    let path = active(forest, thread);
    (!path.is_empty()).then(|| path[path.len() - 1 - usize::from(back) % path.len()])
}

/// The operation a decision means against `forest` as it is. A thread that is
/// not loaded gives an operation that does not hold, which is part of the test.
fn resolve(forest: &Threads, decision: &Decision) -> Operation {
    match decision {
        Decision::Start(n) => start(*n),
        Decision::Append {
            thread,
            back,
            text,
            origin,
        } => {
            let parent = forest
                .get(common::thread(*thread))
                .and_then(|_| stepped_back(forest, *thread, *back));
            say_as(*thread, parent, origin.clone(), text)
        }
        Decision::Branch { thread, back } => {
            let to = forest
                .get(common::thread(*thread))
                .and_then(|_| stepped_back(forest, *thread, *back))
                .unwrap_or(at(*thread, 0));
            branch(*thread, to)
        }
        Decision::Fork { new, origin, back } => {
            let at = match forest.get(thread(*origin)) {
                None => at(*origin, u64::from(*back)),
                Some(_) if back % 2 == 0 => {
                    stepped_back(forest, *origin, *back).unwrap_or(at(*origin, 0))
                }
                Some(model) if model.items().is_empty() => at(*origin, 0),
                Some(model) => model.items()[usize::from(*back) % model.items().len()].id,
            };
            fork(*new, *origin, at)
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Whatever the sequence, of raw operations (most refused), of resolved
    /// ones (most accepted) and of records of one to three resolved
    /// operations (all or none), the journal alone gives back the same trees,
    /// with the same revisions, and both are what a plain model of the
    /// operations says they are.
    #[test]
    fn any_sequence_of_operations_replays_to_the_same_trees(
        raw in prop::collection::vec(any_operation(), 1..150),
        decisions in prop::collection::vec(any_decision(), 1..250),
        lengths in prop::collection::vec(1_usize..=3, 1..120),
        more in prop::collection::vec(any_decision(), 1..250),
    ) {
        let mut live = Threads::new();
        let mut journal = MemoryJournal::new();
        let mut model = Model::default();
        let mut acknowledged: Vec<Applied> = Vec::new();
        let mut refused = 0_usize;
        /// What a written record must say, and what a refused one must leave.
        struct Outcome<'a> {
            model: &'a mut Model,
            acknowledged: &'a mut Vec<Applied>,
            refused: &'a mut usize,
        }
        impl Outcome<'_> {
            fn check(
                &mut self,
                live: &mut Threads,
                journal: &MemoryJournal,
                before: &Threads,
                records: usize,
                operations: &[Operation],
                committed: Result<Committed, Error>,
            ) -> Result<(), TestCaseError> {
                let (model, acknowledged, refused) =
                    (&mut *self.model, &mut *self.acknowledged, &mut *self.refused);
                match committed {
                    Ok(Committed::Written(applied)) => {
                        prop_assert_eq!(applied.sequence, acknowledged.len() as u64 + 1);
                        let changed: BTreeSet<ThreadId> =
                            operations.iter().map(Operation::thread).collect();
                        prop_assert_eq!(
                            applied.revisions.keys().copied().collect::<Vec<_>>(),
                            changed.iter().copied().collect::<Vec<_>>()
                        );
                        for (thread, revision) in &applied.revisions {
                            prop_assert_eq!(journal.revision(*thread), *revision);
                            prop_assert_eq!(
                                live.get(*thread).map(Thread::revision),
                                Some(*revision)
                            );
                        }
                        prop_assert_eq!(
                            applied.items.len(),
                            operations
                                .iter()
                                .filter(|op| matches!(op, Operation::Append { .. }))
                                .count()
                        );
                        // Every item is where it says, and each thread's items
                        // run up to the last one the record gave it.
                        for item in &applied.items {
                            prop_assert_eq!(live.item(*item).map(|i| i.id), Some(*item));
                        }
                        for thread in applied.items.iter().map(|item| item.thread()).collect::<BTreeSet<_>>() {
                            let last = applied.items.iter().filter(|item| item.thread() == thread).map(|item| item.position()).max();
                            prop_assert_eq!(
                                live.get(thread).map(|t| t.items().len() as u64),
                                last.map(|position| position + 1)
                            );
                        }
                        prop_assert_eq!(live.applied(), applied.sequence);
                        model.apply_record(operations);
                        acknowledged.push(applied);
                    }
                    Ok(Committed::Retained { sequence }) => {
                        panic!("a journal with no keys retained {sequence}");
                    }
                    Err(_) => {
                        *refused += 1;
                        prop_assert!(
                            *live == *before,
                            "{:?} was refused but changed the trees",
                            operations
                        );
                        prop_assert_eq!(
                            journal.len(),
                            records,
                            "{:?} was refused but written",
                            operations
                        );
                    }
                }
                Ok(())
            }
        }
        let mut outcome = Outcome {
            model: &mut model,
            acknowledged: &mut acknowledged,
            refused: &mut refused,
        };
        for op in &raw {
            let (before, records) = (live.clone(), journal.len());
            let committed = commit(&mut live, &mut journal, std::slice::from_ref(op), None);
            outcome.check(&mut live, &journal, &before, records, std::slice::from_ref(op), committed)?;
        }
        for decision in &decisions {
            let op = resolve(&live, decision);
            let (before, records) = (live.clone(), journal.len());
            let committed = commit(&mut live, &mut journal, std::slice::from_ref(&op), None);
            outcome.check(&mut live, &journal, &before, records, &[op], committed)?;
        }
        // Records of one to three resolved operations. Each is resolved
        // against the trees as they are before the record, so that a later
        // one may or may not hold as the earlier ones have left them: both
        // are part of the point, and all or none is what is checked.
        let mut more = more.into_iter();
        let mut multi = 0_usize;
        for length in lengths {
            let ops: Vec<Operation> = (&mut more).take(length).map(|decision| resolve(&live, &decision)).collect();
            if ops.is_empty() {
                break;
            }
            let (before, records) = (live.clone(), journal.len());
            let committed = commit(&mut live, &mut journal, &ops, None);
            if let Ok(Committed::Written(_)) = &committed {
                multi += 1;
            }
            outcome.check(&mut live, &journal, &before, records, &ops, committed)?;
        }
        // All kinds happened: refusals, enough accepted work to build trees, and records of several operations.
        prop_assume!(refused >= 1 && acknowledged.len() >= 2 && multi >= 1);
        prop_assert_eq!(journal.len(), acknowledged.len());
        // The live trees are what the operations say, read one field at a time.
        model.check(&live)?;

        let records = records(&journal);
        prop_assert_eq!(records.len(), acknowledged.len());
        for (record, applied) in records.iter().zip(&acknowledged) {
            prop_assert_eq!(record.sequence, applied.sequence);
            prop_assert_eq!(record.time, applied.time);
            prop_assert_eq!(&record.revisions, &applied.revisions);
        }
        let replayed = replay(&journal);
        prop_assert!(replayed == live);
        model.check(&replayed)?;
        // Reading back from the middle gives the second half the same way: a
        // forest that applied the first half, record by record as the journal
        // answered them, catches up to the live one.
        let half = acknowledged.len() / 2;
        let mut part = Threads::new();
        for record in &records[..half] {
            let prepared = Prepared {
                expects: BTreeMap::new(),
                changes: record.revisions.keys().copied().collect(),
                operations: record.operations.clone(),
                call: None,
            };
            part.finish(prepared, Ok(Reply::Written(record.clone()))).map_err(fail)?;
        }
        assert_eq!(part.applied(), records[half - 1].sequence);
        let applied = block_on(part.catch_up(&journal)).map_err(fail)?;
        prop_assert_eq!(applied.len(), records.len() - half);
        prop_assert!(part == live);

        // A journal copied record by record gives the same trees again.
        let mut copy = MemoryJournal::new();
        for record in &records {
            let prepared = Prepared {
                expects: BTreeMap::new(),
                changes: record.revisions.keys().copied().collect(),
                operations: record.operations.clone(),
                call: None,
            };
            block_on(copy.append(&prepared)).map_err(fail)?;
        }
        assert_eq!(replay(&copy), live);
        model.check(&replay(&copy))?;
    }

    /// Whatever was acknowledged replays byte for byte: an item of a kind this
    /// build does not know comes back as the very text it was given, numbers,
    /// exponents, field order and white space included, however deep it
    /// nests; an item of a known kind comes back as the same value; and an
    /// item of an unknown kind that names a known kind is never an item.
    #[test]
    fn whatever_was_acknowledged_replays_byte_for_byte(
        tags in prop::collection::vec(
            prop_oneof![Just("user".to_owned()), Just("usage".to_owned()), "[a-z_]{1,12}"],
            3..40,
        ),
        members in prop::collection::vec((any::<String>(), any_raw_value(2)), 0..60),
        gaps in prop::collection::vec("[ \t\n]{0,2}", 0..120),
        values in prop::collection::vec((any_value(), any_value()), 0..12),
        deep in 0_u64..600,
    ) {
        let mut texts = Vec::new();
        let mut gaps = gaps.into_iter().cycle();
        let mut gap = || gaps.next().unwrap_or_default();
        for (tag, chunk) in tags.iter().zip(members.chunks(2)) {
            // `{ "kind" : "tag" , "key" : value ... }`, with white space between the tokens.
            let mut text = String::new();
            text.push_str(&gap());
            text.push('{');
            text.push_str(&gap());
            text.push_str("\"kind\":");
            text.push_str(&gap());
            text.push('"');
            text.push_str(tag);
            text.push('"');
            text.push_str(&gap());
            if !chunk.is_empty() {
                text.push(',');
                for (key, value) in chunk {
                    text.push_str(&gap());
                    text.push('"');
                    text.push_str(key);
                    text.push_str("\":");
                    text.push_str(&gap());
                    text.push_str(value);
                    text.push_str(&gap());
                }
            }
            text.push_str(&gap());
            text.push('}');
            texts.push(text);
        }
        let mut deep_text = String::from("{\"kind\":\"deep\",\"payload\":");
        for _ in 0..deep {
            deep_text.push('[');
        }
        deep_text.push_str("null");
        for _ in 0..deep {
            deep_text.push(']');
        }
        deep_text.push('}');
        texts.push(deep_text);
        let mut live = Threads::new();
        let mut journal = MemoryJournal::new();
        let mut parent = None;
        ok(&mut live, &mut journal, &start(1));
        // What was acknowledged, with the text it was given, if it was given as text.
        let mut items: Vec<(ItemId, Option<String>)> = Vec::new();
        let mut never = 0_usize;
        for text in &texts {
            let (before, records) = (live.clone(), journal.len());
            let op = Operation::Append {
                thread: thread(1),
                parent,
                origin: Origin::from_wire("future_origin"),
                kind: match UnknownItem::from_text(text.clone()) {
                    Ok(unknown) => ItemKind::Unknown(unknown),
                    // A known kind, or not an item's kind: there is no such unknown item, so there is nothing to commit.
                    Err(_) => { never += 1; continue; }
                },
            };
            let applied = ok(&mut live, &mut journal, &op);
            let [item] = applied.items[..] else {
                return Err(TestCaseError::fail("an append committed no item"));
            };
            parent = Some(item);
            items.push((item, Some(text.clone())));
            prop_assert_eq!(records + 1, journal.len());
            let _ = before;
        }
        for (arguments, result) in &values {
            let op = call(1, parent, arguments.clone(), ToolState::Completed { result: result.clone() });
            let applied = ok(&mut live, &mut journal, &op);
            let [item] = applied.items[..] else {
                return Err(TestCaseError::fail("an append committed no item"));
            };
            parent = Some(item);
            items.push((item, None));
        }
        prop_assume!(never >= 1 && items.len() >= 2 && texts.iter().any(|t| t.contains("\"deep\"")));

        let replayed = replay(&journal);
        prop_assert!(replayed == live);
        for (id, text) in &items {
            let (live_text, replayed_text) = (
                serde_json::to_string(live.item(*id).expect("live")).map_err(fail)?,
                serde_json::to_string(replayed.item(*id).expect("replayed")).map_err(fail)?,
            );
            prop_assert_eq!(live_text.clone(), replayed_text);
            // Reading the text back again gives the same text: it is a fixed point.
            let again: seam_proto::item::Item = serde_json::from_str(&live_text).map_err(|e| TestCaseError::fail(format!("{live_text}: {e}")))?;
            prop_assert_eq!(serde_json::to_string(&again).map_err(fail)?, live_text.clone());
            if let Some(text) = text {
                let ItemKind::Unknown(unknown) = &live.item(*id).expect("live").body else {
                    return Err(TestCaseError::fail("a known kind was made unknown"));
                };
                // The very text it was given, white space around it aside, as
                // the item's text holds it.
                prop_assert_eq!(unknown.text(), text.trim());
                prop_assert!(live_text.contains(unknown.text()), "{live_text} does not hold {}", unknown.text());
            }
        }
    }

    /// A fork sees its origin's history up to the fork point and nothing the
    /// origin commits after, whatever either does afterwards; and the origin
    /// never sees the fork's items.
    #[test]
    fn a_fork_and_its_origin_never_see_each_others_later_items(
        decisions in prop::collection::vec(any_decision(), 2..300),
    ) {
        let mut forest = Threads::new();
        let mut journal = MemoryJournal::new();
        // Every fork, with the origin's path to the fork point as it was when
        // the fork was taken: all the fork will ever see of the origin.
        let mut forks: Vec<(u64, u64, ItemId, Vec<ItemId>)> = Vec::new();
        let mut later = 0_usize;
        for decision in &decisions {
            let op = resolve(&forest, decision);
            let (before, records) = (forest.clone(), journal.len());
            let accepted = if let Operation::Fork { origin, at, .. } = &op {
                let shared = root_to(&forest, *at);
                let accepted = commit(&mut forest, &mut journal, std::slice::from_ref(&op), None).is_ok();
                if accepted {
                    forks.push((op.thread().counter(), origin.counter(), *at, shared));
                }
                accepted
            } else {
                let accepted = commit(&mut forest, &mut journal, std::slice::from_ref(&op), None).is_ok();
                if accepted && !forks.is_empty() {
                    later += 1;
                }
                accepted
            };
            if !accepted {
                prop_assert!(forest == before, "{:?} was refused but changed the trees", op);
                prop_assert_eq!(journal.len(), records, "{:?} was refused but written", op);
            }
            for (fork, origin, at, shared) in &forks {
                for id in active(&forest, *fork) {
                    if id.thread() == thread(*origin) {
                        prop_assert!(
                            shared.contains(&id),
                            "fork {} sees {} of origin {}, which is not on \
                             the path it shares (fork at {})",
                            fork, id, origin, at
                        );
                    }
                }
                for id in active(&forest, *origin) {
                    prop_assert_ne!(
                        id.thread(),
                        thread(*fork),
                        "origin {} sees the fork's item {}",
                        origin, id
                    );
                }
                // The fork's leaf is one of its own items or on the shared path.
                let leaf = forest.get(thread(*fork)).and_then(Thread::leaf);
                prop_assert!(
                    leaf.is_some_and(|leaf| leaf.thread() == thread(*fork) || shared.contains(&leaf))
                );
            }
        }
        // The sequence exercised the property: forks, and work after them.
        prop_assume!(!forks.is_empty() && later >= 1);
    }
}

/// JSON text of any shape, numbers kept as text: more digits than a double
/// keeps, exponents beyond its range, and spellings a double would shorten.
fn any_raw_value(depth: u32) -> impl Strategy<Value = String> {
    let number = prop_oneof![
        Just("18446744073709551617".to_owned()),
        Just("-9223372036854775809".to_owned()),
        Just("123456789012345678901234567890".to_owned()),
        Just("1e400".to_owned()),
        Just("1e-400".to_owned()),
        Just("1E+2".to_owned()),
        Just("1.50".to_owned()),
        Just("-0.0".to_owned()),
        Just("9007199254740993".to_owned()),
    ];
    let leaf = prop_oneof![
        number,
        any::<bool>().prop_map(|b| b.to_string()),
        Just("null".to_owned()),
        any_text().prop_map(|s| format!("{s:?}")),
    ];
    leaf.prop_recursive(depth, 8, 2, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..3)
                .prop_map(|items| format!("[{}]", items.join(","))),
            proptest::collection::vec((any_text(), inner), 0..3).prop_map(|entries| {
                format!(
                    "{{{}}}",
                    entries
                        .into_iter()
                        .map(|(key, value)| format!("{key:?}:{value}"))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            }),
        ]
    })
}

#[test]
fn the_newer_records_of_the_reviews_pass_through() {
    // The GPT review's fixtures, as a journal: a tag this build does not know
    // with a number too large for a double and an exponent beyond its range,
    // and an origin class it does not know.
    let (mut live, mut journal) = (Threads::new(), MemoryJournal::new());
    ok(&mut live, &mut journal, &start(1));
    for kind in [
        r#"{"kind":"future_item","payload":18446744073709551617}"#,
        r#"{"kind":"future_item","payload":1e400}"#,
        r#"{"a":[1.50,1e2,12345678901234567890123],"z":1,"kind":"wide"}"#,
    ] {
        let parent = live.get(thread(1)).and_then(Thread::leaf);
        let op = Operation::Append {
            thread: thread(1),
            parent,
            origin: Origin::from_wire("future_origin"),
            kind: unknown(kind),
        };
        ok(&mut live, &mut journal, &op);
        assert!(
            journal
                .record_text(journal.len() as u64)
                .expect("text")
                .contains(kind)
        );
    }
    let leaf = live.get(thread(1)).and_then(Thread::leaf).expect("a leaf");
    ok(&mut live, &mut journal, &fork(2, 1, leaf));
    let replayed = replay(&journal);
    assert_eq!(replayed, live);
    for position in 0..3 {
        let ItemKind::Unknown(unknown) = &replayed.item(at(1, position)).expect("item").body else {
            panic!("not unknown");
        };
        assert!(!unknown.text().contains("e+19"), "{}", unknown.text());
    }
}
