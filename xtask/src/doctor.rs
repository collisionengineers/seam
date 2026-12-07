//! `cargo xtask doctor`: this machine against the table "What must be on the
//! machine" in plans/02.

use std::io::ErrorKind;
use std::path::Path;

use crate::parse::{self, UserNamespaces};
use crate::system;
use crate::tools::{SCCACHE, TOOLS, Tool, cache_install};

/// The oldest git accepted. The plans name no minimum; this one is from 2023.
const GIT_MINIMUM: (u32, u32) = (2, 40);

/// What was found out about one thing.
enum Found {
    Yes(String),
    No(String),
    Unknown(String),
}

/// When the thing is needed.
#[derive(Clone, Copy)]
enum Need {
    Now,
    Later(&'static str),
}

/// How a line is reported.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Ok,
    Missing,
    Unknown,
    Later,
}

/// One line of the report.
pub struct Item {
    pub name: String,
    pub status: Status,
    /// Needed now, not by a later milestone.
    pub required: bool,
    pub detail: String,
    /// The command that fixes it, when something is not there.
    pub fix: Option<String>,
}

impl Item {
    /// Whether this line makes doctor fail: missing, or required and not known.
    pub fn fails(&self) -> bool {
        self.status == Status::Missing || (self.status == Status::Unknown && self.required)
    }
}

fn item(name: impl Into<String>, need: Need, found: Found, fix: impl Into<String>) -> Item {
    let required = matches!(need, Need::Now);
    let fix = Some(fix.into()).filter(|fix| !fix.is_empty());
    let (status, detail, fix) = match (found, need) {
        (Found::Yes(detail), _) => (Status::Ok, detail, None),
        (Found::No(detail), Need::Now) => (Status::Missing, detail, fix),
        (Found::No(detail), Need::Later(when)) => {
            (Status::Later, format!("{detail}; needed {when}"), fix)
        }
        (Found::Unknown(detail), Need::Now) => (
            Status::Unknown,
            format!("{detail}; required, so this fails"),
            fix,
        ),
        (Found::Unknown(detail), Need::Later(_)) => (Status::Unknown, detail, None),
    };
    Item {
        name: name.into(),
        status,
        required,
        detail,
        fix,
    }
}

/// Prints the report; an error when something required is missing or unknown.
pub fn run() -> Result<(), String> {
    let items = items()?;
    for item in &items {
        print(item);
    }
    verdict(&items)?;
    println!("\nNothing required is missing.");
    Ok(())
}

fn verdict(items: &[Item]) -> Result<(), String> {
    let count = |status| {
        items
            .iter()
            .filter(|item| item.fails() && item.status == status)
            .count()
    };
    let mut failures = Vec::new();
    let missing = count(Status::Missing);
    if missing > 0 {
        failures.push(format!("{missing} required item(s) missing"));
    }
    let unknown = count(Status::Unknown);
    if unknown > 0 {
        failures.push(format!("{unknown} required item(s) could not be checked"));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(", "))
    }
}

/// Prints one line, and the fix under it.
pub fn print(item: &Item) {
    let status = match item.status {
        Status::Ok => "ok",
        Status::Missing => "missing",
        Status::Unknown => "cannot tell",
        Status::Later => "later",
    };
    println!("{status:<12} {:<26} {}", item.name, item.detail);
    if let Some(fix) = &item.fix {
        println!("{:<12} fix: {fix}", "");
    }
}

/// Every check, in the order of the table.
pub fn items() -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    rust(&mut items)?;
    if cfg!(target_os = "linux") {
        linux_programs(&mut items);
    } else {
        items.push(item(
            "system programs",
            Need::Later("on Linux"),
            Found::Unknown("only checked on Linux".into()),
            "",
        ));
    }
    git(&mut items);
    cargo_tools(&mut items);
    if cfg!(target_os = "linux") {
        kernel(&mut items);
        memory(&mut items);
    }
    jobs_cap(&mut items);
    if cfg!(target_os = "linux") {
        later_programs(&mut items);
    }
    Ok(items)
}

