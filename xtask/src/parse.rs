//! Reading the text xtask gets from programs, `/proc` and a few TOML files.
//! Pure functions, so they are tested with fixed strings.
//!
//! The TOML reading is our own and small, because xtask can take no dependencies
//! (README.md): comments, `[table]` headers, `key = value`, and values that run
//! over several lines inside brackets.

/// The toolchain the repository pins.
#[derive(Debug, PartialEq, Eq)]
pub struct Pin {
    pub channel: String,
    pub components: Vec<String>,
    pub targets: Vec<String>,
}

/// One `key = value` of a TOML file.
struct Entry {
    table: String,
    key: String,
    value: String,
}

fn entries(text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut table = String::new();
    let mut open = 0;
    for line in text.lines() {
        let line = uncommented(line).trim();
        if open > 0 {
            if let Some(entry) = entries.last_mut() {
                entry.value.push_str(line);
            }
            open += depth(line);
        } else if line.starts_with('[') {
            line.trim_matches(['[', ']']).trim().clone_into(&mut table);
        } else if let Some((key, value)) = line.split_once('=') {
            open = depth(value);
            entries.push(Entry {
                table: table.clone(),
                key: key.trim().to_owned(),
                value: value.trim().to_owned(),
            });
        }
    }
    entries
}

/// The characters of a line with whether each is inside a string.
fn scan(line: &str) -> impl Iterator<Item = (usize, char, bool)> {
    let mut quote = None;
    let mut escaped = false;
    line.char_indices().map(move |(at, c)| {
        let inside = quote.is_some();
        match quote {
            Some(_) if escaped => escaped = false,
            Some('"') if c == '\\' => escaped = true,
            Some(open) if c == open => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            _ => {}
        }
        (at, c, inside)
    })
}

fn uncommented(line: &str) -> &str {
    scan(line)
        .find(|&(_, c, inside)| c == '#' && !inside)
        .map_or(line, |(at, ..)| &line[..at])
}

/// How many more brackets the text opens than it closes.
fn depth(text: &str) -> i32 {
    scan(text)
        .filter(|&(_, _, inside)| !inside)
        .map(|(_, c, _)| match c {
            '[' | '{' => 1,
            ']' | '}' => -1,
            _ => 0,
        })
        .sum()
}

/// The contents of every string in a value.
fn strings(value: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current = String::new();
    for (_, c, inside) in scan(value) {
        if !inside {
            continue;
        }
        if c == '"' || c == '\'' {
            found.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    found
}

fn value<'a>(entries: &'a [Entry], table: &str, key: &str) -> Option<&'a str> {
    entries
        .iter()
        .find(|entry| entry.table == table && entry.key == key)
        .map(|entry| entry.value.as_str())
}

/// Reads `rust-toolchain.toml`.
pub fn pin(text: &str) -> Result<Pin, String> {
    let entries = entries(text);
    let list = |key| value(&entries, "toolchain", key).map_or_else(Vec::new, strings);
    Ok(Pin {
        channel: list("channel")
            .into_iter()
            .next()
            .ok_or("no toolchain.channel")?,
        components: list("components"),
        targets: list("targets"),
    })
}

/// Whether a cargo configuration includes the mold settings, as a string or as
/// the `path` of a table.
pub fn includes_mold(config: &str) -> bool {
    value(&entries(config), "", "include")
        .is_some_and(|include| strings(include).iter().any(|path| path == "mold.toml"))
}

/// The `build.jobs` a cargo configuration sets.
pub fn jobs(config: &str) -> Option<String> {
    let entries = entries(config);
    value(&entries, "build", "jobs")
        .or_else(|| value(&entries, "", "build.jobs"))
        .map(|jobs| jobs.trim_matches(['"', '\'']).to_owned())
}

/// The configuration with the mold settings included; `None` if it already has an
/// `include`, which is not rewritten.
pub fn with_mold(config: &str) -> Option<String> {
    value(&entries(config), "", "include")
        .is_none()
        .then(|| insert_at_top(config, "include = [\"mold.toml\"]"))
}

