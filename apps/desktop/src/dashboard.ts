import { invoke } from "@tauri-apps/api/core";
import type { DashboardList } from "./generated/DashboardList";
import type { DashboardRow } from "./generated/DashboardRow";
import type { DashboardView } from "./generated/DashboardView";

export function getDashboard(root: string): Promise<DashboardView> {
  return invoke<DashboardView>("dashboard_view", { path: root });
}

/** The one row the project marks as current, if exactly one is marked. */
export function currentRow(list: DashboardList): DashboardRow | null {
  const marked = list.rows.filter((row) => row.current);
  return marked.length === 1 ? marked[0] : null;
}

/** Row to show first: the stored choice when it still exists, else the current one. */
export function selectedRow(list: DashboardList, key: string | null): DashboardRow | null {
  if (key) {
    const found = list.rows.find((row) => row.key === key);
    if (found) return found;
  }
  return currentRow(list) ?? list.rows[0] ?? null;
}

export type SectionTasks =
  | { kind: "tasks"; rows: DashboardRow[] }
  | { kind: "not-current" }
  | { kind: "unknown-scope" }
  | { kind: "unbound" };

/**
 * Tasks for a selected section. The `tasks` binding lists the tasks of the
 * current section only (ADR-0028); other sections never get invented tasks.
 */
export function tasksForSection(view: DashboardView, sectionKey: string | null): SectionTasks {
  if (view.tasks.state === "missing-binding") return { kind: "unbound" };
  if (!view.tasks_section) return { kind: "unknown-scope" };
  if (sectionKey !== view.tasks_section) return { kind: "not-current" };
  return { kind: "tasks", rows: view.tasks.rows };
}

export function dashboardStateKey(state: string): string {
  return "dashboard-state-" + state;
}

/** Diagnostics carry a detail after a colon (`unmatched-current:sections`). */
export function dashboardDiagnostic(code: string): { key: string; detail: string } {
  const [head, ...rest] = code.split(":");
  return { key: "dashboard-diagnostic-" + head, detail: rest.join(":") };
}

/** Files that can be opened as text; folders are shown, not opened. */
export function openable(relative: string, isFolder: boolean): boolean {
  return !isFolder && relative.toLowerCase().endsWith(".md");
}
