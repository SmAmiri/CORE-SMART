import { describe, expect, it, vi } from "vitest";
import {
  createInMemoryDesignIdeationPort,
  emptyDesign,
} from "./inMemoryPort";
import {
  isItemOpen,
  itemKindLabel,
  openItemCount,
  partEffectiveStatus,
  subPartEffectiveStatus,
  withoutVariant,
  type Design,
  type Part,
} from "./model";

function design(id: string, name: string, overrides: Partial<Design> = {}): Design {
  return {
    ...emptyDesign({ id, projectId: "p1", name }),
    variants: [
      { id: "v1", name: "نسخهٔ اول", description: "" },
      { id: "v2", name: "نسخهٔ دوم", description: "" },
    ],
    ...overrides,
  };
}

function part(
  id: string,
  name: string,
  usedByDesignIds: string[],
  overrides: Partial<Part> = {}
): Part {
  return {
    id,
    projectId: "p1",
    name,
    role: "",
    usedByDesignIds,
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

describe("U4 — referential integrity through the port", () => {
  it("removes a variant and every matrix cell that belongs to it", async () => {
    const p1 = part("p1", "بخش یک", ["d1"]);
    const port = createInMemoryDesignIdeationPort({
      designs: [
        design("d1", "طرح یک", {
          cells: [
            { partId: "p1", variantId: "v1", text: "خانهٔ اول" },
            { partId: "p1", variantId: "v2", text: "خانهٔ دوم" },
          ],
        }),
      ],
      parts: [p1],
    });

    const result = await port.updateDesign("d1", {
      variants: [{ id: "v2", name: "نسخهٔ دوم", description: "" }],
      cells: [
        { partId: "p1", variantId: "v1", text: "خانهٔ اول" },
        { partId: "p1", variantId: "v2", text: "خانهٔ دوم" },
      ],
    });
    expect(result.variants.map((variant) => variant.id)).toEqual(["v2"]);
    expect(result.cells).toEqual([
      { partId: "p1", variantId: "v2", text: "خانهٔ دوم" },
    ]);
    const reloaded = await port.getDesign("d1");
    expect(reloaded.cells).toEqual([
      { partId: "p1", variantId: "v2", text: "خانهٔ دوم" },
    ]);

    const pure = withoutVariant(
      design("d1", "طرح یک", {
        cells: [
          { partId: "p1", variantId: "v1", text: "الف" },
          { partId: "p1", variantId: "v2", text: "ب" },
        ],
      }),
      "v1"
    );
    expect(pure.variants.map((variant) => variant.id)).toEqual(["v2"]);
    expect(pure.cells).toEqual([{ partId: "p1", variantId: "v2", text: "ب" }]);
  });

  it("rejects duplicate and empty design names", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک"), design("d2", "طرح دو")],
    });
    await expect(
      port.updateDesign("d1", { name: " طرح دو " })
    ).rejects.toMatchObject({ code: "design-name-duplicate" });
    await expect(
      port.updateDesign("d1", { name: "   " })
    ).rejects.toMatchObject({ code: "design-name-empty" });
    // Its own name is not a duplicate; case-insensitive comparison applies too.
    await expect(port.updateDesign("d1", { name: "طرح یک" })).resolves.toMatchObject({
      name: "طرح یک",
    });
  });

  it("detaches a shared part from one design, keeps it elsewhere, and clears only this design's cells", async () => {
    const shared = part("p1", "بخش مشترک", ["d1", "d2"]);
    const port = createInMemoryDesignIdeationPort({
      designs: [
        design("d1", "طرح یک", {
          cells: [{ partId: "p1", variantId: "v1", text: "خاص طرح یک" }],
        }),
        design("d2", "طرح دو", {
          cells: [{ partId: "p1", variantId: "v1", text: "خاص طرح دو" }],
        }),
      ],
      parts: [shared],
    });

    const detached = await port.detachPart("d1", "p1");
    expect(detached.usedByDesignIds).toEqual(["d2"]);
    expect(await port.listParts("p1")).toHaveLength(1);

    const d1 = await port.getDesign("d1");
    expect(d1.partIds).toEqual([]);
    expect(d1.cells).toEqual([]);

    const d2 = await port.getDesign("d2");
    expect(d2.partIds).toEqual(["p1"]);
    expect(d2.cells).toEqual([
      { partId: "p1", variantId: "v1", text: "خاص طرح دو" },
    ]);
  });

  it("keeps attach/detach membership bidirectional with one part record", async () => {
    const p2 = part("p2", "بخش طرح دو", ["d2"]);
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک"), design("d2", "طرح دو")],
      parts: [p2],
    });

    const attached = await port.attachPart("d1", "p2");
    expect(attached.usedByDesignIds).toEqual(["d2", "d1"]);
    expect((await port.getDesign("d1")).partIds).toEqual(["p2"]);
    expect((await port.getDesign("d2")).partIds).toEqual(["p2"]);
    expect((await port.listParts("p1")).filter((p) => p.id === "p2")).toHaveLength(1);

    // Attaching twice does not duplicate the reference.
    const again = await port.attachPart("d1", "p2");
    expect(again.usedByDesignIds).toEqual(["d2", "d1"]);

    const detached = await port.detachPart("d1", "p2");
    expect(detached.usedByDesignIds).toEqual(["d2"]);
    expect((await port.getDesign("d1")).partIds).toEqual([]);
    expect((await port.getDesign("d2")).partIds).toEqual(["p2"]);
  });

  it("creates dedicated parts, deletes them with their cells, and keeps shared name/role read-only", async () => {
    const shared = part("shared", "مشترک", ["d1", "d2"]);
    const port = createInMemoryDesignIdeationPort({
      designs: [
        design("d1", "طرح یک", {
          cells: [{ partId: "p1", variantId: "v1", text: "خانه" }],
        }),
        design("d2", "طرح دو"),
      ],
      parts: [shared, part("p1", "بخش یک", ["d1"])],
    });

    await expect(
      port.updatePart("shared", { name: "نام تازه" })
    ).rejects.toMatchObject({ code: "part-shared-readonly" });
    await expect(
      port.updatePart("shared", { role: "نقش تازه" })
    ).rejects.toMatchObject({ code: "part-shared-readonly" });

    const created = await port.createPart("d1", {
      name: "بخش تازه",
      role: "نقش تازه",
    });
    expect(created.usedByDesignIds).toEqual(["d1"]);
    expect(created.name).toBe("بخش تازه");
    expect((await port.getDesign("d1")).partIds).toContain(created.id);

    const edited = await port.updatePart("p1", {
      name: "نام ویرایش‌شده",
      role: "نقش ویرایش‌شده",
    });
    expect(edited.name).toBe("نام ویرایش‌شده");
    expect(edited.role).toBe("نقش ویرایش‌شده");
    expect((await port.getDesign("d1")).cells).toHaveLength(1);

    await expect(port.deletePart("shared")).rejects.toMatchObject({
      code: "part-shared-detach-only",
    });
    expect((await port.listParts("p1")).some((p) => p.id === "shared")).toBe(true);

    await port.deletePart("p1");
    expect((await port.listParts("p1")).some((p) => p.id === "p1")).toBe(false);
    const d1 = await port.getDesign("d1");
    expect(d1.partIds).not.toContain("p1");
    expect(d1.cells).toEqual([]);
  });

  it("clears cells when a design report patch removes a part reference", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [
        design("d1", "طرح یک", {
          cells: [
            { partId: "p1", variantId: "v1", text: "الف" },
            { partId: "p2", variantId: "v1", text: "ب" },
          ],
        }),
      ],
      parts: [part("p1", "بخش یک", ["d1"]), part("p2", "بخش دو", ["d1"])],
    });
    const updated = await port.updateDesign("d1", { cells: [] });
    expect(updated.partIds).toEqual(["p1", "p2"]);
    expect(updated.cells).toEqual([]);
  });
});

