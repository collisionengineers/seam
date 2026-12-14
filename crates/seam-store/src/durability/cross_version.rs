//! The cross-version proof required by ruling N39: records of format version 1
//! (unkeyed) and version 2 (keyed) side by side in one journal, every torn
//! prefix of each, malformed and unknown versions, and keyed replay across sync
//! and reply failures.

use serde_json::{Value, json};

use super::*;
use crate::{CallKey, KeyedCall};

/// A retention window, in seconds, that keeps keys committed at the fixtures'
/// time (1970) alive: about 126 years.
const RETENTION: u64 = 4_000_000_000;

/// A version 1 record as `0c65f15` wrote it.
pub(super) const V1_LINE: &str = concat!(
    "1 00000089 fb550b9f ",
    r#"{"seq":1,"incarnation":5,"time":1000,"events":[{"seq":1,"time":1000,"#,
    r#""object":"thread-1","kind":"change","payload":{"a":[1,2,null,"x"]}}]}"#,
    "\n",
);

/// A version 2 record: the checksum covers the version byte and the JSON.
pub(super) const V2_LINE: &str = concat!(
    "2 00000117 29cd596f ",
    r#"{"seq":2,"incarnation":5,"time":1000,"events":[{"seq":2,"time":1000,"#,
    r#""object":"thread-1","kind":"change","payload":{"b":true}}],"call":{"key":"request-1","#,
    r#""principal":"alice","method":"task/claim","fingerprint":"sha256:abc","#,
    r#""result":{"n":3.7416573867739413,"receipt":17,"z":null}}}"#,
    "\n",
);

fn v2_result() -> Value {
    json!({"n": 3.7416573867739413, "receipt": 17, "z": null})
}

pub(super) fn call(key: &str, fingerprint: &str, result: Value) -> KeyedCall {
    KeyedCall {
        scope: CallKey {
            key: key.to_owned(),
            principal: "alice".to_owned(),
            method: "task/claim".to_owned(),
        },
        fingerprint: fingerprint.to_owned(),
        result,
    }
}

/// A record at the fixtures' time, keyed or not.
pub(super) fn record(seq: u64, call: Option<KeyedCall>) -> Record {
    Record {
        seq,
        incarnation: 5,
        time: 1000,
        events: vec![crate::Event {
            seq,
            time: 1000,
            object: format!("object-{seq}"),
            kind: "change".to_owned(),
            payload: json!({"seq": seq}),
        }],
        call,
    }
}

fn keyed_proposal(object: &str, key: &str, fingerprint: &str, result: Value) -> Proposal {
    let mut proposal = proposal(object.to_owned(), json!({"object": object}));
    proposal.call = Some(call(key, fingerprint, result));
    proposal
}

fn settled(
    reply: impl Future<Output = Result<CommitResult, Error>>,
) -> Result<CommitResult, Error> {
    let Poll::Ready(result) = pin!(reply).poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("committer returned without replying");
    };
    result
}

fn open_keyed(home: &Home) -> (Committer, Proposer) {
    match crate::open_with_key_retention(&home.journal(), 6, RETENTION).unwrap() {
        Opened::Writable(committer, proposer) => (committer, proposer),
        Opened::ReadOnly(store) => panic!("read-only: {:?}", store.damage()),
    }
}

/// Starts the store, submits `proposals` as one batch and returns their replies.
fn commit(home: &Home, proposals: Vec<Proposal>) -> Vec<Result<CommitResult, Error>> {
    let (committer, proposer) = open_keyed(home);
    let replies: Vec<_> = proposals
        .into_iter()
        .map(|proposal| Box::into_pin(Box::new(proposer.submit(proposal))))
        .collect();
    drop(proposer);
    committer.run(|_| {}).unwrap();
    replies.into_iter().map(settled).collect()
}

fn keyed_records(home: &Home, key: &str) -> Vec<Record> {
    home.records()
        .into_iter()
        .filter(|record| {
            record
                .call
                .as_ref()
                .is_some_and(|call| call.scope.key == key)
        })
        .collect()
}

pub(super) fn mixed_prefix() -> Vec<u8> {
    [V1_LINE, V2_LINE].concat().into_bytes()
}

