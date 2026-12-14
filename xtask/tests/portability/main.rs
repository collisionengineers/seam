//! The source check invoked by `cargo xtask check` and its offline fixtures.

mod macros;
mod names;
#[cfg(test)]
mod rulings;
mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use names::{Dependencies, Index};
use source::{ModuleFile, Rule};

const EXCEPTIONS: &str = ".cargo/portability-exceptions.txt";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
    src_path: PathBuf,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    rename: Option<String>,
    kind: Option<String>,
    source: Option<String>,
    path: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Violation {
    file: String,
    line: usize,
    column: usize,
    rule: Rule,
    api: String,
}

struct Exception<'a> {
    date: &'a str,
    issue: &'a str,
    rule: Rule,
    api: &'a str,
    count: usize,
    path: &'a str,
    reason: String,
}

impl Exception<'_> {
    fn covers(&self, violation: &Violation) -> bool {
        self.rule == violation.rule && self.api == violation.api && self.path == violation.file
    }
}

fn exceptions(contents: &str) -> Result<Vec<Exception<'_>>, String> {
    let mut entries = Vec::new();
    let mut keys = BTreeSet::new();
    for (index, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let invalid = || {
            format!(
                "{EXCEPTIONS}:{}: expected date, issue, rule, exact API[@count], source file and reason",
                index + 1
            )
        };
        let date = fields.next().ok_or_else(invalid)?;
        let issue = fields.next().ok_or_else(invalid)?;
        let rule = fields
            .next()
            .and_then(|name| Rule::ALL.into_iter().find(|rule| rule.name() == name))
            .ok_or_else(invalid)?;
        let api = fields.next().ok_or_else(invalid)?;
        let (api, count) = match api.split_once('@') {
            Some((api, count)) => (api, count.parse::<usize>().map_err(|_| invalid())?),
            None => (api, 1),
        };
        let path = fields.next().ok_or_else(invalid)?;
        let reason = fields.collect::<Vec<_>>().join(" ");
        if !valid_date(date)
            || !issue
                .strip_prefix('#')
                .is_some_and(|issue| issue.parse::<u64>().is_ok_and(|n| n > 0))
            || !valid_api(rule, api)
            || count == 0
            || !(path.ends_with(".rs")
                || (api.starts_with("workspace-member::")
                    && (path == "Cargo.toml" || path.ends_with("/Cargo.toml"))))
            || path.contains(['\\', ':'])
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || reason.is_empty()
            || !keys.insert((path, rule, api))
        {
            return Err(invalid());
        }
        entries.push(Exception {
            date,
            issue,
            rule,
            api,
            count,
            path,
            reason,
        });
    }
    Ok(entries)
}

fn valid_api(rule: Rule, api: &str) -> bool {
    let parts: Vec<_> = api.split("::").collect();
    let identifier = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .next()
                .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    };
    match (rule, parts.as_slice()) {
        (Rule::CannotCheck, ["macro", name]) => identifier(name),
        (Rule::CannotCheck, ["workspace-member", name]) => identifier(&name.replace('-', "_")),
        (Rule::CannotCheck, _) => false,
        (Rule::FixedShell, [shell]) => source::is_shell(shell),
        (Rule::Os, ["extern-block"])
        | (Rule::Fork, ["pre_exec" | "before_exec"])
        | (
            Rule::Os,
            [
                "attribute",
                "link" | "link_name" | "no_mangle" | "export_name",
            ],
        ) => true,
        (Rule::Os, _) if source::has_os_module(&parts) => parts.iter().copied().all(identifier),
        (_, _) => parts.iter().copied().all(identifier) && source::path_rule(&parts) == Some(rule),
    }
}
fn valid_date(date: &str) -> bool {
    let [year, month, day] = date.split('-').collect::<Vec<_>>()[..] else {
        return false;
    };
    year.len() == 4
        && year.as_bytes().iter().all(u8::is_ascii_digit)
        && month.len() == 2
        && month.parse::<u8>().is_ok_and(|m| (1..=12).contains(&m))
        && day.len() == 2
        && day.parse::<u8>().is_ok_and(|d| (1..=31).contains(&d))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn metadata(root: &Path) -> Result<Metadata, String> {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--offline",
            "--no-deps",
        ])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo metadata: {error}"))
}

type Members = BTreeMap<PathBuf, String>;

