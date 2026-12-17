// Mirrors `crate::workshop::WorkshopConversion` (apps/desktop/src-tauri/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

import type { Outline } from "./Outline";
import type { OutlinePlan } from "./OutlinePlan";
import type { Workshop } from "./Workshop";

/**
 * Result of converting a workshop into a plan: the created plan id, the
 * updated workshop (with the conversion recorded), the created plan and the
 * updated outline.
 */
export type WorkshopConversion = {
  plan_id: string,
  workshop: Workshop,
  plan: OutlinePlan,
  outline: Outline,
};