#[test]
fn version_one_then_two_replay_append_and_roll_over_without_rewriting_old_bytes() {
    let home = Home::new();
    fs::write(home.segment(1), mixed_prefix()).unwrap();

    // The keyed record behind an unkeyed one is retained by a reopen.
    let replies = commit(
        &home,
        vec![
            keyed_proposal("thread-1", "request-1", "sha256:abc", json!("other")),
            keyed_proposal("thread-1", "request-1", "sha256:xyz", json!("other")),
        ],
    );
    let replayed = replies[0].as_ref().unwrap();
    assert_eq!(replayed.seq, 2);
    assert_eq!(replayed.result, Some(v2_result()));
    assert!(matches!(replies[1], Err(Error::KeyReused)));
    assert_eq!(home.records().len(), 2);

    // New commits of both versions after the old ones, across a rollover.
    let (mut committer, proposer) = open_keyed(&home);
    committer.journal.segment_bytes = SEGMENT_BYTES;
    let replies: Vec<_> = [
        proposal("plain-1".to_owned(), json!(1)),
        keyed_proposal("keyed-1", "request-2", "sha256:def", json!({"receipt": 18})),
        proposal("plain-2".to_owned(), json!(2)),
        keyed_proposal("keyed-2", "request-3", "sha256:ghi", json!(null)),
    ]
    .into_iter()
    .map(|proposal| proposer.submit(proposal))
    .map(|reply| Box::into_pin(Box::new(reply)))
    .collect();
    drop(proposer);
    committer.run(|_| {}).unwrap();
    for (index, reply) in replies.into_iter().enumerate() {
        assert_eq!(settled(reply).unwrap().seq, 3 + index as u64);
    }
    assert!(home.segment(2).exists(), "the commits did not roll over");

    // The frozen lines are still the first bytes of the first segment.
    let first = fs::read(home.segment(1)).unwrap();
    assert!(first.starts_with(&mixed_prefix()));
    let versions: Vec<u8> = home
        .records()
        .iter()
        .map(|record| journal::encode(record).unwrap()[0])
        .collect();
    assert_eq!(versions, *b"121212");

    // After a restart every key replays with its original sequence and result.
    let replies = commit(
        &home,
        vec![
            keyed_proposal("thread-1", "request-1", "sha256:abc", json!("x")),
            keyed_proposal("keyed-1", "request-2", "sha256:def", json!("x")),
            keyed_proposal("keyed-2", "request-3", "sha256:ghi", json!("x")),
        ],
    );
    let replies: Vec<_> = replies.into_iter().map(Result::unwrap).collect();
    assert_eq!(
        replies
            .iter()
            .map(|reply| (reply.seq, reply.result.clone()))
            .collect::<Vec<_>>(),
        [
            (2, Some(v2_result())),
            (4, Some(json!({"receipt": 18}))),
            (6, Some(json!(null))),
        ]
    );
    assert_eq!(home.records().len(), 6);
}

