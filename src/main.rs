use std::process::ExitCode;

use tspure::core::command::{Command, HELP, parse_command};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_command(&args) {
        Command::ShowHelp => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Command::Check { .. } | Command::Unrecognised => {
            println!("{HELP}");
            ExitCode::FAILURE
        }
    }
}
