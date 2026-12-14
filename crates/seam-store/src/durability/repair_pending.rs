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

/// The index of `repair`'s final directory sync, the one that makes the removal
/// of `repair.pending` durable, and of the last operation that writes
/// `repair.pending` (its directory sync).
fn last_sync(harm: Harm) -> (usize, usize) {
    let (home, _) = harmed(harm);
    let trace = home.disk().run(None, || {
        repair(&home.journal()).unwrap();
    });
    let last = trace.len() - 1;
    assert_eq!(trace[last].0, Operation::SyncDirectory);
    assert_eq!(trace[last - 1].0, Operation::Remove);
    let stored = trace
        .iter()
        .position(|entry| entry.0 == Operation::SyncDirectory)
        .unwrap();
    (last, stored)
}

/// A node that starts, if it can, and acknowledges commits. With a
/// `repair.pending` in sight it cannot: it starts read-only.
pub(super) fn node(home: &Home, disk: &mut Disk, ledger: &mut Ledger) {
    if !pending_exists(home) {
        disk.run(None, || {
            assert!(life(home, ledger, &[(2, false), (1, false)]));
        });
    }
}

/// After the power cut: finish what is found, and check that every commit that
/// was acknowledged is in the journal and every byte that was taken out of it
/// is in a file set aside.
fn finish_and_check(
    home: &Home,
    disk: &mut Disk,
    ledger: &Ledger,
    before: &BTreeMap<String, Vec<u8>>,
    prefix: &[Record],
    context: &str,
) {
    disk.power_cut(false);
    if examine(&home.journal()).unwrap().is_some() {
        disk.run(None, || {
            repair(&home.journal()).unwrap_or_else(|error| panic!("{context}: {error}"));
        });
        disk.power_cut(false);
    }
    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
    let records = home.records();
    assert_eq!(records[..prefix.len()], *prefix, "{context}");
    ledger.check(home, &records);
    assert_nothing_destroyed(home, before, context);
}

#[test]
fn repair_pending_is_written_whole_before_anything_it_names_exists() {
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let (_, stored) = last_sync(harm);
        for at in 0..=stored {
            for fault in FAULTS {
                for ending in ENDINGS_OF_A_STOP {
                    let context = format!("{harm:?}: step {at} {fault:?} {ending:?}");
                    let (home, prefix) = harmed(harm);
                    let before = contents(&home);
                    let mut disk = home.disk();
                    let trace = disk.run(Some((at, fault)), || {
                        assert!(repair(&home.journal()).is_err(), "{context}");
                    });
                    // Nothing it names exists before it is there, whole.
                    for (_, path) in &trace[..stored.min(trace.len() - 1)] {
                        let name = path.file_name().unwrap().to_string_lossy().into_owned();
                        assert!(
                            name.starts_with("repair.pending"),
                            "{context}: {name} was touched before repair.pending was stored"
                        );
                    }
                    end(&mut disk, ending);
                    let mut out = String::new();
                    run_repair(&home.journal(), false, &mut out)
                        .unwrap_or_else(|error| panic!("{context}: {error}"));
                    disk.run(None, || {
                        repair(&home.journal())
                            .unwrap_or_else(|error| panic!("{context}: {error}"));
                    });
                    let mut ledger = Ledger::default();
                    node(&home, &mut disk, &mut ledger);
                    finish_and_check(&home, &mut disk, &ledger, &before, &prefix, &context);
                }
            }
        }
    }
}

