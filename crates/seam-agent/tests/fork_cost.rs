//! What a fork costs at 1 000 and 50 000 items: it holds a pointer and a
//! position, copies nothing, and takes the same time whatever the origin's
//! length: at the origin's leaf, and at an item of a history the origin itself
//! shares, which the first review found was walked. And what preparing a
//! record of two operations costs beside a host of other long threads, which
//! the second review found grew with the host.
//!
//! `print_fork_cost` is left out of the default run: it prints the numbers.
//! `cargo test -p seam-agent --release --test fork_cost -- --ignored --nocapture`

mod common;

use std::time::{Duration, Instant};

use common::*;
use seam_agent::{Committed, Fork, MemoryJournal, Operation, Thread, Threads};
use seam_proto::item::ItemId;

const SIZES: [usize; 2] = [1_000, 50_000];

/// A thread `n` with `items` user items on one active branch.
fn origin(n: u64, items: usize) -> (Threads, MemoryJournal, ItemId) {
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    commit(&mut forest, &mut journal, &start(n));
    let mut parent = None;
    for _ in 0..items {
        let applied = commit(&mut forest, &mut journal, &say(n, parent, "x"));
        parent = applied.items.first().copied();
    }
    (
        forest,
        journal,
        parent.unwrap_or_else(|| panic!("no items")),
    )
}

fn commit(
    forest: &mut Threads,
    journal: &mut MemoryJournal,
    op: &Operation,
) -> seam_agent::Applied {
    match common::commit(forest, journal, std::slice::from_ref(op), None) {
        Ok(Committed::Written(applied)) => applied,
        Ok(Committed::Retained { sequence }) => panic!("retained at {sequence}"),
        Err(why) => panic!("{op:?}: {why}"),
    }
}

fn forked(
    forest: &mut Threads,
    journal: &mut MemoryJournal,
    new: u64,
    origin: u64,
    at: ItemId,
) -> u64 {
    commit(forest, journal, &fork(new, origin, at)).sequence
}

/// The first reviews' case: thread 2 is a fork of thread 1 at its leaf, and
/// was then branched back to the root of the history it inherits, so that its
/// leaf is an item of thread 1 a long way up from 2's fork point.
fn inherited(n: u64, items: usize, fork_id: u64) -> (Threads, MemoryJournal) {
    let (mut forest, mut journal, leaf) = origin(n, items);
    forked(&mut forest, &mut journal, fork_id, n, leaf);
    commit(&mut forest, &mut journal, &branch(fork_id, at(n, 0)));
    assert_eq!(
        forest.get(thread(fork_id)).and_then(Thread::leaf),
        Some(at(n, 0))
    );
    (forest, journal)
}

#[test]
fn a_fork_holds_a_pointer_and_a_position_and_copies_nothing() {
    for (n, items) in [(1_u64, SIZES[0]), (2_u64, SIZES[1])] {
        let (mut forest, mut journal, _) = origin(n, items);
        let leaf = forest
            .get(thread(n))
            .and_then(Thread::leaf)
            .expect("the leaf");
        let total: usize = forest.get(thread(n)).map(|t| t.items().len()).unwrap_or(0);

        let sequence = forked(&mut forest, &mut journal, 100 + n, n, leaf);

        let fork_thread = forest.get(thread(100 + n)).expect("the fork");
        assert_eq!(
            fork_thread.fork(),
            Some(Fork {
                origin: thread(n),
                at: leaf
            })
        );
        assert!(fork_thread.items().is_empty(), "the fork holds items");
        assert_eq!(fork_thread.leaf(), Some(leaf));

        // Its history is the origin's, served from the origin's storage: the
        // same items, not copies, however long the origin is.
        let history = forest.active_branch(thread(100 + n)).expect("the fork");
        assert_eq!(history.len(), items);
        let own = forest.get(thread(n)).expect("the origin").items();
        for (shared, original) in history.iter().zip(own) {
            assert!(std::ptr::eq(*shared, original), "a copy");
        }
        // Nothing was duplicated anywhere.
        let count: usize = (1..=100 + n)
            .filter_map(|k| forest.get(thread(k)))
            .map(|t| t.items().len())
            .sum();
        assert_eq!(count, total);
        assert_eq!(total, items);

        // The record holds the pointer and the position: a constant number of
        // bytes, whatever the origin's length.
        let bytes = journal
            .record_bytes(sequence)
            .unwrap_or_else(|| panic!("no record"));
        assert!(bytes < 256, "the fork's record is {bytes} bytes");
    }
}

