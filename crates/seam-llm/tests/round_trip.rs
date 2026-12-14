//! Property tests (`plans/areas/15-models.md`, L1 "Done when"):
//! - Every public type round-trips through JSON (serialize -> parse == original).
//! - Open enums, unknown tagged block/event kinds and `RawJson` fields preserve
//!   unknown future values byte-for-byte on parse -> serialize.
//! - Unknown extra fields on structs and known variants are ignored.
//! - Arbitrary bytes never panic any decoder.

use std::fmt::Debug;

use proptest::prelude::*;
use seam_base::{Incarnation, NodeId, ThreadId};
use seam_llm::{
    ApiError, ApiErrorCode, Block, CacheBreakpoints, CachePolicy, CacheTtl, Cost, Done, FamilyId,
    ImageBlock, ImageDetail, Lineage, Message, Metadata, ModelRef, ProviderData, RawJson, Request,
    Role, StopReason, StreamEvent, SystemSection, TextBlock, Thinking, ThinkingBlock, ToolChoice,
    ToolResultBlock, ToolSpec, ToolUseBlock, Usage,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn round_trip<T>(value: &T) -> Result<(), TestCaseError>
where
    T: Debug + PartialEq + Serialize + DeserializeOwned,
{
    let json = serde_json::to_string(value)?;
    let back = serde_json::from_str::<T>(&json)?;
    prop_assert_eq!(&back, value, "{}", json);
    // `PartialEq` on floats cannot tell `-0.0` from `0.0`; the text can.
    prop_assert_eq!(serde_json::to_string(&back)?, json);
    Ok(())
}

macro_rules! open_value {
    ($name:ident) => {
        prop_oneof![
            proptest::sample::select($name::KNOWN),
            any::<String>().prop_map($name::from_wire),
        ]
    };
}

fn json_string() -> impl Strategy<Value = String> {
    any::<String>().prop_map(|text| Value::from(text).to_string())
}

/// JSON text as a peer or provider might write it: integers wider than 64 bits,
/// high-precision floats, huge exponents, repeated keys, spaces, `null`. No
/// white space around the whole value.
fn json_text() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        Just("null".to_owned()),
        Just("true".to_owned()),
        Just("false".to_owned()),
        "-?[1-9][0-9]{0,40}",
        r"-?(0|[1-9][0-9]{0,20})\.[0-9]{1,24}([eE][+-]?[0-9]{1,3})?",
        json_string(),
    ];
    leaf.prop_recursive(3, 16, 4, |inner| {
        let space = || "[ \t\n]{0,2}";
        let item = (space(), inner.clone(), space())
            .prop_map(|(before, value, after)| format!("{before}{value}{after}"));
        let entry = (json_string(), space(), inner)
            .prop_map(|(key, space, value)| format!("{key}:{space}{value}"));
        prop_oneof![
            proptest::collection::vec(item, 0..4)
                .prop_map(|items| format!("[{}]", items.join(","))),
            proptest::collection::vec(entry, 0..4)
                .prop_map(|entries| format!("{{{}}}", entries.join(","))),
        ]
    })
}

fn raw_json() -> impl Strategy<Value = RawJson> {
    json_text().prop_filter_map("invalid json", |text| RawJson::from_text(text).ok())
}

fn finite_f64() -> impl Strategy<Value = f64> {
    any::<f64>().prop_filter("must be finite", |x| x.is_finite())
}

fn model_ref() -> impl Strategy<Value = ModelRef> {
    (proptest::option::of(any::<String>()), any::<String>())
        .prop_map(|(provider, id)| ModelRef { provider, id })
}

fn lineage() -> impl Strategy<Value = Lineage> {
    (
        open_value!(FamilyId),
        any::<String>(),
        any::<String>(),
        any::<String>(),
        any::<String>(),
    )
        .prop_map(|(family, provider, model, account, prefix)| Lineage {
            family,
            provider,
            model,
            account,
            prefix,
        })
}

fn provider_data() -> impl Strategy<Value = ProviderData> {
    (lineage(), proptest::option::of(raw_json()))
        .prop_map(|(lineage, opaque)| ProviderData { lineage, opaque })
}

