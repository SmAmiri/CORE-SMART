#!/usr/bin/env node
// Checks that every relative Markdown link resolves.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

function walk(dir, out = []) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === ".git" || entry.name === "node_modules" || entry.name === "target") continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) walk(path, out);
    else if (entry.name.endsWith(".md")) out.push(path);
  }
  return out;
}

let broken = 0;
for (const file of walk(".")) {
  const text = readFileSync(file, "utf8");
  for (const match of text.matchAll(/\]\(([^)#]+)(?:#[^)]*)?\)/g)) {
    const target = match[1];
    if (/^(https?:|mailto:)/.test(target)) continue;
    if (!existsSync(resolve(dirname(file), target))) {
      console.error(`broken link in ${file}: ${target}`);
      broken += 1;
    }
  }
}

if (broken) process.exit(1);
console.log("markdown links: ok");
