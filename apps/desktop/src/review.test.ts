import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { auditKindKey, reviewQueue, statusKey } from "./review";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("review queue IPC", () => {
  it("loads proposals and audit events through one typed command", async () => {
    const queue = { items: [], audit: [] };
    vi.mocked(invoke).mockResolvedValue(queue);
    await expect(reviewQueue("/synthetic")).resolves.toEqual(queue);
    expect(invoke).toHaveBeenCalledWith("review_queue", { root: "/synthetic" });
  });

  it("maps statuses and audit kinds to Fluent ids", () => {
    expect(statusKey("pending")).toBe("status-pending");
    expect(statusKey("stale")).toBe("status-stale");
    expect(auditKindKey("applied")).toBe("audit-applied");
  });
});
