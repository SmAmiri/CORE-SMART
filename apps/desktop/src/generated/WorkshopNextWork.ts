// Mirrors `coresmart_core::workshop::NextWork` and `Counts`
// (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** Counters that drive the stage gates. */
export type Counts = {
  ideas: number,
  scored: number,
  picked: number,
  filled_sections: number,
};

/**
 * The next stage to work on, plus the counters behind it. Data only; the
 * caller formats any message.
 */
export type NextWork = {
  reached: number,
  derived: number,
  next: number,
  counts: Counts,
};
