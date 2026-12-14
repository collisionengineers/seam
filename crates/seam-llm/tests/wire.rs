//! Exact wire forms, version-compatibility rules (`plans/areas/10-protocol.md`)
//! and provider-feature coverage (`plans/areas/15-models.md`, L1 to L25).

use seam_base::{Incarnation, NodeId, ThreadId};
use seam_llm::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, MAX_BLOCK_DEPTH, Message, Metadata, ModelRef, Provenance,
    ProviderData, RawJson, Request, Role, StopReason, StreamEvent, SystemSection, TextBlock,
    Thinking, ThinkingBlock, ToolChoice, ToolResultBlock, ToolSpec, ToolUseBlock, Usage,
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
        family: FamilyId::AnthropicMessages,
        provider: "anthropic".into(),
        model: "claude-sonnet-4-5".into(),
        account: "acct_primary".into(),
        prefix: thread.to_string(),
    };
    let tool_schema = raw(r#"{"type":"object","properties":{"path":{"type":"string"}}}"#);
    let tool_input = raw(r#"{"path":"screenshot.png","limit":18446744073709551617}"#);
    let opaque = raw(r#"{"id":"rs_01","encrypted_content":"abc==","z":1.50}"#);

    let request = Request {
        requires: Vec::new(),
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
                Block::thinking_replayable(
                    "Let me inspect the attachment.",
                    Some("sig_123".into()),
                    ProviderData {
                        lineage: lineage.clone(),
                        opaque: Some(opaque.clone()),
                    },
                ),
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
                name: Some("attachment_read".into()),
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
                    family: FamilyId::AnthropicMessages,
                    provider: "anthropic".into(),
                    model: "claude-sonnet-4-5-20250929".into(),
                    account: "acct".into(),
                    prefix: "prefix".into(),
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
    let absent_pd: ProviderData = parse(
        r#"{"lineage":{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"}}"#,
    );
    let null_pd: ProviderData = parse(
        r#"{"lineage":{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"},"opaque":null}"#,
    );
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

// ---- Rulings R2, R3, R4, R5, R6, R7 on the first reviews ----

const LINEAGE_WIRE: &str =
    r#"{"family":"anthropic_messages","provider":"p","model":"m","account":"a","prefix":"x"}"#;

fn lineage_value() -> Lineage {
    Lineage {
        family: FamilyId::AnthropicMessages,
        provider: "p".into(),
        model: "m".into(),
        account: "a".into(),
        prefix: "x".into(),
    }
}

/// R2 (GPT 3): an unknown field with a number no `f64` holds is skipped, not
/// parsed, in every known tagged variant and every struct, and the request
/// still decodes.
#[test]
fn unknown_fields_with_huge_numbers_never_refuse_a_known_shape() {
    let future = r#""future":1e400,"deep":{"n":18446744073709551617,"x":[1.50e+999]}"#;
    let wire = format!(
        concat!(
            r#"{{"model":{{"id":"m",{f}}},"#,
            r#""messages":[{{"role":"user",{f},"content":["#,
            r#"{{"kind":"text","text":"t",{f}}},"#,
            r#"{{"kind":"tool_result","tool_use_id":"c","content":[{{"kind":"text","text":"x",{f}}}],{f}}}"#,
            r#"]}}],"#,
            r#""tool_choice":{{"kind":"tool","name":"n"}},"#,
            r#""cache":{{"breakpoints":{{"kind":"last_turns","turns":2,{f}}},{f}}},"#,
            r#""metadata":{{{f}}},{f}}}"#
        ),
        f = future
    );
    let request: Request = parse(&wire);
    assert_eq!(
        request.tool_choice,
        Some(ToolChoice::Tool { name: "n".into() })
    );
    assert_eq!(
        request.cache.breakpoints,
        CacheBreakpoints::LastTurns { turns: 2 }
    );
    // The cache shape the first review named, alone. (Its tool-choice shape is
    // now refused, as an unknown field there may be a restriction; see
    // `tool_choice_fails_closed`.)
    let request: Request = parse(
        r#"{"model":{"id":"m"},"messages":[],"cache":{"breakpoints":{"kind":"system","future":1e400}}}"#,
    );
    assert!(request.messages.is_empty());
    // Unknown fields on the stream events and the error are skipped the same way.
    for event in [
        r#"{"kind":"stop","reason":"end_turn","future":1e400}"#,
        r#"{"kind":"error","code":"server","message":"m","retryable":false,"future":1e400}"#,
        r#"{"kind":"usage","input":1,"output":1,"cache_read":0,"cache_write":0,"reasoning":0,"known":true,"future":1e400}"#,
    ] {
        let _: StreamEvent = parse(event);
    }
    // An unknown kind of tool_choice or cache breakpoints is refused, as before.
    assert!(
        serde_json::from_str::<ToolChoice>(r#"{"kind":"future","x":1e400}"#).is_err(),
        "an unknown tool_choice kind must be refused"
    );
    assert!(serde_json::from_str::<CacheBreakpoints>(r#"{"kind":"future"}"#).is_err());
}

/// R3 (GPT 2): a signature is replayable only with the lineage the plan names
/// (family, provider, model, account, prefix), and a block that lacks it does
/// not decode, encode or construct.
#[test]
fn a_signature_needs_full_lineage() {
    let with_signature = |provider_data: &str| {
        format!(r#"{{"kind":"thinking","text":"","signature":"sig"{provider_data}}}"#)
    };
    // GPT's first input: signature without provider data.
    assert!(serde_json::from_str::<Block>(&with_signature("")).is_err());
    assert!(serde_json::from_str::<ThinkingBlock>(r#"{"text":"","signature":"sig"}"#).is_err());
    // GPT's second input: provider data whose lineage lacks account and prefix.
    let partial = with_signature(r#","provider_data":{"lineage":{"provider":"p","model":"m"}}"#);
    assert!(serde_json::from_str::<Block>(&partial).is_err());
    for missing in ["family", "provider", "model", "account", "prefix"] {
        let mut fields: Vec<(String, String)> = [
            ("family", "anthropic_messages"),
            ("provider", "p"),
            ("model", "m"),
            ("account", "a"),
            ("prefix", "x"),
        ]
        .iter()
        .filter(|(key, _)| *key != missing)
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
        fields.sort();
        let lineage: Vec<String> = fields
            .iter()
            .map(|(k, v)| format!(r#""{k}":"{v}""#))
            .collect();
        let wire = with_signature(&format!(
            r#","provider_data":{{"lineage":{{{}}}}}"#,
            lineage.join(",")
        ));
        assert!(
            serde_json::from_str::<Block>(&wire).is_err(),
            "lineage without {missing} decoded"
        );
    }
    // Full lineage decodes and round-trips, with and without opaque data.
    let full = with_signature(&format!(
        r#","provider_data":{{"lineage":{LINEAGE_WIRE},"opaque":{{"enc":"x"}}}}"#
    ));
    let block: Block = parse(&full);
    assert_eq!(block.lineage(), Some(&lineage_value()));
    assert_eq!(json(&block), full);
    // A summary without signature and provider data is plain and not replayable.
    let plain: Block = parse(r#"{"kind":"thinking","text":"t"}"#);
    assert_eq!(plain, Block::thinking("t"));
    let Block::Thinking(plain) = plain else {
        panic!("thinking")
    };
    assert!(!plain.is_replayable());
    assert_eq!(plain.signature(), None);
    // Provider data without a signature (encrypted reasoning items) is allowed.
    let encrypted = Block::thinking_replayable(
        "",
        None,
        ProviderData {
            lineage: lineage_value(),
            opaque: Some(raw(r#"{"encrypted_content":"abc"}"#)),
        },
    );
    assert_eq!(parse::<Block>(&json(&encrypted)), encrypted);
    // The encoder refuses what the decoder refuses: a signature cannot be
    // forged without lineage because the fields are private; the constructor
    // always attaches provider data.
    let signed = ThinkingBlock::replayable(
        "t",
        Some("sig".into()),
        ProviderData {
            lineage: lineage_value(),
            opaque: None,
        },
    );
    assert_eq!(signed.signature(), Some("sig"));
    assert!(signed.is_replayable());
}

/// R4 (GPT 4): one nesting limit, both ways, at the deepest accepted value and
/// the first refused one, standalone and inside a request.
#[test]
fn the_nesting_limit_is_the_same_when_writing_and_reading() {
    let nested = |wrappers: usize| {
        let mut block = Block::text("leaf");
        for _ in 0..wrappers {
            block = Block::tool_result("c", vec![block], false);
        }
        block
    };
    let deepest = MAX_BLOCK_DEPTH - 1;
    let ok = nested(deepest);
    let text = json(&ok);
    assert_eq!(parse::<Block>(&text), ok);
    // Inside a message inside a request it still fits serde_json's own limit.
    let request = Request::new(ModelRef::alias("m"), vec![Message::user(vec![ok.clone()])]);
    assert_eq!(parse::<Request>(&json(&request)), request);
    // The first refused value: refused by the encoder, and its text, built by
    // hand, by the decoder.
    let too_deep = nested(deepest + 1);
    assert!(serde_json::to_string(&too_deep).is_err());
    assert!(serde_json::to_vec(&Message::user(vec![too_deep.clone()])).is_err());
    let mut hand = String::new();
    for _ in 0..=deepest {
        hand.push_str(r#"{"kind":"tool_result","tool_use_id":"c","content":["#);
    }
    hand.push_str(r#"{"kind":"text","text":"leaf"}"#);
    for _ in 0..=deepest {
        hand.push_str("]}");
    }
    assert!(serde_json::from_str::<Block>(&hand).is_err());
    // The standalone result block counts from depth 2 in both directions.
    let Block::ToolResult(standalone) = nested(deepest) else {
        panic!("tool_result")
    };
    assert_eq!(
        parse::<ToolResultBlock>(&json(&standalone)),
        standalone,
        "deepest standalone"
    );
    let Block::ToolResult(over) = nested(deepest + 1) else {
        panic!("tool_result")
    };
    assert!(serde_json::to_string(&over).is_err());
    // GPT's input: 64 wrappers are refused when written, not at the next read.
    assert!(serde_json::to_string(&nested(64)).is_err());
}

/// R4 (GPT 5): `stream` is `true` or absent; `false` is refused both ways with
/// a stable message (`plans/areas/15-models.md`, "Request and messages":
/// `stream: true`, and "Public Responses requires ... `stream:true`").
#[test]
fn streaming_only() {
    let off = r#"{"model":{"id":"m"},"messages":[],"stream":false}"#;
    let error = serde_json::from_str::<Request>(off)
        .err()
        .map(|e| e.to_string());
    assert!(
        error
            .as_deref()
            .is_some_and(|e| e.starts_with("invalid_request: stream must be true")),
        "{error:?}"
    );
    let mut request = Request::new(ModelRef::alias("m"), vec![]);
    request.stream = false;
    let error = serde_json::to_string(&request).err().map(|e| e.to_string());
    assert!(
        error
            .as_deref()
            .is_some_and(|e| e.starts_with("invalid_request: stream must be true")),
        "{error:?}"
    );
    for good in [
        r#"{"model":{"id":"m"},"messages":[]}"#,
        r#"{"model":{"id":"m"},"messages":[],"stream":true}"#,
    ] {
        let parsed: Request = parse(good);
        assert!(parsed.stream);
        assert!(json(&parsed).ends_with(r#""stream":true}"#));
    }
    assert!(
        serde_json::from_str::<Request>(r#"{"model":{"id":"m"},"messages":[],"stream":null}"#)
            .is_err()
    );
}

/// R6 (GLM c): a tool result may carry the tool's name, and absent differs
/// from empty.
#[test]
fn a_tool_result_may_carry_the_tool_name() {
    let named: Block = parse(
        r#"{"kind":"tool_result","tool_use_id":"c","name":"read","content":[],"is_error":false}"#,
    );
    let Block::ToolResult(named) = named else {
        panic!("tool_result")
    };
    assert_eq!(named.name.as_deref(), Some("read"));
    let unnamed: ToolResultBlock = parse(r#"{"tool_use_id":"c","content":[]}"#);
    assert_eq!(unnamed.name, None);
    assert!(!json(&unnamed).contains("name"));
    let empty: ToolResultBlock = parse(r#"{"tool_use_id":"c","name":"","content":[]}"#);
    assert_eq!(empty.name.as_deref(), Some(""));
    assert!(json(&empty).contains(r#""name":"""#));
}

/// R6 (GLM a): an unknown block or event exposes the lineage of its
/// `provider_data` when the wire object carries a valid one, and never fails
/// to decode because of a `provider_data` of a shape this build does not know.
#[test]
fn unknown_kinds_expose_lineage_when_they_carry_it() {
    let wire = format!(
        r#"{{"kind":"redacted_thinking","data":"AA==","provider_data":{{"lineage":{LINEAGE_WIRE},"opaque":1e400}}}}"#
    );
    let block: Block = parse(&wire);
    assert_eq!(block.lineage(), Some(&lineage_value()));
    let Block::Unknown(unknown) = &block else {
        panic!("unknown block")
    };
    assert_eq!(unknown.kind(), "redacted_thinking");
    assert_eq!(json(&block), wire);
    let event: StreamEvent = parse(&wire);
    let StreamEvent::Unknown(event_unknown) = &event else {
        panic!("unknown event")
    };
    assert_eq!(
        event_unknown.provenance().readable(),
        Some(&ProviderData {
            lineage: lineage_value(),
            opaque: Some(raw("1e400")),
        })
    );
    assert_eq!(json(&event), wire);
    // A provider_data in a future shape: still decodes, bytes kept, and the
    // provenance is unreadable (see `unknown_kinds_have_three_provenance_states`).
    let future = r#"{"kind":"redacted_thinking","provider_data":{"lineage":{"v":2}}}"#;
    let block: Block = parse(future);
    assert_eq!(block.lineage(), None);
    assert_eq!(json(&block), future);
}

/// R6 (GLM b): `Role` is closed, because the plan fixes it at `User | Assistant`
/// ("Request and messages") and a system prompt travels in `system`.
#[test]
fn role_is_closed() {
    assert!(serde_json::from_str::<Message>(r#"{"role":"system","content":[]}"#).is_err());
}

fn assert_refused<T: serde::de::DeserializeOwned + std::fmt::Debug>(text: &str) {
    assert!(
        serde_json::from_str::<T>(text).is_err(),
        "{text} decoded as {}",
        std::any::type_name::<T>()
    );
}

/// R7 (GPT 6, 7): unsigned integers keep their bounds on decode: 0 and the
/// maximum decode and round-trip; the maximum plus one, a negative, a fraction
/// and an exponent form are refused.
#[test]
fn integer_edges() {
    let max64 = u64::MAX.to_string();
    let over64 = "18446744073709551616";
    let request =
        |value: &str| format!(r#"{{"model":{{"id":"m"}},"messages":[],"max_tokens":{value}}}"#);
    for good in ["0", &max64] {
        let parsed: Request = parse(&request(good));
        assert_eq!(parsed.max_tokens, good.parse().ok());
        assert!(json(&parsed).contains(&format!(r#""max_tokens":{good}"#)));
    }
    for bad in [over64, "-1", "1.5", "1e2", "1.0", r#""1""#, "true"] {
        assert_refused::<Request>(&request(bad));
    }
    let usage = |value: &str| {
        format!(
            r#"{{"input":{value},"output":0,"cache_read":0,"cache_write":0,"reasoning":0,"known":true}}"#
        )
    };
    for good in ["0", &max64] {
        let parsed: Usage = parse(&usage(good));
        assert_eq!(json(&parsed), usage(good));
    }
    for bad in [over64, "-1", "0.5", "2e1"] {
        assert_refused::<Usage>(&usage(bad));
    }
    let error = |field: &str, value: &str| {
        format!(r#"{{"code":"server","message":"m","{field}":{value}}}"#)
    };
    for (field, max, over) in [
        ("retry_after_ms", max64.as_str(), over64),
        ("status", "65535", "65536"),
    ] {
        let parsed: ApiError = parse(&error(field, max));
        assert!(json(&parsed).contains(&format!(r#""{field}":{max}"#)));
        let parsed: ApiError = parse(&error(field, "0"));
        assert!(json(&parsed).contains(&format!(r#""{field}":0"#)));
        for bad in [over, "-1", "1.5"] {
            assert_refused::<ApiError>(&error(field, bad));
        }
    }
    let turns = |value: &str| format!(r#"{{"kind":"last_turns","turns":{value}}}"#);
    for good in ["0", "4294967295"] {
        let parsed: CacheBreakpoints = parse(&turns(good));
        assert_eq!(json(&parsed), turns(good));
    }
    for bad in ["4294967296", "-1", "2.5"] {
        assert_refused::<CacheBreakpoints>(&turns(bad));
    }
    let index = |value: &str| format!(r#"{{"kind":"text_start","index":{value}}}"#);
    for good in ["0", "4294967295"] {
        let parsed: StreamEvent = parse(&index(good));
        assert_eq!(json(&parsed), index(good));
    }
    for bad in ["4294967296", "-1", "0.5"] {
        assert_refused::<StreamEvent>(&index(bad));
    }
}

/// R7: empty, very large and sign-of-zero content survives.
#[test]
fn empty_large_and_signed_zero_content() {
    // Empty strings and lists are kept, not turned into absence.
    let empty = Request {
        system: vec![SystemSection {
            name: String::new(),
            text: String::new(),
        }],
        stop: vec![String::new()],
        ..Request::new(
            ModelRef::new("", ""),
            vec![Message::user(vec![Block::text("")])],
        )
    };
    assert_eq!(parse::<Request>(&json(&empty)), empty);
    assert_eq!(
        parse::<Message>(&json(&Message::user(vec![]))),
        Message::user(vec![])
    );
    // One mebibyte of text and of image data.
    let big = "x".repeat(1 << 20);
    let message = Message::user(vec![
        Block::text(big.clone()),
        Block::image("image/png", big),
    ]);
    assert_eq!(parse::<Message>(&json(&message)), message);
    // Negative zero and the extreme finite floats keep their bits.
    for value in [
        -0.0_f64,
        0.0,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        5e-324,
        -5e-324,
    ] {
        let mut request = Request::new(ModelRef::alias("m"), vec![]);
        request.temperature = Some(value);
        let back: Request = parse(&json(&request));
        assert_eq!(
            back.temperature.map(f64::to_bits),
            Some(value.to_bits()),
            "{value:e}"
        );
        let cost = Cost {
            input: value,
            output: value,
            cache_read: value,
            cache_write: value,
            total: value,
        };
        let back: Cost = parse(&json(&cost));
        assert_eq!(back.total.to_bits(), value.to_bits(), "{value:e}");
        assert_eq!(back.input.to_bits(), value.to_bits(), "{value:e}");
    }
}

/// R7: absent, `null` and empty for every optional field. An optional field
/// that is a plain value reads `null` as absent and writes nothing; an empty
/// value is a value. The fields that hold raw JSON keep `null` as a value.
#[test]
fn absent_null_and_empty_for_optional_fields() {
    // (type decoder, a wire object with the field absent, the field name)
    fn check<T: serde::de::DeserializeOwned + Serialize + PartialEq + std::fmt::Debug>(
        base: &str,
        field: &str,
        empty_value: &str,
    ) {
        let sep = if base.is_empty() { "" } else { "," };
        let absent: T = parse(&format!("{{{base}}}"));
        let null: T = parse(&format!(r#"{{{base}{sep}"{field}":null}}"#));
        assert_eq!(absent, null, "{field}: null reads as absent");
        assert!(
            !json(&null).contains(&format!(r#""{field}""#)),
            "{field}: written"
        );
        let empty: T = parse(&format!(r#"{{{base}{sep}"{field}":{empty_value}}}"#));
        assert_ne!(absent, empty, "{field}: empty is a value");
        assert!(
            json(&empty).contains(&format!(r#""{field}":{empty_value}"#)),
            "{field}: empty not written"
        );
    }
    let req = r#""model":{"id":"m"},"messages":[]"#;
    check::<Request>(req, "tool_choice", r#"{"kind":"none"}"#);
    check::<Request>(req, "thinking", r#""off""#);
    check::<Request>(req, "max_tokens", "0");
    check::<Request>(req, "temperature", "0.0");
    check::<ModelRef>(r#""id":"m""#, "provider", r#""""#);
    check::<ToolSpec>(
        r#""name":"n","description":"d","parameters":{}"#,
        "strict",
        "false",
    );
    check::<CachePolicy>("", "ttl", r#""""#);
    check::<CachePolicy>("", "key", r#""""#);
    check::<Metadata>("", "turn", r#""""#);
    check::<Metadata>("", "call", r#""""#);
    check::<ImageBlock>(r#""media":"i","data":"d""#, "detail", r#""""#);
    check::<ToolResultBlock>(r#""tool_use_id":"c","content":[]"#, "name", r#""""#);
    check::<ApiError>(r#""code":"server","message":"m""#, "status", "0");
    check::<ApiError>(r#""code":"server","message":"m""#, "retry_after_ms", "0");
    check::<ApiError>(r#""code":"server","message":"m""#, "provider_code", r#""""#);
    check::<ApiError>(r#""code":"server","message":"m""#, "request_id", r#""""#);
    check::<Done>("", "stop_raw", r#""""#);
    // Raw JSON fields: null is a value, absence is not, and empty containers are kept.
    let tool_use: ToolUseBlock = parse(r#"{"id":"i","name":"n","input":null}"#);
    assert_eq!(tool_use.input.get(), "null");
    assert!(serde_json::from_str::<ToolUseBlock>(r#"{"id":"i","name":"n"}"#).is_err());
    for empty in ["{}", "[]", r#""""#] {
        let wire = format!(r#"{{"id":"i","name":"n","input":{empty}}}"#);
        assert_eq!(json(&parse::<ToolUseBlock>(&wire)), wire);
    }
    let done: Done = parse(r#"{"raw_usage":null}"#);
    assert_eq!(done.raw_usage.as_ref().map(RawJson::get), Some("null"));
    let tool_spec: ToolSpec = parse(r#"{"name":"n","description":"d","parameters":null}"#);
    assert_eq!(tool_spec.parameters.get(), "null");
    // Optional blocks inside a message: provider_data null reads as absent.
    let text: Block = parse(r#"{"kind":"text","text":"","provider_data":null}"#);
    assert_eq!(text, Block::text(""));
    // is_error defaults to false when absent, and the encoder writes it.
    let result: ToolResultBlock = parse(r#"{"tool_use_id":"c","content":[]}"#);
    assert!(!result.is_error);
    assert!(json(&result).contains(r#""is_error":false"#));
}

/// R7 (GPT 7): the five standalone block structs have codecs of their own;
/// each writes the same fields as the same block inside `Block`, minus the tag.
#[test]
fn standalone_block_codecs_match_the_tagged_ones() {
    let pd = ProviderData {
        lineage: lineage_value(),
        opaque: Some(raw(r#"{"a":1.50}"#)),
    };
    let blocks = [
        Block::Text(TextBlock {
            text: "t".into(),
            provider_data: Some(pd.clone()),
        }),
        Block::thinking_replayable("t", Some("s".into()), pd.clone()),
        Block::ToolUse(ToolUseBlock {
            id: "i".into(),
            name: "n".into(),
            input: raw(r#"{"x":18446744073709551617}"#),
            provider_data: Some(pd.clone()),
        }),
        Block::ToolResult(ToolResultBlock {
            tool_use_id: "i".into(),
            name: Some("n".into()),
            content: vec![Block::text("ok")],
            is_error: true,
            provider_data: Some(pd.clone()),
        }),
        Block::Image(ImageBlock {
            media: "image/png".into(),
            data: "AA==".into(),
            detail: Some(ImageDetail::from_wire("future")),
            provider_data: Some(pd),
        }),
    ];
    for block in &blocks {
        let tagged = json(block);
        let standalone = match block {
            Block::Text(b) => json(b),
            Block::Thinking(b) => json(b),
            Block::ToolUse(b) => json(b),
            Block::ToolResult(b) => json(b),
            Block::Image(b) => json(b),
            Block::Unknown(_) => unreachable!("not in the list"),
        };
        let kind = block_kind(block);
        assert_eq!(
            tagged,
            standalone.replacen('{', &format!(r#"{{"kind":"{kind}","#), 1),
            "standalone codec drifted from the tagged one"
        );
        match block {
            Block::Text(b) => assert_eq!(&parse::<TextBlock>(&standalone), b),
            Block::Thinking(b) => assert_eq!(&parse::<ThinkingBlock>(&standalone), b),
            Block::ToolUse(b) => assert_eq!(&parse::<ToolUseBlock>(&standalone), b),
            Block::ToolResult(b) => assert_eq!(&parse::<ToolResultBlock>(&standalone), b),
            Block::Image(b) => assert_eq!(&parse::<ImageBlock>(&standalone), b),
            Block::Unknown(_) => unreachable!("not in the list"),
        }
    }
}

fn block_kind(block: &Block) -> &'static str {
    match block {
        Block::Text(_) => "text",
        Block::Thinking(_) => "thinking",
        Block::ToolUse(_) => "tool_use",
        Block::ToolResult(_) => "tool_result",
        Block::Image(_) => "image",
        Block::Unknown(_) => "unknown",
    }
}

/// R6 (GLM f): data that goes through `serde_json::Value` is changed without an
/// error, which is why `RawJson` says to decode from text.
#[test]
fn data_through_a_value_is_changed_without_an_error() {
    let text =
        r#"{"kind":"tool_use","id":"c","name":"n","input":{"b":1,"a":18446744073709551617}}"#;
    let block: Block = parse(text);
    let Ok(value) = serde_json::to_value(&block) else {
        panic!("to_value")
    };
    let Ok(back) = serde_json::from_value::<Block>(value) else {
        panic!("from_value")
    };
    assert_ne!(
        json(&back),
        text,
        "a Value round trip cannot keep the bytes"
    );
    assert_eq!(json(&parse::<Block>(text)), text);
}

fn error_text<T: serde::de::DeserializeOwned + std::fmt::Debug>(text: &str) -> String {
    match serde_json::from_str::<T>(text) {
        Ok(value) => panic!("{text} decoded as {value:?}"),
        Err(error) => error.to_string(),
    }
}

// ---- Rulings F1 to F6 on the second round ----

/// F1 (GPT new 1, GLM new 1): a tool choice narrows what the model may do, so an
/// unknown field is refused, without its number being parsed, and so is a
/// known field in a variant that does not take it.
#[test]
fn tool_choice_fails_closed() {
    let request =
        |choice: &str| format!(r#"{{"model":{{"id":"m"}},"messages":[],"tool_choice":{choice}}}"#);
    for bad in [
        // GLM's four inputs.
        r#"{"kind":"auto","allowed_tools":["read"]}"#,
        r#"{"kind":"auto","disable_parallel_tool_use":true}"#,
        r#"{"kind":"required","allowed_tools":["read"]}"#,
        r#"{"kind":"tool","name":"read","disable_parallel_tool_use":true}"#,
        // GPT's: a known constraint in a variant that does not take it.
        r#"{"kind":"required","name":"read"}"#,
        r#"{"kind":"auto","name":"read"}"#,
        r#"{"kind":"none","name":"read"}"#,
        // The first round's input, now refused.
        r#"{"kind":"auto","future":1e400}"#,
        r#"{"kind":"auto","kind":"none"}"#,
        r#"{"kind":"tool"}"#,
    ] {
        let error = error_text::<Request>(&request(bad));
        assert!(!error.contains("out of range"), "{bad}: {error}");
        assert_refused::<ToolChoice>(bad);
    }
    // Every spelling that is listed still decodes.
    for good in [
        r#"{"kind":"auto"}"#,
        r#"{"kind":"none"}"#,
        r#"{"kind":"required"}"#,
        r#"{"kind":"tool","name":"read"}"#,
        r#"{"name":"read","kind":"tool"}"#,
    ] {
        let _: Request = parse(&request(good));
    }
    assert!(error_text::<ToolChoice>(r#"{"kind":"auto","x":1}"#).contains("`x`"));
}

/// F1 (GLM new 2): a lineage and the provider data around it condition replay,
/// so an unknown field is refused.
#[test]
fn lineage_and_provider_data_fail_closed() {
    let thinking = |lineage_extra: &str, data_extra: &str| {
        format!(
            r#"{{"kind":"thinking","text":"t","signature":"sig","provider_data":{{"lineage":{{"family":"openai_responses","provider":"openai","model":"o3","account":"acct_1","prefix":"thr_1"{lineage_extra}}}{data_extra}}}}}"#
        )
    };
    let _: Block = parse(&thinking("", ""));
    for (lineage_extra, data_extra) in [
        (r#","workspace":"ws_b""#, ""),
        (r#","region":1e400"#, ""),
        ("", r#","scope":"x""#),
    ] {
        assert_refused::<Block>(&thinking(lineage_extra, data_extra));
    }
    assert_refused::<Lineage>(
        r#"{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x","workspace":"w"}"#,
    );
    assert_refused::<ProviderData>(&format!(r#"{{"lineage":{LINEAGE_WIRE},"scope":"x"}}"#));
    // Known blocks without a signature carry the same strict provider data.
    assert_refused::<Block>(&format!(
        r#"{{"kind":"text","text":"t","provider_data":{{"lineage":{LINEAGE_WIRE},"x":1}}}}"#
    ));
}

/// F2 (GPT new 1, GLM new 1): `requires` lists capabilities; this build knows
/// none, so a non-empty list is refused as `unsupported`, before anything in
/// the request is acted on, and any other shape is malformed.
#[test]
fn requires_refuses_unknown_capabilities() {
    let request = |extra: &str| format!(r#"{{"model":{{"id":"m"}},"messages":[]{extra}}}"#);
    let _: Request = parse(&request(""));
    let _: Request = parse(&request(r#","requires":[]"#));
    // GPT's input: a future narrowing field with the capability it needs.
    let error = error_text::<Request>(&request(
        r#","requires":["llm.tool_allowlist"],"tool_allowlist":["read"]"#,
    ));
    assert!(error.starts_with("unsupported:"), "{error}");
    assert!(error.contains("llm.tool_allowlist"), "{error}");
    // GLM's input: a field that conditions the request, with its capability.
    let error = error_text::<Request>(&request(r#","store":false,"requires":["no_store"]"#));
    assert!(error.starts_with("unsupported:"), "{error}");
    // The same capability refuses before a later malformed field is looked at, and
    // a request whose other content is valid is still refused as a whole.
    for malformed in [
        "false",
        "true",
        "1",
        "null",
        r#""x""#,
        "[1]",
        r#"[null]"#,
        "{}",
        "[[]]",
    ] {
        let error = error_text::<Request>(&request(&format!(r#","requires":{malformed}"#)));
        assert!(!error.starts_with("unsupported:"), "{malformed}: {error}");
    }
    // The encoder never writes what the decoder refuses.
    let mut built = Request::new(ModelRef::alias("m"), vec![]);
    built.requires = vec!["x".into()];
    let error = serde_json::to_string(&built).err().map(|e| e.to_string());
    assert!(
        error
            .as_deref()
            .is_some_and(|e| e.starts_with("unsupported:")),
        "{error:?}"
    );
    built.requires.clear();
    assert!(!json(&built).contains("requires"));
}

/// F3, F4 (GPT new 2, GLM new 3): an unknown kind has absent, readable or
/// unreadable provenance, the bytes are kept in each case, and two
/// `provider_data` keys are refused.
#[test]
fn unknown_kinds_have_three_provenance_states() {
    let with = |provider_data: &str| {
        format!(r#"{{"kind":"future_thinking","n":1e400,"provider_data":{provider_data}}}"#)
    };
    let readable = format!(r#"{{"lineage":{LINEAGE_WIRE}}}"#);
    let unreadable = [
        // GPT's input: a prefix that is not a string.
        r#"{"lineage":{"family":"faux","provider":"p","model":"m","account":"other","prefix":42}}"#,
        // GLM's inputs: a field this build does not know.
        r#"{"lineage":{"family":"openai_responses","provider":"openai","model":"o3","account":"acct_1","prefix":"thr_1","workspace":"ws_b"}}"#,
        r#"{"lineage":{"family":"openai_responses","provider":"openai","model":"o3","account":"acct_1","prefix":"thr_1","region":"eu-west-1"}}"#,
        r#"{"lineage":{"v":2}}"#,
        r#"[]"#,
        r#"7"#,
    ];
    let state_of_block = |text: &str| match parse::<Block>(text) {
        Block::Unknown(unknown) => unknown.provenance().clone(),
        other => panic!("{other:?}"),
    };
    let state_of_event = |text: &str| match parse::<StreamEvent>(text) {
        StreamEvent::Unknown(unknown) => unknown.provenance().clone(),
        other => panic!("{other:?}"),
    };
    let absent = r#"{"kind":"future_thinking","n":1e400}"#;
    let null = with("null");
    for text in [absent, null.as_str()] {
        assert_eq!(state_of_block(text), Provenance::Absent, "{text}");
        assert_eq!(state_of_event(text), Provenance::Absent, "{text}");
    }
    let good = with(&readable);
    for state in [state_of_block(&good), state_of_event(&good)] {
        assert_eq!(state.readable().map(|d| &d.lineage), Some(&lineage_value()));
    }
    for bad in unreadable {
        let text = with(bad);
        assert_eq!(state_of_block(&text), Provenance::Unreadable, "{text}");
        assert_eq!(state_of_event(&text), Provenance::Unreadable, "{text}");
        // Bytes kept in every state, and the lineage of the block is not exposed.
        assert_eq!(json(&parse::<Block>(&text)), text);
        assert_eq!(json(&parse::<StreamEvent>(&text)), text);
        assert_eq!(parse::<Block>(&text).lineage(), None);
    }
    // GLM's duplicate key: refused, in both, in either order.
    let one = r#"{"lineage":{"family":"faux","provider":"p1","model":"m1","account":"a1","prefix":"x1"}}"#;
    let two = r#"{"lineage":{"family":"faux","provider":"p2","model":"m2","account":"a2","prefix":"x2"}}"#;
    for dup in [
        format!(r#"{{"kind":"redacted_thinking","provider_data":{one},"provider_data":{two}}}"#),
        format!(r#"{{"provider_data":{one},"kind":"redacted_thinking","provider_data":null}}"#),
    ] {
        assert_refused::<Block>(&dup);
        assert_refused::<StreamEvent>(&dup);
    }
}

/// F5 (GPT new 3): an exported type is read from a JSON object only; the array
/// form the serde derive accepts is refused for every one of them.
#[test]
fn exported_types_are_read_from_objects_only() {
    // GPT's input.
    assert_refused::<Request>(r#"{"model":[null,"m"],"messages":[]}"#);
    assert_refused::<ModelRef>(r#"[null,"m"]"#);
    let shapes = [
        r#"[]"#,
        r#"["a"]"#,
        r#"["a","b"]"#,
        r#"[null,"m"]"#,
        r#"["a","b","c"]"#,
        r#"["a","b",{}]"#,
        r#"[0,0,0,0,0,false]"#,
        r#"[0,0,0,0,0,0,0]"#,
        r#"[null,null,null,null,null,null,null,null]"#,
    ];
    fn all_refused<T: serde::de::DeserializeOwned + std::fmt::Debug>(shapes: &[&str]) {
        for shape in shapes {
            assert_refused::<T>(shape);
        }
    }
    all_refused::<ModelRef>(&shapes);
    all_refused::<SystemSection>(&shapes);
    all_refused::<ToolSpec>(&shapes);
    all_refused::<CachePolicy>(&shapes);
    all_refused::<Metadata>(&shapes);
    all_refused::<Request>(&shapes);
    all_refused::<Message>(&shapes);
    all_refused::<Lineage>(&shapes);
    all_refused::<ProviderData>(&shapes);
    all_refused::<TextBlock>(&shapes);
    all_refused::<ThinkingBlock>(&shapes);
    all_refused::<ToolUseBlock>(&shapes);
    all_refused::<ToolResultBlock>(&shapes);
    all_refused::<ImageBlock>(&shapes);
    all_refused::<Usage>(&shapes);
    all_refused::<Cost>(&shapes);
    all_refused::<Done>(&shapes);
    all_refused::<ApiError>(&shapes);
    all_refused::<Block>(&shapes);
    all_refused::<StreamEvent>(&shapes);
    all_refused::<ToolChoice>(&shapes);
    all_refused::<CacheBreakpoints>(&shapes);
    // Nested too: the array form inside a request.
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[["user",[]]]}"#);
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[],"cache":[]}"#);
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[],"metadata":[]}"#);
}

/// F5 (GPT new 3): integers are written without a fraction or an exponent, which
/// a JSON Schema cannot say; the descriptions of the schemas with integers do.
#[test]
fn integers_are_written_plain_and_the_schemas_say_so() {
    for spelling in ["1.0", "1e2", "1E2", "10e-1", "0.0", "-0"] {
        let request = format!(r#"{{"model":{{"id":"m"}},"messages":[],"max_tokens":{spelling}}}"#);
        assert_refused::<Request>(&request);
        let usage = format!(
            r#"{{"input":{spelling},"output":0,"cache_read":0,"cache_write":0,"reasoning":0,"known":true}}"#
        );
        assert_refused::<Usage>(&usage);
        assert_refused::<ApiError>(&format!(
            r#"{{"code":"server","message":"m","status":{spelling}}}"#
        ));
        assert_refused::<StreamEvent>(&format!(r#"{{"kind":"text_start","index":{spelling}}}"#));
        assert_refused::<CacheBreakpoints>(&format!(
            r#"{{"kind":"last_turns","turns":{spelling}}}"#
        ));
    }
    for name in [
        "request",
        "llm_usage",
        "api_error",
        "cache_breakpoints",
        "stream_event",
    ] {
        let schema = seam_llm::schemas()
            .into_iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.schema.to_value());
        let description = schema
            .as_ref()
            .and_then(|schema| schema["description"].as_str())
            .unwrap_or_default();
        assert!(
            description.contains("without a fraction or an exponent"),
            "{name}: {description}"
        );
    }
    for name in ["block", "tool_result_block"] {
        let schema = seam_llm::schemas()
            .into_iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.schema.to_value());
        let description = schema
            .as_ref()
            .and_then(|schema| schema["description"].as_str())
            .unwrap_or_default();
        assert!(description.contains("32 levels"), "{name}: {description}");
    }
}

/// F6 (GPT new 7, GLM new 4): for the fields the matrix test above does not
/// reach: `Start.request_id`, `Metadata.thread` and the end events' `provider_data`.
#[test]
fn absent_null_and_empty_for_the_remaining_optional_fields() {
    let start = |extra: &str| format!(r#"{{"kind":"start","model":{{"id":"m"}}{extra}}}"#);
    let absent: StreamEvent = parse(&start(""));
    let null: StreamEvent = parse(&start(r#","request_id":null"#));
    let empty: StreamEvent = parse(&start(r#","request_id":"""#));
    assert_eq!(absent, null);
    assert_ne!(absent, empty);
    assert!(!json(&null).contains("request_id"));
    assert!(json(&empty).contains(r#""request_id":"""#));
    let metadata = |extra: &str| format!("{{{extra}}}");
    let absent: Metadata = parse(&metadata(""));
    let null: Metadata = parse(&metadata(r#""thread":null"#));
    assert_eq!(absent, null);
    assert!(!json(&null).contains("thread"));
    // An empty thread id is not a thread id.
    assert_refused::<Metadata>(&metadata(r#""thread":"""#));
    for kind in ["text_end", "thinking_end", "tool_use_end"] {
        let end = |extra: &str| format!(r#"{{"kind":"{kind}","index":0{extra}}}"#);
        let absent: StreamEvent = parse(&end(""));
        let null: StreamEvent = parse(&end(r#","provider_data":null"#));
        assert_eq!(absent, null, "{kind}");
        assert!(!json(&null).contains("provider_data"));
        assert_refused::<StreamEvent>(&end(r#","provider_data":{}"#));
    }
}

// ---- Rulings G1 to G5 on the final review ----

/// The exported enums whose schema is a string, found in the schemas, with a
/// decoder for the type on its own and a request, message, block or event that
/// holds a value of it.
type StringEnumCase = (&'static str, fn(&str) -> bool, fn(&str) -> String);

fn string_enum_cases() -> Vec<StringEnumCase> {
    fn ok<T: serde::de::DeserializeOwned>(text: &str) -> bool {
        serde_json::from_str::<T>(text).is_ok()
    }
    vec![
        ("thinking", ok::<Thinking>, |v| {
            format!(r#"{{"model":{{"id":"m"}},"messages":[],"thinking":{v}}}"#)
        }),
        ("role", ok::<Role>, |v| {
            format!(r#"{{"role":{v},"content":[]}}"#)
        }),
        ("family_id", ok::<FamilyId>, |v| {
            format!(r#"{{"family":{v},"provider":"p","model":"m","account":"a","prefix":"x"}}"#)
        }),
        ("image_detail", ok::<ImageDetail>, |v| {
            format!(r#"{{"media":"i","data":"d","detail":{v}}}"#)
        }),
        ("cache_ttl", ok::<CacheTtl>, |v| format!(r#"{{"ttl":{v}}}"#)),
        ("stop_reason", ok::<StopReason>, |v| {
            format!(r#"{{"kind":"stop","reason":{v}}}"#)
        }),
        ("api_error_code", ok::<ApiErrorCode>, |v| {
            format!(r#"{{"code":{v},"message":"m"}}"#)
        }),
    ]
}

/// G1 (final review 1): an exported enum whose schema is a string is read from
/// a string only; the object form serde's derive accepts (`{"high":null}`) is
/// refused, standalone and nested. One test walks all of them, found from the
/// schemas, so a new string enum without a case here fails it.
#[test]
fn string_enums_refuse_the_object_form() {
    fn is_string_enum(schema: &serde_json::Value) -> bool {
        let branches = schema["oneOf"]
            .as_array()
            .or_else(|| schema["anyOf"].as_array());
        let Some(branches) = branches else {
            return false;
        };
        branches.iter().all(|branch| {
            branch["type"] == "string"
                || branch["$ref"]
                    .as_str()
                    .and_then(|r| r.strip_prefix("#/$defs/"))
                    .is_some_and(|name| schema["$defs"][name]["type"] == "string")
        })
    }
    let found: Vec<String> = seam_llm::schemas()
        .into_iter()
        .filter(|entry| is_string_enum(&entry.schema.clone().to_value()))
        .map(|entry| entry.name.to_owned())
        .collect();
    let mut cases: Vec<&str> = string_enum_cases().iter().map(|case| case.0).collect();
    let mut expected = found.clone();
    cases.sort_unstable();
    expected.sort_unstable();
    assert_eq!(
        cases, expected,
        "string enums in the schemas and in the cases"
    );
    // The reviewer's inputs, first.
    assert_refused::<Thinking>(r#"{"high":null}"#);
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[],"thinking":{"high":null}}"#);
    assert_refused::<Message>(r#"{"role":{"user":null},"content":[]}"#);
    for name in &found {
        let schema = seam_llm::schemas()
            .into_iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.schema.to_value())
            .unwrap_or_default();
        let mut values = Vec::new();
        collect_consts(&schema, &mut values);
        assert!(!values.is_empty(), "{name}");
        let (_, decodes, nested) = string_enum_cases()
            .into_iter()
            .find(|case| case.0 == name)
            .unwrap_or_else(|| panic!("no case for {name}"));
        for value in values {
            let string = format!("{value:?}");
            let object = format!("{{{string}:null}}");
            assert!(decodes(&string), "{name}: {string} must decode");
            assert!(!decodes(&object), "{name}: {object} must be refused");
            assert!(!decodes(&format!("[{string}]")), "{name}: array form");
            // Nested: the string form is read, the object form refused.
            let holder = nested(&string);
            let bad = nested(&object);
            match name.as_str() {
                "thinking" => {
                    assert!(serde_json::from_str::<Request>(&holder).is_ok(), "{holder}");
                    assert!(serde_json::from_str::<Request>(&bad).is_err(), "{bad}");
                }
                "role" => {
                    assert!(serde_json::from_str::<Message>(&holder).is_ok(), "{holder}");
                    assert!(serde_json::from_str::<Message>(&bad).is_err(), "{bad}");
                }
                "family_id" => {
                    assert!(serde_json::from_str::<Lineage>(&holder).is_ok(), "{holder}");
                    assert!(serde_json::from_str::<Lineage>(&bad).is_err(), "{bad}");
                }
                "image_detail" => {
                    assert!(
                        serde_json::from_str::<ImageBlock>(&holder).is_ok(),
                        "{holder}"
                    );
                    assert!(serde_json::from_str::<ImageBlock>(&bad).is_err(), "{bad}");
                }
                "cache_ttl" => {
                    assert!(
                        serde_json::from_str::<CachePolicy>(&holder).is_ok(),
                        "{holder}"
                    );
                    assert!(serde_json::from_str::<CachePolicy>(&bad).is_err(), "{bad}");
                }
                "stop_reason" => {
                    assert!(
                        serde_json::from_str::<StreamEvent>(&holder).is_ok(),
                        "{holder}"
                    );
                    assert!(serde_json::from_str::<StreamEvent>(&bad).is_err(), "{bad}");
                }
                "api_error_code" => {
                    assert!(
                        serde_json::from_str::<ApiError>(&holder).is_ok(),
                        "{holder}"
                    );
                    assert!(serde_json::from_str::<ApiError>(&bad).is_err(), "{bad}");
                }
                other => panic!("no nested case for {other}"),
            }
        }
        // An open enum keeps a value it does not know; a closed one refuses it.
        let open = !matches!(name.as_str(), "thinking" | "role");
        assert_eq!(decodes(r#""not_a_known_value""#), open, "{name}");
    }
}

fn collect_consts(schema: &serde_json::Value, found: &mut Vec<String>) {
    match schema {
        serde_json::Value::Object(map) => {
            if let Some(text) = map.get("const").and_then(serde_json::Value::as_str) {
                found.push(text.to_owned());
            }
            map.values().for_each(|value| collect_consts(value, found));
        }
        serde_json::Value::Array(list) => {
            list.iter().for_each(|value| collect_consts(value, found));
        }
        _ => {}
    }
}

/// G2 (final review 2): `requires` is read before everything else, so a request
/// that names a capability this build lacks is refused as `unsupported`
/// wherever the key stands and whatever else in it this build cannot read.
#[test]
fn requires_is_read_before_everything_else() {
    let unreadable = r#""tool_choice":{"kind":"auto","x":1}"#;
    let requires = r#""requires":["x"]"#;
    let core = r#""model":{"id":"m"},"messages":[]"#;
    for body in [
        // The key first, in the middle and last (the reviewer's input is "last").
        format!("{{{requires},{core},{unreadable}}}"),
        format!("{{{core},{requires},{unreadable}}}"),
        format!("{{{core},{unreadable},{requires}}}"),
        format!(r#"{{{unreadable},{core},{requires}}}"#),
        // Other things this build cannot read: a malformed model, a bad stream, a huge number.
        format!(r#"{{"model":7,"messages":[],"stream":false,"temperature":1e400,{requires}}}"#),
        format!(r#"{{"messages":[["array"]],{requires}}}"#),
    ] {
        let error = error_text::<Request>(&body);
        assert!(error.starts_with("unsupported:"), "{body}: {error}");
        assert!(error.contains('x'), "{error}");
    }
    // Without `requires` the unreadable member is reported as itself.
    let error = error_text::<Request>(&format!("{{{core},{unreadable}}}"));
    assert!(error.contains("not allowed"), "{error}");
    // A malformed `requires` is malformed wherever it stands; a repeated one is refused.
    for body in [
        format!(r#"{{{core},"requires":false,{unreadable}}}"#),
        format!(r#"{{"requires":[1],{core}}}"#),
        format!(r#"{{{core},"requires":[],"requires":[]}}"#),
    ] {
        let error = error_text::<Request>(&body);
        assert!(!error.starts_with("unsupported:"), "{body}: {error}");
    }
    // And an empty list changes nothing.
    let _: Request = parse(&format!(r#"{{{core},"requires":[]}}"#));
}

/// G4 (final review 4): a number outside the range of a 64-bit float is
/// refused, and the descriptions of the fields it applies to say so.
#[test]
fn numbers_outside_the_float_range_are_refused_and_described() {
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[],"temperature":1e400}"#);
    assert_refused::<Request>(r#"{"model":{"id":"m"},"messages":[],"temperature":-1e400}"#);
    for field in ["input", "output", "cache_read", "cache_write", "total"] {
        let mut members = vec![
            r#""input":0"#.to_owned(),
            r#""output":0"#.to_owned(),
            r#""cache_read":0"#.to_owned(),
            r#""cache_write":0"#.to_owned(),
            r#""total":0"#.to_owned(),
        ];
        let _: Cost = parse(&format!("{{{}}}", members.join(",")));
        members.retain(|member| !member.starts_with(&format!(r#""{field}""#)));
        members.push(format!(r#""{field}":1e400"#));
        assert_refused::<Cost>(&format!("{{{}}}", members.join(",")));
    }
    let schemas = seam_llm::schemas();
    let find = |name: &str| {
        schemas
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.schema.clone().to_value())
            .unwrap_or_default()
    };
    let says = |description: &serde_json::Value| {
        description.as_str().is_some_and(|text| {
            text.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("outside the range of a 64-bit float")
        })
    };
    assert!(says(
        &find("request")["properties"]["temperature"]["description"]
    ));
    let cost = find("cost");
    for field in ["input", "output", "cache_read", "cache_write", "total"] {
        assert!(says(&cost["properties"][field]["description"]), "{field}");
    }
    assert!(says(&cost["description"]));
}

/// What the matrix has covered, by `Type.field`.
#[derive(Default)]
struct Matrix {
    seen: std::collections::BTreeSet<String>,
}

impl Matrix {
    /// An optional plain field: `null` reads as absent and is not written; an
    /// empty value, when it is allowed, is a value and is written. `base` is the
    /// rest of a valid object, without braces.
    fn plain<T: serde::de::DeserializeOwned + Serialize + PartialEq + std::fmt::Debug>(
        &mut self,
        label: &str,
        base: &str,
        field: &str,
        empty: Option<&str>,
    ) {
        self.seen.insert(label.to_owned());
        let sep = if base.is_empty() { "" } else { "," };
        let absent: T = parse(&format!("{{{base}}}"));
        let null: T = parse(&format!(r#"{{{base}{sep}"{field}":null}}"#));
        assert_eq!(absent, null, "{label}: null reads as absent");
        assert!(
            !json(&null).contains(&format!(r#""{field}""#)),
            "{label}: null is not written"
        );
        match empty {
            Some(empty) => {
                let value: T = parse(&format!(r#"{{{base}{sep}"{field}":{empty}}}"#));
                assert_ne!(absent, value, "{label}: empty is a value");
                assert!(
                    json(&value).contains(&format!(r#""{field}":{empty}"#)),
                    "{label}: empty is written"
                );
            }
            None => assert_refused::<T>(&format!(r#"{{{base}{sep}"{field}":{{}}}}"#)),
        }
    }

    /// An optional raw JSON field: absent is not `null`, and `null`, `{}`, `[]`
    /// and `""` come back as written.
    fn raw<T: serde::de::DeserializeOwned + Serialize + PartialEq + std::fmt::Debug>(
        &mut self,
        label: &str,
        base: &str,
        field: &str,
    ) {
        self.seen.insert(label.to_owned());
        let sep = if base.is_empty() { "" } else { "," };
        let absent: T = parse(&format!("{{{base}}}"));
        for value in ["null", "{}", "[]", r#""""#, "0"] {
            let text = format!(r#"{{{base}{sep}"{field}":{value}}}"#);
            let parsed: T = parse(&text);
            assert_ne!(absent, parsed, "{label}: {value} differs from absent");
            assert_eq!(
                json(&parsed),
                text,
                "{label}: {value} comes back as written"
            );
        }
    }

    /// A field with a default that is not an option: absent is the default,
    /// `null` is malformed, and the default written out reads back the same.
    fn defaulted<T: serde::de::DeserializeOwned + Serialize + PartialEq + std::fmt::Debug>(
        &mut self,
        label: &str,
        base: &str,
        field: &str,
        explicit_default: &str,
    ) {
        self.seen.insert(label.to_owned());
        let sep = if base.is_empty() { "" } else { "," };
        let absent: T = parse(&format!("{{{base}}}"));
        assert_refused::<T>(&format!(r#"{{{base}{sep}"{field}":null}}"#));
        let explicit: T = parse(&format!(r#"{{{base}{sep}"{field}":{explicit_default}}}"#));
        assert_eq!(absent, explicit, "{label}: the default spelt out");
    }
}

/// G5 (final review 5): the matrix of absent, `null` and empty over every
/// optional field of every exported type, and a check that it is complete: the
/// optional fields are found in the exported schemas, so a new one without an
/// entry fails here.
#[test]
fn the_optional_field_matrix_is_complete() {
    let mut m = Matrix::default();
    let pd = format!(r#"{{"lineage":{LINEAGE_WIRE}}}"#);
    let model = r#""model":{"id":"m"},"messages":[]"#;

    m.plain::<ApiError>(
        "ApiError.provider_code",
        r#""code":"server","message":"m""#,
        "provider_code",
        Some(r#""""#),
    );
    m.plain::<ApiError>(
        "ApiError.request_id",
        r#""code":"server","message":"m""#,
        "request_id",
        Some(r#""""#),
    );
    m.plain::<ApiError>(
        "ApiError.retry_after_ms",
        r#""code":"server","message":"m""#,
        "retry_after_ms",
        Some("0"),
    );
    m.plain::<ApiError>(
        "ApiError.status",
        r#""code":"server","message":"m""#,
        "status",
        Some("0"),
    );
    m.raw::<ApiError>(
        "ApiError.details",
        r#""code":"server","message":"m","retryable":false"#,
        "details",
    );
    m.defaulted::<ApiError>(
        "ApiError.retryable",
        r#""code":"server","message":"m""#,
        "retryable",
        "false",
    );
    m.plain::<CachePolicy>("CachePolicy.key", "", "key", Some(r#""""#));
    m.plain::<CachePolicy>("CachePolicy.ttl", "", "ttl", Some(r#""""#));
    m.defaulted::<CachePolicy>(
        "CachePolicy.breakpoints",
        "",
        "breakpoints",
        r#"{"kind":"system_and_tools"}"#,
    );
    m.defaulted::<CachePolicy>("CachePolicy.one_off", "", "one_off", "false");
    m.plain::<Done>("Done.stop_raw", "", "stop_raw", Some(r#""""#));
    m.raw::<Done>("Done.raw_usage", "", "raw_usage");
    m.plain::<ImageBlock>(
        "ImageBlock.detail",
        r#""media":"i","data":"d""#,
        "detail",
        Some(r#""""#),
    );
    m.plain::<ImageBlock>(
        "ImageBlock.provider_data",
        r#""media":"i","data":"d""#,
        "provider_data",
        None,
    );
    m.plain::<Metadata>("Metadata.call", "", "call", Some(r#""""#));
    m.plain::<Metadata>("Metadata.turn", "", "turn", Some(r#""""#));
    m.plain::<Metadata>("Metadata.thread", "", "thread", None);
    m.plain::<ModelRef>(
        "ModelRef.provider",
        r#""id":"m""#,
        "provider",
        Some(r#""""#),
    );
    m.raw::<ProviderData>(
        "ProviderData.opaque",
        &format!(r#""lineage":{LINEAGE_WIRE}"#),
        "opaque",
    );
    m.plain::<Request>("Request.max_tokens", model, "max_tokens", Some("0"));
    m.plain::<Request>("Request.temperature", model, "temperature", Some("0.0"));
    m.plain::<Request>("Request.thinking", model, "thinking", Some(r#""off""#));
    m.plain::<Request>(
        "Request.tool_choice",
        model,
        "tool_choice",
        Some(r#"{"kind":"none"}"#),
    );
    m.defaulted::<Request>("Request.cache", model, "cache", "{}");
    m.defaulted::<Request>("Request.metadata", model, "metadata", "{}");
    m.defaulted::<Request>("Request.requires", model, "requires", "[]");
    m.defaulted::<Request>("Request.stop", model, "stop", "[]");
    m.defaulted::<Request>("Request.stream", model, "stream", "true");
    m.defaulted::<Request>("Request.system", model, "system", "[]");
    m.defaulted::<Request>("Request.tools", model, "tools", "[]");
    m.plain::<TextBlock>(
        "TextBlock.provider_data",
        r#""text":"t""#,
        "provider_data",
        None,
    );
    m.plain::<ThinkingBlock>(
        "ThinkingBlock.provider_data",
        r#""text":"t""#,
        "provider_data",
        None,
    );
    // A signature needs provider data: `""` is a value only with it.
    m.plain::<ThinkingBlock>(
        "ThinkingBlock.signature",
        r#""text":"t""#,
        "signature",
        None,
    );
    let signed: ThinkingBlock = parse(&format!(
        r#"{{"text":"t","signature":"","provider_data":{pd}}}"#
    ));
    assert_eq!(signed.signature(), Some(""));
    assert!(json(&signed).contains(r#""signature":"""#));
    assert_refused::<ThinkingBlock>(r#"{"text":"t","signature":""}"#);
    m.plain::<ToolResultBlock>(
        "ToolResultBlock.name",
        r#""tool_use_id":"c","content":[]"#,
        "name",
        Some(r#""""#),
    );
    m.plain::<ToolResultBlock>(
        "ToolResultBlock.provider_data",
        r#""tool_use_id":"c","content":[]"#,
        "provider_data",
        None,
    );
    m.defaulted::<ToolResultBlock>(
        "ToolResultBlock.is_error",
        r#""tool_use_id":"c","content":[]"#,
        "is_error",
        "false",
    );
    m.plain::<ToolSpec>(
        "ToolSpec.strict",
        r#""name":"n","description":"d","parameters":{}"#,
        "strict",
        Some("false"),
    );
    m.plain::<ToolUseBlock>(
        "ToolUseBlock.provider_data",
        r#""id":"i","name":"n","input":{}"#,
        "provider_data",
        None,
    );
    // `Usage.cost`: `null` is absent, and an empty object is not a cost.
    m.plain::<Usage>(
        "LlmUsage.cost",
        r#""input":0,"output":0,"cache_read":0,"cache_write":0,"reasoning":0,"known":true"#,
        "cost",
        None,
    );
    // The same `provider_data: null` on the same blocks, as tagged blocks in a message.
    for (kind, body) in [
        ("thinking", r#""text":"t""#),
        ("tool_use", r#""id":"i","name":"n","input":{}"#),
        ("tool_result", r#""tool_use_id":"c","content":[]"#),
        ("image", r#""media":"i","data":"d""#),
        ("text", r#""text":"t""#),
    ] {
        let absent: Block = parse(&format!(r#"{{"kind":"{kind}",{body}}}"#));
        let null: Block = parse(&format!(
            r#"{{"kind":"{kind}",{body},"provider_data":null}}"#
        ));
        assert_eq!(absent, null, "{kind}");
        assert!(!json(&null).contains("provider_data"), "{kind}");
        assert_refused::<Block>(&format!(
            r#"{{"kind":"{kind}",{body},"provider_data":{{}}}}"#
        ));
    }
    // Stream events: the optional fields of `start` and of the three end events.
    let mut seen = std::mem::take(&mut m.seen);
    let start = |extra: &str| format!(r#"{{"kind":"start","model":{{"id":"m"}}{extra}}}"#);
    assert_eq!(
        parse::<StreamEvent>(&start("")),
        parse::<StreamEvent>(&start(r#","request_id":null"#))
    );
    assert_ne!(
        parse::<StreamEvent>(&start("")),
        parse::<StreamEvent>(&start(r#","request_id":"""#))
    );
    seen.insert("StreamEvent[start].request_id".to_owned());
    for kind in ["text_end", "thinking_end", "tool_use_end"] {
        let end = |extra: &str| format!(r#"{{"kind":"{kind}","index":0{extra}}}"#);
        assert_eq!(
            parse::<StreamEvent>(&end("")),
            parse::<StreamEvent>(&end(r#","provider_data":null"#))
        );
        assert_refused::<StreamEvent>(&end(r#","provider_data":{}"#));
        seen.insert(format!("StreamEvent[{kind}].provider_data"));
    }
    m.seen = seen;

    // The optional fields of the exported schemas: every property that is not required.
    let mut wanted = std::collections::BTreeSet::new();
    for entry in seam_llm::schemas() {
        let schema = entry.schema.clone().to_value();
        let mut nodes: Vec<(String, serde_json::Value)> = vec![(
            schema["title"].as_str().unwrap_or("?").to_owned(),
            schema.clone(),
        )];
        if let Some(defs) = schema["$defs"].as_object() {
            nodes.extend(defs.iter().map(|(name, node)| (name.clone(), node.clone())));
        }
        let mut variants = Vec::new();
        for (name, node) in &nodes {
            for branch in node["oneOf"].as_array().into_iter().flatten() {
                if let Some(kind) = branch["properties"]["kind"]["const"].as_str() {
                    variants.push((format!("{name}[{kind}]"), branch.clone()));
                }
            }
        }
        nodes.extend(variants);
        for (name, node) in nodes {
            let required: Vec<&str> = node["required"]
                .as_array()
                .map(|list| list.iter().filter_map(serde_json::Value::as_str).collect())
                .unwrap_or_default();
            for field in node["properties"]
                .as_object()
                .into_iter()
                .flat_map(|p| p.keys())
            {
                if !required.contains(&field.as_str()) && field != "kind" {
                    wanted.insert(format!("{name}.{field}"));
                }
            }
        }
    }
    assert!(wanted.len() >= 40, "{wanted:?}");
    assert_eq!(
        m.seen.iter().collect::<Vec<_>>(),
        wanted.iter().collect::<Vec<_>>(),
        "optional fields of the exported schemas against the matrix"
    );
}

/// G3 (final review 3): the reference text of the cache types gives the true
/// reason unknown fields are ignored, and no longer says caching cannot change
/// what is spent.
#[test]
fn cache_types_state_the_requires_rule() {
    for name in ["cache_policy", "cache_breakpoints"] {
        let description = seam_llm::schemas()
            .into_iter()
            .find(|entry| entry.name == name)
            .and_then(|entry| {
                entry.schema.to_value()["description"]
                    .as_str()
                    .map(str::to_owned)
            })
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            description.contains("limits spend or retention is only ever sent with a capability named in the request's `requires`"),
            "{name}: {description}"
        );
        assert!(
            !description.contains("never what the model may do or spend"),
            "{name}"
        );
        assert!(!description.contains("cost"), "{name}");
    }
}