/// The final review's input: the last directory sync fails, the rollback dies,
/// a node acknowledges commits, the power is cut, and `repair --apply` runs.
#[test]
fn a_forgotten_removal_of_repair_pending_loses_no_acknowledged_commit() {
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let (last, _) = last_sync(harm);
        for fault in [Fault::Fail, Fault::Crash] {
            let context = format!("{harm:?} {fault:?}");
            let (home, prefix) = harmed(harm);
            let before = contents(&home);
            let mut disk = home.disk();
            disk.run_faults(&[(last, fault)], || {
                assert!(repair(&home.journal()).is_err(), "{context}");
            });
            let mut retried = None;
            disk.run(None, || retried = Some(repair(&home.journal())));
            assert!(retried.unwrap().is_ok(), "{context}");
            let mut ledger = Ledger::default();
            node(&home, &mut disk, &mut ledger);
            assert!(!ledger.promised.is_empty(), "{context}: no node ran");
            disk.power_cut(false);
            // The stale `repair.pending` is back: the store is read-only.
            let Opened::ReadOnly(store) = open(&home.journal(), 2).unwrap() else {
                panic!("{context}: writable beside a pending repair");
            };
            assert!(store.notice().contains("seam store repair --apply"));
            finish_and_check(&home, &mut disk, &ledger, &before, &prefix, &context);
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
        assert_eq!(retried.report.as_ref().unwrap().damage.reason, reason);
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

/// What the operator is told by the read-only notice, and what `run_repair`
/// does with the same journal: they must agree on whether a version problem
/// stops the repair.
fn assert_notice_and_run_repair_agree(home: &Home, context: &str) -> bool {
    let Opened::ReadOnly(store) = open(&home.journal(), 2).unwrap() else {
        panic!("{context}: not read-only");
    };
    let notice = store.notice();
    let refuses_notice = notice.contains("cannot tell a damaged version header");
    let offers_notice = notice.contains("seam store repair --apply");
    assert_ne!(refuses_notice, offers_notice, "{context}: {notice}");

    let before = contents(home);
    let mut out = String::new();
    let preview = run_repair(&home.journal(), false, &mut out);
    let refuses = matches!(preview, Err(Error::UnsupportedVersion { .. }));
    assert_eq!(refuses, refuses_notice, "{context}: {notice} / {out}");
    assert_eq!(out.contains("cannot repair"), refuses, "{context}: {out}");
    assert_eq!(
        out.contains("seam store repair --apply"),
        !refuses,
        "{context}: {out}"
    );
    assert_eq!(contents(home), before, "{context}: the preview wrote");
    refuses
}

#[test]
fn a_line_feed_inside_the_body_of_a_supported_record_is_ordinary_damage() {
    // Where, in the second record of a two-record journal, the bytes change.
    let body = |lines: &[Vec<u8>]| lines[0].len() + lines[1].len() / 2 + 10;
    for (name, positions) in [
        ("one line feed in the body", vec![0usize]),
        ("a garbage sector with several", vec![0, 3, 9, 17]),
        ("the first byte of the body", vec![usize::MAX]),
    ] {
        let home = Home::new();
        let lines = journal_of(&home, 2);
        let first = home.records()[..1].to_vec();
        let mut content = fs::read(home.segment(1)).unwrap();
        let header = lines[0].len() + lines[1].iter().position(|b| *b == b'{').unwrap();
        for position in positions {
            let at = if position == usize::MAX {
                header
            } else {
                body(&lines) + position
            };
            content[at] = b'\n';
        }
        fs::write(home.segment(1), &content).unwrap();
        let before = contents(&home);

        let report = examine(&home.journal()).unwrap().unwrap();
        assert!(
            report.unreadable.iter().all(|item| !matches!(
                item,
                Unreadable::Record { reason, .. } if *reason == "invalid format version"
            )),
            "{name}: {report}"
        );
        // The record is one span, as the header claims it.
        assert!(
            matches!(
                report.unreadable.first(),
                Some(Unreadable::Record { offset, length, .. })
                    if *offset == lines[0].len() as u64 && *length == lines[1].len() as u64
            ),
            "{name}: {report}"
        );
        assert!(!assert_notice_and_run_repair_agree(&home, name), "{name}");
        assert_eq!(contents(&home), before, "{name}");

        // Repair sets it aside and ends on the first record.
        let mut out = String::new();
        let repaired = run_repair(&home.journal(), true, &mut out).unwrap();
        assert!(repaired.is_some(), "{name}: {out}");
        assert_eq!(home.records(), first, "{name}");
        assert_nothing_destroyed(&home, &before, name);
    }

    // Where the header's own length is damaged the claim does not end at a line
    // feed: the lines are read as they fall, and a line that starts with no
    // supported version is a version problem, in the notice and in `run_repair`.
    let home = Home::new();
    let lines = journal_of(&home, 2);
    let mut content = fs::read(home.segment(1)).unwrap();
    let length_digit = lines[0].len() + 2 + 6;
    content[length_digit] = if content[length_digit] == b'0' {
        b'1'
    } else {
        b'0'
    };
    let body_at = lines[0].len() + lines[1].len() / 2 + 10;
    content[body_at] = b'\n';
    fs::write(home.segment(1), &content).unwrap();
    assert!(assert_notice_and_run_repair_agree(&home, "damaged length"));
}

#[test]
fn the_notice_and_run_repair_say_the_same_for_every_reason() {
    let mut refused = Vec::new();
    for &reason in journal::REASONS {
        if reason == journal::REPAIR_PENDING {
            continue;
        }
        let home = damaged_by(reason);
        if assert_notice_and_run_repair_agree(&home, reason) {
            refused.push(reason);
        }
    }
    // Only the version problems are refused.
    refused.sort_unstable();
    let mut expected = vec![journal::UNSUPPORTED_VERSION, journal::INVALID_VERSION];
    expected.sort_unstable();
    assert_eq!(refused, expected);

    // The same after earlier ordinary damage: the journal stops at a bad
    // checksum in the second record, and the reason under test comes later.
    let mut refused_later = Vec::new();
    for &reason in journal::REASONS {
        if reason == journal::REPAIR_PENDING || reason == journal::SEGMENT_MISSING {
            continue;
        }
        let home = damaged_by(reason);
        let mut content = fs::read(home.segment(1)).unwrap();
        content[V1_LINE.len() + 11] ^= 1;
        fs::write(home.segment(1), content).unwrap();
        let context = format!("{reason}, after a bad checksum");
        if assert_notice_and_run_repair_agree(&home, &context) {
            refused_later.push(reason);
        }
    }
    refused_later.sort_unstable();
    assert_eq!(refused_later, expected);
}

/// One run of the matrix: the faults of the repair, how the first life ends, a
/// retried repair, a node that acknowledges commits, a power cut, and
/// `repair --apply`; then everything is verified.
fn matrix_run(harm: Harm, faults: &[(usize, Fault)], ending: Ending) {
    let context = format!("{harm:?} {faults:?} {ending:?}");
    let (home, prefix) = harmed(harm);
    let before = contents(&home);
    let mut disk = home.disk();
    disk.run_faults(faults, || {
        let _ = repair(&home.journal());
    });
    end(&mut disk, ending);
    // The retried repair cannot fail for good on what an attempt left.
    disk.run(None, || {
        repair(&home.journal()).unwrap_or_else(|error| panic!("{context}: retry: {error}"));
    });
    let mut ledger = Ledger::default();
    node(&home, &mut disk, &mut ledger);
    disk.power_cut(false);
    // `repair --apply`, as the notice tells the operator, whenever it is pending.
    for _ in 0..2 {
        if examine(&home.journal()).unwrap().is_some() {
            disk.run(None, || {
                run_repair(&home.journal(), true, &mut String::new())
                    .unwrap_or_else(|error| panic!("{context}: --apply: {error}"));
            });
            disk.power_cut(false);
        }
    }
    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
    let records = home.records();
    assert_eq!(records[..prefix.len()], *prefix, "{context}");
    ledger.check(&home, &records);
    assert_nothing_destroyed(&home, &before, &context);
    // The store opens writable and takes commits.
    disk.run(None, || {
        assert!(life(&home, &mut ledger, &[(1, false)]), "{context}");
    });
}

/// The final review's matrix: every step of the repair with each kind of fault
/// and each ending, and, when the process survives the first fault, a second
/// fault at every later step.
#[test]
fn no_acknowledged_commit_and_no_copy_is_lost_at_any_step_or_pair_of_faults() {
    let mut runs = 0;
    let started = std::time::Instant::now();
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
            for fault in FAULTS {
                for ending in ENDINGS {
                    matrix_run(harm, &[(at, fault)], ending);
                    runs += 1;
                }
                if !matches!(fault, Fault::Fail | Fault::Tear) {
                    continue;
                }
                let length = {
                    let (home, _) = harmed(harm);
                    home.disk()
                        .run(Some((at, fault)), || {
                            let _ = repair(&home.journal());
                        })
                        .len()
                };
                for later in at + 1..length {
                    for second in FAULTS {
                        for ending in ENDINGS {
                            matrix_run(harm, &[(at, fault), (later, second)], ending);
                            runs += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!("repair matrix: {runs} runs in {:?}", started.elapsed());
    assert!(runs > 700, "{runs}");
}

/// A damaged length whose claim ends on the line feed of a later line must not
/// hide that line: a record of an unsupported version stops the repair.
#[test]
fn a_damaged_length_that_ends_on_a_later_line_feed_does_not_hide_a_version_problem() {
    let kept = mixed_prefix();
    let json = serde_json::to_vec(&record(3, None)).unwrap();
    for token in [&b"9"[..], b"10"] {
        let newer = line_with_version(token, false);
        let claimed = json.len() + newer.len();
        let mut tail =
            format!("1 {claimed:08x} {:08x} ", journal::checksum_of("1", &json)).into_bytes();
        tail.extend_from_slice(&json);
        tail.push(b'\n');
        tail.extend_from_slice(&newer);
        let home = Home::new();
        fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
        let before = contents(&home);
        let context = format!("version {}", String::from_utf8_lossy(token));

        let report = examine(&home.journal()).unwrap().unwrap();
        assert!(report.version_problem().is_some(), "{context}: {report}");
        assert!(
            assert_notice_and_run_repair_agree(&home, &context),
            "{context}"
        );
        let mut repaired = None;
        let trace = files::capture(|| repaired = Some(repair(&home.journal())));
        assert!(trace.is_empty(), "{context}: wrote {trace:?}");
        assert!(matches!(
            repaired.unwrap(),
            Err(Error::UnsupportedVersion { .. })
        ));
        assert_eq!(contents(&home), before, "{context}");
    }

    // A line inside the claim that verifies as a whole record ends the claim.
    let whole = journal::encode(&record(4, None)).unwrap();
    let claimed = json.len() + whole.len();
    let mut tail =
        format!("1 {claimed:08x} {:08x} ", journal::checksum_of("1", &json)).into_bytes();
    tail.extend_from_slice(&json);
    tail.push(b'\n');
    tail.extend_from_slice(&whole);
    let home = Home::new();
    fs::write(home.segment(1), [&kept[..], &tail[..]].concat()).unwrap();
    let report = examine(&home.journal()).unwrap().unwrap();
    assert_eq!(report.stranded, [4], "{report}");
}

/// N1 of the second final review: a second fault at each step after the first,
/// where the first was survived, never leaves a segment shorter than it was.
#[test]
fn a_second_fault_during_a_retried_repair_never_leaves_a_segment_cut() {
    let length = last_sync(Harm::BadChecksum).0 + 1;
    for first in [Fault::Fail, Fault::Tear] {
        for at in 5..length {
            for later in at + 1..length {
                for second in FAULTS {
                    matrix_run(
                        Harm::BadChecksum,
                        &[(at, first), (later, second)],
                        Ending::Restart,
                    );
                }
            }
        }
    }
}

/// N2: a failed store of `repair.pending`, then a failed clean-up, leaves a
/// repair that a retry finishes.
#[test]
fn a_failed_store_of_repair_pending_then_a_failed_clean_up_is_retried_to_the_end() {
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        for (first, second) in [(8, 10), (7, 9), (4, 6), (3, 5), (4, 8)] {
            for kinds in [
                (Fault::Fail, Fault::Fail),
                (Fault::Tear, Fault::Fail),
                (Fault::Fail, Fault::Tear),
            ] {
                for ending in ENDINGS {
                    matrix_run(harm, &[(first, kinds.0), (second, kinds.1)], ending);
                }
            }
        }
    }
}

/// N4: a repair that was finished later says what the journal holds, not where
/// the first attempt stopped.
#[test]
fn a_finished_pending_repair_reports_the_last_sequence_the_journal_holds() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let (last, _) = last_sync(Harm::BadChecksum);
    let mut disk = home.disk();
    // The removal of repair.pending is not durable, a node commits after it
    // (visible without it), and the power goes: the pending file returns.
    disk.run_faults(&[(last, Fault::Fail)], || {
        let _ = repair(&home.journal());
    });
    let mut ledger = Ledger::default();
    disk.run(None, || {
        assert!(life(&home, &mut ledger, &[(2, false), (1, false)]));
    });
    disk.power_cut(false);
    assert!(pending_exists(&home));
    let held = home.records().len() as u64;
    assert!(held > prefix.len() as u64);
    let mut out = String::new();
    disk.run(None, || {
        run_repair(&home.journal(), true, &mut out).unwrap();
    });
    assert!(
        out.contains(&format!(
            "the journal now holds records through sequence {held}"
        )),
        "{out}"
    );
    assert!(
        out.contains(&format!(
            "(those after sequence {} were kept)",
            prefix.len()
        )),
        "{out}"
    );
    assert!(
        !out.contains(&format!("through sequence {};", prefix.len())),
        "{out}"
    );
}

/// A repair whose last folder sync failed, a node that acknowledged commits
/// while no `repair.pending` was visible, and a power cut that brought
/// `repair.pending` back: the state a stale `repair.pending` is found in.
fn stale_pending(harm: Harm) -> (Home, Disk, Ledger, BTreeMap<String, Vec<u8>>, Vec<Record>) {
    let (home, prefix) = harmed(harm);
    let before = contents(&home);
    let (last, _) = last_sync(harm);
    let mut disk = home.disk();
    disk.run_faults(&[(last, Fault::Fail)], || {
        let _ = repair(&home.journal());
    });
    let mut ledger = Ledger::default();
    node(&home, &mut disk, &mut ledger);
    disk.power_cut(false);
    assert!(pending_exists(&home));
    (home, disk, ledger, before, prefix)
}

/// Issue #95: an `--apply` that finishes a stale `repair.pending` is faulted
/// at every step, with each kind of fault and each ending, then run again.
/// Nothing acknowledged is lost, no copy set aside is lost, the store opens
/// writable.
#[test]
fn an_apply_that_finishes_a_stale_repair_pending_loses_nothing_at_any_step() {
    let mut runs = 0;
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let steps = {
            let (home, mut disk, ..) = stale_pending(harm);
            disk.run(None, || {
                run_repair(&home.journal(), true, &mut String::new()).unwrap();
            })
            .len()
        };
        for at in 0..steps {
            for fault in FAULTS {
                for (ending, with_node) in ENDINGS
                    .into_iter()
                    .flat_map(|ending| [(ending, false), (ending, true)])
                {
                    runs += 1;
                    let context = format!(
                        "{harm:?}: apply step {at} {fault:?} {ending:?} node after retry {with_node}"
                    );
                    let (home, mut disk, mut ledger, before, prefix) = stale_pending(harm);
                    let held = home.records();
                    disk.run(Some((at, fault)), || {
                        let _ = run_repair(&home.journal(), true, &mut String::new());
                    });
                    end(&mut disk, ending);
                    if with_node {
                        // The step failed, a retry finishes, a node commits
                        // more, and the power goes.
                        disk.run(None, || {
                            let _ = run_repair(&home.journal(), true, &mut String::new());
                        });
                        node(&home, &mut disk, &mut ledger);
                        disk.power_cut(false);
                    }
                    // Again, and again after the power cut that may bring a
                    // removal that was not durable back.
                    for _ in 0..2 {
                        disk.run(None, || {
                            run_repair(&home.journal(), true, &mut String::new())
                                .unwrap_or_else(|error| panic!("{context}: again: {error}"));
                        });
                        disk.power_cut(false);
                    }
                    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
                    let records = home.records();
                    assert!(records.len() >= held.len(), "{context}: commits lost");
                    assert_eq!(records[..prefix.len()], *prefix, "{context}");
                    ledger.check(&home, &records);
                    assert_nothing_destroyed_after_commits(&home, &before, &context);
                    disk.run(None, || {
                        assert!(life(&home, &mut ledger, &[(1, false)]), "{context}");
                    });
                }
            }
        }
    }
    eprintln!("stale apply matrix: {runs} runs");
}

/// Issue #95: a file under the staging name that is not an earlier copy of the
/// verified prefix is not removed: it is set aside under a free name, and the
/// repair goes on.
#[test]
fn an_unknown_file_under_the_staging_name_is_set_aside_and_the_repair_finishes() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let before = contents(&home);
    let mut disk = home.disk();
    // Killed after repair.pending is stored, before the staging copy exists.
    disk.run_faults(&[(5, Fault::Kill)], || {
        let _ = repair(&home.journal());
    });
    assert!(pending_exists(&home));
    let foreign = b"not a copy of anything the store wrote\n".to_vec();
    disk.run(None, || {
        let mut file =
            files::AppendFile::create(&home.journal().join("00000001.tmcj.1.repair")).unwrap();
        file.append(&foreign).unwrap();
        file.sync().unwrap();
        files::sync_directory(&home.journal()).unwrap();
    });
    let mut repaired = None;
    disk.run(None, || {
        repaired = Some(repair(&home.journal()).unwrap().unwrap());
    });
    disk.power_cut(false);
    let repaired = repaired.unwrap();
    assert!(
        repaired
            .set_aside
            .iter()
            .any(|path| fs::read(path).is_ok_and(|bytes| bytes == foreign)),
        "{:?}",
        repaired.set_aside
    );
    assert_eq!(home.records(), prefix);
    assert!(examine(&home.journal()).unwrap().is_none());
    assert_nothing_destroyed(&home, &before, "foreign staging file");
    assert!(
        contents(&home).values().any(|bytes| *bytes == foreign),
        "the foreign file is gone"
    );
}

/// Issue #95, second item: what `examine` does not read is counted from the
/// file's length. Pinned one byte below, at and one byte above the cap.
#[test]
fn examine_counts_the_unread_rest_of_an_oversized_segment_from_its_length() {
    let cap = usize::try_from(journal::SEGMENT_BYTES).unwrap() + journal::MAX_LINE_BYTES;
    for (length, unread) in [(cap - 1, 0u64), (cap, 0), (cap + 1, 1), (cap + 1000, 1000)] {
        let home = Home::new();
        let lines = journal_of(&home, 1);
        let mut bytes = lines[0].clone();
        bytes.resize(length, b'x');
        fs::write(home.segment(1), &bytes).unwrap();
        let report = examine(&home.journal()).unwrap().unwrap();
        let rest = report.unreadable.iter().find_map(|item| match item {
            Unreadable::Record { offset, length, .. } if *offset == cap as u64 => Some(*length),
            _ => None,
        });
        assert_eq!(rest.unwrap_or(0), unread, "length {length}: {report}");
    }
}

const FOREIGN: &[u8] = b"foreign staging content\n";

/// A repair killed after `repair.pending` is stored, and a file that is not a
/// copy of anything the store wrote under the staging name.
fn foreign_staging() -> (Home, Disk, Vec<Record>, BTreeMap<String, Vec<u8>>) {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let before = contents(&home);
    let mut disk = home.disk();
    disk.run_faults(&[(5, Fault::Kill)], || {
        let _ = repair(&home.journal());
    });
    disk.run(None, || {
        let mut file =
            files::AppendFile::create(&home.journal().join("00000001.tmcj.1.repair")).unwrap();
        file.append(FOREIGN).unwrap();
        file.sync().unwrap();
        files::sync_directory(&home.journal()).unwrap();
    });
    (home, disk, prefix, before)
}

fn holds_foreign(home: &Home) -> bool {
    contents(home).values().any(|bytes| bytes == FOREIGN)
}

fn reports_foreign(set_aside: &[PathBuf]) -> bool {
    set_aside
        .iter()
        .any(|path| fs::read(path).is_ok_and(|bytes| bytes == FOREIGN))
}

/// GPT P1 and GLM 1 of the first review of #96, and GPT P1b and GLM 3 of the
/// second: the file set aside from under the staging name survives a failed
/// step, a second fault in the retry, every ending, a node and a power cut, and
/// is reported by the attempt that finishes the repair.
fn set_aside_matrix(whole: bool) {
    let firsts: &[Fault] = if whole {
        &[Fault::Fail, Fault::Kill]
    } else {
        &[Fault::Fail]
    };
    let endings: &[Ending] = if whole {
        &ENDINGS
    } else {
        &[Ending::Restart, Ending::ReorderedPowerCut]
    };
    let seconds: &[Fault] = if whole {
        &[Fault::Tear, Fault::Kill]
    } else {
        &[Fault::Kill]
    };
    let steps = {
        let (home, mut disk, ..) = foreign_staging();
        disk.run(None, || {
            repair(&home.journal()).unwrap();
        })
        .len()
    };
    for at in 0..steps {
        for &fault in firsts {
            for &ending in endings {
                let retry = {
                    let (home, mut disk, ..) = foreign_staging();
                    disk.run(Some((at, fault)), || {
                        let _ = repair(&home.journal());
                    });
                    end(&mut disk, ending);
                    disk.run(None, || {
                        let _ = repair(&home.journal());
                    })
                    .len()
                };
                for later in 0..retry {
                    for &second in seconds {
                        foreign_staging_run((at, fault), ending, (later, second));
                    }
                }
            }
        }
    }
}

#[test]
fn a_set_aside_staging_file_survives_every_fault_a_retry_a_node_and_a_power_cut() {
    set_aside_matrix(false);
}

#[test]
#[ignore = "the whole set-aside matrix, about a minute and a half; run by the author and the final review; #97"]
fn a_set_aside_staging_file_survives_every_fault_a_retry_a_node_and_a_power_cut_whole() {
    set_aside_matrix(true);
}

fn foreign_staging_run(first: (usize, Fault), ending: Ending, second: (usize, Fault)) {
    let context = format!("foreign staging: {first:?} {ending:?} then {second:?}");
    let (home, mut disk, prefix, before) = foreign_staging();
    disk.run(Some(first), || {
        let _ = repair(&home.journal());
    });
    end(&mut disk, ending);
    disk.run(Some(second), || {
        let _ = repair(&home.journal());
    });
    let mut finished = None;
    disk.run(None, || finished = repair(&home.journal()).unwrap());
    if let Some(finished) = &finished {
        assert!(
            reports_foreign(&finished.set_aside),
            "{context}: not reported"
        );
    }
    let mut ledger = Ledger::default();
    node(&home, &mut disk, &mut ledger);
    disk.power_cut(false);
    for _ in 0..2 {
        let mut again = None;
        disk.run(None, || again = repair(&home.journal()).unwrap());
        if let Some(again) = again {
            assert!(reports_foreign(&again.set_aside), "{context}: not reported");
        }
        disk.power_cut(false);
    }
    assert!(holds_foreign(&home), "{context}: the foreign file is gone");
    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
    let records = home.records();
    assert_eq!(records[..prefix.len()], *prefix, "{context}");
    ledger.check(&home, &records);
    assert_nothing_destroyed_after_commits(&home, &before, &context);
}

/// Flips a byte at the end of segment 1 on a fresh disk and runs `--apply`
/// once: whatever an earlier repair left must not make this one report success
/// while the journal is still damaged.
fn a_later_harm_is_repaired(home: &Home, context: &str) {
    // The store opens writable and commits, then a new harm comes.
    home.disk().run(None, || {
        assert!(
            life(home, &mut Ledger::default(), &[(1, false)]),
            "{context}"
        );
    });
    let path = home.segment(1);
    let mut content = fs::read(&path).unwrap();
    let at = content.len() - 3;
    content[at] ^= 1;
    fs::write(&path, content).unwrap();
    let mut disk = home.disk();
    assert!(examine(&home.journal()).unwrap().is_some(), "{context}");
    disk.run(None, || {
        run_repair(&home.journal(), true, &mut String::new())
            .unwrap_or_else(|error| panic!("{context}: later harm: {error}"));
    });
    disk.power_cut(false);
    assert!(
        examine(&home.journal()).unwrap().is_none(),
        "{context}: a repair reported success and the journal is damaged"
    );
}

/// GLM 2 (a), (b), (c): `repair.pending`'s folder sync fails, a retry is
/// faulted at every step, a third attempt at every step again, then a power
/// cut. The verified prefix is never lost, `--apply` finishes, and a later
/// harm is repaired too.
#[test]
fn an_unsynced_repair_pending_is_renewed_before_anything_depends_on_it() {
    unsynced_pending(&[Fault::Fail, Fault::Kill], &[Fault::Tear, Fault::Kill]);
}

fn unsynced_pending(seconds: &[Fault], thirds: &[Fault]) {
    let first_sync = last_sync(Harm::BadChecksum).1;
    // The steps of a retry from the state the first fault leaves.
    let steps = |seed: &[(usize, Fault)]| {
        let (home, _) = harmed(Harm::BadChecksum);
        let mut disk = home.disk();
        disk.run_faults(seed, || {
            let _ = repair(&home.journal());
        });
        disk.run(None, || {
            let _ = repair(&home.journal());
        })
        .len()
    };
    let first = [(first_sync, Fault::Fail)];
    let second_steps = steps(&first);
    for second_at in 0..second_steps {
        for &second in seconds {
            let seed = {
                let (home, _) = harmed(Harm::BadChecksum);
                let mut disk = home.disk();
                disk.run_faults(&first, || {
                    let _ = repair(&home.journal());
                });
                disk.run(Some((second_at, second)), || {
                    let _ = repair(&home.journal());
                })
                .len()
            };
            for third_at in 0..seed {
                for &third in thirds {
                    let context = format!(
                        "pending sync failed, then step {second_at} {second:?}, then step {third_at} {third:?}"
                    );
                    let (home, prefix) = harmed(Harm::BadChecksum);
                    let before = contents(&home);
                    let mut disk = home.disk();
                    disk.run_faults(&first, || {
                        let _ = repair(&home.journal());
                    });
                    disk.run(Some((second_at, second)), || {
                        let _ = repair(&home.journal());
                    });
                    disk.run(Some((third_at, third)), || {
                        let _ = repair(&home.journal());
                    });
                    disk.power_cut(false);
                    for _ in 0..3 {
                        if examine(&home.journal()).unwrap().is_some() {
                            disk.run(None, || {
                                run_repair(&home.journal(), true, &mut String::new())
                                    .unwrap_or_else(|error| panic!("{context}: {error}"));
                            });
                            disk.power_cut(false);
                        }
                    }
                    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
                    assert_eq!(home.records(), prefix, "{context}: the verified prefix");
                    assert_nothing_destroyed(&home, &before, &context);
                    a_later_harm_is_repaired(&home, &context);
                }
            }
        }
    }
}

/// GLM 3: a placement rename whose folder sync failed leaves no orphan
/// `*.repair` beside `*.damaged` for good, and a repair of a healthy journal
/// does no I/O once that is cleaned up.
#[test]
fn a_forgotten_placement_rename_leaves_no_orphan_staging_name() {
    let (home, _) = harmed(Harm::BadChecksum);
    let trace = home.disk().run(None, || {
        repair(&home.journal()).unwrap();
    });
    let placed = trace
        .iter()
        .rposition(|(op, path)| {
            *op == Operation::Rename && path.to_string_lossy().ends_with(".1.repair")
        })
        .unwrap();
    assert_eq!(trace[placed + 1].0, Operation::SyncDirectory);

    let (home, _) = harmed(Harm::BadChecksum);
    let mut disk = home.disk();
    disk.run_faults(&[(placed + 1, Fault::Fail)], || {
        let _ = repair(&home.journal());
    });
    disk.run(None, || {
        repair(&home.journal()).unwrap().unwrap();
    });
    let mut ledger = Ledger::default();
    node(&home, &mut disk, &mut ledger);
    disk.power_cut(false);
    disk.run(None, || {
        let _ = repair(&home.journal()).unwrap();
    });
    disk.power_cut(false);
    let orphans = contents(&home)
        .keys()
        .filter(|name| name.ends_with(".repair"))
        .count();
    assert_eq!(orphans, 0, "an orphan staging name is left");
    let mut result = None;
    let trace = files::capture(|| result = Some(repair(&home.journal())));
    assert!(result.unwrap().unwrap().is_none());
    assert!(trace.is_empty(), "a healthy journal did I/O: {trace:?}");
    ledger.check(&home, &home.records());
}

/// The second round's GLM 2c input, as its reviewer wrote it, with the
/// assertion directly after the first fault-free repair and power cut.
#[test]
fn a_leftover_moving_name_does_not_hide_a_later_harm() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let (_, stored) = last_sync(Harm::BadChecksum);
    let mut disk = home.disk();
    disk.run(Some((stored, Fault::Fail)), || {
        assert!(repair(&home.journal()).is_err());
    });
    let probe = |faults: &[(usize, Fault)]| {
        let (h2, _) = harmed(Harm::BadChecksum);
        let mut d2 = h2.disk();
        let mut last = Vec::new();
        for (i, fault) in faults.iter().enumerate() {
            let t = d2.run(Some(*fault), || {
                let _ = repair(&h2.journal());
            });
            if i + 1 == faults.len() {
                last = t;
            }
        }
        let _ = last;
        d2.run(None, || {
            repair(&h2.journal()).unwrap();
        })
    };
    let t2 = probe(&[(stored, Fault::Fail)]);
    let position = |t: &[(Operation, PathBuf)], op: Operation, name: &str| {
        t.iter()
            .position(|(o, path)| *o == op && path.file_name().unwrap() == name)
    };
    let move_seg2 = position(&t2, Operation::Rename, "00000002.tmcj").unwrap();
    disk.run(Some((move_seg2, Fault::Kill)), || {
        assert!(repair(&home.journal()).is_err());
    });
    let t3 = probe(&[(stored, Fault::Fail), (move_seg2, Fault::Kill)]);
    // A torn third attempt at every one of its steps.
    for at in 0..t3.len() {
        let (home, prefix) = harmed(Harm::BadChecksum);
        let mut disk = home.disk();
        disk.run(Some((stored, Fault::Fail)), || {
            let _ = repair(&home.journal());
        });
        disk.run(Some((move_seg2, Fault::Kill)), || {
            let _ = repair(&home.journal());
        });
        disk.run(Some((at, Fault::Tear)), || {
            let _ = repair(&home.journal());
        });
        disk.power_cut(false);
        disk.run(None, || {
            run_repair(&home.journal(), true, &mut String::new())
                .unwrap_or_else(|error| panic!("step {at}: {error}"));
        });
        disk.power_cut(false);
        assert!(
            examine(&home.journal()).unwrap().is_none(),
            "step {at}: not repaired by the first fault-free apply"
        );
        assert_eq!(home.records(), prefix, "step {at}");
        a_later_harm_is_repaired(&home, &format!("step {at}"));
    }
    let _ = (prefix, disk);
}

fn find(trace: &[(Operation, PathBuf)], op: Operation, suffix: &str) -> usize {
    trace
        .iter()
        .position(|(o, path)| *o == op && path.to_string_lossy().ends_with(suffix))
        .unwrap()
}

/// One step of a history: an attempt with a fault at the first operation of a
/// kind on a file whose name ends in `suffix`, and how it ends.
struct Step {
    operation: Operation,
    suffix: &'static str,
    fault: Fault,
    cut: Option<Cut>,
}

/// Runs a history on a fresh harmed home. The index of each step's fault is
/// found by running the same history so far on a scratch home and one more
/// attempt without a fault there.
fn history(steps: &[Step]) -> (Home, Disk, Vec<Record>, BTreeMap<String, Vec<u8>>) {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let before = contents(&home);
    let mut disk = home.disk();
    for (k, step) in steps.iter().enumerate() {
        let probe = {
            let (scratch, mut scratch_disk, ..) = history(&steps[..k]);
            scratch_disk.run(None, || {
                let _ = repair(&scratch.journal());
            })
        };
        let at = find(&probe, step.operation, step.suffix);
        disk.run(Some((at, step.fault)), || {
            let _ = repair(&home.journal());
        });
        if let Some(cut) = step.cut {
            disk.cut(cut);
        }
    }
    (home, disk, prefix, before)
}

/// GLM 1 (second round): repair's own torn staging write, with the reordering
/// the simulated disk models, is not a foreign file, and no sequence of such
/// writes stops `--apply` for good.
#[test]
fn a_reordered_torn_staging_write_never_stops_repair() {
    let step = |operation, fault, cut| Step {
        operation,
        suffix: ".1.repair",
        fault,
        cut,
    };
    let steps = [
        step(Operation::Append, Fault::Fail, None),
        step(Operation::SyncFile, Fault::Kill, Some(Cut::Reordered)),
        step(Operation::Append, Fault::Fail, None),
        step(Operation::SyncFile, Fault::Kill, Some(Cut::Reordered)),
    ];
    let (home, mut disk, prefix, before) = history(&steps);
    for _ in 0..2 {
        apply(&home, &mut disk).unwrap_or_else(|error| panic!("{error}"));
        disk.power_cut(false);
    }
    assert!(examine(&home.journal()).unwrap().is_none());
    assert_eq!(home.records(), prefix);
    assert_nothing_destroyed(&home, &before, "reordered staging");
}

/// K4, the middle case: the segment itself under its staging name (a placement
/// that was not durable and was then written to) is never set aside or
/// rebuilt: it is placed.
#[test]
fn the_segment_itself_under_its_staging_name_is_placed_and_never_set_aside() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let (last, _) = last_sync(Harm::BadChecksum);
    let mut disk = home.disk();
    disk.run(Some((last - 1, Fault::Kill)), || {
        let _ = repair(&home.journal());
    });
    assert!(pending_exists(&home));
    let damaged = fs::read(home.journal().join("00000001.tmcj.1.damaged")).unwrap();
    let mut repaired_record = damaged[prefix_len(&prefix)..].to_vec();
    let flip = repaired_record.len() - 3;
    repaired_record[flip] ^= 1;
    let mut staged = fs::read(home.segment(1)).unwrap();
    staged.extend_from_slice(&repaired_record);
    fs::remove_file(home.segment(1)).unwrap();
    fs::write(home.journal().join("00000001.tmcj.1.repair"), &staged).unwrap();
    let mut disk = home.disk();
    let mut finished = None;
    disk.run(None, || finished = repair(&home.journal()).unwrap());
    disk.power_cut(false);
    let finished = finished.unwrap();
    assert!(
        finished
            .set_aside
            .iter()
            .all(|path| !path.to_string_lossy().ends_with(".unknown"))
    );
    assert_eq!(fs::read(home.segment(1)).unwrap(), staged);
    assert!(!home.journal().join("00000001.tmcj.1.repair").exists());
    assert!(examine(&home.journal()).unwrap().is_none());
}

