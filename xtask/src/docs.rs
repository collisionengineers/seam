//! `cargo xtask docs`: build the book and check the resulting pages offline.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use html5gum::{DefaultEmitter, Token, Tokenizer};
use percent_encoding::percent_decode_str;

use crate::{system, tools::MDBOOK};

/// The help line shared with the book's command reference.
pub const HELP: &str = include_str!("../../docs/reference/cli/docs-help.txt");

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
    let mut chapters = Vec::new();
    source_pages(&root.join("docs"), Path::new(""), &mut chapters)?;
    for chapter in chapters {
        check_includes(
            &root.join("docs"),
            &root.join("docs").join(chapter),
            &mut Vec::new(),
        )?;
    }
    let output = root.join("target/book");
    let result = system::command(MDBOOK.name)
        .args(["build", "--dest-dir"])
        .arg(&output)
        .output()
        .map_err(|error| format!("mdbook build: {error}"))?;
    let stderr = String::from_utf8_lossy(&result.stderr);
    print!("{}", String::from_utf8_lossy(&result.stdout));
    eprint!("{stderr}");
    if !result.status.success() || stderr.lines().any(|line| line.contains("ERROR")) {
        return Err(format!("mdbook build failed: {}\n{stderr}", result.status));
    }
    check(&root.join("docs"), &output)?;
    println!("Open target/book/html/index.html.");
    Ok(())
}

