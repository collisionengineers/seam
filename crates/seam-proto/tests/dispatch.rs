//! The dispatch conformance transcripts and connection-level scheduling tests.
#![allow(clippy::unwrap_used)]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use seam_proto::dispatch::{Call, Connection, Delivery, Method, QUEUE, Routes};
use seam_proto::frame::{Boundary, StreamId};
use seam_proto::hello::{Capability, HelloResult, Limits, Permission};
use seam_proto::message::{Failure, Notification, Request};
use seam_proto::mux::{Event, Mux, Side};
use seam_proto::{Error, ErrorCode, LimitData, LimitKind, RawJson};
use support::{deliver, limits, refused};

struct Read;
impl Method for Read {
    const NAME: &'static str = "test/read";
    const PERMISSION: Permission = Permission::Observe;
    type Params = u64;
    type Result = u64;
}

struct Note;
impl Method for Note {
    const NAME: &'static str = "test/event";
    const PERMISSION: Permission = Permission::Observe;
    type Params = u64;
    type Result = ();
}

type Peer = Connection<u64>;

fn peer(side: Side) -> Peer {
    Connection::new(side, limits(), &[], &[], || Duration::ZERO).unwrap()
}

fn routes() -> Routes<u64> {
    let mut routes = Routes::default();
    routes.request::<Read>().unwrap();
    routes.notification::<Note>().unwrap();
    routes
}

fn dispatch(peer: &mut Peer, message: &[u8]) -> Option<Delivery<u64>> {
    peer.dispatch(message, &routes(), |permission, _, _| {
        assert_eq!(*permission, Permission::Observe);
        true
    })
    .unwrap()
}

fn request(peer: &mut Peer, message: &[u8], expected: u64) -> Call {
    let Some(Delivery::Request {
        call,
        params,
        original,
    }) = dispatch(peer, message)
    else {
        panic!("no request");
    };
    assert_eq!(params, expected);
    assert_eq!(original.get(), expected.to_string());
    assert_eq!(call.method(), Read::NAME);
    call
}

fn drain<T>(peer: &mut Connection<T>) -> Vec<u8> {
    let mut wire = vec![];
    while peer
        .write(|bytes| {
            wire.extend_from_slice(bytes);
            bytes.len()
        })
        .unwrap()
        != 0
    {}
    wire
}

fn messages<T>(peer: &mut Connection<T>) -> Vec<String> {
    let mut receiving = Mux::new(Side::Connector, &limits()).unwrap();
    deliver(&mut receiving, &drain(peer))
        .unwrap()
        .into_iter()
        .map(|event| {
            let Event::Control(bytes) = event else {
                panic!("unexpected data")
            };
            String::from_utf8(bytes).unwrap()
        })
        .collect()
}

fn response(peer: &mut Peer, bytes: &[u8], expected: u64, value: u64) {
    let Some(Delivery::Response { id, result }) = dispatch(peer, bytes) else {
        panic!("no reply")
    };
    assert_eq!(id, expected);
    assert_eq!(result, Ok(value));
}

#[test]
fn out_of_order_responses() {
    let lines: Vec<_> = include_str!("../../../tests/protocol/out-of-order.jsonl")
        .lines()
        .collect();
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let first = a.request::<Read>(&10, &[]).unwrap();
    let second = a.request::<Read>(&20, &[]).unwrap();
    assert_eq!(messages(&mut a), &lines[..2]);
    let one = request(&mut b, lines[0].as_bytes(), 10);
    let two = request(&mut b, lines[1].as_bytes(), 20);
    b.reply(&two, &21u64).unwrap();
    b.reply(&one, &11u64).unwrap();
    assert_eq!(messages(&mut b), &lines[2..]);
    response(&mut a, lines[2].as_bytes(), second, 21);
    response(&mut a, lines[3].as_bytes(), first, 11);
}

fn rejection(peer: &mut Peer, fixture: &str) {
    let (input, output) = fixture.trim().split_once('\n').unwrap();
    assert!(
        peer.dispatch(input.as_bytes(), &routes(), |_, _, _| panic!(
            "reached authorisation"
        ))
        .unwrap()
        .is_none()
    );
    assert_eq!(messages(peer), [output.trim()]);
}

