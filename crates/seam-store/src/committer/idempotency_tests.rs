use std::{
    env,
    pin::pin,
    process::{self, Command},
    sync::Barrier,
    task::{Context, Waker},
    thread,
};

use seam_proto::ErrorCode;
use serde_json::{Value, json};
use tempfile::tempdir;

use super::{
    tests::{proposal, ready},
    *,
};
use crate::{KEY_RETENTION, KeyedCall};

fn keyed(expected: u64, fingerprint: &str, result: Value) -> Proposal {
    let mut proposal = proposal("task", expected, 1);
    proposal.call = Some(KeyedCall {
        scope: CallKey {
            key: "request-1".to_owned(),
            principal: "alice".to_owned(),
            method: "task/claim".to_owned(),
        },
        fingerprint: fingerprint.to_owned(),
        result,
    });
    proposal
}

fn fill_batch(proposer: &Proposer, used: usize) {
    for _ in used..BATCH_LIMIT {
        let mut invalid = proposal("filler", 0, 0);
        invalid.events.clear();
        drop(proposer.submit(invalid));
    }
}

fn run_at(
    committer: Committer,
    ticks: impl IntoIterator<Item = u64>,
    publish: impl FnMut(&Record),
) {
    let Committer {
        mut journal,
        state,
        inbox,
    } = committer;
    let mut ticks = ticks.into_iter();
    run_batches(
        state,
        inbox,
        || ticks.next(),
        |records| journal.append_and_sync(records.iter().map(|entry| entry.line.as_slice())),
        publish,
    )
    .unwrap();
}

#[test]
fn empty_keyed_identity_is_rejected_and_journal_reopens() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let empty_fields: [fn(&mut KeyedCall); 4] = [
        |call| call.scope.key.clear(),
        |call| call.scope.principal.clear(),
        |call| call.scope.method.clear(),
        |call| call.fingerprint.clear(),
    ];
    let rejected = empty_fields.map(|clear| {
        let mut proposal = keyed(0, "fingerprint", json!(1));
        clear(proposal.call.as_mut().unwrap());
        proposer.submit(proposal)
    });
    drop(proposer);
    committer
        .run(|_| panic!("published a call with an empty identity field"))
        .unwrap();
    for reply in rejected {
        assert!(matches!(
            ready(reply),
            Err(Error::InvalidProposal(
                "keyed call identity must be nonempty"
            ))
        ));
    }
    let (reopened, _) = Committer::open(directory.path(), 2).unwrap();
    assert_eq!(reopened.state.seq, 0);
}

#[test]
fn rejected_keyed_call_does_not_reserve_the_key() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let stale = proposer.submit(keyed(
        1,
        r#"task/claim {"task":"task","expect":1}"#,
        json!(0),
    ));
    let corrected_request = r#"task/claim {"task":"task","expect":0}"#;
    let corrected = proposer.submit(keyed(0, corrected_request, json!(1)));
    let replay = proposer.submit(keyed(0, corrected_request, json!(2)));
    drop(proposer);
    let mut published = Vec::new();
    committer
        .run(|record| published.push(record.clone()))
        .unwrap();
    assert!(matches!(
        ready(stale),
        Err(Error::Conflict { current: 0, .. })
    ));
    let accepted = ready(corrected).unwrap();
    assert_eq!(
        accepted,
        CommitResult {
            seq: 1,
            result: Some(json!(1))
        }
    );
    assert_eq!(ready(replay).unwrap(), accepted);
    let mut recovered = Vec::new();
    journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
    assert_eq!(recovered, published);
    assert_eq!(recovered.len(), 1);
    assert_eq!(
        recovered[0].call.as_ref().unwrap().fingerprint,
        corrected_request
    );
}