/// Sets `build.jobs`, keeping a tighter limit and preserving other settings.
pub fn with_jobs_cap(config: &str, cap: u32) -> Option<String> {
    if value(&entries(config), "", "build").is_some() {
        return None;
    }
    let header = |line: &str| uncommented(line).trim() == "[build]";
    let mut lines: Vec<&str> = config.lines().collect();
    let mut in_build = false;
    let mut in_root = true;
    for line in &mut lines {
        let (setting, comment) = line.split_at(uncommented(line).len());
        let text = setting.trim();
        if text.starts_with('[') {
            in_build = header(line);
            in_root = false;
        }
        if let Some((key, jobs)) = text.split_once('=') {
            let key = key.trim();
            if (in_root && key == "build.jobs") || (in_build && key == "jobs") {
                if jobs
                    .trim()
                    .parse::<u32>()
                    .is_ok_and(|jobs| (1..=cap).contains(&jobs))
                {
                    return None;
                }
                let space = if comment.is_empty() { "" } else { " " };
                let replacement = format!("{key} = {cap}{space}{comment}");
                *line = &replacement;
                return Some(lines.join("\n") + "\n");
            }
        }
    }
    let Some(after) = config.lines().position(header).map(|at| at + 1) else {
        return Some(insert_at_top(config, &format!("build.jobs = {cap}")));
    };
    let setting = format!("jobs = {cap}");
    lines.insert(after, &setting);
    Some(lines.join("\n") + "\n")
}

/// Adds a top-level line under the file's leading comments.
fn insert_at_top(config: &str, line: &str) -> String {
    let mut lines: Vec<&str> = config.lines().collect();
    let at = lines
        .iter()
        .position(|line| !line.starts_with('#'))
        .unwrap_or(lines.len());
    lines.insert(at, line);
    lines.join("\n") + "\n"
}

/// The host triple from `rustc -vV`.
pub fn host(rustc: &str) -> Option<&str> {
    rustc.lines().find_map(|line| line.strip_prefix("host: "))
}

/// Whether `rustup toolchain list` has the channel for this host.
pub fn has_toolchain(list: &str, channel: &str, host: &str) -> bool {
    list.lines()
        .filter_map(|line| line.split_whitespace().next())
        .any(|name| has_name(name, channel, host))
}

/// Whether `rustup component list --installed` has the component, which it prints
/// with or without the host triple after it.
pub fn has_component(list: &str, component: &str, host: &str) -> bool {
    list.lines()
        .any(|line| has_name(line.trim(), component, host))
}

/// `name` itself, or `name-<host>`.
fn has_name(entry: &str, name: &str, host: &str) -> bool {
    entry
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.strip_prefix('-') == Some(host))
}

/// Major and minor number from `git --version`.
pub fn git_version(text: &str) -> Option<(u32, u32)> {
    let version = text.trim().strip_prefix("git version ")?;
    let mut parts = version.split(['.', ' ']);
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// A tool version, optionally prefixed with its name or a `v`.
pub fn tool_version(text: &str) -> Option<&str> {
    text.lines()
        .next()?
        .split_whitespace()
        .map(|word| word.strip_prefix('v').unwrap_or(word))
        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()))
}

/// `MemTotal` from `/proc/meminfo`, in KiB.
pub fn mem_total_kib(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    line.split_whitespace().next()?.parse().ok()
}

/// Whether `/sys/kernel/security/lsm` (comma separated) names the module.
pub fn has_lsm(list: &str, module: &str) -> bool {
    list.trim().split(',').any(|name| name == module)
}

/// Whether an unprivileged program can make and use a user namespace.
#[derive(Debug, PartialEq, Eq)]
pub enum UserNamespaces {
    Available,
    /// Why not, and the command that allows them.
    Blocked {
        reason: &'static str,
        fix: &'static str,
    },
    Unknown,
}

