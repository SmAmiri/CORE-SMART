import { invoke } from "@tauri-apps/api/core";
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

export function approveDecision(root: string, id: string): Promise<ProposalView> {
  return invoke<ProposalView>("approve_decision", { root, id });
}
