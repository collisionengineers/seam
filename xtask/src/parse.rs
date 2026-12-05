//! Reading the text doctor gets from programs, `/proc` and `rust-toolchain.toml`.
//! Pure functions, so they are tested with fixed strings.

/// The toolchain the repository pins.
#[derive(Debug, PartialEq, Eq)]
pub struct Pin {
    pub channel: String,
    pub components: Vec<String>,
    pub targets: Vec<String>,
}

/// Reads `rust-toolchain.toml`.
pub fn pin(text: &str) -> Result<Pin, String> {
    let table: toml::Table = text.parse().map_err(|error| format!("{error}"))?;
    let toolchain = table
        .get("toolchain")
        .and_then(toml::Value::as_table)
        .ok_or("no [toolchain] table")?;
    let channel = toolchain
        .get("channel")
        .and_then(toml::Value::as_str)
        .ok_or("no toolchain.channel")?
        .to_owned();
    let list = |key: &str| -> Vec<String> {
        toolchain
            .get(key)
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    Ok(Pin {
        channel,
        components: list("components"),
        targets: list("targets"),
    })
}

/// Whether `rustup toolchain list` has the channel.
pub fn has_toolchain(list: &str, channel: &str) -> bool {
    list.lines()
        .filter_map(|line| line.split_whitespace().next())
        .any(|name| has_name(name, channel))
}

/// Whether `rustup component list --installed` has the component, which it prints
/// with or without the host triple after it.
pub fn has_component(list: &str, component: &str) -> bool {
    list.lines().any(|line| has_name(line.trim(), component))
}

/// `name` itself, or `name-<triple>`.
fn has_name(entry: &str, name: &str) -> bool {
    const ARCHES: [&str; 2] = ["x86_64-", "aarch64-"];
    entry.strip_prefix(name).is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix('-')
                .is_some_and(|triple| ARCHES.iter().any(|arch| triple.starts_with(arch)))
    })
}

/// Major and minor number from `git --version`.
pub fn git_version(text: &str) -> Option<(u32, u32)> {
    let version = text.trim().strip_prefix("git version ")?;
    let mut parts = version.split(['.', ' ']);
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// The version from `cargo <tool> --version`: `cargo-deny 0.22.3`.
pub fn tool_version(text: &str) -> Option<&str> {
    text.lines().next()?.split_whitespace().nth(1)
}

/// Whether a `.cargo/local.toml` includes the mold settings.
pub fn includes_mold(text: &str) -> bool {
    text.parse::<toml::Table>().is_ok_and(|table| {
        table
            .get("include")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .any(|entry| entry.as_str() == Some("mold.toml"))
    })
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

    #[test]
    fn the_repository_pin_is_read() {
        let pin = pin(include_str!("../../rust-toolchain.toml")).unwrap();
        assert!(pin.channel.starts_with("1."), "{}", pin.channel);
        assert!(pin.components.iter().any(|name| name == "clippy"));
        assert_eq!(pin.targets, ["x86_64-unknown-linux-musl"]);
    }

    #[test]
    fn a_pin_without_a_channel_is_an_error() {
        assert!(pin("[toolchain]\ncomponents = []\n").is_err());
        assert!(pin("not toml [").is_err());
    }

    #[test]
    fn toolchains_are_matched_whole() {
        let list = "stable-x86_64-unknown-linux-gnu (active, default)\n\
                    1.100.1-x86_64-unknown-linux-gnu\n";
        assert!(has_toolchain(list, "1.100.1"));
        assert!(!has_toolchain(list, "1.100"));
        assert!(!has_toolchain(list, "nightly"));
    }

    #[test]
    fn components_are_matched_with_or_without_the_triple() {
        let list = "rust-src\nclippy-x86_64-unknown-linux-gnu\n\
                    llvm-tools-aarch64-unknown-linux-gnu\n";
        assert!(has_component(list, "rust-src"));
        assert!(has_component(list, "clippy"));
        assert!(has_component(list, "llvm-tools"));
        assert!(!has_component(list, "rust"));
        assert!(!has_component(list, "rustfmt"));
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
        assert_eq!(tool_version(""), None);
    }

    #[test]
    fn mold_include() {
        assert!(includes_mold(crate::system::LOCAL_CONFIG));
        assert!(!includes_mold("# include = [\"mold.toml\"]\n"));
        assert!(!includes_mold("[build]\njobs = 4\n"));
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