#[test]
fn every_torn_prefix_of_a_version_one_and_of_a_version_two_record_is_cut_off() {
    use Operation::{Rewrite, SyncDirectory, SyncFile, Truncate};

    let kept = mixed_prefix();
    for (name, torn, key) in [
        (
            "version 2 tail",
            record(
                3,
                Some(call("request-2", "sha256:def", json!({"receipt": 18}))),
            ),
            Some("request-2"),
        ),
        ("version 1 tail", record(3, None), None),
    ] {
        let home = Home::new();
        let path = home.segment(1);
        let line = journal::encode(&torn).unwrap();
        assert_eq!(line[0], if key.is_some() { b'2' } else { b'1' }, "{name}");
        for cut in 1..line.len() {
            for nul_pad in [0, 512 - ((kept.len() + cut) % 512)] {
                let mut candidate = [&kept[..], &line[..cut]].concat();
                candidate.extend(std::iter::repeat_n(0u8, nul_pad));
                fs::write(&path, &candidate).unwrap();
                let context = format!("{name}, cut {cut}, pad {nul_pad}");
                assert!(examine(&home.journal()).unwrap().is_none(), "{context}");

                let mut store = None;
                let trace = files::capture(|| {
                    store = Some(crate::open_with_key_retention(
                        &home.journal(),
                        6,
                        RETENTION,
                    ));
                });
                let trace: Vec<_> = trace.iter().map(|entry| entry.0).collect();
                assert_eq!(
                    trace,
                    [Truncate, Rewrite, SyncFile, SyncDirectory],
                    "{context}"
                );
                let Ok(Opened::Writable(committer, proposer)) = store.unwrap() else {
                    panic!("{context}: not writable");
                };
                assert_eq!(fs::read(&path).unwrap(), kept, "{context}");

                // The keyed record before the tail survives; the torn one, never
                // answered, is a new call.
                let checks = [
                    keyed_proposal("thread-1", "request-1", "sha256:abc", json!("x")),
                    keyed_proposal(
                        "keyed-1",
                        key.unwrap_or("request-4"),
                        "sha256:def",
                        json!({"receipt": 18}),
                    ),
                ];
                let replies: Vec<_> = checks
                    .into_iter()
                    .map(|check| Box::into_pin(Box::new(proposer.submit(check))))
                    .collect();
                drop(proposer);
                committer.run(|_| {}).unwrap();
                let replies: Vec<_> = replies.into_iter().map(settled).collect();
                let replayed = replies[0].as_ref().unwrap();
                assert_eq!(
                    (replayed.seq, replayed.result.clone()),
                    (2, Some(v2_result())),
                    "{context}"
                );
                let committed = replies[1].as_ref().unwrap();
                assert_eq!(committed.seq, 3, "{context}");
                assert_eq!(committed.result, Some(json!({"receipt": 18})), "{context}");
                assert_eq!(home.records().len(), 3, "{context}");
            }
        }
    }
}

/// One complete line of the third record with its version token replaced.
pub(super) fn line_with_version(version: &[u8], keyed: bool) -> Vec<u8> {
    let original = journal::encode(&record(
        3,
        keyed.then(|| call("request-2", "sha256:def", json!(1))),
    ))
    .unwrap();
    let token = original.iter().position(|byte| *byte == b' ').unwrap();
    [version, &original[token..]].concat()
}

#[test]
fn unknown_versions_start_read_only_keep_the_keyed_prefix_and_refuse_repair() {
    for version in ["0", "3", "9", "10", "42", "255"] {
        let home = Home::new();
        let kept = mixed_prefix();
        let tail = line_with_version(version.as_bytes(), true);
        fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
        let before = contents(&home);

        let damage = assert_read_only(&home, &home.records_before_tail(), version);
        assert_eq!(damage.reason, "unsupported format version", "{version}");
        assert_eq!((damage.segment, damage.offset), (1, kept.len() as u64));
        assert!(matches!(
            scan(&home.journal(), |_| {}),
            Err(Error::UnsupportedVersion { segment: 1, offset }) if offset == kept.len() as u64
        ));

        // The read-only store answers a retry of a keyed call with `store_fault`.
        let Opened::ReadOnly(store) = open(&home.journal(), 2).unwrap() else {
            panic!("{version}: not read-only");
        };
        let retry = store.proposer().submit(keyed_proposal(
            "thread-1",
            "request-1",
            "sha256:abc",
            json!("x"),
        ));
        assert!(
            matches!(settled(retry), Err(Error::StoreFault)),
            "{version}"
        );

        // `examine` shows it, and an older binary's `repair` refuses it.
        assert!(examine(&home.journal()).unwrap().is_some());
        let mut repaired = None;
        let trace = files::capture(|| repaired = Some(repair(&home.journal())));
        assert!(trace.is_empty(), "{version}: wrote {trace:?}");
        assert!(matches!(
            repaired.unwrap(),
            Err(Error::UnsupportedVersion { segment: 1, .. })
        ));
        assert_eq!(contents(&home), before, "{version}");
    }
}

/// Complete lines whose version token is malformed or missing, including the
/// inputs of the second-round reviews.
fn malformed_tails() -> Vec<(String, Vec<u8>)> {
    let mut tails: Vec<(String, Vec<u8>)> = Vec::new();
    for token in ["v2", "02", "2x", "-1", "1.0", "2.1", "", "two"] {
        tails.push((
            format!("token {token:?}"),
            line_with_version(token.as_bytes(), true),
        ));
    }
    for (name, line) in [
        (
            "reviewer: v2 and an empty body",
            &b"v2 00000002 00000000 {}\n"[..],
        ),
        (
            "reviewer: tab-separated header",
            b"3\t00000004\t00000000\tnull\n",
        ),
        (
            "reviewer: NUL after the token",
            b"3\0 00000004 00000000 null\n",
        ),
        ("reviewer: leading zero", b"02 00000004 00000000 null\n"),
    ] {
        tails.push((name.to_owned(), line.to_vec()));
    }
    tails
}