fn first_party_members(root: &Path, metadata: &Metadata) -> Result<Members, String> {
    metadata
        .packages
        .iter()
        .map(|package| {
            let manifest = canonical(&package.manifest_path)?;
            relative(root, &manifest)?;
            let library = package
                .targets
                .iter()
                .find(|target| {
                    target.kind.iter().any(|kind| {
                        matches!(kind.as_str(), "lib" | "rlib" | "dylib" | "proc-macro")
                    })
                })
                .map_or(package.name.as_str(), |target| &target.name)
                .replace('-', "_");
            Ok((manifest, library))
        })
        .collect()
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize()
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .map_err(|_| format!("workspace file is outside the checkout: {}", path.display()))
}

fn dependency_aliases(package: &Package, members: &Members) -> (Dependencies, BTreeSet<String>) {
    let mut aliases = Dependencies::new();
    let mut workspace_crates = BTreeSet::from([package.name.replace('-', "_")]);
    workspace_crates.extend(members.get(&package.manifest_path).cloned());
    for dependency in &package.dependencies {
        let library = dependency
            .path
            .as_ref()
            .and_then(|path| canonical(&path.join("Cargo.toml")).ok())
            .and_then(|manifest| members.get(&manifest));
        let name = dependency.name.replace('-', "_");
        if library.is_some() {
            workspace_crates.insert(name.clone());
        }
        let alias = dependency
            .rename
            .as_ref()
            .or(library)
            .unwrap_or(&dependency.name)
            .replace('-', "_");
        aliases.entry(alias).or_default().insert(name);
    }
    (aliases, workspace_crates)
}

fn reviewed_dependency(dependency: &Dependency, members: &Members, package: &str) -> bool {
    if let Some(path) = &dependency.path {
        return canonical(&path.join("Cargo.toml"))
            .is_ok_and(|manifest| members.contains_key(&manifest));
    }
    if dependency.source.as_deref() != Some("registry+https://github.com/rust-lang/crates.io-index")
    {
        return false;
    }
    matches!(
        dependency.name.as_str(),
        "crc"
            | "futures-channel"
            | "lz4_flex"
            | "regex"
            | "schemars"
            | "serde"
            | "serde_json"
            | "sha2"
            | "thiserror"
            | "tokio"
            | "unicode-segmentation"
            | "unicode-width"
    ) || (package == "xtask"
        && matches!(
            dependency.name.as_str(),
            "html5gum" | "percent-encoding" | "pulldown-cmark" | "tempfile"
        ))
        || (dependency.kind.as_deref() == Some("dev")
            && matches!(
                dependency.name.as_str(),
                "proc-macro2" | "proptest" | "regex" | "syn" | "tempfile"
            ))
}

fn scan_dependencies(
    root: &Path,
    package: &Package,
    members: &Members,
) -> Result<BTreeSet<Violation>, String> {
    let mut violations = BTreeSet::new();
    let manifest = relative(root, &canonical(&package.manifest_path)?)?;
    for dependency in &package.dependencies {
        if package.name != "seam-sys" && !reviewed_dependency(dependency, members, &package.name) {
            violations.insert(Violation {
                file: manifest.clone(),
                line: 1,
                column: 0,
                rule: Rule::CannotCheck,
                api: format!("unreviewed dependency {}", dependency.name),
            });
        }
    }
    Ok(violations)
}

fn scan_package(
    root: &Path,
    package: &Package,
    members: &Members,
) -> Result<BTreeSet<Violation>, String> {
    let manifest = canonical(&package.manifest_path)?;
    let (aliases, workspace_crates) = dependency_aliases(package, members);
    let mut violations = BTreeSet::new();
    let mut scanned = false;
    for target in &package.targets {
        if target
            .kind
            .iter()
            .any(|kind| matches!(kind.as_str(), "test" | "bench"))
        {
            continue;
        }
        let mut index = Index::new();
        let mut pending = vec![(
            ModuleFile {
                file: target.src_path.clone(),
                directory: target.src_path.parent().unwrap_or(root).to_path_buf(),
                module: Vec::new(),
            },
            Vec::new(),
        )];
        let mut visited = BTreeSet::new();
        let mut files = Vec::new();
        while let Some((file, mut ancestors)) = pending.pop() {
            let path = canonical(&file.file)?;
            let file_name = relative(root, &path)?;
            let owner = path
                .ancestors()
                .skip(1)
                .map(|directory| directory.join("Cargo.toml"))
                .find(|candidate| candidate.is_file());
            if owner.as_ref() != Some(&manifest) {
                return Err(format!(
                    "{file_name}: source is outside its package {}",
                    package.name
                ));
            }
            if ancestors.contains(&path) {
                return Err(format!("{file_name}: cannot check a recursive module path"));
            }
            if !visited.insert((path.clone(), file.directory.clone(), file.module.clone())) {
                continue;
            }
            let parsed = syn::parse_file(&read(&path)?)
                .map_err(|error| format!("{file_name}:{}: {error}", error.span().start().line))?;
            scanned |= !source::cfg_test_only(&parsed.attrs);
            ancestors.push(path);
            let children = source::index_file(
                &parsed,
                &file.file,
                &file.directory,
                &file.module,
                &mut index,
            );
            pending.extend(children.into_iter().map(|child| (child, ancestors.clone())));
            files.push((file_name, parsed, file.module));
        }
        for (file, parsed, module) in files {
            violations.extend(
                source::scan_indexed(
                    &parsed,
                    module,
                    &index,
                    &aliases,
                    &workspace_crates,
                    package.name == "seam-sys",
                )
                .into_iter()
                .map(|finding| Violation {
                    file: file.clone(),
                    line: finding.line,
                    column: finding.column,
                    rule: finding.rule,
                    api: finding.api,
                }),
            );
        }
    }
    if !scanned {
        violations.insert(Violation {
            file: relative(root, &manifest)?,
            line: 1,
            column: 0,
            rule: Rule::CannotCheck,
            api: format!("workspace-member::{}", package.name),
        });
    }
    Ok(violations)
}