fn check_includes(root: &Path, path: &Path, stack: &mut Vec<PathBuf>) -> Result<(), String> {
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let file = path
        .canonicalize()
        .map_err(|error| format!("{}:1: {error}", path.display()))?;
    if !file.starts_with(&root) || !file.is_file() {
        return Err(format!(
            "{}:1: include leaves the book or is not a file",
            path.display()
        ));
    }
    if stack.contains(&file) || stack.len() > 10 {
        return Err(format!(
            "{}:1: cyclic or too deeply nested include",
            path.display()
        ));
    }
    let text =
        fs::read_to_string(&file).map_err(|error| format!("{}:1: {error}", file.display()))?;
    stack.push(file.clone());
    let mut offset = 0;
    while let Some(start) = text[offset..].find("{{") {
        let start = offset + start;
        if start > 0 && text.as_bytes()[start - 1] == b'\\' && text[start..].starts_with("{{#") {
            offset = start + 2;
            continue;
        }
        let directive = text[start + 2..].trim_start();
        let Some(directive) = directive.strip_prefix('#') else {
            offset = start + 2;
            continue;
        };
        let Some(end) = directive.find("}}") else {
            break;
        };
        let line = text[..start].bytes().filter(|byte| *byte == b'\n').count() + 1;
        let mut words = directive[..end].split_whitespace();
        if matches!(
            words.next(),
            Some("include" | "rustdoc_include" | "playground" | "playpen")
        ) {
            let argument = words
                .next()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default();
            let target = file.parent().unwrap_or(&root).join(argument);
            let canonical = target.canonicalize();
            if argument.is_empty()
                || !canonical
                    .as_ref()
                    .is_ok_and(|path| path.starts_with(&root) && path.is_file())
            {
                return Err(format!(
                    "{}:{}: include {argument:?} is not a file inside the book",
                    file.display(),
                    line
                ));
            }
            if let Err(error) = check_includes(&root, &target, stack) {
                return Err(format!("{}:{line}: {error}", file.display()));
            }
        }
        offset = text.len() - directive.len() + end + 2;
    }
    stack.pop();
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
    check_toc(&html.join("toc.html"))?;
    for chapter in chapters {
        check_includes(source, &source.join(&chapter), &mut Vec::new())?;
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
        for (link, image, line) in &content.links {
            if let Err(error) = check_link(&html, &pages, page, link, *image) {
                errors.push(format!(
                    "docs/{}: {link:?}: {error} ({}:{line})",
                    page.with_extension("md").display(),
                    html.join(page).display()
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

fn check_toc(path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    let mut targets = BTreeSet::new();
    for token in Tokenizer::new_with_emitter(text.as_str(), emitter) {
        let Ok(Token::StartTag(tag)) = token else {
            continue;
        };
        if tag.name.as_slice() != b"a" {
            continue;
        }
        let Some(href) = tag.attributes.get(b"href".as_slice()) else {
            continue;
        };
        let href = String::from_utf8_lossy(&href.value);
        if has_scheme(&href) || href.starts_with('#') {
            continue;
        }
        let path_target = href.split('#').next().unwrap_or_default();
        let decoded = percent_decode_str(path_target)
            .decode_utf8()
            .map_err(|error| error.to_string())?;
        let target = resolve(Path::new("toc.html"), &decoded)?;
        if !targets.insert(target) {
            let line = text[..tag.span.start]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count()
                + 1;
            return Err(format!(
                "{}:{line}: duplicate chapter target {href:?}",
                path.display()
            ));
        }
    }
    Ok(())
}

#[derive(Default)]
struct Page {
    anchors: BTreeSet<String>,
    links: BTreeSet<(String, bool, usize)>,
}

impl Page {
    fn read(path: &Path) -> Result<Self, String> {
        let html =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut emitter = DefaultEmitter::<usize>::new_with_span();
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
            let line = html[..tag.span.start]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count()
                + 1;
            page.anchors.extend(attribute(b"id"));
            match tag.name.as_slice() {
                b"a" => {
                    page.anchors.extend(attribute(b"name"));
                    page.links
                        .extend(attribute(b"href").map(|link| (link, false, line)));
                }
                b"area" => page
                    .links
                    .extend(attribute(b"href").map(|link| (link, false, line))),
                b"img" => {
                    page.links
                        .insert((attribute(b"src").unwrap_or_default(), true, line));
                }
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
    image: bool,
) -> Result<(), String> {
    let link = link.trim();
    if link.starts_with("//") && !link.starts_with("///")
        || has_scheme(link) && !link.to_ascii_lowercase().starts_with("file:")
    {
        return Ok(());
    }
    if has_scheme(link) || link.starts_with('/') || link.contains('\\') {
        return Err("local or absolute URL is not supported".into());
    }
    let (url_path, fragment) = link.split_once('#').unwrap_or((link, ""));
    let url_path = url_path.split('?').next().unwrap_or_default();
    if url_path.is_empty() && (image || fragment.is_empty()) {
        return Err("empty target".into());
    }
    if url_path.ends_with('/') || url_path.ends_with("/.") || url_path.ends_with("/..") {
        return Err("target must name a file".into());
    }
    let mut decoded = Vec::new();
    for segment in url_path.split('/') {
        let value = percent_decode_str(segment)
            .decode_utf8()
            .map_err(|error| format!("invalid link path: {error}"))?;
        if value.contains(['/', '\\'])
            || value == "." && segment != "."
            || value == ".." && segment != ".."
        {
            return Err("encoded path separator or dot segment".into());
        }
        decoded.push(value.into_owned());
    }
    let url_path = decoded.join("/");
    let target = if url_path.is_empty() {
        page.to_owned()
    } else {
        resolve(page, &url_path)?
    };
    if !html.join(&target).is_file() {
        return Err(format!("missing target {}", target.display()));
    }
    let root = html.canonicalize().map_err(|error| error.to_string())?;
    let actual = html
        .join(&target)
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if !actual.starts_with(root) {
        return Err("link leaves the book".into());
    }
    if !fragment.is_empty()
        && !fragment.eq_ignore_ascii_case("top")
        && target.extension().is_some_and(|ext| ext == "html")
    {
        let decoded = percent_decode_str(fragment)
            .decode_utf8()
            .map_err(|error| format!("invalid link fragment: {error}"))?;
        let present = match pages.get(&target) {
            Some(page) => {
                page.anchors.contains(fragment) || page.anchors.contains(decoded.as_ref())
            }
            None => Page::read(&html.join(&target))?
                .anchors
                .iter()
                .any(|anchor| anchor == fragment || anchor == decoded.as_ref()),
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
            output.join("html/toc.html"),
            "<a href='index.html'>Start</a>",
        )
        .unwrap();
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
<a href="chapter/index.html?one&amp;two#caf%C3%A9">Café</a>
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
    fn rejects_broken_url_forms() {
        for html in [
            r#"<a href="">empty</a>"#,
            r#"<a href="?query">query</a>"#,
            r#"<img src="">"#,
            r##"<img src="#start">"##,
            r#"<img src="chapter/">"#,
            r#"<a href="/chapter/index.html">root</a>"#,
            r#"<a href="chapter">directory</a>"#,
            r#"<a href="chapter/">directory</a>"#,
            r#"<a href="chapter%2Findex.html">separator</a>"#,
            r#"<a href="chapter/index.html/.">dot</a>"#,
            r#"<a href="file:///etc/passwd">file</a>"#,
            r#"<a href="///etc/passwd">root</a>"#,
        ] {
            let root = tempfile::tempdir().unwrap();
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
    }

    #[test]
    fn accepts_raw_percent_encoded_anchor() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            fixture(
                root.path(),
                r##"<h2 id="a%20b"></h2><a href="#a%20b">ok</a>"##
            ),
            Ok(())
        );
    }

    #[test]
    fn rejects_duplicate_toc_targets() {
        for second in ["index.html", "./index.html"] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), "<h1>Start</h1>").unwrap();
            fs::write(
                root.path().join("book/html/toc.html"),
                format!("<a href='index.html'>one</a><a href='{second}'>two</a>"),
            )
            .unwrap();
            assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
        }
    }

    #[test]
    fn rejects_missing_include_with_location() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "<h1>Start</h1>").unwrap();
        fs::write(
            root.path().join("docs/index.md"),
            "# Start\n{{#include missing.txt}}\n",
        )
        .unwrap();
        let error = check(&root.path().join("docs"), &root.path().join("book")).unwrap_err();
        assert!(error.contains("index.md:2"), "{error}");
    }

    #[test]
    fn rejects_multiline_and_spaced_includes() {
        for directive in [
            "{{ #include missing.txt}}",
            "{{#rustdoc_include\nmissing.rs}}",
            "{{#playground\nmissing.rs}}",
        ] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), "").unwrap();
            fs::write(
                root.path().join("docs/index.md"),
                format!("# Start\n{directive}\n"),
            )
            .unwrap();
            let error = check(&root.path().join("docs"), &root.path().join("book")).unwrap_err();
            assert!(error.contains("index.md:2"), "{error}");
        }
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
