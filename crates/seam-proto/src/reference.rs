//! The generated reference: JSON Schema files and the pages of the book, made
//! from the schemas of the wire types. The text of a page is the doc comments
//! of the types.
//!
//! Nothing here does I/O. [`generate`] returns the files; `cargo xtask schema`
//! writes them and the tests of this crate compare them with the committed
//! ones. The generator takes the types as [`SchemaDoc`]s, so it can be run on
//! types that are not in [`crate::schema::inventory`] (the tests do).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use schemars::JsonSchema;
use serde_json::{Map, Value};

/// The folder of the generated files, from the repository's root. Pages are
/// `types-<group>.md` in it, schema files are `schema/<Name>.json`.
pub const ROOT: &str = "docs/src/reference/protocol";

/// The command that regenerates the files.
pub const COMMAND: &str = "cargo xtask schema";

/// One wire type: its name, the page it is on and its JSON Schema.
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaDoc {
    /// The name of the type: the schema's name, and the name of its file.
    pub name: String,
    /// The group of types it is documented with: a page's name.
    pub group: String,
    /// The schema, with the type's doc comment as its `description`.
    pub schema: Value,
}

impl SchemaDoc {
    /// The document of the type `T`, in the page `group`.
    #[must_use]
    pub fn of<T: JsonSchema>(group: &str) -> Self {
        Self {
            name: T::schema_name().into_owned(),
            group: group.to_owned(),
            schema: schemars::generate::SchemaSettings::default()
                .into_generator()
                .into_root_schema_for::<T>()
                .to_value(),
        }
    }
}

/// Why the files cannot be generated.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GenerateError {
    /// Two types would write the same file, on this or on a system that does
    /// not tell upper from lower case.
    #[error("the types `{0}` and `{1}` have names that are one file")]
    SameFile(String, String),
    /// A type has no doc comment: it would have an empty reference.
    #[error("the type `{0}` has no documentation: its doc comment is its reference page")]
    NoDescription(String),
    /// A name or group that cannot be a file name.
    #[error("`{0}` cannot be a file name")]
    BadName(String),
}

/// Whether `path`, below [`ROOT`], is a file this module generates.
#[must_use]
pub fn is_generated(path: &str) -> bool {
    (path.starts_with("schema/") && path.ends_with(".json"))
        || (path.starts_with("types-") && path.ends_with(".md") && !path.contains('/'))
}

/// A generated file that does not match what the types produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stale {
    /// The file is not committed.
    Missing(String),
    /// The file differs from what the types produce.
    Changed(String),
    /// The file is committed and no type produces it any more.
    Extra(String),
}

impl Stale {
    /// A line for a person: which file, and what to run.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Missing(path) => {
                format!("{ROOT}/{path} is missing; run `{COMMAND}` and commit the result")
            }
            Self::Changed(path) => {
                format!("{ROOT}/{path} is stale; run `{COMMAND}` and commit the result")
            }
            Self::Extra(path) => format!(
                "{ROOT}/{path} is no longer generated; run `{COMMAND}` (it removes it) and commit the result"
            ),
        }
    }
}

/// What differs between the files the types produce and the committed ones.
/// Both are keyed by the path below [`ROOT`]; `committed` holds the generated
/// files only (see [`is_generated`]). Line endings of the committed files do
/// not matter: a checkout may have turned `\n` into `\r\n`.
#[must_use]
pub fn stale(
    expected: &BTreeMap<String, String>,
    committed: &BTreeMap<String, String>,
) -> Vec<Stale> {
    let mut found = Vec::new();
    for (path, text) in expected {
        match committed.get(path) {
            None => found.push(Stale::Missing(path.clone())),
            Some(have) if have.replace("\r\n", "\n") != *text => {
                found.push(Stale::Changed(path.clone()));
            }
            Some(_) => {}
        }
    }
    found.extend(
        committed
            .keys()
            .filter(|path| !expected.contains_key(*path))
            .map(|path| Stale::Extra(path.clone())),
    );
    found
}

