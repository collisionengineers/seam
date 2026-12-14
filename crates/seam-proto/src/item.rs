//! The items of an agent's thread (`plans/areas/14-agent-core.md`, "Data").
//!
//! An [`Item`] is one typed entry with an [`ItemId`] and a parent, which makes a
//! thread a tree. The operations that append, branch and fork are in `seam-agent`.
//!
//! Decoding an item needs `serde_json`: the kind of an item is read from its JSON
//! text, so that a kind this build does not know is kept as that text.

use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use seam_base::{PaneId, ThreadId};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::Error;
use crate::open_enum::open_enum;
use crate::raw::RawJson;
use crate::tagged::{Members, capture, members, open_schema, open_tagged, tag_of};

pub use crate::tagged::UnknownVariant;

/// An item's place: the thread that committed it, and its position there.
///
/// The text form is the thread's ID, a dot and the position: `thr_00000000000000ab_3_17.5`.
/// Positions start at zero. A fork shares its origin's items by reference, so an
/// item keeps the ID of the thread that committed it, whichever thread's history
/// it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId {
    thread: ThreadId,
    position: u64,
}

impl ItemId {
    /// The item at `position` of the thread that committed it. The first item
    /// of a thread is at zero.
    #[must_use]
    pub const fn new(thread: ThreadId, position: u64) -> Self {
        Self { thread, position }
    }

    /// The thread that committed the item.
    #[must_use]
    pub const fn thread(self) -> ThreadId {
        self.thread
    }

    /// The item's position in its thread, from zero.
    #[must_use]
    pub const fn position(self) -> u64 {
        self.position
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.thread, self.position)
    }
}

impl FromStr for ItemId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let invalid = || not_an_item_id(text);
        // A thread's ID has no dot, so the last one separates the position.
        let (thread, position) = text.rsplit_once('.').ok_or_else(invalid)?;
        let thread = thread.parse::<ThreadId>().map_err(|_| invalid())?;
        let position = number(position).ok_or_else(invalid)?;
        Ok(Self { thread, position })
    }
}

/// A decimal number in its only spelling: no sign, no leading zero.
fn number(text: &str) -> Option<u64> {
    text.parse::<u64>()
        .ok()
        .filter(|value| value.to_string() == text)
}

impl Serialize for ItemId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ItemId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <String as Deserialize>::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for ItemId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ItemId".into()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        concat!(module_path!(), "::ItemId").into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^thr_[0-9a-f]{16}_(0|[1-9][0-9]*)_(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$",
            "description": "An item's place: the ID of the thread that committed it, a dot, \
                            and the item's position there, from zero. An item keeps this ID \
                            whichever thread's history it is in.",
        })
    }
}

fn not_an_item_id(text: &str) -> Error {
    Error::invalid_params(format!(
        "not an item id: {text:?} (a thread's ID, a dot and the item's position, from zero)"
    ))
}

open_enum! {
    /// The origin class of an item: where its content came from. A fork keeps
    /// it on every item it shares, and compaction keeps the classes apart, so
    /// that text that came from a tool result or another agent is never taken
    /// for an instruction from the person.
    pub enum Origin, unknown UnknownOrigin {
        /// From the person the thread answers to.
        Person = "person",
        /// From the project's files: context files, skills, attachments.
        Project = "project",
        /// From a tool's result.
        Tool = "tool",
        /// From another agent.
        Agent = "agent",
        /// From the node itself: a notice, a wake, a held input.
        Node = "node",
    }
}

/// The ID of one tool call, shared by every record of that call: the intent
/// and each outcome. The loop assigns it; a provider's own call ID may be
/// reused for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct CallId(pub String);

/// An attachment on a user's item: a reference to a snapshot the node holds,
/// never a path (`plans/areas/27-agent-collaboration.md`, "Attachments"). The
/// snapshot's hash, media type and maker arrive with that area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Attachment {
    /// What the attachment is.
    pub kind: AttachmentKind,
    /// Its name, as shown.
    pub name: String,
}

open_enum! {
    /// What an [`Attachment`] is.
    pub enum AttachmentKind, unknown UnknownAttachmentKind {
        /// A file, as it was when attached.
        File = "file",
        /// A folder, as an archive with a listing.
        Folder = "folder",
        /// A pane's output over a range of bytes.
        PaneOutput = "pane_output",
        /// Items of another thread.
        Items = "items",
        /// A change to files, as a diff.
        Diff = "diff",
        /// A branch of a repository, at one commit.
        Branch = "branch",
        /// An image.
        Image = "image",
        /// A link, not fetched.
        Url = "url",
    }
}