fn verdict(violations: &BTreeSet<Violation>, exceptions: &[Exception<'_>]) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut covered = BTreeSet::new();
    for entry in exceptions {
        let matches: Vec<_> = violations
            .iter()
            .filter(|violation| entry.covers(violation))
            .collect();
        println!(
            "portability exception {} {} {} {}@{} {}. {}",
            entry.date,
            entry.issue,
            entry.rule.name(),
            entry.api,
            entry.count,
            entry.path,
            entry.reason
        );
        match matches.len() {
            0 => errors.push(format!(
                "{EXCEPTIONS}: remove unused {} exception for {} ({})",
                entry.rule.name(),
                entry.path,
                entry.issue
            )),
            count if count == entry.count => covered.extend(matches),
            count => errors.push(format!(
                "{EXCEPTIONS}: {} {} in {} matches {count} uses, expected {}",
                entry.rule.name(),
                entry.api,
                entry.path,
                entry.count
            )),
        }
    }
    for violation in violations {
        if !covered.contains(violation) {
            errors.push(format!(
                "{}:{}: {}: {}. {}",
                violation.file,
                violation.line,
                violation.rule.name(),
                violation.api,
                violation.rule.guidance()
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn check_workspace() -> Result<(), String> {
    let root = canonical(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?;
    let contents = read(&root.join(EXCEPTIONS))?;
    let exceptions = exceptions(&contents)?;
    let metadata = metadata(&root)?;
    let members = first_party_members(&root, &metadata)?;
    let mut violations = BTreeSet::new();
    for package in &metadata.packages {
        violations.extend(scan_dependencies(&root, package, &members)?);
        violations.extend(scan_package(&root, package, &members)?);
    }
    verdict(&violations, &exceptions)
}

#[test]
#[ignore = "cargo xtask check runs the checkout scan with visible exception output"]
fn workspace_portability() {
    if let Err(error) = check_workspace() {
        panic!("{error}");
    }
}

#[test]
fn an_exception_only_covers_its_named_file_and_rule() {
    let entries =
        exceptions("2026-12-07 #52 os-api std::fs crates/seam-store/src/files.rs journal adapter")
            .unwrap();
    let allowed = Violation {
        file: "crates/seam-store/src/files.rs".into(),
        line: 1,
        column: 0,
        rule: Rule::Os,
        api: "std::fs".into(),
    };
    assert!(verdict(&BTreeSet::from([allowed]), &entries).is_ok());
    let wrong_file = Violation {
        file: "crates/seam-store/src/extra.rs".into(),
        line: 1,
        column: 0,
        rule: Rule::Os,
        api: "std::fs".into(),
    };
    let wrong_rule = Violation {
        file: "crates/seam-store/src/files.rs".into(),
        line: 1,
        column: 0,
        rule: Rule::Fork,
        api: "libc::fork".into(),
    };
    let wrong_api = Violation {
        file: "crates/seam-store/src/files.rs".into(),
        line: 2,
        column: 0,
        rule: Rule::Os,
        api: "libc::open".into(),
    };
    let errors = verdict(
        &BTreeSet::from([wrong_file, wrong_rule, wrong_api]),
        &entries,
    )
    .unwrap_err();
    assert!(errors.contains("extra.rs:1: os-api"));
    assert!(errors.contains("files.rs:1: fork"));
    assert!(errors.contains("files.rs:2: os-api: libc::open"));
    assert!(errors.contains("remove unused"));
}

#[cfg(test)]
mod regression {
    use super::*;

    pub(super) struct Checkout(pub PathBuf);

    impl Checkout {
        pub(super) fn new() -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};

            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = std::env::temp_dir().join(format!(
                "seam-portability-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(canonical(&root).unwrap())
        }

        pub(super) fn file(&self, path: &str, contents: &str) -> PathBuf {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, contents).unwrap();
            path
        }

        pub(super) fn package(&self, name: &str, lib: &str) -> Package {
            Package {
                name: name.into(),
                manifest_path: self.file(&format!("crates/{name}/Cargo.toml"), ""),
                targets: vec![Target {
                    name: name.replace('-', "_"),
                    kind: vec!["lib".into()],
                    src_path: self.file(&format!("crates/{name}/src/lib.rs"), lib),
                }],
                dependencies: Vec::new(),
            }
        }
    }

    impl Drop for Checkout {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn resolves_imports_from_out_of_line_modules_in_every_cfg() {
        let root = Checkout::new();
        let package = root.package(
            "seam-fixture",
            r#"
            #[cfg_attr(unix, path = "unix.rs")]
            #[cfg_attr(windows, path = "windows.rs")]
            mod files;
            use std as host;
            mod other;
        "#,
        );
        root.file(
            "crates/seam-fixture/src/unix.rs",
            "pub(crate) use std::fs as read_api;",
        );
        root.file(
            "crates/seam-fixture/src/windows.rs",
            "pub(crate) use core as read_api;",
        );
        root.file(
            "crates/seam-fixture/src/other.rs",
            r#"
            fn call() {
                crate::files::read_api::read("x");
                super::host::path::Path::new("x");
            }
        "#,
        );
        let violations = scan_package(&root.0, &package, &Members::new()).unwrap();
        let entries = exceptions(
            "2026-12-07 #33 os-api std::fs crates/seam-fixture/src/unix.rs narrow fixture",
        )
        .unwrap();
        let errors = verdict(&violations, &entries).unwrap_err();
        assert!(errors.contains("unix.rs:1: cannot-check: restricted re-export std::fs"));
        assert!(errors.contains("other.rs:3: os-api: std::fs::read"));
        assert!(errors.contains("other.rs:4: native-path: std::path::Path::new"));
    }

    #[test]
    fn workspace_members_come_from_metadata() {
        let root = Checkout::new();
        let package = root.package("seam-fixture", "");
        let manifest = package.manifest_path.clone();
        let metadata = Metadata {
            packages: vec![package],
        };
        root.file("crates/nested/unlisted/Cargo.toml", "[package]");
        assert_eq!(
            first_party_members(&root.0, &metadata).unwrap(),
            Members::from([(manifest, "seam_fixture".into())])
        );
    }

    #[test]
    fn rejects_unknown_dependencies_and_preserves_target_renames() {
        let root = Checkout::new();
        let mut package = root.package("seam-fixture", r#"fn run() { selected::fs::read("x"); }"#);
        package.dependencies = serde_json::from_str(r#"[
            {"name":"tokio","rename":"selected","source":"registry+https://github.com/rust-lang/crates.io-index"},
            {"name":"serde","rename":"selected","source":"registry+https://github.com/rust-lang/crates.io-index"},
            {"name":"unknown-os-api","source":"registry+https://github.com/rust-lang/crates.io-index"},
            {"name":"crc","source":"git+https://example.invalid/crc"},
            {"name":"tempfile","kind":"dev","source":"registry+https://github.com/rust-lang/crates.io-index"}
        ]"#).unwrap();
        let source = scan_package(&root.0, &package, &Members::new()).unwrap();
        assert!(
            source
                .iter()
                .any(|violation| violation.api == "tokio::fs::read")
        );
        let manifest = scan_dependencies(&root.0, &package, &Members::new()).unwrap();
        assert_eq!(
            manifest
                .iter()
                .map(|violation| violation.api.as_str())
                .collect::<Vec<_>>(),
            [
                "unreviewed dependency crc",
                "unreviewed dependency unknown-os-api"
            ]
        );
    }

    #[test]
    fn reviewed_book_dependencies_still_require_a_reviewed_source() {
        let root = Checkout::new();
        let mut package = root.package("xtask", "");
        for name in ["html5gum", "percent-encoding", "pulldown-cmark", "tempfile"] {
            for source in [
                "git+https://example.invalid/source",
                "registry+https://github.com/rust-lang/crates.io-index",
            ] {
                package.dependencies =
                    serde_json::from_str(&format!(r#"[{{"name":"{name}","source":"{source}"}}]"#))
                        .unwrap();
                let violations = scan_dependencies(&root.0, &package, &Members::new()).unwrap();
                assert_eq!(
                    violations.is_empty(),
                    source.starts_with("registry+"),
                    "{name} {source}"
                );
            }
            let path = root.file(&format!("vendor/{name}/Cargo.toml"), "");
            package.dependencies = serde_json::from_value(serde_json::json!([{
                "name": name,
                "path": path.parent().unwrap()
            }]))
            .unwrap();
            assert!(
                !scan_dependencies(&root.0, &package, &Members::new())
                    .unwrap()
                    .is_empty(),
                "{name} path"
            );
            package.name = "other-package".into();
            package.dependencies = serde_json::from_str(&format!(r#"[{{"name":"{name}","source":"registry+https://github.com/rust-lang/crates.io-index"}}]"#)).unwrap();
            assert!(
                !scan_dependencies(&root.0, &package, &Members::new())
                    .unwrap()
                    .is_empty(),
                "{name} normal dependency of another package"
            );
            package.name = "xtask".into();
        }
    }

    #[test]
    fn exceptions_reject_broad_paths_and_apis() {
        for scope in [
            "os-api std:: crates/seam-store/src/files.rs",
            "os-api std crates/seam-store/src/files.rs",
            "os-api s crates/seam-store/src/files.rs",
            "os-api std::fs crates/",
            "os-api std::fs@0 crates/seam-store/src/files.rs",
            "cannot-check include crates/seam-store/src/files.rs",
        ] {
            assert!(
                exceptions(&format!("2026-12-07 #52 {scope} fixture")).is_err(),
                "{scope}"
            );
        }
        let entries = exceptions("2026-12-07 #52 os-api std::fs fixture.rs fixture").unwrap();
        let other_api = Violation {
            file: "fixture.rs".into(),
            line: 1,
            column: 0,
            rule: Rule::Os,
            api: "std::fs::read".into(),
        };
        assert!(!entries[0].covers(&other_api));
    }

    #[test]
    fn counted_exceptions_reject_an_extra_use_on_the_same_line() {
        let root = Checkout::new();
        let package = root.package(
            "seam-fixture",
            r#"
            fn name() { std::path::PathBuf::new(); std::path::PathBuf::new(); }
        "#,
        );
        let violations = scan_package(&root.0, &package, &Members::new()).unwrap();
        let reason = "fixture";
        let exact = "2026-12-07 #33 native-path std::path::PathBuf::new";
        let file = "crates/seam-fixture/src/lib.rs";
        let two = format!("{exact}@2 {file} {reason}");
        assert!(verdict(&violations, &exceptions(&two).unwrap()).is_ok());
        let one = format!("{exact} {file} {reason}");
        assert!(
            verdict(&violations, &exceptions(&one).unwrap())
                .unwrap_err()
                .contains("matches 2 uses, expected 1")
        );
    }

    #[test]
    fn a_dependency_macro_exception_is_by_name_and_file() {
        let root = Checkout::new();
        let package = root.package("seam-fixture", "serde_json::emit!(one);");
        let before = scan_package(&root.0, &package, &Members::new()).unwrap();
        let entries = exceptions("2026-12-07 #33 cannot-check macro::emit crates/seam-fixture/src/lib.rs reviewed fixture").unwrap();
        assert!(verdict(&before, &entries).is_ok());
        root.file("crates/seam-fixture/src/lib.rs", "serde_json::emit!(two);");
        let after = scan_package(&root.0, &package, &Members::new()).unwrap();
        assert!(verdict(&after, &entries).is_ok());
        root.file("crates/seam-fixture/src/lib.rs", "serde_json::other!(two);");
        let after = scan_package(&root.0, &package, &Members::new()).unwrap();
        assert!(
            verdict(&after, &entries)
                .unwrap_err()
                .contains("cannot-check: macro::other")
        );
    }

    #[test]
    fn windows_ci_lints_the_portable_workspace_with_warnings_denied() {
        let workflow = include_str!("../../../.github/workflows/check.yml");
        let windows = workflow
            .split_once("\n  windows:\n")
            .unwrap()
            .1
            .split_once("\n  musl:\n")
            .unwrap()
            .0;
        assert!(windows.lines().any(|line| {
            line.trim() == "run: cargo clippy --workspace --exclude xtask --all-targets --locked -- -D warnings"
        }));
    }
}
