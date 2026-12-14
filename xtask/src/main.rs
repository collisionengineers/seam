//! Developer tasks of Seam, run as `cargo xtask <task>`.

mod check;
mod doctor;
mod parse;
mod plans;
mod setup;
mod system;
mod tools;

use std::process::ExitCode;

const USAGE: &str = "\
Developer tasks of the Seam workspace.

Usage: cargo xtask <task>

  doctor          check this machine against what building Seam needs
  setup           install the pinned cargo tools and write .cargo/local.toml; never uses sudo
  check [--fast]  run what CI runs; --fast skips the documentation build and cargo-deny
";

#[derive(Debug, PartialEq, Eq)]
enum Task {
    Help,
    Doctor,
    Setup,
    Check { fast: bool },
}

/// The task the arguments ask for; `None` if they make no sense.
fn task(args: &[&str]) -> Option<Task> {
    match args {
        [] | ["help" | "--help" | "-h"] => Some(Task::Help),
        ["doctor"] => Some(Task::Doctor),
        ["setup"] => Some(Task::Setup),
        ["check"] => Some(Task::Check { fast: false }),
        ["check", "--fast"] => Some(Task::Check { fast: true }),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match task(&args) {
        Some(Task::Help) => {
            print!("{USAGE}");
            Ok(())
        }
        Some(Task::Doctor) => doctor::run(),
        Some(Task::Setup) => setup::run(),
        Some(Task::Check { fast }) => check::run(fast),
        None => {
            eprint!(
                "xtask: cannot make sense of `{}`\n\n{USAGE}",
                args.join(" ")
            );
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments() {
        assert_eq!(task(&[]), Some(Task::Help));
        assert_eq!(task(&["doctor"]), Some(Task::Doctor));
        assert_eq!(task(&["check"]), Some(Task::Check { fast: false }));
        assert_eq!(task(&["check", "--fast"]), Some(Task::Check { fast: true }));
        assert_eq!(task(&["check", "--quick"]), None);
        assert_eq!(task(&["deploy"]), None);
    }
}
