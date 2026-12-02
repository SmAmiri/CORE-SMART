import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { describe, expect, it, vi } from "vitest";
import { listRecentWorkspaces, openWorkspace, pickDirectory } from "./workspace";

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
});