#[test]
fn unknown_methods() {
    let mut b = peer(Side::Acceptor);
    rejection(
        &mut b,
        include_str!("../../../tests/protocol/unknown-method.jsonl"),
    );
    refused(
        b.dispatch(
            br#"{"method":"test/read","params":5}"#,
            &routes(),
            |_, _, _| true,
        ),
        &ErrorCode::MethodNotFound,
    );
    assert!(messages(&mut b).is_empty());
}

#[test]
fn unknown_required_capability() {
    let both = Capability("both".into());
    let mut b = Connection::new(
        Side::Acceptor,
        limits(),
        &[both.clone(), Capability("local".into())],
        &[both, Capability("future".into())],
        || Duration::ZERO,
    )
    .unwrap();
    rejection(
        &mut b,
        include_str!("../../../tests/protocol/unknown-capability.jsonl"),
    );
    request(
        &mut b,
        br#"{"id":1,"method":"test/read","params":3,"requires":["both"],"extra":true}"#,
        3,
    );
    assert!(
        dispatch(
            &mut b,
            br#"{"id":2,"method":"test/read","params":3,"requires":null}"#
        )
        .is_none()
    );
    assert_eq!(error(&mut b).code(), &ErrorCode::InvalidParams);
}

#[test]
fn cancelled_requests() {
    let lines: Vec<_> = include_str!("../../../tests/protocol/cancelled.jsonl")
        .lines()
        .collect();
    let mut a = peer(Side::Connector);
    let id = a.request::<Read>(&10, &[]).unwrap();
    let next = a.request::<Read>(&20, &[]).unwrap();
    assert_eq!(messages(&mut a), &lines[..2]);
    assert!(a.cancel(id));
    assert!(!a.cancel(id));
    assert!(dispatch(&mut a, lines[2].as_bytes()).is_none());
    response(&mut a, lines[3].as_bytes(), next, 21);

    for _ in 0..QUEUE * 2 {
        let id = a.request::<Read>(&10, &[]).unwrap();
        a.write(|_| 0).unwrap();
        assert!(a.cancel(id));
    }
    assert!(drain(&mut a).is_empty());
    assert!(a.deadline().is_none());
    let id = a.request::<Read>(&10, &[]).unwrap();
    let mut wire = vec![];
    a.write(|bytes| {
        wire.push(bytes[0]);
        1
    })
    .unwrap();
    assert!(a.cancel(id));
    wire.extend(drain(&mut a));
    let mut receiving = Mux::new(Side::Acceptor, &limits()).unwrap();
    let [Event::Control(bytes)] = &deliver(&mut receiving, &wire).unwrap()[..] else {
        panic!("truncated")
    };
    assert_eq!(
        serde_json::from_slice::<Request<u64>>(bytes).unwrap().id,
        id
    );
}

#[test]
fn a_reverse_request_with_the_same_id_never_holds_a_reply() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let id = a.request::<Read>(&1, &[]).unwrap();
    let call = request(&mut b, messages(&mut a)[0].as_bytes(), 1);
    let reverse = b.request::<Read>(&2, &[]).unwrap();
    assert_eq!(id, reverse);
    b.reply(&call, &8u64).unwrap();
    let frames = messages(&mut b);
    response(&mut a, frames[0].as_bytes(), id, 8);
    let question = request(&mut a, frames[1].as_bytes(), 2);
    a.reply(&question, &3u64).unwrap();
    a.notify::<Note>(&9).unwrap();
    let frames = messages(&mut a);
    response(&mut b, frames[0].as_bytes(), reverse, 3);
    assert!(matches!(
        dispatch(&mut b, frames[1].as_bytes()),
        Some(Delivery::Notification(9))
    ));
}

fn notes(b: &mut Peer) -> Vec<u64> {
    messages(b)
        .iter()
        .map(|s| serde_json::from_str::<Notification<u64>>(s).unwrap().params)
        .collect()
}

