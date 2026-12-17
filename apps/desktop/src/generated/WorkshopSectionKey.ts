// Mirrors `coresmart_core::workshop::SectionKey` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/** Stable key of one of the six text design sections (`parts` is separate). */
export type SectionKey =
  | "problem_goal"
  | "audience_scenario"
  | "scope"
  | "questions_decisions"
  | "roadmap"
  | "risks";
