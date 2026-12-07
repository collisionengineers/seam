//! The source check invoked by `cargo xtask check` and its offline fixtures.

mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use source::Rule;

const EXCEPTIONS: &str = ".cargo/portability-exceptions.txt";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    targets: Vec<Target>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Target {
    kind: Vec<String>,
    src_path: PathBuf,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    rename: Option<String>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Violation {
    file: String,
    line: usize,
    rule: Rule,
    api: String,
}

struct Exception<'a> {
    date: &'a str,
    issue: &'a str,
    rule: &'a str,
    api: &'a str,
    path: &'a str,
    reason: String,
}

impl Exception<'_> {
    fn covers(&self, violation: &Violation) -> bool {
        self.rule == violation.rule.name()
            && violation.api.starts_with(self.api)
            && (self.path == violation.file
                || (self.path.ends_with('/') && violation.file.starts_with(self.path)))
    }
}

fn exceptions(contents: &str) -> Result<Vec<Exception<'_>>, String> {
    let mut entries = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let invalid = || {
            format!(
                "{EXCEPTIONS}:{}: expected date, issue, rule, API prefix, path and reason",
                index + 1
            )
        };
        let date = fields.next().ok_or_else(invalid)?;
        let issue = fields.next().ok_or_else(invalid)?;
        let rule = fields.next().ok_or_else(invalid)?;
        let api = fields.next().ok_or_else(invalid)?;
        let path = fields.next().ok_or_else(invalid)?;
        let reason = fields.collect::<Vec<_>>().join(" ");
        if !valid_date(date)
            || !issue
                .strip_prefix('#')
                .is_some_and(|issue| issue.parse::<u64>().is_ok_and(|n| n > 0))
            || !Rule::ALL.iter().any(|known| known.name() == rule)
            || path.starts_with('/')
            || path.contains('\\')
            || path
                .trim_end_matches('/')
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
            || reason.is_empty()
        {
            return Err(invalid());
        }
        entries.push(Exception {
            date,
            issue,
            rule,
            api,
            path,
            reason,
        });
    }
    Ok(entries)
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

fn scan_package(root: &Path, package: &Package) -> Result<BTreeSet<Violation>, String> {
    let platform = package.name == "seam-sys";
    let aliases: BTreeMap<_, _> = package
        .dependencies
        .iter()
        .filter_map(|dep| {
            let alias = dep.rename.as_ref()?.replace('-', "_");
            Some((alias, dep.name.replace('-', "_")))
        })
        .collect();
    let mut pending: Vec<_> = package
        .targets
        .iter()
        .filter(|target| {
            !target
                .kind
                .iter()
                .any(|kind| matches!(kind.as_str(), "test" | "bench"))
        })
        .map(|target| {
            (
                target.src_path.clone(),
                target.src_path.parent().unwrap_or(root).to_path_buf(),
            )
        })
        .collect();
    let mut visited = BTreeSet::new();
    let mut violations = BTreeSet::new();
    while let Some((file, module_dir)) = pending.pop() {
        let path = file
            .canonicalize()
            .map_err(|error| format!("{}: {error}", file.display()))?;
        if !visited.insert((path.clone(), module_dir.clone())) {
            continue;
        }
        let relative = path.strip_prefix(root).map_err(|_| {
            format!(
                "workspace Rust source is outside the checkout: {}",
                path.display()
            )
        })?;
        let file_name = relative.to_string_lossy().replace('\\', "/");
        let parsed = syn::parse_file(&read(&path)?)
            .map_err(|error| format!("{file_name}:{}: {error}", error.span().start().line))?;
        let result = source::scan(&parsed, &path, &module_dir, &aliases, platform);
        pending.extend(result.modules);
        violations.extend(result.findings.into_iter().map(|finding| Violation {
            file: file_name.clone(),
            line: finding.line,
            rule: finding.rule,
            api: finding.api,
        }));
    }
    Ok(violations)
}

fn verdict(violations: &BTreeSet<Violation>, exceptions: &[Exception<'_>]) -> Result<(), String> {
    let mut errors = Vec::new();
    for violation in violations {
        if !exceptions.iter().any(|entry| entry.covers(violation)) {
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
    for entry in exceptions {
        println!(
            "portability exception {} {} {} {} {}: {}",
            entry.date, entry.issue, entry.rule, entry.api, entry.path, entry.reason
        );
        if !violations.iter().any(|violation| entry.covers(violation)) {
            errors.push(format!(
                "{EXCEPTIONS}: remove unused {} exception for {} ({})",
                entry.rule, entry.path, entry.issue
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let contents = read(&root.join(EXCEPTIONS))?;
    let exceptions = exceptions(&contents)?;
    let mut violations = BTreeSet::new();
    for package in metadata(&root)?.packages {
        violations.extend(scan_package(&root, &package)?);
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
        rule: Rule::Os,
        api: "std::fs".into(),
    };
    assert!(verdict(&BTreeSet::from([allowed]), &entries).is_ok());
    let wrong_file = Violation {
        file: "crates/seam-store/src/extra.rs".into(),
        line: 1,
        rule: Rule::Os,
        api: "std::fs".into(),
    };
    let wrong_rule = Violation {
        file: "crates/seam-store/src/files.rs".into(),
        line: 1,
        rule: Rule::Fork,
        api: "libc::fork".into(),
    };
    let wrong_api = Violation {
        file: "crates/seam-store/src/files.rs".into(),
        line: 2,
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
