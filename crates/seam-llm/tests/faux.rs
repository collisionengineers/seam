//! The fake provider through its public API (`plans/areas/15-models.md`, L2
//! "Done when"): a whole scripted conversation runs on `faux` alone, with no
//! network, no runtime and no sleep, and `cut_after` reproduces a mid-stream
//! cut the same way on every run. The fixtures are the conversations the
//! areas that test against the provider (14, 17, 18, the clients) start from.

use std::future::Future;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use seam_llm::faux::{Deltas, Faux, Script, ScriptError, Turn};
use seam_llm::{
    ApiError, ApiErrorCode, Block, Collected, Cost, Done, FamilyId, Message, ModelRef, Provider,
    RawJson, Request, ResponseStream, ResponseStreamExt, Role, StopReason, StreamEvent, Usage,
};

const GREETING: &str = include_str!("../fixtures/faux/greeting.json");
const TOOL_BATCH: &str = include_str!("../fixtures/faux/tool-batch.json");
const ERRORS: &str = include_str!("../fixtures/faux/errors.json");
const CUT: &str = include_str!("../fixtures/faux/cut.json");
const COMPACTION: &str = include_str!("../fixtures/faux/compaction.json");
const BUDGET: &str = include_str!("../fixtures/faux/budget.json");
const SLOW_STREAM: &str = include_str!("../fixtures/faux/slow-stream.json");

const FIXTURES: [(&str, &str); 7] = [
    ("greeting", GREETING),
    ("tool-batch", TOOL_BATCH),
    ("errors", ERRORS),
    ("cut", CUT),
    ("compaction", COMPACTION),
    ("budget", BUDGET),
    ("slow-stream", SLOW_STREAM),
];

fn model() -> ModelRef {
    ModelRef::new("faux", "faux-1")
}

fn ask(text: &str) -> Request {
    Request::new(model(), vec![Message::user_text(text)])
}

fn raw(json: &str) -> RawJson {
    match RawJson::from_text(json.to_owned()) {
        Ok(raw) => raw,
        Err(error) => panic!("{error}: {json}"),
    }
}

fn open(faux: &Faux, request: &Request) -> seam_llm::faux::FauxStream {
    match faux.open(request) {
        Ok(stream) => stream,
        Err(error) => panic!("refused: {error}"),
    }
}

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn start(ordinal: u64) -> StreamEvent {
    StreamEvent::Start {
        model: model(),
        request_id: Some(format!("faux-req-{ordinal}")),
    }
}

fn delta(index: u32, text: &str) -> StreamEvent {
    StreamEvent::TextDelta {
        index,
        delta: text.to_owned(),
    }
}

fn end(index: u32) -> StreamEvent {
    StreamEvent::TextEnd {
        index,
        provider_data: None,
    }
}

fn estimated(input: u64, output: u64) -> StreamEvent {
    StreamEvent::Usage(Usage {
        input,
        output,
        cache_read: 0,
        cache_write: 0,
        reasoning: 0,
        cost: None,
        known: true,
    })
}

fn stop(reason: StopReason) -> StreamEvent {
    StreamEvent::Stop { reason }
}

fn delta_thinking(index: u32, text: &str) -> StreamEvent {
    StreamEvent::ThinkingDelta {
        index,
        delta: text.to_owned(),
    }
}

/// Runs a future that is ready at the first poll, with no runtime: the waker
/// is a no-op, as in the loop's tests.
fn drive<F: Future>(future: F) -> F::Output {
    const POLLS: usize = 1_000;
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..POLLS {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
    panic!("a future did not complete in {POLLS} polls")
}

fn answer(faux: &Faux, request: &Request) -> Collected {
    drive(open(faux, request).collect())
}

fn kind(event: &StreamEvent) -> &'static str {
    match event {
        StreamEvent::Start { .. } => "start",
        StreamEvent::TextStart { .. } => "text_start",
        StreamEvent::TextDelta { .. } => "text_delta",
        StreamEvent::TextEnd { .. } => "text_end",
        StreamEvent::ThinkingStart { .. } => "thinking_start",
        StreamEvent::ThinkingDelta { .. } => "thinking_delta",
        StreamEvent::ThinkingSignature { .. } => "thinking_signature",
        StreamEvent::ThinkingEnd { .. } => "thinking_end",
        StreamEvent::ToolUseStart { .. } => "tool_use_start",
        StreamEvent::ToolInputDelta { .. } => "tool_input_delta",
        StreamEvent::ToolUseEnd { .. } => "tool_use_end",
        StreamEvent::Usage(_) => "usage",
        StreamEvent::Stop { .. } => "stop",
        StreamEvent::Error(_) => "error",
        StreamEvent::Unknown(_) => "unknown",
    }
}

fn kinds(events: &[StreamEvent]) -> Vec<&'static str> {
    events.iter().map(kind).collect()
}

