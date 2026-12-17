// Mirrors `coresmart_core::workshop::RankedIdea` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** One ranked idea with its scores copied out. */
export type RankedIdea = {
  id: string,
  text: string,
  tag: string,
  value: number,
  difficulty: number,
  difference: number,
  parked: boolean,
  picked: boolean,
  scored: boolean,
};
