//! `cargo xtask docs`: build the book and check the resulting pages offline.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use html5gum::{DefaultEmitter, Token, Tokenizer};
use percent_encoding::percent_decode_str;

use crate::{system, tools::MDBOOK};

/// The help line shared with the book's command reference.
pub const HELP: &str = include_str!("docs-help.txt");

/// Builds the book with the pinned tool and validates its output.
pub fn run() -> Result<(), String> {
    println!("\n==> cargo xtask docs");
    if MDBOOK.installed_version().as_deref() != Some(MDBOOK.version) {
        return Err(format!(
            "mdBook {} is required. Run `cargo xtask setup`.",
            MDBOOK.version
        ));
    }
    let root = system::root();
    let output = root.join("target/book");
    let status = system::command(MDBOOK.name)
        .args(["build", "--dest-dir"])
        .arg(&output)
        .status()
        .map_err(|error| format!("mdbook build: {error}"))?;
    if !status.success() {
        return Err(format!("mdbook build failed: {status}"));
    }
    check(&root.join("docs"), &output)?;
    println!("Open target/book/html/index.html.");
    Ok(())
}

fn source_pages(source: &Path, directory: &Path, pages: &mut Vec<PathBuf>) -> Result<(), String> {
    let path = source.join(directory);
    let error = |error| format!("{}: {error}", path.display());
    for entry in fs::read_dir(&path).map_err(error)? {
        let entry = entry.map_err(error)?;
        let relative = directory.join(entry.file_name());
        if entry.file_type().map_err(error)?.is_dir() {
            source_pages(source, &relative, pages)?;
        } else if relative != Path::new("SUMMARY.md")
            && relative
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            pages.push(relative);
        }
    }
    Ok(())
}

