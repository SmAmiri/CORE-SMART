import { invoke } from "@tauri-apps/api/core";
import type { SearchView } from "./generated/SearchView";
import type { Locale } from "./i18n";

export type SearchPhase = "idle" | "loading" | "empty" | "no-results" | "results" | "error";

/**
 * The operator examples are Latin tokens. They are shown as one isolated LTR
 * block inside the Persian hint so the Persian sentence keeps its punctuation.
 */
export const SEARCH_OPERATORS = "path: · section: · task:any|open|done · OR";

export function searchView(root: string, query: string): Promise<SearchView> {
  return invoke<SearchView>("search_view", { path: root, query });
}

export function searchRebuild(root: string): Promise<string> {
  return invoke<string>("search_rebuild", { path: root });
}

export function searchOpen(root: string, relative: string): Promise<string> {
  return invoke<string>("search_open", { path: root, relative });
}

export function phaseFor(
  view: SearchView | null,
  loading: boolean,
  error: boolean,
  query: string
): SearchPhase {
  if (loading) return "loading";
  if (error) return "error";
  if (!query.trim()) return "empty";
  if (!view) return "loading";
  if (view.hits.length === 0) return "no-results";
  return "results";
}

export function moveActive(current: number, key: string, count: number): number {
  if (count === 0) return -1;
  if (key === "ArrowDown") return (current + 1) % count;
  if (key === "ArrowUp") return current <= 0 ? count - 1 : current - 1;
  return current;
}

export function relativeLabel(relative: string, absoluteRoot: string): string {
  const value = relative.replace(/\\/g, "/");
  if (absoluteRoot && value.startsWith(absoluteRoot)) return value.slice(absoluteRoot.length);
  return value;
}

export function escapeSnippet(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function stateKey(state: string): string {
  return "search-state-" + state;
}

export function kindKey(kind: string): string {
  return "search-kind-" + kind;
}
export function noResultsKey(state: string): string {
  if (state === "ready") return "search-no-results-ready";
  if (state === "stale") return "search-no-results-stale";
  if (state === "failed") return "search-no-results-failed";
  return "search-no-results-missing";
}

export function displayCount(count: number, locale: Locale): string {
  const value = String(count);
  if (locale !== "fa") return value;
  const digits = ["۰", "۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹"];
  return value.replace(/[0-9]/g, (ch) => digits[Number(ch)]);
}