fn prefix_len(prefix: &[Record]) -> usize {
    prefix
        .iter()
        .map(|record| journal::encode(record).unwrap().len())
        .sum()
}

fn names(home: &Home) -> Vec<String> {
    contents(home).into_keys().collect()
}

/// K2: a base name and its `.moving` are never both present, unless a foreign
/// file was put there.
fn assert_no_both_present(home: &Home, context: &str) {
    let names = names(home);
    for name in &names {
        if let Some(base) = name.strip_suffix(".moving") {
            assert!(
                !names.iter().any(|other| other == base),
                "{context}: {base} and {name} are both present"
            );
        }
    }
}

/// A file under a name reserved for repair, put there before repair starts.
type Foreign = (&'static str, &'static [u8]);

const FOREIGN_FILES: [Foreign; 5] = [
    ("00000001.tmcj.1.repair", b"foreign one\n"),
    ("00000001.tmcj.moving", b"foreign two\n"),
    ("00000001.tmcj.1.damaged", b"foreign three\n"),
    ("00000001.tmcj.1.unknown", b"foreign four\n"),
    ("repair.pending", b"foreign five\n"),
];

fn k1_start(foreign: Option<Foreign>) -> (Home, Disk, Vec<Record>, BTreeMap<String, Vec<u8>>) {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let before = contents(&home);
    let mut disk = home.disk();
    if let Some((name, bytes)) = foreign {
        disk.run(None, || {
            let mut file = files::AppendFile::create(&home.journal().join(name)).unwrap();
            file.append(bytes).unwrap();
            file.sync().unwrap();
            files::sync_directory(&home.journal()).unwrap();
        });
    }
    (home, disk, prefix, before)
}

