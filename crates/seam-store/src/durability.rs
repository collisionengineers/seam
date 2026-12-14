//! Fault injection over the faulty disk of `files::sim`: every operation of a
//! scenario is failed, torn and dropped in turn, and what was acknowledged or
//! shown must still be there.

use std::{
    collections::BTreeMap,
    fs,
    future::Future,
    io,
    path::PathBuf,
    pin::pin,
    sync::Barrier,
    task::{Context, Poll, Waker},
    thread,
};

use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

use crate::{
    BlobId, Blobs, Change, CommitResult, Committer, Damage, Error, Opened, Proposal, Proposer,
    Record, Unreadable, examine, files,
    files::sim::{Cut, Disk, Fault, Operation, Trace},
    journal, open, repair, run_repair, scan,
};

mod cross_version;
mod repair_pending;

const FAULTS: [Fault; 4] = [Fault::Fail, Fault::Tear, Fault::Kill, Fault::Crash];
/// Room for two of these records and not three.
const SEGMENT_BYTES: u64 = 420;

/// How the next process finds the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ending {
    /// Only the process stopped: everything visible is still there.
    Restart,
    PowerCut,
    /// A power cut with the earliest half of waiting bytes and directory ops written.
    TornPowerCut,
    /// A power cut with the latest half of waiting bytes and directory ops written,
    /// leaving earlier unsynced file ranges unpersisted (zeros before EOF).
    ReorderedPowerCut,
}

const ENDINGS: [Ending; 4] = [
    Ending::Restart,
    Ending::PowerCut,
    Ending::TornPowerCut,
    Ending::ReorderedPowerCut,
];

fn end(disk: &mut Disk, ending: Ending) {
    match ending {
        Ending::Restart => {}
        Ending::PowerCut => disk.cut(Cut::Clean),
        Ending::TornPowerCut => disk.cut(Cut::Prefix),
        Ending::ReorderedPowerCut => disk.cut(Cut::Reordered),
    }
}

struct Home {
    directory: TempDir,
}

impl Home {
    fn new() -> Self {
        let directory = tempdir().unwrap();
        fs::create_dir(directory.path().join("journal")).unwrap();
        fs::create_dir(directory.path().join("blobs")).unwrap();
        Self { directory }
    }

    fn journal(&self) -> PathBuf {
        self.directory.path().join("journal")
    }

    fn blobs(&self) -> PathBuf {
        self.directory.path().join("blobs")
    }

    fn disk(&self) -> Disk {
        Disk::new(self.directory.path())
    }

    fn segment(&self, number: u64) -> PathBuf {
        self.journal().join(journal::segment_name(number))
    }

    fn records(&self) -> Vec<Record> {
        let mut records = Vec::new();
        scan(&self.journal(), |record| records.push(record)).unwrap();
        records
    }
}

/// What the callers of the store have been told.
#[derive(Default)]
struct Ledger {
    /// Sequence and payload of every answered, published or replayed commit.
    promised: BTreeMap<u64, Value>,
    /// Every blob whose name was returned.
    blobs: Vec<(BlobId, Vec<u8>)>,
    next_object: u64,
}

impl Ledger {
    fn promise(&mut self, seq: u64, payload: &Value) {
        let old = self.promised.insert(seq, payload.clone());
        assert!(
            old.is_none_or(|old| old == *payload),
            "commit {seq} changed"
        );
    }

    fn check(&self, home: &Home, records: &[Record]) {
        for (seq, payload) in &self.promised {
            let index = usize::try_from(*seq).unwrap() - 1;
            let record = records.get(index);
            assert_eq!(
                record.map(|record| &record.events[0].payload),
                Some(payload),
                "commit {seq} is missing"
            );
        }
        for (id, content) in &self.blobs {
            assert_eq!(
                fs::read(home.blobs().join(id.to_string())).ok().as_ref(),
                Some(content),
                "blob {id} is missing"
            );
        }
    }
}

type Reply = Box<dyn Future<Output = Result<CommitResult, Error>>>;

fn ready(reply: impl Future<Output = Result<CommitResult, Error>>) -> Result<u64, Error> {
    let Poll::Ready(result) = pin!(reply).poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("committer returned without replying");
    };
    result.map(|reply| reply.seq)
}

fn proposal(object: String, payload: Value) -> Proposal {
    Proposal {
        expects: [(object.clone(), 0)].into(),
        events: vec![Change {
            object,
            kind: "made".to_owned(),
            payload,
        }],
        call: None,
    }
}

fn submit(proposer: &Proposer, ledger: &mut Ledger, payload: Value) -> (Reply, Value) {
    ledger.next_object += 1;
    let object = format!("new-{}", ledger.next_object);
    let reply = proposer.submit(proposal(object, payload.clone()));
    (Box::new(reply), payload)
}

/// One batch: how many proposals, and whether a blob is stored before it and
/// named by its first one.
type Step = (usize, bool);

/// One process: opens the store and commits the batches in turn. Returns
/// whether it ended without a store fault.
fn life(home: &Home, ledger: &mut Ledger, steps: &[Step]) -> bool {
    let (mut committer, proposer) = match open(&home.journal(), 1) {
        Ok(Opened::Writable(committer, proposer)) => (committer, proposer),
        Ok(Opened::ReadOnly(store)) => panic!("read-only without damage: {:?}", store.damage()),
        Err(Error::Io(_)) => return false,
        Err(error) => panic!("open: {error}"),
    };
    committer.journal.segment_bytes = SEGMENT_BYTES;
    // Whatever a start replays is shown to readers, so it has to stay.
    for record in home.records() {
        ledger.promise(record.seq, &record.events[0].payload);
    }
    let blobs = committer.blobs(&home.blobs());

    let mut replies = Vec::new();
    let mut published = Vec::new();
    let mut remaining = steps.iter();
    let mut sender = Some(proposer.clone());
    let mut batch_end = 0;
    let mut next_batch = |ledger: &mut Ledger, sender: &mut Option<Proposer>| {
        let Some(&(count, with_blob)) = remaining.next() else {
            *sender = None;
            return 0;
        };
        let blob = with_blob.then(|| store_blob(&blobs, ledger)).flatten();
        for index in 0..count {
            let payload = match &blob {
                Some(id) if index == 0 => json!({ "blob": id }),
                _ => json!({ "n": ledger.next_object }),
            };
            replies.push(submit(sender.as_ref().unwrap(), ledger, payload));
        }
        count
    };
    batch_end += next_batch(ledger, &mut sender);
    drop(proposer);
    let result = committer.run(|record| {
        published.push((record.seq, record.events[0].payload.clone()));
        if published.len() == batch_end {
            batch_end += next_batch(ledger, &mut sender);
        }
    });

    for (seq, payload) in &published {
        ledger.promise(*seq, payload);
    }
    let mut refused = false;
    for (reply, payload) in replies {
        match ready(Box::into_pin(reply)) {
            Ok(seq) => ledger.promise(seq, &payload),
            Err(Error::StoreFault) => refused = true,
            Err(error) => panic!("reply: {error}"),
        }
    }
    if result.is_ok() {
        assert!(!refused, "refused a proposal without a fault");
    } else if let Some(sender) = sender {
        let after = sender.submit(proposal("after".to_owned(), json!(null)));
        assert!(matches!(ready(after), Err(Error::StoreFault)));
        assert!(matches!(blobs.put(b"after"), Err(Error::StoreFault)));
    }
    result.is_ok()
}

