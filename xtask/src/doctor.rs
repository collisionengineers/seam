//! `cargo xtask doctor`: this machine against the table "What must be on the
//! machine" in plans/02.

use std::io::ErrorKind;
use std::path::Path;

use crate::parse::{self, UserNamespaces};
use crate::system::{self, TOOLS};

/// The oldest git accepted. The plans name no minimum; this one is from 2023.
const GIT_MINIMUM: (u32, u32) = (2, 40);

/// Under this much memory, builds have to be capped (plans/02).
const ROOMY_MEMORY_KIB: u64 = 16 * 1024 * 1024;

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
    pub detail: String,
    /// The command that fixes it, when something is not there.
    pub fix: Option<String>,
}

fn item(name: impl Into<String>, need: Need, found: Found, fix: impl Into<String>) -> Item {
    let (status, detail, fix) = match (found, need) {
        (Found::Yes(detail), _) => (Status::Ok, detail, None),
        (Found::No(detail), Need::Now) => (Status::Missing, detail, Some(fix.into())),
        (Found::No(detail), Need::Later(when)) => (
            Status::Later,
            format!("{detail}; needed {when}"),
            Some(fix.into()),
        ),
        (Found::Unknown(detail), _) => (Status::Unknown, detail, None),
    };
    Item {
        name: name.into(),
        status,
        detail,
        fix,
    }
}

/// Prints the report; an error when something required is missing.
pub fn run() -> Result<(), String> {
    let items = items()?;
    for item in &items {
        print(item);
    }
    let missing = items
        .iter()
        .filter(|item| item.status == Status::Missing)
        .count();
    if missing == 0 {
        println!("\nNothing required is missing.");
        Ok(())
    } else {
        Err(format!("{missing} required item(s) missing"))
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
            Need::Now,
            Found::Unknown("only checked on Linux".into()),
            "",
        ));
    }
    git(&mut items);
    cargo_tools(&mut items);
    if cfg!(target_os = "linux") {
        kernel(&mut items);
        memory(&mut items);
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
    let listed = |list: Option<&str>, there: &dyn Fn(&str) -> bool| match list {
        Some(list) if there(list) => Found::Yes("installed".into()),
        Some(_) => Found::No("not installed".into()),
        None => Found::Unknown("rustup did not answer".into()),
    };

    let toolchains = rustup(&["toolchain", "list"]);
    items.push(item(
        format!("toolchain {channel}"),
        Need::Now,
        listed(toolchains.as_deref(), &|list| {
            parse::has_toolchain(list, channel)
        }),
        "rustup toolchain install",
    ));

    let components = rustup(&["component", "list", "--installed", "--toolchain", channel]);
    for component in &pin.components {
        items.push(item(
            component.clone(),
            Need::Now,
            listed(components.as_deref(), &|list| {
                parse::has_component(list, component)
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
        listed(toolchains.as_deref(), &|list| {
            parse::has_toolchain(list, "nightly")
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
            apt(package),
        ));
    }
    if !system::mold_applies() {
        return;
    }
    for name in ["mold", "clang"] {
        items.push(item(
            name,
            Need::Now,
            version_of(name, "--version"),
            apt(name),
        ));
    }
    let enabled = if system::mold_enabled() {
        Found::Yes(".cargo/local.toml".into())
    } else {
        Found::No("this checkout does not link with mold".into())
    };
    items.push(item(
        "mold for dev builds",
        Need::Now,
        enabled,
        "cargo xtask setup",
    ));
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
    items.push(item("git", Need::Now, found, apt("git")));
}

fn cargo_tools(items: &mut Vec<Item>) {
    for tool in TOOLS {
        let found = match tool.installed_version() {
            Some(version) if version == tool.version => Found::Yes(version),
            Some(version) => Found::No(format!("{version}, pinned is {}", tool.version)),
            None => Found::No("not installed".into()),
        };
        items.push(item(tool.name, Need::Now, found, "cargo xtask setup"));
    }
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
    let total = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| parse::mem_total_kib(&text));
    let found = match total {
        None => Found::Unknown("/proc/meminfo is not readable".into()),
        Some(kib) => {
            let tenths = kib * 10 / (1024 * 1024);
            let note = if kib < ROOMY_MEMORY_KIB {
                ": under 16 GB, build with CARGO_BUILD_JOBS=4 or fewer"
            } else {
                ""
            };
            Found::Yes(format!("{}.{} GB{note}", tenths / 10, tenths % 10))
        }
    };
    items.push(item("memory", Need::Now, found, ""));
}

/// The rest of the table: nothing builds against these yet.
fn later_programs(items: &mut Vec<Item>) {
    items.push(item(
        "cmake",
        Need::Later("only if the aws-lc crypto backend is chosen"),
        version_of("cmake", "--version"),
        apt("cmake"),
    ));
    items.push(item(
        "/dev/net/tun",
        Need::Later("for the mesh's IP mode (after version 1)"),
        exists("/dev/net/tun"),
        "sudo modprobe tun",
    ));
    for (program, argument, package) in [("tmux", "-V", "tmux"), ("ssh", "-V", "openssh-client")] {
        items.push(item(
            program,
            Need::Later("for the interop tests"),
            version_of(program, argument),
            apt(package),
        ));
    }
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

fn apt(package: &str) -> String {
    format!("sudo apt-get install -y {package}")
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

        let unknown = item("c", Need::Now, Found::Unknown("?".into()), "get c");
        assert_eq!(unknown.status, Status::Unknown);
        assert_eq!(unknown.fix, None);
    }
}
