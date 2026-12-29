/**
 * Localized strings and error mapping for the design ideation page.
 * Locale catalogs live in locales/<locale>/main.ftl; Persian stays the
 * default so callers without a locale keep the RTL text.
 */

import { translate, type Locale } from "../i18n";

/** Text fields auto-save after this many milliseconds (BUILD v2 §6.4). */
export const TEXT_SAVE_DELAY_MS = 500;

export const LOAD_ERROR_MESSAGE = translate("fa", "di-load-error");

const ERROR_KEYS: Record<string, string> = {
  "design-not-found": "di-err-design-not-found",
  "design-name-empty": "di-err-design-name-empty",
  "design-name-duplicate": "di-err-design-name-duplicate",
  "part-not-found": "di-err-part-not-found",
  "part-name-empty": "di-err-part-name-empty",
  "part-shared-readonly": "di-err-part-shared-readonly",
  "part-shared-detach-only": "di-err-part-shared-detach-only",
  "part-project-mismatch": "di-err-part-project-mismatch",
  "item-not-found": "di-err-item-not-found",
  "item-name-empty": "di-err-item-name-empty",
  "item-kind-invalid": "di-err-item-kind-invalid",
  "subpart-not-found": "di-err-subpart-not-found",
  "subpart-name-empty": "di-err-subpart-name-empty",
  "task-not-found": "di-err-task-not-found",
  "task-name-empty": "di-err-task-name-empty",
  "verdict-invalid": "di-err-verdict-invalid",
  "pass-requires-result-evidence": "di-err-pass-requires-result-evidence",
  "task-done-current": "di-err-task-done-current",
  "decision-not-found": "di-err-decision-not-found",
  "decision-text-empty": "di-err-decision-text-empty",
  "problem-not-found": "di-err-problem-not-found",
  "problem-text-empty": "di-err-problem-text-empty",
  "link-not-found": "di-err-link-not-found",
  "link-name-empty": "di-err-link-name-empty",
  "link-role-invalid": "di-err-link-role-invalid",
  "status-computed": "di-err-status-computed",
  "reorder-invalid": "di-err-reorder-invalid",
  "design-ideation-invalid": "di-err-design-ideation-invalid",
  "design-ideation-encode": "di-err-design-ideation-encode",
  "migration-source-invalid": "di-err-migration-source-invalid",
  "migration-conflict": "di-err-migration-conflict",
  "backup-failed": "di-err-backup-failed",
  io: "di-err-io",
};

export const SAVE_ERROR_MESSAGE = translate("fa", "di-save-error");
export const COPY_ERROR_MESSAGE = translate("fa", "di-copy-error");

export function loadErrorMessage(locale: Locale = "fa"): string {
  return translate(locale, "di-load-error");
}

export function copyErrorMessage(locale: Locale = "fa"): string {
  return translate(locale, "di-copy-error");
}

export function saveErrorMessage(locale: Locale = "fa"): string {
  return translate(locale, "di-save-error");
}

/** Map a port error to a localized message; never expose raw codes to users. */
export function errorMessage(error: unknown, locale: Locale = "fa"): string {
  if (error && typeof error === "object" && "code" in error) {
    const code = String((error as { code?: unknown }).code ?? "");
    const key = ERROR_KEYS[code];
    if (key) return translate(locale, key);
  }
  return translate(locale, "di-save-error");
}
