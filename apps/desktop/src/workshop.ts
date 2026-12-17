import { invoke } from "@tauri-apps/api/core";
import type { CompareRow } from "./generated/WorkshopCompareRow";
import type { WorkshopConversion } from "./generated/WorkshopConversion";
import type { Idea } from "./generated/WorkshopIdea";
import type { NextWork } from "./generated/WorkshopNextWork";
import type { NoteKey } from "./generated/WorkshopNoteKey";
import type { Part } from "./generated/WorkshopPart";
import type { RankedIdea } from "./generated/WorkshopRankedIdea";
import type { ReportLabels } from "./generated/WorkshopReportLabels";
import type { SectionKey } from "./generated/WorkshopSectionKey";
import type { Workshop } from "./generated/Workshop";

/** Read the project workshop; reading never creates its file (ADR-0036). */
export function workshopLoad(projectId: string): Promise<Workshop> {
  return invoke<Workshop>("workshop_load", { projectId });
}

/** Counters and next stage for the project workshop; reads only. */
export function workshopNextWork(projectId: string): Promise<NextWork> {
  return invoke<NextWork>("workshop_next_work", { projectId });
}

/** Suggested picks for the project workshop; reads only. */
export function workshopSuggestPick(projectId: string): Promise<Array<RankedIdea>> {
  return invoke<Array<RankedIdea>>("workshop_suggest_pick", { projectId });
}

/** Comparison rows for the project workshop; reads only. */
export function workshopCompareRows(projectId: string): Promise<Array<CompareRow>> {
  return invoke<Array<CompareRow>>("workshop_compare_rows", { projectId });
}

/** Set the workshop's free description; null clears it. */
export function workshopSetDescription(
  projectId: string,
  text: string | null
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_description", { projectId, text });
}

/** Add one idea and return the created idea. */
export function workshopAddIdea(projectId: string, text: string): Promise<Idea> {
  return invoke<Idea>("workshop_add_idea", { projectId, text });
}

/** Rename one idea; empty text is refused by the kernel. */
export function workshopRenameIdea(
  projectId: string,
  id: string,
  text: string
): Promise<Workshop> {
  return invoke<Workshop>("workshop_rename_idea", { projectId, id, text });
}

/** Delete one idea and strip its links. */
export function workshopDeleteIdea(projectId: string, id: string): Promise<Workshop> {
  return invoke<Workshop>("workshop_delete_idea", { projectId, id });
}

/** Set one idea's free-form tag. */
export function workshopSetTag(
  projectId: string,
  id: string,
  tag: string
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_tag", { projectId, id, tag });
}

/** Set one idea's value and difficulty scores. */
export function workshopSetScores(
  projectId: string,
  id: string,
  value: number,
  difficulty: number
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_scores", {
    projectId,
    id,
    value,
    difficulty,
  });
}

/** Park or unpark one idea. */
export function workshopSetParked(
  projectId: string,
  id: string,
  parked: boolean
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_parked", { projectId, id, parked });
}

/** Pick or unpick one idea. */
export function workshopSetPicked(
  projectId: string,
  id: string,
  picked: boolean
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_picked", { projectId, id, picked });
}

/** Link two ideas. */
export function workshopLinkIdeas(
  projectId: string,
  first: string,
  second: string
): Promise<Workshop> {
  return invoke<Workshop>("workshop_link_ideas", { projectId, first, second });
}

/** Remove a link between two ideas. */
export function workshopUnlinkIdeas(
  projectId: string,
  first: string,
  second: string
): Promise<Workshop> {
  return invoke<Workshop>("workshop_unlink_ideas", { projectId, first, second });
}

/** Set one design-section text; null clears it. */
export function workshopSetSectionText(
  projectId: string,
  key: SectionKey,
  text: string | null
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_section_text", { projectId, key, text });
}

/** Add one design part and return the created part. */
export function workshopAddPart(
  projectId: string,
  text: string,
  shared: boolean
): Promise<Part> {
  return invoke<Part>("workshop_add_part", { projectId, text, shared });
}

/** Rename one design part; empty text is refused by the kernel. */
export function workshopRenamePart(
  projectId: string,
  id: string,
  text: string
): Promise<Workshop> {
  return invoke<Workshop>("workshop_rename_part", { projectId, id, text });
}

/** Mark one design part as shared or exclusive. */
export function workshopSetPartShared(
  projectId: string,
  id: string,
  shared: boolean
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_part_shared", { projectId, id, shared });
}

/** Delete one design part. */
export function workshopDeletePart(projectId: string, id: string): Promise<Workshop> {
  return invoke<Workshop>("workshop_delete_part", { projectId, id });
}

/** Set the user's note for one stage; null clears it. */
export function workshopSetNote(
  projectId: string,
  key: NoteKey,
  text: string | null
): Promise<Workshop> {
  return invoke<Workshop>("workshop_set_note", { projectId, key, text });
}

/** Convert the workshop into one fresh plan in application data. */
export function workshopConvertToPlan(
  projectId: string,
  title: string,
  summary: string
): Promise<WorkshopConversion> {
  return invoke<WorkshopConversion>("workshop_convert_to_plan", {
    projectId,
    title,
    summary,
  });
}

/**
 * Retry recording an existing unrecorded plan from the workshop; creates no
 * plan. Use the `plan_id` from a `WorkshopConvertError` record failure.
 */
export function workshopRecordConversion(
  projectId: string,
  planId: string
): Promise<WorkshopConversion> {
  return invoke<WorkshopConversion>("workshop_record_conversion", {
    projectId,
    planId,
  });
}

/** Read a local .txt/.md file for import; never stores or writes anything. */
export function workshopReadImportFile(path: string): Promise<string> {
  return invoke<string>("workshop_read_import_file", { path });
}

/** Export the Markdown report to an explicit absolute file path. */
export function workshopExportReport(
  projectId: string,
  path: string,
  labels: ReportLabels
): Promise<string> {
  return invoke<string>("workshop_export_report", { projectId, path, labels });
}

/** Build the Markdown report string for copying to the clipboard. */
export function workshopReport(
  projectId: string,
  labels: ReportLabels
): Promise<string> {
  return invoke<string>("workshop_report", { projectId, labels });
}

/** Build the build-instruction text for copying to the clipboard. */
export function workshopInstructionText(
  projectId: string,
  prefix: string,
  labels: ReportLabels
): Promise<string> {
  return invoke<string>("workshop_instruction_text", { projectId, prefix, labels });
}
