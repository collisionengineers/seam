//! Developer tasks of Seam, run as `cargo xtask <task>`.

mod check;
#[cfg(feature = "book")]
mod docs;
#[cfg(not(feature = "book"))]
mod docs {
    pub const HELP: &str = include_str!("docs-help.txt");
    pub fn run() -> Result<(), String> {
        Err("documentation support is disabled in the bootstrap build".into())
    }
}
mod doctor;
mod fuzz;
mod parse;
mod plans;
#[cfg(feature = "book")]
mod schema;
#[cfg(not(feature = "book"))]
mod schema {
    pub fn run() -> Result<(), String> {
        Err("schema generation is disabled in the bootstrap build".into())
    }
    pub fn check() -> Result<(), String> {
        run()
    }
}
mod setup;
mod system;
mod tools;

use std::{num::NonZeroU64, process::ExitCode};

const USAGE: &str = "\
Developer tasks of the Seam workspace.

Usage: cargo xtask <task>

  doctor          check this machine against what building Seam needs
  setup           install the pinned cargo tools and write .cargo/local.toml; never uses sudo
  schema [--check]
                  write the protocol's JSON Schemas and reference pages; --check fails if they are stale
  check [--fast]  run what CI runs; --fast skips the documentation build and cargo-deny
  fuzz [--target NAME] [--seconds N] [--seed N]
                  run each fuzz target for a positive number of seconds (600): proto, vt_parser
";

#[derive(Debug, PartialEq, Eq)]
enum Task {
    Help,
    Doctor,
    Docs,
    Setup,
    Schema {
        check: bool,
    },
    Check {
        fast: bool,
    },
    Fuzz {
        target: Option<String>,
        seconds: u64,
        seed: Option<u64>,
    },
}

/// The task the arguments ask for; `None` if they make no sense.
fn task(args: &[&str]) -> Option<Task> {
    match args {
        [] | ["help" | "--help" | "-h"] => Some(Task::Help),
        ["doctor"] => Some(Task::Doctor),
        ["docs"] => Some(Task::Docs),
        ["setup"] => Some(Task::Setup),
        ["schema"] => Some(Task::Schema { check: false }),
        ["schema", "--check"] => Some(Task::Schema { check: true }),
        ["check"] => Some(Task::Check { fast: false }),
        ["check", "--fast"] => Some(Task::Check { fast: true }),
        ["fuzz", options @ ..] => fuzz_task(options),
        _ => None,
    }
}

fn fuzz_task(mut options: &[&str]) -> Option<Task> {
    let mut target = None;
    let mut seconds = None;
    let mut seed = None;
    while let [name, value, rest @ ..] = options {
        match *name {
            "--target" => {
                if target.replace(value.to_string()).is_some() {
                    return None;
                }
            }
            "--seconds" => {
                let duration = value.parse::<NonZeroU64>().ok()?;
                if seconds.replace(duration.get()).is_some() {
                    return None;
                }
            }
            "--seed" => {
                if seed.replace(value.parse().ok()?).is_some() {
                    return None;
                }
            }
            _ => return None,
        }
        options = rest;
    }
    options.is_empty().then_some(Task::Fuzz {
        target,
        seconds: seconds.unwrap_or(fuzz::DEFAULT_SECONDS),
        seed,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match task(&args) {
        Some(Task::Help) => {
            print!("{USAGE}{}", docs::HELP);
            Ok(())
        }
        Some(Task::Doctor) => doctor::run(),
        Some(Task::Docs) => docs::run(),
        Some(Task::Setup) => setup::run(),
        Some(Task::Schema { check: false }) => schema::run(),
        Some(Task::Schema { check: true }) => schema::check(),
        Some(Task::Check { fast }) => check::run(fast),
        Some(Task::Fuzz {
            target,
            seconds,
            seed,
        }) => fuzz::run(target.as_deref(), seconds, seed),
        None => {
            eprint!(
                "xtask: cannot make sense of `{}`\n\n{USAGE}{}",
                args.join(" "),
                docs::HELP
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
        assert_eq!(task(&["docs"]), Some(Task::Docs));
        assert_eq!(task(&["schema"]), Some(Task::Schema { check: false }));
        assert_eq!(
            task(&["schema", "--check"]),
            Some(Task::Schema { check: true })
        );
        assert_eq!(task(&["schema", "--now"]), None);
        assert_eq!(task(&["check"]), Some(Task::Check { fast: false }));
        assert_eq!(task(&["check", "--fast"]), Some(Task::Check { fast: true }));
        assert_eq!(task(&["check", "--quick"]), None);
        assert_eq!(task(&["deploy"]), None);
        let fuzz = |target: Option<&str>, seconds, seed| {
            Some(Task::Fuzz {
                target: target.map(str::to_owned),
                seconds,
                seed,
            })
        };
        assert_eq!(task(&["fuzz"]), fuzz(None, 600, None));
        assert_eq!(task(&["fuzz", "--seconds", "5"]), fuzz(None, 5, None));
        assert_eq!(
            task(&["fuzz", "--seed", "3", "--seconds", "5"]),
            fuzz(None, 5, Some(3))
        );
        assert_eq!(
            task(&[
                "fuzz",
                "--target",
                "vt_parser",
                "--seed",
                "3",
                "--seconds",
                "5"
            ]),
            fuzz(Some("vt_parser"), 5, Some(3))
        );
        for wrong in [
            &["fuzz", "--seconds"][..],
            &["fuzz", "--seconds", "soon"],
            &["fuzz", "--seed", "1", "--seed", "2"],
            &["fuzz", "--target"],
            &["fuzz", "--target", "a", "--target", "b"],
            &["fuzz", "--minutes", "5"],
        ] {
            assert_eq!(task(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn fuzz_rejects_a_zero_duration() {
        assert_eq!(task(&["fuzz", "--seconds", "0"]), None);
    }
}
