#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    ShowHelp,
    Check { file: String },
    Unrecognised,
}

pub const HELP: &str = "tspure: TypeScript subset for pure typed data

Usage:
  tspure check <file.pure.ts> [-- <tsc flags>]   Type-check a .pure.ts file

Examples:
  tspure check data.pure.ts
  tspure check data.pure.ts -- --noUnusedLocals";

pub fn parse_command(args: &[String]) -> Command {
    match args.first().map(String::as_str) {
        None | Some("--help" | "-h") => Command::ShowHelp,
        Some("check") => args
            .get(1)
            .map_or(Command::Unrecognised, |file| Command::Check {
                file: file.clone(),
            }),
        Some(_) => Command::Unrecognised,
    }
}
