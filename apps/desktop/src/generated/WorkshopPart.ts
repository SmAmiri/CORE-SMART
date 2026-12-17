// Mirrors `coresmart_core::workshop::Part` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** One project fragment on the design canvas. `shared` is a stored flag. */
export type Part = {
  id: string,
  text: string,
  shared: boolean,
};
