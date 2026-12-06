//! Addresses: the plan's three forms, round trips, refusals and the schema.

use proptest::prelude::*;
use schemars::schema_for;
use seam_base::{Address, Name, Target};

fn name() -> impl Strategy<Value = Name> {
    // Any character a name may hold, ASCII and not.
    "[^@/:.#\\s\\p{C}]{1,12}".prop_filter_map("not a name", |text| text.parse().ok())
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

    /// Mostly separators: every accepted text is written back unchanged.
    #[test]
    fn near_addresses_are_canonical_or_refused(text in "[@/:.# a]{0,12}") {
        if let Ok(address) = text.parse::<Address>() {
            prop_assert_eq!(address.to_string(), text);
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

#[test]
fn schema_exports() {
    for schema in [schema_for!(Address), schema_for!(Name)] {
        let schema = schema.to_value();
        assert_eq!(schema["type"], "string");
        assert!(schema["description"].is_string());
    }
}
