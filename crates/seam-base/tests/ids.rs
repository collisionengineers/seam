//! IDs: round trips, the one accepted spelling, and the schema.

use std::fmt::{Debug, Display};
use std::str::FromStr;

use proptest::prelude::*;
use regex::Regex;
use schemars::{JsonSchema, schema_for};
use seam_base::{ClientId, Error, Incarnation, NodeId, PaneId, SessionId, ThreadId, WindowId};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Text and JSON both give back the value they were made from.
fn round_trip<T>(id: T) -> Result<(), TestCaseError>
where
    T: Copy + Debug + PartialEq + Display + FromStr<Err = Error> + Serialize + DeserializeOwned,
{
    let text = id.to_string();
    prop_assert_eq!(text.parse::<T>(), Ok(id));
    let json = serde_json::to_string(&id)?;
    prop_assert_eq!(&json, &format!("\"{text}\""));
    prop_assert_eq!(serde_json::from_str::<T>(&json)?, id);
    Ok(())
}

/// Whatever is accepted is written back exactly: there is one spelling per ID.
fn only_canonical<T: Display + FromStr>(text: &str) -> Result<(), TestCaseError> {
    if let Ok(id) = text.parse::<T>() {
        prop_assert_eq!(id.to_string(), text);
    }
    Ok(())
}

/// The `pattern` a type publishes in its schema.
fn pattern<T: JsonSchema>() -> Regex {
    let schema = schema_for!(T).to_value();
    let Some(pattern) = schema["pattern"].as_str() else {
        panic!("no pattern: {schema}");
    };
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(error) => panic!("{error}"),
    }
}

/// The schema and the parser take the same side on `text`.
fn agree<T: JsonSchema + FromStr>(text: &str, accepted: bool) {
    assert_eq!(pattern::<T>().is_match(text), accepted, "schema, {text:?}");
    assert_eq!(text.parse::<T>().is_ok(), accepted, "parser, {text:?}");
}

fn number() -> impl Strategy<Value = u64> {
    prop_oneof![Just(0), Just(u64::MAX), 0..1000_u64, any::<u64>()]
}

proptest! {
    #[test]
    fn every_id_round_trips(node in number(), incarnation in number(), counter in number()) {
        let (node, incarnation) = (NodeId(node), Incarnation(incarnation));
        round_trip(node)?;
        round_trip(SessionId::new(node, incarnation, counter))?;
        round_trip(WindowId::new(node, incarnation, counter))?;
        round_trip(PaneId::new(node, incarnation, counter))?;
        round_trip(ThreadId::new(node, incarnation, counter))?;
        round_trip(ClientId::new(node, incarnation, counter))?;
    }

    #[test]
    fn the_parts_survive_the_text(node in number(), incarnation in number(), counter in number()) {
        let id = PaneId::new(NodeId(node), Incarnation(incarnation), counter);
        let back: PaneId = id.to_string().parse().map_err(|e: Error| TestCaseError::fail(e.to_string()))?;
        prop_assert_eq!(back.node(), NodeId(node));
        prop_assert_eq!(back.incarnation(), Incarnation(incarnation));
        prop_assert_eq!(back.counter(), counter);
    }

    #[test]
    fn any_text_is_safe_to_parse(text in any::<String>()) {
        only_canonical::<NodeId>(&text)?;
        only_canonical::<PaneId>(&text)?;
    }

    /// Text close to an ID: the parser meets signs, leading zeros, capitals and
    /// extra parts far more often than with arbitrary text.
    #[test]
    fn near_ids_are_canonical_or_refused(
        // At most 19 digits, so that every number fits and the schema's pattern
        // and the parser must agree.
        text in "(node|pane|thr)?_?([0-9a-f]{16}|[0-9a-fA-F+]{0,18})(_[0-9+-]{0,19}){0,3}"
    ) {
        prop_assert_eq!(pattern::<NodeId>().is_match(&text), text.parse::<NodeId>().is_ok());
        prop_assert_eq!(pattern::<PaneId>().is_match(&text), text.parse::<PaneId>().is_ok());
        prop_assert_eq!(pattern::<ThreadId>().is_match(&text), text.parse::<ThreadId>().is_ok());
        only_canonical::<NodeId>(&text)?;
        only_canonical::<PaneId>(&text)?;
        only_canonical::<ThreadId>(&text)?;
    }
}

