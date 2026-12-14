//! Items: the wire form of every kind, unknown kinds and variants passing
//! through byte for byte, the one spelling of an item's ID, and the schemas.

use std::fmt::Debug;

use proptest::prelude::*;
use regex::Regex;
use schemars::{JsonSchema, schema_for};
use seam_base::{Incarnation, NodeId, PaneId, ThreadId};
use seam_proto::item::{
    Approval, Assistant, Attachment, AttachmentKind, CallId, Compaction, ErrorItem, Item, ItemId,
    ItemKind, ModelChange, Note, Origin, SystemChange, ToolCall, ToolLink, ToolState, UnknownItem,
    Usage, User,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// The tags of the kinds this build knows.
const KNOWN: [&str; 10] = [
    "user",
    "assistant",
    "tool_call",
    "approval",
    "system_change",
    "model_change",
    "compaction",
    "usage",
    "note",
    "error",
];

fn round_trip<T>(value: &T) -> Result<(), TestCaseError>
where
    T: Debug + PartialEq + Serialize + DeserializeOwned,
{
    let json = serde_json::to_string(value)?;
    prop_assert_eq!(&serde_json::from_str::<T>(&json)?, value, "{}", json);
    Ok(())
}

/// A `JSON` value of any shape, a few levels deep.
fn value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            proptest::collection::vec((any::<String>(), inner), 0..4)
                .prop_map(|entries| Value::Object(entries.into_iter().collect())),
        ]
    })
}

fn text() -> impl Strategy<Value = String> {
    "[a-z ]{0,40}"
}

fn id(node: u64, incarnation: u64, counter: u64, position: u64) -> ItemId {
    ItemId::new(
        ThreadId::new(NodeId(node), Incarnation(incarnation), counter),
        position,
    )
}

fn item(body: ItemKind) -> Item {
    Item {
        id: id(0xab, 3, 17, 5),
        parent: Some(id(0xab, 3, 17, 4)),
        origin: Origin::Person,
        body,
    }
}

/// One item of every kind, with a little of everything in it.
fn every_kind() -> Vec<Item> {
    let pane = PaneId::new(NodeId(0xab), Incarnation(3), 9);
    vec![
        item(ItemKind::User(User {
            text: "fix the build".to_owned(),
            attachments: vec![Attachment {
                kind: AttachmentKind::File,
                name: "Cargo.lock".to_owned(),
            }],
            from: "person:alex@desktop".to_owned(),
        })),
        item(ItemKind::Assistant(Assistant {
            text: "Running the tests first.".to_owned(),
            reasoning: Some("the lock file is stale".to_owned()),
        })),
        item(ItemKind::ToolCall(ToolCall {
            call: CallId("call_1".to_owned()),
            name: "shell".to_owned(),
            arguments: json!({"command": "cargo test", "timeout": 300}),
            state: ToolState::Started { attempt: 1 },
            links: vec![ToolLink::Pane { pane }],
        })),
        item(ItemKind::ToolCall(ToolCall {
            call: CallId("call_1".to_owned()),
            name: "shell".to_owned(),
            arguments: json!({}),
            state: ToolState::Completed {
                result: json!({"exit_code": 0, "output": "ok"}),
            },
            links: vec![ToolLink::Diff {
                path: "Cargo.lock".to_owned(),
            }],
        })),
        item(ItemKind::ToolCall(ToolCall {
            call: CallId("call_2".to_owned()),
            name: "read".to_owned(),
            arguments: json!({"path": "none"}),
            state: ToolState::Failed {
                error: "no such file".to_owned(),
            },
            links: vec![],
        })),
        item(ItemKind::Approval(Approval {
            call: CallId("call_1".to_owned()),
        })),
        item(ItemKind::SystemChange(SystemChange::Section {
            name: "environment".to_owned(),
            text: "folder: /tmp".to_owned(),
        })),
        item(ItemKind::SystemChange(SystemChange::Tools {
            tools: vec!["read".to_owned(), "shell".to_owned()],
        })),
        item(ItemKind::ModelChange(ModelChange {
            model: "claude-opus-5".to_owned(),
            thinking: None,
        })),
        item(ItemKind::Compaction(Compaction {
            summary: "Earlier: the build was broken.".to_owned(),
        })),
        item(ItemKind::Usage(Usage {
            input: 1200,
            output: 340,
            cache_read: 10_000,
            cache_write: 2_000,
            reasoning: 500,
            known: true,
        })),
        item(ItemKind::Note(Note {
            from: "reviewer".to_owned(),
            text: "two findings".to_owned(),
        })),
        item(ItemKind::Error(ErrorItem {
            message: "the provider is overloaded".to_owned(),
            code: Some("overloaded".to_owned()),
        })),
    ]
}

