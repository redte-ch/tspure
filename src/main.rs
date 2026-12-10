use std::process::ExitCode;

use tspure::core::command::{Command, HELP, parse_command};
use tspure::core::report::{Verdict, render, verdict};
use tspure::core::subset::find_violations;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_command(&args) {
        Command::ShowHelp => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Command::Check { file } => check(&file),
        Command::Unrecognised => {
            println!("{HELP}");
            ExitCode::FAILURE
        }
    }
}

fn check(file: &str) -> ExitCode {
    let source = match std::fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{file}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let outcome = verdict(find_violations(&source));
    print!("{}", render(&outcome));
    match outcome {
        Verdict::Accepted => ExitCode::SUCCESS,
        Verdict::InvalidSubset(_) => ExitCode::FAILURE,
    }
}