fn check(source: &Path, output: &Path) -> Result<(), String> {
    let mut chapters = Vec::new();
    source_pages(source, Path::new(""), &mut chapters)?;
    chapters.sort();
    let mut errors = Vec::new();
    let mut pages = BTreeMap::new();
    let html = output.join("html");
    for chapter in chapters {
        // The Markdown renderer only emits chapters that mdBook loaded from
        // SUMMARY.md. The HTML renderer also emits assets and landing pages.
        if !output.join("markdown").join(&chapter).is_file() {
            errors.push(format!(
                "docs/{} is missing from docs/SUMMARY.md",
                chapter.display()
            ));
            continue;
        }
        let rendered = chapter.with_extension("html");
        let content = Page::read(&html.join(&rendered))?;
        pages.insert(rendered, content);
    }
    for (page, content) in &pages {
        for link in &content.links {
            if let Err(error) = check_link(&html, &pages, page, link) {
                errors.push(format!(
                    "docs/{}: {link:?}: {error}",
                    page.with_extension("md").display()
                ));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

#[derive(Default)]
struct Page {
    anchors: BTreeSet<String>,
    links: BTreeSet<String>,
}

impl Page {
    fn read(path: &Path) -> Result<Self, String> {
        let html =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut emitter = DefaultEmitter::default();
        emitter.naively_switch_states(true);
        let mut page = Self::default();
        for token in Tokenizer::new_with_emitter(html.as_str(), emitter) {
            let Ok(Token::StartTag(tag)) = token else {
                continue;
            };
            let attribute = |name: &[u8]| {
                tag.attributes
                    .get(name)
                    .map(|attr| String::from_utf8_lossy(&attr.value).into_owned())
            };
            page.anchors.extend(attribute(b"id"));
            match tag.name.as_slice() {
                b"a" => {
                    page.anchors.extend(attribute(b"name"));
                    page.links.extend(attribute(b"href"));
                }
                b"area" => page.links.extend(attribute(b"href")),
                b"img" => page.links.extend(attribute(b"src")),
                _ => {}
            }
        }
        Ok(page)
    }
}

fn check_link(
    html: &Path,
    pages: &BTreeMap<PathBuf, Page>,
    page: &Path,
    link: &str,
) -> Result<(), String> {
    let link = link.trim();
    if link.starts_with("//") || has_scheme(link) {
        return Ok(());
    }
    let (url_path, fragment) = link.split_once('#').unwrap_or((link, ""));
    let url_path = url_path.split('?').next().unwrap_or_default();
    let url_path = percent_decode_str(url_path)
        .decode_utf8()
        .map_err(|error| format!("invalid link path: {error}"))?;
    let mut target = if url_path.is_empty() {
        page.to_owned()
    } else {
        resolve(page, &url_path)?
    };
    if html.join(&target).is_dir() {
        target.push("index.html");
    } else if url_path.ends_with('/') {
        return Err(format!("missing directory {}", target.display()));
    }
    if !html.join(&target).is_file() {
        return Err(format!("missing target {}", target.display()));
    }
    if !fragment.is_empty()
        && !fragment.eq_ignore_ascii_case("top")
        && target.extension().is_some_and(|ext| ext == "html")
    {
        let fragment = percent_decode_str(fragment)
            .decode_utf8()
            .map_err(|error| format!("invalid link fragment: {error}"))?;
        let present = match pages.get(&target) {
            Some(page) => page.anchors.contains(fragment.as_ref()),
            None => Page::read(&html.join(&target))?
                .anchors
                .contains(fragment.as_ref()),
        };
        if !present {
            return Err(format!(
                "missing anchor #{fragment} in {}",
                target.display()
            ));
        }
    }
    Ok(())
}

fn resolve(page: &Path, url_path: &str) -> Result<PathBuf, String> {
    let mut target = if url_path.starts_with('/') {
        PathBuf::new()
    } else {
        page.parent().unwrap_or_else(|| Path::new("")).to_owned()
    };
    for component in Path::new(url_path.trim_start_matches('/')).components() {
        match component {
            Component::Normal(part) => target.push(part),
            Component::CurDir => {}
            Component::ParentDir if target.pop() => {}
            _ => return Err("link leaves the book".into()),
        }
    }
    Ok(target)
}

fn has_scheme(link: &str) -> bool {
    link.split_once(':').is_some_and(|(scheme, _)| {
        let mut bytes = scheme.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(root: &Path, html: &str) -> Result<(), String> {
        let source = root.join("docs");
        let output = root.join("book");
        fs::create_dir_all(output.join("html/chapter")).unwrap();
        fs::create_dir_all(output.join("markdown/chapter")).unwrap();
        fs::create_dir_all(source.join("chapter")).unwrap();
        fs::write(source.join("SUMMARY.md"), "").unwrap();
        for name in ["index.md", "chapter/index.md"] {
            fs::write(source.join(name), "").unwrap();
            fs::write(output.join("markdown").join(name), "").unwrap();
        }
        fs::write(output.join("html/index.html"), html).unwrap();
        fs::write(
            output.join("html/chapter/index.html"),
            "<h2 id='café'>Café</h2>",
        )
        .unwrap();
        check(&source, &output)
    }

    #[test]
    fn checks_rendered_links_without_a_network() {
        let root = tempfile::tempdir().unwrap();
        let html = r##"<h1 id="start">Start</h1>
<a href="#start">Contents</a>
<a href="/chapter/?one&amp;two#caf%C3%A9">Café</a>
<a href="https://example.invalid/">External</a>
<!-- <a href="comment.html">Comment</a> -->"##;
        assert_eq!(fixture(root.path(), html), Ok(()));
    }

    #[test]
    fn rejects_missing_internal_targets_and_anchors() {
        let root = tempfile::tempdir().unwrap();
        let html = r##"<a href="lost.html">Lost page</a>
<a href="chapter/index.html#lost">Lost heading</a>"##;
        let error = fixture(root.path(), html).unwrap_err();
        assert!(error.contains("docs/index.md: \"lost.html\": missing target lost.html"));
        assert!(error.contains("missing anchor #lost"));
    }

    #[test]
    fn rejects_an_unlinked_page_missing_from_the_table_of_contents() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "<h1>Start</h1>").unwrap();
        fs::write(root.path().join("docs/chapter/unlisted.md"), "# Unlisted").unwrap();
        let error = check(&root.path().join("docs"), &root.path().join("book")).unwrap_err();
        let chapter = Path::new("chapter").join("unlisted.md");
        assert_eq!(
            error,
            format!("docs/{} is missing from docs/SUMMARY.md", chapter.display())
        );
    }
}
