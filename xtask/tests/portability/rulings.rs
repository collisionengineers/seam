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
    source::scan_indexed(&file, module, &index, aliases, &BTreeSet::new(), platform)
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
    let error = scan_package(&root.0, &package, &Members::new()).unwrap_err();
    assert!(error.contains("crates/seam-store/src/files.rs"));
    assert!(error.contains("outside its package"));
    root.file(
        "crates/seam-base/src/lib.rs",
        r#"#[path = "nested/files.rs"] mod nested;"#,
    );
    root.file("crates/seam-base/src/nested/Cargo.toml", "[package]");
    root.file("crates/seam-base/src/nested/files.rs", "");
    assert!(
        scan_package(&root.0, &package, &Members::new())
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
    assert!(findings.is_empty());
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
            name: "check".into(),
            kind: vec!["test".into()],
            src_path: source,
        }],
        dependencies: Vec::new(),
    };
    let violations = scan_package(&root.0, &package, &Members::new()).unwrap();
    assert!(
        verdict(&violations, &[])
            .unwrap_err()
            .contains("tools/rogue/Cargo.toml")
    );
    let entries = exceptions("2026-12-07 #33 cannot-check workspace-member::rogue tools/rogue/Cargo.toml test-only fixture").unwrap();
    assert!(verdict(&violations, &entries).is_ok());
}

#[test]
fn u1_checks_tokens_through_an_implicit_first_party_binding() {
    let input = r#"
        macro_rules! inherited { ($value:expr) => { $value }; }
        mod nested { fn value() { inherited!(std::fs::read("probe")); } }
        #[macro_use]
        mod helpers { macro_rules! imported { ($value:expr) => { $value }; } }
        fn direct() { imported!(std::env::var("HOME")); }
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.rule, finding.api.as_str()))
            .collect::<Vec<_>>(),
        [(Rule::Os, "std::fs::read"), (Rule::Os, "std::env::var")]
    );
}