#[test]
fn fork_cost_does_not_grow_with_the_thread() {
    const RUNS: u64 = 100;
    let (mut small, mut small_journal, small_leaf) = origin(1, SIZES[0]);
    let (mut large, mut large_journal, large_leaf) = origin(2, SIZES[1]);
    let mut fastest = [Duration::MAX; 2];

    // Alternate the two, so that both are measured under the same conditions,
    // and keep the fastest of each: the cost, not a pause in the machine.
    for run in 0..RUNS {
        let (a, b) = if run % 2 == 0 { (0, 1) } else { (1, 0) };
        for which in [a, b] {
            let started = match which {
                0 => {
                    let started = Instant::now();
                    forked(&mut small, &mut small_journal, 1_000 + run, 1, small_leaf);
                    started.elapsed()
                }
                _ => {
                    let started = Instant::now();
                    forked(&mut large, &mut large_journal, 10_000 + run, 2, large_leaf);
                    started.elapsed()
                }
            };
            fastest[which] = fastest[which].min(started);
        }
    }
    eprintln!(
        "fork at {} items: {fastest0:?}; at {} items: {fastest1:?}",
        SIZES[0],
        SIZES[1],
        fastest0 = fastest[0],
        fastest1 = fastest[1],
    );
    // A fork that copied its history would take fifty times longer here.
    let at_thousand = fastest[0].max(Duration::from_micros(1));
    assert!(
        fastest[1] < at_thousand * 10,
        "fork at {} items took {:?}, at {} {:?}",
        SIZES[1],
        fastest[1],
        SIZES[0],
        fastest[0]
    );
}

#[test]
fn shared_history_is_not_walked_whatever_its_length() {
    // The GPT review's probe: a fork at the inherited root of a fork of a
    // fork, 100 times at each size, fastest of each; and the same for an
    // append under that root and a branch back to it, which the first review
    // found took the same walk.
    const RUNS: u64 = 100;
    let (mut small, mut small_journal) = inherited(1, SIZES[0], 3);
    let (mut large, mut large_journal) = inherited(2, SIZES[1], 4);
    let ((small_fork, small_root), (large_fork, large_root)) = ((3, at(1, 0)), (4, at(2, 0)));
    let mut fastest = [[Duration::MAX; 4]; 2];

    for run in 0..RUNS {
        let (a, b) = if run % 2 == 0 { (0, 1) } else { (1, 0) };
        for which in [a, b] {
            let (forest, journal, root, fork_id) = match which {
                0 => (&mut small, &mut small_journal, small_root, small_fork),
                _ => (&mut large, &mut large_journal, large_root, large_fork),
            };
            // A fork of the fork at the inherited root.
            let started = Instant::now();
            forked(forest, journal, 1_000 + run, fork_id, root);
            fastest[which][0] = fastest[which][0].min(started.elapsed());
            // A fork of that fork, at the same root: two forks up.
            let started = Instant::now();
            forked(forest, journal, 2_000 + run, 1_000 + run, root);
            fastest[which][1] = fastest[which][1].min(started.elapsed());
            // An append under the inherited root, and a branch back to it:
            // measured and asserted each on its own, since either could be
            // the one that walks.
            let started = Instant::now();
            commit(forest, journal, &say(fork_id, Some(root), "x"));
            fastest[which][2] = fastest[which][2].min(started.elapsed());
            let started = Instant::now();
            commit(forest, journal, &branch(fork_id, root));
            fastest[which][3] = fastest[which][3].min(started.elapsed());
        }
    }
    for (what, cost) in [
        ("a fork at the inherited root", 0),
        ("a fork of that fork at the root", 1),
        ("an append at the root", 2),
        ("a branch back to the root", 3),
    ] {
        eprintln!(
            "{what}: {} items {small:?}, {} items {large:?}",
            SIZES[0],
            SIZES[1],
            small = fastest[0][cost],
            large = fastest[1][cost],
        );
        // A walk of the shared history would take fifty times longer here.
        let at_thousand = fastest[0][cost].max(Duration::from_micros(1));
        assert!(
            fastest[1][cost] < at_thousand * 10,
            "{what} at {} items took {:?}, at {} {:?}",
            SIZES[1],
            fastest[1][cost],
            SIZES[0],
            fastest[0][cost]
        );
    }

    // What all those forks see is still right: the root and nothing after it
    // on 1's branch, and the journal gives the same trees.
    assert_eq!(shown(&large, 2_000 + RUNS - 1), ["2:0"]);
    assert!(!shown(&small, 1_000).is_empty());
    assert_eq!(replay(&small_journal), small);
}