fn unknown_object(known: &'static [&'static str]) -> impl Strategy<Value = String> {
    let future_kind = "[a-z][a-z0-9_]{0,16}".prop_filter("must not be a known kind", move |k| {
        !known.contains(&k.as_str())
    });
    let extra_entry = (
        "[a-z][a-z0-9_]{0,12}".prop_filter("must not be kind", |k| k != "kind"),
        json_text(),
    )
        .prop_map(|(key, val)| format!(r#"{}:{val}"#, Value::from(key)));
    (future_kind, proptest::collection::vec(extra_entry, 0..4)).prop_map(|(kind, extras)| {
        let mut fields = vec![format!(r#""kind":{}"#, Value::from(kind))];
        fields.extend(extras);
        format!("{{{}}}", fields.join(","))
    })
}

fn unknown_block() -> impl Strategy<Value = Block> {
    const KNOWN: &[&str] = &["text", "thinking", "tool_use", "tool_result", "image"];
    unknown_object(KNOWN).prop_filter_map("invalid unknown block", |text| {
        Block::from_raw(RawJson::from_text(text).ok()?).ok()
    })
}

fn text_block() -> impl Strategy<Value = TextBlock> {
    (any::<String>(), proptest::option::of(provider_data())).prop_map(|(text, provider_data)| {
        TextBlock {
            text,
            provider_data,
        }
    })
}

/// A thinking block as the constructors allow it: plain, or replayable with a
/// signature or without.
fn thinking_block() -> impl Strategy<Value = ThinkingBlock> {
    prop_oneof![
        any::<String>().prop_map(ThinkingBlock::plain),
        (
            any::<String>(),
            proptest::option::of(any::<String>()),
            provider_data()
        )
            .prop_map(|(text, signature, pd)| ThinkingBlock::replayable(text, signature, pd)),
    ]
}

fn tool_use_block() -> impl Strategy<Value = ToolUseBlock> {
    (
        any::<String>(),
        any::<String>(),
        raw_json(),
        proptest::option::of(provider_data()),
    )
        .prop_map(|(id, name, input, provider_data)| ToolUseBlock {
            id,
            name,
            input,
            provider_data,
        })
}

fn image_block() -> impl Strategy<Value = ImageBlock> {
    (
        any::<String>(),
        any::<String>(),
        proptest::option::of(open_value!(ImageDetail)),
        proptest::option::of(provider_data()),
    )
        .prop_map(|(media, data, detail, provider_data)| ImageBlock {
            media,
            data,
            detail,
            provider_data,
        })
}

fn tool_result_block(
    content: impl Strategy<Value = Vec<Block>>,
) -> impl Strategy<Value = ToolResultBlock> {
    (
        any::<String>(),
        proptest::option::of(any::<String>()),
        content,
        any::<bool>(),
        proptest::option::of(provider_data()),
    )
        .prop_map(
            |(tool_use_id, name, content, is_error, provider_data)| ToolResultBlock {
                tool_use_id,
                name,
                content,
                is_error,
                provider_data,
            },
        )
}

fn block() -> impl Strategy<Value = Block> {
    let leaf = prop_oneof![
        text_block().prop_map(Block::Text),
        thinking_block().prop_map(Block::Thinking),
        tool_use_block().prop_map(Block::ToolUse),
        image_block().prop_map(Block::Image),
        unknown_block(),
    ];

    leaf.prop_recursive(3, 16, 3, |inner| {
        tool_result_block(proptest::collection::vec(inner, 0..3)).prop_map(Block::ToolResult)
    })
}

fn role() -> impl Strategy<Value = Role> {
    prop_oneof![Just(Role::User), Just(Role::Assistant)]
}

fn message() -> impl Strategy<Value = Message> {
    (role(), proptest::collection::vec(block(), 0..4))
        .prop_map(|(role, content)| Message { role, content })
}

fn system_section() -> impl Strategy<Value = SystemSection> {
    (any::<String>(), any::<String>()).prop_map(|(name, text)| SystemSection { name, text })
}

fn tool_spec() -> impl Strategy<Value = ToolSpec> {
    (
        any::<String>(),
        any::<String>(),
        raw_json(),
        proptest::option::of(any::<bool>()),
    )
        .prop_map(|(name, description, parameters, strict)| ToolSpec {
            name,
            description,
            parameters,
            strict,
        })
}

fn tool_choice() -> impl Strategy<Value = ToolChoice> {
    prop_oneof![
        Just(ToolChoice::Auto),
        Just(ToolChoice::None),
        Just(ToolChoice::Required),
        any::<String>().prop_map(|name| ToolChoice::Tool { name }),
    ]
}

fn thinking() -> impl Strategy<Value = Thinking> {
    proptest::sample::select(Thinking::ALL)
}

fn cache_breakpoints() -> impl Strategy<Value = CacheBreakpoints> {
    prop_oneof![
        Just(CacheBreakpoints::None),
        Just(CacheBreakpoints::System),
        Just(CacheBreakpoints::SystemAndTools),
        any::<u32>().prop_map(|turns| CacheBreakpoints::LastTurns { turns }),
    ]
}

fn cache_policy() -> impl Strategy<Value = CachePolicy> {
    (
        cache_breakpoints(),
        proptest::option::of(open_value!(CacheTtl)),
        any::<bool>(),
        proptest::option::of(any::<String>()),
    )
        .prop_map(|(breakpoints, ttl, one_off, key)| CachePolicy {
            breakpoints,
            ttl,
            one_off,
            key,
        })
}

fn thread_id() -> impl Strategy<Value = ThreadId> {
    (any::<u64>(), any::<u64>(), any::<u64>())
        .prop_map(|(node, inc, counter)| ThreadId::new(NodeId(node), Incarnation(inc), counter))
}

fn metadata() -> impl Strategy<Value = Metadata> {
    (
        proptest::option::of(thread_id()),
        proptest::option::of(any::<String>()),
        proptest::option::of(any::<String>()),
    )
        .prop_map(|(thread, turn, call)| Metadata { thread, turn, call })
}

fn request() -> impl Strategy<Value = Request> {
    (
        model_ref(),
        proptest::collection::vec(system_section(), 0..3),
        proptest::collection::vec(message(), 0..3),
        proptest::collection::vec(tool_spec(), 0..3),
        proptest::option::of(tool_choice()),
        proptest::option::of(thinking()),
        proptest::option::of(any::<u64>()),
        proptest::collection::vec(any::<String>(), 0..3),
        proptest::option::of(finite_f64()),
        cache_policy(),
        metadata(),
        Just(true),
    )
        .prop_map(
            |(
                model,
                system,
                messages,
                tools,
                tool_choice,
                thinking,
                max_tokens,
                stop,
                temperature,
                cache,
                metadata,
                stream,
            )| Request {
                requires: Vec::new(),
                model,
                system,
                messages,
                tools,
                tool_choice,
                thinking,
                max_tokens,
                stop,
                temperature,
                cache,
                metadata,
                stream,
            },
        )
}

fn cost() -> impl Strategy<Value = Cost> {
    (
        finite_f64(),
        finite_f64(),
        finite_f64(),
        finite_f64(),
        finite_f64(),
    )
        .prop_map(|(input, output, cache_read, cache_write, total)| Cost {
            input,
            output,
            cache_read,
            cache_write,
            total,
        })
}

fn usage() -> impl Strategy<Value = Usage> {
    (
        any::<u64>(),
        any::<u64>(),
        any::<u64>(),
        any::<u64>(),
        any::<u64>(),
        proptest::option::of(cost()),
        any::<bool>(),
    )
        .prop_map(
            |(input, output, cache_read, cache_write, reasoning, cost, known)| Usage {
                input,
                output,
                cache_read,
                cache_write,
                reasoning,
                cost,
                known,
            },
        )
}

fn api_error() -> impl Strategy<Value = ApiError> {
    (
        open_value!(ApiErrorCode),
        any::<String>(),
        proptest::option::of(any::<u16>()),
        any::<bool>(),
        proptest::option::of(any::<u64>()),
        proptest::option::of(any::<String>()),
        proptest::option::of(any::<String>()),
        proptest::option::of(raw_json()),
    )
        .prop_map(
            |(
                code,
                message,
                status,
                retryable,
                retry_after_ms,
                provider_code,
                request_id,
                details,
            )| ApiError {
                code,
                message,
                status,
                retryable,
                retry_after_ms,
                provider_code,
                request_id,
                details,
            },
        )
}

fn done() -> impl Strategy<Value = Done> {
    (
        proptest::option::of(raw_json()),
        proptest::option::of(any::<String>()),
    )
        .prop_map(|(raw_usage, stop_raw)| Done {
            raw_usage,
            stop_raw,
        })
}

fn unknown_stream_event() -> impl Strategy<Value = StreamEvent> {
    const KNOWN: &[&str] = &[
        "start",
        "text_start",
        "text_delta",
        "text_end",
        "thinking_start",
        "thinking_delta",
        "thinking_signature",
        "thinking_end",
        "tool_use_start",
        "tool_input_delta",
        "tool_use_end",
        "usage",
        "stop",
        "error",
    ];
    unknown_object(KNOWN).prop_filter_map("invalid unknown stream event", |text| {
        StreamEvent::from_raw(RawJson::from_text(text).ok()?).ok()
    })
}

fn stream_event() -> impl Strategy<Value = StreamEvent> {
    prop_oneof![
        (model_ref(), proptest::option::of(any::<String>()))
            .prop_map(|(model, request_id)| StreamEvent::Start { model, request_id }),
        any::<u32>().prop_map(|index| StreamEvent::TextStart { index }),
        (any::<u32>(), any::<String>())
            .prop_map(|(index, delta)| StreamEvent::TextDelta { index, delta }),
        (any::<u32>(), proptest::option::of(provider_data())).prop_map(|(index, provider_data)| {
            StreamEvent::TextEnd {
                index,
                provider_data,
            }
        }),
        any::<u32>().prop_map(|index| StreamEvent::ThinkingStart { index }),
        (any::<u32>(), any::<String>())
            .prop_map(|(index, delta)| StreamEvent::ThinkingDelta { index, delta }),
        (any::<u32>(), any::<String>())
            .prop_map(|(index, delta)| { StreamEvent::ThinkingSignature { index, delta } }),
        (any::<u32>(), proptest::option::of(provider_data())).prop_map(|(index, provider_data)| {
            StreamEvent::ThinkingEnd {
                index,
                provider_data,
            }
        }),
        (any::<u32>(), any::<String>(), any::<String>())
            .prop_map(|(index, id, name)| { StreamEvent::ToolUseStart { index, id, name } }),
        (any::<u32>(), any::<String>())
            .prop_map(|(index, delta)| StreamEvent::ToolInputDelta { index, delta }),
        (any::<u32>(), proptest::option::of(provider_data())).prop_map(|(index, provider_data)| {
            StreamEvent::ToolUseEnd {
                index,
                provider_data,
            }
        }),
        usage().prop_map(StreamEvent::Usage),
        open_value!(StopReason).prop_map(|reason| StreamEvent::Stop { reason }),
        api_error().prop_map(StreamEvent::Error),
        unknown_stream_event(),
    ]
}

proptest! {
    #[test]
    fn request_round_trips(value in request()) {
        round_trip(&value)?;
    }

    #[test]
    fn message_and_block_round_trip(msg in message(), blk in block()) {
        round_trip(&msg)?;
        round_trip(&blk)?;
    }

    /// The five standalone block codecs round-trip on their own, and each
    /// writes the tagged block's bytes minus the tag.
    #[test]
    fn standalone_block_codecs_round_trip(
        text in text_block(),
        thinking in thinking_block(),
        tool_use in tool_use_block(),
        image in image_block(),
        result in tool_result_block(proptest::collection::vec(block(), 0..3)),
    ) {
        round_trip(&text)?;
        round_trip(&thinking)?;
        round_trip(&tool_use)?;
        round_trip(&image)?;
        round_trip(&result)?;
        let tagged = [
            (serde_json::to_string(&Block::Text(text.clone()))?, serde_json::to_string(&text)?, "text"),
            (serde_json::to_string(&Block::Thinking(thinking.clone()))?, serde_json::to_string(&thinking)?, "thinking"),
            (serde_json::to_string(&Block::ToolUse(tool_use.clone()))?, serde_json::to_string(&tool_use)?, "tool_use"),
            (serde_json::to_string(&Block::Image(image.clone()))?, serde_json::to_string(&image)?, "image"),
            (serde_json::to_string(&Block::ToolResult(result.clone()))?, serde_json::to_string(&result)?, "tool_result"),
        ];
        for (tagged, standalone, kind) in tagged {
            prop_assert_eq!(
                tagged,
                standalone.replacen('{', &format!(r#"{{"kind":"{kind}","#), 1)
            );
        }
    }

    #[test]
    fn stream_event_usage_error_and_done_round_trip(
        event in stream_event(),
        u in usage(),
        err in api_error(),
        d in done(),
        family in open_value!(FamilyId),
    ) {
        round_trip(&event)?;
        round_trip(&u)?;
        round_trip(&err)?;
        round_trip(&d)?;
        round_trip(&family)?;
    }

    /// Open string enums keep every spelling and never put a known spelling in `Unknown`.
    #[test]
    fn open_enums_keep_meaning(
        family_text in prop_oneof![
            any::<String>(),
            proptest::sample::select(FamilyId::KNOWN).prop_map(|v| v.to_string()),
        ],
        stop_text in prop_oneof![
            any::<String>(),
            proptest::sample::select(StopReason::KNOWN).prop_map(|v| v.to_string()),
        ],
        code_text in prop_oneof![
            any::<String>(),
            proptest::sample::select(ApiErrorCode::KNOWN).prop_map(|v| v.to_string()),
        ],
        detail_text in prop_oneof![
            any::<String>(),
            proptest::sample::select(ImageDetail::KNOWN).prop_map(|v| v.to_string()),
        ],
        ttl_text in prop_oneof![
            any::<String>(),
            proptest::sample::select(CacheTtl::KNOWN).prop_map(|v| v.to_string()),
        ],
    ) {
        let family = FamilyId::from_wire(family_text.clone());
        prop_assert_eq!(family.as_str(), family_text.as_str());
        prop_assert_eq!(
            FamilyId::KNOWN.contains(&family),
            FamilyId::KNOWN.iter().any(|k| k.as_str() == family_text)
        );
        round_trip(&family)?;

        let stop = StopReason::from_wire(stop_text.clone());
        prop_assert_eq!(stop.as_str(), stop_text.as_str());
        prop_assert_eq!(
            StopReason::KNOWN.contains(&stop),
            StopReason::KNOWN.iter().any(|k| k.as_str() == stop_text)
        );
        round_trip(&stop)?;

        let code = ApiErrorCode::from_wire(code_text.clone());
        prop_assert_eq!(code.as_str(), code_text.as_str());
        prop_assert_eq!(
            ApiErrorCode::KNOWN.contains(&code),
            ApiErrorCode::KNOWN.iter().any(|k| k.as_str() == code_text)
        );
        round_trip(&code)?;

        let detail = ImageDetail::from_wire(detail_text.clone());
        prop_assert_eq!(detail.as_str(), detail_text.as_str());
        prop_assert_eq!(
            ImageDetail::KNOWN.contains(&detail),
            ImageDetail::KNOWN.iter().any(|k| k.as_str() == detail_text)
        );
        round_trip(&detail)?;

        let ttl = CacheTtl::from_wire(ttl_text.clone());
        prop_assert_eq!(ttl.as_str(), ttl_text.as_str());
        prop_assert_eq!(
            CacheTtl::KNOWN.contains(&ttl),
            CacheTtl::KNOWN.iter().any(|k| k.as_str() == ttl_text)
        );
        round_trip(&ttl)?;
    }

    /// Parse then serialize of unknown future block and stream event kinds
    /// preserves the raw JSON text byte-for-byte.
    #[test]
    fn unknown_blocks_and_events_preserve_wire_bytes(
        block_wire in unknown_object(&["text", "thinking", "tool_use", "tool_result", "image"]),
        event_wire in unknown_object(&[
            "start",
            "text_start",
            "text_delta",
            "text_end",
            "thinking_start",
            "thinking_delta",
            "thinking_signature",
            "thinking_end",
            "tool_use_start",
            "tool_input_delta",
            "tool_use_end",
            "usage",
            "stop",
            "error",
        ]),
    ) {
        let block: Block = serde_json::from_str(&block_wire)?;
        prop_assert!(matches!(block, Block::Unknown(_)));
        prop_assert_eq!(serde_json::to_string(&block)?, block_wire);

        let event: StreamEvent = serde_json::from_str(&event_wire)?;
        prop_assert!(matches!(event, StreamEvent::Unknown(_)));
        prop_assert_eq!(serde_json::to_string(&event)?, event_wire);
    }

    /// Parse then serialize of `ApiError.details`, `Done.raw_usage` and
    /// `ProviderData.opaque` preserves raw JSON byte-for-byte, `null` vs absent included.
    #[test]
    fn raw_fields_come_back_byte_for_byte(
        code in open_value!(ApiErrorCode),
        message in any::<String>(),
        payload in proptest::option::of(json_text()),
    ) {
        let details_part = payload
            .as_deref()
            .map_or_else(String::new, |p| format!(r#","details":{p}"#));
        let err_wire = format!(
            r#"{{"code":{},"message":{},"retryable":false{details_part}}}"#,
            Value::from(code.as_str()),
            Value::from(message.as_str()),
        );
        let parsed: ApiError = serde_json::from_str(&err_wire)?;
        prop_assert_eq!(parsed.details.as_ref().map(RawJson::get), payload.as_deref());
        prop_assert_eq!(serde_json::to_string(&parsed)?, err_wire);

        let done_wire = payload
            .as_deref()
            .map_or_else(|| "{}".to_owned(), |p| format!(r#"{{"raw_usage":{p}}}"#));
        let done: Done = serde_json::from_str(&done_wire)?;
        prop_assert_eq!(done.raw_usage.as_ref().map(RawJson::get), payload.as_deref());
        prop_assert_eq!(serde_json::to_string(&done)?, done_wire);

        let opaque_part = payload
            .as_deref()
            .map_or_else(String::new, |p| format!(r#","opaque":{p}"#));
        let pd_wire = format!(
            r#"{{"lineage":{{"family":"faux","provider":"p","model":"m","account":"a","prefix":"x"}}{opaque_part}}}"#
        );
        let pd: ProviderData = serde_json::from_str(&pd_wire)?;
        prop_assert_eq!(pd.opaque.as_ref().map(RawJson::get), payload.as_deref());
        prop_assert_eq!(serde_json::to_string(&pd)?, pd_wire);
    }

    /// Extra unknown fields on structs and known variants are ignored without failing.
    #[test]
    fn unknown_fields_on_known_types_are_ignored(
        extra_key in "[a-z][a-z0-9_]{0,10}".prop_filter("avoid known keys", |k| {
            !matches!(
                k.as_str(),
                "provider" | "id" | "kind" | "text" | "provider_data" | "code" | "message"
                    | "status" | "retryable" | "retry_after_ms" | "provider_code" | "request_id"
                    | "details" | "reason"
            )
        }),
        extra_val in any::<String>(),
    ) {
        let k = Value::from(extra_key);
        let v = Value::from(extra_val);

        let mr_wire = format!(r#"{{"id":"m1",{k}:{v}}}"#);
        let mr: ModelRef = serde_json::from_str(&mr_wire)?;
        prop_assert_eq!(mr, ModelRef::alias("m1"));

        let blk_wire = format!(r#"{{"kind":"text","text":"hi",{k}:{v}}}"#);
        let blk: Block = serde_json::from_str(&blk_wire)?;
        prop_assert_eq!(blk, Block::text("hi"));

        let ev_wire = format!(r#"{{"kind":"stop","reason":"end_turn",{k}:{v}}}"#);
        let ev: StreamEvent = serde_json::from_str(&ev_wire)?;
        prop_assert_eq!(ev, StreamEvent::Stop { reason: StopReason::EndTurn });

        let err_wire = format!(r#"{{"code":"server","message":"oops",{k}:{v}}}"#);
        let err: ApiError = serde_json::from_str(&err_wire)?;
        prop_assert_eq!(err, ApiError::new(ApiErrorCode::Server, "oops"));
    }

    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        let _ = serde_json::from_slice::<Request>(&bytes);
        let _ = serde_json::from_slice::<Message>(&bytes);
        let _ = serde_json::from_slice::<Block>(&bytes);
        let _ = serde_json::from_slice::<StreamEvent>(&bytes);
        let _ = serde_json::from_slice::<Usage>(&bytes);
        let _ = serde_json::from_slice::<Cost>(&bytes);
        let _ = serde_json::from_slice::<StopReason>(&bytes);
        let _ = serde_json::from_slice::<Done>(&bytes);
        let _ = serde_json::from_slice::<ApiError>(&bytes);
        let _ = serde_json::from_slice::<ModelRef>(&bytes);
        let _ = serde_json::from_slice::<FamilyId>(&bytes);
        let _ = serde_json::from_slice::<RawJson>(&bytes);
    }
}
