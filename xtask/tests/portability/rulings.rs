//! Regression inputs from the second review of the portability scan.

use super::regression::Checkout;
use super::*;

fn scan(input: &str, platform: bool, aliases: &Dependencies) -> Vec<source::Finding> {
    let file = syn::parse_file(input).unwrap();
    let mut index = Index::new();
    let module = Vec::new();
    source::index_file(
        &file,
        Path::new("src/lib.rs"),
        Path::new("src"),
        &module,
        &mut index,
    );
    source::scan_indexed(&file, module, &index, aliases, platform)
}

#[test]
fn t2_refuses_extern_crate_declarations() {
    let input = r#"
        extern crate self as me;
        extern crate std as rt;
        extern crate core;
        use std as s;
        pub fn read() {
            let _ = ::rt::fs::read("probe");
            let _ = crate::me::s::fs::read("probe");
        }
    "#;
    for platform in [false, true] {
        let findings = scan(input, platform, &Dependencies::new());
        assert_eq!(
            findings
                .iter()
                .filter(|finding| finding.rule == Rule::CannotCheck)
                .count(),
            3
        );
    }
}

#[test]
fn t3_refuses_modules_owned_by_another_package() {
    let root = Checkout::new();
    let package = root.package(
        "seam-base",
        r#"
        #[path = "../../seam-store/src/files.rs"]
        mod stolen_files;
        pub fn read() { stolen_files::open(); }
    "#,
    );
    root.package("seam-store", "mod files;");
    root.file(
        "crates/seam-store/src/files.rs",
        "pub fn open() { std::fs::read(\"probe\"); }",
    );
    let error = scan_package(&root.0, &package).unwrap_err();
    assert!(error.contains("crates/seam-store/src/files.rs"));
    assert!(error.contains("outside its package"));
    root.file(
        "crates/seam-base/src/lib.rs",
        r#"#[path = "nested/files.rs"] mod nested;"#,
    );
    root.file("crates/seam-base/src/nested/Cargo.toml", "[package]");
    root.file("crates/seam-base/src/nested/files.rs", "");
    assert!(
        scan_package(&root.0, &package)
            .unwrap_err()
            .contains("outside its package")
    );
}

#[test]
fn t4_scans_items_with_test_like_attributes() {
    let input = r#"
        use core::prelude::v1::derive as test;
        #[test(Clone)]
        pub struct Hidden { pub native: std::path::PathBuf }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == Rule::CannotCheck && finding.line == 2)
    );
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == Rule::NativePath)
    );
    let input = r#"
        mod bench {}
        #[cfg(all(test, unix))]
        fn ordinary() { std::fs::read("probe"); }
        #[tokio::test(flavor = "multi_thread")]
        async fn attributed() { std::fs::read("probe"); }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding.rule == Rule::Os)
            .count(),
        2
    );
    assert!(findings.iter().any(|finding| {
        finding
            .api
            .contains("binding reserved test attribute name bench")
    }));
}

#[test]
fn t5_checks_qualified_hooks_and_foreign_statics() {
    let input = r#"
        use std::os::unix::process::CommandExt;
        pub unsafe fn start(cmd: &mut std::process::Command, tcmd: &mut tokio::process::Command) {
            std::process::Command::pre_exec(cmd, || Ok(()));
            std::process::Command::before_exec(cmd, || Ok(()));
            tokio::process::Command::pre_exec(tcmd, || Ok(()));
            let _ = <std::process::Command>::pre_exec;
        }
        unsafe extern "C" {
            #[link_name = "fork"]
            static FORK_SYM: u8;
            #[link_name = "\x01fork"]
            fn hidden_fork() -> i32;
        }
    "#;
    let findings = scan(input, true, &Dependencies::new());
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding.rule == Rule::Fork)
            .count(),
        5
    );
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding.rule == Rule::CannotCheck)
            .count(),
        1
    );
}

