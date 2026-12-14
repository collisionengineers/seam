//! `cargo xtask docs`: build the book and check the resulting pages offline.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use html5gum::{DefaultEmitter, Token, Tokenizer};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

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
    check_book_config(&root)?;
    let mut all_pages = Vec::new();
    source_pages(&root.join("docs"), Path::new(""), &mut all_pages)?;
    if let Some(page) = all_pages.iter().find(|page| !page.starts_with("src")) {
        return Err(format!(
            "docs/{}: chapter is outside docs/src",
            page.display()
        ));
    }
    let mut chapters = Vec::new();
    source_pages(&root.join("docs/src"), Path::new(""), &mut chapters)?;
    check_summary(&root.join("docs/src"), &chapters)?;
    check_includes(&root, &root.join("docs/src/SUMMARY.md"), &mut Vec::new())?;
    for chapter in &chapters {
        check_includes(&root, &root.join("docs/src").join(chapter), &mut Vec::new())?;
    }
    let output = root.join("target/book");
    let mut command = system::command(MDBOOK.name);
    for (name, _) in std::env::vars_os() {
        if name
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("MDBOOK_")
        {
            command.env_remove(name);
        }
    }
    let result = command
        .env("MDBOOK_BOOK__SRC", "docs/src")
        .args(["build", "--dest-dir"])
        .arg(&output)
        .output()
        .map_err(|error| format!("mdbook build: {error}"))?;
    let stderr = String::from_utf8_lossy(&result.stderr);
    print!("{}", String::from_utf8_lossy(&result.stdout));
    eprint!("{stderr}");
    if mdbook_failed(result.status.success(), &stderr) {
        return Err(format!("mdbook build failed: {}\n{stderr}", result.status));
    }
    check(&root.join("docs/src"), &output)?;
    check_provenance(&root, &output, &chapters)?;
    println!("Open target/book/html/index.html.");
    Ok(())
}

fn check_provenance(root: &Path, output: &Path, chapters: &[PathBuf]) -> Result<(), String> {
    for entry in fs::read_dir(output).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir()
            || !matches!(entry.file_name().to_str(), Some("html" | "markdown"))
        {
            return Err(format!(
                "{}: unexpected book output",
                entry.path().display()
            ));
        }
    }
    let empty = tempfile::tempdir().map_err(|e| e.to_string())?;
    fs::create_dir_all(empty.path().join("docs/src")).map_err(|e| e.to_string())?;
    fs::copy(root.join("book.toml"), empty.path().join("book.toml")).map_err(|e| e.to_string())?;
    fs::write(empty.path().join("docs/src/SUMMARY.md"), "# Summary\n")
        .map_err(|e| e.to_string())?;
    let mut command = system::command(MDBOOK.name);
    command.current_dir(empty.path());
    for (name, _) in std::env::vars_os() {
        if name
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("MDBOOK_")
        {
            command.env_remove(name);
        }
    }
    let result = command
        .env("MDBOOK_BOOK__SRC", "docs/src")
        .args(["build", "--dest-dir"])
        .arg(empty.path().join("out"))
        .output()
        .map_err(|e| e.to_string())?;
    if mdbook_failed(
        result.status.success(),
        &String::from_utf8_lossy(&result.stderr),
    ) {
        return Err(format!(
            "empty mdbook build failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let html = output.join("html");
    let baseline = empty.path().join("out/html");
    let template = fs::read_to_string(baseline.join("print.html")).map_err(|e| e.to_string())?;
    fn markdown_pages(
        root: &Path,
        dir: &Path,
        source: &Path,
        chapters: &[PathBuf],
    ) -> Result<(), String> {
        for entry in fs::read_dir(root.join(dir)).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = dir.join(entry.file_name());
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                markdown_pages(root, &path, source, chapters)?;
                continue;
            }
            let image = path.extension().is_some_and(|ext| {
                matches!(ext.to_str(), Some("png" | "jpg" | "jpeg" | "gif" | "webp"))
            }) && source.join(&path).is_file()
                && fs::read(source.join(&path))
                    .ok()
                    .zip(fs::read(root.join(&path)).ok())
                    .is_some_and(|(a, b)| a == b);
            if !kind.is_file() || !(chapters.contains(&path) || image) {
                return Err(format!(
                    "{}: unchecked emitted chapter",
                    root.join(path).display()
                ));
            }
        }
        Ok(())
    }
    markdown_pages(
        &output.join("markdown"),
        Path::new(""),
        &root.join("docs/src"),
        chapters,
    )?;
    fn walk(
        dir: &Path,
        rel: &Path,
        html: &Path,
        baseline: &Path,
        source: &Path,
        chapters: &[PathBuf],
        template: &str,
    ) -> Result<(), String> {
        for entry in fs::read_dir(dir.join(rel)).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = rel.join(entry.file_name());
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                walk(dir, &path, html, baseline, source, chapters, template)?;
                continue;
            }
            if !kind.is_file() {
                return Err(format!("{}: non-file output", dir.join(&path).display()));
            }
            let page = ["index.html", "print.html", "toc.html"]
                .iter()
                .any(|p| path == Path::new(p))
                || chapters.iter().any(|p| p.with_extension("html") == path);
            if page {
                if path != Path::new("toc.html") {
                    let page = fs::read_to_string(html.join(&path)).map_err(|e| e.to_string())?;
                    check_rendered_content(&page, template)
                        .map_err(|e| format!("{}: {e}", html.join(&path).display()))?;
                }
                continue;
            }
            let image = path.extension().is_some_and(|ext| {
                matches!(ext.to_str(), Some("png" | "jpg" | "jpeg" | "gif" | "webp"))
            }) && source.join(&path).is_file()
                && fs::read(source.join(&path)).ok() == fs::read(html.join(&path)).ok();
            if image {
                continue;
            }
            // A generated JSON Schema is copied as it is.
            if generated_schema(&path)
                && source.join(&path).is_file()
                && fs::read(source.join(&path)).ok() == fs::read(html.join(&path)).ok()
            {
                continue;
            }
            let name = path.to_str().unwrap_or("");
            let toc = name
                .strip_prefix("toc-")
                .and_then(|s| s.strip_suffix(".js"))
                .is_some_and(|hash| {
                    hash.len() == 8
                        && hash
                            .bytes()
                            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                });
            if toc {
                continue;
            }
            if fs::read(baseline.join(&path))
                .ok()
                .zip(fs::read(html.join(&path)).ok())
                .is_some_and(|(a, b)| a == b)
            {
                continue;
            }
            return Err(format!(
                "{}: output is not a checked page, image, or mdBook file",
                html.join(path).display()
            ));
        }
        Ok(())
    }
    walk(
        &html,
        Path::new(""),
        &html,
        &baseline,
        &root.join("docs/src"),
        chapters,
        &template,
    )?;
    Ok(())
}

