import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import type { BoardColumn } from "./generated/BoardColumn";
import type { BoardView } from "./generated/BoardView";
import { columnLabel, getFolderBoard } from "./folderBoard";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const view: BoardView = {
  has_manifest: true,
  binding: "tasks",
  kind: "folder",
  state: "valid",
  columns: [
    { status: "todo", name_key: "pack-col-todo", cards: [] },
    { status: "doing", name_key: "pack-col-doing", cards: [] },
    { status: "done", name_key: "pack-col-done", cards: [] },
  ],
  diagnostics: [],
  total: 0,
};

describe("folder-backed board", () => {
  it("calls the read-only folder_board_view command", async () => {
    vi.mocked(invoke).mockResolvedValue(view);
    await expect(getFolderBoard("synthetic/path")).resolves.toEqual(view);
    expect(invoke).toHaveBeenCalledWith("folder_board_view", { path: "synthetic/path" });
  });

  it("uses the pack name key when one is declared", () => {
    expect(columnLabel("en", view.columns[0])).toBe("Todo");
    expect(columnLabel("fa", view.columns[0])).toBe("انجام‌نشده");
  });

  it("falls back to the raw status for an unnamed column", () => {
    const column: BoardColumn = { status: "custom", name_key: null, cards: [] };
    expect(columnLabel("en", column)).toBe("custom");
  });
});
