//! `cargo xtask schema`: write the JSON Schema files and the reference pages of
//! the protocol types, or (`--check`) fail when the committed ones are stale.
//!
//! What is generated, and from what, is `seam_proto::reference` and
//! `seam_proto::schema`. This module only reads and writes the files. The same
//! comparison also runs as a test of `seam-proto` (`tests/generated.rs`), which
//! the Windows and musl jobs run, since they do not run xtask.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::system;

/// The generated files as they are on disk below `dir`, by path below it.
fn read_committed(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut found = BTreeMap::new();
    collect(dir, "", &mut found)?;
    Ok(found)
}

fn collect(dir: &Path, prefix: &str, found: &mut BTreeMap<String, String>) -> Result<(), String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}{name}");
        let kind = entry
            .file_type()
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        if kind.is_dir() {
            collect(&entry.path(), &format!("{path}/"), found)?;
        } else if seam_proto::reference::is_generated(&path) {
            let text = fs::read_to_string(entry.path())
                .map_err(|error| format!("{}: {error}", entry.path().display()))?;
            found.insert(path, text);
        }
    }
    Ok(())
}

/// The lines that say which generated files below `dir` do not match
/// `expected`; empty when they all do.
fn stale(dir: &Path, expected: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let committed = read_committed(dir)?;
    Ok(seam_proto::reference::stale(expected, &committed)
        .iter()
        .map(seam_proto::reference::Stale::describe)
        .collect())
}

/// Makes the generated files below `dir` exactly `expected`: writes what
/// differs and removes what is no longer generated.
fn write(dir: &Path, expected: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let committed = read_committed(dir)?;
    let mut changed = Vec::new();
    for (path, text) in expected {
        let same = committed
            .get(path)
            .is_some_and(|have| have.replace("\r\n", "\n") == *text);
        if !same {
            let file = dir.join(path);
            if let Some(parent) = file.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("{}: {error}", parent.display()))?;
            }
            fs::write(&file, text).map_err(|error| format!("{}: {error}", file.display()))?;
            changed.push(path.clone());
        }
    }
    for path in committed
        .keys()
        .filter(|path| !expected.contains_key(*path))
    {
        let file = dir.join(path);
        fs::remove_file(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        changed.push(path.clone());
    }
    Ok(changed)
}

fn expected() -> Result<BTreeMap<String, String>, String> {
    seam_proto::reference::generate(&seam_proto::schema::inventory())
        .map_err(|error| format!("cannot generate the protocol reference: {error}"))
}

/// `cargo xtask schema`.
pub fn run() -> Result<(), String> {
    println!("\n==> cargo xtask schema");
    let dir = system::root().join(seam_proto::reference::ROOT);
    let changed = write(&dir, &expected()?)?;
    for path in &changed {
        println!("wrote {}/{path}", seam_proto::reference::ROOT);
    }
    println!("{} generated file(s) changed.", changed.len());
    Ok(())
}

/// `cargo xtask schema --check`, also a step of `cargo xtask check`.
pub fn check() -> Result<(), String> {
    println!("\n==> cargo xtask schema --check");
    let dir = system::root().join(seam_proto::reference::ROOT);
    let lines = stale(&dir, &expected()?)?;
    if lines.is_empty() {
        println!("The generated protocol reference is up to date.");
        Ok(())
    } else {
        Err(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::{fs, stale, write};
    use seam_proto::reference::{SchemaDoc, generate};

    /// A documented type, as the generator would see it.
    fn doc(name: &str, description: &str, properties: &[&str]) -> SchemaDoc {
        let properties: serde_json::Map<String, serde_json::Value> = properties
            .iter()
            .map(|p| {
                (
                    (*p).to_owned(),
                    serde_json::json!({"type": "string", "description": "A field."}),
                )
            })
            .collect();
        SchemaDoc {
            name: name.to_owned(),
            group: "fixture".to_owned(),
            schema: serde_json::json!({
                "type": "object",
                "description": description,
                "properties": properties,
                "required": [],
            }),
        }
    }

    #[test]
    fn written_files_are_not_stale_and_a_changed_type_is() {
        let dir = tempfile::tempdir().unwrap();
        let before = generate(&[doc("Widget", "A widget.", &["size"])]).unwrap();
        assert_eq!(stale(dir.path(), &before).unwrap().len(), 2, "all missing");
        let written = write(dir.path(), &before).unwrap();
        assert_eq!(written, ["schema/Widget.json", "types-fixture.md"]);
        assert!(stale(dir.path(), &before).unwrap().is_empty());
        assert!(
            write(dir.path(), &before).unwrap().is_empty(),
            "nothing to do twice"
        );

        // The type gains a field and the files are not regenerated.
        let after = generate(&[doc("Widget", "A widget.", &["size", "colour"])]).unwrap();
        let lines = stale(dir.path(), &after).unwrap();
        assert_eq!(
            lines,
            [
                "docs/src/reference/protocol/schema/Widget.json is stale; \
                 run `cargo xtask schema` and commit the result",
                "docs/src/reference/protocol/types-fixture.md is stale; \
                 run `cargo xtask schema` and commit the result",
            ]
        );

        // A changed doc comment is stale too, and generating again repairs it.
        let words = generate(&[doc("Widget", "A better widget.", &["size"])]).unwrap();
        assert_eq!(stale(dir.path(), &words).unwrap().len(), 2);
        write(dir.path(), &words).unwrap();
        assert!(stale(dir.path(), &words).unwrap().is_empty());
    }

    #[test]
    fn a_removed_type_leaves_a_file_that_is_named_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let both = generate(&[
            doc("Widget", "A widget.", &["size"]),
            doc("Gadget", "A gadget.", &["size"]),
        ])
        .unwrap();
        write(dir.path(), &both).unwrap();
        let one = generate(&[doc("Widget", "A widget.", &["size"])]).unwrap();
        let lines = stale(dir.path(), &one).unwrap();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("schema/Gadget.json is no longer generated")),
            "{lines:?}"
        );
        write(dir.path(), &one).unwrap();
        assert!(!dir.path().join("schema/Gadget.json").exists());
        assert!(stale(dir.path(), &one).unwrap().is_empty());
    }

    #[test]
    fn other_files_in_the_folder_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("index.md"), "by hand\n").unwrap();
        let files = generate(&[doc("Widget", "A widget.", &["size"])]).unwrap();
        write(dir.path(), &files).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("index.md")).unwrap(),
            "by hand\n"
        );
        assert!(stale(dir.path(), &files).unwrap().is_empty());
    }

    #[test]
    fn crlf_in_a_checkout_is_not_stale() {
        let dir = tempfile::tempdir().unwrap();
        let files = generate(&[doc("Widget", "A widget.", &["size"])]).unwrap();
        write(dir.path(), &files).unwrap();
        for path in files.keys() {
            let file = dir.path().join(path);
            let text = fs::read_to_string(&file).unwrap().replace('\n', "\r\n");
            fs::write(file, text).unwrap();
        }
        assert!(stale(dir.path(), &files).unwrap().is_empty());
    }
}