#[test]
fn malformed_versions_start_read_only_and_every_repair_path_refuses_them() {
    let kept = mixed_prefix();
    for (name, tail) in malformed_tails() {
        let home = Home::new();
        fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
        let before = contents(&home);

        let damage = assert_read_only(&home, &home.records_before_tail(), &name);
        assert!(
            damage.reason == "invalid format version",
            "{name}: {}",
            damage.reason
        );
        assert_eq!(damage.offset, kept.len() as u64, "{name}");
        assert!(examine(&home.journal()).unwrap().is_some(), "{name}");
        let Opened::ReadOnly(store) = open(&home.journal(), 2).unwrap() else {
            panic!("{name}: not read-only");
        };
        assert!(
            store
                .notice()
                .contains("cannot tell a damaged version header"),
            "{name}"
        );

        let mut results = Vec::new();
        let trace = files::capture(|| {
            results.push(repair(&home.journal()).map(|_| ()));
            for apply in [false, true] {
                results.push(run_repair(&home.journal(), apply, &mut String::new()).map(|_| ()));
            }
        });
        assert!(trace.is_empty(), "{name}: wrote {trace:?}");
        for result in results {
            assert!(
                matches!(result, Err(Error::UnsupportedVersion { segment: 1, offset }) if offset == kept.len() as u64),
                "{name}: {result:?}"
            );
        }
        assert_eq!(contents(&home), before, "{name}");
    }

    // After earlier damage, in a later record.
    for (name, tail) in malformed_tails() {
        let home = Home::new();
        let mut damaged = V2_LINE.as_bytes().to_vec();
        damaged[3] = b'f'; // inside the length field: ordinary damage
        let second = [V1_LINE.as_bytes(), &damaged[..]].concat();
        fs::write(home.segment(1), second).unwrap();
        fs::write(home.segment(2), &tail).unwrap();
        let before = contents(&home);
        let mut result = None;
        let trace = files::capture(|| result = Some(repair(&home.journal())));
        assert!(trace.is_empty(), "{name}: wrote {trace:?}");
        assert!(
            matches!(
                result.unwrap(),
                Err(Error::UnsupportedVersion { segment: 2, .. })
            ),
            "{name}"
        );
        assert_eq!(contents(&home), before, "{name}");
    }
}

#[test]
fn supported_versions_with_a_bad_body_are_ordinary_damage_that_repair_sets_aside() {
    let kept = mixed_prefix();
    let keyed_json =
        serde_json::to_vec(&record(3, Some(call("request-2", "f", json!(1))))).unwrap();
    let plain_json = serde_json::to_vec(&record(3, None)).unwrap();
    let relabel = |version: &str, json: &[u8], over_v1_checksum: bool| {
        let checksum = if over_v1_checksum {
            journal::checksum_of("1", json)
        } else {
            journal::checksum_of(version, json)
        };
        let mut line = format!("{version} {:08x} {checksum:08x} ", json.len()).into_bytes();
        line.extend_from_slice(json);
        line.push(b'\n');
        line
    };
    let cases = [
        (
            "keyed body under version 1",
            relabel("1", &keyed_json, false),
            "record version does not match call metadata",
        ),
        (
            "unkeyed body under version 2",
            relabel("2", &plain_json, false),
            "record version does not match call metadata",
        ),
        (
            "version 2 over a version 1 checksum",
            relabel("2", &keyed_json, true),
            "record checksum mismatch",
        ),
    ];

    for (name, tail, reason) in cases {
        let home = Home::new();
        fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
        let before = contents(&home);

        let damage = assert_read_only(&home, &home.records_before_tail(), name);
        assert_eq!(damage.reason, reason, "{name}");
        assert_eq!(
            (damage.segment, damage.offset),
            (1, kept.len() as u64),
            "{name}"
        );
        assert!(examine(&home.journal()).unwrap().is_some(), "{name}");
        assert_eq!(contents(&home), before, "{name}");

        // Repair ends the journal at the verified prefix, and the keyed record
        // in it still answers a retry with its original sequence and result.
        let repaired = repair(&home.journal()).unwrap();
        assert!(repaired.is_some(), "{name}");
        assert_eq!(fs::read(home.segment(1)).unwrap(), kept, "{name}");
        let replies = commit(
            &home,
            vec![keyed_proposal(
                "thread-1",
                "request-1",
                "sha256:abc",
                json!("x"),
            )],
        );
        let replayed = replies[0].as_ref().unwrap();
        assert_eq!(
            (replayed.seq, replayed.result.clone()),
            (2, Some(v2_result())),
            "{name}"
        );
        assert_eq!(home.records().len(), 2, "{name}");
    }
}