#[test]
fn events_wait_for_their_response_and_earlier_commits_only_on_the_requester() {
    let mut a = peer(Side::Acceptor);
    let mut b = peer(Side::Acceptor);
    let req = br#"{"id":1,"method":"test/read","params":1}"#;
    let first = request(&mut a, req, 1);
    let second = request(&mut a, br#"{"id":2,"method":"test/read","params":2}"#, 2);
    let foreign = request(&mut b, req, 1);
    for p in [&mut a, &mut b] {
        let x = p.subscribe("x").unwrap();
        let y = p.subscribe("y").unwrap();
        p.publish::<Note>(x, Some(&first), &10).unwrap();
        p.publish::<Note>(x, Some(&second), &20).unwrap();
        p.publish::<Note>(x, None, &30).unwrap();
        p.publish::<Note>(y, None, &40).unwrap();
    }
    assert_eq!(notes(&mut b), [10, 20, 30, 40]);
    assert_eq!(notes(&mut a), [40]);
    refused(a.reply(&foreign, &1u64), &ErrorCode::InvalidParams);
    a.reply(&second, &2u64).unwrap();
    assert_eq!(messages(&mut a), [r#"{"id":2,"result":2}"#]);
    a.fail(&first, Error::store_fault("uncertain")).unwrap();
    refused(a.reply(&first, &1u64), &ErrorCode::InvalidParams);
    let frames = messages(&mut a);
    assert_eq!(serde_json::from_str::<Failure>(&frames[0]).unwrap().id, 1);
    let events: Vec<_> = frames[1..]
        .iter()
        .map(|s| serde_json::from_str::<Notification<u64>>(s).unwrap().params)
        .collect();
    assert_eq!(events, [10, 20, 30]);
}

fn error(peer: &mut Peer) -> Error {
    serde_json::from_str::<Failure>(&messages(peer)[0])
        .unwrap()
        .error
}

#[test]
fn permission_is_checked_on_the_target_before_dispatch() {
    let mut b = peer(Side::Acceptor);
    let input = br#"{"id":1,"method":"test/read","params":5}"#;
    assert!(
        b.dispatch(input, &routes(), |permission, name, target| {
            assert_eq!((*permission).clone(), Permission::Observe);
            assert_eq!(name, Read::NAME);
            assert_eq!(target.get(), "5");
            false
        })
        .unwrap()
        .is_none()
    );
    assert_eq!(error(&mut b).code(), &ErrorCode::PermissionDenied);
    for malformed in [
        br#"{"id":1,"method":"test/read","params":5,"result":0}"#.as_slice(),
        br#"{"id":1,"method":"test/read","params":5,"requires":[],"requires":[]}"#,
        br#"{"id":null,"method":"test/event","params":5}"#,
    ] {
        refused(
            b.dispatch(malformed, &routes(), |_, _, _| panic!()),
            &ErrorCode::InvalidParams,
        );
    }
}

#[test]
fn limits_apply_to_raw_and_ignored_fields_and_the_connection_stays() {
    let small = Limits {
        max_json_depth: 3,
        max_subscriptions: 1,
        max_streams: 1,
        ..limits()
    };
    let mut p: Peer = Connection::new(Side::Acceptor, small, &[], &[], || Duration::ZERO).unwrap();
    let input = br#"{"id":1,"method":"test/read","params":5,"ignored":[[{}]]}"#;
    assert!(dispatch(&mut p, input).is_none());
    assert_eq!(
        error(&mut p).data_as::<LimitData>().unwrap().limit,
        LimitKind::JsonDepth
    );
    request(
        &mut p,
        br#"{"id":2,"method":"test/read","params":5,"ignored":[["\"[[[\\"]]}"#,
        5,
    );
    let slot = p.subscribe("x").unwrap();
    assert_eq!(
        refused(p.subscribe("x"), &ErrorCode::LimitExceeded)
            .data_as::<LimitData>()
            .unwrap()
            .limit,
        LimitKind::Subscriptions
    );
    assert!(p.unsubscribe(slot));
    p.subscribe("x").unwrap();
    p.open().unwrap();
    refused(p.open(), &ErrorCode::LimitExceeded);
    let mut sender = Mux::new(
        Side::Connector,
        &Limits {
            max_message_bytes: 5000,
            ..small
        },
    )
    .unwrap();
    let mut wire = vec![];
    sender.send_control(&vec![b' '; 2000], &mut wire).unwrap();
    sender
        .send_control(br#"{"method":"test/event","params":3}"#, &mut wire)
        .unwrap();
    let mut rest = wire.as_slice();
    let Some(Event::ControlTooLarge(e)) = p.receive(&mut rest).unwrap() else {
        panic!()
    };
    assert_eq!(
        e.data_as::<LimitData>().unwrap().limit,
        LimitKind::MessageBytes
    );
    let Some(Event::Control(bytes)) = p.receive(&mut rest).unwrap() else {
        panic!()
    };
    assert!(matches!(
        dispatch(&mut p, &bytes),
        Some(Delivery::Notification(3))
    ));
}

#[test]
fn reply_reservations_survive_full_queues() {
    let mut p = peer(Side::Acceptor);
    let mut calls = vec![];
    for id in 1..=QUEUE as u64 {
        p.request::<Read>(&1, &[]).unwrap();
        let bytes = serde_json::to_vec(&Request {
            id,
            method: Read::NAME.into(),
            params: 1,
            requires: vec![],
        })
        .unwrap();
        calls.push(request(&mut p, &bytes, 1));
    }
    assert!(!p.has_room());
    refused(p.notify::<Note>(&1), &ErrorCode::Internal);
    refused(p.request::<Read>(&1, &[]), &ErrorCode::Internal);
    for call in calls {
        p.reply(&call, &1u64).unwrap();
    }
    assert!(!p.has_room());
    let frames = messages(&mut p);
    assert_eq!(frames.len(), 2 * QUEUE);
    assert!(frames[..QUEUE].iter().all(|f| f.contains("result")));
    assert!(p.has_room());
}

fn open(a: &mut Peer, b: &mut Peer, credit: u32) -> StreamId {
    let stream = a.open().unwrap();
    b.accept(stream).unwrap();
    b.grant(stream, credit).unwrap();
    let wire = drain(b);
    let mut input = wire.as_slice();
    assert_eq!(
        a.receive(&mut input).unwrap(),
        Some(Event::Writable { stream })
    );
    assert!(input.is_empty());
    stream
}

fn receive(p: &mut Peer, bytes: &[u8]) -> Vec<Event> {
    let mut input = bytes;
    let mut events = vec![];
    while let Some(event) = p.receive(&mut input).unwrap() {
        events.push(event);
    }
    assert!(input.is_empty());
    events
}

fn step(p: &mut Peer, max: usize) -> Vec<u8> {
    let mut wire = vec![];
    let n = p
        .write(|bytes| {
            wire.extend_from_slice(&bytes[..max.min(bytes.len())]);
            wire.len()
        })
        .unwrap();
    assert_eq!(wire.len(), n);
    wire
}

#[test]
fn a_stopped_stream_does_not_delay_control() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let slow = open(&mut a, &mut b, 1);
    let live = open(&mut a, &mut b, 300);
    assert!(a.send(slow, b"abc", Boundary::Complete).unwrap());
    // Only one byte fits in the receive window and the reader never consumes it.
    assert_eq!(
        receive(&mut b, &drain(&mut a)),
        [Event::Data {
            stream: slow,
            payload: b"a".to_vec(),
            boundary: Boundary::More,
        }]
    );
    assert!(!a.send(slow, b"def", Boundary::Complete).unwrap());
    assert!(a.send(live, &[1; 300], Boundary::Complete).unwrap());
    assert!(step(&mut a, 0).is_empty()); // data offered but no byte accepted
    a.request::<Read>(&42, &[]).unwrap();
    let wire = step(&mut a, usize::MAX);
    let [Event::Control(bytes)] = &receive(&mut b, &wire)[..] else {
        panic!("data before control")
    };
    let call = request(&mut b, bytes, 42);
    b.reply(&call, &43u64).unwrap();
    let [Event::Control(bytes)] = &receive(&mut a, &drain(&mut b))[..] else {
        panic!()
    };
    response(&mut a, bytes, 1, 43);
    let events = receive(&mut b, &drain(&mut a));
    assert_eq!(events.len(), 3);
    for e in events {
        assert!(matches!(e, Event::Data { stream, .. } if stream == live));
    }
    assert!(a.deadline().is_none());
}

#[test]
fn a_peer_that_reads_nothing_is_closed_as_stalled() {
    let seconds = Arc::new(AtomicU64::new(0));
    let now = Arc::clone(&seconds);
    let mut a: Peer = Connection::new(Side::Connector, limits(), &[], &[], move || {
        Duration::from_secs(now.load(Ordering::Relaxed))
    })
    .unwrap();
    let mut b = peer(Side::Acceptor);
    let stream = open(&mut a, &mut b, 100);
    a.send(stream, b"data", Boundary::Complete).unwrap();
    assert_eq!(step(&mut a, 1).len(), 1);
    seconds.store(500, Ordering::Relaxed);
    assert!(step(&mut a, 0).is_empty()); // no control waiting
    a.notify::<Note>(&1).unwrap();
    assert_eq!(a.deadline(), Some(Duration::from_secs(530)));
    seconds.store(529, Ordering::Relaxed);
    assert_eq!(step(&mut a, 1).len(), 1); // even progress on the partial data frame counts
    assert_eq!(a.deadline(), Some(Duration::from_secs(559)));
    seconds.store(558, Ordering::Relaxed);
    a.notify::<Note>(&2).unwrap();
    assert!(step(&mut a, 0).is_empty());
    seconds.store(559, Ordering::Relaxed);
    refused(a.check(), &ErrorCode::Stalled);
    refused(
        a.write(|_| panic!("wrote after close")),
        &ErrorCode::Stalled,
    );
    refused(a.receive(&mut &[][..]), &ErrorCode::Stalled);
    refused(a.open(), &ErrorCode::Stalled);
}

#[test]
fn partial_control_alone_keeps_the_deadline_armed() {
    let seconds = Arc::new(AtomicU64::new(0));
    let now = Arc::clone(&seconds);
    let mut a: Peer = Connection::new(Side::Connector, limits(), &[], &[], move || {
        Duration::from_secs(now.load(Ordering::Relaxed))
    })
    .unwrap();
    a.set_timeout(Duration::from_secs(2));
    let id = a.request::<Read>(&42, &[]).unwrap();
    step(&mut a, 1);
    assert!(a.cancel(id));
    seconds.store(2, Ordering::Relaxed);
    refused(a.check(), &ErrorCode::Stalled);
}

#[test]
fn one_frame_per_turn_and_no_interleaving_a_partial_write() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let x = open(&mut a, &mut b, 300);
    let y = open(&mut a, &mut b, 300);
    for stream in [x, y] {
        a.send(stream, &[1; 250], Boundary::End).unwrap();
    }
    let mut wire = step(&mut a, 3);
    a.notify::<Note>(&10).unwrap();
    loop {
        let bytes = step(&mut a, 7);
        if bytes.is_empty() {
            break;
        }
        wire.extend(bytes);
    }
    let events = receive(&mut b, &wire);
    assert!(matches!(events[1], Event::Control(_)));
    let order: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::Data {
                stream, payload, ..
            } => {
                assert!(payload.len() <= 100);
                Some(*stream)
            }
            _ => None,
        })
        .collect();
    assert_eq!(order, [x, y, x, y, x, y]);
    refused(
        a.send(x, b"x", Boundary::Complete),
        &ErrorCode::InvalidParams,
    );
}