const CONTENT_ATTRIBUTES: &[&[u8]] = &[
    b"id",
    b"class",
    b"title",
    b"href",
    b"src",
    b"alt",
    b"start",
    b"type",
    b"disabled",
    b"checked",
    b"style",
];
const PRINT_DIVIDER: &str = "<div style=\"break-before: page; page-break-before: always;\"></div>";

// Raw HTML authors may write, and additional markup emitted by mdBook for the
// permitted Markdown dialect. The special image and hidden-line wrappers have
// exact attributes checked below.
const AUTHOR_HTML_ELEMENTS: &[&[u8]] = &[
    b"a", b"img", b"br", b"em", b"strong", b"code", b"kbd", b"sub", b"sup",
];
const MDBOOK_MARKDOWN_ELEMENTS: &[&[u8]] = &[
    b"hr",
    b"p",
    b"h1",
    b"h2",
    b"h3",
    b"h4",
    b"h5",
    b"h6",
    b"pre",
    b"blockquote",
    b"ul",
    b"ol",
    b"li",
    b"table",
    b"thead",
    b"tbody",
    b"tr",
    b"th",
    b"td",
    b"div",
    b"del",
    b"input",
    b"label",
    b"span",
];

fn check_rendered_content(page: &str, template: &str) -> Result<(), String> {
    const OPEN: &str = "<div id=\"mdbook-content\" class=\"content\">\n                    <main>";
    const CLOSE: &str = "</main>\n\n                    <nav class=\"nav-wrapper\"";
    for text in [template, page] {
        if text.matches(OPEN).count() != 1 || text.matches(CLOSE).count() != 1 {
            return Err("unexpected content boundaries".into());
        }
    }
    let start = page.find(OPEN).ok_or("missing content start")? + OPEN.len();
    let end = page.find(CLOSE).ok_or("missing content end")?;
    let content = page.get(start..end).ok_or("invalid content boundaries")?;
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    let mut stack = Vec::<Vec<u8>>::new();
    for token in Tokenizer::new_with_emitter(content, emitter) {
        match token.map_err(|error| format!("HTML token: {error:?}"))? {
            Token::String(_) => {}
            Token::Comment(comment)
                if content
                    .get(comment.span.start..comment.span.end)
                    .is_some_and(|text| text.starts_with("<!--") && text.ends_with("-->")) => {}
            Token::StartTag(tag) => {
                let name = tag.name.as_slice();
                if matches!(name, b"dl" | b"dt" | b"dd") {
                    return Err("definition lists are not allowed".into());
                }
                if name == b"blockquote"
                    && tag.attributes.get(b"class".as_slice()).is_some_and(|v| {
                        v.value
                            .split(|b| *b == b' ')
                            .any(|class| class == b"blockquote-tag")
                    })
                {
                    return Err("admonitions are not allowed".into());
                }
                if !AUTHOR_HTML_ELEMENTS.contains(&name)
                    && !MDBOOK_MARKDOWN_ELEMENTS.contains(&name)
                {
                    return Err(format!(
                        "content element {:?} is not allowed",
                        String::from_utf8_lossy(name)
                    ));
                }
                if name == b"li"
                    && !stack
                        .last()
                        .is_some_and(|parent| matches!(parent.as_slice(), b"ul" | b"ol"))
                {
                    return Err("list item must be directly inside a list".into());
                }
                let raw_tag = content.get(tag.span.start..tag.span.end).unwrap_or("");
                if name == b"label" && raw_tag != "<label class=\"checkbox-label\">" {
                    return Err("invalid image label".into());
                }
                if name == b"span" {
                    let image = raw_tag == "<span class=\"img-wrapper\">"
                        && stack.last().is_some_and(|parent| parent == b"label");
                    let hidden = raw_tag == "<span class=\"boring\">"
                        && stack.last().is_some_and(|parent| parent == b"code");
                    if !image && !hidden {
                        return Err("invalid mdBook span".into());
                    }
                }
                for (key, value) in &tag.attributes {
                    let attr = key.as_slice();
                    let permitted = CONTENT_ATTRIBUTES.contains(&attr)
                        && match attr {
                            b"id" | b"class" | b"title" => true,
                            b"href" => name == b"a",
                            b"src" | b"alt" => name == b"img",
                            b"start" => name == b"ol",
                            b"type" | b"disabled" | b"checked" => name == b"input",
                            b"style" if name == b"div" => {
                                tag.attributes.len() == 1
                                    && content[tag.span.start..].starts_with(PRINT_DIVIDER)
                            }
                            b"style" if matches!(name, b"th" | b"td") => [
                                "style=\"text-align: left\"",
                                "style=\"text-align: center\"",
                                "style=\"text-align: right\"",
                            ]
                            .contains(&content.get(value.span.start..value.span.end).unwrap_or("")),
                            _ => false,
                        };
                    if !permitted {
                        return Err(format!(
                            "content attribute {:?} is not allowed",
                            String::from_utf8_lossy(attr)
                        ));
                    }
                }
                let image_checkbox = raw_tag == "<input class=\"checkbox-img\" type=\"checkbox\">"
                    && stack.last().is_some_and(|parent| parent == b"label");
                if name == b"input"
                    && !image_checkbox
                    && !(tag
                        .attributes
                        .get(b"type".as_slice())
                        .is_some_and(|v| v.value.as_slice() == b"checkbox")
                        && tag.attributes.contains_key(b"disabled".as_slice()))
                {
                    return Err("only disabled task checkboxes are allowed".into());
                }
                if !matches!(name, b"img" | b"br" | b"hr" | b"input") {
                    if tag.self_closing {
                        return Err("self-closing content element".into());
                    }
                    stack.push(tag.name.to_vec());
                }
            }
            Token::EndTag(tag) => {
                if stack.pop().as_deref() != Some(tag.name.as_slice()) {
                    return Err("unbalanced content element".into());
                }
            }
            _ => return Err("unexpected HTML token in content".into()),
        }
    }
    if !stack.is_empty() {
        return Err("unclosed content element".into());
    }
    Ok(())
}

