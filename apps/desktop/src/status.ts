import type { BoardView } from "./generated/BoardView";
import type { Locale } from "./i18n";
import { diffLines, type DiffLine } from "./diff";
import { translate } from "./i18n";

export const CUSTOM_STATUS = "__custom__";

/** Distinct status values already present in the table's status column. */
export function statusChoices(view: BoardView): string[] {
  const seen = new Set<string>();
  for (const column of view.columns) {
    for (const card of column.cards) {
      if (card.status) seen.add(card.status);
    }
  }
  return Array.from(seen).sort((left, right) => left.localeCompare(right));
}

/** One-row before/after diff for a proposed status-cell change. */
export function cellDiff(before: string, after: string): DiffLine[] {
  return diffLines(before, after);
}

/** Persian digits where counts are shown in the RTL locale. */
export function formatCount(locale: Locale, count: number): string {
  return new Intl.NumberFormat(locale === "fa" ? "fa-IR" : "en-US").format(count);
}

export function originKey(origin: string): string {
  return origin === "ai" ? "origin-ai" : "origin-human";
}

/** Plain confirmation after approval: the file and its new value. */
export function approveMessage(locale: Locale, file: string, value: string): string {
  return translate(locale, "approve-confirmation", { file, value });
}