fn store_blob(blobs: &Blobs, ledger: &mut Ledger) -> Option<String> {
    let content = format!("blob content {}", ledger.next_object).into_bytes();
    match blobs.put(&content) {
        Ok(id) => {
            ledger.blobs.push((id, content));
            Some(id.to_string())
        }
        Err(Error::Io(_) | Error::StoreFault) => None,
        Err(error) => panic!("blob: {error}"),
    }
}

/// Two runs of a node, one after the other, across several segments.
fn workload(home: &Home, ledger: &mut Ledger) {
    if life(home, ledger, &[(2, false), (3, true), (1, false)]) {
        life(home, ledger, &[(2, true), (2, false)]);
    }
}

/// The start after a fault: read back what is there, then write again.
fn recovery(home: &Home, ledger: &mut Ledger) -> bool {
    life(home, ledger, &[(2, true)])
}

/// Starts again without faults and checks every promise, before and after one
/// more power cut. Under reordered persistence, an unacknowledged out-of-order
/// tail may legitimately start read-only on the verified prefix; if so, every
/// promised commit must already be in that prefix and `repair` must restore
/// writability cleanly.
fn settle(home: &Home, disk: &mut Disk, ledger: &mut Ledger, allow_read_only_repair: bool) {
    disk.run(None, || {
        if allow_read_only_repair && let Opened::ReadOnly(store) = open(&home.journal(), 1).unwrap()
        {
            let mut prefix = Vec::new();
            store.scan(|record| prefix.push(record)).unwrap();
            ledger.check(home, &prefix);
            let repaired = repair(&home.journal()).unwrap();
            assert!(repaired.is_some(), "read-only store had nothing to repair");
        }
        assert!(recovery(home, ledger));
        ledger.check(home, &home.records());
    });
    disk.power_cut(false);
    disk.run(None, || {
        assert!(life(home, ledger, &[]));
        ledger.check(home, &home.records());
    });
}

/// After an operation reports a failure, the process may only clean up: no
/// write, no sync and above all no second try at the sync.
fn assert_stopped(trace: &Trace, at: usize) {
    for (operation, path) in &trace[at + 1..] {
        assert!(
            matches!(
                operation,
                Operation::Truncate | Operation::Rewrite | Operation::Remove
            ),
            "{operation:?} of {} after a failed {:?}",
            path.display(),
            trace[at]
        );
    }
}

fn clean_trace(run: impl Fn(&Home, &mut Ledger)) -> Trace {
    let home = Home::new();
    home.disk().run(None, || run(&home, &mut Ledger::default()))
}

#[test]
fn the_scenario_reaches_every_kind_of_write_and_sync() {
    let trace = clean_trace(workload);
    let count = |operation| trace.iter().filter(|entry| entry.0 == operation).count();
    // Two blobs and several segments, with a rollover inside a batch.
    assert_eq!(count(Operation::Rename), 2);
    assert!(count(Operation::Create) >= 6);
    assert!(
        trace
            .windows(3)
            .any(|entries| entries.iter().map(|entry| entry.0).eq([
                Operation::SyncFile,
                Operation::Create,
                Operation::SyncDirectory,
            ]))
    );
}

#[test]
fn a_batch_is_written_then_synced_once() {
    use Operation::{Append, Create, SyncDirectory, SyncFile};

    let home = Home::new();
    let trace = home.disk().run(None, || {
        assert!(life(&home, &mut Ledger::default(), &[(2, false)]));
    });
    let operations: Vec<_> = trace.iter().map(|entry| entry.0).collect();
    assert_eq!(
        operations,
        [
            SyncDirectory,
            Create,
            SyncDirectory,
            Append,
            Append,
            SyncFile
        ]
    );
}

#[test]
fn no_promise_is_lost_at_any_fault_point() {
    let points = clean_trace(workload).len();
    for at in 0..points {
        for fault in FAULTS {
            for ending in ENDINGS {
                let context = Point(at, fault, ending);
                let home = Home::new();
                let mut disk = home.disk();
                let mut ledger = Ledger::default();
                let trace = disk.run(Some((at, fault)), || workload(&home, &mut ledger));
                assert!(trace.len() > at, "{context:?}: the fault was not reached");
                if matches!(fault, Fault::Fail | Fault::Tear) {
                    assert_stopped(&trace, at);
                }
                end(&mut disk, ending);
                settle(
                    &home,
                    &mut disk,
                    &mut ledger,
                    ending == Ending::ReorderedPowerCut,
                );
            }
        }
    }
}

#[derive(Debug)]
#[expect(dead_code, reason = "read through Debug in a failure message")]
struct Point(usize, Fault, Ending);