/// One typed entry of a thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Item {
    /// Where the item lives: the thread that committed it and its position.
    pub id: ItemId,
    /// The item this one continues: `null` when the thread that committed it
    /// had no history at all. The first item a fork commits itself has a
    /// parent, since the fork's history is its origin's up to the fork point.
    pub parent: Option<ItemId>,
    /// Where the item's content came from.
    pub origin: Origin,
    /// What kind of entry it is, and what it says. Its `kind` names the kind.
    pub body: ItemKind,
}

/// Every kind of item this build knows: the tags of [`ItemKind`].
const KNOWN_KINDS: [&str; 10] = [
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

/// What an [`Item`] is. The tag is `kind`.
///
/// A kind this build does not know is kept as the JSON text it arrived as, so
/// that a newer node's new kinds pass through an older client with nothing
/// lost: not a digit of a number, not the order of a field. A known kind is
/// decoded into its type and written again from it, which keeps the value of
/// its numbers but not their spelling, drops fields this build does not know,
/// and writes the fields in the type's order.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
    /// What was said to the agent, and by whom.
    User(User),
    /// The model's answer.
    Assistant(Assistant),
    /// One record of a tool call: its intent, or an outcome.
    ToolCall(ToolCall),
    /// A tool call waits for an approval.
    Approval(Approval),
    /// A section of the system prompt, or the list of tools, changed.
    SystemChange(SystemChange),
    /// The model, or its thinking level, changed.
    ModelChange(ModelChange),
    /// A summary that replaces older items in the model's view. The originals
    /// stay in the tree.
    Compaction(Compaction),
    /// What a model request or a turn used.
    Usage(Usage),
    /// A note from an extension.
    Note(Note),
    /// Something failed.
    Error(ErrorItem),
    /// A kind this build does not know, kept as the JSON text it arrived as.
    Unknown(UnknownItem),
}

/// The known kinds, as the schema derive gives them. Nothing constructs it:
/// it is read for its schema.
#[derive(JsonSchema)]
#[allow(dead_code)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum KnownKind {
    User(User),
    Assistant(Assistant),
    ToolCall(ToolCall),
    Approval(Approval),
    SystemChange(SystemChange),
    ModelChange(ModelChange),
    Compaction(Compaction),
    Usage(Usage),
    Note(Note),
    Error(ErrorItem),
}

impl JsonSchema for ItemKind {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ItemKind".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        // One branch per known kind, then the branch of every other kind, so
        // that a validator built from the schema accepts what the type passes
        // through. A test holds the branches.
        let known = <KnownKind as JsonSchema>::json_schema(generator);
        open_schema(
            known,
            "kind",
            &KNOWN_KINDS,
            "What an [`Item`] is. The tag is `kind`. A kind this build does not know is kept as the JSON text it arrived as.",
        )
    }
}

/// The payload of a [`ItemKind::User`] item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct User {
    /// The text.
    pub text: String,
    /// What came with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
    /// Who sent it, as a principal is written (`plans/areas/17-safety.md`,
    /// "Principals and capabilities"): `person:alex@desktop`, `agent:team/name`
    /// or `node`.
    pub from: String,
}

/// The payload of an [`ItemKind::Assistant`] item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Assistant {
    /// The answer's text.
    pub text: String,
    /// A summary of the model's reasoning, if the model gives one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
}

/// The payload of a [`ItemKind::ToolCall`] item: one record of one call.
///
/// Items are immutable, so a call is more than one record, all with the same
/// `call`: one as `started` before the tool runs, and again as `completed` or
/// `failed` once it has (`plans/areas/14-agent-core.md`, "Commit rules"). The
/// latest record of a call is its state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ToolCall {
    /// The call this is a record of.
    pub call: CallId,
    /// The tool's name.
    pub name: String,
    /// The arguments as the broker checked them.
    pub arguments: Value,
    /// Where the call stands in this record.
    pub state: ToolState,
    /// What the call shows beside its result: the pane it ran in, the diff it
    /// made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<ToolLink>,
}

open_tagged! {
    /// Where a tool call stands in one record of it.
    pub enum ToolState,
    tag = "state",
    unknown = Unknown,
    what = "state of a tool call",
    description = "Where a tool call stands in one record of it. A variant this build does not know is kept as received."
    {
        /// Committed before the tool runs. The attempt identifies this run of the
        /// call and is given to its child process; after a crash a second run is a
        /// second `started` record.
        Started {
            /// This run of the call, from one.
            attempt: u64,
        } = "started",
        /// The tool returned a result.
        Completed {
            /// What the tool returned.
            result: Value,
        } = "completed",
        /// The tool failed.
        Failed {
            /// Why, for the model.
            error: String,
        } = "failed",
    }
}

