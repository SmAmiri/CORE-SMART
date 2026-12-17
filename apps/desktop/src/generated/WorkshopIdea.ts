// Mirrors `coresmart_core::workshop::Idea` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/**
 * One idea in the workshop. `links` holds ids of other ideas (never indexes);
 * each pair appears once, on both ends.
 */
export type Idea = {
  id: string,
  text: string,
  tag: string,
  value: number,
  difficulty: number,
  scored: boolean,
  parked: boolean,
  picked: boolean,
  links: Array<string>,
};
