import type { HubView } from "./generated/HubView";

export function bindingCounts(view: HubView): { present: number; missing: number } {
  return {
    present: view.bindings.filter((row) => row.present).length,
    missing: view.bindings.filter((row) => !row.present).length,
  };
}

export function shortHash(hash: string): string {
  return hash.slice(0, 8);
}