/// The files for `docs`, by path below [`ROOT`]. The same input always gives
/// the same bytes: names and keys are sorted, line endings are `\n`, nothing
/// depends on the machine or the time.
///
/// # Errors
///
/// See [`GenerateError`].
pub fn generate(docs: &[SchemaDoc]) -> Result<BTreeMap<String, String>, GenerateError> {
    let mut by_name: BTreeMap<String, &SchemaDoc> = BTreeMap::new();
    for doc in docs {
        for part in [&doc.name, &doc.group] {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return Err(GenerateError::BadName(part.clone()));
            }
        }
        if doc.schema["description"]
            .as_str()
            .is_none_or(|text| text.trim().is_empty())
        {
            return Err(GenerateError::NoDescription(doc.name.clone()));
        }
        if let Some(other) = by_name.insert(doc.name.to_ascii_lowercase(), doc) {
            return Err(GenerateError::SameFile(
                other.name.clone(),
                doc.name.clone(),
            ));
        }
    }
    let mut files = BTreeMap::new();
    let mut groups: BTreeMap<&str, Vec<&SchemaDoc>> = BTreeMap::new();
    for doc in docs {
        files.insert(format!("schema/{}.json", doc.name), json(&doc.schema));
        groups.entry(&doc.group).or_default().push(doc);
    }
    let pages: BTreeMap<&str, &str> = docs
        .iter()
        .map(|doc| (doc.name.as_str(), doc.group.as_str()))
        .collect();
    for (group, mut members) in groups {
        members.sort_by(|a, b| a.name.cmp(&b.name));
        files.insert(format!("types-{group}.md"), page(group, &members, &pages));
    }
    Ok(files)
}

/// A schema as text: keys sorted at every level, two-space indentation, one
/// `\n` at the end.
fn json(schema: &Value) -> String {
    let mut text = serde_json::to_string_pretty(&sorted(schema)).unwrap_or_default();
    text.push('\n');
    text
}

fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = Map::new();
            for key in keys {
                out.insert(key.clone(), sorted(&map[key]));
            }
            Value::Object(out)
        }
        Value::Array(list) => Value::Array(list.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// Escapes what mdBook would take for markup, outside code spans: `<` and `>`
/// (a type such as `Vec<T>` would be HTML), `{{` (a directive) and, in a table
/// cell, `|`.
fn escape(text: &str, cell: bool) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for ch in text.chars() {
        match ch {
            '`' => {
                in_code = !in_code;
                out.push(ch);
            }
            '<' if !in_code => out.push_str("&lt;"),
            '>' if !in_code => out.push_str("&gt;"),
            '{' if !in_code => out.push_str("&#123;"),
            '|' if cell => out.push_str(if in_code { "&#124;" } else { "\\|" }),
            _ => out.push(ch),
        }
    }
    if in_code && cell {
        // An unbalanced backtick must not swallow the rest of the row.
        return out.replace('`', "'");
    }
    out
}

