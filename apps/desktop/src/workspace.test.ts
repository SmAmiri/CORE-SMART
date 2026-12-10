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
  locateProject,
  rememberProject,
  forgetProject,
  relinkProject,
  createProject,
  projectErrorCode,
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

  it("calls the project-list commands with typed arguments", async () => {
    vi.mocked(invoke).mockResolvedValue({ state: "ready", path: "/synthetic/a" });
    await expect(locateProject("h1")).resolves.toEqual({ state: "ready", path: "/synthetic/a" });
    expect(invoke).toHaveBeenCalledWith("locate_project", { hash: "h1" });
    vi.mocked(invoke).mockResolvedValue(undefined);
    await rememberProject("/synthetic/a");
    expect(invoke).toHaveBeenCalledWith("remember_project", { path: "/synthetic/a" });
    await forgetProject("h1");
    expect(invoke).toHaveBeenCalledWith("forget_project", { hash: "h1" });
    vi.mocked(invoke).mockResolvedValue("h2");
    await relinkProject("h1", "/synthetic/b");
    expect(invoke).toHaveBeenCalledWith("relink_project", { hash: "h1", path: "/synthetic/b" });
    vi.mocked(invoke).mockResolvedValue("/synthetic/parent/new");
    await expect(createProject("/synthetic/parent", "new", "fa", false)).resolves.toBe("/synthetic/parent/new");
    expect(invoke).toHaveBeenCalledWith("create_project", { parent: "/synthetic/parent", name: "new", lang: "fa", remember: false });
  });

  it("maps command failures to known codes and anything else to failed", () => {
    expect(projectErrorCode("exists")).toBe("exists");
    expect(projectErrorCode(new Error("already-listed"))).toBe("already-listed");
    expect(projectErrorCode("disk on fire")).toBe("failed");
    expect(projectErrorCode(undefined)).toBe("failed");
  });
});
