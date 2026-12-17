import { invoke } from "@tauri-apps/api/core";
import type { Outline } from "./generated/Outline";
import type { OutlinePlan } from "./generated/OutlinePlan";

/** Read the CORE-SMART-owned home outline; opening writes nothing (ADR-0034). */
export function outlineView(root: string): Promise<Outline> {
  return invoke<Outline>("outline_view", { root });
}

/** Save the core summary; the core title uses the existing rename path. */
export function outlineSaveSummary(root: string, summary: string): Promise<Outline> {
  return invoke<Outline>("outline_save_summary", { root, summary });
}

/** The "+" of the home: one new plan in application data. */
export function outlineAddPlan(root: string, title: string, summary: string): Promise<OutlinePlan> {
  return invoke<OutlinePlan>("outline_add_plan", { root, title, summary });
}

/** Save one plan's title and summary from its own overview edit. */
export function outlineSavePlan(
  root: string,
  id: string,
  title: string,
  summary: string
): Promise<Outline> {
  return invoke<Outline>("outline_save_plan", { root, id, title, summary });
}
