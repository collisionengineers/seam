//! The exact wire forms: names and JSON shapes of the plan
//! (`plans/areas/10-protocol.md`), the stable codes, and what an older build
//! makes of a newer peer.

use seam_base::{ClientId, Incarnation, NodeId};
use seam_proto::hello::{
    self, Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
    Permission, ProtocolVersion, Token,
};
use seam_proto::{
    ConflictData, Cursor, CursorParts, Error, ErrorCode, LimitData, LimitKind, UnsupportedData,
    VersionMismatchData,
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

/// `{ protocol, node: {id, name, version, build}, capabilities: [..],
/// granted: [..], session }`, and the limits that "Messages" rules 5 and 6 put
/// in `hello`.
#[test]
fn hello_result() {
    let node = NodeId(0xab);
    let result = HelloResult {
        protocol: hello::PROTOCOL,
        node: NodeInfo {
            id: node,
            name: "rowan".into(),
            version: "0.1.0".into(),
            build: "45a7186".into(),
        },
        capabilities: Vec::new(),
        granted: vec![Permission::Observe],
        session: ClientId::new(node, Incarnation(2), 5),
        limits: Limits {
            max_frame_bytes: hello::MAX_FRAME_BYTES,
            max_json_depth: 64,
            max_message_bytes: 1_048_576,
            max_streams: 128,
            max_subscriptions: 512,
            key_retention_seconds: hello::DEFAULT_KEY_RETENTION_SECONDS,
        },
    };
    let wire = concat!(
        r#"{"protocol":{"major":1,"minor":0},"#,
        r#""node":{"id":"node_00000000000000ab","name":"rowan","version":"0.1.0","build":"45a7186"},"#,
        r#""capabilities":[],"#,
        r#""granted":["observe"],"#,
        r#""session":"cli_00000000000000ab_2_5","#,
        r#""limits":{"max_frame_bytes":262144,"max_json_depth":64,"max_message_bytes":1048576,"#,
        r#""max_streams":128,"max_subscriptions":512,"key_retention_seconds":86400}}"#,
    );
    assert_eq!(json(&result), wire);
    assert_eq!(parse::<HelloResult>(wire), result);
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
        r#""limit_exceeded","input_leased","budget_exceeded","rebuilding","outcome_unknown","#,
        r#""internal"]"#,
    );
    assert_eq!(json(&ErrorCode::KNOWN), codes);
    for code in ErrorCode::KNOWN {
        assert_eq!(json(code), format!("\"{code}\""));
        assert_eq!(&parse::<ErrorCode>(&json(code)), code);
    }
}

/// `{id, error:{code, message, data}}`: the `error` object.
#[test]
fn error_object() {
    let error = Error::with_data("the task changed", &ConflictData { rev: 7 });
    let wire = r#"{"code":"conflict","message":"the task changed","data":{"rev":7}}"#;
    assert_eq!(json(&error), wire);
    assert_eq!(parse::<Error>(wire), error);
    assert_eq!(error.to_string(), "conflict: the task changed");

    let bare = Error::new(ErrorCode::KeyReused, "other parameters");
    assert_eq!(
        json(&bare),
        r#"{"code":"key_reused","message":"other parameters"}"#
    );
}

#[test]
fn each_data_type_has_its_code_and_shape() {
    let requires = vec![Capability("scope".into())];
    assert_eq!(
        json(&Error::with_data("m", &UnsupportedData { requires })),
        r#"{"code":"unsupported","message":"m","data":{"requires":["scope"]}}"#
    );
    let limit = LimitData {
        limit: LimitKind::JsonDepth,
        max: 64,
    };
    assert_eq!(
        json(&Error::with_data("m", &limit)),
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
        assert_eq!(error.code, ErrorCode::VersionMismatch);
        assert!(error.message.contains("1.2") && error.message.contains(&format!("{major}.2")));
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
    assert_eq!(params.client.kind, ClientKind::Unknown("watch".into()));
    assert_eq!(
        params.want,
        [Permission::Observe, Permission::Unknown("teleport".into())]
    );
    let error: Error = parse(r#"{"code":"too_hot","message":"m","hint":"x"}"#);
    assert_eq!(error.code, ErrorCode::Unknown("too_hot".into()));
    assert_eq!(json(&error), r#"{"code":"too_hot","message":"m"}"#);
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
        assert!(parse::<Cursor>(&json(&text)).parts().is_err(), "{text:?}");
    }
}
