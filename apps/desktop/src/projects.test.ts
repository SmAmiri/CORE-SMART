import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import {
  addExistingProject,
  inspectExistingProject,
  createProject,
  createSessionGate,
  forgetProjectPath,
  listProjects,
  needsFolder,
  openSavedProject,
  PROJECT_ERROR_CODES,
  projectErrorKey,
  reconnectProject,
  removeProject,
  renameProject,
  ensureIdeation,
  ideationStatus,
  ideationComplete,
  startProject,
  updateProjectStart,
} from "./projects";
import { translate } from "./i18n";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("project IPC", () => {
  it("calls each typed project command with its arguments", async () => {
    vi.mocked(invoke).mockResolvedValue([]);
    await listProjects();
    expect(invoke).toHaveBeenLastCalledWith("list_projects");
    await addExistingProject("/synthetic/alpha", true);
    expect(invoke).toHaveBeenLastCalledWith("add_existing_project", {
      path: "/synthetic/alpha",
      remember: true,
    });
    await addExistingProject("/synthetic/article", false, "Article draft");
    expect(invoke).toHaveBeenLastCalledWith("add_existing_project", {
      path: "/synthetic/article",
      remember: false,
      name: "Article draft",
    });
    await inspectExistingProject("/synthetic/article");
    expect(invoke).toHaveBeenLastCalledWith("inspect_existing_project", {
      path: "/synthetic/article",
    });
    await openSavedProject("p1");
    expect(invoke).toHaveBeenLastCalledWith("open_saved_project", { id: "p1" });
    await reconnectProject("p1", "/synthetic/moved", false);
    expect(invoke).toHaveBeenLastCalledWith("reconnect_project", {
      id: "p1",
      path: "/synthetic/moved",
      remember: false,
    });
    await forgetProjectPath("p1");
    expect(invoke).toHaveBeenLastCalledWith("forget_project_path", { id: "p1" });
    await removeProject("p2");
    expect(invoke).toHaveBeenLastCalledWith("remove_project", { id: "p2" });
    await createProject("/synthetic", "Gamma", "fa", false);
    expect(invoke).toHaveBeenLastCalledWith("create_project", {
      parent: "/synthetic",
      name: "Gamma",
      lang: "fa",
      remember: false,
    });
    const request = {
      name: "",
      start: { path: "no-idea" as const, name_status: "none" as const },
    };
    await startProject("/synthetic", request, "fa", true);
    expect(invoke).toHaveBeenLastCalledWith("start_project", {
      parent: "/synthetic",
      request,
      lang: "fa",
      remember: true,
    });
    await renameProject("p1", "Seed");
    expect(invoke).toHaveBeenLastCalledWith("rename_project", { id: "p1", name: "Seed" });
    await ideationStatus("/synthetic/alpha");
    expect(invoke).toHaveBeenLastCalledWith("ideation_status", { root: "/synthetic/alpha" });
    await ensureIdeation("/synthetic/alpha");
    expect(invoke).toHaveBeenLastCalledWith("ensure_ideation", { root: "/synthetic/alpha" });
    expect(ideationComplete({ present: ["a"], missing: [], blocked: [], created: [] })).toBe(true);
    expect(ideationComplete({ present: [], missing: ["a"], blocked: [], created: [] })).toBe(false);
    await updateProjectStart("p1", request.start);
    expect(invoke).toHaveBeenLastCalledWith("update_project_start", {
      id: "p1",
      start: request.start,
    });
  });
});

describe("project errors", () => {
  it("maps every backend code to a message present in both catalogues", () => {
    for (const code of PROJECT_ERROR_CODES) {
      const key = projectErrorKey(code);
      expect(key).toBe(`error-${code}`);
      expect(translate("en", key)).not.toBe(key);
      expect(translate("fa", key)).not.toBe(key);
    }
  });

  it("falls back to a generic open error for anything unknown", () => {
    expect(projectErrorKey("boom")).toBe("error-project-open-failed");
    expect(projectErrorKey(new Error("x"))).toBe("error-project-open-failed");
  });

  it("offers choosing the folder again for a missing, moved or unsaved location", () => {
    expect(needsFolder("project-folder-missing")).toBe(true);
    expect(needsFolder("project-path-not-saved")).toBe(true);
    expect(needsFolder("project-not-a-directory")).toBe(true);
    expect(needsFolder("project-folder-exists")).toBe(false);
    expect(needsFolder("project-registry-corrupt")).toBe(false);
  });
});

describe("session gate", () => {
  it("drops a late response from a project the user already left", async () => {
    const gate = createSessionGate();
    const applied: string[] = [];
    let releaseAlpha: (value: string) => void = () => undefined;
    const alpha = new Promise<string>((resolve) => {
      releaseAlpha = resolve;
    });

    async function open(load: Promise<string>): Promise<void> {
      const ticket = gate.next();
      const value = await load;
      if (gate.isCurrent(ticket)) applied.push(value);
    }

    const slow = open(alpha);
    await open(Promise.resolve("beta"));
    releaseAlpha("alpha");
    await slow;
    expect(applied).toEqual(["beta"]);
  });

  it("invalidates pending work when the user returns to the project list", () => {
    const gate = createSessionGate();
    const ticket = gate.next();
    gate.next(); // Change project
    expect(gate.isCurrent(ticket)).toBe(false);
  });
});
