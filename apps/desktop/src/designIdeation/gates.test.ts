import { describe, expect, it } from "vitest";
import {
  STAGE_THRESHOLDS,
  clampView,
  isOpen,
  lockMessageFor,
  nextTask,
  reached,
} from "./gates";
import type { Design, Part } from "./model";

function design(overrides: Partial<Design> = {}): Design {
  return {
    id: "d1",
    projectId: "p1",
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

function capabilities(count: number) {
  return Array.from({ length: count }, (_, index) => ({
    id: `c${index + 1}`,
    text: `توانایی ${index + 1}`,
    status: "required" as const,
  }));
}

function variants(count: number) {
  return Array.from({ length: count }, (_, index) => ({
    id: `v${index + 1}`,
    name: `نسخه ${index + 1}`,
    description: "",
  }));
}

function part(id: string, items = 0): Part {
  return {
    id,
    projectId: "p1",
    name: `بخش ${id}`,
    role: "",
    usedByDesignIds: ["d1"],
    items: Array.from({ length: items }, (_, index) => ({
      id: `${id}_i${index}`,
      name: `مورد ${index + 1}`,
      description: "",
    })),
    status: "empty",
    subPartIds: [],
    subParts: [],
    tasks: [],
    decisions: [],
    problems: [],
    links: [],
  };
}

function readyDesign(): Design {
  return design({
    product: "محصول آزمون",
    need: "نیاز آزمون",
    form: "شکل آزمون",
    capabilities: capabilities(3),
    variants: variants(2),
  });
}

function readyParts(): Part[] {
  return [part("a", 1), part("b", 1), part("c", 1)];
}

describe("U1 — stage gates", () => {
  it("uses the editable threshold constants from the mockup", () => {
    expect(STAGE_THRESHOLDS).toEqual({
      capabilities: 3,
      variants: 2,
      parts: 3,
      partsWithItems: 3,
    });
  });

  it("keeps stage 1 always open and checks product and need for stage 2", () => {
    const empty = design();
    expect(isOpen(0, empty, [], false)).toBe(true);
    expect(isOpen(1, empty, [], false)).toBe(false);

    const productOnly = design({ product: "محصول" });
    expect(isOpen(1, productOnly, [], false)).toBe(false);

    const needOnly = design({ need: "نیاز" });
    expect(isOpen(1, needOnly, [], false)).toBe(false);

    const both = design({ product: "محصول", need: "نیاز" });
    expect(isOpen(1, both, [], false)).toBe(true);
  });

  it("opens stage 3 only with at least three capabilities", () => {
    const two = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(2),
    });
    expect(isOpen(2, two, [], false)).toBe(false);

    const three = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(3),
    });
    expect(isOpen(2, three, [], false)).toBe(true);
  });

  it("opens stage 4 only with a non-empty form and at least two variants", () => {
    const base = {
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(3),
    };
    expect(isOpen(3, design({ ...base, form: "شکل" }), [], false)).toBe(false);
    expect(
      isOpen(3, design({ ...base, variants: variants(2) }), [], false)
    ).toBe(false);
    expect(
      isOpen(
        3,
        design({ ...base, form: "شکل", variants: variants(1) }),
        [],
        false
      )
    ).toBe(false);
    expect(
      isOpen(
        3,
        design({ ...base, form: "شکل", variants: variants(2) }),
        [],
        false
      )
    ).toBe(true);
  });

  it("opens stage 5 only with at least three design parts", () => {
    const base = readyDesign();
    expect(isOpen(4, base, [part("a"), part("b")], false)).toBe(false);
    expect(
      isOpen(4, base, [part("a"), part("b"), part("c")], false)
    ).toBe(true);
  });

  it("opens stage 6 only with three parts that each have at least one item", () => {
    const base = readyDesign();
    const twoWithItems = [part("a", 1), part("b", 1), part("c", 0)];
    expect(isOpen(5, base, twoWithItems, false)).toBe(false);
    expect(isOpen(5, base, twoWithItems, false)).toBe(false);
    const threeWithItems = [part("a", 1), part("b", 2), part("c", 1)];
    expect(isOpen(5, base, threeWithItems, false)).toBe(true);
  });

  it("re-locks later stages when an earlier condition is broken", () => {
    const fullDesign = readyDesign();
    const fullParts = readyParts();
    expect(reached(fullDesign, fullParts, false)).toBe(5);

    const missingCapability = {
      ...fullDesign,
      capabilities: capabilities(2),
    };
    expect(isOpen(1, missingCapability, fullParts, false)).toBe(true);
    expect(isOpen(2, missingCapability, fullParts, false)).toBe(false);
    expect(isOpen(3, missingCapability, fullParts, false)).toBe(false);
    expect(isOpen(4, missingCapability, fullParts, false)).toBe(false);
    expect(isOpen(5, missingCapability, fullParts, false)).toBe(false);
    expect(reached(missingCapability, fullParts, false)).toBe(1);

    const missingForm = { ...fullDesign, form: "" };
    expect(reached(missingForm, fullParts, false)).toBe(2);
    expect(isOpen(4, missingForm, fullParts, false)).toBe(false);

    const missingPartItems = [part("a", 1), part("b", 0), part("c", 0)];
    expect(reached(fullDesign, missingPartItems, false)).toBe(4);
    expect(isOpen(5, fullDesign, missingPartItems, false)).toBe(false);
  });

  it("showAll opens every stage without touching the data", () => {
    const empty = design();
    for (let stage = 0; stage < 6; stage += 1) {
      expect(isOpen(stage, empty, [], true)).toBe(true);
    }
    expect(reached(empty, [], true)).toBe(5);
    expect(clampView(5, empty, [], true)).toBe(5);
    expect(isOpen(-1, empty, [], true)).toBe(false);
    expect(isOpen(6, empty, [], true)).toBe(false);
  });

  it("clamps the current view back to the last open stage", () => {
    const twoCapabilities = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(2),
      view: 4,
    });
    expect(reached(twoCapabilities, [], false)).toBe(1);
    expect(clampView(4, twoCapabilities, [], false)).toBe(1);
    expect(clampView(-3, twoCapabilities, [], false)).toBe(0);
    expect(clampView(99, twoCapabilities, [], false)).toBe(1);
    expect(clampView(2, readyDesign(), readyParts(), false)).toBe(2);
  });

  it("builds lock messages from the same thresholds", () => {
    expect(lockMessageFor(1)).toBe(
      "این مرحله هنوز قفل است: وقتی محصول نهایی و نیاز نوشته شود باز می‌شود."
    );
    expect(lockMessageFor(2)).toContain("سه توانایی ثبت کنی");
    expect(lockMessageFor(3)).toContain("دو نسخه داشته باشی");
    expect(lockMessageFor(4)).toContain("سه بخش ثبت کنی");
    expect(lockMessageFor(5)).toContain(
      "برای سه بخش دست‌کم یک کار یا سؤال بنویسی"
    );
    expect(lockMessageFor(0)).toBe("");
  });
});