describe("U5 — optional kind and done on items", () => {
  it("accepts items without kind or done as kind-less open items", async () => {
    const p1 = part("p1", "بخش یک", ["d1"]);
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [p1],
    });

    const withItem = await port.addItem("p1", { name: "مورد تازه" });
    const added = withItem.items[0];
    expect(added.name).toBe("مورد تازه");
    expect(added.description).toBe("");
    expect("kind" in added).toBe(false);
    expect("done" in added).toBe(false);
    expect(itemKindLabel(added.kind)).toBe("بدون نوع");
    expect(isItemOpen(added)).toBe(true);
    expect(openItemCount(withItem)).toBe(1);

    const closed = await port.updateItem("p1", added.id, { done: true });
    const closedItem = closed.items.find((item) => item.id === added.id)!;
    expect(closedItem.done).toBe(true);
    expect("kind" in closedItem).toBe(false);
    expect(openItemCount(closed)).toBe(0);
  });

  it("preserves existing description and hidden fields when toggling done", async () => {
    const p1 = part("p1", "بخش یک", ["d1"], {
      items: [
        {
          id: "old1",
          name: "مورد قدیمی",
          description: "توضیح محفوظ",
          kind: "decision",
        },
        {
          id: "old2",
          name: "مورد بسته",
          description: "",
          kind: "task",
          done: true,
        },
      ],
    });
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [p1],
    });

    expect(openItemCount(p1)).toBe(1);
    const withNew = await port.addItem("p1", {
      name: "مورد تازه",
      kind: "question",
    });
    expect(openItemCount(withNew)).toBe(2);

    const updated = await port.updateItem("p1", "old1", { done: true });
    const old1 = updated.items.find((item) => item.id === "old1")!;
    expect(old1).toEqual({
      id: "old1",
      name: "مورد قدیمی",
      description: "توضیح محفوظ",
      kind: "decision",
      done: true,
    });
    expect(openItemCount(updated)).toBe(1);
    expect(updated.items.find((item) => item.id === "old2")?.done).toBe(true);
  });

  it("publishes change events to subscribers and stops after unsubscribe", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [part("p1", "بخش یک", ["d1"])],
    });
    const listener = vi.fn();
    const unsubscribe = port.subscribe(listener);
    await port.addItem("p1", { name: "مورد" });
    expect(listener).toHaveBeenCalledWith(
      expect.objectContaining({ projectId: "p1", partId: "p1", kind: "item" })
    );
    unsubscribe();
    listener.mockClear();
    await port.updateDesign("d1", { name: "نام تازه" });
    expect(listener).not.toHaveBeenCalled();
  });
});


