// Mirrors `coresmart_core::workshop::CompareRow` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** One row of the comparison view. */
export type CompareRow = {
  id: string,
  text: string,
  tag: string,
  value: number,
  difficulty: number,
  difference: number,
  scored: boolean,
  parked: boolean,
  picked: boolean,
  suggested: boolean,
};