/// Judges the three sysctls under `/proc/sys`; `None` is a file that is not there.
pub fn user_namespaces(
    max_user_namespaces: Option<&str>,
    unprivileged_userns_clone: Option<&str>,
    apparmor_restrict: Option<&str>,
) -> UserNamespaces {
    let Some(max) = max_user_namespaces else {
        return UserNamespaces::Unknown;
    };
    if max.trim() == "0" {
        return UserNamespaces::Blocked {
            reason: "user.max_user_namespaces is 0",
            fix: "sudo sysctl -w user.max_user_namespaces=15000",
        };
    }
    // Debian's switch; absent elsewhere.
    if unprivileged_userns_clone.is_some_and(|value| value.trim() == "0") {
        return UserNamespaces::Blocked {
            reason: "kernel.unprivileged_userns_clone is 0",
            fix: "sudo sysctl -w kernel.unprivileged_userns_clone=1",
        };
    }
    // Ubuntu 23.10 on: the namespace is made, but without rights inside it.
    if apparmor_restrict.is_some_and(|value| value.trim() == "1") {
        return UserNamespaces::Blocked {
            reason: "restricted by AppArmor (lifting it applies to every program)",
            fix: "sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0",
        };
    }
    UserNamespaces::Available
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::LOCAL_HEADER;

    const HOST: &str = "x86_64-unknown-linux-gnu";

    #[test]
    fn the_repository_pin_is_read() {
        let pin = pin(include_str!("../../rust-toolchain.toml")).unwrap();
        assert!(pin.channel.starts_with("1."), "{}", pin.channel);
        assert_eq!(
            pin.components,
            [
                "rustfmt",
                "clippy",
                "rust-src",
                "rust-analyzer",
                "llvm-tools"
            ]
        );
        assert_eq!(pin.targets, ["x86_64-unknown-linux-musl"]);
    }

    #[test]
    fn a_pin_may_run_over_lines_and_carry_comments() {
        let text = "[toolchain]\nchannel = '1.2.3' # not \"9\"\ncomponents = [\n  \"a#b\", # c\n  \"d\",\n]\n";
        let pin = pin(text).unwrap();
        assert_eq!(pin.channel, "1.2.3");
        assert_eq!(pin.components, ["a#b", "d"]);
        assert!(pin.targets.is_empty());
    }

    #[test]
    fn a_pin_without_a_channel_is_an_error() {
        assert!(pin("[toolchain]\ncomponents = []\n").is_err());
        assert!(pin("channel = \"1.0\"\n").is_err());
    }

    #[test]
    fn every_alias_is_locked() {
        let config = include_str!("../../.cargo/config.toml");
        let aliases: Vec<_> = entries(config)
            .into_iter()
            .filter(|entry| entry.table == "alias")
            .collect();
        assert_eq!(aliases.len(), 2);
        for alias in aliases {
            assert!(alias.value.contains("--locked"), "{}", alias.key);
        }
    }

    #[test]
    fn mold_include_in_both_forms() {
        assert!(includes_mold("include = [\"mold.toml\"]\n"));
        assert!(includes_mold(
            "include = [{ path = \"mold.toml\", optional = true }]\n"
        ));
        assert!(includes_mold(
            "include = [\n  \"other.toml\",\n  \"mold.toml\",\n]\n"
        ));
        assert!(!includes_mold("# include = [\"mold.toml\"]\n"));
        assert!(!includes_mold("[build]\njobs = 4\n"));
    }

    #[test]
    fn build_jobs() {
        assert_eq!(jobs("[build]\njobs = 4\n").as_deref(), Some("4"));
        assert_eq!(jobs("build.jobs = 2\n").as_deref(), Some("2"));
        assert_eq!(jobs("[other]\njobs = 4\n"), None);
    }

    #[test]
    fn a_new_local_config_gets_both_settings() {
        let text = with_mold(LOCAL_HEADER).unwrap();
        let text = with_jobs_cap(&text, 4).unwrap();
        assert!(text.starts_with(LOCAL_HEADER), "{text}");
        assert!(includes_mold(&text));
        assert_eq!(jobs(&text).as_deref(), Some("4"));
    }

    #[test]
    fn what_is_in_a_local_config_is_kept() {
        let own = "[build]\nrustc-wrapper = \"w\"\n[env]\nA = \"1\"\n";
        let text = with_jobs_cap(&with_mold(own).unwrap(), 4).unwrap();
        assert_eq!(
            text,
            "include = [\"mold.toml\"]\n[build]\njobs = 4\nrustc-wrapper = \"w\"\n[env]\nA = \"1\"\n"
        );
        assert_eq!(with_mold("include = [\"mine.toml\"]\n"), None);
        assert_eq!(with_jobs_cap("[build]\njobs = 2\n", 4), None);
        assert_eq!(
            with_jobs_cap("[build]\njobs = 8 # jobs\n[target.x]\njobs = 9\n", 4).as_deref(),
            Some("[build]\njobs = 4 # jobs\n[target.x]\njobs = 9\n")
        );
        assert_eq!(
            with_jobs_cap("build.jobs = -2\n[env]\nA = \"1\"\n", 4).as_deref(),
            Some("build.jobs = 4\n[env]\nA = \"1\"\n")
        );
        assert_eq!(with_jobs_cap("build = { incremental = false }\n", 4), None);
    }

    #[test]
    fn toolchains_are_matched_whole() {
        let list = "stable-x86_64-unknown-linux-gnu (active, default)\n\
                    1.100.1-x86_64-unknown-linux-gnu\n";
        assert!(has_toolchain(list, "1.100.1", HOST));
        assert!(has_toolchain(list, "stable", HOST));
        assert!(!has_toolchain(list, "1.100", HOST));
        assert!(!has_toolchain(list, "nightly", HOST));
    }

    #[test]
    fn components_are_matched_for_any_host() {
        let host = "riscv64gc-unknown-linux-gnu";
        assert_eq!(
            super::host(&format!("rustc 1.100.1\nhost: {host}\n")),
            Some(host)
        );
        let list = "rust-src\nclippy-riscv64gc-unknown-linux-gnu\n";
        assert!(has_component(list, "rust-src", host));
        assert!(has_component(list, "clippy", host));
        assert!(!has_component(list, "clippy", HOST));
        assert!(!has_component(list, "rust", host));
    }

    #[test]
    fn git_versions() {
        assert_eq!(git_version("git version 2.43.0\n"), Some((2, 43)));
        assert_eq!(git_version("git version 2.53.0.windows.1"), Some((2, 53)));
        assert_eq!(git_version("something else"), None);
    }

    #[test]
    fn tool_versions() {
        let nextest = "cargo-nextest 0.9.152 (abc123 2026-11-30)\nrelease: 0.9.152\n";
        assert_eq!(tool_version(nextest), Some("0.9.152"));
        assert_eq!(tool_version("cargo-deny 0.22.3\n"), Some("0.22.3"));
        assert_eq!(tool_version("mdbook v0.5.4\n"), Some("0.5.4"));
        assert_eq!(tool_version("0.10.1\n"), Some("0.10.1"));
        assert_eq!(tool_version(""), None);
    }

    #[test]
    fn meminfo() {
        let text = "MemTotal:       16064988 kB\nMemFree:          765432 kB\n";
        assert_eq!(mem_total_kib(text), Some(16_064_988));
        assert_eq!(mem_total_kib("MemFree: 1 kB\n"), None);
    }

    #[test]
    fn lsm_list() {
        let text = "lockdown,capability,landlock,yama,apparmor\n";
        assert!(has_lsm(text, "landlock"));
        assert!(!has_lsm("capability,yama", "landlock"));
    }

    #[test]
    fn user_namespace_sysctls() {
        let available = user_namespaces(Some("62106\n"), Some("1\n"), Some("0\n"));
        assert_eq!(available, UserNamespaces::Available);
        assert_eq!(
            user_namespaces(Some("62106"), None, None),
            UserNamespaces::Available
        );
        assert_eq!(user_namespaces(None, None, None), UserNamespaces::Unknown);
        for blocked in [
            user_namespaces(Some("0\n"), None, None),
            user_namespaces(Some("62106"), Some("0\n"), None),
            user_namespaces(Some("62106"), Some("1"), Some("1\n")),
        ] {
            assert!(
                matches!(blocked, UserNamespaces::Blocked { .. }),
                "{blocked:?}"
            );
        }
    }
}
