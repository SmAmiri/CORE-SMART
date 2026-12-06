import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import type { BoardView } from "./generated/BoardView";
import { boardCardLabel, boardCount, boardDirection, boardDiagnostics, boardStateKey, getBoard } from "./board";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const view: BoardView = {
  has_manifest: true,
  binding: "tasks",
  kind: "table",
  state: "valid",
  columns: [
    {
      status: "doing",
      name_key: null,
      cards: [
        {
          id: "tasks:1",
          title: "Alpha",
          status: "doing",
          relative: "control/tasks.md",
          row: 1,
          row_hash: "abc123",
        },
      ],
    },
    { status: "todo", name_key: null, cards: [] },
  ],
  diagnostics: ["empty status value", "empty status value"],
  total: 1,
};

describe("board view model", () => {
  it("counts cards from the projected columns", () => {
    expect(boardCount(view)).toBe(1);
  });

  it("maps stable states and locales", () => {
    expect(boardStateKey("missing-binding")).toBe("board-state-missing-binding");
    expect(boardDirection("fa")).toBe("rtl");
    expect(boardDirection("en")).toBe("ltr");
  });

  it("keeps status visible in text, not only by colour", () => {
    expect(boardCardLabel("Alpha", "doing")).toBe("Alpha - doing");
  });

  it("deduplicates diagnostics without hiding them", () => {
    expect(boardDiagnostics(view)).toEqual(["empty status value"]);
  });
});

describe("typed board IPC wrapper", () => {
  it("calls the board_view command with the workspace path", async () => {
    vi.mocked(invoke).mockResolvedValue(view);
    await expect(getBoard("synthetic/path")).resolves.toEqual(view);
    expect(invoke).toHaveBeenCalledWith("board_view", { path: "synthetic/path" });
  });
});