/// A second fault in the start that follows each first one: during the cut of a
/// torn tail, the sync at open, or the first commits.
#[test]
fn no_promise_is_lost_when_the_recovery_is_hit_too() {
    let points = clean_trace(workload).len();
    for at in 0..points {
        for fault in FAULTS {
            // The other in-order endings of the first fault leave a subset of
            // what a restart or a torn cut leaves.
            for ending in [Ending::Restart, Ending::TornPowerCut] {
                let first = || {
                    let home = Home::new();
                    let mut disk = home.disk();
                    let mut ledger = Ledger::default();
                    disk.run(Some((at, fault)), || workload(&home, &mut ledger));
                    end(&mut disk, ending);
                    (home, disk, ledger)
                };
                let (home, mut disk, mut ledger) = first();
                let second_points = disk
                    .run(None, || assert!(recovery(&home, &mut ledger)))
                    .len();
                for second_at in 0..second_points {
                    for second in FAULTS {
                        for second_ending in [Ending::Restart, Ending::PowerCut] {
                            let (home, mut disk, mut ledger) = first();
                            let trace = disk.run(Some((second_at, second)), || {
                                recovery(&home, &mut ledger);
                            });
                            if matches!(second, Fault::Fail | Fault::Tear)
                                && trace.len() > second_at
                            {
                                assert_stopped(&trace, second_at);
                            }
                            end(&mut disk, second_ending);
                            settle(&home, &mut disk, &mut ledger, false);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn blob_is_synced_renamed_and_its_folder_synced_before_its_name_is_returned() {
    use Operation::{Append, Create, Rename, SyncDirectory, SyncFile};

    let home = Home::new();
    let (committer, _proposer) = Committer::open(&home.journal(), 1).unwrap();
    let blobs = committer.blobs(&home.blobs());
    let mut id = None;
    let trace = files::capture(|| id = Some(blobs.put(b"abc").unwrap()));
    let id = id.unwrap().to_string();
    assert_eq!(
        id,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        trace.iter().map(|entry| entry.0).collect::<Vec<_>>(),
        [Create, Append, SyncFile, Rename, SyncDirectory]
    );
    assert_eq!(trace[4].1, home.blobs());

    // Stored again, it is synced again.
    let again = files::capture(|| {
        blobs.put(b"abc").unwrap();
    });
    assert_eq!(again.len(), 5);
    let names: Vec<_> = fs::read_dir(home.blobs())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, [id.as_str()]);
}

#[test]
fn a_failed_blob_write_or_sync_stops_every_mutation() {
    for at in 0..5 {
        let home = Home::new();
        let (committer, proposer) = Committer::open(&home.journal(), 1).unwrap();
        let blobs = committer.blobs(&home.blobs());
        let waiting = proposer.submit(proposal("waiting".to_owned(), json!(1)));
        home.disk().run(Some((at, Fault::Fail)), || {
            assert!(matches!(blobs.put(b"content"), Err(Error::Io(_))), "{at}");
        });
        assert!(matches!(blobs.put(b"other"), Err(Error::StoreFault)));
        assert!(matches!(
            committer.run(|_| panic!("committed after a fault")),
            Err(Error::StoreFault)
        ));
        assert!(matches!(ready(waiting), Err(Error::StoreFault)));
        let temporaries = fs::read_dir(home.blobs()).unwrap().filter(|entry| {
            let path = entry.as_ref().unwrap().path();
            path.extension().is_some_and(|extension| extension == "tmp")
        });
        assert_eq!(temporaries.count(), 0, "{at}");
    }
}

#[test]
fn a_failed_commit_stops_blobs_too() {
    let home = Home::new();
    let (committer, proposer) = Committer::open(&home.journal(), 1).unwrap();
    let blobs = committer.blobs(&home.blobs());
    let reply = proposer.submit(proposal("task".to_owned(), json!(1)));
    drop(proposer);
    home.disk().run(Some((0, Fault::Fail)), || {
        assert!(matches!(committer.run(|_| {}), Err(Error::Io(_))));
    });
    assert!(matches!(ready(reply), Err(Error::StoreFault)));
    assert!(matches!(blobs.put(b"content"), Err(Error::StoreFault)));
}

/// Writes records over segments of two and returns their lines.
fn journal_of(home: &Home, count: u64) -> Vec<Vec<u8>> {
    let (mut committer, proposer) = Committer::open(&home.journal(), 1).unwrap();
    committer.journal.segment_bytes = SEGMENT_BYTES;
    for number in 1..=count {
        let reply = proposer.submit(proposal(format!("object-{number}"), json!(number)));
        drop(reply);
    }
    drop(proposer);
    committer.run(|_| {}).unwrap();
    home.records()
        .iter()
        .map(|record| journal::encode(record).unwrap())
        .collect()
}

#[test]
fn every_cut_of_the_last_record_is_cut_off_before_writing_goes_on() {
    use Operation::{Rewrite, SyncDirectory, SyncFile, Truncate};

    let home = Home::new();
    let lines = journal_of(&home, 4);
    let path = home.segment(2);
    let whole = fs::read(&path).unwrap();
    assert_eq!(whole, lines[2..].concat());
    let kept = lines[2].len();
    for cut in kept + 1..whole.len() {
        for nul_pad in [0usize, 1, 512 - (cut % 512)] {
            let mut candidate = whole[..cut].to_vec();
            candidate.extend(std::iter::repeat_n(0u8, nul_pad));
            fs::write(&path, &candidate).unwrap();
            assert!(
                examine(&home.journal()).unwrap().is_none(),
                "cut {cut}, pad {nul_pad}"
            );
            let trace = files::capture(|| {
                assert!(matches!(
                    open(&home.journal(), 2).unwrap(),
                    Opened::Writable(..)
                ));
            });
            assert_eq!(
                trace.iter().map(|entry| entry.0).collect::<Vec<_>>(),
                [Truncate, Rewrite, SyncFile, SyncDirectory],
                "cut {cut}, pad {nul_pad}"
            );
            assert_eq!(
                fs::read(&path).unwrap(),
                whole[..kept],
                "cut {cut}, pad {nul_pad}"
            );
        }
    }
    // Zeros where a record was to be, as a power cut can leave them.
    fs::write(&path, [&whole[..], &[0; 100]].concat()).unwrap();
    assert!(matches!(
        open(&home.journal(), 2).unwrap(),
        Opened::Writable(..)
    ));
    assert_eq!(fs::read(&path).unwrap(), whole);
}

/// Opens a damaged journal and checks that nothing was written.
fn assert_read_only(home: &Home, expected: &[Record], context: &str) -> Damage {
    let contents = |number| fs::read(home.segment(number)).ok();
    let before = [contents(1), contents(2), contents(3)];
    let mut store = None;
    let trace = files::capture(|| store = Some(open(&home.journal(), 2).unwrap()));
    assert!(trace.is_empty(), "{context}: wrote {trace:?}");
    let Some(Opened::ReadOnly(store)) = store else {
        panic!("{context}: not read-only");
    };
    let mut prefix = Vec::new();
    store.scan(|record| prefix.push(record)).unwrap();
    assert_eq!(prefix, expected, "{context}");
    assert!(Committer::open(&home.journal(), 2).is_err(), "{context}");
    assert_eq!([contents(1), contents(2), contents(3)], before, "{context}");
    store.damage().clone()
}

#[test]
fn a_changed_byte_anywhere_starts_read_only_on_the_prefix_before_it() {
    let home = Home::new();
    let lines = journal_of(&home, 4);
    let records = home.records();
    let mut index = 0;
    for number in [1, 2] {
        let path = home.segment(number);
        let whole = fs::read(&path).unwrap();
        let mut start = 0;
        for line in [&lines[index], &lines[index + 1]] {
            for at in start..start + line.len() {
                // A neighbouring value, and a line end in the middle of things.
                for value in [whole[at] ^ 1, b'\n'] {
                    if value == whole[at] {
                        continue;
                    }
                    let mut damaged = whole.clone();
                    damaged[at] = value;
                    fs::write(&path, &damaged).unwrap();
                    let context = format!("segment {number}, byte {at} set to {value}");
                    let damage = assert_read_only(&home, &records[..index], &context);
                    assert_eq!(
                        (damage.segment, damage.offset),
                        (number, start as u64),
                        "{context}"
                    );
                }
            }
            start += line.len();
            index += 1;
        }
        fs::write(&path, whole).unwrap();
    }
}

#[test]
fn what_cannot_be_a_torn_record_is_damage_even_at_the_end() {
    let home = Home::new();
    journal_of(&home, 3);
    let records = home.records();
    let path = home.segment(2);
    let whole = fs::read(&path).unwrap();
    let end = whole.len();

    // Complete but for the line end, and wrong (also when followed by NULs).
    let mut wrong = whole[..end - 1].to_vec();
    wrong[end - 3] ^= 1;
    let mut wrong_padded = wrong.clone();
    wrong_padded.extend_from_slice(&[0u8; 64]);

    // Impossible or unsupported prefixes at EOF: must start read-only and be
    // reported by `examine`, never silently cut.
    for (label, tail, prefix) in [
        ("wrong checksum without lf", wrong, &records[..2]),
        (
            "wrong checksum padded with nuls",
            wrong_padded,
            &records[..2],
        ),
        (
            "declared length above limit",
            [&whole[..], b"1 7fffffff 00000000 {"].concat(),
            &records[..],
        ),
        (
            "partial length prefix above limit",
            [&whole[..], b"1 005"].concat(),
            &records[..],
        ),
        (
            "impossible hex digit in length",
            [&whole[..], b"1 z0000000 00000000 {"].concat(),
            &records[..],
        ),
        (
            "impossible hex digit in checksum",
            [&whole[..], b"1 00000086 zzzzzzzz {"].concat(),
            &records[..],
        ),
        (
            "lone unsupported version",
            [&whole[..], b"9"].concat(),
            &records[..],
        ),
        (
            "lone version three",
            [&whole[..], b"3"].concat(),
            &records[..],
        ),
        (
            "arbitrary text header",
            [&whole[..], b"not a record"].concat(),
            &records[..],
        ),
        (
            "body not starting with brace",
            [&whole[..], b"1 00000086 00000000 not-json"].concat(),
            &records[..],
        ),
        (
            "leading nuls before partial header",
            [&whole[..], &[0, 0, 0][..], b"1 00000086 "].concat(),
            &records[..],
        ),
        (
            "overlong line without lf",
            [&whole[..], &vec![b'x'; journal::MAX_LINE_BYTES + 2]].concat(),
            &records[..],
        ),
    ] {
        fs::write(&path, &tail).unwrap();
        assert_read_only(&home, prefix, label);
        let report = examine(&home.journal()).unwrap();
        assert!(report.is_some(), "{label}: examine failed to report tail");
    }

    // A torn record in a segment that has a successor.
    fs::write(&path, &whole).unwrap();
    let first = home.segment(1);
    let content = fs::read(&first).unwrap();
    fs::write(&first, &content[..content.len() - 5]).unwrap();
    assert_read_only(&home, &records[..1], "closed segment");
    // The same with every record still in sequence around it.
    fs::write(&first, [&content[..], b"1 000000"].concat()).unwrap();
    assert_read_only(&home, &records[..2], "closed segment, whole records");
}

/// Everything a journal holds, by file name.
fn contents(home: &Home) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(home.journal())
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap())
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
enum Harm {
    /// A changed byte in record 2, in the first of three segments.
    BadChecksum,
    MissingSegment,
}

fn harmed(harm: Harm) -> (Home, Vec<Record>) {
    let home = Home::new();
    let lines = journal_of(&home, 6);
    let records = home.records();
    match harm {
        Harm::BadChecksum => {
            let path = home.segment(1);
            let mut content = fs::read(&path).unwrap();
            let at = lines[0].len() + lines[1].len() - 3;
            content[at] ^= 1;
            fs::write(path, content).unwrap();
        }
        Harm::MissingSegment => fs::remove_file(home.segment(2)).unwrap(),
    }
    let verified = match harm {
        Harm::BadChecksum => 1,
        Harm::MissingSegment => 2,
    };
    (home, records[..verified].to_vec())
}

#[test]
fn examine_shows_exactly_what_is_unreadable_and_changes_nothing() {
    let (home, _) = harmed(Harm::BadChecksum);
    let second = fs::read(home.segment(1)).unwrap();
    let first_length = second.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    let before = contents(&home);
    let mut report = None;
    let trace = files::capture(|| report = examine(&home.journal()).unwrap());
    assert!(trace.is_empty());
    let report = report.unwrap();
    assert_eq!(report.last_verified, 1);
    assert_eq!(report.stranded, [3, 4, 5, 6]);
    assert_eq!(
        report.unreadable,
        [Unreadable::Record {
            segment: 1,
            offset: first_length as u64,
            length: (second.len() - first_length) as u64,
            reason: "record checksum mismatch",
        }]
    );
    assert_eq!(contents(&home), before);

    // A second bad record further on, and a missing segment.
    let third = home.segment(3);
    let mut content = fs::read(&third).unwrap();
    let length = content.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    content[0] = b'9';
    fs::write(third, content).unwrap();
    fs::remove_file(home.segment(2)).unwrap();
    let report = examine(&home.journal()).unwrap().unwrap();
    assert_eq!(report.stranded, [6]);
    assert_eq!(
        report.unreadable[1..],
        [
            Unreadable::MissingSegments { first: 2, last: 2 },
            Unreadable::Record {
                segment: 3,
                offset: 0,
                length: length as u64,
                reason: "unsupported format version",
            },
        ]
    );
}

#[test]
fn examine_reports_multi_segment_gap_in_full() {
    let home = Home::new();
    let lines = journal_of(&home, 4);
    fs::remove_file(home.segment(2)).unwrap();
    fs::write(home.segment(5), [&lines[2][..], &lines[3][..]].concat()).unwrap();
    let before = contents(&home);
    let mut report = None;
    let trace = files::capture(|| report = examine(&home.journal()).unwrap());
    assert!(trace.is_empty());
    assert_eq!(contents(&home), before);
    let report = report.unwrap();
    assert_eq!(report.last_verified, 2);
    assert_eq!(report.stranded, [3, 4]);
    assert_eq!(
        report.unreadable,
        [Unreadable::MissingSegments { first: 2, last: 4 }]
    );
    assert!(
        report
            .to_string()
            .contains("segments 00000002..=00000004: segments missing")
    );
}

#[test]
fn examine_lists_a_readable_record_that_is_in_the_wrong_place() {
    let home = Home::new();
    let lines = journal_of(&home, 4);
    // Record 2 gone from the end of its segment: record 3 is whole, and damage.
    fs::write(home.segment(1), &lines[0]).unwrap();
    let report = examine(&home.journal()).unwrap().unwrap();
    assert_eq!(report.stranded, [4]);
    assert_eq!(
        report.unreadable,
        [Unreadable::Record {
            segment: 2,
            offset: 0,
            length: lines[2].len() as u64,
            reason: "nonconsecutive journal sequence",
        }]
    );
}

/// Every byte that was taken out of the journal is in a file set aside.
fn assert_nothing_destroyed(home: &Home, before: &BTreeMap<String, Vec<u8>>, context: &str) {
    let after = contents(home);
    for (name, content) in before {
        assert!(
            after
                .iter()
                .any(|(other, kept)| other.starts_with(name.as_str()) && kept == content)
                || after.get(name) == Some(content),
            "{context}: {name} is gone"
        );
    }
}

#[test]
fn repair_ends_the_journal_at_the_verified_prefix_and_keeps_the_rest() {
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let (home, prefix) = harmed(harm);
        let before = contents(&home);
        let mut disk = home.disk();
        let mut repaired = None;
        disk.run(None, || repaired = repair(&home.journal()).unwrap());
        // All of it is durable when repair returns.
        disk.power_cut(false);
        let repaired = repaired.unwrap();
        assert_eq!(
            repaired.report.as_ref().unwrap().last_verified,
            prefix.len() as u64
        );
        assert_eq!(home.records(), prefix, "{harm:?}");
        assert_nothing_destroyed(&home, &before, "repair");
        assert_eq!(
            repaired.set_aside.len(),
            match harm {
                Harm::BadChecksum => 3,
                Harm::MissingSegment => 1,
            }
        );
        assert!(repaired.set_aside.iter().all(|path| path.exists()));
        let second_trace = files::capture(|| {
            assert!(repair(&home.journal()).unwrap().is_none());
        });
        assert!(
            second_trace.is_empty(),
            "{harm:?}: second repair wrote {second_trace:?}"
        );
        assert!(life(&home, &mut Ledger::default(), &[(1, false)]));
        assert_eq!(home.records().len(), prefix.len() + 1);
    }
}

#[test]
fn repair_survives_a_fault_at_every_one_of_its_writes_and_syncs() {
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let points = {
            let (home, _) = harmed(harm);
            let trace = home.disk().run(None, || {
                repair(&home.journal()).unwrap();
            });
            trace.len()
        };
        for at in 0..points {
            for fault in FAULTS {
                for ending in ENDINGS {
                    let context = format!("{harm:?}: {at} {fault:?} {ending:?}");
                    let (home, prefix) = harmed(harm);
                    let before = contents(&home);
                    let mut disk = home.disk();
                    disk.run(Some((at, fault)), || {
                        assert!(repair(&home.journal()).is_err(), "{context}");
                    });
                    end(&mut disk, ending);
                    assert_nothing_destroyed(&home, &before, &context);
                    // Never writable with anything but the verified prefix.
                    match examine(&home.journal()).unwrap() {
                        Some(report) => {
                            assert_eq!(report.last_verified, prefix.len() as u64, "{context}");
                        }
                        None => assert_eq!(home.records(), prefix, "{context}"),
                    }

                    // Check whether a power cut right now would still show damage:
                    // if so, the retried `repair` MUST report `Some(Repaired)`.
                    let was_still_damaged_on_platter = {
                        let (probe_home, _) = harmed(harm);
                        let mut probe_disk = probe_home.disk();
                        probe_disk.run(Some((at, fault)), || {
                            let _ = repair(&probe_home.journal());
                        });
                        end(&mut probe_disk, ending);
                        probe_disk.power_cut(false);
                        // A `repair.pending` left on the platter beside files that
                        // already verify is not damage to the journal: `open`
                        // starts read-only and `repair` finishes it (see
                        // `repair_pending.rs`).
                        let pending_left = probe_home.journal().join("repair.pending").exists();
                        !pending_left && examine(&probe_home.journal()).unwrap().is_some()
                    };

                    let mut retried = None;
                    disk.run(None, || {
                        retried = Some(repair(&home.journal()).unwrap());
                    });
                    let retried = retried.unwrap();
                    if was_still_damaged_on_platter {
                        assert!(
                            retried.is_some(),
                            "{context}: retried repair returned None while platter still had damage"
                        );
                    }

                    // A node that acknowledges commits between the retried repair
                    // and the power cut, where it can start.
                    let mut acknowledged = Ledger::default();
                    repair_pending::node(&home, &mut disk, &mut acknowledged);
                    let extra = acknowledged.promised.len().saturating_sub(prefix.len());

                    // Power cut BEFORE opening any committer: the retried repair
                    // itself must already be durable.
                    disk.power_cut(false);
                    if examine(&home.journal()).unwrap().is_some() {
                        // Only a `repair.pending` whose removal was not yet
                        // durable may show: the journal files verify and the
                        // store starts read-only until `repair` finishes it.
                        assert!(
                            home.journal().join("repair.pending").exists(),
                            "{context}: damage returned after power cut following retried repair"
                        );
                        disk.run(None, || {
                            assert!(repair(&home.journal()).unwrap().is_some(), "{context}");
                        });
                        disk.power_cut(false);
                    }
                    assert!(
                        examine(&home.journal()).unwrap().is_none(),
                        "{context}: damage returned after power cut following retried repair"
                    );
                    let records = home.records();
                    assert_eq!(records[..prefix.len()], prefix, "{context}");
                    acknowledged.check(&home, &records);
                    assert_nothing_destroyed(&home, &before, &context);

                    // The same ledger: object names the node used are taken.
                    let mut ledger = acknowledged;
                    disk.run(None, || {
                        assert!(life(&home, &mut ledger, &[(2, false), (2, false)]));
                    });
                    disk.power_cut(false);
                    let records = home.records();
                    assert_eq!(records[..prefix.len()], prefix, "{context}");
                    assert_eq!(records.len(), prefix.len() + extra + 4, "{context}");
                    ledger.check(&home, &records);
                    assert_nothing_destroyed_after_commits(&home, &before, &context);
                }
            }
        }
    }
}

/// As [`assert_nothing_destroyed`], once new commits reuse the segment names.
fn assert_nothing_destroyed_after_commits(
    home: &Home,
    before: &BTreeMap<String, Vec<u8>>,
    context: &str,
) {
    let after = contents(home);
    // The segment with the verified prefix was added to; segments before it are
    // as they were, and every later one has a copy.
    for (name, content) in before {
        assert!(
            after.iter().any(|(other, kept)| {
                other.starts_with(name.as_str()) && kept.starts_with(content)
            }),
            "{context}: {name} is gone"
        );
    }
}

#[test]
fn acknowledged_commit_survives_after_uncleaned_failed_sync_and_restart() {
    let home = Home::new();
    let lines = journal_of(&home, 2);
    fs::write(home.segment(1), &lines[0]).unwrap();
    let mut disk = home.disk();
    disk.run(Some((1, Fault::Fail)), || {
        let mut file = crate::files::AppendFile::open(&home.segment(1)).unwrap();
        file.append(&lines[1]).unwrap();
        assert!(file.sync().is_err());
        // Stop immediately after the failed sync, before any cleanup truncate.
    });
    disk.run(None, || {
        let (writer, proposer) = Committer::open(&home.journal(), 2).unwrap();
        let reply = proposer.submit(proposal("after-fault".into(), json!(3)));
        drop(proposer);
        writer.run(|_| {}).unwrap();
        assert_eq!(ready(reply).unwrap(), 3);
    });
    disk.power_cut(false);
    let mut after = Vec::new();
    scan(&home.journal(), |record| after.push(record.seq)).unwrap();
    assert_eq!(after, [1, 2, 3]);
}

#[test]
fn blob_sync_failure_blocks_staged_batch_publication_and_reply() {
    // 1. Direct boundary probe: blob sync fails after staging and before append.
    {
        let home = Home::new();
        let (writer, proposer) = Committer::open(&home.journal(), 1).unwrap();
        let blobs = writer.blobs(&home.blobs());
        let reply = proposer.submit(proposal("pending".into(), json!(1)));
        drop(proposer);
        let Committer {
            mut journal,
            state,
            inbox,
        } = writer;
        let mut disk = home.disk();
        let mut published = Vec::new();
        let result = crate::committer::run_batches(
            state,
            inbox,
            crate::committer::unix_millis,
            |batch| {
                let trace = disk.run(Some((2, Fault::Fail)), || {
                    assert!(matches!(blobs.put(b"content"), Err(Error::Io(_))));
                });
                assert_eq!(trace[2].0, Operation::SyncFile);
                let after_fault = disk.run(None, || {
                    let _ =
                        journal.append_and_sync(batch.iter().map(|entry| entry.line.as_slice()));
                });
                assert!(
                    after_fault.is_empty(),
                    "journal wrote after blob fault: {after_fault:?}"
                );
                journal.append_and_sync(batch.iter().map(|entry| entry.line.as_slice()))
            },
            |record| published.push(record.seq),
        );
        assert!(matches!(result, Err(Error::StoreFault)));
        assert!(published.is_empty());
        assert!(matches!(ready(reply), Err(Error::StoreFault)));
    }

    // 2. Concurrent barrier race: committer enters `append_and_sync`, pauses
    // while another thread's `blobs.put` fails its sync, then finishes I/O.
    // Neither publication nor a successful reply may escape.
    {
        let home = Home::new();
        let (writer, proposer) = Committer::open(&home.journal(), 1).unwrap();
        let blobs = writer.blobs(&home.blobs());
        let reply = proposer.submit(proposal("concurrent".into(), json!(1)));
        drop(proposer);
        let Committer {
            mut journal,
            state,
            inbox,
        } = writer;
        let entered = Barrier::new(2);
        let faulted = Barrier::new(2);
        let mut published = Vec::new();

        thread::scope(|scope| {
            let blob_worker = scope.spawn(|| {
                entered.wait();
                let mut disk = home.disk();
                disk.run(Some((2, Fault::Fail)), || {
                    assert!(matches!(blobs.put(b"concurrent-blob"), Err(Error::Io(_))));
                });
                faulted.wait();
            });

            let result = crate::committer::run_batches(
                state,
                inbox,
                crate::committer::unix_millis,
                |batch| {
                    entered.wait();
                    faulted.wait();
                    // Even if the underlying append had already returned `Ok(())`
                    // concurrently with the blob fault, publication must be blocked.
                    let _ =
                        journal.append_and_sync(batch.iter().map(|entry| entry.line.as_slice()));
                    Ok(())
                },
                |record| published.push(record.seq),
            );
            blob_worker.join().unwrap();
            assert!(matches!(result, Err(Error::StoreFault)));
        });

        assert!(published.is_empty());
        assert!(matches!(ready(reply), Err(Error::StoreFault)));
    }
}

/// What a batch run through [`batch_with_fault_in_publication`] came to: the
/// run's result, the sequences published, and the replies.
type BatchOutcome = (Result<(), Error>, Vec<u64>, Vec<Result<u64, Error>>);

/// Runs `count` proposals as one batch through the real journal, calling
/// `during_publish` inside the publication of each record.
fn batch_with_fault_in_publication(
    count: usize,
    mut during_publish: impl FnMut(u64, &Blobs),
) -> BatchOutcome {
    let home = Home::new();
    let (writer, proposer) = Committer::open(&home.journal(), 1).unwrap();
    // A folder that does not exist: the first write of a blob fails.
    let blobs = writer.blobs(&home.directory.path().join("missing"));
    let replies: Vec<_> = (0..count)
        .map(|index| {
            Box::into_pin(Box::new(
                proposer.submit(proposal(format!("object-{index}"), json!(index))),
            ))
        })
        .collect();
    drop(proposer);
    let mut published = Vec::new();
    let result = writer.run(|record| {
        published.push(record.seq);
        during_publish(record.seq, &blobs);
    });
    (result, published, replies.into_iter().map(ready).collect())
}

#[test]
fn a_fault_recorded_during_publication_stops_the_rest_and_every_unanswered_reply() {
    // A blob fails inside the first publish callback of a batch of two: the
    // second record is not published, neither proposal is answered with
    // success, though both records are synced.
    let (result, published, replies) = batch_with_fault_in_publication(2, |seq, blobs| {
        if seq == 1 {
            assert!(matches!(blobs.put(b"x"), Err(Error::Io(_))));
        }
    });
    assert!(matches!(result, Err(Error::StoreFault)), "{result:?}");
    assert_eq!(published, [1]);
    assert!(
        replies
            .iter()
            .all(|reply| matches!(reply, Err(Error::StoreFault))),
        "{replies:?}"
    );

    // The same in the callback of the last record: nothing is published
    // after it, and no reply goes out.
    let (result, published, replies) = batch_with_fault_in_publication(1, |_, blobs| {
        assert!(matches!(blobs.put(b"x"), Err(Error::Io(_))));
    });
    assert!(matches!(result, Err(Error::StoreFault)), "{result:?}");
    assert_eq!(published, [1]);
    assert!(matches!(replies[0], Err(Error::StoreFault)), "{replies:?}");
}

#[test]
fn a_blob_sync_failing_on_another_thread_while_a_batch_is_published_stops_it() {
    let home = Home::new();
    let (writer, proposer) = Committer::open(&home.journal(), 1).unwrap();
    let blobs = writer.blobs(&home.blobs());
    let replies: Vec<_> = (0..2)
        .map(|index| {
            Box::into_pin(Box::new(
                proposer.submit(proposal(format!("object-{index}"), json!(index))),
            ))
        })
        .collect();
    drop(proposer);
    let published_first = Barrier::new(2);
    let blob_failed = Barrier::new(2);
    let mut published = Vec::new();
    let result = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            published_first.wait();
            let mut disk = home.disk();
            disk.run(Some((2, Fault::Fail)), || {
                assert!(matches!(blobs.put(b"content"), Err(Error::Io(_))));
            });
            blob_failed.wait();
        });
        let result = writer.run(|record| {
            published.push(record.seq);
            if record.seq == 1 {
                published_first.wait();
                blob_failed.wait();
            }
        });
        worker.join().unwrap();
        result
    });
    assert!(matches!(result, Err(Error::StoreFault)), "{result:?}");
    assert_eq!(published, [1]);
    for reply in replies {
        assert!(matches!(ready(reply), Err(Error::StoreFault)));
    }
}

