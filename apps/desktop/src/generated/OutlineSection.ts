// Mirrors `coresmart_core::outline::OutlineSection` (crates/coresmart-core/src/outline.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/**
 * One section. `plan_ids` is the whole many-to-many link: one entity with
 * zero or more links, never copied per plan.
 */
export type OutlineSection = {
  id: string,
  name: string,
  plan_ids: Array<string>,
};
