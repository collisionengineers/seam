//! Property tests: every base type of the protocol survives the wire, and no
//! input makes a decoder panic.

use std::fmt::Debug;

use proptest::prelude::*;
use seam_base::{ClientId, Incarnation, Name, NodeId};
use seam_proto::capabilities::Capabilities;
use seam_proto::hello::{
    Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
    Permission, ProtocolVersion, Token,
};
use seam_proto::message::{Failure, Notification, Request, Success};
use seam_proto::{Cursor, CursorParts, Error, ErrorCode, LimitData, LimitKind, RawJson};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn round_trip<T>(value: &T) -> Result<(), TestCaseError>
where
    T: Debug + PartialEq + Serialize + DeserializeOwned,
{
    let json = serde_json::to_string(value)?;
    prop_assert_eq!(&serde_json::from_str::<T>(&json)?, value, "{}", json);
    Ok(())
}

/// A value of an open enum: a known one, or any text at all.
macro_rules! open_value {
    ($name:ident) => {
        prop_oneof![
            proptest::sample::select($name::KNOWN),
            any::<String>().prop_map($name::from_wire),
        ]
    };
}

fn cursor_parts() -> impl Strategy<Value = CursorParts> {
    (
        any::<u64>(),
        any::<u64>(),
        proptest::option::of(any::<String>()),
    )
        .prop_map(|(incarnation, sequence, filter)| CursorParts {
            incarnation: Incarnation(incarnation),
            sequence,
            filter,
        })
}

fn json_string() -> impl Strategy<Value = String> {
    any::<String>().prop_map(|text| Value::from(text).to_string())
}

/// JSON text as a peer might write it: integers wider than 64 bits, floating
/// point with more digits than a double holds, repeated keys, spaces, `null`.
/// No white space around the whole value, which is not part of it.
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

