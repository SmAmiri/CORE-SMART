import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { describe, expect, it, vi } from "vitest";
import {
  listRecentWorkspaces,
  matchesListed,
  openWorkspace,
  openedDate,
  pickDirectory,
  workspaceHash,
} from "./workspace";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));

describe("workspace IPC", () => {
  it("returns a directory chosen in the native dialog", async () => {
    vi.mocked(openDialog).mockResolvedValue("/synthetic/project");
    await expect(pickDirectory()).resolves.toBe("/synthetic/project");
    expect(openDialog).toHaveBeenCalledWith({ directory: true, multiple: false });

    vi.mocked(openDialog).mockResolvedValue(null);
    await expect(pickDirectory()).resolves.toBeNull();
  });

  it("opens a workspace through the typed command", async () => {
    const view = {
      name: "Synthetic Project",
      lang: "fa",
      has_manifest: true,
      bindings: [],
      diagnostics: [],
    };
    vi.mocked(invoke).mockResolvedValue(view);
    await expect(openWorkspace("/synthetic/project")).resolves.toEqual(view);
    expect(invoke).toHaveBeenCalledWith("open_workspace", { path: "/synthetic/project" });
  });

  it("lists recent workspaces without paths", async () => {
    const recent = [{ hash: "abc123", name: "Synthetic Project", opened_at: 1 }];
    vi.mocked(invoke).mockResolvedValue(recent);
    await expect(listRecentWorkspaces()).resolves.toEqual(recent);
    expect(invoke).toHaveBeenCalledWith("list_recent_workspaces");
  });

  it("hashes a picked folder through the typed command", async () => {
    vi.mocked(invoke).mockResolvedValue("c".repeat(64));
    await expect(workspaceHash("/synthetic/project")).resolves.toBe("c".repeat(64));
    expect(invoke).toHaveBeenCalledWith("workspace_hash", { path: "/synthetic/project" });
  });

  it("re-opens a listed project only when the picked folder has its hash", () => {
    expect(matchesListed("abc", "abc")).toBe(true);
    expect(matchesListed("abc", "abd")).toBe(false);
    expect(matchesListed("", "")).toBe(false);
  });

  it("formats when a project was last opened as YYYY-MM-DD", () => {
    expect(openedDate(new Date(2026, 11, 9, 10, 30).getTime())).toBe("2026-12-09");
    expect(openedDate(BigInt(new Date(2026, 0, 2).getTime()))).toBe("2026-01-02");
  });
});
