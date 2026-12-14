//! The dispatch conformance transcripts and connection-level scheduling tests.
#![allow(clippy::unwrap_used)]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use seam_proto::dispatch::{Call, Cancellation, Connection, Delivery, Method, QUEUE, Routes};
use seam_proto::frame::{Boundary, StreamId};
use seam_proto::hello::{Capability, HelloResult, Limits, Permission};
use seam_proto::message::{Failure, Notification, Request};
use seam_proto::mux::{Event, Mux, Side};
use seam_proto::{Error, ErrorCode, LimitData, LimitKind, RawJson};
use support::{deliver, limits, refused};

#[derive(serde::Deserialize)]
struct Step<'a> {
    from: &'a str,
    #[serde(borrow)]
    message: Option<&'a serde_json::value::RawValue>,
    cancel: Option<u64>,
    #[serde(default)]
    suppress: bool,
}

fn transcript(text: &str) -> Vec<Step<'_>> {
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

impl<'a> Step<'a> {
    fn wire(&self, from: &str) -> &'a str {
        assert_eq!(self.from, from);
        assert!(self.cancel.is_none());
        self.message.unwrap().get()
    }
}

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
    let steps = transcript(include_str!("../../../tests/protocol/out-of-order.jsonl"));
    let [one, two, second_reply, first_reply] = &steps[..] else {
        panic!()
    };
    let lines = [
        one.wire("client"),
        two.wire("client"),
        second_reply.wire("node"),
        first_reply.wire("node"),
    ];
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
    let steps = transcript(fixture);
    let [request, reply] = &steps[..] else {
        panic!()
    };
    let (input, output) = (request.wire("client"), reply.wire("node"));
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
    let steps = transcript(include_str!("../../../tests/protocol/cancelled.jsonl"));
    let [one, two, cancel, late, live] = &steps[..] else {
        panic!()
    };
    let mut a = peer(Side::Connector);
    let id = a.request::<Read>(&10, &[]).unwrap();
    let next = a.request::<Read>(&20, &[]).unwrap();
    assert_eq!(messages(&mut a), [one.wire("client"), two.wire("client")]);
    assert_eq!((cancel.from, cancel.cancel), ("client", Some(id)));
    assert_eq!(
        a.cancel(cancel.cancel.unwrap()).unwrap(),
        Some(Cancellation::Abandoned)
    );
    assert_eq!(a.cancel(id).unwrap(), None);
    assert!(late.suppress && !live.suppress);
    assert!(dispatch(&mut a, late.wire("node").as_bytes()).is_none());
    response(&mut a, live.wire("node").as_bytes(), next, 21);

    for _ in 0..QUEUE * 2 {
        let id = a.request::<Read>(&10, &[]).unwrap();
        a.write(|_| 0).unwrap();
        assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Withdrawn));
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
    assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Abandoned));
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
        Some(Delivery::Notification {
            method: "test/event",
            params: 9
        })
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
        max_json_depth: 4,
        max_subscriptions: 1,
        max_streams: 1,
        ..limits()
    };
    let mut p: Peer = Connection::new(Side::Acceptor, small, &[], &[], || Duration::ZERO).unwrap();
    let input = br#"{"id":1,"method":"test/read","params":5,"ignored":[[[{}]]]}"#;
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
    p.open::<Read>(|s| u64::from(s.0), &[]).unwrap();
    refused(
        p.open::<Read>(|s| u64::from(s.0), &[]),
        &ErrorCode::LimitExceeded,
    );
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
        Some(Delivery::Notification {
            method: "test/event",
            params: 3
        })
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
    refused(p.notify::<Note>(&1), &ErrorCode::WouldBlock);
    refused(p.request::<Read>(&1, &[]), &ErrorCode::LimitExceeded);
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
    let (stream, id) = a.open::<Read>(|s| u64::from(s.0), &[]).unwrap();
    let [Event::Control(bytes)] = &receive(b, &drain(a))[..] else {
        panic!()
    };
    let call = request(b, bytes, u64::from(stream.0));
    b.accept(stream).unwrap();
    b.reply(&call, &1u64).unwrap();
    b.grant(stream, credit).unwrap();
    let wire = drain(b);
    let [Event::Writable { stream: granted }, Event::Control(bytes)] = &receive(a, &wire)[..]
    else {
        panic!()
    };
    assert_eq!(stream, *granted);
    response(a, bytes, id, 1);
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
    let id = a.request::<Read>(&42, &[]).unwrap();
    let wire = step(&mut a, usize::MAX);
    let [Event::Control(bytes)] = &receive(&mut b, &wire)[..] else {
        panic!("data before control")
    };
    let call = request(&mut b, bytes, 42);
    b.reply(&call, &43u64).unwrap();
    let [Event::Control(bytes)] = &receive(&mut a, &drain(&mut b))[..] else {
        panic!()
    };
    response(&mut a, bytes, id, 43);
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
    refused(a.open::<Read>(|s| u64::from(s.0), &[]), &ErrorCode::Stalled);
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
    assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Abandoned));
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
    refused(
        a.dispatch(wire.as_bytes(), &Routes::default(), |_, _, _| panic!()),
        &ErrorCode::InvalidParams,
    );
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
#[ignore = "issue #11: release measurement of the small-event budget, no timing threshold in CI"]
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

