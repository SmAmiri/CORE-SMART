import { invoke } from "@tauri-apps/api/core";
import type { ReviewQueue } from "./generated/ReviewQueue";
import type { GitIndicator } from "./generated/GitIndicator";

export function reviewQueue(root: string): Promise<ReviewQueue> {
  return invoke<ReviewQueue>("review_queue", { root });
}

export function gitIndicator(root: string, id: string): Promise<GitIndicator> {
  return invoke<GitIndicator>("git_indicator", { root, id });
}

export function statusKey(status: string): string {
  return "status-" + status;
}

export function auditKindKey(kind: string): string {
  return "audit-" + kind;
}
