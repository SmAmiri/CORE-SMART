/**
 * The app's two themes and the one default: the OS.
 *
 * The CSS already follows `prefers-color-scheme` when `data-theme` is absent.
 * A saved choice sets `data-theme="light"` or `data-theme="dark"` and wins over
 * the OS; no saved choice leaves the attribute off, so the app keeps following
 * the system until the user picks a mode. The choice is kept for the next run.
 */

export type Theme = "light" | "dark";

export const THEME_STORAGE_KEY = "coresmart-theme";

/** Only the two known values count as a saved choice. */
export function parseTheme(value: string | null): Theme | null {
  return value === "light" || value === "dark" ? value : null;
}

/** The OS preference as one of the two themes. */
export function systemTheme(prefersDark: boolean): Theme {
  return prefersDark ? "dark" : "light";
}

/** A saved explicit choice, or the OS preference when nothing was saved. */
export function resolveTheme(saved: Theme | null, system: Theme): Theme {
  return saved ?? system;
}

/** The saved choice, or null to keep following the OS. */
export function readSavedTheme(
  storage: Pick<Storage, "getItem"> | null | undefined
): Theme | null {
  if (!storage) return null;
  try {
    return parseTheme(storage.getItem(THEME_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Writes the explicit choice so the next run opens on it. */
export function saveTheme(
  storage: Pick<Storage, "setItem"> | null | undefined,
  theme: Theme
): void {
  if (!storage) return;
  try {
    storage.setItem(THEME_STORAGE_KEY, theme);
  } catch {
    // Storage can be full or blocked; the theme still applies this run.
  }
}

/** data-theme=light/dark wins over the OS; no attribute follows the OS. */
export function applyTheme(
  theme: Theme | null,
  root: HTMLElement | null | undefined
): void {
  if (!root) return;
  if (theme === null) {
    delete root.dataset.theme;
  } else {
    root.dataset.theme = theme;
  }
}
