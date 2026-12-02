#!/usr/bin/env node
// Verifies that every locale catalogue defines exactly the same Fluent ids.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const localesDir = join(import.meta.dirname, "..", "locales");
const catalogs = readdirSync(localesDir).filter((name) => !name.startsWith("."));
if (catalogs.length < 2) {
  console.error("expected at least two locale catalogs under locales/");
  process.exit(1);
}

const idsOf = (text) =>
  [...text.matchAll(/^\s*([a-zA-Z][\w-]*)\s*=/gm)].map((m) => m[1]);

const [base, ...others] = catalogs;
const baseIds = idsOf(readFileSync(join(localesDir, base, "main.ftl"), "utf8"));

let failed = false;
for (const locale of others) {
  const ids = idsOf(readFileSync(join(localesDir, locale, "main.ftl"), "utf8"));
  const missing = baseIds.filter((id) => !ids.includes(id));
  const extra = ids.filter((id) => !baseIds.includes(id));
  if (missing.length || extra.length) {
    failed = true;
    console.error(
      `locale ${locale}: missing ${JSON.stringify(missing)} extra ${JSON.stringify(extra)}`
    );
  }
}

if (failed) process.exit(1);
console.log(`i18n parity: ok (${catalogs.join(", ")})`);
