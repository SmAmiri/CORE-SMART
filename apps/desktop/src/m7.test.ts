import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { askCompanion, getDecisionMemory, getSession } from "./m7";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("M7 thinking IPC wrappers", () => {
  it("opens a guided session read-only", async () => {
    const value = { has_manifest: true, steps: [] };
    vi.mocked(invoke).mockResolvedValue(value);
    await expect(getSession("synthetic/path")).resolves.toEqual(value);
    expect(invoke).toHaveBeenCalledWith("session_view", { path: "synthetic/path" });
  });

  it("opens decision memory read-only", async () => {
    const value = { state: "valid", records: [] };
    vi.mocked(invoke).mockResolvedValue(value);
    await expect(getDecisionMemory("synthetic/path")).resolves.toEqual(value);
    expect(invoke).toHaveBeenCalledWith("decision_memory_view", { path: "synthetic/path" });
  });

  it("asks the companion without applying anything", async () => {
    const value = { mode: "offline", text: "summary", citations: [], can_apply: false };
    vi.mocked(invoke).mockResolvedValue(value);
    await expect(askCompanion("synthetic/path", "what now?")).resolves.toEqual(value);
    expect(invoke).toHaveBeenCalledWith("companion_ask", {
      path: "synthetic/path",
      question: "what now?",
    });
  });
});
