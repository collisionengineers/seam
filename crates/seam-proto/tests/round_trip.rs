//! Property tests: every base type of the protocol survives the wire, and no
//! input makes a decoder panic.

use std::fmt::Debug;

use proptest::prelude::*;
use seam_base::{ClientId, Incarnation, NodeId};
use seam_proto::hello::{
    Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
    Permission, ProtocolVersion, Token,
};
use seam_proto::{Cursor, CursorParts, Error, ErrorCode, LimitData, LimitKind};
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

/// A value of an open enum: a known one, or a word this build does not know.
macro_rules! open_value {
    ($name:ident) => {
        prop_oneof![
            proptest::sample::select($name::KNOWN),
            "z_[a-z_]{0,10}".prop_map($name::Unknown),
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

/// Any JSON value without floating point, whose text form is not exact.
fn json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(3, 16, 4, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            proptest::collection::btree_map(any::<String>(), inner, 0..4)
                .prop_map(|map| map.into_iter().collect()),
        ]
    })
}

fn error() -> impl Strategy<Value = Error> {
    // `null` data reads back as no data, which means the same.
    let data = proptest::option::of(json().prop_filter("null", |v| !v.is_null()));
    (open_value!(ErrorCode), any::<String>(), data).prop_map(|(code, message, data)| Error {
        code,
        message,
        data,
    })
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
    let node = (
        any::<u64>(),
        any::<String>(),
        any::<String>(),
        any::<String>(),
    )
        .prop_map(|(id, name, version, build)| NodeInfo {
            id: NodeId(id),
            name,
            version,
            build,
        });
    let session = (any::<u64>(), any::<u64>(), any::<u64>())
        .prop_map(|(node, inc, counter)| ClientId::new(NodeId(node), Incarnation(inc), counter));
    let limits = any::<[u64; 6]>().prop_map(|[a, b, c, d, e, f]| Limits {
        max_frame_bytes: a,
        max_json_depth: b,
        max_message_bytes: c,
        max_streams: d,
        max_subscriptions: e,
        key_retention_seconds: f,
    });
    (
        version(),
        node,
        capabilities(),
        permissions(),
        session,
        limits,
    )
        .prop_map(
            |(protocol, node, capabilities, granted, session, limits)| HelloResult {
                protocol,
                node,
                capabilities,
                granted,
                session,
                limits,
            },
        )
}

proptest! {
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
        match cursor.parts() {
            Ok(parts) => prop_assert_eq!(Cursor::new(&parts), cursor),
            Err(error) => prop_assert_eq!(error.code, ErrorCode::InvalidParams),
        }
    }

    #[test]
    fn errors_round_trip(error in error()) {
        round_trip(&error)?;
    }

    #[test]
    fn typed_data_round_trips(limit in open_value!(LimitKind), max in any::<u64>()) {
        let data = LimitData { limit, max };
        let error = Error::with_data("too much", &data);
        let back: Error = serde_json::from_str(&serde_json::to_string(&error)?)?;
        prop_assert_eq!(back.data_as::<LimitData>(), Some(data));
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