/// The text of the `text_delta` events, put back together.
fn text(events: &[StreamEvent]) -> String {
    let mut text = String::new();
    for event in events {
        if let StreamEvent::TextDelta { delta, .. } = event {
            text.push_str(delta);
        }
    }
    text
}

/// The arguments of the tool call at `index`, put back together from its
/// `tool_input_delta` events, as the loop does.
fn input(events: &[StreamEvent], index: u32) -> String {
    let mut input = String::new();
    for event in events {
        if let StreamEvent::ToolInputDelta { index: i, delta } = event
            && *i == index
        {
            input.push_str(delta);
        }
    }
    input
}

fn usage(events: &[StreamEvent]) -> Option<Usage> {
    events.iter().find_map(|event| match event {
        StreamEvent::Usage(usage) => Some(*usage),
        _ => None,
    })
}

/// The schedule of a fresh stream: every event with the time it is due at.
fn schedule(faux: &Faux, request: &Request) -> Vec<(Duration, StreamEvent)> {
    let stream = open(faux, request);
    stream
        .pending()
        .map(|(at, event)| (at, event.clone()))
        .collect()
}

fn events_of(schedule: &[(Duration, StreamEvent)]) -> Vec<StreamEvent> {
    schedule.iter().map(|(_, event)| event.clone()).collect()
}

fn times_of(schedule: &[(Duration, StreamEvent)]) -> Vec<Duration> {
    schedule.iter().map(|(at, _)| *at).collect()
}

fn cost_total(usage: Option<Usage>) -> f64 {
    usage
        .and_then(|usage| usage.cost)
        .map_or(0.0, |cost| cost.total)
}

#[test]
fn a_text_turn_streams_start_text_usage_and_stop_in_order() {
    let request = ask("hello there");
    assert_eq!(
        schedule(&Faux::parse(GREETING).unwrap(), &request),
        vec![
            (ms(0), start(1)),
            (ms(0), StreamEvent::TextStart { index: 0 }),
            (ms(10), delta(0, "Hello! ")),
            (ms(20), delta(0, "How ")),
            (ms(30), delta(0, "can ")),
            (ms(40), delta(0, "I ")),
            (ms(50), delta(0, "help?")),
            (ms(50), end(0)),
            (ms(50), estimated(2, 5)),
            (ms(50), stop(StopReason::EndTurn)),
        ],
    );
    let faux = Faux::parse(GREETING).unwrap();
    let Collected { events, done } = answer(&faux, &request);
    assert_eq!(
        kinds(&events),
        [
            "start",
            "text_start",
            "text_delta",
            "text_delta",
            "text_delta",
            "text_delta",
            "text_delta",
            "text_end",
            "usage",
            "stop",
        ]
    );
    assert_eq!(text(&events), "Hello! How can I help?");
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));
    assert_eq!(
        done.raw_usage.map(|raw| raw.get().to_owned()),
        Some(
            r#"{"input":2,"output":5,"cache_read":0,"cache_write":0,"reasoning":0,"known":true}"#
                .to_owned()
        )
    );
    assert_eq!(faux.requests(), vec![request]);
    assert_eq!(faux.answered(), 1);
}

#[test]
fn slow_and_fast_stream_the_same_events_at_different_times() {
    let script = r#"{"turns":[
        {"match":"fast","reply":"one two three"},
        {"match":"slow","reply":"one two three","deltas":"slow"}
    ]}"#;
    let faux = Faux::parse(script).unwrap();
    assert_eq!(Deltas::Fast.interval(), ms(10));
    assert_eq!(Deltas::Slow.interval(), ms(100));
    let fast = schedule(&faux, &ask("fast"));
    let slow = schedule(&faux, &ask("slow"));
    assert_eq!(
        times_of(&fast),
        [ms(0), ms(0), ms(10), ms(20), ms(30), ms(30), ms(30), ms(30)]
    );
    assert_eq!(
        times_of(&slow),
        [
            ms(0),
            ms(0),
            ms(100),
            ms(200),
            ms(300),
            ms(300),
            ms(300),
            ms(300)
        ]
    );
    let (fast_events, slow_events) = (events_of(&fast), events_of(&slow));
    assert_eq!(fast_events[1..], slow_events[1..]);
}

#[test]
fn the_virtual_clock_is_read_through_next_due_and_never_waits() {
    let faux = Faux::parse(GREETING).unwrap();
    let mut stream = faux.open(&ask("go slow please")).unwrap();
    let mut seen = Vec::new();
    while let Some(at) = stream.next_due() {
        let (_, event) = stream.next_event().unwrap();
        seen.push((at, kind(&event)));
    }
    assert_eq!(
        seen,
        vec![
            (ms(0), "start"),
            (ms(0), "text_start"),
            (ms(100), "text_delta"),
            (ms(200), "text_delta"),
            (ms(300), "text_delta"),
            (ms(400), "text_delta"),
            (ms(500), "text_delta"),
            (ms(600), "text_delta"),
            (ms(700), "text_delta"),
            (ms(800), "text_delta"),
            (ms(900), "text_delta"),
            (ms(900), "text_end"),
            (ms(900), "usage"),
            (ms(900), "stop"),
        ]
    );
    assert_eq!(stream.next_due(), None);
    assert_eq!(
        stream.done().and_then(|done| done.stop_raw.clone()),
        Some("end_turn".to_owned())
    );
    // Once ended, a stream answers `None` for good and keeps its `Done`.
    assert_eq!(drive(stream.next()), None);
    assert_eq!(drive(stream.collect()).events, Vec::<StreamEvent>::new());
}