open_tagged! {
    /// What a tool call shows beside its result.
    pub enum ToolLink,
    tag = "link",
    unknown = Unknown,
    what = "link of a tool call",
    description = "What a tool call shows beside its result. A variant this build does not know is kept as received."
    {
        /// The pane the call ran in.
        Pane {
            /// The pane.
            pane: PaneId,
        } = "pane",
        /// The change the call made to a file.
        Diff {
            /// The file, relative to the thread's folder.
            path: String,
        } = "diff",
    }
}

/// The payload of an [`ItemKind::Approval`] item. The approval object, with
/// its options, who may answer and the answer, is `plans/areas/17-safety.md`'s;
/// the thread shows that the call waits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Approval {
    /// The call that waits.
    pub call: CallId,
}

open_tagged! {
    /// The payload of an [`ItemKind::SystemChange`] item.
    pub enum SystemChange,
    tag = "change",
    unknown = Unknown,
    what = "change of a system change item",
    description = "The payload of a system change item: a section of the system prompt or the list of tools changed. A variant this build does not know is kept as received."
    {
        /// One section of the system prompt was replaced.
        Section {
            /// The section's name.
            name: String,
            /// Its new text.
            text: String,
        } = "section",
        /// The list of tools changed.
        Tools {
            /// The tools the thread sees now.
            tools: Vec<String>,
        } = "tools",
    }
}

/// The payload of an [`ItemKind::ModelChange`] item. The model is named as the
/// model layer names it; its typed reference arrives with
/// `plans/areas/15-models.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModelChange {
    /// The model the thread uses now.
    pub model: String,
    /// The thinking level asked for, if the model has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
}

/// The payload of a [`ItemKind::Compaction`] item. Its parts, one per origin
/// class, are compaction's to add (`plans/areas/14-agent-core.md`, "Context").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Compaction {
    /// The summary the model sees in place of the older items.
    pub summary: String,
}

/// What a model request or a turn used, in tokens. Cost is the model layer's
/// to compute from the registry; a thread keeps the counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Usage {
    /// Tokens read that were not read from a cache.
    pub input: u64,
    /// Tokens written.
    pub output: u64,
    /// Tokens read from the provider's cache of an earlier request.
    pub cache_read: u64,
    /// Tokens written to that cache.
    pub cache_write: u64,
    /// Tokens of reasoning.
    pub reasoning: u64,
    /// Whether the provider reported the counts. An estimate has this false.
    pub known: bool,
}

/// The payload of an [`ItemKind::Note`] item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Note {
    /// The extension that wrote the note.
    pub from: String,
    /// The note.
    pub text: String,
}

/// The payload of an [`ItemKind::Error`] item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ErrorItem {
    /// What failed, for people.
    pub message: String,
    /// A code a client classifies the error by, if the error has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// An item of a kind this build does not know: the JSON text of its kind as it
/// arrived, `kind` included, so that a number keeps its digits and its
/// exponent and the fields keep their order.
///
/// It is made by decoding an [`ItemKind`] or by [`UnknownItem::from_text`], and
/// its `kind` never names a kind this build knows. So whatever was written
/// decodes to it again, and it writes back the text it came as.
#[derive(Debug, Clone, PartialEq)]
pub struct UnknownItem {
    kind: String,
    text: RawJson,
}

impl UnknownItem {
    /// An item of an unknown kind from the JSON text of its kind: one object
    /// whose `kind` names no kind this build knows. A known kind is made as
    /// itself, from its type.
    ///
    /// # Errors
    ///
    /// [`Error::invalid_params`] if `text` is not one JSON object, if it has no
    /// `kind` or its `kind` is not a string, or if its `kind` is one this build
    /// knows.
    pub fn from_text(text: String) -> Result<Self, Error> {
        let invalid = |why: String| {
            Error::invalid_params(format!(
                "not an item of an unknown kind: {why} (an object whose `kind` \
                 names no kind this build knows)"
            ))
        };
        let raw = RawJson::from_text(text).map_err(|why| invalid(why.to_string()))?;
        let kind = kind_tag(raw.get()).map_err(invalid)?;
        if KNOWN_KINDS.contains(&kind.as_str()) {
            return Err(invalid(format!("{kind:?} is a kind this build knows")));
        }
        Ok(Self { kind, text: raw })
    }