/// rustup, the pinned toolchain, its components and targets.
fn rust(items: &mut Vec<Item>) -> Result<(), String> {
    let path = system::root().join("rust-toolchain.toml");
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let pin = parse::pin(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let channel = &pin.channel;

    items.push(item(
        "rustup",
        Need::Now,
        version_of("rustup", "--version"),
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
    ));

    let rustup = |args: &[&str]| system::output(system::command("rustup").args(args));
    let rustc = system::output(system::command("rustc").arg("-vV"));
    let host = rustc.as_deref().and_then(parse::host);
    let listed = |list: Option<&str>, there: &dyn Fn(&str) -> bool| match list {
        Some(list) if there(list) => Found::Yes("installed".into()),
        Some(_) => Found::No("not installed".into()),
        None => Found::Unknown("rustup did not answer".into()),
    };
    // Names with the host triple in them need `rustc` to say which it is.
    let listed_for_host = |list: Option<&str>, there: &dyn Fn(&str, &str) -> bool| match host {
        Some(host) => listed(list, &|list| there(list, host)),
        None => Found::Unknown("rustc did not name its host".into()),
    };

    let toolchains = rustup(&["toolchain", "list"]);
    items.push(item(
        format!("toolchain {channel}"),
        Need::Now,
        listed_for_host(toolchains.as_deref(), &|list, host| {
            parse::has_toolchain(list, channel, host)
        }),
        "rustup toolchain install",
    ));

    let components = rustup(&["component", "list", "--installed", "--toolchain", channel]);
    for component in &pin.components {
        items.push(item(
            component.clone(),
            Need::Now,
            listed_for_host(components.as_deref(), &|list, host| {
                parse::has_component(list, component, host)
            }),
            format!("rustup component add --toolchain {channel} {component}"),
        ));
    }

    let targets = rustup(&["target", "list", "--installed", "--toolchain", channel]);
    let has_target = |target: &str| {
        listed(targets.as_deref(), &|list| {
            list.lines().any(|l| l == target)
        })
    };
    for target in &pin.targets {
        items.push(item(
            target.clone(),
            Need::Now,
            has_target(target),
            format!("rustup target add --toolchain {channel} {target}"),
        ));
    }

    let windows = "x86_64-pc-windows-msvc";
    items.push(item(
        windows,
        Need::Later("for the desktop app (M6)"),
        has_target(windows),
        format!("rustup target add --toolchain {channel} {windows}"),
    ));
    items.push(item(
        "toolchain nightly",
        Need::Later("for fuzzing"),
        listed_for_host(toolchains.as_deref(), &|list, host| {
            parse::has_toolchain(list, "nightly", host)
        }),
        "rustup toolchain install nightly",
    ));
    Ok(())
}

fn linux_programs(items: &mut Vec<Item>) {
    let programs = [
        ("musl-gcc", "musl-gcc", "musl-tools", Need::Now),
        ("C compiler (cc)", "cc", "build-essential", Need::Now),
        (
            "make",
            "make",
            "build-essential",
            Need::Later("for the first crate with C inside"),
        ),
        ("pkg-config", "pkg-config", "pkg-config", Need::Now),
    ];
    for (name, program, package, need) in programs {
        items.push(item(
            name,
            need,
            version_of(program, "--version"),
            install(package),
        ));
    }
    if !system::mold_applies() {
        return;
    }
    let mut here = true;
    for name in ["mold", "clang"] {
        let found = version_of(name, "--version");
        here &= matches!(found, Found::Yes(_));
        items.push(item(name, Need::Now, found, install(name)));
    }
    // Either variable, even empty, replaces the `rustflags` of every config file.
    let overridden = ["CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS"]
        .into_iter()
        .find(|name| std::env::var_os(name).is_some());
    let (found, fix) = match overridden {
        Some(name) => (
            Found::No(format!(
                "{name} is set: it replaces the flags in .cargo/, mold included"
            )),
            format!("unset {name}"),
        ),
        None if system::mold_enabled() => (Found::Yes(".cargo/local.toml".into()), String::new()),
        None => (
            Found::No("this checkout does not link with mold".into()),
            if here {
                "cargo xtask setup".into()
            } else {
                "install mold and clang (above), then `cargo xtask setup`".into()
            },
        ),
    };
    items.push(item("mold for dev builds", Need::Now, found, fix));
}

fn git(items: &mut Vec<Item>) {
    let (major, minor) = GIT_MINIMUM;
    let found = match system::output(system::command("git").arg("--version")) {
        None => Found::No("not found".into()),
        Some(text) => match parse::git_version(&text) {
            None => Found::Unknown(format!("unreadable version: {}", text.trim())),
            Some(version) if version >= GIT_MINIMUM => Found::Yes(text.trim().into()),
            Some(_) => Found::No(format!("{}, older than {major}.{minor}", text.trim())),
        },
    };
    items.push(item("git", Need::Now, found, install("git")));
}

fn cargo_tools(items: &mut Vec<Item>) {
    let has_cc = system::has_c_compiler();
    items.extend(
        TOOLS
            .iter()
            .map(|tool| cargo_tool(tool, has_cc, tool.installed_version())),
    );
}

fn cargo_tool(tool: &Tool, has_cc: bool, version: Option<String>) -> Item {
    if let Err(reason) = cache_install(tool, has_cc) {
        let detail = if version.as_deref() == Some(tool.version) {
            format!("{} available, installation {reason}", tool.version)
        } else {
            reason.to_owned()
        };
        return item(
            tool.name,
            Need::Later("when C is available"),
            Found::Yes(detail),
            "",
        );
    }
    let need = if tool.name == SCCACHE.name {
        Need::Later("only to enable the optional compiler cache")
    } else {
        Need::Now
    };
    let found = match version {
        Some(version) if version == tool.version => Found::Yes(version),
        Some(version) => Found::No(format!("{version}, pinned is {}", tool.version)),
        None => Found::No("not installed".into()),
    };
    item(tool.name, need, found, "cargo xtask setup")
}

/// The kernel features the sandbox is built on.
fn kernel(items: &mut Vec<Item>) {
    let need = Need::Later("for the sandbox (M2)");
    let read = |path: &str| std::fs::read_to_string(path).ok();

    let (found, fix) = match parse::user_namespaces(
        read("/proc/sys/user/max_user_namespaces").as_deref(),
        read("/proc/sys/kernel/unprivileged_userns_clone").as_deref(),
        read("/proc/sys/kernel/apparmor_restrict_unprivileged_userns").as_deref(),
    ) {
        UserNamespaces::Available => (Found::Yes("available".into()), ""),
        UserNamespaces::Blocked { reason, fix } => (Found::No(reason.into()), fix),
        UserNamespaces::Unknown => (Found::Unknown("/proc/sys is not readable".into()), ""),
    };
    items.push(item("user namespaces", need, found, fix));

    let found = match read("/sys/kernel/security/lsm") {
        Some(list) if parse::has_lsm(&list, "landlock") => Found::Yes("enabled".into()),
        Some(_) => Found::No("not among the kernel's security modules".into()),
        None => Found::Unknown("/sys/kernel/security/lsm is not readable".into()),
    };
    items.push(item(
        "Landlock",
        need,
        found,
        "boot a 5.13+ kernel with `landlock` in its `lsm=` parameter",
    ));

    items.push(item(
        "seccomp",
        need,
        exists("/proc/sys/kernel/seccomp/actions_avail"),
        "boot a kernel built with CONFIG_SECCOMP_FILTER",
    ));
    items.push(item(
        "cgroup v2",
        need,
        exists("/sys/fs/cgroup/cgroup.controllers"),
        "boot with the kernel parameter systemd.unified_cgroup_hierarchy=1",
    ));
}

fn memory(items: &mut Vec<Item>) {
    let found = match system::memory_kib() {
        None => Found::Unknown("/proc/meminfo is not readable".into()),
        Some(kib) => {
            let tenths = kib * 10 / (1024 * 1024);
            let note = if system::needs_jobs_cap(kib) {
                ": under 16 GB"
            } else {
                ""
            };
            Found::Yes(format!("{}.{} GB{note}", tenths / 10, tenths % 10))
        }
    };
    // A fact to report, not a requirement.
    items.push(item("memory", Need::Later("to size builds"), found, ""));
}

/// The cap on build jobs in force, which a machine under 16 GB must have.
fn jobs_cap(items: &mut Vec<Item>) {
    items.push(jobs_item(
        system::jobs_cap(&system::root()),
        system::memory_kib(),
    ));
}

fn jobs_item(setting: Result<Option<(String, String)>, String>, memory: Option<u64>) -> Item {
    let small = memory.map(system::needs_jobs_cap);
    let mut fix = "cargo xtask setup";
    let (need, found) = match (setting, small) {
        (Err(error), _) => {
            fix = "edit the named Cargo configuration and rerun cargo xtask doctor";
            (Need::Now, Found::No(error))
        }
        (Ok(Some((jobs, source))), Some(true)) if !system::within_jobs_cap(&jobs) => {
            if source == system::JOBS_ENV {
                fix = system::JOBS_ENV_FIX;
            }
            (
                Need::Now,
                Found::No(format!(
                    "{jobs}, from {source}; need 1 to {} below 16 GiB",
                    system::JOBS_CAP
                )),
            )
        }
        (Ok(Some((jobs, source))), _) => (Need::Now, Found::Yes(format!("{jobs}, from {source}"))),
        (Ok(None), Some(true)) => (Need::Now, Found::No("none, and under 16 GiB".into())),
        (Ok(None), Some(false)) => (
            Need::Now,
            Found::Yes("none; not needed with 16 GiB or more".into()),
        ),
        (Ok(None), None) => (
            Need::Later("to size builds"),
            Found::Unknown("memory is not known".into()),
        ),
    };
    item("build jobs cap", need, found, fix)
}

/// The rest of the table: nothing builds against these yet.
fn later_programs(items: &mut Vec<Item>) {
    items.push(item(
        "cmake",
        Need::Later("only if the aws-lc crypto backend is chosen"),
        version_of("cmake", "--version"),
        install("cmake"),
    ));
    items.push(item(
        "/dev/net/tun",
        Need::Later("for the mesh's IP mode (after version 1)"),
        exists("/dev/net/tun"),
        "sudo modprobe tun",
    ));
    let interop = Need::Later("for the interop tests");
    for (program, argument, package) in [("tmux", "-V", "tmux"), ("ssh", "-V", "openssh-client")] {
        items.push(item(
            program,
            interop,
            version_of(program, argument),
            install(package),
        ));
    }
    // Not on an ordinary user's PATH.
    items.push(item(
        "sshd",
        interop,
        exists("/usr/sbin/sshd"),
        install("openssh-server"),
    ));
    items.push(item(
        "tailscale",
        interop,
        version_of("tailscale", "version"),
        "curl -fsSL https://tailscale.com/install.sh | sh",
    ));
}

/// Whether the program runs, with the first line it says about itself.
fn version_of(program: &str, argument: &str) -> Found {
    match system::command(program).arg(argument).output() {
        Ok(output) if output.status.success() => {
            // `ssh -V` writes to standard error.
            let text = if output.stdout.is_empty() {
                output.stderr
            } else {
                output.stdout
            };
            let text = String::from_utf8_lossy(&text);
            Found::Yes(text.lines().next().unwrap_or_default().trim().to_owned())
        }
        Ok(output) => Found::Unknown(format!("`{program} {argument}`: {}", output.status)),
        Err(error) if error.kind() == ErrorKind::NotFound => Found::No("not found".into()),
        Err(error) => Found::Unknown(error.to_string()),
    }
}

fn exists(path: &str) -> Found {
    match Path::new(path).try_exists() {
        Ok(true) => Found::Yes("present".into()),
        Ok(false) => Found::No(format!("no {path}")),
        Err(error) => Found::Unknown(format!("{path}: {error}")),
    }
}

/// How to install a system package here.
fn install(package: &str) -> String {
    if Path::new("/usr/bin/apt-get").exists() {
        format!("sudo apt-get install -y {package}")
    } else {
        format!("install `{package}` with this system's package manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_thing_needed_now_is_a_failure() {
        let now = item("a", Need::Now, Found::No("gone".into()), "get a");
        assert_eq!(now.status, Status::Missing);
        assert_eq!(now.fix.as_deref(), Some("get a"));

        let later = item("b", Need::Later("(M2)"), Found::No("gone".into()), "get b");
        assert_eq!(later.status, Status::Later);
        assert_eq!(later.detail, "gone; needed (M2)");

        assert!(now.fails());
        assert!(!later.fails());
        assert_eq!(
            verdict(&[now, later]).unwrap_err(),
            "1 required item(s) missing"
        );
    }

    #[test]
    fn a_required_thing_that_cannot_be_checked_is_a_failure() {
        let unknown = item("c", Need::Now, Found::Unknown("?".into()), "get c");
        assert_eq!(unknown.status, Status::Unknown);
        assert_eq!(unknown.fix.as_deref(), Some("get c"));
        assert_eq!(
            verdict(&[unknown]).unwrap_err(),
            "1 required item(s) could not be checked"
        );

        let optional = item("d", Need::Later("(M2)"), Found::Unknown("?".into()), "");
        assert!(verdict(&[optional]).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_fails_cannot_be_told() {
        assert!(matches!(
            version_of("false", "--version"),
            Found::Unknown(_)
        ));
        assert!(matches!(
            version_of("no-such-program", "--version"),
            Found::No(_)
        ));
    }
}

#[cfg(test)]
mod jobs_and_cache_tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn doctor_reports_a_quoted_numeric_jobs_value_as_wrong() {
        let setting = Config::parse("build.jobs = \"2\"\n")
            .unwrap()
            .jobs()
            .map(|jobs| jobs.map(|jobs| (jobs, ".cargo/local.toml".into())));
        let report = jobs_item(setting, Some(12 * 1024 * 1024));
        assert!(report.fails());
        assert!(report.detail.contains("build.jobs must be an integer"));
    }

    #[test]
    fn doctor_names_the_environment_override_and_command_to_fix_it() {
        let report = jobs_item(
            Ok(Some(("8".into(), system::JOBS_ENV.into()))),
            Some(12 * 1024 * 1024),
        );
        assert!(report.fails());
        assert!(report.detail.contains("CARGO_BUILD_JOBS"));
        assert_eq!(report.fix.as_deref(), Some("export CARGO_BUILD_JOBS=4"));
    }

    #[test]
    fn doctor_reports_both_optional_cache_cases() {
        let skipped = cargo_tool(&SCCACHE, false, None);
        assert!(!skipped.fails());
        assert!(skipped.detail.contains("no C compiler for bundled zstd"));
        let missing = cargo_tool(&SCCACHE, true, None);
        assert!(!missing.fails());
        assert_eq!(missing.fix.as_deref(), Some("cargo xtask setup"));
    }
}
