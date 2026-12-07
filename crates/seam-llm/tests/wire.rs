//! Exact wire forms, version-compatibility rules (`plans/areas/10-protocol.md`)
//! and provider-feature coverage (`plans/areas/15-models.md`, L1 to L25).

use seam_base::{Incarnation, NodeId, ThreadId};
use seam_llm::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, Message, Metadata, ModelRef, ProviderData, RawJson, Request,
    Role, StopReason, StreamEvent, SystemSection, TextBlock, Thinking, ThinkingBlock, ToolChoice,
    ToolResultBlock, ToolSpec, ToolUseBlock, Usage,
};
use serde::Serialize;

fn json<T: Serialize>(value: &T) -> String {
    match serde_json::to_string(value) {
        Ok(json) => json,
        Err(error) => panic!("{error}"),
    }
}

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> T {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{error}: {text}"),
    }
}

fn raw(text: &str) -> RawJson {
    match RawJson::from_text(text.to_owned()) {
        Ok(value) => value,
        Err(error) => panic!("{error}: {text}"),
    }
}

#[test]
fn model_ref_pinned_and_alias() {
    let pinned = ModelRef::new("openrouter", "anthropic/claude-sonnet-4-5");
    assert_eq!(
        json(&pinned),
        r#"{"provider":"openrouter","id":"anthropic/claude-sonnet-4-5"}"#
    );
    assert_eq!(pinned.to_string(), "openrouter/anthropic/claude-sonnet-4-5");
    assert_eq!(parse::<ModelRef>(&json(&pinned)), pinned);

    let alias = ModelRef::alias("glm-5.4");
    assert_eq!(json(&alias), r#"{"id":"glm-5.4"}"#);
    assert_eq!(alias.to_string(), "glm-5.4");
    assert_eq!(parse::<ModelRef>(&json(&alias)), alias);
}

#[test]
fn open_enums_have_stable_spellings() {
    assert_eq!(
        json(&FamilyId::KNOWN),
        r#"["anthropic_messages","openai_responses","openai_chat","google_gemini","faux"]"#
    );
    assert_eq!(json(&ImageDetail::KNOWN), r#"["auto","low","high"]"#);
    assert_eq!(json(&CacheTtl::KNOWN), r#"["1h"]"#);
    assert_eq!(
        json(&StopReason::KNOWN),
        r#"["end_turn","tool_use","max_tokens","stop_sequence","refusal","content_filter","overflow"]"#
    );
    assert_eq!(
        json(&ApiErrorCode::KNOWN),
        concat!(
            r#"["rate_limited","overloaded","authentication","permission_denied","not_found","#,
            r#""invalid_request","context_overflow","timeout","conflict","server","transport","#,
            r#""decode","budget_exceeded","cancelled"]"#
        )
    );
    assert_eq!(
        json(&Thinking::ALL),
        r#"["off","minimal","low","medium","high","xhigh","max"]"#
    );
    assert!(Thinking::Off < Thinking::Minimal);
    assert!(Thinking::Minimal < Thinking::Low);
    assert!(Thinking::Low < Thinking::Medium);
    assert!(Thinking::Medium < Thinking::High);
    assert!(Thinking::High < Thinking::Xhigh);
    assert!(Thinking::Xhigh < Thinking::Max);
}

#[test]
fn unknown_value_cannot_pose_as_known() {
    assert_eq!(FamilyId::from_wire("faux"), FamilyId::Faux);
    assert!(matches!(FamilyId::from_wire("Faux"), FamilyId::Unknown(_)));

    assert_eq!(StopReason::from_wire("overflow"), StopReason::Overflow);
    assert!(matches!(
        StopReason::from_wire("Overflow"),
        StopReason::Unknown(_)
    ));

    assert_eq!(
        ApiErrorCode::from_wire("budget_exceeded"),
        ApiErrorCode::BudgetExceeded
    );
    assert!(matches!(
        ApiErrorCode::from_wire("future_error"),
        ApiErrorCode::Unknown(_)
    ));

    assert_eq!(ImageDetail::from_wire("high"), ImageDetail::High);
    assert_eq!(CacheTtl::from_wire("1h"), CacheTtl::OneHour);
}

#[test]
fn minimal_request_defaults_match_constructor() {
    let minimal = r#"{"model":{"id":"glm-5.4"},"messages":[{"role":"user","content":[{"kind":"text","text":"hello"}]}]}"#;
    let parsed: Request = parse(minimal);
    let built = Request::new(
        ModelRef::alias("glm-5.4"),
        vec![Message::user_text("hello")],
    );
    assert_eq!(parsed, built);
    assert!(parsed.stream);
    assert_eq!(parsed.cache.breakpoints, CacheBreakpoints::SystemAndTools);
    assert!(!parsed.cache.one_off);
}

#[test]
fn full_request_with_tools_thinking_images_and_lineage() {
    let thread = ThreadId::new(NodeId(0xab), Incarnation(3), 17);
    let lineage = Lineage {
        provider: "anthropic".into(),
        model: "claude-sonnet-4-5".into(),
        account: Some("acct_primary".into()),
        prefix: Some(thread.to_string()),
    };
    let tool_schema = raw(r#"{"type":"object","properties":{"path":{"type":"string"}}}"#);
    let tool_input = raw(r#"{"path":"screenshot.png","limit":18446744073709551617}"#);
    let opaque = raw(r#"{"id":"rs_01","encrypted_content":"abc==","z":1.50}"#);

    let request = Request {
        model: ModelRef::new("anthropic", "claude-sonnet-4-5"),
        system: vec![SystemSection {
            name: "preamble".into(),
            text: "You are a helpful agent.".into(),
        }],
        messages: vec![
            Message::user(vec![
                Block::text("Inspect this screenshot."),
                Block::Image(ImageBlock {
                    media: "image/png".into(),
                    data: "iVBORw0KGgo=".into(),
                    detail: Some(ImageDetail::High),
                    provider_data: None,
                }),
            ]),
            Message::assistant(vec![
                Block::Thinking(ThinkingBlock {
                    text: "Let me inspect the attachment.".into(),
                    signature: Some("sig_123".into()),
                    provider_data: Some(ProviderData {
                        lineage: lineage.clone(),
                        opaque: Some(opaque.clone()),
                    }),
                }),
                Block::ToolUse(ToolUseBlock {
                    id: "call_1".into(),
                    name: "attachment_read".into(),
                    input: tool_input.clone(),
                    provider_data: Some(ProviderData {
                        lineage,
                        opaque: None,
                    }),
                }),
            ]),
            Message::user(vec![Block::ToolResult(ToolResultBlock {
                tool_use_id: "call_1".into(),
                content: vec![
                    Block::text("Attached image:"),
                    Block::image("image/png", "iVBORw0KGgo="),
                ],
                is_error: false,
                provider_data: None,
            })]),
        ],
        tools: vec![ToolSpec {
            name: "attachment_read".into(),
            description: "Read an attached file or image.".into(),
            parameters: tool_schema.clone(),
            strict: Some(true),
        }],
        tool_choice: Some(ToolChoice::Tool {
            name: "attachment_read".into(),
        }),
        thinking: Some(Thinking::High),
        max_tokens: Some(4096),
        stop: vec!["DONE".into()],
        temperature: Some(0.25),
        cache: CachePolicy {
            breakpoints: CacheBreakpoints::LastTurns { turns: 2 },
            ttl: Some(CacheTtl::OneHour),
            one_off: false,
            key: Some(thread.to_string()),
        },
        metadata: Metadata {
            thread: Some(thread),
            turn: Some("turn_1".into()),
            call: Some("call_0".into()),
        },
        stream: true,
    };

    let wire = json(&request);
    assert!(wire.contains(tool_schema.get()));
    assert!(wire.contains(tool_input.get()));
    assert!(wire.contains(opaque.get()));
    assert_eq!(parse::<Request>(&wire), request);
}

#[test]
fn stream_events_wire_shapes() {
    let usage = Usage {
        input: 1200,
        output: 340,
        cache_read: 900,
        cache_write: 100,
        reasoning: 150,
        cost: Some(Cost {
            input: 0.0036,
            output: 0.0051,
            cache_read: 0.00027,
            cache_write: 0.000375,
            total: 0.009345,
        }),
        known: true,
    };
    let error = ApiError::rate_limited("slow down")
        .with_status(429)
        .with_retry_after_ms(1500)
        .with_provider_code("rate_limit_error")
        .with_request_id("req_99")
        .with_details(raw(r#"{"window":60,"limit":18446744073709551617}"#));

    let events = vec![
        StreamEvent::Start {
            model: ModelRef::new("anthropic", "claude-sonnet-4-5-20250929"),
            request_id: Some("req_1".into()),
        },
        StreamEvent::ThinkingStart { index: 0 },
        StreamEvent::ThinkingDelta {
            index: 0,
            delta: "step 1".into(),
        },
        StreamEvent::ThinkingSignature {
            index: 0,
            delta: "sig_abc".into(),
        },
        StreamEvent::ThinkingEnd {
            index: 0,
            provider_data: Some(ProviderData {
                lineage: Lineage {
                    provider: "anthropic".into(),
                    model: "claude-sonnet-4-5-20250929".into(),
                    account: None,
                    prefix: None,
                },
                opaque: None,
            }),
        },
        StreamEvent::TextStart { index: 1 },
        StreamEvent::TextDelta {
            index: 1,
            delta: "hello".into(),
        },
        StreamEvent::TextEnd {
            index: 1,
            provider_data: None,
        },
        StreamEvent::ToolUseStart {
            index: 2,
            id: "call_1".into(),
            name: "read".into(),
        },
        StreamEvent::ToolInputDelta {
            index: 2,
            delta: r#"{"path":"a.rs"}"#.into(),
        },
        StreamEvent::ToolUseEnd {
            index: 2,
            provider_data: None,
        },
        StreamEvent::Usage(usage),
        StreamEvent::Stop {
            reason: StopReason::ToolUse,
        },
        StreamEvent::Error(error),
    ];

    for event in events {
        let wire = json(&event);
        assert_eq!(parse::<StreamEvent>(&wire), event, "{wire}");
    }

    assert_eq!(
        json(&StreamEvent::TextDelta {
            index: 0,
            delta: "hi".into(),
        }),
        r#"{"kind":"text_delta","index":0,"delta":"hi"}"#
    );
    assert_eq!(
        json(&StreamEvent::Stop {
            reason: StopReason::Overflow,
        }),
        r#"{"kind":"stop","reason":"overflow"}"#
    );
}

#[test]
fn done_and_usage_without_prices() {
    let usage = Usage {
        input: 100,
        output: 50,
        cache_read: 0,
        cache_write: 0,
        reasoning: 0,
        cost: None,
        known: false,
    };
    let wire =
        r#"{"input":100,"output":50,"cache_read":0,"cache_write":0,"reasoning":0,"known":false}"#;
    assert_eq!(json(&usage), wire);
    assert_eq!(parse::<Usage>(wire), usage);

    let done_wire = r#"{"raw_usage":{"input_tokens":100,"exact":1.50e+999},"stop_raw":"end_turn"}"#;
    let done: Done = parse(done_wire);
    assert_eq!(json(&done), done_wire);
    assert_eq!(done.stop_raw.as_deref(), Some("end_turn"));

    // `null` vs absent on `Done.raw_usage` stay distinct.
    let absent: Done = parse(r#"{}"#);
    let null: Done = parse(r#"{"raw_usage":null}"#);
    assert_eq!(absent.raw_usage, None);
    assert_eq!(null.raw_usage.as_ref().map(RawJson::get), Some("null"));
    assert_ne!(absent, null);
    assert_eq!(json(&null), r#"{"raw_usage":null}"#);
}

#[test]
fn api_error_constructors_cover_every_known_code() {
    let constructors: [fn(&'static str) -> ApiError; 14] = [
        ApiError::rate_limited,
        ApiError::overloaded,
        ApiError::authentication,
        ApiError::permission_denied,
        ApiError::not_found,
        ApiError::invalid_request,
        ApiError::context_overflow,
        ApiError::timeout,
        ApiError::conflict,
        ApiError::server,
        ApiError::transport,
        ApiError::decode,
        ApiError::budget_exceeded,
        ApiError::cancelled,
    ];
    let mut built: Vec<String> = constructors
        .iter()
        .map(|f| f("msg").code.to_string())
        .collect();
    let mut known: Vec<String> = ApiErrorCode::KNOWN
        .iter()
        .map(ToString::to_string)
        .collect();
    built.sort();
    known.sort();
    assert_eq!(built, known);

    let err = ApiError::budget_exceeded("subtree cap reached");
    assert_eq!(err.to_string(), "budget_exceeded: subtree cap reached");
    assert!(!err.retryable);
    assert!(ApiError::overloaded("busy").retryable);
}

/// Area 10 rule 2: unknown fields on structs and known tagged variants are
/// ignored; unknown string enum values, unknown tagged variants and `RawJson`
/// payloads are kept byte-for-byte.
#[test]
fn newer_version_payloads_do_not_break_older_build() {
    let request_wire = concat!(
        r#"{"model":{"provider":"future","id":"m-9","region":"eu"},"#,
        r#""messages":[{"role":"user","extra_msg":true,"content":["#,
        r#"{"kind":"text","text":"hi","annotations":[1,2]},"#,
        r#"{"kind":"audio","media":"audio/opus","samples":18446744073709551617,"scale":1.50e+999}"#,
        r#"]}],"#,
        r#""cache":{"breakpoints":{"kind":"system","v":2},"ttl":"24h","extra_cache":1},"#,
        r#""metadata":{"turn":"t1","extra_meta":true},"#,
        r#""future_top_level":{"a":1}}"#
    );
    let req: Request = parse(request_wire);
    assert_eq!(req.model, ModelRef::new("future", "m-9"));
    assert_eq!(req.cache.ttl, Some(CacheTtl::from_wire("24h")));
    assert_eq!(req.messages.len(), 1);
    assert_eq!(req.messages[0].role, Role::User);
    assert_eq!(
        req.messages[0].content[0],
        Block::Text(TextBlock {
            text: "hi".into(),
            provider_data: None,
        })
    );
    let Block::Unknown(ref unknown_block) = req.messages[0].content[1] else {
        panic!("expected unknown block");
    };
    assert_eq!(unknown_block.kind(), "audio");
    assert_eq!(
        unknown_block.raw().get(),
        r#"{"kind":"audio","media":"audio/opus","samples":18446744073709551617,"scale":1.50e+999}"#
    );
    // Re-serializing keeps the unknown block byte-for-byte.
    assert_eq!(
        json(&req.messages[0].content[1]),
        r#"{"kind":"audio","media":"audio/opus","samples":18446744073709551617,"scale":1.50e+999}"#
    );

    // Unknown stream event survives byte-for-byte, including huge numbers and formatting.
    let event_wire =
        r#"{ "kind" : "citation_delta", "big" : 18446744073709551617, "huge" : 1.50e+999 }"#;
    let event: StreamEvent = parse(event_wire);
    let StreamEvent::Unknown(ref unknown_event) = event else {
        panic!("expected unknown stream event");
    };
    assert_eq!(unknown_event.kind(), "citation_delta");
    assert_eq!(json(&event), event_wire);

    // Known stream event with extra fields ignores the extra fields and keeps unknown enum values.
    let stop: StreamEvent = parse(r#"{"kind":"stop","reason":"paused_by_policy","extra":1}"#);
    assert_eq!(
        stop,
        StreamEvent::Stop {
            reason: StopReason::from_wire("paused_by_policy"),
        }
    );
    assert_eq!(
        json(&stop),
        r#"{"kind":"stop","reason":"paused_by_policy"}"#
    );

    // Escaped known kind still routes to the known variant, never `Unknown`.
    let escaped: Block = parse(r#"{"kind":"te\u0078t","text":"hello"}"#);
    assert_eq!(escaped, Block::text("hello"));

    // `"kind"` does not have to appear first in either known or unknown objects.
    let reordered_known: Block = parse(r#"{"text":"hello","kind":"text"}"#);
    assert_eq!(reordered_known, Block::text("hello"));

    let reordered_unknown = r#"{"x":1,"kind":"future_event","y":1e400}"#;
    let parsed_unknown: StreamEvent = parse(reordered_unknown);
    let StreamEvent::Unknown(ref u) = parsed_unknown else {
        panic!("expected unknown stream event");
    };
    assert_eq!(u.kind(), "future_event");
    assert_eq!(json(&parsed_unknown), reordered_unknown);

    // Outer ASCII JSON whitespace is trimmed in `RawJson::from_text`, while non-JSON whitespace fails.
    assert_eq!(raw("  \n\t{\"a\":1}\r\n ").get(), r#"{"a":1}"#);
    assert!(RawJson::from_text("\u{00a0}1".to_owned()).is_err());
}

#[test]
fn raw_json_fields_keep_null_vs_absent_and_exact_bytes() {
    let raw_payload = r#"{ "b": 9007199254740993.0, "a": 1.50e+999, "a": "\u0041" }"#;

    // ApiError.details (both standalone and inside StreamEvent::Error).
    let err_wire = format!(
        r#"{{"code":"future_code","message":"m","retryable":false,"details":{raw_payload}}}"#
    );
    assert_eq!(json(&parse::<ApiError>(&err_wire)), err_wire);

    let event_wire = format!(
        r#"{{"kind":"error","code":"future_code","message":"m","retryable":false,"details":{raw_payload}}}"#
    );
    assert_eq!(json(&parse::<StreamEvent>(&event_wire)), event_wire);

    let absent_err: ApiError = parse(r#"{"code":"server","message":"m"}"#);
    let null_err: ApiError = parse(r#"{"code":"server","message":"m","details":null}"#);
    assert_eq!(absent_err.details, None);
    assert_eq!(null_err.details.as_ref().map(RawJson::get), Some("null"));
    assert_ne!(absent_err, null_err);

    // ProviderData.opaque null vs absent.
    let absent_pd: ProviderData = parse(r#"{"lineage":{"provider":"p","model":"m"}}"#);
    let null_pd: ProviderData = parse(r#"{"lineage":{"provider":"p","model":"m"},"opaque":null}"#);
    assert_eq!(absent_pd.opaque, None);
    assert_eq!(null_pd.opaque.as_ref().map(RawJson::get), Some("null"));
    assert_ne!(absent_pd, null_pd);

    // Decoded via from_str, from_slice, from_reader and &RawValue all keep exact bytes.
    #[derive(serde::Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        block: &'a serde_json::value::RawValue,
    }
    let block_wire = format!(r#"{{"kind":"tool_use","id":"c1","name":"t","input":{raw_payload}}}"#);
    let wrapped = format!(r#"{{"block":{block_wire}}}"#);
    let envelope: Envelope<'_> = match serde_json::from_str(&wrapped) {
        Ok(e) => e,
        Err(e) => panic!("{e}"),
    };
    let decoded = [
        serde_json::from_str::<Block>(&block_wire),
        serde_json::from_slice::<Block>(block_wire.as_bytes()),
        serde_json::from_reader::<_, Block>(block_wire.as_bytes()),
        <Block as serde::Deserialize>::deserialize(envelope.block),
    ];
    for result in decoded {
        let Ok(block) = result else {
            panic!("{result:?}");
        };
        assert_eq!(json(&block), block_wire);
    }
}

#[test]
fn non_finite_floats_are_refused_on_serialize() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut req = Request::new(ModelRef::alias("m"), vec![]);
        req.temperature = Some(bad);
        assert!(serde_json::to_string(&req).is_err(), "{bad}");

        let cost = Cost {
            input: bad,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total: 0.0,
        };
        assert!(serde_json::to_string(&cost).is_err(), "{bad}");

        let usage = Usage {
            cost: Some(cost),
            ..Usage::default()
        };
        assert!(serde_json::to_string(&usage).is_err(), "{bad}");
        assert!(
            serde_json::to_string(&StreamEvent::Usage(usage)).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn malformed_tagged_inputs_and_deep_nesting_fail_cleanly() {
    for bad in [
        "null",
        "42",
        "[]",
        r#""text""#,
        "{}",
        r#"{"kind":123}"#,
        r#"{"kind":"text"}"#,
        r#"{"kind":"text","text":"a","kind":"text"}"#,
        r#"{"kind":"tool_use","id":"1","name":"read"}"#,
    ] {
        assert!(serde_json::from_str::<Block>(bad).is_err(), "{bad}");
    }

    for bad in [
        "null",
        "{}",
        r#"{"kind":1}"#,
        r#"{"kind":"text_delta","index":0}"#,
        r#"{"kind":"stop","reason":"end_turn","kind":"stop"}"#,
        r#"{"kind":"usage","input":1}"#,
        r#"{"kind":"error","code":"server"}"#,
    ] {
        assert!(serde_json::from_str::<StreamEvent>(bad).is_err(), "{bad}");
    }

    // Deeply nested ToolResult exceeds serde_json's recursion limit without panicking.
    let mut deep = String::new();
    for _ in 0..200 {
        deep.push_str(r#"{"kind":"tool_result","tool_use_id":"c","content":["#);
    }
    deep.push_str(r#"{"kind":"text","text":"leaf"}"#);
    for _ in 0..200 {
        deep.push_str("]}");
    }
    assert!(serde_json::from_str::<Block>(&deep).is_err());
}
