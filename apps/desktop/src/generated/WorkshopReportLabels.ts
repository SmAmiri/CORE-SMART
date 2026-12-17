// Mirrors `coresmart_core::workshop::ReportLabels` (crates/coresmart-core/src/workshop.rs).
// Kept by hand: the kernel types are not exported through ts-rs.

/**
 * Labels supplied by the caller for the Markdown report. The core formats only
 * structure (headings, lists); it never hard-codes a locale word.
 */
export type ReportLabels = {
  title: string,
  description: string,
  sections: string,
  section_titles: Array<string>,
  parts: string,
  parts_empty: string,
  shared_with_plans: string,
  exclusive_to_plan: string,
  active_ideas: string,
  parked_ideas: string,
  notes_title: string,
  note_titles: Array<string>,
  untagged: string,
  selected: string,
  parked_marker: string,
  links_to: string,
  unscored: string,
  value: string,
  difficulty: string,
  empty_marker: string,
};
