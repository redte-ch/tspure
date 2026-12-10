<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
  <img alt="tspure" src="assets/logo-light.svg" height="88">
</picture>

**Pure islands in TypeScript. Checked in Rust.**

[![CI](https://github.com/redte-ch/tspure/actions/workflows/ci.yml/badge.svg)](https://github.com/redte-ch/tspure/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/tspure?color=5E81AC)](https://crates.io/crates/tspure)
[![npm](https://img.shields.io/npm/v/tspure?color=5E81AC)](https://www.npmjs.com/package/tspure)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-5E81AC)](LICENSE)

tspure checks that your `.pure.ts` files stay inside a pure subset of
TypeScript: no IO, no mutation, no hidden state, no randomness, and a concrete
return type on every function. Then it type-checks them with `tsc` at its
strictest.

![tspure checking a project, then a single file](assets/demo.gif)

## Why

Business rules deserve better than "be careful". Most TypeScript codebases mix
decisions with effects: a pricing rule reads the clock, a validator mutates its
input, a reducer calls `fetch`. Every such rule is harder to test, to reason
about, to cache and to move.

The cure is old and well proven: a **functional core**, an **imperative
shell**. Keep the decisions pure, push the effects to the edge. TypeScript
cannot enforce that boundary. tspure can, one file at a time, without a new
language, a build step or a runtime.

Name a file `*.pure.ts` and it becomes a pure island. Everything else stays
ordinary TypeScript.

## Install

tspure needs **Node.js** and **TypeScript 5** in your project
(`npm install --save-dev typescript@5`): it drives the TypeScript compiler API
for type errors, and TypeScript 7 no longer ships that API.

npm, alongside the compiler it drives:

```sh
npm install --save-dev tspure typescript@5
npx tspure
```

Homebrew, Cargo or a standalone binary:

```sh
brew install redte-ch/tap/tspure
cargo install tspure
curl -LsSf https://github.com/redte-ch/tspure/releases/latest/download/tspure-installer.sh | sh
```

On Windows, PowerShell:

```powershell
irm https://github.com/redte-ch/tspure/releases/latest/download/tspure-installer.ps1 | iex
```

## Use

```sh
tspure                        # every **/*.pure.ts under the current directory
tspure src/rules.pure.ts      # one file
tspure -- --noUnusedLocals    # extra tsc flags, after a double dash
tspure --allow fp-ts          # also accept imports from fp-ts and fp-ts/*
```

`--allow <package>` can be repeated. It accepts value imports from that
package and its subpaths, so `--allow fp-ts` covers `fp-ts/function` but not
`fp-tsx`. Default imports stay rejected. Type-only imports
(`import type { X } from "any-package"`) never need it: they are erased at
compile time.

- Skips `node_modules`, `target`, hidden paths and anything in `.gitignore`.
- Reads `baseUrl` and `paths` from the nearest `tsconfig.json`, following
  `extends`, so aliases such as `~/` resolve. Nothing else is taken from it:
  tspure's strict settings always apply.
- Lists only failing files, then one summary line.
- Exits `0` when every file is pure, `1` otherwise, and `1` with an
  explanation when Node.js or TypeScript 5 is missing.
- Colours with the [Nord](https://www.nordtheme.com) palette on a terminal.
  Set `NO_COLOR` to turn colour off. Piped output is always plain.

## In your workflow

tspure checks the whole project in well under a second, so every recipe runs
it on everything rather than on the changed files.

**GitHub Actions**, after your usual Node.js setup:

```yaml
- uses: actions/setup-node@v7
- run: npm ci
- uses: redte-ch/tspure@v0
```

**[pre-commit](https://pre-commit.com)**, in `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: https://github.com/redte-ch/tspure
    rev: v0.4.0
    hooks:
      - id: tspure
```

**[lint-staged](https://github.com/lint-staged/lint-staged)**, in
`lint-staged.config.mjs`. The function form keeps lint-staged from appending
file names:

```js
export default { "*.pure.ts": () => "tspure" }
```

## The rules

### Allowed

```ts
type User = { name: string; age: number }
type Status = "active" | "inactive"

const alice: User = { name: "Alice", age: 30 }

function greet(user: User): string {
  return "Hello " + user.name
}
const adults = (users: User[]): User[] => users.filter((u) => u.age >= 18)

import { Order } from "./orders.pure.ts"
export { greet, adults }
```

Inside a function body: `const`, `return`, `if` and `switch`. That is enough.

### Rejected

| Construct | Why |
|---|---|
| `class`, `new`, `this`, `super` | Encapsulated, mutable state |
| `interface` | Use `type` |
| `enum` | Use a union of literals |
| `let`, `var`, `x = y`, `x += y`, `x++`, `delete x.k` | Mutation |
| `.push()`, `.sort()`, `.splice()`, `.set()` and other in-place methods | Mutation: use `[...xs, x]`, `xs.toSorted()` |
| `Object.assign`, `Object.freeze` and other argument mutators | Mutation: use object spread |
| `console`, `fetch`, `process`, `window`, `localStorage` | IO |
| `Date`, `Math.random`, `crypto`, `performance` | Nondeterminism |
| `eval`, `Function`, `Reflect`, `Proxy`, `globalThis`, `constructor`, `__proto__` | Escape hatches |
| `async`, `await`, `yield`, generators, `Promise` return types | Effects |
| Loops, `throw` (except in an absurd function), `try`, discarded expressions | Mutation, partiality, side effects |
| `as` and `<T>` assertions, except `as const` and a cast to a brand the file owns | Lies to the type checker: narrow instead |
| `declare`, except a private `declare const S: unique symbol` | Declares what does not exist |
| `import` from anything but `.pure.ts` or an `--allow`ed package, default imports, `export default` | Breaks the island |
| Return types `void`, `any`, `never`, `unknown`, even when inferred | A pure function returns data |
| Standard-library calls outside a reviewed allowlist, even when aliased | Unknown effects |

The allowlist covers what pure code needs: array `map`, `filter`, `reduce`,
`toSorted`; deterministic `Math`; `Object.keys`, `entries`, `fromEntries`;
string operations; `JSON.parse` (typed `unknown`) and `JSON.stringify`.
`RegExp.test` is accepted on a regex literal without the `g` or `y` flag,
written in place or held in a `const` of the same file: such a regex keeps no
state between calls.

### Branded types

A smart constructor needs one cast: the step that turns a checked `string`
into an `Email`. tspure accepts it when the file owns the brand, keyed by a
`unique symbol` that it does not export:

```ts
declare const EmailBrand: unique symbol

export type Email = string & { readonly [EmailBrand]: true }

export const parseEmail = (raw: string): Email | null =>
  raw.includes("@") ? (raw as Email) : null
```

Only this file can mint an `Email`. A cast to `Email` anywhere else, to a
brand keyed by a plain string such as `__brand`, or to any other type is still
rejected.

### Absurd functions

A function whose only parameter is typed `never` can never be called with a
value, so a `throw` there can never run. tspure accepts it when its body is a
single `throw`, optionally of `new Error(…)`, and keeps the runtime guard for
impure callers that might cast their way in:

```ts
export const absurd = <A>(value: never): A => {
  throw new Error(`Unexpected value: ${JSON.stringify(value)}`)
}
```

A `throw` anywhere else, or a `never` return type on a function that takes a
real value, is still rejected.

## Pure islands in a real codebase

```
src/
  api/
    routes.ts              # ordinary TypeScript: HTTP, IO
  domain/
    pricing.pure.ts        # decisions
    eligibility.pure.ts    # decisions
  utils/
    format.pure.ts         # pure helpers
  index.ts                 # wires the islands to the world
```

Ordinary `.ts` files import from `.pure.ts` freely. The reverse is rejected.

## How it works

1. **Subset pass, in Rust.** [oxc](https://oxc.rs) parses every file and a
   pure function walks the syntax tree against the rules above.
2. **Type pass, in one `tsc` run.** Files that pass go to the TypeScript
   compiler with `strict`, `noUncheckedIndexedAccess`,
   `exactOptionalPropertyTypes`, `noImplicitReturns`,
   `noFallthroughCasesInSwitch` and `noPropertyAccessFromIndexSignature`.
3. **Provenance pass.** The same run follows every callable back to its
   declaration and rejects standard-library operations outside the allowlist,
   so `const m = Math; m.random()` fails too.

## Limits

tspure narrows what a file can do. It is not a proof of purity and not a
security boundary.

- It checks the files you give it, not the whole dependency graph. A package
  you `--allow` is trusted, not checked: allow only libraries you know to be
  pure, such as fp-ts or Effect's data modules.
- It cannot prove termination, nor that callers pass pure callbacks or plain
  data.
- TypeScript types describe shapes, not effects: a value retyped by unchecked
  code can still carry a getter or a proxy.

## Contributing

```sh
npm ci        # the pinned TypeScript the tests compare against
cargo test
```

Every rule is pinned by a test that compares tspure with the output of the
original purets. Work test first, one behaviour at a time, and write commit
messages as [Conventional Commits](https://www.conventionalcommits.org). The
details, including how to pin a new case, are in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

tspure is a Rust port of [purets](https://github.com/choonkeat/purets) by Chew
Choon Keat, whose rules, allowlist and test cases it reproduces. The logo uses
[Schibsted Grotesk](https://github.com/schibsted/schibsted-grotesk) (SIL Open
Font Licence).

## Licence

[MIT](LICENSE).
