import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import type { Design, Part } from "./designIdeation/model";
import {
  createHomeDesign,
  homeOutline,
  homePartDetails,
  loadHomeData,
  openItemCount,
  updateHomeDesign,
} from "./homeData";

const invokeMock = vi.mocked(invoke);

function part(overrides: Partial<Part> = {}): Part {
  return {
    id: "p1",
    projectId: "proj",
    name: "بخش یک",
    role: "",
    usedByDesignIds: ["d1"],
    items: [],
    status: "working",
    subPartIds: [],
    subParts: [],
    tasks: [],
    decisions: [],
    problems: [],
    links: [],
    ...overrides,
  };
}

function design(overrides: Partial<Design> = {}): Design {
  return {
    id: "d1",
    projectId: "proj",
    name: "طرح یک",
    product: "",
    need: "",
    form: "",
    description: "توضیح",
    originIdeaId: null,
    capabilities: [],
    variants: [],
    partIds: [],
    cells: [],
    notes: {},
    view: 0,
    showAll: false,
    ...overrides,
  };
}

const outline = {
  version: 1,
  project_summary: "خلاصه",
  plans: [],
  sections: [],
};

beforeEach(() => {
  invokeMock.mockReset();
});

describe("home data glue", () => {
  it("counts open items on the part and its subparts", () => {
    const rich = part({
      items: [
        { id: "i1", name: "a", description: "", kind: "task", done: false },
        { id: "i2", name: "b", description: "", kind: "task", done: true },
      ],
      subParts: [
        {
          id: "s1",
          name: "زیر",
          description: "",
          items: [
            { id: "i3", name: "c", description: "", kind: "task", done: false },
            { id: "i4", name: "d", description: "", kind: "task", done: undefined },
          ],
          tasks: [],
          decisions: [],
          problems: [],
          links: [],
          status: "working",
        },
      ],
    });
    expect(openItemCount(rich)).toBe(3);
  });

  it("derives the home outline from Designs and Parts", () => {
    const data = {
      projectSummary: "خلاصه",
      designs: [design({ id: "d1", name: "طرح یک", description: "توضیح" })],
      parts: [part({ usedByDesignIds: ["d1", "d2"] })],
    };
    expect(homeOutline(data)).toEqual({
      version: 1,
      project_summary: "خلاصه",
      plans: [{ id: "d1", title: "طرح یک", summary: "توضیح" }],
      sections: [{ id: "p1", name: "بخش یک", plan_ids: ["d1", "d2"] }],
    });
  });

  it("exposes open item counters and status per part", () => {
    const details = homePartDetails([
      part({ id: "a", status: "done" }),
      part({ id: "b", status: "empty" }),
    ]);
    expect(details).toEqual({
      a: { openItems: 0, status: "done" },
      b: { openItems: 0, status: "empty" },
    });
  });

  it("loads the legacy summary, migrates once and reads designs with their parts", async () => {
    const full = design({ id: "d1" });
    const parts = [part()];
    invokeMock.mockImplementation(async (command: string) => {
      switch (command) {
        case "outline_view":
          return outline;
        case "design_ideation_migrate":
          return { migrated: false, backupDir: null, mapping: { projectId: "proj", plans: {}, sections: {} }, warnings: [] };
        case "design_ideation_list_designs":
          return [{ id: "d1", name: "طرح یک" }];
        case "design_ideation_list_parts":
          return parts;
        case "design_ideation_get_design":
          return full;
        default:
          throw new Error(`unexpected ${command}`);
      }
    });
    const data = await loadHomeData("proj", "/tmp/proj");
    expect(data).toEqual({ projectSummary: "خلاصه", designs: [full], parts });
    expect(invokeMock).toHaveBeenCalledWith("design_ideation_migrate", { projectId: "proj" });
  });

  it("creates and updates a design through the ideation store", async () => {
    const created = design({ id: "d9", name: ""+ "طرح تازه" });
    invokeMock.mockResolvedValueOnce(created);
    await expect(createHomeDesign("proj", created.name)).resolves.toEqual(created);
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_create_design", {
      projectId: "proj",
      input: { name: created.name },
    });
    const updated = design({ id: "d9", name: "نام تازه", description: "توضیح تازه" });
    invokeMock.mockResolvedValueOnce(updated);
    await expect(
      updateHomeDesign("proj", "d9", { name: "نام تازه", description: "توضیح تازه" })
    ).resolves.toEqual(updated);
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_update_design", {
      projectId: "proj",
      designId: "d9",
      patch: { name: "نام تازه", description: "توضیح تازه" },
    });
  });
});
