use std::io::IsTerminal;
use std::process::ExitCode;

use ignore::WalkBuilder;
use tspure::core::command::{Command, HELP, parse_command};
use tspure::core::report::{FileReport, choose_palette, progress, render};
use tspure::core::subset::find_violations;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_command(&args) {
        Command::ShowHelp => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Command::CheckFile { file } => check(&[file]),
        Command::CheckProject => check(&pure_files()),
    }
}

const SKIPPED_DIRECTORIES: [&str; 2] = ["node_modules", "target"];

fn pure_files() -> Vec<String> {
    let mut files: Vec<String> = WalkBuilder::new(".")
        .require_git(false)
        .filter_entry(|entry| {
            !SKIPPED_DIRECTORIES.contains(&entry.file_name().to_string_lossy().as_ref())
        })
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|it| it.is_file()))
        .map(|entry| entry.path().to_string_lossy().into_owned())
        .filter(|path| path.ends_with(".pure.ts"))
        .map(|path| path.strip_prefix("./").map_or(path.clone(), str::to_string))
        .collect();
    files.sort();
    files
}

fn check(files: &[String]) -> ExitCode {
    let no_color = std::env::var("NO_COLOR").ok();
    let show_progress = std::io::stderr().is_terminal();
    let bar_palette = choose_palette(show_progress, no_color.as_deref());
    let (reports, unreadable): (Vec<_>, Vec<_>) = files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let outcome = report(file);
            if show_progress {
                eprint!("\r\x1b[2K{}", progress(index + 1, files.len(), bar_palette));
            }
            outcome
        })
        .partition(Result::is_ok);
    if show_progress {
        eprint!("\r\x1b[2K");
    }
    let reports: Vec<FileReport> = reports.into_iter().filter_map(Result::ok).collect();
    unreadable
        .into_iter()
        .filter_map(Result::err)
        .for_each(|error| eprintln!("{error}"));
    let unreadable = reports.len() < files.len();
    if !(unreadable && reports.is_empty()) {
        let palette = choose_palette(std::io::stdout().is_terminal(), no_color.as_deref());
        print!("{}", render(&reports, palette));
    }
    if unreadable || reports.iter().any(FileReport::failed) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn report(file: &str) -> Result<FileReport, String> {
    let source = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    Ok(FileReport {
        path: file.to_string(),
        violations: find_violations(&source),
    })
}