/// The wire text of an error with this code, message and `data`.
fn error_text(code: &ErrorCode, message: &str, data: Option<&str>) -> String {
    let data = data.map_or_else(String::new, |data| format!(r#","data":{data}"#));
    format!(
        r#"{{"code":{},"message":{}{data}}}"#,
        Value::from(code.as_str()),
        Value::from(message),
    )
}

fn version() -> impl Strategy<Value = ProtocolVersion> {
    (any::<u16>(), any::<u16>()).prop_map(|(major, minor)| ProtocolVersion { major, minor })
}

fn capabilities() -> impl Strategy<Value = Vec<Capability>> {
    proptest::collection::vec(any::<String>().prop_map(Capability), 0..4)
}

fn permissions() -> impl Strategy<Value = Vec<Permission>> {
    proptest::collection::vec(open_value!(Permission), 0..8)
}

fn identity() -> impl Strategy<Value = Identity> {
    prop_oneof![
        Just(Identity::Local),
        Just(Identity::Mesh),
        any::<String>().prop_map(|token| Identity::Token {
            token: Token(token)
        }),
    ]
}

/// A capability set with every field stated; the full generator, and the oracle that
/// checks the cut, are `seam-safety`'s. Here the question is only that the set
/// survives the wire inside `hello`.
fn capability_set() -> impl Strategy<Value = Option<Capabilities>> {
    use seam_proto::capabilities::{
        Budget, Depth, Fs, Hosts, Limit, Mode, Net, Root, Roots, Spawn,
    };
    let limit = || prop_oneof![Just(Limit::Unlimited), (0..3u64).prop_map(Limit::Finite)];
    let roots = |spellings: &'static [&'static str]| {
        prop::collection::vec(
            (0..spellings.len()).prop_map(move |i| Root::new(spellings[i]).ok()),
            0..2,
        )
        .prop_map(|roots| roots.into_iter().flatten().collect::<Roots>())
    };
    let set = (
        (0..5u8).prop_map(|i| Mode::ALL[usize::from(i)]),
        roots(&[
            "/",
            "/work",
            "/work/src",
            "C:\\work",
            "\\\\server\\share\\a",
        ]),
        roots(&["/tmp", "/work", "D:\\"]),
        prop_oneof![Just(Hosts::All), Just(Hosts::None)],
        limit(),
        limit(),
    )
        .prop_map(
            |(mode, read, write, hosts, max_children, max_depth)| Capabilities {
                mode,
                rules: Vec::new(),
                fs: Fs { read, write },
                net: Net { hosts },
                tools: ["read".to_owned()].into(),
                mcp: Default::default(),
                spawn: Spawn {
                    may: false,
                    max_children,
                    max_depth: Depth::new(max_depth),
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
            },
        );
    proptest::option::of(set)
}

fn hello_params() -> impl Strategy<Value = HelloParams> {
    let client = (any::<String>(), any::<String>(), open_value!(ClientKind)).prop_map(
        |(name, version, kind)| ClientInfo {
            name,
            version,
            kind,
        },
    );
    (version(), client, identity(), capabilities(), permissions()).prop_map(
        |(protocol, client, identity, capabilities, want)| HelloParams {
            protocol,
            client,
            identity,
            capabilities,
            want,
        },
    )
}

fn hello_result() -> impl Strategy<Value = HelloResult> {
    let name = "[a-z][a-z0-9-]{0,12}".prop_filter_map("not a name", |t| t.parse::<Name>().ok());
    let node = (any::<u64>(), name, any::<String>(), any::<String>()).prop_map(
        |(id, name, version, build)| NodeInfo {
            id: NodeId(id),
            name,
            version,
            build,
        },
    );
    let client = (any::<u64>(), any::<u64>(), any::<u64>())
        .prop_map(|(node, inc, counter)| ClientId::new(NodeId(node), Incarnation(inc), counter));
    let limits = any::<[u64; 7]>().prop_map(|[a, b, c, d, e, f, g]| Limits {
        max_frame_bytes: a,
        max_json_depth: b,
        max_message_bytes: c,
        max_streams: d,
        max_subscriptions: e,
        max_requests: g,
        key_retention_seconds: f,
    });
    (
        version(),
        node,
        capabilities(),
        permissions(),
        capability_set(),
        client,
        limits,
    )
        .prop_map(
            |(protocol, node, capabilities, granted, capability_set, client, limits)| HelloResult {
                protocol,
                node,
                capabilities,
                granted,
                capability_set,
                client,
                limits,
            },
        )
}

proptest! {
    #[test]
    fn envelopes_round_trip(id in any::<u64>(), method in any::<String>(), body in any::<Option<u64>>(), requires in capabilities()) {
        round_trip(&Request { id, method:method.clone(), params:body, requires })?;
        round_trip(&Notification {method, params:body})?;
        round_trip(&Success {id, result:body})?;
        round_trip(&Failure {id, error:Error::invalid_params("invalid")})?;
    }

    #[test]
    fn cursors_keep_their_parts(parts in cursor_parts()) {
        let cursor = Cursor::new(&parts);
        round_trip(&cursor)?;
        let back: Cursor = serde_json::from_str(&serde_json::to_string(&cursor)?)?;
        prop_assert_eq!(back.parts(), Ok(parts));
    }

    /// Off the wire any string is a cursor; reading it either fails or gives
    /// parts that make exactly that cursor again.
    #[test]
    fn any_cursor_is_safe_to_read(text in prop_oneof![any::<String>(), "[0-9+.a]{0,24}"]) {
        let cursor: Cursor = serde_json::from_value(Value::from(text))?;
        if let Ok(parts) = cursor.parts() {
            prop_assert_eq!(Cursor::new(&parts), cursor);
        }
    }

    /// Decoding and encoding an error gives back the same bytes, `data` with
    /// them, whether it is there, `null` or absent.
    #[test]
    fn errors_come_back_byte_for_byte(
        code in open_value!(ErrorCode),
        message in any::<String>(),
        data in proptest::option::of(json_text()),
    ) {
        let wire = error_text(&code, &message, data.as_deref());
        let error: Error = serde_json::from_str(&wire)?;
        prop_assert_eq!(error.code(), &code);
        prop_assert_eq!(error.message(), message.as_str());
        prop_assert_eq!(error.data().map(RawJson::get), data.as_deref());
        prop_assert_eq!(serde_json::to_string(&error)?, wire);
        round_trip(&error)?;
    }

    #[test]
    fn typed_data_round_trips(limit in open_value!(LimitKind), max in any::<u64>()) {
        let data = LimitData { limit, max };
        let error = Error::with_data("too much", &data)?;
        let back: Error = serde_json::from_str(&serde_json::to_string(&error)?)?;
        prop_assert_eq!(back.data_as::<LimitData>(), Some(data));
    }

    /// `from_wire` keeps the spelling, and a value never changes its meaning on
    /// the way: a known spelling is the known variant from the start.
    #[test]
    fn open_values_keep_their_meaning(
        text in prop_oneof![
            any::<String>(),
            proptest::sample::select(Permission::KNOWN).prop_map(|p| p.to_string()),
        ]
    ) {
        let value = Permission::from_wire(text.clone());
        prop_assert_eq!(value.as_str(), text.as_str());
        prop_assert_eq!(
            Permission::KNOWN.contains(&value),
            Permission::KNOWN.iter().any(|known| known.as_str() == text)
        );
        round_trip(&value)?;
    }

    #[test]
    fn hello_round_trips(params in hello_params(), result in hello_result()) {
        round_trip(&params)?;
        round_trip(&result)?;
    }

    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        let _ = serde_json::from_slice::<Cursor>(&bytes);
        let _ = serde_json::from_slice::<Error>(&bytes);
        let _ = serde_json::from_slice::<HelloParams>(&bytes);
        let _ = serde_json::from_slice::<HelloResult>(&bytes);
    }
}

#[test]
fn missing_bodies_are_not_null() {
    assert!(serde_json::from_str::<Request<Option<u64>>>(r#"{"id":1,"method":"m"}"#).is_err());
    assert!(serde_json::from_str::<Notification<Option<u64>>>(r#"{"method":"m"}"#).is_err());
    assert!(serde_json::from_str::<Success<Option<u64>>>(r#"{"id":1}"#).is_err());
    assert!(serde_json::from_str::<Failure>(r#"{"id":1}"#).is_err());
}
