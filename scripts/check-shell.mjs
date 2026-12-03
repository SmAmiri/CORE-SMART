#!/usr/bin/env node
// Checks the desktop shell contract: RTL-first markup, logical CSS and no
// absolute/local paths or personal names in shipped shell sources.

import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const shell = join(root, "apps", "desktop");
const sources = ["src", "src-tauri/src"];

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, out);
    else if (/\.(ts|tsx|css|json|rs|html)$/.test(name)) out.push(path);
  }
  return out;
}

const files = sources.flatMap((dir) => walk(join(shell, dir)));
files.push(join(shell, "index.html"), join(shell, "vite.config.ts"));
const forbidden = [
  /\/home\/[A-Za-z]/,
  /C:\\Users\\/i,
  /file:\/\//,
  /\b(sadegh|mohsen)\b/i,
];

let failed = false;
for (const file of files) {
  const text = readFileSync(file, "utf8");
  for (const pattern of forbidden) {
    if (pattern.test(text)) {
      console.error("forbidden local reference in " + file + ": " + pattern);
      failed = true;
    }
  }
}

const html = readFileSync(join(shell, "index.html"), "utf8");
if (!html.includes('dir="rtl"') || !html.includes('lang="fa"')) {
  console.error("index.html must start RTL with lang=fa");
  failed = true;
}

const entry = readFileSync(join(shell, "src", "main.tsx"), "utf8");
if (!entry.includes("document.documentElement.dir") || !entry.includes("textDirection")) {
  console.error("main.tsx must set the document direction from the locale");
  failed = true;
}

const css = readFileSync(join(shell, "src", "styles.css"), "utf8");
if (!css.includes("padding-inline") || !css.includes(":focus-visible")) {
  console.error("styles.css must use logical properties and visible focus styles");
  failed = true;
}

if (failed) process.exit(1);
console.log("shell contract: ok (rtl, logical css, focus, no local paths)");
