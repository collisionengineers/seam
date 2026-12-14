//! A repair that was started is finished before anything is written, and
//! `repair.pending` is only ever written whole (rulings L3 to L5).

use serde_json::json;

use super::{
    cross_version::{V1_LINE, V2_LINE, call, line_with_version, mixed_prefix, record},
    *,
};

const MODES: [Fault; 3] = [Fault::Fail, Fault::Kill, Fault::Crash];
const ENDINGS_OF_A_STOP: [Ending; 2] = [Ending::Restart, Ending::PowerCut];

fn pending_exists(home: &Home) -> bool {
    home.journal().join("repair.pending").exists()
}

#[test]
fn a_repair_that_was_started_is_finished_before_anything_is_written() {
    let mut with_pending = 0;
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let points = {
            let (home, _) = harmed(harm);
            home.disk()
                .run(None, || {
                    repair(&home.journal()).unwrap();
                })
                .len()
        };
        for at in 0..points {
            for fault in MODES {
                for ending in ENDINGS_OF_A_STOP {
                    let context = format!("{harm:?}: {at} {fault:?} {ending:?}");
                    let (home, prefix) = harmed(harm);
                    let before = contents(&home);
                    let mut disk = home.disk();
                    disk.run(Some((at, fault)), || {
                        let _ = repair(&home.journal());
                    });
                    end(&mut disk, ending);
                    if !pending_exists(&home) {
                        continue;
                    }
                    with_pending += 1;

                    // Neither `open` entry point writes, and the store is
                    // read-only with the way forward in its notice.
                    let mut opened = None;
                    let trace = files::capture(|| opened = Some(open(&home.journal(), 2)));
                    assert!(trace.is_empty(), "{context}: open wrote {trace:?}");
                    let Some(Ok(Opened::ReadOnly(store))) = opened else {
                        panic!("{context}: not read-only");
                    };
                    assert!(
                        store.notice().contains("seam store repair --apply"),
                        "{context}: {}",
                        store.notice()
                    );
                    let trace = files::capture(|| {
                        assert!(Committer::open(&home.journal(), 2).is_err(), "{context}");
                    });
                    assert!(trace.is_empty(), "{context}: wrote {trace:?}");
                    let reply = store.proposer().submit(proposal("late".into(), json!(1)));
                    assert!(matches!(ready(reply), Err(Error::StoreFault)), "{context}");

                    // `examine` shows what `run_repair` without `--apply` prints.
                    let report = examine(&home.journal()).unwrap().expect(&context);
                    assert_eq!(report.last_verified, prefix.len() as u64, "{context}");
                    let mut out = String::new();
                    assert!(
                        run_repair(&home.journal(), false, &mut out)
                            .unwrap()
                            .is_none()
                    );
                    assert!(out.starts_with(&report.to_string()), "{context}");

                    // Finishing the repair loses nothing and ends in the prefix.
                    disk.run(None, || {
                        assert!(repair(&home.journal()).unwrap().is_some(), "{context}");
                    });
                    disk.power_cut(false);
                    assert_nothing_destroyed(&home, &before, &context);
                    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
                    assert_eq!(home.records(), prefix, "{context}");
                    assert!(life(&home, &mut Ledger::default(), &[(1, false)]));
                }
            }
        }
    }
    assert!(
        with_pending > 20,
        "only {with_pending} runs had a pending repair"
    );
}

#[test]
fn repair_pending_is_only_ever_written_whole() {
    let last = {
        let (home, _) = harmed(Harm::BadChecksum);
        let trace = home.disk().run(None, || {
            repair(&home.journal()).unwrap();
        });
        let last = trace.len() - 1;
        assert_eq!(trace[last].0, Operation::SyncDirectory);
        assert_eq!(trace[last - 1].0, Operation::Remove);
        last
    };
    // The final directory sync fails: the rollback puts `repair.pending` back.
    let rollback = {
        let (home, _) = harmed(Harm::BadChecksum);
        let trace = home.disk().run(Some((last, Fault::Fail)), || {
            assert!(repair(&home.journal()).is_err());
        });
        let tail: Vec<_> = trace[last + 1..].iter().map(|entry| entry.0).collect();
        assert!(tail.contains(&Operation::Rename), "{tail:?}");
        trace.len()
    };
    for at in last + 1..rollback {
        for fault in FAULTS {
            for ending in ENDINGS_OF_A_STOP {
                let context = format!("rollback step {at} {fault:?} {ending:?}");
                let (home, prefix) = harmed(Harm::BadChecksum);
                let before = contents(&home);
                let mut disk = home.disk();
                disk.run_faults(&[(last, Fault::Fail), (at, fault)], || {
                    assert!(repair(&home.journal()).is_err(), "{context}");
                });
                end(&mut disk, ending);
                // Whatever `repair.pending` there is can be read, and the repair
                // can be finished.
                let mut out = String::new();
                run_repair(&home.journal(), false, &mut out)
                    .unwrap_or_else(|error| panic!("{context}: {error}"));
                disk.run(None, || {
                    repair(&home.journal()).unwrap_or_else(|error| panic!("{context}: {error}"));
                });
                disk.power_cut(false);
                // A retry that found the visible journal healthy cannot know
                // that the removal of `repair.pending` was not yet durable; the
                // cut shows the repair again, and it finishes then.
                if examine(&home.journal()).unwrap().is_some() {
                    disk.run(None, || {
                        assert!(
                            repair(&home.journal())
                                .unwrap_or_else(|error| panic!("{context}: {error}"))
                                .is_some()
                        );
                    });
                    disk.power_cut(false);
                }
                assert_nothing_destroyed(&home, &before, &context);
                assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
                assert_eq!(home.records(), prefix, "{context}");
            }
        }
    }
}

