# Contributing

Thank you for helping keep TypeScript islands pure. This page holds everything
a first change needs.

## Set up

You need Rust (stable) and Node.js.

```sh
npm ci        # installs the TypeScript version the tests compare against
cargo test
```

`package.json` pins `typescript` to the version that produced the recorded
upstream outputs. Do not bump it without recording them again (see below).

## Layout

```
src/
  core/               pure: no IO, no clock, no environment
    command.rs        arguments to a Command
    subset.rs         rules on the syntax tree (oxc), returns violations
    subset/           top-level rules, deep scan of expressions and functions
    report.rs         violations to text, palette, progress bar
  main.rs             shell: walk files, read them, print, exit code
  type_check.rs       shell: runs the type pass through Node
  type_check.js       type pass: tsc diagnostics and standard-library provenance
tests/
  golden.rs           tspure compared with upstream purets, case by case
  fixtures/           upstream test files and their recorded output
  regressions/        upstream bypass cases and their recorded output
  extra/              edge cases recorded from upstream for this port
  cli.rs              exit codes, layout, walking, ignore rules
  report.rs           renderer and progress bar
  command.rs          argument and tsc flag parsing
```

The rule of the house: the core decides, the shell executes. A function in
`src/core` returns data and never prints, reads a file or looks at the
environment. If a change needs a value from the outside world, the shell
reads it and passes it in.

## Golden tests

tspure is a port of [purets](https://github.com/choonkeat/purets). Its
behaviour is pinned by the output of the original: every `*.stdout` file next
to a `*.pure.ts` file was produced by running purets on it. `tests/golden.rs`
runs tspure on the same file and requires the same violations, line by line,
message by message, and the same exit code.

To pin a new edge case:

1. Clone purets somewhere outside this repository and run `npm ci` in it.
2. Write the cases as JSON, a name for each source:

   ```json
   { "optional-chain-members": "export const f = (xs?: number[]): number => xs?.push(1) ?? 0\n" }
   ```

3. Record them:

   ```sh
   node scripts/record-upstream.mjs ../purets cases.json
   ```

   This writes `tests/extra/<name>.pure.ts` and `tests/extra/<name>.stdout`.
4. Add each case to the `extra` block of `tests/golden.rs`, named after the
   behaviour it proves: `rejects_members_in_optional_chains => "optional-chain-members"`.

Recorded outputs are data, never edited by hand. tspure differs from upstream
on purpose in a few places, each pinned by a test in `tests/cli.rs` instead of
a golden:

- The assignment message has a colon where upstream writes an em-dash; the
  harness applies that single substitution.
- `as const` and `<const>` are accepted: they only narrow a literal's type.
- A private `declare const S: unique symbol`, and a cast to a brand keyed by
  such a symbol in the same file, are accepted: the smart constructor pattern.
- `import type` is accepted from any package: it is erased at compile time.
- A banned name such as `location` is only rejected when it reaches the
  global: a parameter or local binding with that name is accepted.
- `RegExp.test` is accepted on a regex literal without `g` or `y`, in place
  or through a `const` of the same file; `Math.cos` and `Math.cosh` are on
  the allowlist.
- An absurd function, whose sole parameter is typed `never` and whose body is
  a single `throw` (optionally of `new Error(…)`), may throw and return
  `never`.
- `--allow <package>` and `tsconfig.json` path aliases do not exist upstream.

## Working test first

One behaviour at a time:

1. **Red.** Record or write the test. Run it and see it fail for the missing
   behaviour, not for a typo.
2. **Green.** The smallest change that passes it. Run the whole suite.
3. **Refactor.** Only on green.

To add a rule: pin it with an upstream golden first, then implement it in
`src/core/subset/`, in `top_level.rs` for a top-level statement or in
`scan.rs` for anything the deep scan visits. Messages are user-facing text:
copy them from upstream exactly.

Before pushing:

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same on Linux, macOS and Windows.

## Style

- British English in code, tests and docs: `behaviour`, `colour`, `licence`
  as a noun.
- No comments in code: names and tests carry the meaning.
- No em-dashes anywhere.

## Commits

[Conventional Commits](https://www.conventionalcommits.org): `<type>(<scope>):
<description>`, imperative, lower case, no full stop, 72 characters at most
and 50 as a target. Mark a breaking change with `!` after the scope.

```
feat(core): reject getters named after banned globals
fix(cli): print forward-slash paths on Windows
```

## Licence

By contributing you agree that your work is released under the [MIT
licence](LICENSE).