describe("U2 — next task text and counters", () => {
  it("asks for product and need on a fresh design", () => {
    const task = nextTask(design(), [], false);
    expect(task.allOpen).toBe(false);
    expect(task.lockedStage).toBe(1);
    expect(task.taskText).toBe("محصول نهایی و نیاز را بنویس.");
    expect(task.message).toBe(
      "کار بعدی: محصول نهایی و نیاز را بنویس. بعد از آن مرحلهٔ «توانایی‌ها» باز می‌شود."
    );
  });

  it("shows the live capability counter", () => {
    const withProduct = design({ product: "محصول", need: "نیاز" });
    expect(nextTask(withProduct, [], false).taskText).toBe(
      "سه توانایی ثبت کن (الان 0)."
    );

    const withTwo = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(2),
    });
    const task = nextTask(withTwo, [], false);
    expect(task.taskText).toBe("سه توانایی ثبت کن (الان 2).");
    expect(task.message).toBe(
      "کار بعدی: سه توانایی ثبت کن (الان 2). بعد از آن مرحلهٔ «شکل و نسخه‌ها» باز می‌شود."
    );
  });

  it("shows the live variant counter after three capabilities", () => {
    const withCaps = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(3),
    });
    expect(nextTask(withCaps, [], false).taskText).toBe(
      "شکل را بنویس و دو نسخه بساز (الان 0 نسخه)."
    );

    const withOneVariant = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(3),
      variants: variants(1),
    });
    expect(nextTask(withOneVariant, [], false).taskText).toBe(
      "شکل را بنویس و دو نسخه بساز (الان 1 نسخه)."
    );
  });

  it("shows the live part counter after form and two variants", () => {
    const base = design({
      product: "محصول",
      need: "نیاز",
      capabilities: capabilities(3),
      form: "شکل",
      variants: variants(2),
    });
    expect(nextTask(base, [part("a"), part("b")], false).taskText).toBe(
      "سه بخش ثبت کن (الان 2)."
    );
    const task = nextTask(base, [part("a"), part("b")], false);
    expect(task.message).toBe(
      "کار بعدی: سه بخش ثبت کن (الان 2). بعد از آن مرحلهٔ «کارها و ماتریس» باز می‌شود."
    );
  });

  it("shows the live counter of parts that have at least one item", () => {
    const base = readyDesign();
    const parts = [part("a", 1), part("b", 1), part("c", 0)];
    const task = nextTask(base, parts, false);
    expect(task.lockedStage).toBe(5);
    expect(task.taskText).toBe(
      "برای سه بخش دست‌کم یک کار یا سؤال بنویس (الان 2)."
    );
    expect(task.message).toBe(
      "کار بعدی: برای سه بخش دست‌کم یک کار یا سؤال بنویس (الان 2). بعد از آن مرحلهٔ «خروجی» باز می‌شود."
    );
  });

  it("returns English lock and next-task text when locale is en", () => {
    expect(lockMessageFor(1, "en")).toBe(
      "This stage is still locked: it opens when the final product and need are written."
    );
    const task = nextTask(design(), [], false, "en");
    expect(task.lockedStage).toBe(1);
    expect(task.taskText).toBe("Write the final product and the need.");
    expect(task.message).toBe(
      "Next task: Write the final product and the need. After that, stage “Capabilities” opens."
    );
    expect(nextTask(readyDesign(), readyParts(), false, "en").message).toBe(
      "All stages are open."
    );
  });

  it("says everything is open when all stages are open or showAll is on", () => {
    const open = nextTask(readyDesign(), readyParts(), false);
    expect(open).toEqual({
      lockedStage: null,
      taskText: "",
      message: "همهٔ مرحله‌ها باز است.",
      allOpen: true,
    });

    const showAll = nextTask(design(), [], true);
    expect(showAll.message).toBe("همهٔ مرحله‌ها باز است.");
    expect(showAll.allOpen).toBe(true);
    expect(showAll.lockedStage).toBeNull();
  });
});
