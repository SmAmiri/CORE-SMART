import { invoke } from "@tauri-apps/api/core";
import type { CompanionAnswer } from "./generated/CompanionAnswer";
import type { DecisionMemoryView } from "./generated/DecisionMemoryView";
import type { SessionView } from "./generated/SessionView";

export function getSession(root: string): Promise<SessionView> {
  return invoke<SessionView>("session_view", { path: root });
}

export function getDecisionMemory(root: string): Promise<DecisionMemoryView> {
  return invoke<DecisionMemoryView>("decision_memory_view", { path: root });
}

export function askCompanion(root: string, question: string): Promise<CompanionAnswer> {
  return invoke<CompanionAnswer>("companion_ask", { path: root, question });
}