#[test]
fn the_text_form_is_fixed() {
    let (node, incarnation) = (NodeId(0xab), Incarnation(3));
    assert_eq!(node.to_string(), "node_00000000000000ab");
    for (text, expected) in [
        (SessionId::new(node, incarnation, 17).to_string(), "ses"),
        (WindowId::new(node, incarnation, 17).to_string(), "win"),
        (PaneId::new(node, incarnation, 17).to_string(), "pane"),
        (ThreadId::new(node, incarnation, 17).to_string(), "thr"),
        (ClientId::new(node, incarnation, 17).to_string(), "cli"),
    ] {
        assert_eq!(text, format!("{expected}_00000000000000ab_3_17"));
    }
}

#[test]
fn other_spellings_and_other_kinds_are_refused() {
    for text in [
        "",
        "pane",
        "pane_",
        "thr_00000000000000ab_3_17",
        "pane00000000000000ab_3_17",
        "pane_ab_3_17",
        "pane_00000000000000AB_3_17",
        "pane_+0000000000000ab_3_17",
        "pane_00000000000000ab_03_17",
        "pane_00000000000000ab_3_+17",
        "pane_00000000000000ab_3",
        "pane_00000000000000ab_3_17_1",
        "pane_00000000000000ab_3_18446744073709551616",
    ] {
        assert!(text.parse::<PaneId>().is_err(), "accepted {text:?}");
        let json = format!("\"{text}\"");
        assert!(serde_json::from_str::<PaneId>(&json).is_err(), "{json}");
    }
}

fn assert_string_schema<T: JsonSchema>(name: &str) {
    let schema = schema_for!(T).to_value();
    assert_eq!(schema["type"], "string", "{name}");
    assert_eq!(schema["title"], name);
    assert!(
        schema["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty()),
        "{name}"
    );
}

#[test]
fn schema_and_parser_on_examples() {
    let tail = "_00000000000000ab_3_17";
    agree::<NodeId>("node_00000000000000ab", true);
    agree::<SessionId>(&format!("ses{tail}"), true);
    agree::<WindowId>(&format!("win{tail}"), true);
    agree::<PaneId>(&format!("pane{tail}"), true);
    agree::<ThreadId>(&format!("thr{tail}"), true);
    agree::<ClientId>(&format!("cli{tail}"), true);
    for text in [
        "not-an-id",
        "thr_00000000000000ab_3_17",
        "pane_00000000000000AB_3_17",
        "pane_00000000000000ab_03_17",
        "pane_00000000000000ab_3",
        "pane_00000000000000ab_3_17\n",
        " pane_00000000000000ab_3_17",
    ] {
        agree::<PaneId>(text, false);
    }
    agree::<NodeId>("node_ab", false);
    // The one thing the pattern leaves to the parser: a number beyond 64 bits.
    let large = "pane_00000000000000ab_3_18446744073709551616";
    assert!(pattern::<PaneId>().is_match(large));
    assert!(large.parse::<PaneId>().is_err());
}

#[test]
fn schema_exports() {
    assert_string_schema::<NodeId>("NodeId");
    assert_string_schema::<SessionId>("SessionId");
    assert_string_schema::<WindowId>("WindowId");
    assert_string_schema::<PaneId>("PaneId");
    assert_string_schema::<ThreadId>("ThreadId");
    assert_string_schema::<ClientId>("ClientId");
    assert_eq!(schema_for!(Incarnation).to_value()["type"], "integer");
}