impl Home {
    /// The two frozen records that precede a damaged tail.
    fn records_before_tail(&self) -> Vec<Record> {
        let mut records = Vec::new();
        for line in [V1_LINE, V2_LINE] {
            records.push(journal::decode(line.as_bytes()).unwrap());
        }
        records
    }
}

/// What the callers of a keyed store have been told: the key, sequence and
/// stored result of every answered call.
type Told = Vec<(String, u64, Value)>;

const KEYS: [(&str, &str); 3] = [
    ("request-1", "sha256:abc"),
    ("request-2", "sha256:def"),
    ("request-3", "sha256:ghi"),
];

/// The result a call stores. `request-1` is the frozen version 2 record that
/// the journal starts with, so its first call is a replay of it.
fn result_of(key: &str) -> Value {
    if key == "request-1" {
        v2_result()
    } else {
        json!({ "receipt": key })
    }
}

/// One process over a journal of a version 1 record and a version 2 record: a
/// batch of keyed and unkeyed calls, one key repeated inside it. With
/// `lose_replies` the callers are gone before the commit is answered.
fn keyed_life(home: &Home, told: &mut Told, lose_replies: bool) {
    let (committer, proposer) = match crate::open_with_key_retention(&home.journal(), 6, RETENTION)
    {
        Ok(Opened::Writable(committer, proposer)) => (committer, proposer),
        Ok(Opened::ReadOnly(store)) => panic!("read-only without damage: {:?}", store.damage()),
        Err(Error::Io(_)) => return,
        Err(error) => panic!("open: {error}"),
    };
    let mut calls: Vec<(String, Proposal)> = Vec::new();
    for (index, (key, fingerprint)) in KEYS.iter().enumerate() {
        calls.push((
            (*key).to_owned(),
            keyed_proposal(&format!("keyed-{index}"), key, fingerprint, result_of(key)),
        ));
        if index == 0 {
            // The same key again in the same batch is answered as a replay.
            calls.push((
                (*key).to_owned(),
                keyed_proposal("keyed-again", key, fingerprint, json!("other")),
            ));
        }
        calls.push((
            String::new(),
            proposal(format!("plain-{index}"), json!(index)),
        ));
    }
    let mut replies = Vec::new();
    for (key, call) in calls {
        let reply = proposer.submit(call);
        if lose_replies {
            drop(reply);
        } else {
            replies.push((key, Box::into_pin(Box::new(reply))));
        }
    }
    drop(proposer);
    let result = committer.run(|_| {});
    for (key, reply) in replies {
        match settled(reply) {
            Ok(CommitResult { seq, result }) if !key.is_empty() => {
                let result = result.expect("a keyed commit returns its result");
                assert_eq!(result, result_of(&key));
                told.push((key, seq, result));
            }
            Ok(_) => {}
            Err(Error::StoreFault) => assert!(result.is_err(), "refused without a fault"),
            Err(error) => panic!("reply: {error}"),
        }
    }
}

