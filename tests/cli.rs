use std::fs;

use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use tempfile::TempDir;

const HELP: &str = "tspure: TypeScript subset for pure typed data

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
  tspure -- --noUnusedLocals
";

fn tspure() -> Command {
    let mut command = Command::cargo_bin("tspure").unwrap();
    command.env(
        "NODE_PATH",
        concat!(env!("CARGO_MANIFEST_DIR"), "/node_modules"),
    );
    command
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

fn project(files: &[(&str, &str)]) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, source) in files {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, source).unwrap();
    }
    root
}

#[test]
fn lists_violations_of_a_failing_file_under_its_path() {
    let root = project(&[("bad.pure.ts", "const a: number = 1\nlet b = 2\nvar c = 3\n")]);
    tspure()
        .current_dir(root.path())
        .arg("bad.pure.ts")
        .assert()
        .code(1)
        .stdout(
            "bad.pure.ts
   2  'let' is not allowed. Use 'const' for all declarations.
   3  'var' is not allowed. Use 'const' for all declarations.

1 of 1 file failed   2 violations
",
        );
}

#[test]
fn summarises_a_passing_file() {
    let root = project(&[("good.pure.ts", "export const a: number = 1\n")]);
    tspure()
        .current_dir(root.path())
        .arg("good.pure.ts")
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn checks_every_pure_file_under_the_current_directory() {
    let root = project(&[
        ("a.pure.ts", "export const a: number = 1\n"),
        ("src/b.pure.ts", "let b = 2\n"),
        ("src/c.ts", "let c = 3\n"),
        (
            "src/deep/d.pure.ts",
            "export const d: number = 4\nclass D {}\n",
        ),
    ]);
    tspure().current_dir(root.path()).assert().code(1).stdout(
        "src/b.pure.ts
   1  'let' is not allowed. Use 'const' for all declarations.

src/deep/d.pure.ts
   2  'class' is not allowed in .pure.ts files.

2 of 3 files failed   2 violations
",
    );
}

#[test]
fn passes_when_every_pure_file_passes() {
    let root = project(&[
        ("a.pure.ts", "export const a: number = 1\n"),
        ("lib/b.pure.ts", "export const b: number = 2\n"),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("2 files checked   all pure\n");
}

#[test]
fn passes_when_there_is_no_pure_file() {
    let root = project(&[("index.ts", "let x = 1\n")]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("0 files checked\n");
}

#[test]
fn checks_the_project_when_only_tsc_flags_are_given() {
    let root = project(&[("a.pure.ts", "export const a: number = 1\n")]);
    tspure()
        .current_dir(root.path())
        .args(["--", "--noUnusedLocals"])
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn skips_dependency_build_hidden_and_gitignored_paths() {
    let root = project(&[
        ("a.pure.ts", "export const a: number = 1\n"),
        ("node_modules/pkg/b.pure.ts", "let b = 2\n"),
        ("target/c.pure.ts", "let c = 3\n"),
        (".git/d.pure.ts", "let d = 4\n"),
        (".cache/e.pure.ts", "let e = 5\n"),
        (".gitignore", "generated/\n*.draft.pure.ts\n"),
        ("generated/f.pure.ts", "let f = 6\n"),
        ("src/g.draft.pure.ts", "let g = 7\n"),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn explains_how_to_install_a_missing_typescript_package() {
    let root = project(&[("a.pure.ts", "export const a: number = 1\n")]);
    tspure()
        .current_dir(root.path())
        .env_remove("NODE_PATH")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains(
            "tspure: cannot find the typescript package. Install it in your project: npm install --save-dev typescript",
        ));
}

#[test]
fn explains_that_node_is_needed_when_it_is_missing() {
    let root = project(&[("a.pure.ts", "export const a: number = 1\n")]);
    tspure()
        .current_dir(root.path())
        .env("PATH", "")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("tspure: cannot run node"));
}

#[test]
fn skips_the_type_pass_when_the_subset_fails() {
    let root = project(&[("a.pure.ts", "let a: number = 'x'\n")]);
    tspure()
        .current_dir(root.path())
        .env("PATH", "")
        .assert()
        .code(1)
        .stdout(contains("'let' is not allowed"))
        .stdout(contains("TS2322").not());
}

#[test]
fn passes_tsc_flags_after_the_double_dash() {
    let root = project(&[(
        "unused.pure.ts",
        "export const f = (n: number): number => {\n  const unused = 1\n  return n\n}\n",
    )]);
    tspure()
        .current_dir(root.path())
        .args(["unused.pure.ts", "--", "--noUnusedLocals"])
        .assert()
        .code(1)
        .stdout(
            "unused.pure.ts
   2  'unused' is declared but its value is never read. [TS6133]

1 of 1 file failed   1 violation
",
        );
}

#[test]
fn explains_that_a_typescript_without_compiler_api_is_unsupported() {
    let root = project(&[
        ("a.pure.ts", "export const a: number = 1\n"),
        (
            "node_modules/typescript/package.json",
            "{\"name\": \"typescript\", \"version\": \"7.0.2\", \"main\": \"index.js\"}\n",
        ),
        (
            "node_modules/typescript/index.js",
            "module.exports = { version: \"7.0.2\", versionMajorMinor: \"7.0\" }\n",
        ),
    ]);
    tspure()
        .current_dir(root.path())
        .env_remove("NODE_PATH")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains(
            "tspure: typescript 7.0.2 has no compiler API. tspure needs TypeScript 5: npm install --save-dev typescript@5",
        ));
}

const FAKE_FP_TS: [(&str, &str); 3] = [
    (
        "node_modules/fp-ts/package.json",
        "{\"name\": \"fp-ts\", \"version\": \"2.0.0\", \"exports\": {\".\": {\"types\": \"./index.d.ts\"}, \"./function\": {\"types\": \"./function.d.ts\"}}}\n",
    ),
    (
        "node_modules/fp-ts/index.d.ts",
        "export declare const identity: <A>(a: A) => A;\n",
    ),
    (
        "node_modules/fp-ts/function.d.ts",
        "export declare const pipe: <A>(a: A) => A;\n",
    ),
];

#[test]
fn accepts_imports_from_an_allowed_package_and_its_subpaths() {
    let source = "import { identity } from \"fp-ts\"\nimport { pipe } from \"fp-ts/function\"\n\nexport const n: number = pipe(identity(1))\n";
    let files: Vec<(&str, &str)> = FAKE_FP_TS
        .into_iter()
        .chain([("a.pure.ts", source)])
        .collect();
    let root = project(&files);
    tspure()
        .current_dir(root.path())
        .args(["--allow", "fp-ts"])
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn rejects_a_package_that_only_shares_the_allowed_prefix() {
    let root = project(&[("a.pure.ts", "import { x } from \"fp-tsx\"\n")]);
    tspure()
        .current_dir(root.path())
        .args(["--allow", "fp-ts"])
        .assert()
        .code(1)
        .stdout(contains(
            "Can only import from .pure.ts files. 'fp-tsx' is not a .pure.ts module.",
        ));
}

#[test]
fn still_rejects_a_default_import_from_an_allowed_package() {
    let root = project(&[("a.pure.ts", "import fp from \"fp-ts\"\n")]);
    tspure()
        .current_dir(root.path())
        .args(["--allow", "fp-ts"])
        .assert()
        .code(1)
        .stdout(contains("Default imports are not allowed."))
        .stdout(contains("is not a .pure.ts module").not());
}

#[test]
fn accepts_type_only_imports_from_any_package() {
    let source = "import type { Pipe } from \"fp-ts/function\"\n\nexport type P = Pipe\n";
    let fake = [
        (
            "node_modules/fp-ts/package.json",
            "{\"name\": \"fp-ts\", \"version\": \"2.0.0\", \"exports\": {\"./function\": {\"types\": \"./function.d.ts\"}}}\n",
        ),
        (
            "node_modules/fp-ts/function.d.ts",
            "export type Pipe = number;\n",
        ),
        ("a.pure.ts", source),
    ];
    let root = project(&fake);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn prints_usage_and_fails_when_allow_has_no_package() {
    tspure().arg("--allow").assert().code(1).stdout(HELP);
}

#[test]
fn resolves_path_aliases_from_the_project_tsconfig() {
    let root = project(&[
        (
            "tsconfig.json",
            "{\"compilerOptions\": {\"paths\": {\"~/*\": [\"./src/*\"]}}}\n",
        ),
        ("src/domain/one.pure.ts", "export const one: number = 1\n"),
        (
            "src/domain/two.pure.ts",
            "import { one } from \"~/domain/one.pure.ts\"\n\nexport const two: number = one + 1\n",
        ),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("2 files checked   all pure\n");
}

#[test]
fn resolves_path_aliases_inherited_through_extends() {
    let root = project(&[
        (
            "tsconfig.base.json",
            "{\"compilerOptions\": {\"baseUrl\": \".\", \"paths\": {\"~/*\": [\"src/*\"]}}}\n",
        ),
        ("tsconfig.json", "{\"extends\": \"./tsconfig.base.json\"}\n"),
        ("src/one.pure.ts", "export const one: number = 1\n"),
        (
            "src/two.pure.ts",
            "import { one } from \"~/one.pure.ts\"\n\nexport const two: number = one + 1\n",
        ),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("2 files checked   all pure\n");
}

#[test]
fn keeps_its_own_strictness_whatever_the_project_tsconfig_says() {
    let root = project(&[
        (
            "tsconfig.json",
            "{\"compilerOptions\": {\"strict\": false, \"noImplicitAny\": false}}\n",
        ),
        ("a.pure.ts", "export const f = (x): number => 1\n"),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains("[TS7006]"));
}

#[test]
fn accepts_const_assertions() {
    let root = project(&[(
        "codes.pure.ts",
        "export const COUNTRY_CODES = ['FR', 'CH', 'BE'] as const\nexport const ONE = <const>1\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

const EMAIL: &str = "declare const EmailBrand: unique symbol

export type Email = string & { readonly [EmailBrand]: true }

export const parseEmail = (raw: string): Email | null =>
  raw.includes(\"@\") ? (raw as Email) : null
";

#[test]
fn accepts_a_private_unique_symbol_declaration() {
    let root = project(&[(
        "brand.pure.ts",
        "declare const EmailBrand: unique symbol\n\nexport type Email = string & { readonly [EmailBrand]: true }\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn still_rejects_an_exported_unique_symbol_declaration() {
    let root = project(&[(
        "brand.pure.ts",
        "export declare const EmailBrand: unique symbol\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains("'declare' is not allowed in .pure.ts files."));
}

#[test]
fn accepts_casting_to_a_brand_the_file_owns() {
    let root = project(&[("email.pure.ts", EMAIL)]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn rejects_casting_to_a_brand_owned_by_another_file() {
    let root = project(&[
        ("email.pure.ts", EMAIL),
        (
            "forge.pure.ts",
            "import type { Email } from \"./email.pure.ts\"\n\nexport const forge = (raw: string): Email => raw as Email\n",
        ),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains(
            "forge.pure.ts\n   3  Type assertions ('as' / angle-bracket) are not allowed.",
        ))
        .stdout(contains("email.pure.ts\n").not());
}

#[test]
fn rejects_casting_to_a_string_keyed_brand() {
    let root = project(&[(
        "email.pure.ts",
        "export type Email = string & { readonly __brand: \"Email\" }\n\nexport const email = (raw: string): Email => raw as Email\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains(
            "   3  Type assertions ('as' / angle-bracket) are not allowed.",
        ));
}

#[test]
fn resolves_extensionless_pure_imports() {
    let root = project(&[
        (
            "tsconfig.json",
            "{\"compilerOptions\": {\"paths\": {\"~/*\": [\"./src/*\"]}}}\n",
        ),
        ("src/one.pure.ts", "export const one: number = 1\n"),
        (
            "src/two.pure.ts",
            "import { one } from \"./one.pure\"\nimport { one as uno } from \"~/one.pure\"\n\nexport const two: number = one + uno\n",
        ),
    ]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("2 files checked   all pure\n");
}

#[test]
fn accepts_cosine_like_sine() {
    let root = project(&[(
        "trig.pure.ts",
        "export const f = (x: number): number => Math.sin(x) + Math.cos(x) + Math.cosh(x)\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn accepts_local_bindings_named_like_banned_globals() {
    let root = project(&[(
        "place.pure.ts",
        "export type Place = { city: string }\n\nexport const city = (location: Place): string => location.city\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn still_rejects_the_global_when_nothing_local_shadows_it() {
    let root = project(&[(
        "place.pure.ts",
        "export const here = (): string => location.href\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains("'location' is not allowed."));
}

#[test]
fn accepts_a_shorthand_property_bound_locally() {
    let root = project(&[(
        "log.pure.ts",
        "const console = 1\n\nexport const o = { console }\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn accepts_regexp_test_on_a_regex_without_global_or_sticky_flag() {
    let root = project(&[(
        "email.pure.ts",
        "const DIGITS = /^[0-9]+$/\n\nexport const isDigits = (s: string): boolean => DIGITS.test(s)\nexport const hasAt = (s: string): boolean => /@/i.test(s)\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn still_rejects_regexp_test_on_a_global_or_sticky_regex() {
    let root = project(&[(
        "scan.pure.ts",
        "const WORDS = /\\w+/y\n\nexport const f = (s: string): boolean => /a/g.test(s)\nexport const g = (s: string): boolean => WORDS.test(s)\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains(
            "   3  Standard-library operation 'RegExp.test' is not allowed.",
        ))
        .stdout(contains(
            "   4  Standard-library operation 'RegExp.test' is not allowed.",
        ));
}

#[test]
fn accepts_absurd_functions_that_only_throw_on_never() {
    let root = project(&[(
        "absurd.pure.ts",
        "export const absurd = <A>(value: never): A => {\n  throw new Error(`Unexpected value: ${JSON.stringify(value)}`)\n}\n\nexport function unreachable(value: never): never {\n  throw new Error(\"unreachable\")\n}\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .success()
        .stdout("1 file checked   all pure\n");
}

#[test]
fn still_rejects_a_throwing_function_on_an_inhabited_type() {
    let root = project(&[(
        "fail.pure.ts",
        "export const fail = (m: string): never => {\n  throw new Error(m)\n}\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains("   1  Return type 'never' is not allowed."))
        .stdout(contains(
            "   2  Only 'const', 'return', 'if' and 'switch' are allowed inside a .pure.ts function body.",
        ))
        .stdout(contains("   2  'new' is not allowed in .pure.ts files."));
}

#[test]
fn still_rejects_an_absurd_function_that_does_more_than_throw() {
    let root = project(&[(
        "absurd.pure.ts",
        "export const absurd = (value: never): never => {\n  const reason = \"unreachable\"\n  throw new Error(reason)\n}\n",
    )]);
    tspure()
        .current_dir(root.path())
        .assert()
        .code(1)
        .stdout(contains("   1  Return type 'never' is not allowed."));
}
