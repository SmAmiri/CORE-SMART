// Mirrors `crate::workshop::WorkshopConversion` (apps/desktop/src-tauri/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

import type { Design } from "../designIdeation/model";
import type { Outline } from "./Outline";
import type { OutlinePlan } from "./OutlinePlan";
import type { Workshop } from "./Workshop";

/**
 * Result of converting a workshop into a plan: the created design id (kept as
 * `plan_id` for compatibility), the updated workshop (with the conversion
 * recorded), the outline-plan projection, the derived outline and the created
 * design.
 */
export type WorkshopConversion = {
  plan_id: string,
  workshop: Workshop,
  plan: OutlinePlan,
  outline: Outline,
  design: Design,
};
