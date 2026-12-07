//! The pinned cargo tools. CI keys its tool cache on this file.

/// A cargo tool `cargo xtask setup` installs.
pub struct Tool {
    /// Crate and program name.
    pub name: &'static str,
    /// The exact version installed.
    pub version: &'static str,
}

/// The book builder, checked on crates.io on 2026-12-07.
pub const MDBOOK: Tool = Tool {
    name: "mdbook",
    version: "0.5.4",
};

/// Tools installed by `cargo xtask setup`. The rest of the list in plans/02 is
/// added by the issue that first needs each one.
pub const TOOLS: &[Tool] = &[
    MDBOOK,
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
    Tool {
        name: "sccache",
        version: "0.21.0",
    },
];

impl Tool {
    /// The name cargo knows it by: `nextest` for `cargo-nextest`.
    pub fn subcommand(&self) -> &'static str {
        self.name.trim_start_matches("cargo-")
    }

    /// The version installed now, if any.
    pub fn installed_version(&self) -> Option<String> {
        let text = if self.name.starts_with("cargo-") {
            crate::system::output(crate::system::cargo().args([self.subcommand(), "--version"]))
        } else {
            crate::system::output(crate::system::command(self.name).arg("--version"))
        }?;
        crate::parse::tool_version(&text).map(str::to_owned)
    }
}
