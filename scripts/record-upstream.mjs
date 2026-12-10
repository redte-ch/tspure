#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const [upstream, casesFile] = process.argv.slice(2);
if (!upstream || !casesFile) {
  console.error("usage: node scripts/record-upstream.mjs <path to purets clone> <cases.json>");
  process.exit(2);
}

const cli = resolve(upstream, "purets.mjs");
const extra = join(dirname(fileURLToPath(import.meta.url)), "..", "tests", "extra");
mkdirSync(extra, { recursive: true });

const cases = JSON.parse(readFileSync(casesFile, "utf8"));
for (const [name, source] of Object.entries(cases)) {
  const file = join(extra, `${name}.pure.ts`);
  writeFileSync(file, source);
  const run = spawnSync(process.execPath, [cli, "check", file], { encoding: "utf8" });
  writeFileSync(join(extra, `${name}.stdout`), run.stdout);
  process.stdout.write(`${name}\n${run.stdout}\n`);
}