#[test]
fn u1_workspace_macros_need_no_exception_and_their_tokens_are_checked() {
    let root = Checkout::new();
    let producer = root.package(
        "seam-fixture",
        r#"
        mod definitions {
            #[macro_export]
            macro_rules! object_id { ($arg:expr) => { $arg }; }
            #[macro_export]
            macro_rules! route { ($arg:expr) => { $crate::object_id!($arg) }; }
        }
        "#,
    );
    let mut consumer = root.package(
        "seam-consumer",
        r#"
        use fixture_alias::object_id as imported;
        fn good() {
            fixture_alias::object_id!("ses");
            imported!("ses");
            fixture_alias::route!("ses");
        }
        "#,
    );
    consumer.dependencies.push(Dependency {
        name: producer.name.clone(),
        rename: Some("fixture_alias".into()),
        kind: None,
        source: None,
        path: Some(producer.manifest_path.parent().unwrap().to_path_buf()),
    });
    let members = Members::from([
        (producer.manifest_path.clone(), "fixture_library".into()),
        (consumer.manifest_path.clone(), "seam_consumer".into()),
    ]);
    assert!(
        scan_package(&root.0, &producer, &members)
            .unwrap()
            .is_empty()
    );
    assert!(
        scan_package(&root.0, &consumer, &members)
            .unwrap()
            .is_empty()
    );
    root.file(
        "crates/seam-consumer/src/lib.rs",
        r#"
        use fixture_alias::object_id as imported;
        fn check() {
            fixture_alias::object_id!(std::fs::read("probe"));
            imported!(b"/bin/sh");
        }
        "#,
    );
    let findings = scan_package(&root.0, &consumer, &members).unwrap();
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.rule)
            .collect::<Vec<_>>(),
        [Rule::Os, Rule::FixedShell]
    );

    root.file(
        "crates/seam-fixture/src/lib.rs",
        r#"
        #[macro_export]
        macro_rules! object_id { ($arg:expr) => { std::fs::read($arg) }; }
    "#,
    );
    let findings = scan_package(&root.0, &producer, &members).unwrap();
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.api.as_str())
            .collect::<Vec<_>>(),
        ["std::fs::read"]
    );
    consumer.dependencies[0].rename = None;
    root.file(
        "crates/seam-consumer/src/lib.rs",
        r#"
        fn good() { fixture_library::object_id!("ses"); }
    "#,
    );
    assert!(
        scan_package(&root.0, &consumer, &members)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn u2_attributes_accept_portable_tokens_and_check_restricted_ones() {
    let portable = r#"
        #[derive(Debug, thiserror::Error)]
        pub enum E { #[error("io")] Io { #[source] inner: Box<dyn core::error::Error> } }
        #[rustfmt::skip] pub const TABLE: [u8; 2] = [1, 2];
        #[cold] fn rare() {}
        #[derive(serde::Serialize, serde::Deserialize)]
        #[serde(tag = "type", content = "data")]
        pub enum Msg { A { #[serde(alias = "b", alias = "system")] a: u8 }, #[serde(skip_serializing)] C }
        #[derive(schemars::JsonSchema)]
        pub struct S { #[schemars(description = "x")] pub a: u8 }
        #[diagnostic::on_unimplemented(message = "x")] pub trait T {}
        #[tokio::main] async fn start() {}
    "#;
    let dependencies = ["serde", "schemars", "thiserror", "tokio"]
        .into_iter()
        .map(|name| (name.to_owned(), BTreeSet::from([name.to_owned()])))
        .collect();
    let findings = scan(portable, false, &dependencies);
    assert!(
        findings.is_empty(),
        "{:?}",
        findings
            .iter()
            .map(|finding| &finding.api)
            .collect::<Vec<_>>()
    );

    let restricted = r##"
        #[serde(an_unknown_key = "std::fs::read")]
        #[schemars(an_unknown_key = std::env::var("HOME"))]
        #[rustfmt::some_tool_attribute(std::process::id, r#"CMD.EXE"#)]
        struct Example;
    "##;
    let findings = scan(restricted, false, &dependencies);
    for api in [
        "std::fs::read",
        "std::env::var",
        "std::process::id",
        "cmd.exe",
    ] {
        assert!(findings.iter().any(|finding| finding.api == api), "{api}");
    }
}

#[test]
fn u2_dependency_attribute_macros_and_derives_take_named_exceptions() {
    let root = Checkout::new();
    let mut package = root.package(
        "seam-consumer",
        r#"
        use tokio::unreviewed_attr as renamed;
        #[renamed]
        #[derive(serde::UnreviewedDerive)]
        pub struct Example;
    "#,
    );
    package.dependencies.push(Dependency {
        name: "tokio".into(),
        rename: None,
        kind: None,
        source: None,
        path: None,
    });
    let findings = scan_package(&root.0, &package, &Members::new()).unwrap();
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.api.as_str())
            .collect::<Vec<_>>(),
        ["macro::unreviewed_attr", "macro::UnreviewedDerive"]
    );
    let entries = exceptions(
        "2026-12-14 #33 cannot-check macro::unreviewed_attr crates/seam-consumer/src/lib.rs fixture\n\
         2026-12-14 #33 cannot-check macro::UnreviewedDerive crates/seam-consumer/src/lib.rs fixture",
    ).unwrap();
    assert!(verdict(&findings, &entries).is_ok());
}

#[test]
fn u3_checks_os_module_segments_in_dependencies_and_the_standard_crates() {
    let input = r#"
        #[cfg(unix)] use tokio_alias::io::unix::AsyncFd;
        use core::os::linux::SomeType;
        use alloc::some::wasi;
        use dependency::module::fd::Owned;
        mod local { pub mod windows { pub struct Portable; } }
        use local::windows::Portable;
    "#;
    let dependencies = Dependencies::from([
        ("tokio_alias".into(), BTreeSet::from(["tokio".into()])),
        ("dependency".into(), BTreeSet::from(["dependency".into()])),
    ]);
    let findings = scan(input, false, &dependencies);
    assert_eq!(
        findings
            .iter()
            .map(|finding| finding.api.as_str())
            .collect::<Vec<_>>(),
        [
            "tokio::io::unix::AsyncFd",
            "core::os::linux::SomeType",
            "alloc::some::wasi",
            "dependency::module::fd::Owned"
        ]
    );
}

#[test]
fn u4_checks_shell_literals_in_every_string_representation() {
    let input = r##"
        macro_rules! take { ($program:expr) => { $program }; }
        fn run() {
            let _ = "/bin/sh";
            let _ = r#"CMD.EXE"#;
            let _ = b"ba\x73h";
            let _ = br#"pwsh.exe"#;
            let _ = c"/bin/sh";
            let _ = cr#"powershell.exe"#;
            let _ = b"\xffsh";
            let _ = b"sh\0";
            let _ = take!(br#"PWsh"#);
            let _ = take!(c"cmd");
        }
    "##;
    for platform in [false, true] {
        assert_eq!(
            scan(input, platform, &Dependencies::new())
                .iter()
                .filter(|finding| finding.rule == Rule::FixedShell)
                .count(),
            9
        );
    }
}

#[test]
fn u5_checks_daemon_and_implicit_shell_symbols() {
    let input = r#"
        fn start() {
            libc::daemon(0, 0);
            nix::unistd::daemon(false, false);
            libc::system(c"ls".as_ptr());
            libc::popen(c"ls".as_ptr(), c"r".as_ptr());
            libc::wordexp();
        }
        unsafe extern "C" {
            fn daemon();
            fn system();
            #[link_name = "popen"]
            fn process();
            #[link_name = "wordexp"]
            static ADDRESS: u8;
        }
    "#;
    for platform in [false, true] {
        let findings = scan(input, platform, &Dependencies::new());
        assert_eq!(
            findings
                .iter()
                .filter(|finding| finding.rule == Rule::Fork)
                .count(),
            3
        );
        assert_eq!(
            findings
                .iter()
                .filter(|finding| finding.rule == Rule::FixedShell)
                .count(),
            6
        );
    }
}

#[test]
fn u6_checks_foreign_blocks_and_link_attributes_inside_tokens() {
    let input = r#"
        macro_rules! bind {
            () => {
                #[link(name = "probe")]
                unsafe extern "C" {
                    #[link_name = "getpid"]
                    fn process_id() -> i32;
                }
                #[unsafe(no_mangle)]
                pub fn exported() {}
                #[cfg_attr(unix, unsafe(export_name = "another"))]
                pub fn another() {}
            };
        }
        bind!();
    "#;
    let findings = scan(input, false, &Dependencies::new());
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding.rule == Rule::Os)
            .count(),
        5
    );
    assert!(scan(input, true, &Dependencies::new()).is_empty());
}

#[test]
fn u9_accepts_first_party_names_shared_with_libc_symbols() {
    let input = r#"
        pub struct Request { pub system: String }
        pub fn build(system: String) -> Request { Request { system } }
        pub fn run(daemon: bool) -> bool { daemon }

        impl Request {
            fn popen(&self) -> &str { &self.system }
        }

        fn fork() -> bool { true }
        fn inspect(request: Request) {
            let wordexp = request.popen();
            let _ = (wordexp, fork());
        }
    "#;
    assert!(scan(input, false, &Dependencies::new()).is_empty());

    let under_glob = r#"
        use libc::*;
        fn system() {}
        fn first_party(daemon: bool) -> bool {
            system();
            daemon
        }
    "#;
    let findings = scan(under_glob, true, &Dependencies::new());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].api, "glob import libc::*");
    assert_eq!(findings[0].rule, Rule::CannotCheck);
}

