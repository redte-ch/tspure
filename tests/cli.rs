use assert_cmd::Command;
use predicates::str::contains;

const HELP: &str = "tspure: TypeScript subset for pure typed data

Usage:
  tspure <file.pure.ts> [-- <tsc flags>]   Type-check a .pure.ts file

Examples:
  tspure data.pure.ts
  tspure data.pure.ts -- --noUnusedLocals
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
fn reports_an_unreadable_file_and_fails() {
    tspure()
        .arg("missing.pure.ts")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("missing.pure.ts"));
}