    /// An item the decoder found: its kind is not one of this build's, by the
    /// match it was found in.
    fn from_parts(kind: String, text: RawJson) -> Self {
        Self { kind, text }
    }

    /// The kind, as the text's `kind` says.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The JSON text of the item's kind, as received.
    #[must_use]
    pub fn text(&self) -> &str {
        self.text.get()
    }
}

/// The `kind` of an item's kind, from the JSON text of the kind: an error
/// message if there is none or it is not a string.
fn kind_tag(text: &str) -> Result<String, String> {
    let members = members::<serde_json::Error>(text).map_err(|why| why.to_string())?;
    tag_of::<serde_json::Error>(&members, "kind", "kind of an item").map_err(|why| why.to_string())
}

/// The members without `key`, as JSON text: each member as its text, so that
/// a number in one keeps its digits.
fn except(members: &Members, key: &str) -> Result<String, serde_json::Error> {
    let kept: Members = members
        .iter()
        .filter(|(name, _)| name.as_str() != key)
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    serde_json::to_string(&kept)
}

impl Serialize for ItemKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // A known kind is its payload with the tag added. The payloads are
        // small and hold no raw JSON, so writing one through a value loses
        // nothing.
        let (tag, payload) = match self {
            Self::User(user) => ("user", serde_json::to_value(user)),
            Self::Assistant(assistant) => ("assistant", serde_json::to_value(assistant)),
            Self::ToolCall(call) => ("tool_call", serde_json::to_value(call)),
            Self::Approval(approval) => ("approval", serde_json::to_value(approval)),
            Self::SystemChange(change) => ("system_change", serde_json::to_value(change)),
            Self::ModelChange(change) => ("model_change", serde_json::to_value(change)),
            Self::Compaction(compaction) => ("compaction", serde_json::to_value(compaction)),
            Self::Usage(usage) => ("usage", serde_json::to_value(usage)),
            Self::Note(note) => ("note", serde_json::to_value(note)),
            Self::Error(error) => ("error", serde_json::to_value(error)),
            Self::Unknown(unknown) => return unknown.text.serialize(serializer),
        };
        let payload = payload.map_err(serde::ser::Error::custom)?;
        let Value::Object(mut fields) = payload else {
            return Err(serde::ser::Error::custom(format!(
                "the payload of a {tag} item is not an object"
            )));
        };
        fields.insert("kind".to_owned(), Value::String(tag.to_owned()));
        fields.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ItemKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The kind as its text, before anything is decoded from it: what this
        // build does not know stays as it came. Only serde_json can do this
        // (see [`RawJson`]); from a value it is an error, never a loss.
        let raw = capture(deserializer, "the kind of an item")?;
        let text = raw.get();
        let members = members::<serde_json::Error>(text).map_err(|why| {
            serde::de::Error::custom(format!("the kind of an item is not an object: {why}"))
        })?;
        let kind = tag_of::<serde_json::Error>(&members, "kind", "kind of an item")
            .map_err(serde::de::Error::custom)?;
        let item = match kind.as_str() {
            "user" => Self::User(from_text(text, "user")?),
            "assistant" => Self::Assistant(from_text(text, "assistant")?),
            "tool_call" => Self::ToolCall(from_text(text, "tool_call")?),
            "approval" => Self::Approval(from_text(text, "approval")?),
            // The change is a tagged kind of its own: it gets the item's kind
            // without the tag, which is not its member.
            "system_change" => Self::SystemChange(from_text(
                &except(&members, "kind").map_err(serde::de::Error::custom)?,
                "system_change",
            )?),
            "model_change" => Self::ModelChange(from_text(text, "model_change")?),
            "compaction" => Self::Compaction(from_text(text, "compaction")?),
            "usage" => Self::Usage(from_text(text, "usage")?),
            "note" => Self::Note(from_text(text, "note")?),
            "error" => Self::Error(from_text(text, "error")?),
            _ => {
                return Ok(Self::Unknown(UnknownItem::from_parts(
                    kind,
                    RawJson::from_raw(raw),
                )));
            }
        };
        Ok(item)
    }
}

/// The payload of one known kind, from the JSON text of the kind with its tag.
fn from_text<T: for<'de> Deserialize<'de>, E: serde::de::Error>(
    text: &str,
    kind: &str,
) -> Result<T, E> {
    serde_json::from_str(text).map_err(|why| E::custom(format!("{kind} item: {why}")))
}