#[test]
fn repair_refuses_unsupported_format_version_directly_and_after_earlier_damage() {
    // 1. Direct unsupported format version (v3 and v9, complete and unterminated).
    for version in *b"39" {
        for unterminated in [false, true] {
            let home = Home::new();
            let lines = journal_of(&home, 4);
            let records = home.records();
            let mut newer = lines[3].clone();
            newer[0] = version;
            if unterminated {
                newer.truncate(newer.len() - 10);
            }
            fs::write(home.segment(2), [&lines[2][..], &newer[..]].concat()).unwrap();
            let before = contents(&home);

            let damage = assert_read_only(&home, &records[..3], "unsupported");
            assert_eq!(damage.reason, "unsupported format version");

            let mut examined = None;
            let examine_trace =
                files::capture(|| examined = Some(examine(&home.journal()).unwrap()));
            assert!(examine_trace.is_empty());
            let report = examined.unwrap().unwrap();
            assert_eq!(report.last_verified, 3);

            let mut repaired = None;
            let repair_trace = files::capture(|| repaired = Some(repair(&home.journal())));
            assert!(repair_trace.is_empty());
            assert!(matches!(
                repaired.unwrap(),
                Err(Error::UnsupportedVersion { segment: 2, .. })
            ));
            assert_eq!(contents(&home), before);
        }
    }

    // 2. Unsupported format version encountered AFTER earlier damage (bad
    // checksum in segment 1, or missing segment 2).
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let (home, _) = harmed(harm);
        let mut third = fs::read(home.segment(3)).unwrap();
        third[0] = b'3';
        fs::write(home.segment(3), third).unwrap();
        let before = contents(&home);

        let report = examine(&home.journal()).unwrap().unwrap();
        assert!(report.unreadable.iter().any(|item| matches!(
            item,
            Unreadable::Record {
                segment: 3,
                reason: "unsupported format version",
                ..
            }
        )));

        let mut repaired = None;
        let trace = files::capture(|| repaired = Some(repair(&home.journal())));
        assert!(trace.is_empty(), "{harm:?}: wrote {trace:?}");
        assert!(matches!(
            repaired.unwrap(),
            Err(Error::UnsupportedVersion {
                segment: 3,
                offset: 0,
            })
        ));
        assert_eq!(contents(&home), before);
    }
}

