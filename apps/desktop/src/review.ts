import { invoke } from "@tauri-apps/api/core";
import type { ReviewQueue } from "./generated/ReviewQueue";

export function reviewQueue(root: string): Promise<ReviewQueue> {
  return invoke<ReviewQueue>("review_queue", { root });
}

export function statusKey(status: string): string {
  return "status-" + status;
}

export function auditKindKey(kind: string): string {
  return "audit-" + kind;
}