#[test]
fn identical_request_replays_after_lost_reply_and_revision_change() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    // Use the canonical request as the opaque fingerprint in this store test.
    let request = r#"task/claim {"task":"task"}"#;
    let original = json!({"receipt": "first"});
    drop(proposer.submit(keyed(0, request, original.clone())));
    fill_batch(&proposer, 1);
    let advance = proposer.submit(proposal("task", 1, 2));
    drop(proposer);
    let mut published = Vec::new();
    committer
        .run(|record| published.push(record.clone()))
        .unwrap();
    assert_eq!(ready(advance).unwrap().seq, 2);
    assert_eq!(published[0].call.as_ref().unwrap().result, original);

    let (committer, proposer) = Committer::open(directory.path(), 2).unwrap();
    let retry = proposer.submit(keyed(2, request, json!({"receipt": "second"})));
    let changed_request = r#"task/claim {"task":"task","expect":2}"#;
    let changed = proposer.submit(keyed(2, changed_request, Value::Null));
    drop(proposer);
    committer
        .run(|_| panic!("published a retry of a retained key"))
        .unwrap();

    assert_eq!(
        ready(retry).unwrap(),
        CommitResult {
            seq: 1,
            result: Some(original),
        }
    );
    assert_eq!(
        ready(changed).unwrap_err().protocol_code(),
        Some(ErrorCode::KeyReused)
    );
    let mut recovered = Vec::new();
    journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
    assert_eq!(recovered, published);
}

#[test]
fn parallel_retries_share_one_commit_and_the_committed_table_keeps_the_result() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let barrier = Barrier::new(2);
    let (first, parallel) = thread::scope(|scope| {
        let left = scope.spawn(|| {
            barrier.wait();
            proposer.submit(keyed(0, "same", json!({"winner": "left"})))
        });
        barrier.wait();
        let right = proposer.submit(keyed(0, "same", json!({"winner": "right"})));
        (left.join().unwrap(), right)
    });
    let changed = proposer.submit(keyed(0, "different", json!("changed parameters")));
    fill_batch(&proposer, 3);
    let later = proposer.submit(keyed(0, "same", json!("prospective result after sync")));
    drop(proposer);

    let mut published = Vec::new();
    committer
        .run(|record| published.push(record.clone()))
        .unwrap();

    let first = ready(first).unwrap();
    assert_eq!(first, ready(parallel).unwrap());
    assert_eq!(first, ready(later).unwrap());
    assert_eq!(first.seq, 1);
    assert_eq!(published.len(), 1);
    assert_eq!(
        first.result.as_ref(),
        published[0].call.as_ref().map(|call| &call.result)
    );
    let changed = ready(changed).unwrap_err();
    assert!(matches!(changed, Error::KeyReused));
    assert_eq!(changed.protocol_code(), Some(ErrorCode::KeyReused));

    let mut recovered = Vec::new();
    journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
    assert_eq!(recovered, published);
}

#[test]
fn keys_are_scoped_to_the_principal_method_and_caller_key() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let mut principal = keyed(1, "b", json!(2));
    principal.call.as_mut().unwrap().scope.principal = "bob".to_owned();
    let mut method = keyed(2, "c", json!(3));
    method.call.as_mut().unwrap().scope.method = "task/close".to_owned();
    let mut caller_key = keyed(3, "d", json!(4));
    caller_key.call.as_mut().unwrap().scope.key = "request-2".to_owned();
    let replies = [keyed(0, "a", json!(1)), principal, method, caller_key]
        .map(|proposal| proposer.submit(proposal));
    drop(proposer);

    let mut published = Vec::new();
    committer
        .run(|record| published.push(record.clone()))
        .unwrap();
    assert_eq!(published.len(), replies.len());
    for (reply, seq) in replies.into_iter().zip(1..=4) {
        assert_eq!(
            ready(reply).unwrap(),
            CommitResult {
                seq,
                result: Some(json!(seq))
            }
        );
    }
}

#[test]
fn staged_key_replies_fail_together_if_sync_fails() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let first = proposer.submit(keyed(0, "same", json!(1)));
    let retry = proposer.submit(keyed(0, "same", json!(2)));
    drop(proposer);

    let error = run_batches(
        committer.state,
        committer.inbox,
        unix_millis,
        |records| {
            assert_eq!(records.len(), 1);
            Err(io::Error::other("test sync failed"))
        },
        |_| panic!("published an unsynced commit"),
    )
    .unwrap_err();
    assert!(matches!(error, Error::Io(_)));
    for reply in [first, retry] {
        let error = ready(reply).unwrap_err();
        assert!(matches!(error, Error::StoreFault));
        assert_eq!(error.protocol_code(), Some(ErrorCode::StoreFault));
    }
}