fn check_book_config(root: &Path) -> Result<(), String> {
    let theme = root.join("theme");
    if fs::symlink_metadata(&theme).is_ok() {
        return Err(format!(
            "{}: custom themes are not allowed",
            theme.display()
        ));
    }
    let path = root.join("book.toml");
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut table = "";
    let mut seen = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            table = &line[1..line.len() - 1];
            if ![
                "book",
                "build",
                "output.html",
                "output.html.search",
                "output.html.playground",
                "output.markdown",
            ]
            .contains(&table)
            {
                return Err(format!(
                    "{}:{}: unsupported table {table:?}",
                    path.display(),
                    index + 1
                ));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "{}:{}: invalid book setting",
                path.display(),
                index + 1
            ));
        };
        let key = key.trim();
        let value = value.trim();
        let expected = match (table, key) {
            ("book", "title") => "Seam",
            ("book", "language") => "en",
            ("book", "src") => "docs/src",
            ("build", "build-dir") => "target/book",
            ("build", "create-missing")
            | ("output.html.search", "enable")
            | ("output.html.playground", "runnable") => "false",
            ("build", "use-default-preprocessors") => "true",
            ("output.html", "input-404") => "",
            _ => {
                return Err(format!(
                    "{}:{}: unsupported book setting {table}.{key}",
                    path.display(),
                    index + 1
                ));
            }
        };
        let string = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')));
        if string.unwrap_or(value) != expected || !seen.insert((table.to_owned(), key.to_owned())) {
            return Err(format!(
                "{}:{}: invalid or repeated book setting {table}.{key}",
                path.display(),
                index + 1
            ));
        }
    }
    for required in [
        ("book", "src"),
        ("build", "create-missing"),
        ("build", "use-default-preprocessors"),
        ("output.html", "input-404"),
        ("output.html.search", "enable"),
        ("output.html.playground", "runnable"),
    ] {
        if !seen.contains(&(required.0.to_owned(), required.1.to_owned())) {
            return Err(format!(
                "{}: missing book setting {}.{}",
                path.display(),
                required.0,
                required.1
            ));
        }
    }
    Ok(())
}

fn check_summary(source: &Path, chapters: &[PathBuf]) -> Result<(), String> {
    let summary = source.join("SUMMARY.md");
    let text =
        fs::read_to_string(&summary).map_err(|error| format!("{}: {error}", summary.display()))?;
    let root = source
        .canonicalize()
        .map_err(|error| format!("{}: {error}", source.display()))?;
    let known: BTreeSet<_> = chapters
        .iter()
        .filter_map(|path| source.join(path).canonicalize().ok())
        .collect();
    let mut heading = false;
    let mut title = false;
    for (event, range) in Parser::new(&text).into_offset_iter() {
        match event {
            Event::Start(Tag::Image { .. }) => {
                return Err(format!(
                    "{}: images in chapter titles are not allowed",
                    summary.display()
                ));
            }
            Event::Html(_) | Event::InlineHtml(_) if title || heading => {
                return Err(format!(
                    "{}: HTML in chapter titles is not allowed",
                    summary.display()
                ));
            }
            Event::Text(ref value)
                if (title || heading) && (value.contains('<') || value.contains('>')) =>
            {
                return Err(format!(
                    "{}: markup in chapter titles is not allowed",
                    summary.display()
                ));
            }
            Event::Start(_) | Event::Code(_) if title => {
                return Err(format!(
                    "{}: chapter titles must be plain text",
                    summary.display()
                ));
            }
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) => heading = true,
            Event::End(pulldown_cmark::TagEnd::Heading(HeadingLevel::H1)) => heading = false,
            Event::Start(Tag::Link { dest_url, .. }) if !heading => {
                title = true;
                if dest_url.is_empty() {
                    continue;
                }
                let target = source.join(dest_url.as_ref());
                let valid = target.extension().is_some_and(|ext| ext == "md")
                    && target
                        .canonicalize()
                        .is_ok_and(|path| path.starts_with(&root) && known.contains(&path));
                if !valid {
                    let line = text[..range.start]
                        .bytes()
                        .filter(|byte| *byte == b'\n')
                        .count()
                        + 1;
                    return Err(format!(
                        "{}:{line}: chapter {:?} is not a checked Markdown file",
                        summary.display(),
                        dest_url.as_ref()
                    ));
                }
            }
            Event::End(pulldown_cmark::TagEnd::Link) => title = false,
            _ => {}
        }
    }
    Ok(())
}

