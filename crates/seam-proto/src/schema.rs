//! The inventory of the protocol's wire types, and what is generated from it.
//!
//! [`inventory`] lists every public type that crosses the wire, once, in one
//! place, with the JSON Schema that `schemars` derives from its definition.
//! Adding a type is one line in the list below. A test reads the source of
//! this crate and of `seam-base` and fails for a public type that has a schema
//! and is not in the list, so a type cannot be left out unnoticed.
//!
//! [`crate::reference::generate`] turns the inventory into the files of the book's reference
//! (`docs/src/reference/protocol/`): one JSON Schema file per type and one page
//! per group, whose text is the types' doc comments. It does no I/O: it returns
//! file names and contents, so `cargo xtask schema` can write them and a test
//! can compare them with the committed ones on every platform. See
//! [`crate::reference`].

use schemars::JsonSchema;

use crate::reference::SchemaDoc;

/// One group of the list: the group's name and the types in it.
macro_rules! group {
    ($docs:ident, $group:literal, [$($type:ty),+ $(,)?]) => {
        $($docs.push(entry::<$type>($group));)+
    };
}

fn entry<T: JsonSchema>(group: &'static str) -> SchemaDoc {
    SchemaDoc::of::<T>(group)
}

/// Every public wire type of the protocol with its schema, in the order of
/// the list (the generated files do not depend on the order).
///
/// To add a type, add it to the group it belongs to in the source of this
/// function and run `cargo xtask schema`.
#[must_use]
pub fn inventory() -> Vec<SchemaDoc> {
    use crate::capabilities::{
        Budget, Capabilities, Depth, Effect, Fs, Hosts, Limit, Matcher, McpTarget, Mode, Net,
        Outward, Root, Roots, Rule, Spawn,
    };
    use crate::frame::StreamId;
    use crate::hello::{
        Capability, ClientInfo, ClientKind, HelloParams, HelloResult, Identity, Limits, NodeInfo,
        Permission, ProtocolVersion, Token,
    };
    use crate::item::{
        Approval, Assistant, Attachment, AttachmentKind, CallId, Compaction, ErrorItem, Item,
        ItemId, ItemKind, ModelChange, Note, Origin, SystemChange, ToolCall, ToolLink, ToolState,
        Usage, User,
    };
    use crate::{
        ConflictData, Cursor, Error, ErrorCode, LimitData, LimitKind, RawJson, UnsupportedData,
        VersionMismatchData,
    };
    use seam_base::{
        Address, ClientId, Incarnation, Name, NodeId, PaneId, SessionId, ThreadId, WindowId,
    };

    let mut docs = Vec::new();
    group!(
        docs,
        "base",
        [
            Incarnation,
            NodeId,
            Name,
            Address,
            ClientId,
            PaneId,
            SessionId,
            ThreadId,
            WindowId
        ]
    );
    group!(docs, "common", [Cursor, RawJson, StreamId]);
    group!(
        docs,
        "errors",
        [
            Error,
            ErrorCode,
            ConflictData,
            UnsupportedData,
            VersionMismatchData,
            LimitKind,
            LimitData
        ]
    );
    group!(
        docs,
        "hello",
        [
            ProtocolVersion,
            Capability,
            Permission,
            ClientKind,
            ClientInfo,
            Token,
            Identity,
            HelloParams,
            NodeInfo,
            Limits,
            HelloResult
        ]
    );
    group!(
        docs,
        "capabilities",
        [
            Capabilities,
            Budget,
            Mode,
            Fs,
            Root,
            Roots,
            Net,
            Hosts,
            Outward,
            Rule,
            Effect,
            Matcher,
            McpTarget,
            Spawn,
            Depth,
            Limit
        ]
    );
    group!(
        docs,
        "items",
        [
            ItemId,
            Item,
            ItemKind,
            Origin,
            CallId,
            Attachment,
            AttachmentKind,
            User,
            Assistant,
            ToolCall,
            ToolState,
            ToolLink,
            Approval,
            SystemChange,
            ModelChange,
            Compaction,
            Usage,
            Note,
            ErrorItem
        ]
    );
    docs
}
