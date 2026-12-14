//! "CI job fails on a changed type without regenerated files" (`10/P6`).
//!
//! The committed JSON Schemas and reference pages must be what the types
//! produce now, on every platform; `cargo xtask schema` writes them. Also: the
//! inventory lists every public type that has a schema, and generation does not
//! depend on the machine.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use schemars::JsonSchema;
use seam_proto::reference::{
    COMMAND, GenerateError, ROOT, SchemaDoc, Stale, generate, is_generated, stale,
};
use seam_proto::schema::inventory;
use serde::{Deserialize, Serialize};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The generated files as committed, by path below `ROOT`.
fn committed() -> BTreeMap<String, String> {
    fn walk(dir: &Path, prefix: &str, found: &mut BTreeMap<String, String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                walk(&entry.path(), &format!("{path}/"), found);
            } else if is_generated(&path) {
                found.insert(path, fs::read_to_string(entry.path()).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(&repository().join(ROOT), "", &mut found);
    found
}

fn expected() -> BTreeMap<String, String> {
    generate(&inventory()).unwrap()
}

#[test]
fn the_committed_files_are_what_the_types_produce() {
    let problems: Vec<String> = stale(&expected(), &committed())
        .iter()
        .map(Stale::describe)
        .collect();
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

/// A wire type as it was, and the same type after a change.
mod before {
    use super::*;

    /// A widget.
    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Widget {
        /// How big.
        pub size: u32,
    }
}

mod after {
    use super::*;

    /// A widget.
    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Widget {
        /// How big.
        pub size: u32,
        /// What colour: a field added without generating again.
        pub colour: Option<String>,
    }

    /// A widget, now with a better description.
    #[derive(Serialize, Deserialize, JsonSchema)]
    #[schemars(rename = "Widget")]
    pub struct Reworded {
        /// How big.
        pub size: u32,
    }
}

fn fixture<T: JsonSchema>() -> BTreeMap<String, String> {
    generate(&[SchemaDoc::of::<T>("fixture")]).unwrap()
}

#[test]
fn a_changed_type_without_regenerated_files_fails_and_says_how_to_fix_it() {
    let committed = fixture::<before::Widget>();
    assert!(stale(&fixture::<before::Widget>(), &committed).is_empty());

    for changed in [fixture::<after::Widget>(), fixture::<after::Reworded>()] {
        let found = stale(&changed, &committed);
        let lines: Vec<String> = found.iter().map(Stale::describe).collect();
        assert_eq!(
            found,
            [
                Stale::Changed("schema/Widget.json".to_owned()),
                Stale::Changed("types-fixture.md".to_owned())
            ],
            "{lines:?}"
        );
        for line in &lines {
            assert!(line.contains(ROOT), "{line}");
            assert!(line.contains(&format!("`{COMMAND}`")), "{line}");
        }
        assert!(
            lines[0].contains("schema/Widget.json is stale"),
            "{lines:?}"
        );
    }
}

#[test]
fn a_new_or_removed_type_is_stale_too() {
    let one = fixture::<before::Widget>();
    let none = BTreeMap::new();
    assert_eq!(
        stale(&one, &none),
        [
            Stale::Missing("schema/Widget.json".to_owned()),
            Stale::Missing("types-fixture.md".to_owned())
        ]
    );
    assert_eq!(
        stale(&none, &one),
        [
            Stale::Extra("schema/Widget.json".to_owned()),
            Stale::Extra("types-fixture.md".to_owned())
        ]
    );
}

#[test]
fn a_checkout_with_crlf_is_not_stale() {
    let expected = expected();
    let crlf: BTreeMap<String, String> = expected
        .iter()
        .map(|(path, text)| (path.clone(), text.replace('\n', "\r\n")))
        .collect();
    assert!(stale(&expected, &crlf).is_empty());
}

#[test]
fn generation_is_deterministic() {
    let first = expected();
    assert_eq!(first, expected());
    assert_eq!(
        first,
        generate(&inventory().into_iter().rev().collect::<Vec<_>>()).unwrap()
    );
    for (path, text) in &first {
        assert!(is_generated(path), "{path}");
        assert!(!text.contains('\r'), "{path}: a carriage return");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{path}");
        assert!(!text.contains(env!("CARGO_MANIFEST_DIR")), "{path}: a path");
        assert!(
            !text.lines().any(|line| line.ends_with(' ')),
            "{path}: trailing space"
        );
    }
    // The same schema in another key order is the same file.
    let docs = inventory();
    let mut shuffled = docs.clone();
    for doc in &mut shuffled {
        if let Some(map) = doc.schema.as_object_mut() {
            let entries: Vec<_> = std::mem::take(map).into_iter().rev().collect();
            map.extend(entries);
        }
    }
    assert_eq!(first, generate(&shuffled).unwrap());
}

#[test]
fn every_type_has_a_page_a_file_and_a_description() {
    let files = expected();
    for doc in inventory() {
        assert!(files.contains_key(&format!("schema/{}.json", doc.name)));
        let page = &files[&format!("types-{}.md", doc.group)];
        assert!(
            page.contains(&format!("\n## {}\n", doc.name)),
            "{}",
            doc.name
        );
        let description = doc.schema["description"].as_str().unwrap();
        assert!(
            page.contains(description.lines().next().unwrap().trim()),
            "{}: the page does not carry the doc comment",
            doc.name
        );
    }
}

#[test]
fn a_type_without_documentation_cannot_be_generated() {
    #[derive(Serialize, Deserialize, JsonSchema)]
    #[allow(dead_code)]
    struct Bare {
        a: u8,
    }
    assert_eq!(
        generate(&[SchemaDoc::of::<Bare>("fixture")]),
        Err(GenerateError::NoDescription("Bare".to_owned()))
    );
}

#[test]
fn names_that_are_one_file_are_refused() {
    let mut other = SchemaDoc::of::<before::Widget>("fixture");
    other.name = "widget".to_owned();
    assert!(matches!(
        generate(&[SchemaDoc::of::<before::Widget>("fixture"), other]),
        Err(GenerateError::SameFile(..))
    ));
}

/// The names of the public types in a crate's source that have a schema: a
/// derive, a hand-written impl, or one of the crates' macros.
fn with_schema(source: &Path, names: &mut BTreeSet<String>) {
    let derive = Regex::new(
        r"(?s)derive\((?:[^)]|\n)*JsonSchema(?:[^)]|\n)*\)\]\s*(?:#\[[^\n]*\]\s*|///[^\n]*\s*)*pub (?:struct|enum) (\w+)",
    )
    .unwrap();
    let manual = Regex::new(r"impl (?:schemars::)?JsonSchema for (\w+)").unwrap();
    let open = Regex::new(r"(?m)^\s*pub enum (\w+),").unwrap();
    let wire = Regex::new(r"(?m)^\s*string_wire!\(\s*(\w+),").unwrap();
    let ids = Regex::new(r"(?m)^object_id!\(\s*(?:///[^\n]*\s*)*(\w+),").unwrap();
    for entry in fs::read_dir(source).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            with_schema(&path, names);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            for pattern in [&derive, &manual, &open, &wire, &ids] {
                names.extend(pattern.captures_iter(&text).map(|c| c[1].to_owned()));
            }
        }
    }
}

/// Public items that a macro makes and the scan sees by their placeholder.
const NOT_TYPES: &[&str] = &["Known", "KnownKind", "Wire"];

#[test]
fn every_public_type_with_a_schema_is_in_the_inventory() {
    let mut found = BTreeSet::new();
    with_schema(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    with_schema(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../seam-base/src"),
        &mut found,
    );
    let listed: BTreeSet<String> = inventory().into_iter().map(|doc| doc.name).collect();
    // The payload of an unknown value of an open enum is not a type of its
    // own on the wire: it is the string.
    let missing: Vec<&String> = found
        .iter()
        .filter(|name| !listed.contains(*name))
        .filter(|name| !NOT_TYPES.contains(&name.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "add these to the list in crates/seam-proto/src/schema.rs: {missing:?}"
    );
    assert!(found.len() > 40, "the scan found only {found:?}");
    let extra: Vec<&String> = listed
        .iter()
        .filter(|name| !found.contains(*name))
        .collect();
    assert!(
        extra.is_empty(),
        "listed but not found in the source: {extra:?}"
    );
}
