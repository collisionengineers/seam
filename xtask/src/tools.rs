//! The pinned cargo tools. CI keys its tool cache on this file.

/// A cargo tool `cargo xtask setup` installs.
pub struct Tool {
    /// Crate and program name, `cargo-<subcommand>`.
    pub name: &'static str,
    /// The exact version installed.
    pub version: &'static str,
}

/// Checked on crates.io on 2026-12-06. The rest of the list in plans/02 is added
/// by the issue that first needs each one.
pub const TOOLS: &[Tool] = &[
    Tool {
        name: "cargo-nextest",
        version: "0.9.152",
    },
    Tool {
        name: "cargo-deny",
        version: "0.22.3",
    },
    Tool {
        name: "cargo-machete",
        version: "0.10.1",
    },
];

impl Tool {
    /// The name cargo knows it by: `nextest` for `cargo-nextest`.
    pub fn subcommand(&self) -> &'static str {
        self.name.trim_start_matches("cargo-")
    }

    /// The version installed now, if any.
    pub fn installed_version(&self) -> Option<String> {
        let text =
            crate::system::output(crate::system::cargo().args([self.subcommand(), "--version"]))?;
        crate::parse::tool_version(&text).map(str::to_owned)
    }
}