#[test]
fn u9_finds_system_by_ffi_origin_in_seam_sys() {
    for (input, expected) in [
        (
            r#"fn call() { libc::system(c"ls".as_ptr()); }"#,
            &["libc::system"][..],
        ),
        (
            r#"use libc::system; fn call() { system(c"ls".as_ptr()); }"#,
            &["libc::system", "libc::system"],
        ),
        (
            r#"use libc::*; fn call() { system(c"ls".as_ptr()); }"#,
            &["libc::system"],
        ),
        (
            r#"use libc::system as launch; fn call() { launch(c"ls".as_ptr()); }"#,
            &["libc::system", "libc::system"],
        ),
        (
            r#"use libc as ffi; fn call() { use ffi::*; system(c"ls".as_ptr()); }"#,
            &["libc::system"],
        ),
        (
            r#"unsafe extern "C" { fn system(command: *const i8) -> i32; }"#,
            &["system"],
        ),
        (
            r#"unsafe extern "C" { #[link_name = "system"] fn shell(); }"#,
            &["system"],
        ),
    ] {
        let findings = scan(input, true, &Dependencies::new());
        let symbols: Vec<_> = findings
            .iter()
            .filter(|finding| finding.rule == Rule::FixedShell)
            .map(|finding| finding.api.as_str())
            .collect();
        assert_eq!(symbols, expected, "{input}");
    }
}