#[test]
fn synced_key_survives_process_exit_before_reply() {
    const DIRECTORY: &str = "SEAM_TEST_KEYED_CRASH_DIRECTORY";
    const CRASH_EXIT: i32 = 77;
    let result = json!({"task": "task-1", "receipt": null, "number": 3.7416573867739413});

    if let Some(path) = env::var_os(DIRECTORY) {
        let (committer, proposer) = Committer::open(Path::new(&path), 1).unwrap();
        let mut reply = pin!(proposer.submit(keyed(0, "original", result)));
        drop(proposer);
        committer
            .run(|record| {
                assert_eq!(record.seq, 1);
                assert!(
                    reply
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                        .is_pending()
                );
                // Publication is after real journal sync and before reply delivery.
                process::exit(CRASH_EXIT);
            })
            .unwrap();
        panic!("failed to reach the post-sync crash point");
    }

    let directory = tempdir().unwrap();
    let child = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "committer::idempotency_tests::synced_key_survives_process_exit_before_reply",
        ])
        .env(DIRECTORY, directory.path())
        .output()
        .unwrap();
    assert_eq!(
        child.status.code(),
        Some(CRASH_EXIT),
        "child stdout: {}\nchild stderr: {}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );

    let (committer, proposer) = Committer::open(directory.path(), 2).unwrap();
    let retry = proposer.submit(keyed(0, "original", json!("prospective replacement")));
    let changed = proposer.submit(keyed(0, "different", json!(null)));
    let stale = proposer.submit(proposal("task", 0, 0));
    drop(proposer);
    committer
        .run(|_| panic!("retry appended after restart"))
        .unwrap();

    assert_eq!(
        ready(retry).unwrap(),
        CommitResult {
            seq: 1,
            result: Some(result.clone())
        }
    );
    assert!(matches!(ready(changed), Err(Error::KeyReused)));
    let stale = ready(stale).unwrap_err();
    assert!(matches!(stale, Error::Conflict { current: 1, .. }));
    assert_eq!(stale.protocol_code(), Some(ErrorCode::Conflict));

    let mut recovered = Vec::new();
    journal::scan(directory.path(), |record| recovered.push(record)).unwrap();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].call.as_ref().unwrap().result, result);
}

#[test]
fn retention_expires_at_the_original_deadline_in_memory_and_on_reopen() {
    let directory = tempdir().unwrap();
    let start = 1000;
    assert_eq!(KEY_RETENTION.as_secs(), 86_400);
    let retention_seconds = 3;
    let lifetime = retention_seconds * 1000;
    let expiry = start + lifetime;
    let (committer, proposer) =
        Committer::open_at(directory.path(), 1, start, retention_seconds).unwrap();
    let first = proposer.submit(keyed(0, "one", Value::Null));
    fill_batch(&proposer, 1);
    let just_before = proposer.submit(keyed(0, "one", json!("late retry")));
    fill_batch(&proposer, 1);
    let stale_retry = proposer.submit(keyed(0, "one", json!("forgotten key")));
    let new_call = keyed(1, "two", json!("new call"));
    let scope = new_call.call.as_ref().unwrap().scope.clone();
    let at_deadline = proposer.submit(new_call);
    drop(proposer);

    run_at(committer, [start, expiry - 1, expiry], |_| {});

    let first = ready(first).unwrap();
    assert_eq!(
        first,
        CommitResult {
            seq: 1,
            result: Some(Value::Null)
        }
    );
    assert_eq!(first, ready(just_before).unwrap());
    assert!(matches!(
        ready(stale_retry),
        Err(Error::Conflict { current: 1, .. })
    ));
    let fresh = ready(at_deadline).unwrap();
    assert_eq!(
        fresh,
        CommitResult {
            seq: 2,
            result: Some(json!("new call"))
        }
    );

    let (recent, _) = Committer::open_at(
        directory.path(),
        2,
        expiry + lifetime - 1,
        retention_seconds,
    )
    .unwrap();
    let retained = recent.state.calls.get(&scope).unwrap();
    assert_eq!(retained.retry("two").unwrap(), fresh);
    drop(recent);

    let (expired, _) =
        Committer::open_at(directory.path(), 3, expiry + lifetime, retention_seconds).unwrap();
    assert!(expired.state.calls.get(&scope).is_none());
    drop(expired);

    // Reopening with a longer window now retains both replayed deadlines.
    // Passing the first deadline must leave the later call available.
    let (longer, proposer) =
        Committer::open_at(directory.path(), 4, expiry, retention_seconds * 2).unwrap();
    let retry = proposer.submit(keyed(1, "two", json!("prospective result")));
    drop(proposer);
    run_at(longer, [expiry + lifetime], |_| {
        panic!("lost the newer call")
    });
    assert_eq!(ready(retry).unwrap(), fresh);
}

