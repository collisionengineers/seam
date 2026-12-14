//! Reviewed absolute addresses in the pinned mdBook's static output.
#![allow(clippy::unwrap_used)]

use std::{collections::BTreeSet, fs, path::Path, process::Command};

#[test]
fn static_addresses_are_reviewed() {
    // These are comments, licence references, namespace identifiers, or the
    // disabled playground's endpoints. The checker refuses playgrounds.
    let reviewed = [
        (
            "favicon-de23e50b.svg",
            "http://www.w3.org/2000/svg",
            "namespace",
        ),
        (
            "css/chrome-d279d366.css",
            "http://www.w3.org/2000/svg",
            "namespace",
        ),
        (
            "css/chrome-d279d366.css",
            "https://github.com/primer/octicons/tree/v2.0.0",
            "licence",
        ),
        (
            "css/general-e96d0476.css",
            "https://bugs.webkit.org/show_bug.cgi?id=218076",
            "comment",
        ),
        (
            "css/general-e96d0476.css",
            "https://github.com/rust-lang/mdBook/pull/2443#discussion_r1813773583",
            "comment",
        ),
        (
            "ayu-highlight-3fdfc3ac.css",
            "https://github.com/dempfi/ayu",
            "licence",
        ),
        (
            "clipboard-1626706a.min.js",
            "https://zenorocha.github.io/clipboard.js",
            "licence",
        ),
        (
            "highlight-493f70e1.css",
            "http://atelierbram.github.io/syntax-highlighting/atelier-schemes/dune",
            "licence",
        ),
        (
            "highlight-493f70e1.css",
            "https://github.com/chriskempson/base16",
            "licence",
        ),
        (
            "tomorrow-night-4c0ae647.css",
            "https://github.com/jmblog/color-themes-for-highlightjs",
            "licence",
        ),
        (
            "tomorrow-night-4c0ae647.css",
            "https://github.com/chriskempson/tomorrow-theme",
            "licence",
        ),
        (
            "fonts/SOURCE-CODE-PRO-LICENSE.txt",
            "http://www.adobe.com/",
            "licence",
        ),
        (
            "fonts/SOURCE-CODE-PRO-LICENSE.txt",
            "http://scripts.sil.org/OFL",
            "licence",
        ),
        (
            "fonts/OPEN-SANS-LICENSE.txt",
            "http://www.apache.org/licenses/",
            "licence",
        ),
        (
            "fonts/OPEN-SANS-LICENSE.txt",
            "http://www.apache.org/licenses/LICENSE-2.0",
            "licence",
        ),
        (
            "fonts/fonts-9644e21d.css",
            "http://www.apache.org/licenses/LICENSE-2.0",
            "licence",
        ),
        (
            "fonts/fonts-9644e21d.css",
            "https://scripts.sil.org/cms/scripts/page.php?site_id=nrsi&id=OFL",
            "licence",
        ),
        (
            "book-609e4cb8.js",
            "https://play.rust-lang.org/meta/crates",
            "disabled playground",
        ),
        (
            "book-609e4cb8.js",
            "https://play.rust-lang.org/evaluate.json",
            "disabled playground",
        ),
        ("book-609e4cb8.js", "https://play.rust-lang.org", "comment"),
        (
            "book-609e4cb8.js",
            "https://github.com/rust-lang/mdBook/issues/628",
            "comment",
        ),
    ];
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("docs/src")).unwrap();
    fs::write(temp.path().join("docs/src/SUMMARY.md"), "# Summary\n").unwrap();
    fs::write(
        temp.path().join("book.toml"),
        include_str!("../../book.toml"),
    )
    .unwrap();
    let mut command = Command::new("mdbook");
    command
        .current_dir(temp.path())
        .args(["build", "--dest-dir", "output"]);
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
    fn walk(root: &Path, rel: &Path, found: &mut BTreeSet<(String, String)>) {
        for entry in fs::read_dir(root.join(rel)).unwrap() {
            let entry = entry.unwrap();
            let path = rel.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                walk(root, &path, found);
                continue;
            }
            let name = path.to_string_lossy().replace('\\', "/");
            if name.ends_with(".html") || (name.starts_with("toc-") && name.ends_with(".js")) {
                continue;
            }
            let bytes = fs::read(entry.path()).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            for (index, _) in text.match_indices("http") {
                let rest = &text[index..];
                if !(rest.starts_with("http://") || rest.starts_with("https://")) {
                    continue;
                }
                let end = rest
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '"' | '\'' | ')' | '<' | '>' | '\\')
                    })
                    .unwrap_or(rest.len());
                found.insert((name.clone(), rest[..end].to_owned()));
            }
        }
    }
    let mut found = BTreeSet::new();
    walk(&temp.path().join("output/html"), Path::new(""), &mut found);
    let expected = reviewed
        .into_iter()
        .map(|(file, url, _reason)| (file.to_owned(), url.to_owned()))
        .collect();
    assert_eq!(found, expected);
}