fn apply(home: &Home, disk: &mut Disk) -> Result<Option<crate::Repaired>, Error> {
    let mut result = None;
    disk.run(None, || {
        result = Some(run_repair(&home.journal(), true, &mut String::new()));
    });
    result.unwrap()
}

/// One run of the K1 matrix: a fault in an attempt, how it ends, a second
/// fault in the retry, then a fault-free `--apply`, a node that acknowledges
/// commits, a power cut and `--apply` again.
fn k1_run(
    foreign: Option<Foreign>,
    first: (usize, Fault),
    ending: Ending,
    second: Option<(usize, Fault)>,
) {
    let context = format!("foreign {foreign:?}: {first:?} {ending:?} then {second:?}");
    let (home, mut disk, prefix, before) = k1_start(foreign);
    disk.run(Some(first), || {
        let _ = repair(&home.journal());
    });
    end(&mut disk, ending);
    if foreign.is_none() {
        assert_no_both_present(&home, &context);
    }
    if let Some(second) = second {
        disk.run(Some(second), || {
            let _ = repair(&home.journal());
        });
        if foreign.is_none() {
            assert_no_both_present(&home, &context);
        }
    }
    let finished = apply(&home, &mut disk);
    match (&finished, foreign) {
        (Err(error), None) => panic!("{context}: a fault-free repair failed: {error}"),
        (Err(error), Some((name, _))) => {
            assert!(error.to_string().contains(name), "{context}: {error}");
        }
        (Ok(Some(report)), _) => {
            assert!(
                examine(&home.journal()).unwrap().is_none(),
                "{context}: reported a repair while the journal shows harm"
            );
            // Whoever finishes reports every set-aside file.
            for name in names(&home) {
                if name.ends_with(".unknown") && report.report.is_some() {
                    assert!(
                        report
                            .set_aside
                            .iter()
                            .any(|path| file_name_of(path) == name),
                        "{context}: {name} is not reported"
                    );
                }
            }
        }
        (Ok(None), _) => {}
    }
    let mut ledger = Ledger::default();
    node(&home, &mut disk, &mut ledger);
    disk.power_cut(false);
    let again = apply(&home, &mut disk);
    if foreign.is_none() {
        again.unwrap_or_else(|error| panic!("{context}: second apply: {error}"));
        disk.power_cut(false);
        let again = apply(&home, &mut disk);
        again.unwrap_or_else(|error| panic!("{context}: third apply: {error}"));
        disk.power_cut(false);
        assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
        let records = home.records();
        assert_eq!(records[..prefix.len()], *prefix, "{context}");
        ledger.check(&home, &records);
        assert_nothing_destroyed_after_commits(&home, &before, &context);
        let mut result = None;
        let trace = files::capture(|| result = Some(repair(&home.journal())));
        assert!(result.unwrap().unwrap().is_none(), "{context}");
        assert!(trace.is_empty(), "{context}: a healthy journal did I/O");
    } else if let Some((name, bytes)) = foreign {
        let _ = again;
        let after = contents(&home);
        assert!(
            after.values().any(|found| found == bytes),
            "{context}: the foreign bytes of {name} are gone"
        );
        let records = home.records();
        ledger.check(&home, &records);
    }
}

