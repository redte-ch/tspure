use tspure::core::command::{Command, TscFlag, parse_command};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|it| it.to_string()).collect()
}

#[test]
fn reads_tsc_flags_after_the_double_dash_as_switches_or_values() {
    assert_eq!(
        parse_command(&args(&[
            "a.pure.ts",
            "--",
            "stray",
            "--target",
            "ES2022",
            "--strict"
        ])),
        Command::Check {
            file: Some("a.pure.ts".to_string()),
            allowed_packages: vec![],
            tsc_flags: vec![
                TscFlag::Value("target".to_string(), "ES2022".to_string()),
                TscFlag::Switch("strict".to_string()),
            ],
        }
    );
}

#[test]
fn reads_tsc_flags_for_the_whole_project() {
    assert_eq!(
        parse_command(&args(&["--", "--noUnusedLocals"])),
        Command::Check {
            file: None,
            allowed_packages: vec![],
            tsc_flags: vec![TscFlag::Switch("noUnusedLocals".to_string())],
        }
    );
}

#[test]
fn reads_allowed_packages_around_the_file() {
    assert_eq!(
        parse_command(&args(&[
            "--allow",
            "fp-ts",
            "a.pure.ts",
            "--allow",
            "@effect/schema",
            "--",
            "--strict"
        ])),
        Command::Check {
            file: Some("a.pure.ts".to_string()),
            allowed_packages: vec!["fp-ts".to_string(), "@effect/schema".to_string()],
            tsc_flags: vec![TscFlag::Switch("strict".to_string())],
        }
    );
}

#[test]
fn reads_allowed_packages_for_the_whole_project() {
    assert_eq!(
        parse_command(&args(&["--allow", "ramda"])),
        Command::Check {
            file: None,
            allowed_packages: vec!["ramda".to_string()],
            tsc_flags: vec![],
        }
    );
}

#[test]
fn refuses_allow_without_a_package() {
    assert_eq!(parse_command(&args(&["--allow"])), Command::Misused);
}
