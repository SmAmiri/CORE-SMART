import { invoke } from "@tauri-apps/api/core";
import type { CockpitView } from "./generated/CockpitView";

export function getCockpit(root: string): Promise<CockpitView> {
  return invoke<CockpitView>("cockpit_view", { path: root });
}

export function cockpitCounts(view: CockpitView): { fresh: number; stale: number; unknown: number } {
  return {
    fresh: view.slots.filter((slot) => slot.freshness === "fresh").length,
    stale: view.slots.filter((slot) => slot.freshness === "stale").length,
    unknown: view.slots.filter((slot) => slot.freshness === "unknown").length,
  };
}

export function slotKey(id: string): string {
  return "cockpit-slot-" + id;
}

export function freshnessKey(value: string): string {
  return "freshness-" + value;
}

export function anomalyKey(code: string): string {
  return "anomaly-" + code;
}
