import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { approveDecision, decisionTarget, proposeDecision } from "./decision";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("decision IPC", () => {
  it("reads the editable region", async () => {
    const target = { binding: "status", kind: "field", current: "old" };
    vi.mocked(invoke).mockResolvedValue(target);
    await expect(decisionTarget("/synthetic", "status")).resolves.toEqual(target);
    expect(invoke).toHaveBeenCalledWith("decision_target", {
      root: "/synthetic",
      binding: "status",
    });
  });

  it("creates a proposal before any write", async () => {
    const proposal = {
      id: "01J",
      binding: "status",
      origin: "human",
      status: "pending",
      content: "new",
      base_hash: "abc",
    };
    vi.mocked(invoke).mockResolvedValue(proposal);
    await expect(proposeDecision("/synthetic", "status", "new")).resolves.toEqual(proposal);
    expect(invoke).toHaveBeenCalledWith("propose_decision", {
      root: "/synthetic",
      binding: "status",
      content: "new",
    });
  });

  it("applies only after explicit approval", async () => {
    vi.mocked(invoke).mockResolvedValue({ status: "applied" });
    await expect(approveDecision("/synthetic", "01J")).resolves.toEqual({ status: "applied" });
    expect(invoke).toHaveBeenCalledWith("approve_decision", { root: "/synthetic", id: "01J" });
  });
});