/// A journal whose first two records are the frozen ones and whose damage, at
/// the end of the first segment, has the given reason; with the reason it must
/// show.
fn damaged_by(reason: &str) -> Home {
    let home = Home::new();
    let kept = mixed_prefix();
    let line = |text: &str| text.as_bytes().to_vec();
    let json_line = |version: &str, json: &[u8]| {
        let checksum = journal::checksum_of(version, json);
        let mut line = format!("{version} {:08x} {checksum:08x} ", json.len()).into_bytes();
        line.extend_from_slice(json);
        line.push(b'\n');
        line
    };
    let keyed = || record(3, Some(call("request-2", "sha256:def", json!(1))));
    let mut second = None;
    let tail = match reason {
        "unsupported format version" => line_with_version(b"9", true),
        "invalid format version" => line_with_version(b"v2", true),
        "incomplete line" => {
            second = Some(journal::encode(&record(4, None)).unwrap());
            journal::encode(&record(3, None)).unwrap()[..20].to_vec()
        }
        "unexpected NUL bytes" => b"\0garbage\n".to_vec(),
        "segment missing" => {
            second = Some(Vec::new());
            Vec::new()
        }
        "invalid record JSON" => json_line("1", b"{bad"),
        "record version does not match call metadata" => {
            json_line("1", &serde_json::to_vec(&keyed()).unwrap())
        }
        "keyed call identity must be nonempty" => {
            let mut empty = keyed();
            empty.call.as_mut().unwrap().scope.key.clear();
            json_line("2", &serde_json::to_vec(&empty).unwrap())
        }
        "missing length" => line("1\n"),
        "invalid length" => line("1 zz\n"),
        "missing checksum" => line("1 00000002\n"),
        "invalid checksum" => line("1 00000002 zz\n"),
        "missing JSON" => line("1 00000002 00000000\n"),
        "record length mismatch" => line("1 00000002 00000000 {}x\n"),
        "record checksum mismatch" => line("1 00000002 00000000 {}\n"),
        "nonconsecutive journal sequence" => journal::encode(&record(5, None)).unwrap(),
        "commit contains no events" => {
            let mut empty = record(3, None);
            empty.events.clear();
            journal::encode(&empty).unwrap()
        }
        "event object and kind must be nonempty" => {
            let mut empty = record(3, None);
            empty.events[0].object.clear();
            journal::encode(&empty).unwrap()
        }
        "event position or time differs from its commit" => {
            let mut wrong = record(3, None);
            wrong.events[0].seq = 99;
            journal::encode(&wrong).unwrap()
        }
        other => panic!("no input for the reason {other:?}"),
    };
    fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
    if let Some(second) = second {
        let number = if reason == "segment missing" { 3 } else { 2 };
        let content = if second.is_empty() {
            journal::encode(&record(3, None)).unwrap()
        } else {
            second
        };
        fs::write(home.segment(number), content).unwrap();
    }
    assert_eq!(V1_LINE.len() + V2_LINE.len(), kept.len());
    home
}

#[test]
fn every_reason_the_journal_gives_survives_an_interrupted_repair() {
    let mut covered = Vec::new();
    for &reason in journal::REASONS {
        if reason == journal::REPAIR_PENDING {
            continue; // not a reason of the journal: the subject of the other tests
        }
        let home = damaged_by(reason);
        let report = examine(&home.journal())
            .unwrap()
            .unwrap_or_else(|| panic!("{reason}: no damage"));
        assert_eq!(report.damage.reason, reason);
        covered.push(reason);

        if reason == journal::UNSUPPORTED_VERSION || reason == journal::INVALID_VERSION {
            // These are refused: no repair is started, so none can be interrupted.
            let before = contents(&home);
            assert!(matches!(
                repair(&home.journal()),
                Err(Error::UnsupportedVersion { .. })
            ));
            assert_eq!(contents(&home), before);
            continue;
        }

        // Repair stopped just before it removes `repair.pending`.
        let probe = damaged_by(reason);
        let last = probe
            .disk()
            .run(None, || {
                repair(&probe.journal()).unwrap();
            })
            .len();
        let mut disk = home.disk();
        disk.run(Some((last - 2, Fault::Kill)), || {
            assert!(repair(&home.journal()).is_err(), "{reason}");
        });
        assert!(pending_exists(&home), "{reason}: no pending repair");

        let read_back = examine(&home.journal()).unwrap().unwrap();
        assert_eq!(read_back.damage.reason, reason);
        let mut out = String::new();
        run_repair(&home.journal(), false, &mut out).unwrap();
        assert!(out.contains(reason), "{reason}: {out}");
        let retried = repair(&home.journal()).unwrap().unwrap();
        assert_eq!(retried.report.damage.reason, reason);
    }
    // Every reason has an input: a new one cannot be added without a test.
    let mut expected: Vec<_> = journal::REASONS
        .iter()
        .copied()
        .filter(|reason| *reason != journal::REPAIR_PENDING)
        .collect();
    expected.sort_unstable();
    covered.sort_unstable();
    assert_eq!(covered, expected);
}