#[test]
fn replayed_journal_time_is_the_floor_for_new_commits() {
    let directory = tempdir().unwrap();
    let last_time = 5000;
    let window = KEY_RETENTION.as_secs();
    let (first_run, proposer) = Committer::open_at(directory.path(), 1, last_time, window).unwrap();
    let first = proposer.submit(keyed(0, "original", json!(true)));
    drop(proposer);
    run_at(first_run, [last_time], |record| {
        assert_eq!(record.time, last_time);
    });
    assert_eq!(ready(first).unwrap().seq, 1);

    let clock = last_time - 1000;
    let (reopened, proposer) = Committer::open_at(directory.path(), 2, clock, window).unwrap();
    let next = proposer.submit(proposal("task", 1, 2));
    drop(proposer);
    run_at(reopened, [clock], |record| {
        assert_eq!(record.time, last_time);
    });
    assert_eq!(ready(next).unwrap().seq, 2);
}

#[test]
fn clock_correction_on_reopen_uses_the_last_recorded_time() {
    let directory = tempdir().unwrap();
    let start = 1000;
    let expiry = start + 1000;
    let (committer, proposer) = Committer::open_at(directory.path(), 1, start, 1).unwrap();
    let first = proposer.submit(keyed(0, "original", json!(1)));
    fill_batch(&proposer, 1);
    let expired = proposer.submit(keyed(0, "original", json!(2)));
    drop(proposer);
    let mut published = Vec::new();
    run_at(committer, [start, expiry], |record| {
        published.push(record.clone());
    });
    let first = ready(first).unwrap();
    assert!(matches!(
        ready(expired),
        Err(Error::Conflict { current: 1, .. })
    ));
    assert_eq!(published.len(), 1);

    let corrected = expiry - 1;
    let (committer, proposer) = Committer::open_at(directory.path(), 2, corrected, 1).unwrap();
    let retry = proposer.submit(keyed(0, "original", json!(3)));
    drop(proposer);
    run_at(committer, [corrected], |_| {
        panic!("retry appended after restart")
    });
    assert_eq!(ready(retry).unwrap(), first);
}

#[test]
fn unencodable_keyed_call_leaves_neither_a_key_nor_a_sequence() {
    let directory = tempdir().unwrap();
    let (committer, proposer) = Committer::open(directory.path(), 1).unwrap();
    let deep_result = (0..121).fold(Value::Null, |inner, _| json!([inner]));
    let rejected = proposer.submit(keyed(0, "bad", deep_result));
    let accepted = proposer.submit(keyed(0, "good", json!(true)));
    drop(proposer);

    committer.run(|_| {}).unwrap();
    assert!(matches!(
        ready(rejected),
        Err(Error::InvalidProposal("payload nesting exceeds 120 levels"))
    ));
    assert_eq!(
        ready(accepted).unwrap(),
        CommitResult {
            seq: 1,
            result: Some(json!(true))
        }
    );
}
