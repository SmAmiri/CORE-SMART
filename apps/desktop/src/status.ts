import type { BoardView } from "./generated/BoardView";
import type { Locale } from "./i18n";
import type { GitIndicator } from "./generated/GitIndicator";
import { translate } from "./i18n";
import { diffLines, type DiffLine } from "./diff";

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

export function relativeCommitTime(locale: Locale, seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);
  if (seconds < 0) return translate(locale, "git-time-under-minute");
  if (minutes < 1) return translate(locale, "git-time-under-minute");
  if (hours < 1) return translate(locale, "git-time-minutes", { count: formatCount(locale, minutes) });
  if (days < 1) return translate(locale, "git-time-hours", { count: formatCount(locale, hours) });
  return translate(locale, "git-time-days", { count: formatCount(locale, days) });
}

export function gitIndicatorMessage(locale: Locale, indicator: GitIndicator): string {
  if (indicator.state === "clean") {
    return translate(locale, "git-clean", {
      time: relativeCommitTime(locale, indicator.last_commit_seconds ?? 0),
    });
  }
  if (indicator.state === "dirty-target") {
    return translate(locale, indicator.commit_on_apply ? "git-dirty-target-commit" : "git-dirty-target");
  }
  if (indicator.state === "dirty-other") return translate(locale, "git-dirty-other");
  return translate(locale, "git-not-repository");
}

export function gitIndicatorTone(state: string): "success" | "warning" | "strong-warning" | "neutral" {
  if (state === "clean") return "success";
  if (state === "dirty-target") return "strong-warning";
  if (state === "dirty-other") return "warning";
  return "neutral";
}

export function originKey(origin: string): string {
  return origin === "ai" ? "origin-ai" : "origin-human";
}