fn mdbook_failed(success: bool, stderr: &str) -> bool {
    !success
        || stderr
            .lines()
            .any(|line| line.trim_start().starts_with("ERROR "))
}

fn check_includes(root: &Path, path: &Path, stack: &mut Vec<PathBuf>) -> Result<(), String> {
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let file = path
        .canonicalize()
        .map_err(|error| format!("{}:1: {error}", path.display()))?;
    if !file.starts_with(&root)
        || ["target", ".git", "references"]
            .iter()
            .any(|name| file.starts_with(root.join(name)))
        || !file.is_file()
    {
        return Err(format!(
            "{}:1: include leaves the book or is not a file",
            path.display()
        ));
    }
    if stack.contains(&file) {
        return Err(format!("{}:1: cyclic include", path.display()));
    }
    if stack.len() > 10 {
        return Err(format!(
            "{}:1: include is too deeply nested",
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
            let end_line = text[start..]
                .find('\n')
                .map_or(text.len(), |end| start + end);
            if let Some(end) = text[start..end_line].rfind("}}") {
                offset = start + end + 2;
                continue;
            }
        }
        let directive = text[start + 2..].trim_start();
        let Some(directive) = directive.strip_prefix('#') else {
            offset = start + 1;
            continue;
        };
        let line = text[..start].bytes().filter(|byte| *byte == b'\n').count() + 1;
        let invalid = || {
            format!(
                "{}:{line}: unsupported or malformed directive",
                file.display()
            )
        };
        let name_len = directive
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        let (name, rest) = directive.split_at(name_len);
        if !rest.starts_with(char::is_whitespace) {
            return Err(invalid());
        }
        let Some(end) = rest.find('}') else {
            return Err(invalid());
        };
        if !rest[end..].starts_with("}}") {
            return Err(invalid());
        }
        let body = rest[..end].trim();
        {
            let mut words = body.split_whitespace();
            let argument = words.next().unwrap_or_default();
            if name != "include" || argument.contains(':') || words.next().is_some() {
                return Err(format!(
                    "{}:{line}: unsupported directive {name}",
                    file.display()
                ));
            }
            // mdBook resolves nested includes from the path used to reach the
            // file, which may differ from its canonical path through a symlink.
            let target = path.parent().unwrap_or(&root).join(argument);
            let canonical = target.canonicalize();
            if !canonical.as_ref().is_ok_and(|path| {
                path.starts_with(&root)
                    && !["target", ".git", "references"]
                        .iter()
                        .any(|name| path.starts_with(root.join(name)))
                    && path.is_file()
            }) {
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
        offset = text.len() - rest.len() + end + 2;
    }
    stack.pop();
    Ok(())
}

/// A JSON Schema file that `cargo xtask schema` generates: the only files of
/// the book's source that are neither Markdown nor an image.
fn generated_schema(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "json")
        && path
            .parent()
            .is_some_and(|dir| dir.ends_with("reference/protocol/schema"))
}

fn source_pages(source: &Path, directory: &Path, pages: &mut Vec<PathBuf>) -> Result<(), String> {
    let path = source.join(directory);
    let error = |error| format!("{}: {error}", path.display());
    for entry in fs::read_dir(&path).map_err(error)? {
        let entry = entry.map_err(error)?;
        let relative = directory.join(entry.file_name());
        let kind = entry.file_type().map_err(error)?;
        if kind.is_symlink() {
            return Err(format!(
                "{}: symbolic links are not allowed",
                source.join(&relative).display()
            ));
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            || Path::new(name.as_ref()).extension().is_some_and(|ext| {
                ext.to_string_lossy()
                    .bytes()
                    .any(|b| b.is_ascii_uppercase())
            })
            || relative
                .extension()
                .is_some_and(|ext| ext == "html" || ext == "htm")
        {
            return Err(format!(
                "{}: unsupported book filename",
                source.join(&relative).display()
            ));
        }
        if kind.is_dir() {
            source_pages(source, &relative, pages)?;
        } else if !relative.extension().is_some_and(|ext| {
            matches!(
                ext.to_str(),
                Some("md" | "png" | "jpg" | "jpeg" | "gif" | "webp")
            )
        }) && !generated_schema(&relative)
        {
            return Err(format!(
                "{}: source file type is not allowed",
                source.join(&relative).display()
            ));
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
    if html.join("404.html").exists() {
        return Err(format!(
            "{}: 404 page is not allowed",
            html.join("404.html").display()
        ));
    }
    check_toc(&html.join("toc.html"))?;
    for chapter in chapters {
        check_includes(
            if source.ends_with("docs/src") {
                source.parent().and_then(Path::parent).unwrap_or(source)
            } else {
                source.parent().unwrap_or(source)
            },
            &source.join(&chapter),
            &mut Vec::new(),
        )?;
        // The Markdown renderer only emits chapters that mdBook loaded from
        // SUMMARY.md. The HTML renderer also emits assets and landing pages.
        if !output.join("markdown").join(&chapter).is_file() {
            errors.push(format!(
                "docs/{} is missing from docs/SUMMARY.md",
                chapter.display()
            ));
            continue;
        }
        check_raw_html(&output.join("markdown").join(&chapter))?;
        let rendered = chapter.with_extension("html");
        let content = Page::read(&html.join(&rendered))?;
        pages.insert(rendered, content);
    }
    rendered_pages(&html, Path::new(""), &mut pages)?;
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

fn raster_data_url(value: &str) -> bool {
    let Some((header, _)) = value.split_once(',') else {
        return false;
    };
    let media = header.split(';').next().unwrap_or_default();
    [
        "data:image/png",
        "data:image/jpeg",
        "data:image/gif",
        "data:image/webp",
    ]
    .iter()
    .any(|allowed| media.eq_ignore_ascii_case(allowed))
}

fn check_raw_html(path: &Path) -> Result<(), String> {
    let markdown =
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut raw = String::new();
    for event in Parser::new(&markdown) {
        if let Event::Html(html) | Event::InlineHtml(html) = event {
            raw.push_str(&html);
        }
    }
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    for token in Tokenizer::new_with_emitter(raw.as_str(), emitter) {
        let token = token.map_err(|error| format!("HTML token: {error:?}"))?;
        let (name, attributes) = match token {
            Token::StartTag(tag) => (tag.name, Some(tag.attributes)),
            Token::EndTag(tag) => (tag.name, None),
            Token::Comment(_) | Token::String(_) => continue,
            _ => return Err(format!("{}: raw HTML token is not allowed", path.display())),
        };
        let element = name.as_slice();
        if !AUTHOR_HTML_ELEMENTS.contains(&element) {
            return Err(format!(
                "{}: raw HTML element {:?} is not allowed",
                path.display(),
                String::from_utf8_lossy(element)
            ));
        }
        for (key, value) in attributes.into_iter().flatten() {
            let attr = key.as_slice();
            let allowed = matches!(attr, b"id" | b"title")
                || (element == b"a" && attr == b"href")
                || (element == b"img" && matches!(attr, b"src" | b"alt"));
            if !allowed {
                return Err(format!(
                    "{}: attribute {:?} is not allowed",
                    path.display(),
                    String::from_utf8_lossy(attr)
                ));
            }
            let value = String::from_utf8_lossy(&value.value);
            if value.to_ascii_lowercase().starts_with("data:")
                && !(element == b"img" && attr == b"src" && raster_data_url(&value))
            {
                return Err(format!(
                    "{}: data address is not an allowed raster image",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

fn rendered_pages(
    root: &Path,
    dir: &Path,
    pages: &mut BTreeMap<PathBuf, Page>,
) -> Result<(), String> {
    let path = root.join(dir);
    for entry in fs::read_dir(&path).map_err(|error| format!("{}: {error}", path.display()))? {
        let entry = entry.map_err(|error| format!("{}: {error}", path.display()))?;
        let relative = dir.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        if kind.is_dir() {
            rendered_pages(root, &relative, pages)?;
        } else if relative
            .extension()
            .is_some_and(|extension| extension == "html" || extension == "svg")
        {
            pages.insert(relative.clone(), Page::read(&root.join(relative))?);
        }
    }
    Ok(())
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
            if attribute(b"class")
                .is_some_and(|value| value.split_whitespace().any(|part| part == "playground"))
            {
                return Err(format!(
                    "{}:{line}: runnable playgrounds are not allowed",
                    path.display()
                ));
            }
            for (key, value) in &tag.attributes {
                let value = String::from_utf8_lossy(&value.value);
                if value.to_ascii_lowercase().starts_with("data:")
                    && !(tag.name.as_slice() == b"img"
                        && key.as_slice() == b"src"
                        && raster_data_url(&value))
                {
                    return Err(format!(
                        "{}:{line}: data address is not an allowed raster image",
                        path.display()
                    ));
                }
            }
            if tag.name.as_slice() == b"base" {
                return Err(format!(
                    "{}:{line}: base elements are not allowed",
                    path.display()
                ));
            }
            page.anchors.extend(attribute(b"id"));
            let navigation = matches!(tag.name.as_slice(), b"a" | b"area");
            if tag.name.as_slice() == b"a" {
                page.anchors.extend(attribute(b"name"));
            }
            page.links
                .extend(attribute(b"href").map(|link| (link, !navigation, line)));
            for name in [b"xlink:href".as_slice(), b"src", b"poster", b"data"] {
                page.links
                    .extend(attribute(name).map(|link| (link, true, line)));
            }
            for srcset in [attribute(b"srcset"), attribute(b"imagesrcset")]
                .into_iter()
                .flatten()
            {
                let mut rest = srcset.as_str();
                if rest.trim().is_empty() {
                    page.links.insert((String::new(), true, line));
                }
                while !rest.is_empty() {
                    rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
                    if rest.is_empty() {
                        break;
                    }
                    let end = if rest.starts_with("data:") {
                        rest.find(char::is_whitespace).unwrap_or(rest.len())
                    } else {
                        rest.find(|c: char| c.is_ascii_whitespace() || c == ',')
                            .unwrap_or(rest.len())
                    };
                    let comma_terminated = rest[..end].ends_with(',');
                    let link = rest[..end].trim_end_matches(',');
                    page.links.insert((link.to_owned(), true, line));
                    rest = &rest[end..];
                    if comma_terminated || rest.starts_with(',') {
                        continue;
                    }
                    rest = rest.find(',').map_or("", |position| &rest[position + 1..]);
                }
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
    if link.starts_with('/') || link.contains('\\') {
        return Err("local or absolute URL is not supported".into());
    }
    if image && link.starts_with("data:") {
        return Ok(());
    }
    if !image {
        if let Some(address) = link
            .strip_prefix("https://")
            .or_else(|| link.strip_prefix("http://"))
        {
            let authority = address.split(['/', '?', '#']).next().unwrap_or_default();
            let host_port = authority.rsplit('@').next().unwrap_or_default();
            let host = if let Some(ipv6) = host_port.strip_prefix('[') {
                ipv6.split_once(']').map_or("", |(host, _)| host)
            } else {
                host_port.split(':').next().unwrap_or_default()
            };
            return if host.is_empty() || authority.chars().any(char::is_whitespace) {
                Err("external URL has no host".into())
            } else {
                Ok(())
            };
        }
        if let Some(address) = link.strip_prefix("mailto:") {
            return if address.is_empty() {
                Err("empty mail address".into())
            } else {
                Ok(())
            };
        }
    }
    if has_scheme(link) {
        return Err("unsupported URL scheme".into());
    }
    let (url_path, fragment) = link.split_once('#').unwrap_or((link, ""));
    if link.contains('#') && fragment.is_empty() {
        return Err("empty fragment".into());
    }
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
        && target
            .extension()
            .is_some_and(|ext| ext == "html" || ext == "svg")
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

    #[test]
    fn detects_mdbook_error_level_and_exit_status() {
        assert!(!mdbook_failed(true, " INFO path/ERROR/book\n"));
        assert!(mdbook_failed(
            true,
            " INFO start\n ERROR Error updating include\n"
        ));
        assert!(mdbook_failed(false, " INFO stopped\n"));
    }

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
    fn checks_resources_in_generated_auxiliary_pages() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "<h1>Start</h1>").unwrap();
        fs::write(
            root.path().join("book/html/print.html"),
            "<iframe src='missing.html'></iframe>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_unlisted_rendered_html_and_base_elements() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "<h1>Start</h1>").unwrap();
        fs::write(
            root.path().join("book/html/extra.html"),
            "<base href='index.html'>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_rendered_404_page() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "<h1>Start</h1>").unwrap();
        fs::write(root.path().join("book/html/404.html"), "<h1>404</h1>").unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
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
    fn rejects_malformed_or_blank_directives() {
        for directive in ["{{#title   }}", "{{#", "{{#unknown}}", "{{#include}}"] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), "").unwrap();
            fs::write(root.path().join("docs/index.md"), directive).unwrap();
            assert!(
                check(&root.path().join("docs"), &root.path().join("book")).is_err(),
                "accepted {directive}"
            );
        }
    }

    #[test]
    fn rejects_malformed_include_even_if_target_exists() {
        for directive in ["{{#include.foo}}", "{{#include x.txt}x"] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), "").unwrap();
            fs::write(root.path().join("docs/.foo"), "contents").unwrap();
            fs::write(root.path().join("docs/x.txt"), "contents").unwrap();
            fs::write(root.path().join("docs/index.md"), directive).unwrap();
            assert!(
                check(&root.path().join("docs"), &root.path().join("book")).is_err(),
                "accepted {directive}"
            );
        }
    }

    #[test]
    fn rejects_nonportable_asset_name() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(root.path().join("docs/my image.png"), "x").unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_backslash_and_empty_fragment_and_missing_host() {
        for html in [
            r##"<h2 id="a\b">X</h2><a href="#a\b">x</a>"##,
            r#"<a href="index.html#">x</a>"#,
            r#"<a href="https://">x</a>"#,
        ] {
            let root = tempfile::tempdir().unwrap();
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
    }

    #[test]
    fn rejects_missing_svg_fragment() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(
            root.path().join("book/html/ok.svg"),
            "<svg><g id='icon'/></svg>",
        )
        .unwrap();
        fs::write(
            root.path().join("book/html/index.html"),
            "<img src='ok.svg#missing'>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn rejects_output_symlink_that_leaves_the_book() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(root.path().join("outside.txt"), "outside").unwrap();
        std::os::unix::fs::symlink(
            root.path().join("outside.txt"),
            root.path().join("book/html/escape.txt"),
        )
        .unwrap();
        fs::write(
            root.path().join("book/html/index.html"),
            "<a href='escape.txt'>x</a>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_network_stylesheet_resource() {
        let root = tempfile::tempdir().unwrap();
        assert!(
            fixture(
                root.path(),
                "<link rel='stylesheet' href='https://example.invalid/x.css'>"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_missing_poster_and_object_data() {
        for html in [
            "<video poster='missing.png'></video>",
            "<object data='missing.svg'></object>",
        ] {
            let root = tempfile::tempdir().unwrap();
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
    }

    #[test]
    fn rejects_empty_mail_and_whitespace_in_http_host() {
        for html in [
            "<a href='mailto:'>x</a>",
            "<a href='https://exa mple.invalid/x'>x</a>",
        ] {
            let root = tempfile::tempdir().unwrap();
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
    }

    #[test]
    fn rejects_http_authorities_without_a_host() {
        for html in [
            "<a href='https://@/x'>x</a>",
            "<a href='https://:443/x'>x</a>",
        ] {
            let root = tempfile::tempdir().unwrap();
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn rejects_unsupported_scheme_even_if_a_file_has_that_name() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(root.path().join("book/html/todo:x"), "x").unwrap();
        fs::write(
            root.path().join("book/html/index.html"),
            "<a href='todo:x'>x</a>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_remote_css_and_preload_candidates() {
        for html in [
            "<p style='background:url(https://example.invalid/x.png)'>x</p>",
            "<style>@import url(https://example.invalid/x.css);</style>",
            "<style>div { background: url('https://example.invalid/x.png'); }</style>",
            "<link rel='preload' as='image' imagesrcset='https://example.invalid/y.png 2x'>",
            "<style>div { background: image-set('https://example.invalid/x.png' 1x); }</style>",
            "<style>div { background: u\\72 l(https://example.invalid/x.png); }</style>",
            "<style>@import url(https://example.invalid/x.css);",
        ] {
            let root = tempfile::tempdir().unwrap();
            let chapter = root.path().join("index.md");
            fs::write(&chapter, html).unwrap();
            assert!(check_raw_html(&chapter).is_err(), "accepted {html}");
        }
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("docs")).unwrap();
        fs::write(
            root.path().join("docs/extra.css"),
            "@import 'https://example.invalid/x.css';",
        )
        .unwrap();
        assert!(source_pages(&root.path().join("docs"), Path::new(""), &mut Vec::new()).is_err());
    }

    #[test]
    fn rejects_malformed_css_resource_syntax() {
        let root = tempfile::tempdir().unwrap();
        let chapter = root.path().join("index.md");
        for css in ["a{background:url(\"bad\n)}", "@import foo;"] {
            fs::write(&chapter, format!("<style>{css}</style>")).unwrap();
            assert!(check_raw_html(&chapter).is_err());
        }
    }

    #[test]
    fn rejects_remote_resource_in_svg_asset() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("docs")).unwrap();
        fs::write(
            root.path().join("docs/extra.svg"),
            "<svg><image href='https://example.invalid/x.png'/></svg>",
        )
        .unwrap();
        assert!(source_pages(&root.path().join("docs"), Path::new(""), &mut Vec::new()).is_err());
    }

    #[test]
    fn provenance_rejects_unchecked_pages_and_modified_static_files() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("docs/src");
        fs::create_dir_all(&source).unwrap();
        fs::write(
            root.path().join("book.toml"),
            include_str!("../../book.toml"),
        )
        .unwrap();
        fs::write(
            source.join("SUMMARY.md"),
            "# Summary\n- [Start](index.md)\n",
        )
        .unwrap();
        fs::write(source.join("index.md"), "# Start\n").unwrap();
        let output = root.path().join("target/book");
        let mut command = system::command(MDBOOK.name);
        command
            .current_dir(root.path())
            .args(["build", "--dest-dir"])
            .arg(&output);
        for (name, _) in std::env::vars_os() {
            if name
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("MDBOOK_")
            {
                command.env_remove(name);
            }
        }
        assert!(command.output().unwrap().status.success());
        let chapters = [PathBuf::from("index.md")];
        check_provenance(root.path(), &output, &chapters).unwrap();
        let rogue = output.join("rogue.html");
        fs::write(&rogue, "<script>alert(1)</script>").unwrap();
        assert!(check_provenance(root.path(), &output, &chapters).is_err());
        fs::remove_file(rogue).unwrap();
        let rogue = output.join("html/rogue.html");
        fs::write(&rogue, "<script>alert(1)</script>").unwrap();
        assert!(check_provenance(root.path(), &output, &chapters).is_err());
        fs::remove_file(rogue).unwrap();
        let rogue = output.join("markdown/rogue.js");
        fs::write(&rogue, "alert(1)").unwrap();
        assert!(check_provenance(root.path(), &output, &chapters).is_err());
        fs::remove_file(rogue).unwrap();
        let static_file = output.join("html/book-609e4cb8.js");
        fs::write(static_file, "changed").unwrap();
        assert!(check_provenance(root.path(), &output, &chapters).is_err());
    }

    #[test]
    fn v16_checks_print_content_independently() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("docs/src");
        fs::create_dir_all(&source).unwrap();
        fs::write(
            root.path().join("book.toml"),
            include_str!("../../book.toml"),
        )
        .unwrap();
        fs::write(
            source.join("SUMMARY.md"),
            "# Summary\n- [Start](index.md)\n",
        )
        .unwrap();
        fs::write(source.join("index.md"), "# Start\n").unwrap();
        let output = root.path().join("target/book");
        let mut command = system::command(MDBOOK.name);
        command
            .current_dir(root.path())
            .args(["build", "--dest-dir"])
            .arg(&output);
        for (name, _) in std::env::vars_os() {
            if name
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("MDBOOK_")
            {
                command.env_remove(name);
            }
        }
        assert!(command.output().unwrap().status.success());
        let chapters = [PathBuf::from("index.md")];
        check_provenance(root.path(), &output, &chapters).unwrap();
        let print = output.join("html/print.html");
        let html = fs::read_to_string(&print).unwrap();
        fs::write(
            &print,
            html.replace("</main>", "<p onload=\"fetch(1)\">x</p></main>"),
        )
        .unwrap();
        let error = check_provenance(root.path(), &output, &chapters).unwrap_err();
        assert!(
            error.contains("print.html") && error.contains("onload"),
            "{error}"
        );
    }

    #[test]
    fn rendered_content_attribute_allowlist_has_no_event_handlers() {
        assert!(
            CONTENT_ATTRIBUTES
                .iter()
                .all(|attr| !attr.starts_with(b"on"))
        );
    }

    #[test]
    fn v14_requires_exact_mdbook_image_and_hidden_line_wrappers() {
        let wrap = |content: &str| {
            format!(
                "<div id=\"mdbook-content\" class=\"content\">\n                    <main>{content}</main>\n\n                    <nav class=\"nav-wrapper\""
            )
        };
        let template = wrap("");
        let valid = "<label class=\"checkbox-label\"><input class=\"checkbox-img\" type=\"checkbox\"><img src=\"ok.png\"><span class=\"img-wrapper\"><img src=\"ok.png\"></span></label>";
        assert!(check_rendered_content(&wrap(valid), &template).is_ok());
        for changed in [
            valid.replace("checkbox-label", "checkbox-label-changed"),
            valid.replace("checkbox-img", "checkbox-img-changed"),
            valid.replace("img-wrapper", "img-wrapper-changed"),
            valid.replace("type=\"checkbox\"", "type=\"image\""),
        ] {
            assert!(
                check_rendered_content(&wrap(&changed), &template).is_err(),
                "accepted {changed}"
            );
        }
        let hidden =
            "<pre><code class=\"language-rust\"><span class=\"boring\">hidden</span></code></pre>";
        assert!(check_rendered_content(&wrap(hidden), &template).is_ok());
        assert!(
            check_rendered_content(&wrap(&hidden.replace("boring", "other")), &template).is_err()
        );
    }

    #[test]
    fn v16_requires_matching_end_tags() {
        let wrap = |body: &str| {
            format!(
                "<div id=\"mdbook-content\" class=\"content\">\n                    <main>{body}</main>\n\n                    <nav class=\"nav-wrapper\""
            )
        };
        assert!(check_rendered_content(&wrap("<p><em>x</p></em>"), &wrap("")).is_err());
    }

    #[test]
    fn v16_requires_unique_opening_marker() {
        let open = "<div id=\"mdbook-content\" class=\"content\">\n                    <main>";
        let template = format!("{open}</main>\n\n                    <nav class=\"nav-wrapper\"");
        assert!(check_rendered_content(&format!("{template}{open}"), &template).is_err());
    }

    #[test]
    fn v16_requires_disabled_task_checkbox() {
        let wrap = |body: &str| {
            format!(
                "<div id=\"mdbook-content\" class=\"content\">\n                    <main>{body}</main>\n\n                    <nav class=\"nav-wrapper\""
            )
        };
        assert!(check_rendered_content(&wrap("<input type=\"checkbox\">"), &wrap("")).is_err());
    }

    #[test]
    fn rendered_content_cannot_escape_or_hide_its_boundaries() {
        let wrap = |content: &str| {
            format!(
                "<div id=\"mdbook-content\" class=\"content\">\n                    <main>{content}</main>\n\n                    <nav class=\"nav-wrapper\""
            )
        };
        let template = wrap("");
        assert!(check_rendered_content(&wrap("<!-- closed -->"), &template).is_ok());
        for content in [
            "</main>",
            "</div>",
            "<!-- unclosed",
            "<template>text</template>",
            "<textarea>text</textarea>",
            "<title>text</title>",
            "<plaintext>text",
        ] {
            assert!(
                check_rendered_content(&wrap(content), &template).is_err(),
                "accepted {content}"
            );
        }
    }

    #[test]
    fn rendered_content_allows_only_exact_print_divider_and_table_styles() {
        fn page(content: &str) -> String {
            format!(
                "<div id=\"mdbook-content\" class=\"content\">\n                    <main>{content}</main>\n\n                    <nav class=\"nav-wrapper\""
            )
        }
        let template = page("");
        assert!(check_rendered_content(&page(PRINT_DIVIDER), &template).is_ok());
        for content in [
            "<div style=\"break-before: page; page-break-before: auto;\"></div>",
            "<div style=\"break-before: page; page-break-before: always;\" id=\"x\"></div>",
            "<div style=\"break-before: page; page-break-before: always;\">content</div>",
            "<table><tr><td style=\"text-align: left; background: url(https://example.invalid/x)\">x</td></tr></table>",
            "<table><tr><td style=\"text-align&#58; left\">x</td></tr></table>",
            "<p style=\"text-align: left\">x</p>",
            "<p style=\"text-align: center\">x</p>",
            "<p style=\"text-align: right\">x</p>",
        ] {
            assert!(
                check_rendered_content(&page(content), &template).is_err(),
                "accepted {content}"
            );
        }
    }

    #[test]
    fn rejects_non_markdown_summary_chapters() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("docs");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("index.md"), "# Start").unwrap();
        for target in ["notes.txt", "notes", "../outside.md"] {
            fs::write(
                source.join("SUMMARY.md"),
                format!("# Summary\n- [Notes]({target})\n"),
            )
            .unwrap();
            assert!(check_summary(&source, &[PathBuf::from("index.md")]).is_err());
        }
        fs::write(
            source.join("SUMMARY.md"),
            "# Summary\n- [Draft]()\n- [Start](index.md)\n",
        )
        .unwrap();
        assert!(check_summary(&source, &[PathBuf::from("index.md")]).is_ok());
    }

    #[test]
    fn rejects_nested_unsupported_include_and_mutual_cycle() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(root.path().join("docs/index.md"), "{{#include a.txt}}").unwrap();
        fs::write(root.path().join("docs/a.txt"), "{{#title nested}}").unwrap();
        assert!(
            check_includes(
                root.path(),
                &root.path().join("docs/index.md"),
                &mut Vec::new()
            )
            .is_err()
        );
        fs::write(root.path().join("docs/a.txt"), "{{#include b.txt}}").unwrap();
        fs::write(root.path().join("docs/b.txt"), "{{#include a.txt}}").unwrap();
        assert!(
            check_includes(
                root.path(),
                &root.path().join("docs/index.md"),
                &mut Vec::new()
            )
            .unwrap_err()
            .contains("cyclic include")
        );
    }

    #[test]
    fn rejects_extra_include_arguments_and_excessive_nesting() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(
            root.path().join("docs/index.md"),
            "{{#include a.txt extra}}",
        )
        .unwrap();
        fs::write(root.path().join("docs/a.txt"), "contents").unwrap();
        assert!(
            check_includes(
                root.path(),
                &root.path().join("docs/index.md"),
                &mut Vec::new()
            )
            .is_err()
        );
        fs::write(root.path().join("docs/index.md"), "{{#include a0.txt}}").unwrap();
        for index in 0..12 {
            let content = if index == 11 {
                "end".to_string()
            } else {
                format!("{{{{#include a{}.txt}}}}", index + 1)
            };
            fs::write(root.path().join(format!("docs/a{index}.txt")), content).unwrap();
        }
        assert!(
            check_includes(
                root.path(),
                &root.path().join("docs/index.md"),
                &mut Vec::new()
            )
            .unwrap_err()
            .contains("too deeply nested")
        );
    }

    #[test]
    #[cfg(unix)]
    fn rejects_selector_even_if_colon_named_file_exists() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::create_dir_all(root.path().join("plans")).unwrap();
        fs::write(root.path().join("plans/snippet.txt:1:1"), "valid content").unwrap();
        fs::write(
            root.path().join("docs/index.md"),
            "{{#include ../plans/snippet.txt:1:1}}",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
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