#[test]
fn t6_checks_shell_strings_in_branches_conversions_and_qualified_calls() {
    let input = r#"
        type LocalCommand = (std::process::Command);
        fn start(flag: bool) {
            let _ = <std::process::Command>::new("/bin/sh");
            let _ = LocalCommand::new("powershell.exe");
            let shell = if cfg!(windows) { "powershell.exe" } else { "/bin/sh" };
            let _ = std::process::Command::new(shell);
            let _ = std::process::Command::new(match flag { true => "/bin/bash", false => "pwsh.exe" });
            let _ = std::process::Command::new(String::from("/bin/sh"));
        }
    "#;
    for platform in [true, false] {
        assert_eq!(
            scan(input, platform, &Dependencies::new())
                .iter()
                .filter(|finding| finding.rule == Rule::FixedShell)
                .count(),
            7
        );
    }
}

#[test]
fn t7_checks_public_type_paths_and_helper_attributes() {
    let input = r#"
        #[derive(Debug, thiserror::Error)]
        #[error("{:?}", std::fs::read("nonexistent-probe"))]
        pub struct ErrorAttr;
        #[derive(serde::Deserialize)]
        pub struct SerdeAttr {
            #[serde(default = "std::process::id")]
            pub pid: u32,
        }
        #[derive(schemars::JsonSchema)]
        pub struct SchemarsAttr {
            #[schemars(with = "std::path::PathBuf", extend("x-os" = std::fs::read("nonexistent-probe").is_ok()))]
            pub path_schema: String,
        }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    for api in ["std::fs::read", "std::process::id", "std::path::PathBuf"] {
        assert!(findings.iter().any(|finding| finding.api == api), "{api}");
    }
    let input = "pub type Cmd = (std::process::Command);";
    assert!(
        scan(input, true, &Dependencies::new())
            .iter()
            .any(|finding| finding.rule == Rule::CannotCheck)
    );
    let findings = scan(
        r#"#[serde(default = "call(")] struct Unreadable;"#,
        false,
        &Dependencies::new(),
    );
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == Rule::CannotCheck)
    );
}

#[test]
fn t8_checks_os_pipe_apis() {
    let input = r#"
        pub fn pipe() -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)> {
            std::io::pipe()
        }
    "#;
    assert_eq!(
        scan(input, false, &Dependencies::new())
            .iter()
            .filter(|finding| finding.rule == Rule::Os)
            .count(),
        3
    );
    assert!(
        scan("pub use polling;", true, &Dependencies::new())
            .iter()
            .any(|finding| finding.rule == Rule::CannotCheck)
    );
}

#[test]
fn t9_scans_first_party_macro_tokens_without_an_exception() {
    let input = r#"
        macro_rules! example {
            ($value:expr) => {
                format!("{:?}", std::fs::read($value))
            };
        }
        fn run() { example!("/BIN/SH"); }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.rule)
            .collect::<Vec<_>>(),
        [Rule::Os, Rule::FixedShell]
    );
}

#[test]
fn t10_a_tools_member_without_scanned_targets_requires_an_exception() {
    let root = Checkout::new();
    let manifest = root.file("tools/rogue/Cargo.toml", "[package]");
    let source = root.file("tools/rogue/tests/check.rs", "fn main() {}");
    let package = Package {
        name: "rogue".into(),
        manifest_path: manifest,
        targets: vec![Target {
            kind: vec!["test".into()],
            src_path: source,
        }],
        dependencies: Vec::new(),
    };
    let violations = scan_package(&root.0, &package).unwrap();
    assert!(
        verdict(&violations, &[])
            .unwrap_err()
            .contains("tools/rogue/Cargo.toml")
    );
    let entries = exceptions("2026-12-07 #33 cannot-check workspace-member::rogue tools/rogue/Cargo.toml test-only fixture").unwrap();
    assert!(verdict(&violations, &entries).is_ok());
}

#[test]
fn t1_refuses_an_implicit_enclosing_macro_binding() {
    let input = r#"
        macro_rules! inherited { () => { 0 }; }
        mod nested { fn value() -> usize { inherited!() } }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, Rule::CannotCheck);
    assert_eq!(findings[0].api, "unresolved macro inherited!");
}
