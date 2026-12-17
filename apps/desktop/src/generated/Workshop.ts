// Mirrors `coresmart_core::workshop::Workshop` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

import type { Idea } from "./WorkshopIdea";
import type { Part } from "./WorkshopPart";

/**
 * The complete project ideation workshop. `reached` (1..=6) is sticky: after
 * every mutation it becomes `max(reached, derived)`, so unlocking a stage
 * survives later deletions. Stage 1 is the start step and is always reached.
 */
export type Workshop = {
  version: number,
  description: string,
  ideas: Array<Idea>,
  section_texts: Record<string, string>,
  parts: Array<Part>,
  notes: Record<string, string>,
  reached: number,
  conversions: Array<string>,
};
