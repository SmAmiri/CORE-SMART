#!/usr/bin/env node
// Verifies that every locale catalogue defines exactly the same Fluent ids and
// that the Persian catalogue follows the approved Persian UX rules.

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

const read = (locale) => readFileSync(join(localesDir, locale, "main.ftl"), "utf8");

const [base, ...others] = catalogs;
const baseIds = idsOf(read(base));

let failed = false;

// Exactly one definition per id in the reference catalogue.
const duplicates = baseIds.filter((id, index) => baseIds.indexOf(id) !== index);
if (duplicates.length) {
  failed = true;
  console.error(`${base}: duplicate ids ${JSON.stringify([...new Set(duplicates)])}`);
}

for (const locale of others) {
  const ids = idsOf(read(locale));
  const missing = baseIds.filter((id) => !ids.includes(id));
  const extra = ids.filter((id) => !baseIds.includes(id));
  const repeated = ids.filter((id, index) => ids.indexOf(id) !== index);
  if (missing.length || extra.length || repeated.length) {
    failed = true;
    console.error(
      `locale ${locale}: missing ${JSON.stringify(missing)} extra ${JSON.stringify(extra)} duplicate ${JSON.stringify([...new Set(repeated)])}`
    );
  }
}

// Persian typography rules: see docs/PERSIAN-UX.md.
const brokenPersian = [
  "پروژههای",
  "تصمیمها",
  "فایلهای",
  "جدولهای",
  "پوشههای",
  "نمیشود",
  "پیشنمایش",
];

// Wording the maintainer reported as wrong; regression guard.
const rejectedPersian = [
  "ستون وضعیت مهم است",
  "سرستون مهم است",
  "جدول کاندید",
  "لاگ حسابرسی",
  "جادوگر مانیفست",
  "کابین استراتژیک",
  "منسوخ",
  "پروفایل",
  "فضای کاری",
  "درخواست تغییر",
  "ابتداکاری",
];

const faText = read("fa");
for (const phrase of [...brokenPersian, ...rejectedPersian]) {
  if (faText.includes(phrase)) {
    failed = true;
    console.error(`locales/fa/main.ftl: rejected Persian form ${phrase}`);
  }
}

if (failed) process.exit(1);
console.log(`i18n parity: ok (${catalogs.join(", ")}), Persian rules: ok`);