#[test]
fn retried_repair_reports_damage_until_changes_are_durable() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let sync_file_index = {
        let (probe, _) = harmed(Harm::BadChecksum);
        let trace = probe.disk().run(None, || {
            repair(&probe.journal()).unwrap();
        });
        trace
            .iter()
            .rposition(|(op, _)| *op == Operation::SyncFile)
            .unwrap()
    };

    let mut disk = home.disk();
    disk.run(Some((sync_file_index, Fault::Fail)), || {
        assert!(repair(&home.journal()).is_err());
    });
    let mut retried = None;
    disk.run(None, || {
        retried = Some(repair(&home.journal()).unwrap());
    });
    assert!(
        retried.unwrap().is_some(),
        "retried repair returned None while segment cut was not yet durable"
    );
    disk.power_cut(false);
    assert!(examine(&home.journal()).unwrap().is_none());
    assert_eq!(home.records(), prefix);
}

#[cfg(unix)]
#[test]
fn repair_leaves_files_unchanged_when_damaged_segment_or_directory_is_read_only() {
    use std::os::unix::fs::PermissionsExt;

    // Unprivileged check (skip permission assertion only if running as uid 0
    // where mode 0444 does not block root writes).
    let probe = tempdir().unwrap();
    let probe_file = probe.path().join("probe");
    fs::write(&probe_file, b"x").unwrap();
    fs::set_permissions(&probe_file, fs::Permissions::from_mode(0o444)).unwrap();
    let enforced = fs::OpenOptions::new()
        .write(true)
        .open(&probe_file)
        .is_err();
    fs::set_permissions(&probe_file, fs::Permissions::from_mode(0o644)).unwrap();
    if !enforced {
        return;
    }

    // 1. Damaged segment is 0444 in a writable directory with later segments.
    let (home, _) = harmed(Harm::BadChecksum);
    let seg1 = home.segment(1);
    fs::set_permissions(&seg1, fs::Permissions::from_mode(0o444)).unwrap();
    let before = contents(&home);
    assert!(examine(&home.journal()).unwrap().is_some());
    assert_eq!(contents(&home), before);

    let mut res = None;
    let trace = files::capture(|| res = Some(repair(&home.journal())));
    fs::set_permissions(&seg1, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(
        res.unwrap(),
        Err(Error::Io(err)) if err.kind() == io::ErrorKind::PermissionDenied
    ));
    assert!(
        trace.is_empty(),
        "repair touched files before checking permissions: {trace:?}"
    );
    assert_eq!(contents(&home), before);

    // 2. Directory itself is 0555 on a missing-segment repair.
    let (home, _) = harmed(Harm::MissingSegment);
    let dir = home.journal();
    let before = contents(&home);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let res = repair(&dir);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(
        res,
        Err(Error::Io(err)) if err.kind() == io::ErrorKind::PermissionDenied
    ));
    assert_eq!(contents(&home), before);
}