fn file_name_of(path: &std::path::Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// The steps of one fault-free attempt, and of a retry after a first fault.
fn k1_steps(foreign: Option<Foreign>, first: Option<(usize, Fault)>, ending: Ending) -> usize {
    let (home, mut disk, ..) = k1_start(foreign);
    if let Some(first) = first {
        disk.run(Some(first), || {
            let _ = repair(&home.journal());
        });
        end(&mut disk, ending);
    }
    disk.run(None, || {
        let _ = repair(&home.journal());
    })
    .len()
}

/// K1 without a foreign file: every step of an attempt with each fault and each
/// ending; a second fault at every step of the retry. The default run is a
/// fixed sample (a failed first step, a killed retry); the whole matrix is the
/// ignored test below. Counted and timed.
fn k1_matrix(whole: bool) {
    let started = std::time::Instant::now();
    let mut runs = 0;
    let steps = k1_steps(None, None, Ending::Restart);
    let firsts: &[Fault] = if whole {
        &[Fault::Fail, Fault::Tear]
    } else {
        &[Fault::Fail]
    };
    let seconds: &[Fault] = if whole {
        &[Fault::Fail, Fault::Tear, Fault::Kill]
    } else {
        &[Fault::Kill]
    };
    for at in 0..steps {
        for fault in FAULTS {
            for ending in ENDINGS {
                k1_run(None, (at, fault), ending, None);
                runs += 1;
            }
            if firsts.contains(&fault) {
                let retry = k1_steps(None, Some((at, fault)), Ending::Restart);
                for later in 0..retry {
                    for &second in seconds {
                        k1_run(None, (at, fault), Ending::Restart, Some((later, second)));
                        runs += 1;
                    }
                }
            }
        }
    }
    eprintln!(
        "K1 matrix (whole: {whole}): {runs} runs in {:?}",
        started.elapsed()
    );
}

#[test]
fn faults_alone_never_stop_lose_or_misreport_a_repair() {
    k1_matrix(false);
}

#[test]
#[ignore = "the whole K1 matrix, about a minute; run by the author and the final review; #97"]
fn faults_alone_never_stop_lose_or_misreport_a_repair_whole() {
    k1_matrix(true);
}

/// K1 with one foreign file under each reserved name in turn: repair succeeds
/// or stops naming the file; the foreign bytes are intact; no false report.
fn foreign_matrix(whole: bool) {
    let started = std::time::Instant::now();
    let mut runs = 0;
    let endings: &[Ending] = if whole {
        &[Ending::Restart, Ending::PowerCut, Ending::ReorderedPowerCut]
    } else {
        &[Ending::Restart, Ending::ReorderedPowerCut]
    };
    let seconds: &[Fault] = if whole {
        &[Fault::Tear, Fault::Kill]
    } else {
        &[Fault::Kill]
    };
    for foreign in FOREIGN_FILES {
        let steps = k1_steps(Some(foreign), None, Ending::Restart);
        for at in 0..steps {
            for fault in FAULTS {
                for &ending in endings {
                    k1_run(Some(foreign), (at, fault), ending, None);
                    runs += 1;
                }
                if fault == Fault::Fail {
                    let retry = k1_steps(Some(foreign), Some((at, fault)), Ending::Restart);
                    for later in 0..retry {
                        for &second in seconds {
                            k1_run(
                                Some(foreign),
                                (at, fault),
                                Ending::Restart,
                                Some((later, second)),
                            );
                            runs += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "foreign matrix (whole: {whole}): {runs} runs in {:?}",
        started.elapsed()
    );
}

#[test]
fn a_foreign_file_under_a_reserved_name_is_never_destroyed_or_reported_as_a_repair() {
    foreign_matrix(false);
}

#[test]
#[ignore = "the whole foreign-file matrix, about half a minute; run by the author and the final review; #97"]
fn a_foreign_file_under_a_reserved_name_is_never_destroyed_or_reported_as_a_repair_whole() {
    foreign_matrix(true);
}

/// GPT P1a (second round): a file already at `<segment>.moving` while a stale
/// plan's renewal of the live segment is interrupted. Repair stops naming both
/// files, renames nothing, and no acknowledged commit is lost.
#[test]
fn a_file_at_the_moving_name_of_the_live_segment_stops_repair_naming_both() {
    let (home, mut disk, _ledger, _before, _prefix) = stale_pending(Harm::BadChecksum);
    disk.run(None, || {
        let mut file =
            files::AppendFile::create(&home.journal().join("00000001.tmcj.moving")).unwrap();
        file.append(b"unrelated file\n").unwrap();
        file.sync().unwrap();
        files::sync_directory(&home.journal()).unwrap();
    });
    let held = contents(&home);
    for _ in 0..2 {
        let trace = files::capture(|| {
            let error = repair(&home.journal()).unwrap_err().to_string();
            assert!(error.contains("00000001.tmcj"), "{error}");
            assert!(error.contains("00000001.tmcj.moving"), "{error}");
        });
        assert!(
            trace
                .iter()
                .all(|(op, _)| !matches!(op, Operation::Rename | Operation::Remove)),
            "{trace:?}"
        );
    }
    assert_eq!(contents(&home), held);
}

/// A stale `repair.pending` (see [`stale_pending`]) whose node is itself
/// faulted at a step of its own and then cut: the node's torn write sits in the
/// segment beside the plan that was carried out.
fn stale_pending_with_a_faulted_node(
    harm: Harm,
    node_fault: (usize, Fault),
    cut: Cut,
) -> (Home, Disk, Ledger, BTreeMap<String, Vec<u8>>, Vec<Record>) {
    let (home, prefix) = harmed(harm);
    let before = contents(&home);
    let (last, _) = last_sync(harm);
    let mut disk = home.disk();
    disk.run_faults(&[(last, Fault::Fail)], || {
        let _ = repair(&home.journal());
    });
    let mut ledger = Ledger::default();
    if !pending_exists(&home) {
        disk.run(Some(node_fault), || {
            let _ = life(&home, &mut ledger, &[(2, false), (1, false)]);
        });
    }
    disk.cut(cut);
    (home, disk, ledger, before, prefix)
}

fn node_steps(harm: Harm) -> usize {
    let (home, prefix) = harmed(harm);
    let _ = prefix;
    let (last, _) = last_sync(harm);
    let mut disk = home.disk();
    disk.run_faults(&[(last, Fault::Fail)], || {
        let _ = repair(&home.journal());
    });
    disk.run(None, || {
        let _ = life(&home, &mut Ledger::default(), &[(2, false), (1, false)]);
    })
    .len()
}

fn stale_node_run(harm: Harm, node_fault: (usize, Fault), cut: Cut) {
    let context = format!("{harm:?}: node {node_fault:?} then {cut:?}");
    let (home, mut disk, mut ledger, before, prefix) =
        stale_pending_with_a_faulted_node(harm, node_fault, cut);
    // Every `--apply` succeeds, however the node's write was torn.
    for round in 0..2 {
        if examine(&home.journal()).unwrap().is_none() && !pending_exists(&home) {
            break;
        }
        let reported = apply(&home, &mut disk)
            .unwrap_or_else(|error| panic!("{context}: apply {round}: {error}"));
        if reported.is_some() {
            assert!(
                examine(&home.journal()).unwrap().is_none(),
                "{context}: apply {round} reported a repair while the journal shows harm"
            );
        }
        disk.power_cut(false);
    }
    assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
    assert!(!pending_exists(&home), "{context}");
    // The store opens writable (a torn tail is cut there) and takes commits.
    disk.run(None, || {
        assert!(life(&home, &mut ledger, &[(1, false)]), "{context}");
    });
    let records = home.records();
    assert_eq!(records[..prefix.len()], *prefix, "{context}");
    ledger.check(&home, &records);
    assert_nothing_destroyed_after_commits(&home, &before, &context);
}

fn stale_node_matrix(whole: bool) {
    let started = std::time::Instant::now();
    let mut runs = 0;
    for harm in [Harm::BadChecksum, Harm::MissingSegment] {
        let steps = node_steps(harm);
        let faults: &[Fault] = if whole {
            &FAULTS
        } else {
            &[Fault::Kill, Fault::Crash]
        };
        let cuts: &[Cut] = if whole {
            &[Cut::Clean, Cut::Prefix, Cut::Reordered]
        } else {
            &[Cut::Reordered]
        };
        for at in 0..steps {
            for &fault in faults {
                for &cut in cuts {
                    stale_node_run(harm, (at, fault), cut);
                    runs += 1;
                }
            }
        }
    }
    eprintln!(
        "stale node matrix (whole: {whole}): {runs} runs in {:?}",
        started.elapsed()
    );
}

/// K10, F1 of the final review: a stale `repair.pending` and a node whose own
/// write is torn (zeros from byte 155) must not stop `--apply` for good.
#[test]
fn a_stale_repair_pending_and_a_torn_node_write_is_repaired_afresh() {
    stale_node_run(Harm::BadChecksum, (4, Fault::Kill), Cut::Reordered);
    stale_node_run(Harm::BadChecksum, (3, Fault::Crash), Cut::Reordered);
}

#[test]
fn a_node_faulted_at_each_step_after_a_stale_repair_pending_leaves_a_repairable_store() {
    stale_node_matrix(true);
}

/// K10, N3: the segment itself under its staging name, with extra bytes that do
/// not verify, is repaired, not refused: the bytes that do not verify are set
/// aside and none is lost.
#[test]
fn the_segment_under_its_staging_name_with_bytes_that_do_not_verify_is_repaired() {
    let (home, prefix) = harmed(Harm::BadChecksum);
    let (last, _) = last_sync(Harm::BadChecksum);
    let mut disk = home.disk();
    disk.run(Some((last - 1, Fault::Kill)), || {
        let _ = repair(&home.journal());
    });
    assert!(pending_exists(&home));
    let damaged = fs::read(home.journal().join("00000001.tmcj.1.damaged")).unwrap();
    let mut staged = fs::read(home.segment(1)).unwrap();
    staged.extend_from_slice(&damaged[prefix_len(&prefix)..]);
    fs::remove_file(home.segment(1)).unwrap();
    fs::write(home.journal().join("00000001.tmcj.1.repair"), &staged).unwrap();
    let mut disk = home.disk();
    let finished = apply(&home, &mut disk).unwrap().unwrap();
    disk.power_cut(false);
    assert!(finished.report.is_some());
    assert!(examine(&home.journal()).unwrap().is_none());
    assert_eq!(home.records(), prefix);
    assert!(
        contents(&home).values().any(|bytes| *bytes == staged),
        "the staged bytes are gone"
    );
}

/// K11, G1 of the second final review: a stale plan, and a node that rolled to a
/// new segment whose creation was torn (zeros from byte 0) by a crash and a
/// reordered cut. The first `--apply` repairs the harm found now, reports it,
/// and leaves a journal that shows no harm and a node that starts writable.
#[test]
fn a_stale_plan_beside_harm_in_another_segment_is_repaired_afresh_and_reported() {
    for (harm, crash_at) in [(Harm::BadChecksum, 7), (Harm::MissingSegment, 6)] {
        let context = format!("{harm:?}: node crashed at op {crash_at}");
        let (home, mut disk, mut ledger, before, prefix) =
            stale_pending_with_a_faulted_node(harm, (crash_at, Fault::Crash), Cut::Reordered);
        assert!(pending_exists(&home), "{context}");
        let report = examine(&home.journal()).unwrap().unwrap();
        assert!(report.damage.segment >= 1, "{context}");
        let repaired = apply(&home, &mut disk)
            .unwrap_or_else(|error| panic!("{context}: {error}"))
            .unwrap_or_else(|| panic!("{context}: nothing reported"));
        assert!(
            examine(&home.journal()).unwrap().is_none(),
            "{context}: reported a repair while the journal shows harm: {repaired}"
        );
        disk.power_cut(false);
        assert!(examine(&home.journal()).unwrap().is_none(), "{context}");
        disk.run(None, || {
            assert!(life(&home, &mut ledger, &[(1, false)]), "{context}");
        });
        let records = home.records();
        assert_eq!(records[..prefix.len()], *prefix, "{context}");
        ledger.check(&home, &records);
        assert_nothing_destroyed_after_commits(&home, &before, &context);
    }
}
