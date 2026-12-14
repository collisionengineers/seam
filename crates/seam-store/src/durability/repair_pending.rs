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
                for ending in ENDINGS {
                    runs += 1;
                    let context = format!("{harm:?}: apply step {at} {fault:?} {ending:?}");
                    let (home, mut disk, mut ledger, before, prefix) = stale_pending(harm);
                    let held = home.records();
                    disk.run(Some((at, fault)), || {
                        let _ = run_repair(&home.journal(), true, &mut String::new());
                    });
                    end(&mut disk, ending);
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
/// file's length.
#[test]
fn examine_counts_the_unread_rest_of_an_oversized_segment_from_its_length() {
    let home = Home::new();
    let lines = journal_of(&home, 1);
    let cap = journal::SEGMENT_BYTES + journal::MAX_LINE_BYTES as u64;
    let mut bytes = lines[0].clone();
    bytes.resize(usize::try_from(cap).unwrap() + 1000, b'x');
    fs::write(home.segment(1), &bytes).unwrap();
    let report = examine(&home.journal()).unwrap().unwrap();
    assert!(
        report.unreadable.iter().any(|item| matches!(
            item,
            Unreadable::Record { length, .. } if *length == 1000
        )),
        "{report}"
    );
}