#[test]
fn reset_discards_unstarted_data_and_framing_failure_is_terminal() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let x = open(&mut a, &mut b, 10);
    a.send(x, b"bytes", Boundary::End).unwrap();
    step(&mut a, 0);
    b.reset(x).unwrap();
    assert_eq!(
        receive(&mut a, &drain(&mut b)),
        [Event::Reset { stream: x }]
    );
    assert!(drain(&mut a).is_empty());
    let frame = support::frame(99, 0, 0, b"x");
    refused(a.receive(&mut frame.as_slice()), &ErrorCode::ProtocolError);
    refused(a.notify::<Note>(&1), &ErrorCode::ProtocolError);
}

struct Raw;
impl Method for Raw {
    const NAME: &'static str = "test/raw";
    const PERMISSION: Permission = Permission::Observe;
    type Params = ();
    type Result = RawJson;
}

#[test]
fn results_and_error_data_are_decoded_from_the_original_text() {
    let mut a: Connection<RawJson> =
        Connection::new(Side::Connector, limits(), &[], &[], || Duration::ZERO).unwrap();
    for _ in 0..3 {
        a.request::<Raw>(&(), &[]).unwrap();
    }
    drain(&mut a);
    let data = r#"{"z":9007199254740993.0, "a": [1e90]}"#;
    let result = format!(r#"{{"id":1,"result":{data}}}"#);
    let failure = format!(r#"{{"id":2,"error":{{"code":"future","message":"m","data":{data}}}}}"#);
    for (index, bytes) in [
        result.as_bytes(),
        failure.as_bytes(),
        br#"{"id":3,"result":null}"#,
    ]
    .into_iter()
    .enumerate()
    {
        let Some(Delivery::Response { result, .. }) = a
            .dispatch(bytes, &Routes::default(), |_, _, _| panic!())
            .unwrap()
        else {
            panic!()
        };
        match index {
            0 => assert_eq!(result.unwrap().get(), data),
            1 => assert_eq!(result.unwrap_err().data().unwrap().get(), data),
            _ => assert_eq!(result.unwrap().get(), "null"),
        }
    }
}

struct Hello;
impl Method for Hello {
    const NAME: &'static str = "hello";
    const PERMISSION: Permission = Permission::Observe;
    type Params = ();
    type Result = HelloResult;
}

#[test]
fn hello_result_reaches_the_typed_decoder() {
    let mut a: Connection<HelloResult> =
        Connection::new(Side::Connector, limits(), &[], &[], || Duration::ZERO).unwrap();
    for _ in 0..2 {
        a.request::<Hello>(&(), &[]).unwrap();
    }
    drain(&mut a);
    let result = r#"{"protocol":{"major":1,"minor":0},"node":{"id":"node_00000000000000ab","name":"node","version":"1","build":"1"},"capabilities":[],"granted":[],"client":"cli_00000000000000ab_1_1","limits":{"max_frame_bytes":1024,"max_json_depth":42,"max_message_bytes":1234,"max_streams":5,"max_subscriptions":6,"key_retention_seconds":100}}"#;
    let wire = format!(r#"{{"id":1,"result":{result}}}"#);
    let Some(Delivery::Response {
        result: Ok(hello), ..
    }) = a
        .dispatch(wire.as_bytes(), &Routes::default(), |_, _, _| panic!())
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(hello.limits.max_json_depth, 42);
    let invalid = result.replacen('{', r#"{"capability_set":{"future":true},"#, 1);
    let wire = format!(r#"{{"id":2,"result":{invalid}}}"#);
    let Some(Delivery::Response {
        result: Err(error), ..
    }) = a
        .dispatch(wire.as_bytes(), &Routes::default(), |_, _, _| panic!())
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(error.code(), &ErrorCode::InvalidParams);
}

#[test]
fn repeated_credit_grants_are_flushed_even_without_data_or_control() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let s = open(&mut a, &mut b, 1);
    for _ in 0..3 {
        b.grant(s, 1).unwrap();
        let wire = step(&mut b, usize::MAX);
        assert_eq!(receive(&mut a, &wire), [Event::Writable { stream: s }]);
    }
}

#[test]
fn a_partial_write_keeps_the_id_live_until_the_last_byte() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let id = a.request::<Read>(&10, &[]).unwrap();
    let mut wire = step(&mut a, 1);
    let response_bytes = br#"{"id":1,"result":21}"#;
    refused(
        a.dispatch(response_bytes, &routes(), |_, _, _| true),
        &ErrorCode::InvalidParams,
    );
    wire.extend(drain(&mut a));
    let [Event::Control(bytes)] = &receive(&mut b, &wire)[..] else {
        panic!()
    };
    let call = request(&mut b, bytes, 10);
    b.reply(&call, &21u64).unwrap();
    step(&mut b, 1);
    refused(
        b.dispatch(bytes, &routes(), |_, _, _| true),
        &ErrorCode::InvalidParams,
    );
    drain(&mut b);
    response(&mut a, response_bytes, id, 21);
}

#[test]
#[ignore = "release measurement of the small-event budget, no timing threshold in CI"]
fn small_events_to_ten_subscribers() {
    let mut subscribers: Vec<_> = (0..10)
        .map(|_| {
            let mut p = peer(Side::Acceptor);
            let slot = p.subscribe("one").unwrap();
            (p, slot)
        })
        .collect();
    let start = std::time::Instant::now();
    let mut bytes = 0;
    for seq in 0..100_000u64 {
        for (p, slot) in &mut subscribers {
            p.publish::<Note>(*slot, None, &seq).unwrap();
            bytes += p.write(|wire| std::hint::black_box(wire).len()).unwrap();
        }
    }
    println!(
        "100000 events to ten subscribers, {bytes} framed bytes in {:?}",
        start.elapsed()
    );
}