describe("section page model through the port", () => {
  it("supports one-level subparts with the same structure and removes them on delete", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [part("p1", "بخش یک", ["d1"])],
    });
    const withSub = await port.addSubPart("p1", { name: "قسمت الف", description: "کار" });
    expect(withSub.subParts).toHaveLength(1);
    expect(withSub.subPartIds).toEqual([withSub.subParts[0].id]);
    const subId = withSub.subParts[0].id;
    const withItem = await port.addItem("p1", { name: "مورد" }, subId);
    expect(withItem.subParts[0].items[0].name).toBe("مورد");
    expect(withItem.items).toHaveLength(0);
    const deleted = await port.deleteSubPart("p1", subId);
    expect(deleted.subParts).toHaveLength(0);
    expect(deleted.subPartIds).toEqual([]);
  });

  it("rejects pass without result and evidence, keeps one current task, and computes status", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [part("p1", "بخش یک", ["d1"])],
    });
    const withSub = await port.addSubPart("p1", { name: "قسمت" });
    const subId = withSub.subParts[0].id;
    const first = await port.addTask("p1", { name: "کار یک" });
    const taskId = first.tasks[0].id;
    await port.setCurrentTask("p1", taskId, null);
    await port.addTask("p1", { name: "کار دو" }, subId);
    const partWithTwo = (await port.listParts("p1"))[0];
    const subTaskId = partWithTwo.subParts[0].tasks[0].id;
    const switched = await port.setCurrentTask("p1", subTaskId, subId);
    expect(switched.tasks[0].current).toBe(false);
    expect(switched.subParts[0].tasks[0].current).toBe(true);
    await expect(
      port.closeTask("p1", taskId, { verdict: "pass", result: "نتیجه", evidence: "" }, null)
    ).rejects.toMatchObject({ code: "pass-requires-result-evidence" });
    const closed = await port.closeTask(
      "p1",
      taskId,
      { verdict: "pass", result: "نتیجه", evidence: "شاهد" },
      null
    );
    expect(partEffectiveStatus(closed)).toBe("working");
    expect(subPartEffectiveStatus(closed.subParts[0])).toBe("working");
    await expect(
      port.setStatus("p1", null, "done")
    ).rejects.toMatchObject({ code: "status-computed" });
    await port.closeTask("p1", subTaskId, { verdict: "stop", result: "", evidence: "" }, subId);
    await port.updateTask("p1", subTaskId, { currentPoint: "" }, subId);
    await port.closeTask("p1", subTaskId, { verdict: "pass", result: "نتیجه", evidence: "شاهد" }, subId);
    const allClosed = (await port.listParts("p1"))[0];
    expect(partEffectiveStatus(allClosed)).toBe("done");
  });

  it("keeps manual status when no task exists and supports decision/problem/link CRUD", async () => {
    const port = createInMemoryDesignIdeationPort({
      designs: [design("d1", "طرح یک")],
      parts: [part("p1", "بخش یک", ["d1"])],
    });
    const manual = await port.setStatus("p1", null, "working");
    expect(manual.status).toBe("working");
    let updated = await port.addDecision("p1", { text: "تصمیم", answer: "" });
    expect(updated.decisions).toHaveLength(1);
    updated = await port.addProblem("p1", { text: "مشکل", answer: "راه" });
    expect(updated.problems).toHaveLength(1);
    updated = await port.addLink("p1", { role: "archive", name: "سند", target: "file.txt" });
    expect(updated.links[0].role).toBe("archive");
    await expect(
      port.addLink("p1", { role: "bogus" as never, name: "بد", target: "" })
    ).rejects.toMatchObject({ code: "link-role-invalid" });
  });
});
