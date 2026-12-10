use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ignore::WalkBuilder;
use serde_json::{Map, Value};
use tspure::core::command::{Command, HELP, TscFlag, parse_command};
use tspure::core::report::{FileReport, Palette, choose_palette, progress, render};
use tspure::core::subset::{AllowedPackages, find_violations};
use type_check::type_check;

mod type_check;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_command(&args) {
        Command::ShowHelp => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Command::Misused => {
            println!("{HELP}");
            ExitCode::FAILURE
        }
        Command::Check {
            file,
            allowed_packages,
            tsc_flags,
        } => {
            let files = file.map_or_else(pure_files, |file| vec![file]);
            check(&files, &tsc_flags, &AllowedPackages::new(allowed_packages))
        }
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
        .map(|entry| display_path(entry.path()))
        .filter(|path| path.ends_with(".pure.ts"))
        .collect();
    files.sort();
    files
}

struct Progress {
    shown: bool,
    palette: &'static Palette,
    done: usize,
    total: usize,
}

impl Progress {
    fn start(total: usize) -> Self {
        let shown = std::io::stderr().is_terminal();
        let no_color = std::env::var("NO_COLOR").ok();
        Self {
            shown,
            palette: choose_palette(shown, no_color.as_deref()),
            done: 0,
            total,
        }
    }

    fn advance(&mut self) {
        self.done += 1;
        if self.shown {
            eprint!("\r\x1b[2K{}", progress(self.done, self.total, self.palette));
        }
    }

    fn finish(&self) {
        if self.shown {
            eprint!("\r\x1b[2K");
        }
    }
}

fn display_path(path: &Path) -> String {
    path.strip_prefix(".")
        .unwrap_or(path)
        .components()
        .map(|it| it.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn check(files: &[String], tsc_flags: &[TscFlag], allowed: &AllowedPackages) -> ExitCode {
    let mut bar = Progress::start(files.len());
    let mut outcomes: Vec<Result<FileReport, String>> =
        files.iter().map(|file| report(file, allowed)).collect();
    let clean: Vec<usize> = outcomes
        .iter()
        .enumerate()
        .filter(|(_, outcome)| outcome.as_ref().is_ok_and(|it| !it.failed()))
        .map(|(index, _)| index)
        .collect();
    (0..files.len() - clean.len()).for_each(|_| bar.advance());
    if !clean.is_empty() {
        let paths: Vec<PathBuf> = clean.iter().map(|&index| absolute(&files[index])).collect();
        let checked = type_check(
            &paths,
            compiler_options(tsc_flags),
            |position, violations| {
                if let Ok(report) = &mut outcomes[clean[position]] {
                    report.violations = violations;
                }
                bar.advance();
            },
        );
        if let Err(error) = checked {
            bar.finish();
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
    bar.finish();
    let (reports, unreadable): (Vec<_>, Vec<_>) = outcomes.into_iter().partition(Result::is_ok);
    let reports: Vec<FileReport> = reports.into_iter().filter_map(Result::ok).collect();
    unreadable
        .into_iter()
        .filter_map(Result::err)
        .for_each(|error| eprintln!("{error}"));
    let unreadable = reports.len() < files.len();
    if !(unreadable && reports.is_empty()) {
        let no_color = std::env::var("NO_COLOR").ok();
        let palette = choose_palette(std::io::stdout().is_terminal(), no_color.as_deref());
        print!("{}", render(&reports, palette));
    }
    if unreadable || reports.iter().any(FileReport::failed) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn compiler_options(tsc_flags: &[TscFlag]) -> Map<String, Value> {
    tsc_flags
        .iter()
        .map(|flag| match flag {
            TscFlag::Switch(name) => (name.clone(), Value::Bool(true)),
            TscFlag::Value(name, value) => (name.clone(), Value::String(value.clone())),
        })
        .collect()
}

fn absolute(file: &str) -> PathBuf {
    std::path::absolute(file).unwrap_or_else(|_| PathBuf::from(file))
}

fn report(file: &str, allowed: &AllowedPackages) -> Result<FileReport, String> {
    let source = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    Ok(FileReport {
        path: file.to_string(),
        violations: find_violations(&source, allowed),
    })
}