#[test]
fn thinking_streams_before_the_text() {
    let faux = Faux::parse(GREETING).unwrap();
    let Collected { events, done } = answer(&faux, &ask("let me think"));
    let mut expected = vec!["start", "thinking_start"];
    expected.extend(vec!["thinking_delta"; 8]);
    expected.extend(["thinking_end", "text_start"]);
    expected.extend(vec!["text_delta"; 6]);
    expected.extend(["text_end", "usage", "stop"]);
    assert_eq!(kinds(&events), expected);
    assert_eq!(events[1], StreamEvent::ThinkingStart { index: 0 });
    let mut thought = String::new();
    for event in &events {
        if let StreamEvent::ThinkingDelta { delta, .. } = event {
            thought.push_str(delta);
        }
    }
    assert_eq!(thought, "The person wants to see a thought first.");
    assert_eq!(events[9], delta_thinking(0, "first."));
    assert_eq!(
        events[10],
        StreamEvent::ThinkingEnd {
            index: 0,
            provider_data: None
        }
    );
    assert_eq!(events[11], StreamEvent::TextStart { index: 1 });
    assert_eq!(text(&events), "Here is the answer, after thinking.");
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));
}

#[test]
fn the_fallback_answers_what_no_other_turn_matches_and_a_gap_is_loud() {
    let faux = Faux::parse(GREETING).unwrap();
    let Collected { events, .. } = answer(&faux, &ask("nothing here matches"));
    assert_eq!(
        text(&events),
        "I did not understand that. Try `hello`, `slow` or `think`."
    );
    assert_eq!(
        faux.turn_for("nothing").unwrap().reply.as_deref(),
        Some("I did not understand that. Try `hello`, `slow` or `think`.")
    );

    let gapped = Faux::parse(r#"{"turns":[{"match":"^a","reply":"x"}]}"#).unwrap();
    let error = gapped.open(&ask("b")).unwrap_err();
    assert_eq!(error.code, ApiErrorCode::InvalidRequest);
    assert!(
        error.message.contains("`b`: add a turn for it"),
        "{}",
        error.message
    );
    assert_eq!(gapped.answered(), 0);
    assert_eq!(gapped.requests(), vec![ask("b")]);
}

#[test]
fn a_regular_expression_matches_the_last_user_text() {
    let script = r#"{"turns":[
        {"match":"^Paris$","reply":"anchored"},
        {"match":"(?i)paris|rome","reply":"either"},
        {"match":"^$","reply":"empty"},
        {"match":"degrees\\nand clear$","reply":"joined"},
        {"reply":"fallback"}
    ]}"#;
    let faux = Faux::parse(script).unwrap();
    assert_eq!(text(&answer(&faux, &ask("Paris")).events), "anchored");
    assert_eq!(
        text(&answer(&faux, &ask("in PARIS today")).events),
        "either"
    );
    assert_eq!(text(&answer(&faux, &ask("rome")).events), "either");
    assert_eq!(text(&answer(&faux, &ask("")).events), "empty");
    assert_eq!(
        text(&answer(&faux, &ask("unanchored Paris")).events),
        "either"
    );

    // Once the loop answers a tool call, the last user text is the tool
    // results: their text blocks in order, inside nested results too, joined
    // with line breaks.
    let results = Request::new(
        model(),
        vec![
            Message::user_text("weather?"),
            Message::assistant(vec![Block::tool_use(
                "c",
                "weather",
                raw(r#"{"city":"Paris"}"#),
            )]),
            Message::assistant_text("an assistant message after the results is not matched"),
            Message::user(vec![Block::tool_result(
                "c",
                vec![
                    Block::text("It is 15 degrees"),
                    Block::tool_result("d", vec![Block::text("and clear")], false),
                ],
                false,
            )]),
            Message::assistant_text("last"),
        ],
    );
    assert_eq!(text(&answer(&faux, &results).events), "joined");
    let last = results.messages.last().unwrap();
    assert_eq!(last.role, Role::Assistant);
    let without_user = Request::new(model(), vec![Message::assistant_text("only")]);
    assert_eq!(text(&answer(&faux, &without_user).events), "empty");
}

