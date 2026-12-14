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
        fs::write(root.join("book.toml"), "[book]\ntitle = 'Seam'\nlanguage = 'en'\nsrc = 'docs/src'\n[build]\nbuild-dir = 'target/book'\ncreate-missing = false\nuse-default-preprocessors = true\n[output.html]\ninput-404 = ''\n[output.html.search]\nenable = false\n[output.html.playground]\nrunnable = false\n[output.markdown]\n").unwrap();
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
    book.put("ERROR.txt", "ERROR");
    book.put(
        "docs/src/index.md",
        "# ERROR\n\n{{#include ../../ERROR.txt}}\n",
    );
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
        book.put(target, "{{#include ../../../outside.txt}}\n{{#rustdoc_include ../../../outside.txt:1}}\n{{#title Sneaky}}\n");
        fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
        book.put(
            "docs/src/SUMMARY.md",
            &format!("# Summary\n- [Start](index.md)\n- [Notes](../../{target})\n"),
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
    book.put("notes.txt", "{{#include ../../../outside.txt}}");
    fs::write(book.root.parent().unwrap().join("outside.txt"), "outside").unwrap();
    book.put(
        "docs/src/SUMMARY.md",
        "# Summary\n## [Notes](../../notes.txt)\n- [Start](index.md)\n",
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
fn v11_scrubs_environment_title_override() {
    let book = Book::new();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("docs")
        .env("CARGO_MANIFEST_DIR", book.root.join("xtask"))
        .env("MDBOOK_BOOK__TITLE", "Injected")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = fs::read_to_string(book.root.join("target/book/html/index.html")).unwrap();
    assert!(!html.contains("Injected"));
    assert!(html.contains("<title>Start - Seam</title>"));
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

macro_rules! rejects_raw_html {
    ($name:ident, $html:expr) => {
        #[test]
        fn $name() {
            let book = Book::new();
            book.put("docs/src/ok.png", "image");
            book.put("docs/src/index.md", $html);
            book.rejects();
        }
    };
}

rejects_raw_html!(
    v8_rejects_data_stylesheet,
    "<link rel=\"stylesheet\" href=\"data:text/css,@import url(https://example.invalid/x.css);\">"
);
rejects_raw_html!(
    v8_rejects_data_iframe,
    "<iframe src=\"data:text/html,<img src='https://example.invalid/x.png'>\"></iframe>"
);
rejects_raw_html!(
    v8_rejects_data_svg_object,
    "<object data=\"data:image/svg+xml,<svg><image href='https://example.invalid/x.png'/></svg>\"></object>"
);
rejects_raw_html!(
    v8_rejects_srcdoc,
    "<iframe srcdoc=\"<img src='https://example.invalid/x.png'>\"></iframe>"
);
rejects_raw_html!(
    v8_rejects_background,
    "<table background='https://example.invalid/x.png'><tr><td>x</td></tr></table>"
);
rejects_raw_html!(
    v8_rejects_refresh,
    "<meta http-equiv='refresh' content='0;url=https://example.invalid/'>"
);
rejects_raw_html!(
    v8_rejects_svg_animation,
    "<svg><animate attributeName='href' to='https://example.invalid/x.png'/></svg>"
);
rejects_raw_html!(
    v8_rejects_ping,
    "<a href='https://example.invalid/' ping='https://example.invalid/p'>x</a>"
);
rejects_raw_html!(
    v8_rejects_inline_script,
    "<script>fetch('https://example.invalid/')</script>"
);
rejects_raw_html!(
    v8_rejects_handler,
    "<img src='ok.png' onerror=\"fetch('https://example.invalid/')\">"
);

rejects_raw_html!(
    v12_rejects_heading_handler,
    "## Part {tabindex=0 autofocus onfocus=fetch(1)}"
);
rejects_raw_html!(
    v12_rejects_heading_style,
    "# Start {style=background:url(https://example.invalid/x.png)}"
);
rejects_raw_html!(
    v12_rejects_footnote_handler,
    "Text[^a]\n\n[^a]: <img src=ok.png onload=fetch(1)>\n"
);
rejects_raw_html!(
    v12_rejects_footnote_style,
    "Text[^a]\n\n[^a]: <img src=ok.png style=background:url(https://example.invalid/x.png)>\n"
);

#[test]
fn v12_rejects_content_boundary_escapes() {
    for source in [
        "</main>",
        "</div>",
        "<!-- unclosed",
        "<template>text</template>",
        "<textarea>text</textarea>",
        "<title>text</title>",
        "<plaintext>text",
    ] {
        let book = Book::new();
        book.put("docs/src/index.md", source);
        book.rejects();
    }
}

#[test]
fn v12_accepts_markdown_features() {
    let book = Book::new();
    book.put("docs/src/index.md", "# Start {#start .custom}\n\n## Part {#part .example}\n\nText[^a].\n\n[^a]: footnote\n\n| A | B | C |\n|:---|:---:|---:|\n| x | y | z |\n\n```text\ncode\n```\n");
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn v14_accepts_images_hidden_lines_and_other_markdown_features() {
    let book = Book::new();
    book.put("docs/src/ok.png", "image");
    book.put("docs/src/index.md", "# Start\n\n![alt](ok.png)\n\n```rust\n# fn hidden() {\nlet visible = 1;\n# }\n```\n\nText[^a].\n\n[^a]: footnote\n\n| A | B |\n|:--|--:|\n| x | y |\n\n- [ ] task\n");
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn v14_rejects_unsupported_markdown_features_by_name() {
    for (source, feature) in [
        ("Term\n: definition\n", "definition list"),
        ("> [!NOTE]\n> note\n", "admonition"),
    ] {
        let book = Book::new();
        book.put("docs/src/index.md", source);
        let result = book.run();
        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(feature),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn v14_rejects_handwritten_wrappers_with_changed_attributes() {
    for markup in [
        "<label class=\"checkbox-label-changed\"><input class=\"checkbox-img\" type=\"checkbox\"></label>",
        "<label class=\"checkbox-label\"><input class=\"checkbox-img-changed\" type=\"checkbox\"></label>",
        "<label class=\"checkbox-label\"><span class=\"img-wrapper-changed\">x</span></label>",
        "<pre><code><span class=\"boring-changed\">x</span></code></pre>",
    ] {
        let book = Book::new();
        book.put(
            "docs/src/index.md",
            &format!("Text[^a]\n\n[^a]: ok ({markup})\n"),
        );
        book.rejects();
    }
}

#[test]
fn v15_rejects_browser_implicit_list_closing() {
    let book = Book::new();
    book.put(
        "docs/src/index.md",
        "Text[^a]\n\n[^a]: ok (<ul><li><div><li>x</li></div></li></ul>)\n\nAfter.\n",
    );
    book.rejects();
}

#[test]
fn v8_rejects_source_documents_and_scripts() {
    for name in ["x.js", "page.xhtml", "data.xml", "extra.css"] {
        let book = Book::new();
        book.put(
            &format!("docs/src/{name}"),
            "<img src='https://example.invalid/x.png'>",
        );
        book.put("docs/src/index.md", &format!("[asset]({name})"));
        book.rejects();
    }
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
    book.put("ok.txt", "included");
    book.put(
        "docs/src/index.md",
        "\\{{#include missing.txt}}\n\n{{ #include ../../ok.txt}}\n",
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
        "<a href='index.html'>x</a>",
        "<img src='ok.png' alt='image'>",
        "<img src='data:image/png;base64,AAAA' alt='image'>",
    ] {
        let book = Book::new();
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

#[test]
fn v9_rejects_markup_in_summary_titles() {
    for title in ["![alt](x.png)", "&lt;img src=x&gt;"] {
        let book = Book::new();
        book.put(
            "docs/src/SUMMARY.md",
            &format!("# Summary\n- [{title}](index.md)\n"),
        );
        book.rejects();
    }
}

#[test]
fn v8_rejects_unapproved_configuration() {
    for addition in [
        "\n[preprocessor.custom]\ncommand = 'evil'\n",
        "\n[output.html]\nadditional-js = ['evil.js']\n",
    ] {
        let book = Book::new();
        let config = fs::read_to_string(book.root.join("book.toml")).unwrap();
        book.put("book.toml", &(config + addition));
        book.rejects();
    }
    let book = Book::new();
    book.put("theme/index.hbs", "theme");
    book.rejects();
}

#[test]
fn v8_rejects_non_raster_data_and_playgrounds() {
    for source in [
        "<img src='data:image/svg+xml,<svg/>'>",
        "```rust,mdbook-runnable\nfn main() {}\n```",
        "<pre class='playground'>x</pre>",
    ] {
        let book = Book::new();
        book.put("docs/src/index.md", source);
        let result = book.run();
        assert!(
            !result.status.success(),
            "accepted {source}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn v8_accepts_every_allowed_raw_element_and_attribute() {
    let book = Book::new();
    book.put("docs/src/index.md", "# Start\n\n<a id='a' title='link' href='index.html'>link</a> <img id='i' title='image' src='data:image/png;base64,AAAA' alt='image'> <br id='b' title='break'> <em id='e' title='em'>em</em> <strong id='s' title='strong'>strong</strong> <code id='c' title='code'>code</code> <kbd id='k' title='key'>key</kbd> <sub id='u' title='sub'>sub</sub> <sup id='p' title='sup'>sup</sup>\n");
    let result = book.run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
