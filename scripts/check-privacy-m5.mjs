#!/usr/bin/env node
// Privacy review of the M5 code paths and their synthetic fixtures.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, out);
    else if (/\.(rs|toml)$/.test(name)) out.push(path);
  }
  return out;
}

const files = [
  join(root, "crates/coresmart-core/src/ai.rs"),
  join(root, "crates/coresmart-core/src/settings.rs"),
  join(root, "crates/coresmart-core/src/skills.rs"),
  join(root, "crates/coresmart-core/tests/ai.rs"),
  join(root, "crates/coresmart-core/tests/skills.rs"),
  ...walk(join(root, "crates/coresmart-mcp")),
];

const forbidden = [
  [/\/home\/[A-Za-z]/, "local home path"],
  [/C:\\Users\\/i, "Windows user path"],
  [/file:\/\//, "file URL"],
  [/\b(sadegh|mohsen|amiri)\b/i, "personal name"],
  [/[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/, "email address"],
  [/sk-[A-Za-z0-9]{20,}/, "credential-shaped literal"],
  [/Bearer [A-Za-z0-9]{32,}/, "token-shaped literal"],
];

let failed = false;
for (const file of files) {
  const text = readFileSync(file, "utf8");
  for (const [pattern, label] of forbidden) {
    if (pattern.test(text)) {
      console.error("privacy issue in " + file + ": " + label);
      failed = true;
    }
  }
}

if (failed) process.exit(1);
console.log("privacy review (M5 paths): ok (no paths, names, emails or credentials)");