#[test]
fn a_tool_batch_streams_every_call_and_ends_with_tool_use() {
    let faux = Faux::parse(TOOL_BATCH).unwrap();
    let request = ask("What is the weather in Paris, and the time?");
    let Collected { events, done } = answer(&faux, &request);
    let expected = vec![
        "start",
        "thinking_start",
        "thinking_delta",
        "thinking_delta",
        "thinking_delta",
        "thinking_delta",
        "thinking_delta",
        "thinking_end",
        "tool_use_start",
        "tool_input_delta",
        "tool_input_delta",
        "tool_use_end",
        "tool_use_start",
        "tool_input_delta",
        "tool_use_end",
        "usage",
        "stop",
    ];
    assert_eq!(kinds(&events), expected);
    assert_eq!(
        events[7],
        StreamEvent::ThinkingEnd {
            index: 0,
            provider_data: None
        }
    );
    assert_eq!(
        events[8],
        StreamEvent::ToolUseStart {
            index: 1,
            id: "faux-call-1-0".to_owned(),
            name: "weather".to_owned(),
        }
    );
    // The input arrives exactly as written, in pieces of at most 16 characters.
    assert_eq!(
        events[9..11]
            .iter()
            .map(|event| match event {
                StreamEvent::ToolInputDelta { delta, .. } => delta.as_str(),
                _ => "",
            })
            .collect::<Vec<_>>(),
        [r#"{"city": "Paris""#, "}"]
    );
    assert_eq!(input(&events, 1), r#"{"city": "Paris"}"#);
    assert_eq!(
        events[11],
        StreamEvent::ToolUseEnd {
            index: 1,
            provider_data: None
        }
    );
    assert_eq!(
        events[12],
        StreamEvent::ToolUseStart {
            index: 2,
            id: "faux-call-1-1".to_owned(),
            name: "clock".to_owned(),
        }
    );
    assert_eq!(input(&events, 2), "{}");
    assert_eq!(
        events[14],
        StreamEvent::ToolUseEnd {
            index: 2,
            provider_data: None
        }
    );
    assert_eq!(
        usage(&events),
        Some(Usage {
            input: 120,
            output: 40,
            cache_read: 0,
            cache_write: 0,
            reasoning: 12,
            cost: None,
            known: true,
        })
    );
    assert_eq!(events.last(), Some(&stop(StopReason::ToolUse)));
    assert_eq!(done.stop_raw.as_deref(), Some("tool_use"));
    assert_eq!(
        done.raw_usage.map(|raw| raw.get().to_owned()),
        Some(
            r#"{"input":120,"output":40,"cache_read":0,"cache_write":0,"reasoning":12,"known":true}"#
                .to_owned()
        )
    );
}

#[test]
fn a_whole_conversation_runs_on_faux_alone_through_the_provider_trait() {
    // The loop's side of the conversation: it builds each request from the
    // history so far, streams the answer, runs the tools, and asks again.
    let faux = Faux::parse(TOOL_BATCH).unwrap();
    let provider: &dyn Provider = &faux;
    assert_eq!(provider.family(), FamilyId::Faux);
    let mut history = vec![Message::user_text(
        "What is the weather in Paris, and the time?",
    )];
    let first = Request::new(model(), history.clone());

    let mut stream = drive(provider.stream(&first)).unwrap();
    assert!(stream.done().is_none());
    let mut call_ids = Vec::new();
    let mut answer_events = Vec::new();
    while let Some(event) = drive(stream.next()) {
        if let StreamEvent::ToolUseStart { id, .. } = &event {
            call_ids.push(id.clone());
        }
        answer_events.push(event);
    }
    assert_eq!(call_ids, ["faux-call-1-0", "faux-call-1-1"]);
    assert_eq!(answer_events.last(), Some(&stop(StopReason::ToolUse)));
    let assistant = Message::assistant(vec![
        Block::tool_use("faux-call-1-0", "weather", raw(&input(&answer_events, 1))),
        Block::tool_use("faux-call-1-1", "clock", raw(&input(&answer_events, 2))),
    ]);
    let results = Message::user(vec![
        Block::tool_result(
            "faux-call-1-0",
            vec![Block::text("15 degrees, clear")],
            false,
        ),
        Block::tool_result("faux-call-1-1", vec![Block::text("10:00")], false),
    ]);
    history.push(assistant);
    history.push(results);
    let second = Request::new(model(), history);

    let mut stream = drive(provider.stream(&second)).unwrap();
    let mut text = String::new();
    while let Some(event) = drive(stream.next()) {
        if let StreamEvent::TextDelta { delta, .. } = event {
            text.push_str(&delta);
        }
    }
    assert_eq!(
        text,
        "In Paris it is 15 degrees and clear, and the time is 10:00."
    );
    assert_eq!(stream.done().unwrap().stop_raw.as_deref(), Some("end_turn"));

    // What the provider was asked is what the loop built, in order.
    assert_eq!(faux.requests(), vec![first, second]);
    assert_eq!(faux.answered(), 2);
    assert_eq!(
        faux.turn_for("15 degrees, clear\n10:00")
            .unwrap()
            .reply
            .as_deref(),
        Some("In Paris it is 15 degrees and clear, and the time is 10:00.")
    );
}

#[test]
fn an_interrupted_answer_is_dropped_and_the_conversation_goes_on() {
    // The loop interrupts mid-stream by dropping the stream. Nothing is
    // spent that should not be, and the next request is answered as if
    // nothing had happened.
    let faux = Faux::parse(GREETING).unwrap();
    let provider: &dyn Provider = &faux;
    let mut stream = drive(provider.stream(&ask("make it slow"))).unwrap();
    let mut taken = Vec::new();
    for _ in 0..3 {
        taken.push(drive(stream.next()).unwrap());
    }
    assert_eq!(kinds(&taken), ["start", "text_start", "text_delta"]);
    drop(stream);

    let Collected { events, done } = answer(&faux, &ask("hello again"));
    assert_eq!(text(&events), "Hello! How can I help?");
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));
    // The slow turn is not `once`: asked again, it answers again, from the
    // start, with the next request id.
    let again = schedule(&faux, &ask("make it slow"));
    assert_eq!(again[0], (ms(0), start(3)));
    assert_eq!(again[2], (ms(100), delta(0, "This ")));
    assert_eq!(faux.answered(), 3);
    assert_eq!(
        faux.requests(),
        vec![ask("make it slow"), ask("hello again"), ask("make it slow")]
    );
}

