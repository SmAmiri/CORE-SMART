import { invoke } from "@tauri-apps/api/core";
import type { CellDiffView } from "./generated/CellDiffView";
import type { DecisionTarget } from "./generated/DecisionTarget";
import type { ProposalView } from "./generated/ProposalView";

export function decisionTarget(root: string, binding: string): Promise<DecisionTarget> {
  return invoke<DecisionTarget>("decision_target", { root, binding });
}

export function proposeDecision(
  root: string,
  binding: string,
  content: string
): Promise<ProposalView> {
  return invoke<ProposalView>("propose_decision", { root, binding, content });
}

export function statusPreview(
  root: string,
  binding: string,
  row: number,
  value: string,
  file: string | null
): Promise<CellDiffView> {
  return invoke<CellDiffView>("status_preview", { root, binding, row, value, file });
}

export function proposeStatus(
  root: string,
  binding: string,
  row: number,
  value: string,
  reason: string,
  file: string | null
): Promise<ProposalView> {
  return invoke<ProposalView>("propose_status", { root, binding, row, value, reason, file });
}

export function approveDecision(root: string, id: string): Promise<ProposalView> {
  return invoke<ProposalView>("approve_decision", { root, id });
}

export function rejectDecision(root: string, id: string): Promise<ProposalView> {
  return invoke<ProposalView>("reject_decision", { root, id });
}