#[test]
fn torn_record_followed_by_nul_padding_is_cut_as_torn_tail() {
    let home = Home::new();
    let lines = journal_of(&home, 4);
    let path = home.segment(2);
    let kept = &lines[2];
    let next = &lines[3];

    for cut_len in [30usize, next.len() - 3] {
        let mut padded = kept.clone();
        padded.extend_from_slice(&next[..cut_len]);
        let pad = 512 - (padded.len() % 512);
        padded.extend(std::iter::repeat_n(0u8, pad));
        fs::write(&path, &padded).unwrap();

        assert!(examine(&home.journal()).unwrap().is_none());
        let trace = files::capture(|| {
            assert!(matches!(
                open(&home.journal(), 2).unwrap(),
                Opened::Writable(..)
            ));
        });
        assert_eq!(
            trace.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            [
                Operation::Truncate,
                Operation::Rewrite,
                Operation::SyncFile,
                Operation::SyncDirectory,
            ]
        );
        assert_eq!(fs::read(&path).unwrap(), *kept);
    }
}

#[test]
fn simulated_disk_models_short_writes_reordered_writes_and_partial_renames() {
    // 1. `write_all` continues across short writes, retries `Interrupted`, and
    // fails on `WriteZero` or a post-short-write error.
    let mut assembled = Vec::new();
    let mut interrupted_once = false;
    files::write_all(b"abcdefghi", |remaining| {
        if !interrupted_once {
            interrupted_once = true;
            return Err(io::Error::new(io::ErrorKind::Interrupted, "signal"));
        }
        let chunk = remaining.len().min(2);
        assembled.extend_from_slice(&remaining[..chunk]);
        Ok(chunk)
    })
    .unwrap();
    assert_eq!(assembled, b"abcdefghi");

    let zero_err = files::write_all(b"abc", |_| Ok(0)).unwrap_err();
    assert_eq!(zero_err.kind(), io::ErrorKind::WriteZero);

    let mut partial = Vec::new();
    let short_then_err = files::write_all(b"abcdef", |remaining| {
        if partial.is_empty() {
            partial.extend_from_slice(&remaining[..3]);
            Ok(3)
        } else {
            Err(io::Error::other("disk full"))
        }
    })
    .unwrap_err();
    assert_eq!(partial, b"abc");
    assert_eq!(short_then_err.to_string(), "disk full");

    // 2. Partial rename persistence: two renames followed by faults and cuts
    // produce 0, first-only, second-only, and both durable renames.
    let home = Home::new();
    let a = home.journal().join("a");
    let b = home.journal().join("b");
    let c = home.journal().join("c");
    let d = home.journal().join("d");
    let mut outcomes = Vec::new();
    for fault in FAULTS {
        for cut in [Cut::Clean, Cut::Prefix, Cut::Reordered] {
            let _ = fs::remove_file(&a);
            let _ = fs::remove_file(&b);
            let _ = fs::remove_file(&c);
            let _ = fs::remove_file(&d);
            fs::write(&a, b"first").unwrap();
            fs::write(&c, b"second").unwrap();
            let mut disk = home.disk();
            disk.run(Some((2, fault)), || {
                files::rename(&a, &b).unwrap();
                files::rename(&c, &d).unwrap();
                let _ = files::sync_directory(&home.journal());
            });
            disk.cut(cut);
            outcomes.push((b.exists(), d.exists()));
        }
    }
    assert!(outcomes.contains(&(false, false)), "missing 0-of-2 outcome");
    assert!(
        outcomes.contains(&(true, false)),
        "missing first-only outcome"
    );
    assert!(
        outcomes.contains(&(false, true)),
        "missing second-only outcome"
    );

    // 3. Reordered file writes: record 1 durable, records 2..=5 appended
    // without sync, then `Cut::Reordered` persists records 4 and 5 while
    // leaving records 2 and 3 zeroed. The zero hole merges with record 4 up to
    // record 4's newline, and record 5 stands intact after it as stranded.
    // Store opens read-only on record 1; repair restores writability without
    // losing record 1.
    let home = Home::new();
    let lines = journal_of(&home, 5);
    let seg1 = home.segment(1);
    fs::write(&seg1, &lines[0]).unwrap();
    let _ = fs::remove_file(home.segment(2));
    let _ = fs::remove_file(home.segment(3));
    let mut disk = home.disk();
    disk.run(Some((4, Fault::Kill)), || {
        let mut file = files::AppendFile::open(&seg1).unwrap();
        file.append(&lines[1]).unwrap();
        file.append(&lines[2]).unwrap();
        file.append(&lines[3]).unwrap();
        file.append(&lines[4]).unwrap();
        assert!(file.sync().is_err());
    });
    disk.cut(Cut::Reordered);

    let on_disk = fs::read(&seg1).unwrap();
    let hole_start = lines[0].len();
    let hole_end = hole_start + lines[1].len() + lines[2].len();
    assert_eq!(&on_disk[..hole_start], &lines[0][..]);
    assert!(on_disk[hole_start..hole_end].iter().all(|&b| b == 0));
    assert_eq!(
        &on_disk[hole_end..],
        [&lines[3][..], &lines[4][..]].concat().as_slice()
    );

    let Opened::ReadOnly(store) = open(&home.journal(), 2).unwrap() else {
        panic!("expected read-only start on zero hole before later records");
    };
    let mut verified = Vec::new();
    store.scan(|record| verified.push(record.seq)).unwrap();
    assert_eq!(verified, [1]);

    let mut repaired = None;
    disk.run(None, || {
        repaired = Some(repair(&home.journal()).unwrap().unwrap());
    });
    let repaired = repaired.unwrap();
    assert_eq!(repaired.report.as_ref().unwrap().last_verified, 1);
    assert_eq!(repaired.report.as_ref().unwrap().stranded, [5]);
    disk.power_cut(false);
    assert!(matches!(
        open(&home.journal(), 3).unwrap(),
        Opened::Writable(..)
    ));
}