/// Turns rustdoc links, whose targets are Rust paths (`[`Item`](crate::Item)`),
/// into their text: a path is no address in the book. Other links stay.
fn plain_links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let (head, tail) = rest.split_at(at);
        let target = &tail[2..];
        let Some(end) = target.find(')') else { break };
        let (link, after) = (&target[..end], &target[end + 1..]);
        let rust_path = link.contains("::") && !link.contains("://");
        match head.rfind('[').filter(|_| rust_path) {
            Some(open) => {
                out.push_str(&head[..open]);
                out.push_str(&head[open + 1..]);
                rest = after;
            }
            None => {
                out.push_str(head);
                out.push_str("](");
                rest = target;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A doc comment as a block: headings are demoted below the type's own.
fn block(text: &str) -> String {
    let mut out = String::new();
    for line in plain_links(text.trim()).lines() {
        if line.starts_with('#') {
            out.push_str("###");
        }
        out.push_str(&escape(line, false));
        out.push('\n');
    }
    out
}

fn cell(text: &str) -> String {
    escape(
        &plain_links(&text.split_whitespace().collect::<Vec<_>>().join(" ")),
        true,
    )
}

fn page(group: &str, members: &[&SchemaDoc], pages: &BTreeMap<&str, &str>) -> String {
    let mut out = format!("# Types: {group}\n\n");
    out.push_str(
        "Generated by `cargo xtask schema` from the documentation of the types in `seam-proto`. \
         Do not edit it: change the doc comment and generate again. Each type has a JSON Schema \
         file beside this page.\n",
    );
    for doc in members {
        let _ = write!(out, "\n## {}\n\n", doc.name);
        out.push_str(&block(
            doc.schema["description"].as_str().unwrap_or_default(),
        ));
        let _ = write!(
            out,
            "\nSchema: [`schema/{0}.json`](schema/{0}.json)\n",
            doc.name
        );
        out.push_str(&shape(&doc.schema, group, pages));
    }
    out
}

/// The part of a type's section that is not its description: its fields, its
/// variants or its values.
fn shape(schema: &Value, group: &str, pages: &BTreeMap<&str, &str>) -> String {
    let mut out = String::new();
    let name = |reference: &str| type_ref(reference, group, pages);
    if let Some(properties) = schema["properties"].as_object() {
        let required: BTreeSet<&str> = schema["required"]
            .as_array()
            .map(|list| list.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        out.push_str("\n| Field | Type | Required | Description |\n|---|---|---|---|\n");
        let mut names: Vec<&String> = properties.keys().collect();
        names.sort();
        for field in names {
            let property = &properties[field];
            let _ = writeln!(
                out,
                "| `{field}` | {} | {} | {} |",
                type_of(property, &name),
                if required.contains(field.as_str()) {
                    "yes"
                } else {
                    "no"
                },
                cell(property["description"].as_str().unwrap_or_default()),
            );
        }
    } else if let Some(variants) = ["oneOf", "anyOf"]
        .iter()
        .find_map(|key| schema[*key].as_array())
    {
        out.push_str("\n| Variant | Type | Description |\n|---|---|---|\n");
        for variant in variants {
            let label = variant_label(variant);
            let _ = writeln!(
                out,
                "| {label} | {} | {} |",
                type_of(variant, &name),
                cell(variant["description"].as_str().unwrap_or_default()),
            );
        }
    } else {
        let _ = write!(out, "\nType: {}", type_of(schema, &name));
        if let Some(pattern) = schema["pattern"].as_str() {
            let _ = write!(out, ", pattern `{}`", pattern.replace('`', "'"));
        }
        out.push_str(".\n");
    }
    out
}

/// What names a variant: its tag value, its single constant or its type.
fn variant_label(variant: &Value) -> String {
    let constant = |value: &Value| {
        value
            .as_str()
            .map(|text| format!("`{}`", text.replace('`', "'")))
    };
    if let Some(label) = constant(&variant["const"]) {
        return label;
    }
    if let Some(properties) = variant["properties"].as_object() {
        for property in properties.values() {
            if let Some(label) = constant(&property["const"]) {
                return label;
            }
        }
    }
    "(other)".to_owned()
}

fn type_ref(reference: &str, group: &str, pages: &BTreeMap<&str, &str>) -> String {
    let name = reference.rsplit('/').next().unwrap_or(reference);
    match pages.get(name) {
        Some(page) if *page == group => format!("[`{name}`](#{})", name.to_ascii_lowercase()),
        Some(page) => format!("[`{name}`](types-{page}.md#{})", name.to_ascii_lowercase()),
        None => format!("`{name}`"),
    }
}

/// A schema's type as a short phrase.
fn type_of(schema: &Value, name: &dyn Fn(&str) -> String) -> String {
    if let Some(reference) = schema["$ref"].as_str() {
        return name(reference);
    }
    if let Some(constant) = schema.get("const") {
        return format!("`{}`", constant.to_string().replace('`', "'")).replace('|', "&#124;");
    }
    if let Some(values) = schema["enum"].as_array() {
        return values
            .iter()
            .map(|value| format!("`{}`", value.to_string().replace('`', "'")))
            .collect::<Vec<_>>()
            .join(" or ")
            .replace('|', "&#124;");
    }
    for key in ["oneOf", "anyOf", "allOf"] {
        if let Some(list) = schema[key].as_array() {
            return list
                .iter()
                .map(|member| type_of(member, name))
                .collect::<Vec<_>>()
                .join(" or ");
        }
    }
    let kinds: Vec<&str> = match &schema["type"] {
        Value::String(kind) => vec![kind.as_str()],
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    let one = |kind: &str| match kind {
        "array" => match schema.get("items") {
            Some(items) => format!("list of {}", type_of(items, name)),
            None => "list".to_owned(),
        },
        "object" => match schema.get("additionalProperties") {
            Some(values) if values.is_object() => format!("map to {}", type_of(values, name)),
            _ => "object".to_owned(),
        },
        other => format!("`{other}`"),
    };
    if kinds.is_empty() {
        return "any".to_owned();
    }
    kinds
        .iter()
        .map(|kind| one(kind))
        .collect::<Vec<_>>()
        .join(" or ")
}
