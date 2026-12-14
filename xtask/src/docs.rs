//! `cargo xtask docs`: build the book and check the resulting pages offline.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use css_tokenize::{Token as CssToken, tokenize as tokenize_css};
use html5gum::{DefaultEmitter, Token, Tokenizer};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

use crate::{system, tools::MDBOOK};

/// The help line shared with the book's command reference.
pub const HELP: &str = include_str!("../../docs/src/reference/cli/docs-help.txt");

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
    for chapter in chapters {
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
    println!("Open target/book/html/index.html.");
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
    for (event, range) in Parser::new(&text).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) => heading = true,
            Event::End(pulldown_cmark::TagEnd::Heading(HeadingLevel::H1)) => heading = false,
            Event::Start(Tag::Link { dest_url, .. }) if !heading && !dest_url.is_empty() => {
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
                        "{}:{line}: chapter {dest_url:?} is not a checked Markdown file",
                        summary.display()
                    ));
                }
            }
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
        } else if relative
            .extension()
            .is_some_and(|extension| extension == "css")
        {
            let path = root.join(&relative);
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            let mut page = Page::default();
            page.add_css(&text, 1)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            pages.insert(relative, page);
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
    fn add_css(&mut self, text: &str, line: usize) -> Result<(), String> {
        css_links(text, &mut self.links, line)
    }

    fn read(path: &Path) -> Result<Self, String> {
        let html =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut emitter = DefaultEmitter::<usize>::new_with_span();
        emitter.naively_switch_states(true);
        let mut page = Self::default();
        let mut style = None::<(String, usize)>;
        for token in Tokenizer::new_with_emitter(html.as_str(), emitter) {
            if let Ok(Token::String(ref text)) = token
                && let Some((content, _)) = &mut style
            {
                content.push_str(&String::from_utf8_lossy(&text.value));
            }
            if let Ok(Token::EndTag(ref tag)) = token
                && tag.name.as_slice() == b"style"
                && let Some((content, line)) = style.take()
            {
                page.add_css(&content, line)
                    .map_err(|error| format!("{}:{line}: {error}", path.display()))?;
            }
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
            if tag.name.as_slice() == b"base" {
                return Err(format!(
                    "{}:{line}: base elements are not allowed",
                    path.display()
                ));
            }
            if tag.name.as_slice() == b"style" {
                style = Some((String::new(), line));
            }
            if let Some(css) = attribute(b"style") {
                page.add_css(&css, line)
                    .map_err(|error| format!("{}:{line}: {error}", path.display()))?;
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
        if let Some((content, line)) = style {
            page.add_css(&content, line)
                .map_err(|error| format!("{}:{line}: {error}", path.display()))?;
        }
        Ok(page)
    }
}

fn css_links(
    text: &str,
    links: &mut BTreeSet<(String, bool, usize)>,
    base_line: usize,
) -> Result<(), String> {
    let mut import = false;
    let mut quoted_url = false;
    let mut close_url = false;
    let mut blocks = Vec::new();
    for token in tokenize_css(text) {
        if matches!(token, CssToken::Whitespace) {
            continue;
        }
        if quoted_url {
            if let CssToken::String(url) = token {
                let line = text.find(&url).map_or(base_line, |offset| {
                    base_line + text[..offset].bytes().filter(|byte| *byte == b'\n').count()
                });
                links.insert((url, true, line));
                quoted_url = false;
                close_url = true;
                import = false;
                continue;
            }
            return Err("invalid quoted CSS URL".into());
        }
        if close_url {
            if matches!(token, CssToken::CloseParen) {
                close_url = false;
                continue;
            }
            return Err("invalid quoted CSS URL".into());
        }
        match token {
            CssToken::AtKeyword(name) if name.eq_ignore_ascii_case("import") => import = true,
            CssToken::String(url) if import || blocks.last().copied() == Some(true) => {
                let line = text.find(&url).map_or(base_line, |offset| {
                    base_line + text[..offset].bytes().filter(|byte| *byte == b'\n').count()
                });
                links.insert((url, true, line));
                import = false;
            }
            CssToken::Url(url) => {
                let line = text.find(&url).map_or(base_line, |offset| {
                    base_line + text[..offset].bytes().filter(|byte| *byte == b'\n').count()
                });
                links.insert((url, true, line));
                import = false;
            }
            CssToken::Function(name) if name.eq_ignore_ascii_case("url") => {
                quoted_url = true;
            }
            CssToken::Function(name) => {
                if import {
                    return Err("invalid CSS import".into());
                }
                let image = name.eq_ignore_ascii_case("image-set")
                    || name.eq_ignore_ascii_case("-webkit-image-set")
                    || name.eq_ignore_ascii_case("image");
                blocks.push(image);
            }
            CssToken::OpenParen | CssToken::OpenSquare | CssToken::OpenCurly => blocks.push(false),
            CssToken::CloseParen | CssToken::CloseSquare | CssToken::CloseCurly => {
                blocks.pop();
            }
            CssToken::BadUrl | CssToken::BadString => {
                return Err("invalid CSS URL or string".into());
            }
            _ if import => return Err("invalid CSS import".into()),
            _ => {}
        }
    }
    Ok(())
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
            assert!(fixture(root.path(), html).is_err(), "accepted {html}");
        }
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(
            root.path().join("book/html/extra.css"),
            "@import 'https://example.invalid/x.css';",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
    }

    #[test]
    fn rejects_malformed_css_resource_syntax() {
        for css in [
            "a{background:url(\"bad\n)}",
            "a{background:url(\"x\" y)}",
            "a{background:url(foo bar)}",
            "a{content:\"bad\n}",
            "@import layer(foo);",
            "@import layer(url(local.css));",
            "@import foo;",
        ] {
            assert!(Page::default().add_css(css, 1).is_err(), "accepted {css:?}");
        }
    }

    #[test]
    fn rejects_remote_resource_in_svg_asset() {
        let root = tempfile::tempdir().unwrap();
        fixture(root.path(), "").unwrap();
        fs::write(
            root.path().join("book/html/extra.svg"),
            "<svg><image href='https://example.invalid/x.png'/></svg>",
        )
        .unwrap();
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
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
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
        fs::write(root.path().join("docs/a.txt"), "{{#include b.txt}}").unwrap();
        fs::write(root.path().join("docs/b.txt"), "{{#include a.txt}}").unwrap();
        assert!(
            check(&root.path().join("docs"), &root.path().join("book"))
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
        assert!(check(&root.path().join("docs"), &root.path().join("book")).is_err());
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
            check(&root.path().join("docs"), &root.path().join("book"))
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