#[test]
fn errors_refuse_the_request_before_any_event() {
    let faux = Faux::parse(ERRORS).unwrap();
    let refused = |text: &str| faux.open(&ask(text)).unwrap_err();

    let rate = refused("rate limit me");
    assert_eq!(rate.code, ApiErrorCode::RateLimited);
    assert_eq!(rate.status, Some(429));
    assert!(rate.retryable);
    assert_eq!(rate.retry_after_ms, Some(1200));
    assert_eq!(rate.request_id.as_deref(), Some("faux-req-1"));
    assert_eq!(rate.message, "faux: status 429");
    // A `once` error is spent: the retry reaches the next turn.
    let Collected { events, .. } = answer(&faux, &ask("rate limit me"));
    assert_eq!(text(&events), "The second attempt went through.");
    assert_eq!(events[0], start(2));

    let overload = refused("overload please");
    assert_eq!(overload.code, ApiErrorCode::Overloaded);
    assert_eq!(overload.status, Some(529));
    assert!(overload.retryable);
    assert_eq!(overload.retry_after_ms, Some(500));
    assert_eq!(overload.provider_code.as_deref(), Some("overloaded_error"));
    assert_eq!(overload.request_id.as_deref(), Some("faux-req-3"));

    let denied = refused("denied");
    assert_eq!(denied.code, ApiErrorCode::Authentication);
    assert_eq!(denied.status, Some(401));
    assert!(!denied.retryable);
    assert_eq!(denied.provider_code, None);

    let too_long = refused("too long");
    assert_eq!(too_long.code, ApiErrorCode::ContextOverflow);
    assert_eq!(too_long.status, Some(400));
    assert!(!too_long.retryable);
    assert_eq!(
        too_long.message,
        "prompt is too long: 250000 tokens > 200000 maximum"
    );

    let budget = refused("budget spent");
    assert_eq!(budget.code, ApiErrorCode::BudgetExceeded);
    assert_eq!(budget.status, Some(402));
    assert!(!budget.retryable);

    // Refusals are answers: each has its request id, and each is counted.
    assert_eq!(faux.answered(), 6);
    assert_eq!(faux.requests().len(), 6);
    assert_eq!(
        text(&answer(&faux, &ask("anything else")).events),
        "No error here."
    );
}

#[test]
fn an_error_after_content_ends_the_stream_with_an_error_event() {
    let faux = Faux::parse(ERRORS).unwrap();
    let Collected { events, done } = answer(&faux, &ask("half an answer"));
    assert_eq!(
        kinds(&events),
        [
            "start",
            "text_start",
            "text_delta",
            "text_delta",
            "text_delta",
            "text_delta",
            "text_end",
            "error",
        ]
    );
    assert_eq!(text(&events), "This answer stops halfway");
    assert_eq!(
        events.last(),
        Some(&StreamEvent::Error(
            ApiError::server("internal_error")
                .with_status(500)
                .with_request_id("faux-req-1")
        ))
    );
    // No usage and no stop: the stream did not complete.
    assert_eq!(usage(&events), None);
    assert_eq!(done, Done::default());
}

