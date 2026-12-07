//! `hello`, the first message on a connection (`plans/areas/10-protocol.md`,
//! "Hello").
//!
//! The test below is here and not on [`Permission`], whose documentation is its
//! schema's description. The payload of an unknown value is private, so nobody
//! can make one that would be sent as `admin` and read back as
//! [`Permission::Admin`]:
//!
//! ```compile_fail
//! use seam_proto::hello::{Permission, UnknownPermission};
//! let permission = Permission::Unknown(UnknownPermission("admin".to_owned()));
//! ```

use std::fmt;

use schemars::JsonSchema;
use seam_base::{ClientId, Name, NodeId};
use serde::{Deserialize, Serialize};

use crate::open_enum::open_enum;
use crate::{Error, RawJson, VersionMismatchData};

/// The method name.
pub const METHOD: &str = "hello";

/// The protocol version this build speaks.
pub const PROTOCOL: ProtocolVersion = ProtocolVersion { major: 1, minor: 0 };

/// The largest frame, in bytes; larger payloads are split ("Framing").
pub const MAX_FRAME_BYTES: u64 = 256 * 1024;

/// How long idempotency keys are remembered unless configured otherwise.
pub const DEFAULT_KEY_RETENTION_SECONDS: u64 = 24 * 60 * 60;

/// A protocol version. A different major version is refused; minor versions
/// never break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolVersion {
    /// Changes only when old and new cannot talk to each other.
    pub major: u16,
    /// Grows with compatible additions.
    pub minor: u16,
}

impl ProtocolVersion {
    /// Whether a connection with a peer that speaks `peer` may go on.
    ///
    /// # Errors
    ///
    /// `version_mismatch`, with this side's version as data, if the major
    /// versions differ.
    pub fn accept(self, peer: Self) -> Result<(), Error> {
        if self.major == peer.major {
            return Ok(());
        }
        let message = format!(
            "this side speaks protocol {self}, the peer speaks {peer}: \
             the major versions differ, so update the older one"
        );
        let data = VersionMismatchData { protocol: self };
        // Either way an error comes out: `internal` if the data cannot be
        // encoded.
        Err(Error::with_data(message, &data).unwrap_or_else(|failure| failure))
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// The name of an optional feature. It is used only if both sides list it.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Capability(pub String);

open_enum! {
    /// Something a connection may do.
    pub enum Permission, unknown UnknownPermission {
        /// See objects and their events.
        Observe = "observe",
        /// Type into panes and threads.
        Input = "input",
        /// Change sizes.
        Resize = "resize",
        /// Answer approvals.
        Approve = "approve",
        /// Start agents and panes.
        Spawn = "spawn",
        /// Change and remove objects.
        Manage = "manage",
        /// Administer the node.
        Admin = "admin",
    }
}

open_enum! {
    /// What kind of program the client is.
    pub enum ClientKind, unknown UnknownClientKind {
        /// The terminal client.
        Tui = "tui",
        /// The desktop app.
        Desktop = "desktop",
        /// The Android app.
        Mobile = "mobile",
        /// A command run from a shell or a script.
        Cli = "cli",
        /// An extension process.
        Extension = "extension",
        /// A guest's bridge.
        Guest = "guest",
        /// Another node.
        Node = "node",
    }
}

/// The client, as it describes itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClientInfo {
    /// The program's name.
    pub name: String,
    /// The program's version.
    pub version: String,
    /// What kind of program it is.
    pub kind: ClientKind,
}

/// A secret that proves an extension's or a guest's identity. `Debug` does not
/// show it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Token(pub String);

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(..)")
    }
}

/// How the caller proves who it is. The node never trusts an identity a client
/// merely states: a uid or a key is read from the transport, not from here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Identity {
    /// The user id of the peer of the local socket.
    Local,
    /// The mesh key the link was authenticated with.
    Mesh,
    /// A token, for extensions and guests.
    Token {
        /// The secret.
        token: Token,
    },
}

/// The parameters of `hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HelloParams {
    /// The protocol version the client speaks.
    pub protocol: ProtocolVersion,
    /// The client.
    pub client: ClientInfo,
    /// How the client proves who it is.
    pub identity: Identity,
    /// The optional features the client has.
    pub capabilities: Vec<Capability>,
    /// What the client would like to be allowed to do.
    pub want: Vec<Permission>,
}

/// The node, as it describes itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NodeInfo {
    /// The node's stable ID.
    pub id: NodeId,
    /// The node's name, as in `@node/…`.
    pub name: Name,
    /// The version of the program.
    pub version: String,
    /// Which build of that version.
    pub build: String,
}

/// The limits of a connection. Exceeding one inside a well-formed frame is an
/// error; the connection stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Limits {
    /// The largest frame, in bytes.
    pub max_frame_bytes: u64,
    /// The deepest nesting of a JSON message.
    pub max_json_depth: u64,
    /// The largest JSON message, in bytes.
    pub max_message_bytes: u64,
    /// The most streams open on one connection.
    pub max_streams: u64,
    /// The most subscriptions on one connection.
    pub max_subscriptions: u64,
    /// How long ordinary RPC idempotency keys are remembered, in seconds.
    ///
    /// After this window, a retry is evaluated as a new call and may commit
    /// again or return a conflict. Re-read the affected state before retrying.
    pub key_retention_seconds: u64,
}

/// The effective capability set of the agent a connection acts for
/// (`plans/areas/17-safety.md`, "Principals and capabilities").
///
/// **Provisional:** its Rust type is being written in pull request #51 and takes
/// the place of this one there. Until then it is any JSON object, carried as the
/// text it arrived as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CapabilitySet(RawJson);

impl CapabilitySet {
    /// The set in `json`, if that is a JSON object.
    #[must_use]
    pub fn new(json: RawJson) -> Option<Self> {
        json.get().starts_with('{').then_some(Self(json))
    }

    /// The object as JSON.
    #[must_use]
    pub fn json(&self) -> &RawJson {
        &self.0
    }
}

impl<'de> Deserialize<'de> for CapabilitySet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(RawJson::deserialize(deserializer)?)
            .ok_or_else(|| serde::de::Error::custom("a capability set is a JSON object"))
    }
}

impl JsonSchema for CapabilitySet {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "CapabilitySet".into()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        concat!(module_path!(), "::CapabilitySet").into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "object",
            "description": "The effective capability set of an agent (area 17). \
                            Provisional until pull request #51.",
        })
    }
}

/// The result of `hello`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HelloResult {
    /// The protocol version the node speaks.
    pub protocol: ProtocolVersion,
    /// The node.
    pub node: NodeInfo,
    /// The optional features the node has.
    pub capabilities: Vec<Capability>,
    /// What this connection may do.
    pub granted: Vec<Permission>,
    /// For agents and extensions, the effective capability set of the agent they
    /// act for; absent for people's clients. Provisional (pull request #51).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_set: Option<CapabilitySet>,
    /// The ID of this connection.
    pub client: ClientId,
    /// The limits of this connection.
    pub limits: Limits,
}
