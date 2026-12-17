// Mirrors `coresmart_core::outline::OutlinePlan` (crates/coresmart-core/src/outline.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** One plan on the home graph. Its title and summary are editable. */
export type OutlinePlan = {
  id: string,
  title: string,
  summary: string,
};