#[test]
fn run_repair_and_read_only_notices_print_every_operator_outcome() {
    // 1. Healthy journal: inspect and apply print healthy and write nothing.
    let home = Home::new();
    journal_of(&home, 2);
    for apply in [false, true] {
        let mut out = String::new();
        let trace = files::capture(|| {
            assert!(
                run_repair(&home.journal(), apply, &mut out)
                    .unwrap()
                    .is_none()
            );
        });
        assert!(trace.is_empty());
        assert_eq!(out, "journal is healthy; nothing to repair.\n");
    }

    // 2. Damaged journal: read-only open notice, dry-run inspect (`apply = false`),
    // and repair (`apply = true`).
    let (home, prefix) = harmed(Harm::BadChecksum);
    fs::remove_file(home.segment(2)).unwrap();
    let before = contents(&home);

    let Opened::ReadOnly(read_only) = open(&home.journal(), 2).unwrap() else {
        panic!("expected read-only store");
    };
    let notice = read_only.notice();
    assert!(notice.contains("store started read-only"));
    assert!(notice.contains("record checksum mismatch"));
    assert!(notice.contains("seam store repair"));

    let mut preview = String::new();
    let preview_trace = files::capture(|| {
        assert!(
            run_repair(&home.journal(), false, &mut preview)
                .unwrap()
                .is_none()
        );
    });
    assert!(preview_trace.is_empty());
    assert_eq!(contents(&home), before);
    assert!(preview.contains("verified prefix ends at sequence 1"));
    assert!(preview.contains("record checksum mismatch"));
    assert!(preview.contains("segment 00000002: segment missing"));
    assert!(preview.contains("stranded readable commits after damage: 5, 6"));
    assert!(preview.contains("seam store repair --apply"));

    let mut applied = String::new();
    let repaired = run_repair(&home.journal(), true, &mut applied)
        .unwrap()
        .unwrap();
    assert_eq!(repaired.report.as_ref().unwrap().last_verified, 1);
    assert!(
        applied.contains("repaired: the journal now holds records through sequence 1; set aside:")
    );
    assert!(applied.contains("00000001.tmcj.1.damaged"));
    assert!(applied.contains("00000003.tmcj.1.damaged"));
    assert_eq!(home.records(), prefix);

    // 3. Unsupported format version: read-only notice warns against old repair,
    // and `run_repair` refuses in both modes without modifying files.
    let home = Home::new();
    let lines = journal_of(&home, 2);
    let mut newer = lines[1].clone();
    newer[0] = b'3';
    fs::write(home.segment(1), [&lines[0][..], &newer[..]].concat()).unwrap();
    let before = contents(&home);

    let Opened::ReadOnly(read_only) = open(&home.journal(), 2).unwrap() else {
        panic!("expected read-only on unsupported version");
    };
    assert!(read_only.notice().contains("newer seam binary"));
    assert!(
        read_only
            .notice()
            .contains("do not run 'seam store repair'")
    );

    for apply in [false, true] {
        let mut out = String::new();
        let mut result = None;
        let trace = files::capture(|| {
            result = Some(run_repair(&home.journal(), apply, &mut out));
        });
        assert!(trace.is_empty());
        assert_eq!(contents(&home), before);
        assert!(matches!(
            result.unwrap(),
            Err(Error::UnsupportedVersion { .. })
        ));
        assert!(out.contains("cannot repair"));
        assert!(out.contains("Upgrade seam"));
    }
}
