#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    ShowHelp,
    Misused,
    Check {
        file: Option<String>,
        allowed_packages: Vec<String>,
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
  tspure [options] [-- <tsc flags>]                  Check every **/*.pure.ts under the current directory
  tspure [options] <file.pure.ts> [-- <tsc flags>]   Check one .pure.ts file

Options:
  --allow <package>   Accept imports from <package> and its subpaths (repeatable)
  -h, --help          Print this help

Examples:
  tspure
  tspure data.pure.ts
  tspure --allow fp-ts --allow effect
  tspure -- --noUnusedLocals";

pub fn parse_command(args: &[String]) -> Command {
    let (positional, tsc_flags) = match args.iter().position(|it| it == "--") {
        Some(at) => (&args[..at], parse_tsc_flags(&args[at + 1..])),
        None => (args, Vec::new()),
    };
    if matches!(
        positional.first().map(String::as_str),
        Some("--help" | "-h")
    ) {
        return Command::ShowHelp;
    }
    match read_options(positional) {
        Some((file, allowed_packages)) => Command::Check {
            file,
            allowed_packages,
            tsc_flags,
        },
        None => Command::Misused,
    }
}

fn read_options(args: &[String]) -> Option<(Option<String>, Vec<String>)> {
    match args {
        [] => Some((None, Vec::new())),
        [flag] if flag == "--allow" => None,
        [flag, package, rest @ ..] if flag == "--allow" => {
            let (file, allowed) = read_options(rest)?;
            Some((
                file,
                std::iter::once(package.clone()).chain(allowed).collect(),
            ))
        }
        [file, rest @ ..] => {
            let (later, allowed) = read_options(rest)?;
            Some((Some(file.clone()).or(later), allowed))
        }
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
