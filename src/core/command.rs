#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    ShowHelp,
    Check { file: String },
}

pub const HELP: &str = "tspure: TypeScript subset for pure typed data

Usage:
  tspure <file.pure.ts> [-- <tsc flags>]   Type-check a .pure.ts file

Examples:
  tspure data.pure.ts
  tspure data.pure.ts -- --noUnusedLocals";

pub fn parse_command(args: &[String]) -> Command {
    match args.first().map(String::as_str) {
        None | Some("--help" | "-h") => Command::ShowHelp,
        Some(file) => Command::Check {
            file: file.to_string(),
        },
    }
}
