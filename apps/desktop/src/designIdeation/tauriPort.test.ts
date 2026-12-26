import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { createTauriDesignIdeationPort } from "./tauriPort";
import type { Design, Part } from "./model";

const invokeMock = vi.mocked(invoke);

function design(overrides: Partial<Design> = {}): Design {
  return {
    id: "dsn_01HZ0000000000000000000000",
    projectId: "prj_1",
    name: "طرح آزمون",
    product: "",
    need: "",
    form: "",
    description: "",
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

function part(overrides: Partial<Part> = {}): Part {
  return {
    id: "prt_01HZ0000000000000000000000",
    projectId: "prj_1",
    name: "بخش یک",
    role: "",
    usedByDesignIds: [design().id],
    items: [],
    status: "empty",
    subPartIds: [],
    subParts: [],
    tasks: [],
    decisions: [],
    problems: [],
    links: [],
    ...overrides,
  };
}

beforeEach(() => {
  invokeMock.mockReset();
});

describe("real Tauri DesignIdeationPort", () => {
  it("invokes the migration, design and part commands with projectId", async () => {
    invokeMock.mockResolvedValueOnce({
      migrated: true,
      backupDir: "/data/backups/design-ideation/hash/id",
      mapping: { projectId: "prj_1", plans: {}, sections: {} },
      warnings: [],
    });
    const port = createTauriDesignIdeationPort("prj_1");
    const report = await port.migrate("prj_1");
    expect(report.migrated).toBe(true);
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_migrate", {
      projectId: "prj_1",
    });

    const created = design();
    invokeMock.mockResolvedValueOnce(created);
    await expect(
      port.createDesign("prj_1", { name: "طرح آزمون" })
    ).resolves.toEqual(created);
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_create_design", {
      projectId: "prj_1",
      input: { name: "طرح آزمون" },
    });

    invokeMock.mockResolvedValueOnce([part()]);
    await port.listParts("prj_1");
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_list_parts", {
      projectId: "prj_1",
    });

    invokeMock.mockResolvedValueOnce(part());
    await port.updatePart(part().id, { role: "نقش" });
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_update_part", {
      projectId: "prj_1",
      partId: part().id,
      patch: { role: "نقش" },
    });

    invokeMock.mockResolvedValueOnce(part());
    await port.updateItem(part().id, "itm_01HZ0000000000000000000000", {
      done: true,
    });
    expect(invokeMock).toHaveBeenLastCalledWith("design_ideation_update_item", {
      projectId: "prj_1",
      partId: part().id,
      itemId: "itm_01HZ0000000000000000000000",
      subPartId: null,
      patch: { done: true },
    });
  });

  it("maps structured and string errors to DesignIdeationError codes", async () => {
    const port = createTauriDesignIdeationPort("prj_1");
    invokeMock.mockRejectedValueOnce({ code: "part-shared-readonly" });
    await expect(
      port.updatePart(part().id, { name: "نام" })
    ).rejects.toMatchObject({ code: "part-shared-readonly" });

    invokeMock.mockRejectedValueOnce("design-name-duplicate");
    await expect(
      port.createDesign("prj_1", { name: "تکراری" })
    ).rejects.toMatchObject({ code: "design-name-duplicate" });

    invokeMock.mockRejectedValueOnce("missing field `name`");
    await expect(port.getDesign(design().id)).rejects.toMatchObject({
      code: "design-ideation-error",
    });
  });

  it("publishes local change events and stops after unsubscribe", async () => {
    const port = createTauriDesignIdeationPort("prj_1");
    const listener = vi.fn();
    const unsubscribe = port.subscribe(listener);
    invokeMock.mockResolvedValueOnce(part());
    await port.addItem(part().id, { name: "مورد" });
    expect(listener).toHaveBeenCalledWith({
      projectId: "prj_1",
      partId: part().id,
      kind: "item",
    });
    unsubscribe();
    listener.mockClear();
    invokeMock.mockResolvedValueOnce(part());
    await port.updatePart(part().id, { role: "نقش" });
    expect(listener).not.toHaveBeenCalled();
  });

  it("generates real prefixed ULIDs for UI-created ids", () => {
    const port = createTauriDesignIdeationPort("prj_1");
    expect(port.newId("cap")).toMatch(/^cap_[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(port.newId("var")).toMatch(/^var_[0-9A-HJKMNP-TV-Z]{26}$/);
  });
});
