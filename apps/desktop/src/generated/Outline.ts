// Mirrors `coresmart_core::outline::Outline` (crates/coresmart-core/src/outline.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

import type { OutlinePlan } from "./OutlinePlan";
import type { OutlineSection } from "./OutlineSection";

/** The complete home outline, stored in application data (ADR-0034). */
export type Outline = {
  version: number,
  project_summary: string,
  plans: Array<OutlinePlan>,
  sections: Array<OutlineSection>,
};
