#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    ShowHelp,
    CheckProject {
        tsc_flags: Vec<TscFlag>,
    },
    CheckFile {
        file: String,
        tsc_flags: Vec<TscFlag>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum TscFlag {
    Switch(String),
    Value(String, String),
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
    let (positional, tsc_flags) = match args.iter().position(|it| it == "--") {
        Some(at) => (&args[..at], parse_tsc_flags(&args[at + 1..])),
        None => (args, Vec::new()),
    };
    match positional.first().map(String::as_str) {
        None => Command::CheckProject { tsc_flags },
        Some("--help" | "-h") => Command::ShowHelp,
        Some(file) => Command::CheckFile {
            file: file.to_string(),
            tsc_flags,
        },
    }
}

fn parse_tsc_flags(args: &[String]) -> Vec<TscFlag> {
    let [flag, rest @ ..] = args else {
        return Vec::new();
    };
    let Some(name) = flag.strip_prefix("--") else {
        return parse_tsc_flags(rest);
    };
    let (parsed, rest) = match rest {
        [value, rest @ ..] if !value.starts_with("--") => {
            (TscFlag::Value(name.to_string(), value.clone()), rest)
        }
        _ => (TscFlag::Switch(name.to_string()), rest),
    };
    std::iter::once(parsed)
        .chain(parse_tsc_flags(rest))
        .collect()
}