/// Numbers as JSON text that a parsed number would not give back as it came:
/// more digits than a double keeps, exponents beyond its range, and spellings
/// a double would shorten.
fn raw_number() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("18446744073709551617".to_owned()),
        Just("-9223372036854775809".to_owned()),
        Just("123456789012345678901234567890".to_owned()),
        Just("1e400".to_owned()),
        Just("1e-400".to_owned()),
        Just("1E+2".to_owned()),
        Just("1.50".to_owned()),
        Just("-0.0".to_owned()),
        Just("0.1000000000000000055511151231257827".to_owned()),
        Just("9007199254740993".to_owned()),
    ]
}

/// JSON text of any shape, numbers kept as text, a few levels deep.
fn raw_value(depth: u32) -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        raw_number(),
        any::<bool>().prop_map(|b| b.to_string()),
        Just("null".to_owned()),
        text().prop_map(|s| format!("{s:?}")),
    ];
    leaf.prop_recursive(depth, 8, 2, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..3)
                .prop_map(|items| format!("[{}]", items.join(","))),
            proptest::collection::vec((text(), inner), 0..3).prop_map(|entries| {
                format!(
                    "{{{}}}",
                    entries
                        .into_iter()
                        .map(|(key, value)| format!("{key:?}:{value}"))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            }),
        ]
    })
}

fn number() -> impl Strategy<Value = u64> {
    prop_oneof![Just(0), Just(u64::MAX), 0..1000_u64, any::<u64>()]
}

proptest! {
    #[test]
    fn item_ids_round_trip(node in number(), incarnation in number(), counter in number(), position in number()) {
        let id = id(node, incarnation, counter, position);
        prop_assert_eq!(id.to_string().parse::<ItemId>(), Ok(id));
        round_trip(&id)?;
        prop_assert_eq!(id.thread(), ThreadId::new(NodeId(node), Incarnation(incarnation), counter));
        prop_assert_eq!(id.position(), position);
    }

    #[test]
    fn whatever_is_accepted_is_written_back_as_it_came(text in any::<String>()) {
        if let Ok(id) = text.parse::<ItemId>() {
            prop_assert_eq!(id.to_string(), text);
        }
    }

    #[test]
    fn items_round_trip(
        id_node in number(),
        id_counter in number(),
        position in number(),
        origin in prop_oneof![
            Just(Origin::Person), Just(Origin::Project), Just(Origin::Tool),
            Just(Origin::Agent), Just(Origin::Node), Just(Origin::from_wire("web")),
        ],
        text in text(),
        reasoning in proptest::option::of(text()),
        arguments in value(),
        result in value(),
        links in proptest::collection::vec(proptest::option::of(any::<u64>()), 0..3),
    ) {
        let links: Vec<ToolLink> = links
            .into_iter()
            .map(|pane| match pane {
                Some(counter) => ToolLink::Pane { pane: PaneId::new(NodeId(1), Incarnation(1), counter) },
                None => ToolLink::Diff { path: "a/b.rs".to_owned() },
            })
            .collect();
        let mut call = ToolCall {
            call: CallId("c".to_owned()),
            name: "shell".to_owned(),
            arguments,
            state: ToolState::Completed { result },
            links,
        };
        let mut value = Item {
            id: id(id_node, 3, id_counter, position),
            parent: None,
            origin,
            body: ItemKind::ToolCall(call.clone()),
        };
        round_trip(&value)?;
        let wire = serde_json::to_value(&value)?;
        prop_assert_eq!(&wire["id"], &serde_json::to_value(value.id)?);

        call.state = ToolState::Started { attempt: position };
        value.body = ItemKind::ToolCall(call);
        round_trip(&value)?;

        value.body = ItemKind::Assistant(Assistant { text, reasoning });
        round_trip(&value)?;
    }

    /// An unknown kind passes through byte for byte, whatever its tag, its
    /// fields' order, the digits and exponents of its numbers and the white
    /// space between its tokens: the text decoded is the text written back.
    #[test]
    fn unknown_kinds_pass_through_byte_for_byte(
        tag in "[a-z_]{1,20}",
        members in proptest::collection::vec((text(), raw_value(2)), 0..4),
        gap in "[ \\t\\n]{0,3}",
    ) {
        let mut body = String::new();
        for (key, value) in &members {
            body.push_str(&format!("{gap},{gap}{key:?}:{gap}{value}"));
        }
        let text = format!("{{{gap}\"kind\":{gap}\"{tag}\"{gap}{body}{gap}}}");
        let made = UnknownItem::from_text(text.clone());
        if KNOWN.contains(&tag.as_str()) {
            // A known kind is made as itself: an item of an "unknown" kind
            // with its tag is refused, so it can never be written under a
            // known tag with another kind's payload.
            let error = made.err().unwrap_or_else(|| panic!("made {tag}"));
            prop_assert!(error.to_string().contains("is a kind this build knows"));
            return Ok(());
        }
        let decoded: ItemKind = serde_json::from_str(&text)?;
        prop_assert_eq!(serde_json::to_string(&decoded)?, text.clone());
        let made = made?;
        prop_assert_eq!(made.kind(), tag);
        prop_assert_eq!(made.text(), text.as_str());
        prop_assert_eq!(decoded, ItemKind::Unknown(made.clone()));
        // Through an item, too: the same text, inside.
        let mut value = item(ItemKind::Unknown(made));
        value.id = id(0xab, 3, 17, 5);
        let item_text = serde_json::to_string(&value)?;
        let back: Item = serde_json::from_str(&item_text)?;
        prop_assert_eq!(back.clone(), value);
        prop_assert_eq!(serde_json::to_string(&back)?, item_text.clone());
        prop_assert!(item_text.contains(&text), "{item_text}");
    }
}

