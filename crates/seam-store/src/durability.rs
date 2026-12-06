//! Fault injection over the faulty disk of `files::sim`: every operation of a
//! scenario is failed, torn and dropped in turn, and what was acknowledged or
//! shown must still be there.

use std::{
    collections::BTreeMap,
    fs,
    future::Future,
    path::PathBuf,
    pin::pin,
    task::{Context, Poll, Waker},
};

use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

use crate::{
    BlobId, Blobs, Change, Committer, Damage, Error, Opened, Proposal, Proposer, Record,
    Unreadable, examine, files,
    files::sim::{Disk, Fault, Operation, Trace},
    journal, open, repair, scan,
};

const FAULTS: [Fault; 4] = [Fault::Fail, Fault::Tear, Fault::Kill, Fault::Crash];
/// Room for two of these records and not three.
const SEGMENT_BYTES: u64 = 420;

/// How the next process finds the disk.
#[derive(Debug, Clone, Copy)]
enum Ending {
    /// Only the process stopped: everything visible is still there.
    Restart,
    PowerCut,
    /// A power cut with half of the waiting bytes written.
    TornPowerCut,
}

const ENDINGS: [Ending; 3] = [Ending::Restart, Ending::PowerCut, Ending::TornPowerCut];

fn end(disk: &mut Disk, ending: Ending) {
    match ending {
        Ending::Restart => {}
        Ending::PowerCut => disk.power_cut(false),
        Ending::TornPowerCut => disk.power_cut(true),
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

type Reply = Box<dyn Future<Output = Result<u64, Error>>>;

fn ready(reply: impl Future<Output = Result<u64, Error>>) -> Result<u64, Error> {
    let Poll::Ready(result) = pin!(reply).poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("committer returned without replying");
    };
    result
}

fn proposal(object: String, payload: Value) -> Proposal {
    Proposal {
        expects: [(object.clone(), 0)].into(),
        events: vec![Change {
            object,
            kind: "made".to_owned(),
            payload,
        }],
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
/// more power cut.
fn settle(home: &Home, disk: &mut Disk, ledger: &mut Ledger) {
    disk.run(None, || {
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
                settle(&home, &mut disk, &mut ledger);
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
            // The other endings of the first fault leave a subset of what a
            // restart or a torn cut leaves.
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
                            settle(&home, &mut disk, &mut ledger);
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
    use Operation::{SyncDirectory, SyncFile, Truncate};

    let home = Home::new();
    let lines = journal_of(&home, 4);
    let path = home.segment(2);
    let whole = fs::read(&path).unwrap();
    assert_eq!(whole, lines[2..].concat());
    let kept = lines[2].len();
    for cut in kept + 1..whole.len() {
        fs::write(&path, &whole[..cut]).unwrap();
        assert!(examine(&home.journal()).unwrap().is_none(), "cut {cut}");
        let trace = files::capture(|| {
            assert!(matches!(
                open(&home.journal(), 2).unwrap(),
                Opened::Writable(..)
            ));
        });
        assert_eq!(
            trace.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            [Truncate, SyncFile, SyncDirectory],
            "cut {cut}"
        );
        assert_eq!(fs::read(&path).unwrap(), whole[..kept], "cut {cut}");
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

    // Complete but for the line end, and wrong.
    let mut wrong = whole[..end - 1].to_vec();
    wrong[end - 3] ^= 1;
    // A body longer than the longest there is, declared and cut short.
    let huge = b"1 7fffffff 00000000 {".to_vec();
    // More than a line can hold, without a line end.
    let endless = vec![b'x'; journal::MAX_LINE_BYTES + 2];
    for (tail, prefix) in [
        (wrong, &records[..2]),
        ([&whole[..], &huge].concat(), &records[..]),
        ([&whole[..], &endless].concat(), &records[..]),
    ] {
        fs::write(&path, &tail).unwrap();
        assert_read_only(&home, prefix, "tail");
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
        [Unreadable {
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
            Unreadable {
                segment: 2,
                offset: 0,
                length: 0,
                reason: "segment missing",
            },
            Unreadable {
                segment: 3,
                offset: 0,
                length: length as u64,
                reason: "unsupported format version",
            },
        ]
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
        [Unreadable {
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
        assert_eq!(repaired.report.last_verified, prefix.len() as u64);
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
        assert!(repair(&home.journal()).unwrap().is_none());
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
                    let mut ledger = Ledger::default();
                    disk.run(None, || {
                        repair(&home.journal()).unwrap();
                        assert!(life(&home, &mut ledger, &[(2, false), (2, false)]));
                    });
                    disk.power_cut(false);
                    let records = home.records();
                    assert_eq!(records[..prefix.len()], prefix, "{context}");
                    assert_eq!(records.len(), prefix.len() + 4, "{context}");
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