fn limited(limits: Limits) -> Peer {
    Connection::new(Side::Acceptor, limits, &[], &[], || Duration::ZERO).unwrap()
}

#[test]
fn hello_accepts_exactly_the_supported_limit_ranges() {
    for depth in [0, 1, 2, 3, 129, 200, u64::MAX] {
        refused(
            Limits {
                max_json_depth: depth,
                ..limits()
            }
            .accept(),
            &ErrorCode::InvalidParams,
        );
    }
    for size in [0, 1, 255] {
        refused(
            Limits {
                max_message_bytes: size,
                ..limits()
            }
            .accept(),
            &ErrorCode::InvalidParams,
        );
    }
    for count in [0, 65, u64::MAX] {
        refused(
            Limits {
                max_requests: count,
                ..limits()
            }
            .accept(),
            &ErrorCode::InvalidParams,
        );
    }
    for depth in [4, 5, 127, 128] {
        for count in [1, 64] {
            Limits {
                max_json_depth: depth,
                max_message_bytes: 256,
                max_requests: count,
                ..limits()
            }
            .accept()
            .unwrap();
        }
    }
}

#[test]
fn automatic_errors_fit_even_at_the_hello_floors() {
    let mut p = limited(Limits {
        max_json_depth: 4,
        max_message_bytes: 256,
        ..limits()
    });
    for (name, echo) in [
        ("a".repeat(140), true),
        ("a".repeat(141), false),
        ("\"".repeat(70), true),
    ] {
        let bytes = serde_json::to_vec(&Request {
            id: u64::MAX,
            method: Read::NAME.into(),
            requires: vec![Capability(name.clone())],
            params: 0,
        })
        .unwrap();
        assert!(dispatch(&mut p, &bytes).is_none());
        let frames = messages(&mut p);
        assert_eq!(frames.len(), 1);
        if echo {
            assert_eq!(frames[0].len(), 256);
        }
        let reply: Failure = serde_json::from_str(&frames[0]).unwrap();
        assert_eq!(reply.id, u64::MAX);
        let echoed = reply
            .error
            .data_as::<seam_proto::UnsupportedData>()
            .unwrap()
            .requires;
        assert_eq!(echoed, if echo { vec![Capability(name)] } else { vec![] });
    }
    let input = br#"{"id":8,"method":"test/read","requires":["unknown"],"params":5}"#;
    assert!(dispatch(&mut p, input).is_none());
    assert_eq!(error(&mut p).code(), &ErrorCode::Unsupported);
    assert!(
        dispatch(
            &mut p,
            br#"{"id":18446744073709551615,"method":"test/read","params":[[[[1]]]]}"#
        )
        .is_none()
    );
    assert_eq!(
        error(&mut p).data_as::<LimitData>().unwrap().limit,
        LimitKind::JsonDepth
    );
    let call = request(&mut p, br#"{"id":3,"method":"test/read","params":5}"#, 5);
    refused(
        p.fail(&call, Error::internal("x".repeat(2000))),
        &ErrorCode::LimitExceeded,
    );
    p.fail(&call, Error::internal("short")).unwrap();
    assert_eq!(error(&mut p).message(), "short");
}

#[test]
fn near_limit_requirements_always_get_a_wire_answer() {
    let mut p = peer(Side::Acceptor);
    for (name, n, padding, expected) in [('a', 905, 0, 961), ('x', 910, 0, 966), ('x', 910, 2, 968)]
    {
        let mut input = serde_json::to_vec(&Request {
            id: 7,
            method: Read::NAME.into(),
            params: 1,
            requires: vec![Capability(name.to_string().repeat(n))],
        })
        .unwrap();
        input.extend(vec![b' '; padding]);
        assert_eq!(input.len(), expected);
        assert!(dispatch(&mut p, &input).is_none());
        let reply = error(&mut p);
        assert_eq!(reply.code(), &ErrorCode::Unsupported);
        assert!(
            reply
                .data_as::<seam_proto::UnsupportedData>()
                .unwrap()
                .requires
                .is_empty()
        );
    }
}

struct Nested;
impl Method for Nested {
    const NAME: &'static str = "test/nested";
    const PERMISSION: Permission = Permission::Observe;
    type Params = serde_json::Value;
    type Result = ();
}

#[test]
fn the_depth_ceiling_is_decodable_and_excess_is_a_limit_error() {
    let mut p: Connection<serde_json::Value> = Connection::new(
        Side::Acceptor,
        Limits {
            max_json_depth: 128,
            ..limits()
        },
        &[],
        &[],
        || Duration::ZERO,
    )
    .unwrap();
    let mut routes = Routes::default();
    routes.request::<Nested>().unwrap();
    for n in [127, 128, 151] {
        let wire = format!(
            r#"{{"id":{n},"method":"test/nested","params":{}{}}}"#,
            "[".repeat(n),
            "]".repeat(n)
        );
        let result = p
            .dispatch(wire.as_bytes(), &routes, |_, _, _| true)
            .unwrap();
        if n == 127 {
            assert!(matches!(result, Some(Delivery::Request { .. })));
        } else {
            assert!(result.is_none());
            let failure: Failure = serde_json::from_str(&messages(&mut p)[0]).unwrap();
            assert_eq!(
                failure.error.data_as::<LimitData>().unwrap(),
                LimitData {
                    limit: LimitKind::JsonDepth,
                    max: 128
                }
            );
        }
    }
}

#[test]
fn a_full_set_of_handlers_can_all_wait_for_reverse_requests() {
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let stream = open(&mut b, &mut a, 1);
    let mut waiting = vec![];
    for _ in 0..QUEUE {
        a.request::<Read>(&10, &[]).unwrap();
    }
    for event in receive(&mut b, &drain(&mut a)) {
        let Event::Control(bytes) = event else {
            panic!()
        };
        let call = request(&mut b, &bytes, 10);
        let reverse = b.request::<Read>(&20, &[]).unwrap();
        waiting.push((call, reverse));
    }
    assert_eq!(waiting.len(), 64);
    assert!(!b.has_room());
    let expected = LimitData {
        limit: LimitKind::Requests,
        max: 64,
    };
    assert_eq!(
        refused(a.request::<Read>(&10, &[]), &ErrorCode::LimitExceeded).data_as(),
        Some(expected.clone())
    );
    for event in receive(&mut a, &drain(&mut b)) {
        let Event::Control(bytes) = event else {
            panic!()
        };
        let call = request(&mut a, &bytes, 20);
        a.reply(&call, &21u64).unwrap();
    }
    // An excess request heads the same byte stream as the credit and all
    // the replies needed to finish the original handlers.
    let mut wire = vec![];
    Mux::new(Side::Connector, &limits())
        .unwrap()
        .send_control(br#"{"id":65,"method":"test/read","params":11}"#, &mut wire)
        .unwrap();
    a.grant(stream, 1).unwrap();
    a.notify::<Note>(&5).unwrap();
    wire.extend(drain(&mut a));
    let mut input = wire.as_slice();
    let Some(Event::Control(bytes)) = b.receive(&mut input).unwrap() else {
        panic!()
    };
    assert!(dispatch(&mut b, &bytes).is_none());
    assert_eq!(error(&mut b).data_as(), Some(expected));
    assert_eq!(
        b.receive(&mut input).unwrap(),
        Some(Event::Writable { stream })
    );
    for (call, id) in waiting {
        let Some(Event::Control(bytes)) = b.receive(&mut input).unwrap() else {
            panic!()
        };
        response(&mut b, &bytes, id, 21);
        b.reply(&call, &11u64).unwrap();
    }
    assert!(!b.has_room());
    let Some(Event::Control(bytes)) = b.receive(&mut input).unwrap() else {
        panic!()
    };
    assert!(matches!(
        dispatch(&mut b, &bytes),
        Some(Delivery::Notification {
            method: "test/event",
            params: 5
        })
    ));
    assert!(input.is_empty());
    for (i, event) in receive(&mut a, &drain(&mut b)).into_iter().enumerate() {
        let Event::Control(bytes) = event else {
            panic!()
        };
        response(&mut a, &bytes, i as u64 + 1, 11);
    }
    assert!(b.has_room());
    assert_eq!(a.request::<Read>(&1, &[]), Ok(65));
}

#[test]
fn abandoned_requests_count_until_one_checked_reply() {
    let mut a = peer(Side::Connector);
    for _ in 0..QUEUE {
        let id = a.request::<Read>(&1, &[]).unwrap();
        drain(&mut a);
        assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Abandoned));
    }
    for _ in QUEUE..200 {
        let err = refused(a.request::<Read>(&1, &[]), &ErrorCode::LimitExceeded);
        assert_eq!(
            err.data_as::<LimitData>().unwrap().limit,
            LimitKind::Requests
        );
    }
    let reply = br#"{"id":1,"result":1}"#;
    assert!(dispatch(&mut a, reply).is_none());
    a.request::<Read>(&1, &[]).unwrap();
    for _ in 0..2 {
        refused(
            a.dispatch(reply, &routes(), |_, _, _| true),
            &ErrorCode::InvalidParams,
        );
    }
    refused(
        a.dispatch(br#"{"id":2,"error":12345}"#, &routes(), |_, _, _| true),
        &ErrorCode::InvalidParams,
    );
    a.request::<Read>(&1, &[]).unwrap();
}

#[test]
fn malformed_and_unsolicited_responses_are_refused_and_retired() {
    let mut a = limited(Limits {
        max_json_depth: 4,
        max_requests: 1,
        ..limits()
    });
    let too_deep = br#"{"id":999,"result":[[[[[1]]]]]}"#;
    refused(
        a.dispatch(too_deep, &routes(), |_, _, _| true),
        &ErrorCode::LimitExceeded,
    );
    let unsolicited = br#"{"id":999,"error":12345}"#;
    refused(
        a.dispatch(unsolicited, &routes(), |_, _, _| true),
        &ErrorCode::InvalidParams,
    );
    for (index, body) in [
        r#""result":1,"error":{"code":"x","message":"m"}"#,
        r#""result":null"#,
        r#""error":12345"#,
        r#""result":1,"result":2"#,
        r#""params":1"#,
        r#""requires":[],"result":1"#,
        r#""other":0"#,
        r#""result":[[[[0]]]]"#,
    ]
    .into_iter()
    .enumerate()
    {
        let id = a.request::<Read>(&1, &[]).unwrap();
        drain(&mut a);
        let wire = format!(r#"{{"id":{id},{body}}}"#);
        let code = if index == 7 {
            ErrorCode::LimitExceeded
        } else {
            ErrorCode::InvalidParams
        };
        refused(
            a.dispatch(wire.as_bytes(), &routes(), |_, _, _| true),
            &code,
        );
        assert_eq!(a.cancel(id).unwrap(), None);
    }
    for withdrawn in [true, false] {
        let id = a.request::<Read>(&1, &[]).unwrap();
        let wire = format!(r#"{{"id":{id},"result":1}}"#);
        if withdrawn {
            assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Withdrawn));
        } else {
            drain(&mut a);
            response(&mut a, wire.as_bytes(), id, 1);
        }
        refused(
            a.dispatch(wire.as_bytes(), &routes(), |_, _, _| true),
            &ErrorCode::InvalidParams,
        );
    }
}

#[test]
fn cancelling_a_stream_open_after_one_byte_handles_both_reply_orders() {
    for credit_first in [true, false] {
        let mut a = limited(Limits {
            max_streams: 1,
            ..limits()
        });
        let mut b = peer(Side::Connector);
        let (stream, id) = a.open::<Read>(|s| u64::from(s.0), &[]).unwrap();
        let mut wire = step(&mut a, 1);
        assert_eq!(wire.len(), 1);
        assert_eq!(a.cancel(id).unwrap(), Some(Cancellation::Abandoned));
        refused(a.reset(stream), &ErrorCode::InvalidParams);
        assert_eq!(a.streams(), 1);
        wire.extend(drain(&mut a));
        let [Event::Control(bytes)] = &receive(&mut b, &wire)[..] else {
            panic!()
        };
        let call = request(&mut b, bytes, u64::from(stream.0));
        b.accept(stream).unwrap();
        if credit_first {
            b.grant(stream, 64).unwrap();
        }
        b.reply(&call, &1u64).unwrap();
        let mut wire = drain(&mut b);
        if !credit_first {
            b.grant(stream, 64).unwrap();
            wire.extend(drain(&mut b));
        }
        let mut input = wire.as_slice();
        if credit_first {
            assert_eq!(
                a.receive(&mut input).unwrap(),
                Some(Event::Writable { stream })
            );
        }
        let Some(Event::Control(bytes)) = a.receive(&mut input).unwrap() else {
            panic!()
        };
        assert!(dispatch(&mut a, &bytes).is_none());
        assert!(a.receive(&mut input).unwrap().is_none());
        assert_eq!(receive(&mut b, &drain(&mut a)), [Event::Reset { stream }]);
        assert_eq!(
            (a.streams(), b.streams(), a.late_in_forgotten_gaps()),
            (0, 0, 0)
        );
        let (_, unsent) = a.open::<Read>(|s| u64::from(s.0), &[]).unwrap();
        assert_eq!(a.cancel(unsent).unwrap(), Some(Cancellation::Withdrawn));
        assert_eq!(a.streams(), 0);
        let (_, refused_id) = a.open::<Read>(|s| u64::from(s.0), &[]).unwrap();
        step(&mut a, 1);
        a.cancel(refused_id).unwrap();
        drain(&mut a);
        let failure = serde_json::to_vec(&Failure {
            id: refused_id,
            error: Error::permission_denied("no"),
        })
        .unwrap();
        assert!(dispatch(&mut a, &failure).is_none());
        assert_eq!(a.streams(), 0);
        assert!(drain(&mut a).is_empty());
    }
}

#[test]
fn a_cancelled_call_accepts_only_one_late_reply() {
    let mut p = peer(Side::Connector);
    let id = p.request::<Read>(&1, &[]).unwrap();
    drain(&mut p);
    let _ = p.cancel(id);
    let wire = br#"{"id":1,"result":42}"#;
    assert!(dispatch(&mut p, wire).is_none());
    refused(
        p.dispatch(wire, &routes(), |_, _, _| true),
        &ErrorCode::InvalidParams,
    );
}

#[test]
fn notifications_with_the_same_body_keep_their_method() {
    struct Other;
    impl Method for Other {
        const NAME: &'static str = "test/other";
        const PERMISSION: Permission = Permission::Observe;
        type Params = u64;
        type Result = ();
    }
    let mut a = peer(Side::Connector);
    let mut b = peer(Side::Acceptor);
    let mut routes = routes();
    routes.notification::<Other>().unwrap();
    a.notify::<Note>(&42).unwrap();
    a.notify::<Other>(&42).unwrap();
    let names: Vec<_> = messages(&mut a)
        .iter()
        .map(|wire| {
            let Some(Delivery::Notification { method, params: 42 }) = b
                .dispatch(wire.as_bytes(), &routes, |_, _, _| true)
                .unwrap()
            else {
                panic!()
            };
            method
        })
        .collect();
    assert_eq!(names, [Note::NAME, Other::NAME]);
}

#[test]
fn mux_counters_remain_visible_through_the_connection() {
    let mut a = peer(Side::Acceptor);
    for n in 0..129 {
        let s = StreamId(4 * n + 1);
        a.accept(s).unwrap();
        assert_eq!(a.streams(), 1);
        a.reset(s).unwrap();
        drain(&mut a);
    }
    assert_eq!(a.streams(), 0);
    assert_eq!(a.late_in_forgotten_gaps(), 0);
    let mut wire = vec![];
    let reset: seam_proto::frame::Frame = seam_proto::frame::Frame::Reset {
        stream: StreamId(3),
    };
    reset.encode(&mut wire).unwrap();
    assert!(receive(&mut a, &wire).is_empty());
    assert_eq!(a.late_in_forgotten_gaps(), 1);
}

#[test]
fn a_lower_request_limit_keeps_reply_space_and_bounds_rejections() {
    let mut a = limited(Limits {
        max_requests: 1,
        ..limits()
    });
    let expected = LimitData {
        limit: LimitKind::Requests,
        max: 1,
    };
    let outbound = a.request::<Read>(&3, &[]).unwrap();
    drain(&mut a);
    assert_eq!(
        refused(a.request::<Read>(&4, &[]), &ErrorCode::LimitExceeded).data_as(),
        Some(expected.clone())
    );
    let call = request(&mut a, br#"{"id":1,"method":"test/read","params":1}"#, 1);
    for id in 2..=65 {
        let wire = format!(r#"{{"id":{id},"method":"test/read","params":1}}"#);
        assert!(dispatch(&mut a, wire.as_bytes()).is_none());
    }
    let next = br#"{"id":66,"method":"test/read","params":1}"#;
    refused(
        a.dispatch(next, &routes(), |_, _, _| panic!()),
        &ErrorCode::WouldBlock,
    );
    response(&mut a, br#"{"id":1,"result":4}"#, outbound, 4);
    let failures = messages(&mut a);
    assert_eq!(failures.len(), 64);
    for (index, wire) in failures.iter().enumerate() {
        let reply: Failure = serde_json::from_str(wire).unwrap();
        assert_eq!(reply.id, index as u64 + 2);
        assert_eq!(reply.error.data_as(), Some(expected.clone()));
    }
    assert!(dispatch(&mut a, next).is_none());
    assert_eq!(error(&mut a).data_as(), Some(expected));
    a.reply(&call, &2u64).unwrap();
    step(&mut a, 1);
    assert!(!a.has_room());
    drain(&mut a);
    assert!(a.has_room());
}