#[test]
fn cut_after_reproduces_a_mid_stream_cut_deterministically() {
    let script = r#"{"turns":[{"match":"^cut","reply":"one two three four five"}]}"#;
    let uncut = schedule(&Faux::parse(script).unwrap(), &ask("cut"));
    let uncut_events = events_of(&uncut);
    assert_eq!(uncut_events.len(), 10);
    for n in 0..=11u32 {
        let cut = format!(
            r#"{{"turns":[{{"match":"^cut","reply":"one two three four five","cut_after":{n}}}]}}"#
        );
        let first = schedule(&Faux::parse(&cut).unwrap(), &ask("cut"));
        let second = schedule(&Faux::parse(&cut).unwrap(), &ask("cut"));
        assert_eq!(first, second, "cut_after {n} differs between two runs");
        let events = events_of(&first);
        let kept = n as usize;
        if kept >= uncut_events.len() {
            assert_eq!(events, uncut_events, "cut_after {n} cuts nothing");
            assert_eq!(times_of(&first), times_of(&uncut));
            continue;
        }
        assert_eq!(events.len(), kept + 1, "cut_after {n}");
        assert_eq!(
            events[..kept],
            uncut_events[..kept],
            "cut_after {n} keeps the first n"
        );
        assert_eq!(
            events.last(),
            Some(&StreamEvent::Error(
                ApiError::transport(format!("faux: the stream was cut after {n} events"))
                    .with_request_id("faux-req-1")
            )),
            "cut_after {n}"
        );
        // The cut is due when the last kept event was: nothing waits after it.
        let last_kept = kept
            .checked_sub(1)
            .map_or(Duration::ZERO, |i| times_of(&uncut)[i]);
        assert_eq!(times_of(&first)[kept], last_kept, "cut_after {n}");
        // The usage is the ninth event and the stop the tenth: a cut before
        // them loses them, a cut after the usage keeps it.
        assert_eq!(usage(&events).is_some(), kept >= 9, "cut_after {n}");
        assert!(
            !kinds(&events).contains(&"stop"),
            "cut_after {n} has no stop"
        );
    }
    // cut_after 0: the connection drops before the first event.
    let zero = schedule(
        &Faux::parse(CUT.replace("5", "0").as_str()).unwrap(),
        &ask("cut"),
    );
    assert_eq!(
        events_of(&zero),
        [StreamEvent::Error(
            ApiError::transport("faux: the stream was cut after 0 events")
                .with_request_id("faux-req-1")
        )]
    );
    // The end of a cut stream, through the trait, is an empty `Done`.
    let cut_five = Faux::parse(CUT).unwrap();
    let Collected { events, done } = answer(&cut_five, &ask("cut it"));
    assert_eq!(
        kinds(&events),
        [
            "start",
            "text_start",
            "text_delta",
            "text_delta",
            "text_delta",
            "error"
        ]
    );
    assert_eq!(done, Done::default());
    // The loop retries after the cut and gets the next turn.
    let Collected { events, done } = answer(&cut_five, &ask("cut it"));
    assert_eq!(text(&events), "The retry completed.");
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));
}

