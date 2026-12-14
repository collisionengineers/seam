//! End-to-end checks of the book dialect using isolated, bounded books.
#![allow(clippy::unwrap_used)]
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Book {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl Book {
    fn new() -> Self {
        Self::named("workspace")
    }

    fn named(name: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join(name);
        fs::create_dir_all(root.join("docs/src")).unwrap();
        fs::create_dir_all(root.join("xtask")).unwrap();
        fs::write(root.join("book.toml"), "[book]\nsrc = 'docs/src'\n[build]\ncreate-missing = false\nuse-default-preprocessors = false\n[preprocessor.links]\n[output.html]\ninput-404 = ''\n[output.markdown]\n").unwrap();
        fs::write(
            root.join("docs/src/SUMMARY.md"),
            "# Summary\n\n- [Start](index.md)\n",
        )
        .unwrap();
        fs::write(root.join("docs/src/index.md"), "# Start\n").unwrap();
        Self { _temp: temp, root }
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("docs")
            .env("CARGO_MANIFEST_DIR", self.root.join("xtask"))
            .output()
            .unwrap()
    }

    fn rejects(&self) {
        let result = self.run();
        assert!(
            !result.status.success(),
            "unexpected success: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn s1_error_word_in_checkout_is_not_an_error() {
    let book = Book::named("ERROR-workspace");
    book.put("docs/src/ERROR.txt", "ERROR");
    book.put("docs/src/index.md", "# ERROR\n\n{{#include ERROR.txt}}\n");
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn s1_mdbook_build_failure_is_rejected() {
    let book = Book::new();
    book.put("book.toml", "[book\n");
    book.rejects();
}

#[test]
fn rejects_missing_mdbook_with_setup_guidance() {
    let book = Book::new();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("docs")
        .env("CARGO_MANIFEST_DIR", book.root.join("xtask"))
        .env("PATH", book.root.join("no-tools"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("mdBook 0.5.4 is required"));
}

#[test]
fn v1_rejects_unchecked_summary_chapters_before_build() {
    for target in ["notes.txt", "notes"] {
        let book = Book::new();
        book.put(&format!("docs/src/{target}"), "{{#include ../../../outside.txt}}\n{{#rustdoc_include ../../../outside.txt:1}}\n{{#title Sneaky}}\n");
        fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
        book.put(
            "docs/src/SUMMARY.md",
            &format!("# Summary\n- [Start](index.md)\n- [Notes]({target})\n"),
        );
        let result = book.run();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("SUMMARY.md"));
        assert!(!book.root.join("target/book/html").exists());
    }
}

#[test]
fn v1_rejects_a_non_h1_heading_used_as_a_chapter() {
    let book = Book::new();
    book.put("docs/src/notes.txt", "{{#include ../../../outside.txt}}");
    fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
    book.put(
        "docs/src/SUMMARY.md",
        "# Summary\n## [Notes](notes.txt)\n- [Start](index.md)\n",
    );
    let result = book.run();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("SUMMARY.md"));
    assert!(!book.root.join("target/book/html").exists());
}

#[test]
fn v1_ignores_environment_overrides_to_the_book_source() {
    let book = Book::new();
    book.put("evil/SUMMARY.md", "# Summary\n- [Start](index.md)\n");
    book.put("evil/index.md", "{{#include ../outside.txt}}\n");
    book.put("outside.txt", "outside text");
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("docs")
        .env("CARGO_MANIFEST_DIR", book.root.join("xtask"))
        .env("MDBOOK_BOOK__SRC", "evil")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = fs::read_to_string(book.root.join("target/book/html/index.html")).unwrap();
    assert!(!html.contains("outside text"));
}

#[test]
fn v1_rejects_markdown_outside_the_source_directory() {
    let book = Book::new();
    book.put("docs/outside.md", "# Outside");
    book.rejects();
}

#[test]
fn v2_rejects_unescaped_directive_in_summary() {
    let book = Book::new();
    book.put(
        "docs/src/SUMMARY.md",
        "# Summary\n<!-- {{#title   }} -->\n- [Start](index.md)\n",
    );
    book.rejects();
}

#[test]
fn s2_only_whole_file_includes() {
    for directive in [
        "{{#include x.txt:1:1}}",
        "{{#include x.txt:section}}",
        "{{#rustdoc_include x.txt}}",
        "{{#playground x.txt}}",
        "{{#title Example}}",
        "{{#other x.txt}}",
    ] {
        let book = Book::new();
        book.put("docs/src/x.txt", "example\n");
        book.put("docs/src/index.md", directive);
        book.rejects();
    }
}

#[test]
fn s2_finds_directives_after_literal_and_nested_braces() {
    for input in [
        "literal {{# text\n{{#include ../../../outside.txt}}",
        "{{{#include ../../../outside.txt}}}",
    ] {
        let book = Book::new();
        fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
        book.put("docs/src/index.md", input);
        book.rejects();
    }
}

#[test]
fn s2_checks_nested_includes_and_cycles() {
    for body in ["{{ #include ../../outside.txt}}", "{{#include a.txt}}"] {
        let book = Book::new();
        book.put("docs/src/index.md", "{{#include a.txt}}");
        book.put("docs/src/a.txt", body);
        book.rejects();
    }
}

#[test]
fn s2_accepts_escaped_directive_and_spaced_include() {
    let book = Book::new();
    book.put("docs/src/ok.txt", "included");
    book.put(
        "docs/src/index.md",
        "\\{{#include missing.txt}}\n\n{{ #include ok.txt}}\n",
    );
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn s3_workspace_includes_are_allowed() {
    let book = Book::new();
    book.put("plans/example.txt", "workspace text");
    book.put(
        "docs/src/index.md",
        "{{#include ../../plans/example.txt}}\n",
    );
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn s3_rejects_excluded_and_outside_files() {
    for target in [
        "../../target/x.txt",
        "../../.git/x.txt",
        "../../references/x.txt",
        "../../../outside.txt",
    ] {
        let book = Book::new();
        let file = book.root.join("docs/src").join(target);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "outside").unwrap();
        book.put("docs/src/index.md", &format!("{{{{#include {target}}}}}"));
        book.rejects();
    }
    #[cfg(unix)]
    {
        let book = Book::new();
        fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
        std::os::unix::fs::symlink(
            book.root.parent().unwrap().join("outside.txt"),
            book.root.join("alias.txt"),
        )
        .unwrap();
        book.put("docs/src/index.md", "{{#include ../../alias.txt}}");
        book.rejects();
    }
}

#[test]
#[cfg(unix)]
fn s3_checks_nested_include_relative_to_symlink_path() {
    let book = Book::new();
    book.put(
        "shared/nested/original.txt",
        "{{#include ../../outside.txt}}",
    );
    book.put("outside.txt", "inside repository");
    fs::write(
        book.root.parent().unwrap().join("outside.txt"),
        "outside repository",
    )
    .unwrap();
    fs::create_dir_all(book.root.join("snippets")).unwrap();
    std::os::unix::fs::symlink(
        book.root.join("shared/nested/original.txt"),
        book.root.join("snippets/alias.txt"),
    )
    .unwrap();
    book.put("docs/src/index.md", "{{#include ../../snippets/alias.txt}}");
    book.rejects();
}

#[test]
fn s4_rejects_symlinks_in_docs() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        for directory in [false, true] {
            let book = Book::new();
            if directory {
                let outside = book.root.join("outside");
                fs::create_dir_all(&outside).unwrap();
                fs::write(outside.join("secret.md"), "[Broken](missing.html)").unwrap();
                symlink(outside, book.root.join("docs/src/ext")).unwrap();
                book.put(
                    "docs/src/SUMMARY.md",
                    "# Summary\n- [Start](index.md)\n- [Secret](ext/secret.md)\n",
                );
            } else {
                book.put("Cargo.toml", "outside");
                symlink("../../Cargo.toml", book.root.join("docs/src/leaked.txt")).unwrap();
                book.put("docs/src/index.md", "[Leaked](leaked.txt)");
            }
            book.rejects();
        }
    }
}

#[test]
fn s5_rejects_nonportable_names_and_static_pages() {
    for name in [
        "raw.html",
        "raw.htm",
        "NOTES.MD",
        "PAGE.HTML",
        "100%ff.md",
        "my guide.md",
        "café.md",
    ] {
        let book = Book::new();
        book.put(&format!("docs/src/{name}"), "text");
        let result = book.run();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && stderr.contains(name),
            "{stderr}"
        );
    }
}

#[test]
fn s6_rejects_other_schemes_and_network_paths() {
    for target in [
        "todo:x",
        "http:missing.html",
        "c:/foo",
        "C:\\foo",
        "//host/path",
    ] {
        let book = Book::new();
        book.put("docs/src/index.md", &format!("<a href=\"{target}\">x</a>"));
        book.rejects();
    }
}

#[test]
fn s7_rejects_missing_resources() {
    for html in [
        "<svg><a xlink:href='missing.svg'>x</a></svg>",
        "<svg><image href='missing.svg'></image></svg>",
        "<svg><use href='missing.svg'></use></svg>",
        "<img src='present.png' srcset='missing.png 2x'>",
        "<source srcset='missing.png 2x'>",
        "<iframe src='missing.html'></iframe>",
        "<img src='present.png' srcset='present.png 1x, missing.png 2x'>",
        "<img srcset='data:image/png;base64,AAAA, missing.png 2x'>",
    ] {
        let book = Book::new();
        book.put("docs/src/present.png", "image");
        book.put("docs/src/index.md", html);
        book.rejects();
    }
}

#[test]
fn s7_accepts_existing_resources() {
    for html in [
        "<svg><a xlink:href='ok.svg#icon'>x</a></svg>",
        "<svg><image href='ok.svg'></image></svg>",
        "<svg><use href='ok.svg#icon'></use></svg>",
        "<img src='ok.png' srcset='ok.png 2x'>",
        "<source srcset='ok.png 2x'>",
        "<iframe src='index.html'></iframe>",
        "<img src='ok.png' srcset='data:image/png;base64,AAAA 1x, ok.png 2x'>",
    ] {
        let book = Book::new();
        book.put("docs/src/ok.svg", "<svg><g id='icon'></g></svg>");
        book.put("docs/src/ok.png", "image");
        book.put("docs/src/index.md", html);
        let result = book.run();
        assert!(
            result.status.success(),
            "{html}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