/// A host of many long threads: `threads` of `(thread, items)` in one
/// forest, each on one active branch.
fn host(threads: &[(u64, usize)]) -> (Threads, MemoryJournal) {
    let (mut forest, mut journal) = (Threads::new(), MemoryJournal::new());
    for (n, items) in threads {
        commit(&mut forest, &mut journal, &start(*n));
        let mut parent = None;
        for _ in 0..*items {
            let applied = commit(&mut forest, &mut journal, &say(*n, parent, "x"));
            parent = applied.items.first().copied();
        }
    }
    (forest, journal)
}

/// A two-operation `prepare` costs in proportion to what the record touches,
/// not to the host: beside twenty other threads of 5 000 items each, it stays
/// within a small factor of a one-operation `prepare`, at 1 000 and at 50 000
/// items. The first version checked a record of several operations against a
/// copy of every thread on the host, which cost what copying the host's items
/// costs; commit rule 4 makes every turn end such a record.
#[test]
fn a_record_of_two_operations_is_prepared_in_proportion_to_what_it_touches() {
    const OTHERS: u64 = 20;
    const OTHER_ITEMS: usize = 5_000;
    const RUNS: u64 = 50;
    // "A small factor": a record of two operations does twice the work of one
    // and no more; the copy of the host was four orders of magnitude.
    const SMALL: f64 = 10.0;
    // One host: the twenty other threads, and a thread at each size.
    let mut threads: Vec<(u64, usize)> = (10..10 + OTHERS)
        .map(|other| (other, OTHER_ITEMS))
        .collect();
    threads.extend([(1, SIZES[0]), (2, SIZES[1])]);
    let (forest, _journal) = host(&threads);
    let leaf = |n: u64, items: usize| at(n, items as u64 - 1);
    // For each size, the fastest of one operation and of two.
    let mut fastest = [[Duration::MAX; 2]; 2];
    // Round-robin the four, so that all are measured under the same
    // conditions, and keep the fastest of each.
    for run in 0..RUNS {
        let order: [usize; 4] = match run % 4 {
            0 => [0, 1, 2, 3],
            1 => [1, 2, 3, 0],
            2 => [2, 3, 0, 1],
            _ => [3, 0, 1, 2],
        };
        for which in order {
            let (size, operations) = (which / 2, which % 2);
            let (n, items) = ((size + 1) as u64, SIZES[size]);
            let started = Instant::now();
            match operations {
                0 => {
                    forest
                        .prepare(&[say(n, Some(leaf(n, items)), "final")], None)
                        .expect("holds");
                }
                _ => {
                    // The turn's end and its usage in one record: the usage
                    // follows the item the record commits.
                    forest
                        .prepare(
                            &[
                                say(n, Some(leaf(n, items)), "final"),
                                say(n, Some(at(n, items as u64)), "usage"),
                            ],
                            None,
                        )
                        .expect("holds");
                }
            }
            fastest[size][operations] = fastest[size][operations].min(started.elapsed());
        }
    }
    for (size, items) in SIZES.into_iter().enumerate() {
        let (one, two) = (fastest[size][0], fastest[size][1]);
        let ratio = two.as_secs_f64() / one.max(Duration::from_micros(1)).as_secs_f64();
        eprintln!(
            "prepare beside {OTHERS} threads of {OTHER_ITEMS} items, the record's thread at \
             {items} items: one operation {one:?}, two operations {two:?}, ratio {ratio:.1}"
        );
        assert!(
            ratio < SMALL,
            "at {items} items a two-operation prepare took {two:?} beside {one:?} for one: \
             {ratio:.1} times"
        );
    }
    // And the host is all there: nothing was copied out of it.
    assert_eq!(forest.len() as u64, OTHERS + 2);
    assert_eq!(
        forest.get(thread(2)).map(|t| t.items().len()),
        Some(SIZES[1])
    );
}