#[test]
fn the_same_script_gives_the_same_sequence_whatever_the_polling() {
    // Two answers on one provider at once, polled in bursts of different
    // sizes, give the events a sequential run gives: the sequence depends on
    // the script and the requests, on nothing else.
    let faux = Faux::parse(SLOW_STREAM).unwrap();
    let mut left = faux.open(&ask("first")).unwrap();
    let mut right = faux.open(&ask("second")).unwrap();
    let noop = Context::from_waker(Waker::noop());
    let mut context = noop;
    let (mut left_events, mut right_events) = (Vec::new(), Vec::new());
    loop {
        let mut progressed = false;
        for _ in 0..1 {
            if let Poll::Ready(Some(event)) = ResponseStream::poll_next(&mut left, &mut context) {
                left_events.push(event);
                progressed = true;
            }
        }
        for _ in 0..3 {
            if let Poll::Ready(Some(event)) = ResponseStream::poll_next(&mut right, &mut context) {
                right_events.push(event);
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
    let sequential_left = answer(&faux, &ask("first")).events;
    let sequential_right = answer(&faux, &ask("second")).events;
    assert_eq!(left_events.len(), sequential_left.len());
    assert_eq!(kinds(&left_events), kinds(&sequential_left));
    assert_eq!(text(&left_events), text(&sequential_left));
    assert_eq!(kinds(&right_events), kinds(&sequential_right));
    assert_eq!(text(&right_events), text(&sequential_right));
    assert_eq!(left_events[0], start(1));
    assert_eq!(sequential_left[0], start(3));
    assert_eq!(sequential_right[0], start(4));
    assert_eq!(faux.answered(), 4);
}

#[test]
fn usage_is_scripted_or_estimated_and_cost_is_never_invented() {
    let faux = Faux::parse(BUDGET).unwrap();
    let Collected { events, done } = answer(&faux, &ask("summarize both chapters"));
    let reported = usage(&events).unwrap();
    assert_eq!(
        reported,
        Usage {
            input: 1000,
            output: 200,
            cache_read: 0,
            cache_write: 0,
            reasoning: 0,
            cost: Some(Cost {
                input: 0.003,
                output: 0.006,
                cache_read: 0.0,
                cache_write: 0.0,
                total: 0.009,
            }),
            known: true,
        }
    );
    assert_eq!(
        done.raw_usage.map(|raw| raw.get().to_owned()),
        Some(
            r#"{"input":1000,"output":200,"cache_read":0,"cache_write":0,"reasoning":0,"cost":{"input":0.003,"output":0.006,"cache_read":0.0,"cache_write":0.0,"total":0.009},"known":true}"#
                .to_owned()
        )
    );
    assert_eq!(done.stop_raw.as_deref(), Some("tool_use"));

    // A turn with a cost but only a total: the components default to zero.
    let total_only =
        Faux::parse(r#"{"turns":[{"reply":"x","usage":{"input":10,"cost":{"total":0.5}}}]}"#)
            .unwrap();
    let reported = usage(&answer(&total_only, &ask("any")).events).unwrap();
    assert_eq!(reported.cost.map(|cost| cost.total), Some(0.5));
    assert_eq!(reported.cost.map(|cost| cost.input), Some(0.0));
}

#[test]
fn a_lead_and_two_workers_share_one_provider_and_their_costs_sum() {
    // Area 17's shape: a lead spawns two workers in one answer, each worker
    // asks on the same provider, and a budget sums what each answer cost.
    let faux = Faux::parse(BUDGET).unwrap();
    let mut spent = 0.0;

    let lead = answer(&faux, &ask("summarize both chapters"));
    let names: Vec<&str> = lead
        .events
        .iter()
        .filter_map(|event| match event {
            StreamEvent::ToolUseStart { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["spawn", "spawn"]);
    assert_eq!(input(&lead.events, 1), r#"{"task": "summarize chapter 1"}"#);
    assert_eq!(input(&lead.events, 2), r#"{"task": "summarize chapter 2"}"#);
    assert_eq!(lead.events.last(), Some(&stop(StopReason::ToolUse)));
    spent += cost_total(usage(&lead.events));

    // Each worker's first message is its task.
    let first = answer(&faux, &ask("summarize chapter 1"));
    assert_eq!(text(&first.events), "Chapter 1 summary.");
    assert_eq!(
        usage(&first.events).map(|usage| usage.cache_read),
        Some(4000)
    );
    spent += cost_total(usage(&first.events));
    let second = answer(&faux, &ask("summarize chapter 2"));
    assert_eq!(text(&second.events), "Chapter 2 summary.");
    spent += cost_total(usage(&second.events));
    assert!((spent - 0.0865).abs() < 1e-9, "{spent}");

    // The workers' answers come back to the lead as its last user text.
    let lead_again = Request::new(
        model(),
        vec![
            Message::user_text("summarize both chapters"),
            Message::user_text("Chapter 1 summary.\nChapter 2 summary."),
        ],
    );
    let Collected { events, done } = answer(&faux, &lead_again);
    assert_eq!(text(&events), "Both chapters are summarised.");
    let reported = usage(&events).unwrap();
    assert!(!reported.known);
    assert_eq!(reported.cost, None);
    assert_eq!(
        done.raw_usage.map(|raw| raw.get().to_owned()),
        Some(
            r#"{"input":0,"output":0,"cache_read":0,"cache_write":0,"reasoning":0,"known":false}"#
                .to_owned()
        )
    );
    // An estimate has no cost either.
    assert_eq!(cost_total(usage(&answer(&faux, &lead_again).events)), 0.0);
    assert_eq!(faux.answered(), 5);
}

#[test]
fn overflow_then_success_after_compaction() {
    let faux = Faux::parse(COMPACTION).unwrap();
    let Collected { events, done } = answer(&faux, &ask("long document please"));
    assert_eq!(
        kinds(&events),
        ["start", "text_start", "text_end", "usage", "stop"]
    );
    assert_eq!(events.last(), Some(&stop(StopReason::Overflow)));
    assert_eq!(done.stop_raw.as_deref(), Some("overflow"));
    // The loop compacts and asks again: the same last user text reaches the
    // next turn.
    let Collected { events, done } = answer(&faux, &ask("long document please"));
    assert_eq!(
        text(&events),
        "After compaction: the long document is about persistence."
    );
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));
}

#[test]
fn the_stop_reason_is_the_scripts_even_one_this_build_does_not_know() {
    let script = r#"{"turns":[
        {"match":"max","reply":"cut short","stop":"max_tokens"},
        {"match":"refuse","reply":"","stop":"refusal"},
        {"match":"pause","reply":"back soon","stop":"pause"}
    ]}"#;
    let faux = Faux::parse(script).unwrap();
    assert_eq!(
        answer(&faux, &ask("max")).events.last(),
        Some(&stop(StopReason::MaxTokens))
    );
    assert_eq!(
        answer(&faux, &ask("refuse")).events.last(),
        Some(&stop(StopReason::Refusal))
    );
    let Collected { events, done } = answer(&faux, &ask("pause"));
    assert_eq!(events.last(), Some(&stop(StopReason::from_wire("pause"))));
    assert_eq!(done.stop_raw.as_deref(), Some("pause"));
}

#[test]
fn a_custom_call_id_and_a_case_insensitive_or_empty_match() {
    let script = r#"{"turns":[
        {"match":"(?i)HELLO","tool_calls":[{"id":"call_mine","name":"tool","input":{"a":1}}]}
    ]}"#;
    let faux = Faux::parse(script).unwrap();
    let events = answer(&faux, &ask("hello")).events;
    assert_eq!(
        events[1],
        StreamEvent::ToolUseStart {
            index: 0,
            id: "call_mine".to_owned(),
            name: "tool".to_owned(),
        }
    );
    assert_eq!(input(&events, 0), r#"{"a":1}"#);
    assert_eq!(events.last(), Some(&stop(StopReason::ToolUse)));
}

#[test]
fn every_fixture_parses_round_trips_and_streams_through_the_provider_trait() {
    for (name, json) in FIXTURES {
        let script = Script::parse(json).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(!script.turns.is_empty(), "{name} has no turns");
        assert_eq!(
            Script::parse(&script.to_json().unwrap()).unwrap(),
            script,
            "{name}"
        );
        let faux = Faux::new(script.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
        let provider: Box<dyn Provider> = Box::new(faux);
        assert_eq!(provider.family(), FamilyId::Faux);
        // The first turn answers a request through the boxed trait, with the
        // no-op waker and no runtime: its pattern's own text is asked.
        let probe = script.turns[0]
            .pattern
            .as_deref()
            .unwrap_or("anything")
            .trim_start_matches('^');
        let result = provider.stream(&ask(probe));
        if name == "errors" {
            // Its first turn is a 429: refused before any event.
            let Err(error) = drive(result) else {
                panic!("{name}: its first turn refuses the request")
            };
            assert_eq!(error.status, Some(429));
            continue;
        }
        let collected = drive(drive(result).unwrap().collect());
        assert_eq!(collected.events.first(), Some(&start(1)), "{name}");
        // Only the cut fixture's first answer is cut, and so ends with no
        // terminal metadata.
        assert_eq!(collected.done == Done::default(), name == "cut", "{name}");
    }
}

#[test]
fn script_errors_name_the_turn_and_the_cause() {
    let cases: [(&str, &str); 8] = [
        (
            r#"{"turns":[{"reply":"ok"},{"match":"(","reply":"x"}]}"#,
            "turns[1]: `match` does not compile, `(`",
        ),
        (
            r#"{"turns":[{"reply":"ok"},{"match":"a"}]}"#,
            "turns[1] does nothing",
        ),
        (
            r#"{"turns":[{"reply":"x","stop":"tool_use"}]}"#,
            "turns[0] stops with `tool_use` but calls no tool",
        ),
        (
            r#"{"turns":[{"tool_calls":[{"name":"t"}],"stop":"end_turn"}]}"#,
            "turns[0] calls tools and stops with `end_turn`",
        ),
        (
            r#"{"turns":[{"reply":"x","error":{"kind":"status","status":500},"stop":"max_tokens"}]}"#,
            "turns[0] has an error and a stop reason",
        ),
        (
            r#"{"turns":[{"error":{"kind":"status","status":200}}]}"#,
            "turns[0] has status 200: a scripted status is 400 to 599",
        ),
        (
            r#"{"turns":[{"reply":"x","delta":"slow"}]}"#,
            "unknown field `delta`",
        ),
        ("not json", "faux script:"),
    ];
    for (json, expected) in cases {
        let error = Faux::parse(json).unwrap_err();
        let text = error.to_string();
        assert!(text.contains(expected), "{json}: {text}");
        assert!(text.starts_with("faux script:"), "{text}");
    }
    let nested = Faux::parse(r#"{"turns":{}}"#).unwrap_err();
    assert!(matches!(nested, ScriptError::Json(_)), "{nested:?}");
    // A code this build does not know is an open enum's value: carried as is.
    let open = Faux::parse(r#"{"turns":[{"error":{"kind":"status","status":429,"code":"nope"}}]}"#)
        .unwrap();
    assert_eq!(
        open.open(&ask("x")).unwrap_err().code,
        ApiErrorCode::from_wire("nope")
    );
}

#[test]
fn a_script_built_in_code_plays_like_one_read_from_a_file() {
    let turn = Turn {
        reply: Some("Built in code.".to_owned()),
        deltas: Deltas::Slow,
        ..Turn::default()
    };
    let script = Script { turns: vec![turn] };
    let faux = Faux::new(script).unwrap();
    assert_eq!(
        text(&answer(&faux, &ask("anything")).events),
        "Built in code."
    );
    assert_eq!(
        schedule(&faux, &ask("anything"))[2].0,
        Deltas::Slow.interval()
    );
}
