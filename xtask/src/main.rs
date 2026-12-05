//! Developer tasks of Seam, run as `cargo xtask <task>`.

mod check;
mod doctor;
mod parse;
mod setup;
mod system;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Developer tasks of the Seam workspace.
#[derive(Parser)]
#[command(name = "cargo xtask", bin_name = "cargo xtask")]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Check this machine against what building Seam needs.
    Doctor,
    /// Install the pinned cargo tools that are missing and turn on mold. Never uses sudo.
    Setup,
    /// Run what CI runs, stopping at the first failure.
    Check {
        /// Skip the documentation build and cargo-deny.
        #[arg(long)]
        fast: bool,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().task {
        Task::Doctor => doctor::run(),
        Task::Setup => setup::run(),
        Task::Check { fast } => check::run(fast),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}