/// Starts again without faults and checks the exactly-once oracle: whatever
/// was answered is still there and replays with its sequence and result; a key
/// that was not answered is either replayed from a durable record or committed
/// once; in every case a key names one record.
fn settle_keys(home: &Home, disk: &mut Disk, told: &mut Told, allow_read_only_repair: bool) {
    disk.run(None, || {
        if allow_read_only_repair
            && let Opened::ReadOnly(store) =
                crate::open_with_key_retention(&home.journal(), 6, RETENTION).unwrap()
        {
            let mut prefix = Vec::new();
            store.scan(|record| prefix.push(record)).unwrap();
            for (key, seq, _) in told.iter() {
                assert!(
                    prefix.iter().any(|record| record.seq == *seq
                        && record
                            .call
                            .as_ref()
                            .is_some_and(|call| call.scope.key == *key)),
                    "answered {key} at {seq} is not in the verified prefix"
                );
            }
            assert!(repair(&home.journal()).unwrap().is_some());
        }
        retry_all(home, &mut *told);
    });
    disk.power_cut(false);
    disk.run(None, || retry_all(home, &mut *told));
}

/// Retries every key, checks everything told so far, and adds every answer it
/// gets to `told`: the power cut that follows must not take any of them back.
fn retry_all(home: &Home, told: &mut Told) {
    let replies = commit(
        home,
        KEYS.iter()
            .map(|(key, fingerprint)| {
                keyed_proposal(&format!("retry-{key}"), key, fingerprint, result_of(key))
            })
            .chain(KEYS.iter().map(|(key, _)| {
                keyed_proposal(
                    &format!("other-{key}"),
                    key,
                    "sha256:different",
                    json!("other"),
                )
            }))
            .collect(),
    );
    let (same, other) = replies.split_at(KEYS.len());
    for ((key, _), reply) in KEYS.iter().zip(same) {
        let reply = reply.as_ref().unwrap();
        assert_eq!(reply.result, Some(result_of(key)), "{key}");
        let records = keyed_records(home, key);
        assert_eq!(records.len(), 1, "{key} names {} records", records.len());
        assert_eq!(reply.seq, records[0].seq, "{key}");
    }
    for (key, seq, result) in told.iter() {
        let reply = same[KEYS.iter().position(|(name, _)| name == key).unwrap()]
            .as_ref()
            .unwrap();
        assert_eq!(
            (reply.seq, reply.result.as_ref()),
            (*seq, Some(result)),
            "{key} was answered and its replay differs"
        );
    }
    for reply in other {
        assert!(matches!(reply, Err(Error::KeyReused)), "{reply:?}");
    }
    for ((key, _), reply) in KEYS.iter().zip(same) {
        let reply = reply.as_ref().unwrap();
        let answer = ((*key).to_owned(), reply.seq, result_of(key));
        if !told.contains(&answer) {
            told.push(answer);
        }
    }
    // The journal's own two frozen records are untouched at its head.
    let records = home.records();
    assert_eq!(records[0], journal::decode(V1_LINE.as_bytes()).unwrap());
    assert_eq!(records[1], journal::decode(V2_LINE.as_bytes()).unwrap());
}

fn keyed_workload(home: &Home, told: &mut Told, lose_replies: bool) {
    keyed_life(home, told, lose_replies);
}

#[test]
fn keyed_calls_are_exactly_once_across_sync_and_reply_failures() {
    for lose_replies in [false, true] {
        let seeded = || {
            let home = Home::new();
            fs::write(home.segment(1), mixed_prefix()).unwrap();
            home
        };
        let clean = seeded();
        let points = clean
            .disk()
            .run(None, || {
                keyed_workload(&clean, &mut Told::new(), lose_replies);
            })
            .len();
        assert!(points >= 6, "the scenario is too short: {points}");
        for at in 0..points {
            for fault in FAULTS {
                for ending in ENDINGS {
                    let context = Point(at, fault, ending);
                    let home = seeded();
                    let mut disk = home.disk();
                    let mut told = Told::new();
                    let trace = disk.run(Some((at, fault)), || {
                        keyed_workload(&home, &mut told, lose_replies);
                    });
                    assert!(
                        trace.len() > at,
                        "{context:?}, lost replies {lose_replies}: the fault was not reached"
                    );
                    end(&mut disk, ending);
                    settle_keys(
                        &home,
                        &mut disk,
                        &mut told,
                        ending == Ending::ReorderedPowerCut,
                    );
                }
            }
        }
        // Without a fault every call is answered, and a restart replays each.
        let home = seeded();
        let mut told = Told::new();
        home.disk()
            .run(None, || keyed_workload(&home, &mut told, lose_replies));
        assert_eq!(told.len(), if lose_replies { 0 } else { 4 });
        retry_all(&home, &mut told);
    }
}