/// The fastest of twenty runs of `each`.
fn fastest_of(each: &mut dyn FnMut()) -> Duration {
    (0..20)
        .map(|_| {
            let started = Instant::now();
            each();
            started.elapsed()
        })
        .min()
        .unwrap_or(Duration::ZERO)
}

/// The numbers, for the pull request: the fastest and the median fork at each
/// size, beside the time to copy the origin's items and to walk a fork's
/// history, which do grow with the length.
#[test]
#[ignore = "prints the measurements; not an assertion"]
fn print_fork_cost() {
    for (n, items) in [(1_u64, SIZES[0]), (2_u64, SIZES[1])] {
        let (mut forest, mut journal, leaf) = origin(n, items);
        let origin_items = forest.get(thread(n)).expect("the origin").items().to_vec();

        // The forks alone, nothing else between them.
        let mut forks = Vec::new();
        for run in 0..300_u64 {
            let started = Instant::now();
            forked(&mut forest, &mut journal, 1_000 + run, n, leaf);
            forks.push(started.elapsed());
        }
        forks.sort_unstable();
        for run in 0..300_u64 {
            let history = forest.active_branch(thread(1_000 + run)).expect("a fork");
            assert_eq!(history.len(), items);
        }

        // The same at an inherited item: fork 1_299 was taken at the leaf;
        // 2_000 is a fork of it taken at the root of the history, and 3_000 a
        // fork of that, at the same root.
        let root = at(n, 0);
        forked(&mut forest, &mut journal, 2_000, 1_299, root);
        let mut inherited = Vec::new();
        for run in 0..300_u64 {
            let started = Instant::now();
            forked(&mut forest, &mut journal, 3_000 + run, 2_000, root);
            inherited.push(started.elapsed());
        }
        inherited.sort_unstable();
        for run in 0..300_u64 {
            assert_eq!(
                forest
                    .active_branch(thread(3_000 + run))
                    .expect("a fork")
                    .len(),
                1
            );
        }

        // For scale: what growing with the length would cost.
        let copy = fastest_of(&mut || {
            let copy = origin_items.clone();
            std::hint::black_box(&copy);
        });
        let walk = fastest_of(&mut || {
            let history = forest.active_branch(thread(1_299)).expect("a fork");
            std::hint::black_box(&history);
        });
        println!(
            "fork at {items} items: fastest {:?}, median {:?}; at an inherited root, two forks \
             up: fastest {:?}, median {:?}; for scale, copying the origin's items: {copy:?}, \
             walking a fork's history: {walk:?}",
            forks[0],
            forks[forks.len() / 2],
            inherited[0],
            inherited[inherited.len() / 2],
        );
    }
}