#[test]
fn the_wire_form_of_every_kind() {
    let pane = PaneId::new(NodeId(0xab), Incarnation(3), 9);
    for (item, kind) in every_kind().into_iter().zip([
        "user",
        "assistant",
        "tool_call",
        "tool_call",
        "tool_call",
        "approval",
        "system_change",
        "system_change",
        "model_change",
        "compaction",
        "usage",
        "note",
        "error",
    ]) {
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["id"], "thr_00000000000000ab_3_17.5");
        assert_eq!(json["parent"], "thr_00000000000000ab_3_17.4");
        assert_eq!(json["origin"], "person");
        assert_eq!(json["body"]["kind"], kind, "{json}");
        let text = serde_json::to_string(&item).unwrap();
        assert_eq!(
            serde_json::from_str::<Item>(&text).unwrap_or_else(|why| panic!("{why}: {text}")),
            item
        );
    }
    let user = serde_json::to_value(&every_kind()[0]).unwrap();
    assert_eq!(
        user["body"],
        json!({
            "kind": "user",
            "text": "fix the build",
            "attachments": [{"kind": "file", "name": "Cargo.lock"}],
            "from": "person:alex@desktop",
        })
    );
    let call = serde_json::to_value(&every_kind()[2]).unwrap();
    assert_eq!(
        call["body"]["state"],
        json!({"state": "started", "attempt": 1})
    );
    assert_eq!(
        call["body"]["links"],
        json!([{"link": "pane", "pane": pane.to_string()}])
    );
    assert_eq!(
        call["body"]["arguments"],
        json!({"command": "cargo test", "timeout": 300})
    );
    let error = serde_json::to_value(&every_kind()[12]).unwrap();
    assert_eq!(
        error["body"],
        json!({"kind": "error", "message": "the provider is overloaded", "code": "overloaded"})
    );
}

#[test]
fn optional_fields_are_left_out_and_may_be_absent() {
    let assistant = Assistant {
        text: "done".to_owned(),
        reasoning: None,
    };
    let json = serde_json::to_value(&assistant).unwrap();
    assert_eq!(json, json!({"text": "done"}));
    let back: Assistant = serde_json::from_value(json!({"text": "done", "future": 1})).unwrap();
    assert_eq!(back, assistant);
    let tool_call: ToolCall = serde_json::from_value(json!({
        "call": "c", "name": "read", "arguments": null,
        "state": {"state": "failed", "error": "enoent"}
    }))
    .unwrap();
    assert!(tool_call.links.is_empty());
    // A later field arrives as optional: absent on an older item, and left out
    // when it is none, so that the item is what it was.
    let error: ErrorItem = serde_json::from_value(json!({"message": "x"})).unwrap();
    assert_eq!(error.code, None);
    assert_eq!(
        serde_json::to_value(&error).unwrap(),
        json!({"message": "x"})
    );
    let error: ErrorItem =
        serde_json::from_value(json!({"message": "x", "code": "e_again"})).unwrap();
    assert_eq!(error.code.as_deref(), Some("e_again"));
}

