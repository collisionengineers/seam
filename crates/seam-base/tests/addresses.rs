//! Addresses: the plan's three forms, round trips, refusals and the schema.

use proptest::prelude::*;
use regex::Regex;
use schemars::{JsonSchema, schema_for};
use seam_base::{Address, Name, Target};

/// Every name the parser accepts can come out of this: any character at all,
/// private-use and unassigned ones included.
fn name() -> impl Strategy<Value = Name> {
    proptest::collection::vec(any::<char>(), 1..12).prop_filter_map("not a name", |chars| {
        chars.into_iter().collect::<String>().parse().ok()
    })
}

/// The `pattern` a type publishes in its schema.
fn pattern<T: JsonSchema>() -> Regex {
    let schema = schema_for!(T).to_value();
    assert_eq!(schema["type"], "string");
    assert!(schema["description"].is_string());
    let Some(pattern) = schema["pattern"].as_str() else {
        panic!("no pattern: {schema}");
    };
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(error) => panic!("{error}"),
    }
}

fn target() -> impl Strategy<Value = Target> {
    prop_oneof![
        (name(), name(), name()).prop_map(|(session, window, pane)| Target::Pane {
            session,
            window,
            pane
        }),
        (name(), name()).prop_map(|(team, agent)| Target::Agent { team, agent }),
        name().prop_map(|task| Target::Task { task }),
    ]
}

proptest! {
    #[test]
    fn every_address_round_trips(node in proptest::option::of(name()), target in target()) {
        let address = Address { node, target };
        let text = address.to_string();
        prop_assert_eq!(text.parse::<Address>(), Ok(address.clone()));
        let json = serde_json::to_string(&address)?;
        prop_assert_eq!(serde_json::from_str::<Address>(&json)?, address);
    }

    #[test]
    fn any_text_is_safe_to_parse(text in any::<String>()) {
        if let Ok(address) = text.parse::<Address>() {
            prop_assert_eq!(address.to_string(), text);
        }
    }

    /// Mostly separators and characters a name may not hold: every accepted
    /// text is written back unchanged, and the schema accepts exactly what the
    /// parser accepts.
    #[test]
    fn near_addresses_agree_with_the_schema(
        text in "[@/:.#a \u{7}\u{85}\u{a0}\u{200b}\u{202e}\u{feff}\u{e000}]{0,12}"
    ) {
        let (address, name) = (pattern::<Address>(), pattern::<Name>());
        let parsed = text.parse::<Address>();
        prop_assert_eq!(address.is_match(&text), parsed.is_ok(), "{:?}", text);
        prop_assert_eq!(name.is_match(&text), text.parse::<Name>().is_ok(), "{:?}", text);
        if let Ok(parsed) = parsed {
            prop_assert_eq!(parsed.to_string(), text);
        }
    }
}

fn n(text: &str) -> Name {
    match text.parse() {
        Ok(name) => name,
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn the_plans_three_forms() {
    assert_eq!(
        "@node/session:window.pane".parse(),
        Ok(Address {
            node: Some(n("node")),
            target: Target::Pane {
                session: n("session"),
                window: n("window"),
                pane: n("pane"),
            },
        })
    );
    assert_eq!(
        "team/agent".parse(),
        Ok(Address {
            node: None,
            target: Target::Agent {
                team: n("team"),
                agent: n("agent"),
            },
        })
    );
    assert_eq!(
        "#task".parse(),
        Ok(Address {
            node: None,
            target: Target::Task { task: n("task") },
        })
    );
    // `@node/` goes in front of each of them (26 · Interaction design, "@node/…").
    for text in ["@rowan/team/agent", "@rowan/#t12", "main:1.0"] {
        assert_eq!(
            text.parse::<Address>().map(|a| a.to_string()),
            Ok(text.to_owned())
        );
    }
}

#[test]
fn what_is_not_an_address() {
    for text in [
        "",
        "agent",
        "#",
        "@node",
        "@node/",
        "@/team/agent",
        "team/",
        "/agent",
        "a/b/c",
        "session:window",
        "session:.pane",
        "s:w.p.q",
        "team/agent ",
        "##task",
    ] {
        assert!(text.parse::<Address>().is_err(), "accepted {text:?}");
    }
}

/// All of Unicode: the parser and the schema refuse the same characters. The
/// schema says `\p{Cf}`, so this also checks the parser's own table of format
/// characters.
#[test]
fn every_character_is_judged_alike_by_the_parser_and_the_schema() {
    let schema = pattern::<Name>();
    let mut buffer = [0; 4];
    for c in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
        let text: &str = c.encode_utf8(&mut buffer);
        assert_eq!(
            text.parse::<Name>().is_ok(),
            schema.is_match(text),
            "U+{:04X}",
            u32::from(c)
        );
    }
}

#[test]
fn invisible_and_reordering_characters_are_refused() {
    // Zero width, bidirectional overrides and isolates, byte order mark, soft
    // hyphen, a tag character; then two control characters.
    for c in [
        '\u{200b}',
        '\u{200d}',
        '\u{200e}',
        '\u{202e}',
        '\u{2066}',
        '\u{2069}',
        '\u{feff}',
        '\u{ad}',
        '\u{e0041}',
        '\u{7}',
        '\u{9b}',
    ] {
        for text in [
            format!("a{c}b:w.p"),
            format!("team/{c}"),
            format!("@a{c}/#t"),
        ] {
            assert!(text.parse::<Address>().is_err(), "accepted {text:?}");
        }
    }
}

#[test]
fn schema_and_parser_on_examples() {
    let (address, name) = (pattern::<Address>(), pattern::<Name>());
    for text in ["main:1.0", "team/agent", "#t12", "@rowan/main:1.0", "é/ü"] {
        assert!(address.is_match(text), "{text:?}");
        assert!(text.parse::<Address>().is_ok(), "{text:?}");
    }
    for text in [
        "",
        "agent",
        "a/b/c",
        "@node/",
        "s:w",
        "a b/c",
        "a\u{202e}/c",
    ] {
        assert!(!address.is_match(text), "{text:?}");
        assert!(text.parse::<Address>().is_err(), "{text:?}");
    }
    for text in ["rowan", "cealex-may25"] {
        assert!(name.is_match(text), "{text:?}");
        assert!(text.parse::<Name>().is_ok(), "{text:?}");
    }
    for text in ["", "east.example", "a/b", "a\nb", "rowan\n"] {
        assert!(!name.is_match(text), "{text:?}");
        assert!(text.parse::<Name>().is_err(), "{text:?}");
    }
}
