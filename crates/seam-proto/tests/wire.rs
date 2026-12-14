//! The exact wire forms: names and JSON shapes of the plan
//! (`plans/areas/10-protocol.md`), the stable codes, and what an older build
//! makes of a newer peer.

use seam_base::{Address, ClientId, Incarnation, NodeId};
use seam_proto::capabilities::{
    Budget, Capabilities, Depth, Fs, Hosts, Limit, Mode, Net, Root, Roots, Spawn,
};
use seam_proto::hello::{
    self, Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
    Permission, ProtocolVersion, Token,
};
use seam_proto::{
    ConflictData, Cursor, CursorParts, Error, ErrorCode, ErrorData, LimitData, LimitKind, RawJson,
    UnreadableCursor, UnsupportedData, VersionMismatchData,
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

/// `hello { protocol: {major, minor}, client: {name, version, kind}, identity,
/// capabilities: [..], want: [..] }`
#[test]
fn hello_params() {
    let params = HelloParams {
        protocol: hello::PROTOCOL,
        client: ClientInfo {
            name: "seam".into(),
            version: "0.1.0".into(),
            kind: ClientKind::Tui,
        },
        identity: Identity::Local,
        capabilities: vec![Capability("images".into())],
        want: vec![Permission::Observe, Permission::Input],
    };
    let wire = concat!(
        r#"{"protocol":{"major":1,"minor":0},"#,
        r#""client":{"name":"seam","version":"0.1.0","kind":"tui"},"#,
        r#""identity":{"kind":"local"},"#,
        r#""capabilities":["images"],"#,
        r#""want":["observe","input"]}"#,
    );
    assert_eq!(json(&params), wire);
    assert_eq!(parse::<HelloParams>(wire), params);
    assert_eq!(hello::METHOD, "hello");
}

/// The result of the fixtures below, as for a person's client.
fn person_result() -> HelloResult {
    let node = NodeId(0xab);
    HelloResult {
        protocol: hello::PROTOCOL,
        node: NodeInfo {
            id: node,
            name: parse(r#""rowan""#),
            version: "0.1.0".into(),
            build: "45a7186".into(),
        },
        capabilities: Vec::new(),
        granted: vec![Permission::Observe],
        capability_set: None,
        client: ClientId::new(node, Incarnation(2), 5),
        limits: Limits {
            max_frame_bytes: hello::MAX_FRAME_BYTES,
            max_json_depth: 64,
            max_message_bytes: 1_048_576,
            max_streams: 128,
            max_subscriptions: 512,
            max_requests: 64,
            key_retention_seconds: hello::DEFAULT_KEY_RETENTION_SECONDS,
        },
    }
}

const BEFORE_CAPABILITY_SET: &str = concat!(
    r#"{"protocol":{"major":1,"minor":0},"#,
    r#""node":{"id":"node_00000000000000ab","name":"rowan","version":"0.1.0","build":"45a7186"},"#,
    r#""capabilities":[],"#,
    r#""granted":["observe"],"#,
);

const AFTER_CAPABILITY_SET: &str = concat!(
    r#""client":"cli_00000000000000ab_2_5","#,
    r#""limits":{"max_frame_bytes":262144,"max_json_depth":64,"max_message_bytes":1048576,"#,
    r#""max_streams":128,"max_subscriptions":512,"max_requests":64,"key_retention_seconds":86400}}"#,
);

/// `{ protocol, node: {id, name, version, build}, capabilities: [..],
/// granted: [..], client }`, and the limits that "Messages" rules 5 and 6 put
/// in `hello`. A person's client gets no `capability_set`.
#[test]
fn hello_result() {
    let result = person_result();
    let wire = format!("{BEFORE_CAPABILITY_SET}{AFTER_CAPABILITY_SET}");
    assert_eq!(json(&result), wire);
    assert_eq!(parse::<HelloResult>(&wire), result);
}

/// An agent or an extension also gets the effective capability set, as a typed
/// set: a restriction this build does not understand is refused, not carried.
#[test]
fn hello_result_with_a_capability_set() {
    let set = Capabilities {
        mode: Mode::Plan,
        rules: Vec::new(),
        fs: Fs {
            read: [Root::new("/work").ok()].into_iter().flatten().collect(),
            write: Roots::new(),
        },
        net: Net {
            hosts: Hosts::List(["example.com".to_owned()].into()),
        },
        tools: ["read".to_owned()].into(),
        mcp: Default::default(),
        spawn: Spawn {
            may: false,
            max_children: Limit::Finite(0),
            max_depth: Depth::new(Limit::Finite(0)),
            profiles: Default::default(),
            nodes: Default::default(),
        },
        outward: Default::default(),
        budget: Budget {
            tokens: Limit::Finite(1),
            cost: Limit::Unlimited,
            wall_time: Limit::Finite(1),
            processes: Limit::Finite(1),
            memory: Limit::Finite(1),
        },
        answer_approvals_for: Default::default(),
    };
    let text = json(&set);
    let wire = format!("{BEFORE_CAPABILITY_SET}\"capability_set\":{text},{AFTER_CAPABILITY_SET}");
    let result: HelloResult = parse(&wire);
    assert_eq!(result.capability_set.as_ref(), Some(&set));
    assert_eq!(json(&result), wire);
    let built = HelloResult {
        capability_set: Some(set),
        ..person_result()
    };
    assert_eq!(built, result);

    // A set with a restriction this build does not understand, or a limit left
    // out, is an error: it is never read as a wider set. Not an object is too.
    for other in [
        r#"{"mode":"plan","budget":{"tokens":18446744073709551616},"later":[1.50,null]}"#,
        r#"[]"#,
        r#"7"#,
        r#""plan""#,
        r#"{"mode":"plan"}"#,
        r#"{"mode":"plan","on_ask":"deny"}"#,
    ] {
        let wire =
            format!("{BEFORE_CAPABILITY_SET}\"capability_set\":{other},{AFTER_CAPABILITY_SET}");
        assert!(
            serde_json::from_str::<HelloResult>(&wire).is_err(),
            "{other}"
        );
    }
}

/// The name a node gives in `hello` is the one typed after `@`.
#[test]
fn the_node_name_of_hello_goes_into_an_address() {
    let node = person_result().node;
    let text = format!("@{}/main:1.0", node.name);
    let Ok(address) = text.parse::<Address>() else {
        panic!("{text}");
    };
    assert_eq!(address.node, Some(node.name));

    // What cannot be typed after `@` is not accepted as a node's name either.
    let wire = format!("{BEFORE_CAPABILITY_SET}{AFTER_CAPABILITY_SET}");
    for name in ["east.example", "a b", "", "a/b", "ro\u{200b}wan"] {
        let wire = wire.replace(r#""name":"rowan""#, &format!("\"name\":\"{name}\""));
        assert!(
            serde_json::from_str::<HelloResult>(&wire).is_err(),
            "{name:?}"
        );
        assert!(format!("@{name}/main:1.0").parse::<Address>().is_err());
    }
}

#[test]
fn identities() {
    assert_eq!(json(&Identity::Mesh), r#"{"kind":"mesh"}"#);
    let token = Identity::Token {
        token: Token("s3cret".into()),
    };
    assert_eq!(json(&token), r#"{"kind":"token","token":"s3cret"}"#);
    assert!(!format!("{token:?}").contains("s3cret"));
    // A way to prove identity that this build does not know is refused.
    assert!(serde_json::from_str::<Identity>(r#"{"kind":"oracle"}"#).is_err());
}

/// "`granted` is what this connection may do: a subset of `observe, input,
/// resize, approve, spawn, manage, admin`".
#[test]
fn the_permissions_of_the_plan() {
    assert_eq!(
        json(&Permission::KNOWN),
        r#"["observe","input","resize","approve","spawn","manage","admin"]"#
    );
}

#[test]
fn the_codes_are_stable() {
    let codes = concat!(
        r#"["protocol_error","stalled","version_mismatch","invalid_params","method_not_found","#,
        r#""unsupported","permission_denied","not_found","conflict","key_reused","#,
        r#""dedupe_window_expired","limit_exceeded","would_block","input_leased","budget_exceeded","#,
        r#""rebuilding","store_fault","outcome_unknown","internal"]"#,
    );
    assert_eq!(json(&ErrorCode::KNOWN), codes);
    for code in ErrorCode::KNOWN {
        assert_eq!(json(code), format!("\"{code}\""));
        assert_eq!(&parse::<ErrorCode>(&json(code)), code);
    }
}

fn with_data<D: ErrorData>(message: &str, data: &D) -> Error {
    match Error::with_data(message, data) {
        Ok(error) => error,
        Err(failure) => panic!("{failure}"),
    }
}

/// `{id, error:{code, message, data}}`: the `error` object.
#[test]
fn error_object() {
    let error = with_data(
        "the task changed",
        &ConflictData {
            object: "task".into(),
            rev: 7,
        },
    );
    let wire =
        r#"{"code":"conflict","message":"the task changed","data":{"object":"task","rev":7}}"#;
    assert_eq!(json(&error), wire);
    assert_eq!(parse::<Error>(wire), error);
    assert_eq!(error.to_string(), "conflict: the task changed");

    let bare = Error::key_reused("other parameters");
    assert_eq!(
        json(&bare),
        r#"{"code":"key_reused","message":"other parameters"}"#
    );
}

/// Every code is built either from its data or by the constructor of its name,
/// never both: so no code that needs data can be built without it.
#[test]
fn every_code_has_one_way_to_be_built() {
    let plain: [fn(&'static str) -> Error; 15] = [
        Error::protocol_error,
        Error::stalled,
        Error::invalid_params,
        Error::method_not_found,
        Error::permission_denied,
        Error::not_found,
        Error::key_reused,
        Error::would_block,
        Error::dedupe_window_expired,
        Error::input_leased,
        Error::budget_exceeded,
        Error::rebuilding,
        Error::store_fault,
        Error::outcome_unknown,
        Error::internal,
    ];
    let mut codes: Vec<String> = plain
        .iter()
        .map(|build| build("m").code().to_string())
        .collect();
    codes.extend(
        [
            ConflictData::CODE,
            UnsupportedData::CODE,
            VersionMismatchData::CODE,
            LimitData::CODE,
        ]
        .map(|code| code.to_string()),
    );
    let mut known: Vec<String> = ErrorCode::KNOWN.iter().map(ToString::to_string).collect();
    codes.sort();
    known.sort();
    assert_eq!(codes, known);
}

/// `data` that this build does not understand leaves as it came.
#[test]
fn data_is_relayed_unchanged() {
    for data in [
        "null",
        "9007199254740993.0",
        "123456789012345678901234567890",
        "1.50e+999",
        r#"{ "b": 1, "a": 2, "a": 3 }"#,
        r#""\u0041""#,
    ] {
        let wire = format!(r#"{{"code":"future_code","message":"m","data":{data}}}"#);
        assert_eq!(json(&parse::<Error>(&wire)), wire);
    }
    let absent: Error = parse(r#"{"code":"future_code","message":"m"}"#);
    let null: Error = parse(r#"{"code":"future_code","message":"m","data":null}"#);
    assert_eq!(absent.data(), None);
    assert_eq!(null.data().map(RawJson::get), Some("null"));
    assert_ne!(absent, null);
}

/// `data` stays raw inside a response, and a decoder that would have to parse it
/// away first fails instead of changing it.
#[test]
fn data_inside_a_larger_message() {
    #[derive(serde::Deserialize, Serialize)]
    struct Response {
        id: u64,
        error: Error,
    }
    #[derive(Debug, serde::Deserialize)]
    #[serde(untagged)]
    #[allow(dead_code)]
    enum Buffered {
        Error { error: Error },
    }

    let wire = r#"{"id":1,"error":{"code":"x","message":"m","data":1.00}}"#;
    assert_eq!(json(&parse::<Response>(wire)), wire);
    assert!(serde_json::from_str::<Buffered>(wire).is_err());
}

/// The limit that does not announce itself: through a `serde_json::Value`,
/// decoding succeeds and the data is no longer what was sent. This is why these
/// types are decoded from the message text. If this test fails, `serde_json` has
/// changed and what `RawJson` says about it needs another look.
#[test]
fn data_through_a_value_is_changed_without_an_error() {
    fn through_value<T: serde::de::DeserializeOwned>(wire: &str) -> T {
        match serde_json::from_value(parse(wire)) {
            Ok(value) => value,
            Err(error) => panic!("{error}"),
        }
    }
    // Interior whitespace exposes reserialization independently of float rounding.
    let data = r#"{ "b": 1 }"#;
    let changed = r#"{"b":1}"#;

    let wire = format!(r#"{{"code":"x","message":"m","data":{data}}}"#);
    let error: Error = through_value(&wire);
    assert_eq!(error.data().map(RawJson::get), Some(changed));
    assert_eq!(parse::<Error>(&wire).data().map(RawJson::get), Some(data));
}

/// The routes that keep the text: from a string, bytes, a reader, and a raw
/// value cut out of a larger message.
#[test]
fn data_decoded_from_the_text_is_kept() {
    #[derive(serde::Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        error: &'a serde_json::value::RawValue,
    }
    let wire = r#"{"code":"x","message":"m","data":{"b":9007199254740993.0,"a":1}}"#;
    let message = format!(r#"{{"error":{wire}}}"#);
    let envelope: Envelope<'_> = match serde_json::from_str(&message) {
        Ok(envelope) => envelope,
        Err(error) => panic!("{error}"),
    };
    let decoded = [
        serde_json::from_str::<Error>(wire),
        serde_json::from_slice::<Error>(wire.as_bytes()),
        serde_json::from_reader::<_, Error>(wire.as_bytes()),
        <Error as serde::Deserialize>::deserialize(envelope.error),
    ];
    for error in decoded {
        let Ok(error) = error else {
            panic!("{error:?}");
        };
        assert_eq!(json(&error), wire);
    }
}

#[test]
fn each_data_type_has_its_code_and_shape() {
    let requires = vec![Capability("scope".into())];
    assert_eq!(
        json(&with_data("m", &UnsupportedData { requires })),
        r#"{"code":"unsupported","message":"m","data":{"requires":["scope"]}}"#
    );
    let limit = LimitData {
        limit: LimitKind::JsonDepth,
        max: 64,
    };
    assert_eq!(
        json(&with_data("m", &limit)),
        r#"{"code":"limit_exceeded","message":"m","data":{"limit":"max_json_depth","max":64}}"#
    );
    // Data is only read as the type of its own code.
    let other: Error = parse(r#"{"code":"not_found","message":"m","data":{"rev":1}}"#);
    assert_eq!(other.data_as::<ConflictData>(), None);
}

#[test]
fn each_limit_kind_names_a_field_of_limits() {
    let limits = Limits {
        max_frame_bytes: 1,
        max_json_depth: 1,
        max_message_bytes: 1,
        max_streams: 1,
        max_subscriptions: 1,
        max_requests: 64,
        key_retention_seconds: 1,
    };
    let fields: serde_json::Value = parse(&json(&limits));
    for kind in LimitKind::KNOWN {
        assert!(fields.get(kind.as_str()).is_some(), "{kind}");
    }
}

#[test]
fn a_different_major_version_is_refused_and_a_minor_one_is_not() {
    let node = ProtocolVersion { major: 1, minor: 2 };
    assert_eq!(node.accept(ProtocolVersion { major: 1, minor: 0 }), Ok(()));
    assert_eq!(node.accept(ProtocolVersion { major: 1, minor: 9 }), Ok(()));
    for major in [0, 2] {
        let Err(error) = node.accept(ProtocolVersion { major, minor: 2 }) else {
            panic!("accepted major {major}");
        };
        assert_eq!(error.code(), &ErrorCode::VersionMismatch);
        assert!(error.message().contains("1.2") && error.message().contains(&format!("{major}.2")));
        assert_eq!(
            error.data_as(),
            Some(VersionMismatchData { protocol: node })
        );
    }
}

/// Rule 2: "Unknown fields are ignored". New values of the string enums are kept
/// too, so that minor versions never break.
#[test]
fn a_newer_peer_does_not_break_an_older_build() {
    let params: HelloParams = parse(concat!(
        r#"{"protocol":{"major":1,"minor":9,"patch":1},"#,
        r#""client":{"name":"x","version":"9","kind":"watch","colour":"red"},"#,
        r#""identity":{"kind":"local","extra":1},"#,
        r#""capabilities":["new"],"want":["observe","teleport"],"added":true}"#,
    ));
    assert_eq!(params.client.kind, ClientKind::from_wire("watch"));
    assert_eq!(
        params.want,
        [Permission::Observe, Permission::from_wire("teleport")]
    );
    let error: Error = parse(r#"{"code":"too_hot","message":"m","hint":"x"}"#);
    assert!(matches!(error.code(), ErrorCode::Unknown(_)));
    assert_eq!(error.code().as_str(), "too_hot");
    assert_eq!(json(&error), r#"{"code":"too_hot","message":"m"}"#);
}

/// A known spelling is the known variant, however it was made.
#[test]
fn an_unknown_value_cannot_pose_as_a_known_one() {
    assert_eq!(Permission::from_wire("admin"), Permission::Admin);
    assert_eq!(ErrorCode::from_wire("conflict"), ErrorCode::Conflict);
    assert!(matches!(
        Permission::from_wire("Admin"),
        Permission::Unknown(_)
    ));
}

#[test]
fn a_cursor_is_one_opaque_string() {
    let mut parts = CursorParts {
        incarnation: Incarnation(3),
        sequence: 41,
        filter: None,
    };
    assert_eq!(json(&Cursor::new(&parts)), r#""1.3.41""#);
    parts.filter = Some("items.completed".into());
    assert_eq!(json(&Cursor::new(&parts)), r#""1.3.41.items.completed""#);
    assert_eq!(
        parse::<Cursor>(r#""1.3.41.items.completed""#).parts(),
        Ok(parts)
    );
    for text in ["", "2.3.41", "1.3", "1.03.41", "1.3.+41", "garbage"] {
        let cursor: Cursor = parse(&json(&text));
        assert_eq!(cursor.parts(), Err(UnreadableCursor), "{text:?}");
    }
}