#[test]
fn a_variant_this_build_does_not_know_passes_through() {
    // A newer node's tool state, link and system change: the item is the
    // known kind, the variant is kept as its text, and all of it is written
    // back as it came.
    let text = r#"{"id":"thr_00000000000000ab_3_17.5","parent":null,"origin":"node","body":{"kind":"tool_call","call":"c1","name":"write","arguments":{"path":"a"},"state":{"state": "queued", "eta": 1e400},"links":[{"link":"browser","port":18446744073709551617}]}}"#;
    let ItemKind::ToolCall(call) = serde_json::from_str::<Item>(text).unwrap().body else {
        panic!("not a tool call");
    };
    let ToolState::Unknown(state) = &call.state else {
        panic!("the state was not passed through: {:?}", call.state);
    };
    assert_eq!(state.tag(), "queued");
    assert_eq!(state.text(), r#"{"state": "queued", "eta": 1e400}"#);
    let ToolLink::Unknown(link) = &call.links[0] else {
        panic!("the link was not passed through");
    };
    assert_eq!(link.tag(), "browser");
    assert_eq!(serde_json::to_string(&call.state).unwrap(), state.text());
    assert_eq!(serde_json::to_string(&call.links[0]).unwrap(), link.text());

    let change = r#"{"kind":"system_change","change":"prompt_mode","mode":"strict"}"#;
    let ItemKind::SystemChange(SystemChange::Unknown(unknown)) =
        serde_json::from_str::<ItemKind>(change).unwrap()
    else {
        panic!("the change was not passed through");
    };
    assert_eq!(unknown.tag(), "prompt_mode");
    // The variant is written as it came; the item around it, a known kind,
    // is written again from its type.
    assert_eq!(
        serde_json::to_string(&SystemChange::Unknown(unknown.clone())).unwrap(),
        r#"{"change":"prompt_mode","mode":"strict"}"#
    );
    let written =
        serde_json::to_string(&ItemKind::SystemChange(SystemChange::Unknown(unknown))).unwrap();
    assert_eq!(
        serde_json::from_str::<ItemKind>(&written).unwrap(),
        serde_json::from_str::<ItemKind>(change).unwrap()
    );

    // A known variant is decoded into its type, and a field of it may not be
    // missing.
    let state: ToolState = serde_json::from_str(r#"{"state":"started","attempt":2}"#).unwrap();
    assert_eq!(state, ToolState::Started { attempt: 2 });
    let error = serde_json::from_str::<ToolState>(r#"{"state":"started"}"#).unwrap_err();
    assert!(
        error.to_string().contains("missing field `attempt`"),
        "{error}"
    );
    let error = serde_json::from_str::<ToolState>(r#"{"attempt":2}"#).unwrap_err();
    assert!(
        error.to_string().contains("missing field `state`"),
        "{error}"
    );
    let error = serde_json::from_str::<ToolState>(r#"{"state":7}"#).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("the state of a tool call is a string"),
        "{error}"
    );
}

#[test]
fn an_item_cannot_be_made_of_an_unknown_kind_this_build_knows() {
    // The one way to make an unknown item refuses every kind this build
    // knows, so that nothing is ever written under a known tag with another
    // kind's payload, and nothing decoded as an unknown item has a known tag.
    for tag in KNOWN {
        let made = UnknownItem::from_text(format!(r#"{{"kind":"{tag}","x":1}}"#));
        let error = made.err().unwrap_or_else(|| panic!("made {tag}"));
        assert!(
            error.to_string().contains("is a kind this build knows"),
            "{error}"
        );
        assert_eq!(error.code().as_str(), "invalid_params");
    }
    for text in [
        r#"[1,2]"#,
        r#""text""#,
        r#"{"x":1}"#,
        r#"{"kind":7}"#,
        r#"not json"#,
        r#"{"kind":"future"} {"kind":"other"}"#,
    ] {
        let made = UnknownItem::from_text(text.to_owned());
        assert!(made.is_err(), "{text:?}");
    }
    // Whatever the text, an unknown item reads back as it came.
    let made =
        UnknownItem::from_text(r#"{"kind":"future",  "payload": 1e400}"#.to_owned()).unwrap();
    assert_eq!(made.kind(), "future");
    assert_eq!(made.text(), r#"{"kind":"future",  "payload": 1e400}"#);
    let back: ItemKind = serde_json::from_str(made.text()).unwrap();
    assert_eq!(back, ItemKind::Unknown(made.clone()));
    assert_eq!(serde_json::to_string(&back).unwrap(), made.text());
}

#[test]
fn the_first_item_has_no_parent() {
    let mut first = every_kind()[1].clone();
    first.parent = None;
    let json = serde_json::to_value(&first).unwrap();
    assert_eq!(json["parent"], Value::Null);
    let back: Item = serde_json::from_value(json).unwrap();
    assert_eq!(back, first);
}

#[test]
fn a_broken_kind_is_an_error_that_names_it() {
    for (text, expected) in [
        (r#"{"text": "x"}"#, "missing field `kind`"),
        (r#"{"kind": 7}"#, "the kind of an item is a string"),
        (
            r#"{"kind": "assistant"}"#,
            "assistant item: missing field `text`",
        ),
        (
            r#"{"kind": "usage", "input": "many"}"#,
            "usage item: invalid type",
        ),
        // Every field of a known kind is required unless it is optional: what
        // an older build wrote without a later field still decodes.
        (
            r#"{"kind": "usage", "input": 1, "output": 2, "cache_read": 3, "cache_write": 4, "reasoning": 5}"#,
            "usage item: missing field `known`",
        ),
    ] {
        let error = serde_json::from_str::<ItemKind>(text)
            .err()
            .unwrap_or_else(|| panic!("accepted {text}"));
        assert!(error.to_string().contains(expected), "{text}: {error}");
    }
}

#[test]
fn one_spelling_of_an_item_id() {
    let thread = ThreadId::new(NodeId(0xab), Incarnation(3), 17);
    assert_eq!(
        ItemId::new(thread, 5).to_string(),
        "thr_00000000000000ab_3_17.5"
    );
    assert_eq!(thread.to_string(), "thr_00000000000000ab_3_17");
    for text in [
        "",
        "thr_00000000000000ab_3_17",
        "thr_00000000000000ab_3_17.",
        "thr_00000000000000ab_3_17.05",
        "thr_00000000000000ab_3_17.+5",
        "thr_00000000000000ab_3_17.-1",
        "thr_00000000000000ab_3_17.5.1",
        "thr_00000000000000ab_3_17.18446744073709551616",
        "thr_00000000000000ab_3.17.5",
        "pane_00000000000000ab_3_17.5",
        " thr_00000000000000ab_3_17.5",
        "thr_00000000000000ab_3_17.5\n",
    ] {
        let error = text
            .parse::<ItemId>()
            .err()
            .unwrap_or_else(|| panic!("accepted {text:?}"));
        assert!(
            error.to_string().contains("not an item id"),
            "{text:?}: {error}"
        );
        assert_eq!(error.code().as_str(), "invalid_params");
        assert!(
            serde_json::from_str::<ItemId>(&format!("\"{text}\"")).is_err(),
            "{text:?}"
        );
    }
    // The first item of a thread is at zero, and zero has one spelling.
    assert_eq!(
        "thr_00000000000000ab_3_17.0".parse::<ItemId>(),
        Ok(ItemId::new(thread, 0))
    );
}

/// The `pattern` an [`ItemId`] publishes in its schema.
fn pattern() -> Regex {
    let schema = schema_for!(ItemId).to_value();
    let pattern = schema["pattern"]
        .as_str()
        .unwrap_or_else(|| panic!("{schema}"));
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn the_schema_and_the_parser_agree() {
    let pattern = pattern();
    for text in [
        "thr_00000000000000ab_3_17.0",
        "thr_00000000000000ab_3_17.5",
        "thr_00000000000000ab_18446744073709551615_18446744073709551615.18446744073709551615",
    ] {
        assert!(pattern.is_match(text), "{text}");
        assert!(text.parse::<ItemId>().is_ok(), "{text}");
    }
    for text in [
        "",
        "thr_00000000000000ab_3_17",
        "thr_00000000000000ab_3_17.05",
        "thr_00000000000000ab_3_17.+5",
        "thr_00000000000000ab_03_17.5",
        "thr_00000000000000AB_3_17.5",
        "thr_00000000000000ab_3_17.5.1",
        "pane_00000000000000ab_3_17.5",
    ] {
        assert!(!pattern.is_match(text), "{text}");
        assert!(text.parse::<ItemId>().is_err(), "{text}");
    }
}

/// A description is reference text for any client; Rust examples and tests do
/// not belong in it.
fn no_code_blocks(schema: &Value) {
    match schema {
        Value::Object(map) => {
            if let Some(text) = map.get("description").and_then(Value::as_str) {
                assert!(!text.contains("```") && !text.contains("~~~"), "{text}");
            }
            map.values().for_each(no_code_blocks);
        }
        Value::Array(list) => list.iter().for_each(no_code_blocks),
        _ => {}
    }
}

fn schema<T: JsonSchema>() -> Value {
    let schema = schema_for!(T).to_value();
    no_code_blocks(&schema);
    assert!(
        schema["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty()),
        "no description: {schema}"
    );
    schema
}

/// Collects every string a schema names as a `const`.
fn constants(schema: &Value, found: &mut Vec<String>) {
    match schema {
        Value::Object(map) => {
            if let Some(text) = map.get("const").and_then(Value::as_str) {
                found.push(text.to_owned());
            }
            map.values().for_each(|value| constants(value, found));
        }
        Value::Array(list) => list.iter().for_each(|value| constants(value, found)),
        _ => {}
    }
}

/// The tags of the branches of a tagged kind's schema that carry a tag, in
/// the schema's order.
fn tagged_branches<'a>(schema: &'a Value, tag: &str) -> Vec<&'a str> {
    schema["oneOf"]
        .as_array()
        .unwrap_or_else(|| panic!("{schema}"))
        .iter()
        .filter_map(|branch| branch["properties"][tag]["const"].as_str())
        .collect()
}

/// The tags the branch for every unknown tag of a tagged kind's schema rules
/// out: the known ones.
fn open_branch<'a>(schema: &'a Value, tag: &str) -> &'a Value {
    schema["oneOf"]
        .as_array()
        .unwrap_or_else(|| panic!("{schema}"))
        .iter()
        .find_map(|branch| {
            branch["properties"][tag]
                .get("not")
                .and_then(|not| not.get("enum"))
        })
        .unwrap_or_else(|| panic!("no open branch in {schema}"))
}

#[test]
fn schemas() {
    let item = schema::<Item>();
    assert_eq!(item["type"], "object", "{item}");
    let properties: Vec<&str> = item["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("{item}"))
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(properties, ["body", "id", "origin", "parent"]);
    // A parent may be absent (a thread's first item) or null; the schema says so.
    assert_eq!(item["required"], json!(["id", "origin", "body"]));
    assert_eq!(
        item["properties"]["parent"]["anyOf"][1],
        json!({"type": "null"})
    );

    let id = schema::<ItemId>();
    assert_eq!(id["type"], "string");
    assert_eq!(id["title"], "ItemId");
    assert!(pattern().as_str().starts_with("^thr_"));

    // One branch per known kind, each tagged with its name, and one for every
    // other kind: an object whose `kind` is none of the known tags. A known
    // item matches exactly one branch, and an item of a newer kind this one.
    let item_kind = schema::<ItemKind>();
    assert_eq!(item_kind["oneOf"].as_array().unwrap().len(), 11);
    // One branch per known kind, in the type's order, and the open branch
    // rules out exactly those.
    assert_eq!(tagged_branches(&item_kind, "kind"), KNOWN);
    assert_eq!(open_branch(&item_kind, "kind"), &json!(KNOWN));

    // The nested tagged kinds are open the same way: one branch per known
    // variant and one for every other tag.
    let (state, link, change) = (
        schema::<ToolState>(),
        schema::<ToolLink>(),
        schema::<SystemChange>(),
    );
    assert_eq!(
        tagged_branches(&state, "state"),
        ["started", "completed", "failed"]
    );
    assert_eq!(tagged_branches(&link, "link"), ["pane", "diff"]);
    assert_eq!(tagged_branches(&change, "change"), ["section", "tools"]);
    assert_eq!(state["oneOf"].as_array().unwrap().len(), 4);
    assert_eq!(
        open_branch(&state, "state"),
        &json!(["started", "completed", "failed"])
    );
    assert_eq!(open_branch(&link, "link"), &json!(["pane", "diff"]));
    assert_eq!(open_branch(&change, "change"), &json!(["section", "tools"]));
    assert!(state["description"].as_str().is_some());
    let mut origins = Vec::new();
    constants(&schema::<Origin>(), &mut origins);
    origins.sort_unstable();
    assert_eq!(origins, ["agent", "node", "person", "project", "tool"]);

    assert_eq!(schema::<Usage>()["type"], "object");
    assert_eq!(schema::<CallId>()["type"], "string");
    assert_eq!(schema::<AttachmentKind>()["anyOf"][0]["const"], "file");
}
