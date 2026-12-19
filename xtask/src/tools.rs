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
    SCCACHE,
];

/// Optional local compiler cache. Its bundled zstd requires a C compiler.
pub const SCCACHE: Tool = Tool {
    name: "sccache",
    version: "0.21.0",
};

pub const CACHE_NEEDS_CC: &str = "skipped (no C compiler for bundled zstd)";

/// Whether to install the cache, or why it is skipped.
pub fn cache_install(tool: &Tool, has_cc: bool) -> Result<(), &'static str> {
    if tool.name == SCCACHE.name && !has_cc {
        Err(CACHE_NEEDS_CC)
    } else {
        Ok(())
    }
}

impl Tool {
    pub fn is_installed(&self) -> bool {
        self.installed_version().as_deref() == Some(self.version)
    }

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
