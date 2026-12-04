import { invoke } from "@tauri-apps/api/core";
import type { BoardView } from "./generated/BoardView";
import type { OnboardDiagnostic } from "./generated/OnboardDiagnostic";
import type { OnboardReport } from "./generated/OnboardReport";
import type { StatusPreview } from "./generated/StatusPreview";
import type { TableCandidate } from "./generated/TableCandidate";
import type { TableSelection } from "./generated/TableSelection";

const DIAGNOSTIC_CODES = [
  "missing-binding",
  "missing-file",
  "ambiguous-header",
  "unreadable-table",
  "unicode-mismatch",
];

export function candidateKey(candidate: TableCandidate): string {
  return candidate.relative + ":" + candidate.line;
}

export function diagnosticKey(diagnostic: OnboardDiagnostic): string {
  return diagnostic.code + ":" + diagnostic.relative + ":" + diagnostic.line;
}

export function diagnosticLabelKey(code: string): string {
  return DIAGNOSTIC_CODES.includes(code) ? "onboard-code-" + code : "onboard-code-unknown";
}

export function reasonLabelKey(reason: string): string {
  return "onboard-reason-" + reason;
}

export function usableCandidates(report: OnboardReport): TableCandidate[] {
  return report.candidates.filter((candidate) => candidate.usable);
}

export function selectionFor(
  candidate: TableCandidate,
  statusHeader: string,
  titleHeader: string | null
): TableSelection {
  return {
    relative: candidate.relative,
    line: candidate.line,
    status_header: statusHeader,
    title_header: titleHeader || null,
  };
}

export function getOnboardReport(root: string): Promise<OnboardReport> {
  return invoke<OnboardReport>("onboard_scan", { path: root });
}

export function getDistinctStatuses(root: string, selection: TableSelection): Promise<StatusPreview> {
  return invoke<StatusPreview>("onboard_distinct", { path: root, selection });
}

export function getOnboardPreview(root: string, selection: TableSelection): Promise<BoardView> {
  return invoke<BoardView>("onboard_preview", { path: root, selection });
}
