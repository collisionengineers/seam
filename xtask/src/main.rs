//! Developer tasks of Seam, run as `cargo xtask <task>`.

mod check;
mod doctor;
mod fuzz;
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
  fuzz [--seconds N] [--seed N]
                  run the fuzz targets of the framing for N seconds (600)
";

#[derive(Debug, PartialEq, Eq)]
enum Task {
    Help,
    Doctor,
    Setup,
    Check { fast: bool },
    Fuzz { seconds: u64, seed: Option<u64> },
}

/// The task the arguments ask for; `None` if they make no sense.
fn task(args: &[&str]) -> Option<Task> {
    match args {
        [] | ["help" | "--help" | "-h"] => Some(Task::Help),
        ["doctor"] => Some(Task::Doctor),
        ["setup"] => Some(Task::Setup),
        ["check"] => Some(Task::Check { fast: false }),
        ["check", "--fast"] => Some(Task::Check { fast: true }),
        ["fuzz", options @ ..] => fuzz_task(options),
        _ => None,
    }
}

fn fuzz_task(mut options: &[&str]) -> Option<Task> {
    let mut seconds = None;
    let mut seed = None;
    while let [name, value, rest @ ..] = options {
        let slot = match *name {
            "--seconds" => &mut seconds,
            "--seed" => &mut seed,
            _ => return None,
        };
        if slot.replace(value.parse().ok()?).is_some() {
            return None;
        }
        options = rest;
    }
    options.is_empty().then_some(Task::Fuzz {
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
            print!("{USAGE}");
            Ok(())
        }
        Some(Task::Doctor) => doctor::run(),
        Some(Task::Setup) => setup::run(),
        Some(Task::Check { fast }) => check::run(fast),
        Some(Task::Fuzz { seconds, seed }) => fuzz::run(seconds, seed),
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
        let fuzz = |seconds, seed| Some(Task::Fuzz { seconds, seed });
        assert_eq!(task(&["fuzz"]), fuzz(600, None));
        assert_eq!(task(&["fuzz", "--seconds", "5"]), fuzz(5, None));
        assert_eq!(
            task(&["fuzz", "--seed", "3", "--seconds", "5"]),
            fuzz(5, Some(3))
        );
        for wrong in [
            &["fuzz", "--seconds"][..],
            &["fuzz", "--seconds", "soon"],
            &["fuzz", "--seed", "1", "--seed", "2"],
            &["fuzz", "--minutes", "5"],
        ] {
            assert_eq!(task(wrong), None, "{wrong:?}");
        }
    }
}
