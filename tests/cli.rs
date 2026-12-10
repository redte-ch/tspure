use assert_cmd::Command;

const HELP: &str = "tspure: TypeScript subset for pure typed data

Usage:
  tspure check <file.pure.ts> [-- <tsc flags>]   Type-check a .pure.ts file

Examples:
  tspure check data.pure.ts
  tspure check data.pure.ts -- --noUnusedLocals
";

fn tspure() -> Command {
    Command::cargo_bin("tspure").unwrap()
}

#[test]
fn prints_usage_without_arguments() {
    tspure().assert().success().stdout(HELP);
}

#[test]
fn prints_usage_on_long_help_flag() {
    tspure().arg("--help").assert().success().stdout(HELP);
}

#[test]
fn prints_usage_on_short_help_flag() {
    tspure().arg("-h").assert().success().stdout(HELP);
}

#[test]
fn prints_usage_and_fails_on_unknown_command() {
    tspure().arg("frobnicate").assert().code(1).stdout(HELP);
}

#[test]
fn prints_usage_and_fails_on_check_without_file() {
    tspure().arg("check").assert().code(1).stdout(HELP);
}

#[test]
fn prints_usage_and_fails_on_edit() {
    tspure().arg("edit").assert().code(1).stdout(HELP);
}
