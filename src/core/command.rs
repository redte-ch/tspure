#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    ShowHelp,
    CheckProject,
    CheckFile { file: String },
}

pub const HELP: &str = "tspure: TypeScript subset for pure typed data

Usage:
  tspure [-- <tsc flags>]                  Check every **/*.pure.ts under the current directory
  tspure <file.pure.ts> [-- <tsc flags>]   Check one .pure.ts file

Examples:
  tspure
  tspure data.pure.ts
  tspure -- --noUnusedLocals";

pub fn parse_command(args: &[String]) -> Command {
    let positional = args.iter().take_while(|it| *it != "--");
    match positional.map(String::as_str).next() {
        None => Command::CheckProject,
        Some("--help" | "-h") => Command::ShowHelp,
        Some(file) => Command::CheckFile {
            file: file.to_string(),
        },
    }
}
