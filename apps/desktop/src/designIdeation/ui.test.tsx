import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import {
  DesignIdeationPage,
  type DesignIdeationPageProps,
} from "./DesignIdeationPage";
import { DESIGN_IDEATION_CSS } from "./styles";
import { DesignIdeationScreen } from "./DesignIdeationScreen";
import { SUGGESTIONS, suggestionsFor } from "./suggestions";
import {
  COPY_ERROR_MESSAGE,
  LOAD_ERROR_MESSAGE,
  SAVE_ERROR_MESSAGE,
  TEXT_SAVE_DELAY_MS,
  errorMessage,
} from "./messages";
import { DesignIdeationError, type Design, type Part } from "./model";

const source = (file: string): string =>
  readFileSync(new URL(file, import.meta.url).pathname, "utf8");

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

function part(overrides: Partial<Part> = {}): Part {
  return {
    id: "p1",
    projectId: "p1",
    name: "بخش یک",
    role: "نقش یک",
    usedByDesignIds: ["d1"],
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

function fullDesign(overrides: Partial<Design> = {}): Design {
  return design({
    product: "محصول آزمون",
    need: "نیاز آزمون",
    form: "شکل آزمون",
    capabilities: [
      { id: "c1", text: "توانایی اول", status: "required" },
      { id: "c2", text: "توانایی دوم", status: "optional" },
      { id: "c3", text: "توانایی سوم", status: "later" },
    ],
    variants: [
      { id: "v1", name: "کوچک", description: "اندازهٔ کوچک" },
      { id: "v2", name: "بزرگ", description: "اندازهٔ بزرگ" },
    ],
    notes: {
      "0": "یادداشت ۰",
      "1": "یادداشت ۱",
      "2": "یادداشت ۲",
      "3": "یادداشت ۳",
      "4": "یادداشت ۴",
      "5": "یادداشت ۵",
    },
    ...overrides,
  });
}

function fullParts(): Part[] {
  return [
    part({
      id: "p1",
      name: "بخش یک",
      items: [{ id: "i1", name: "مورد یک", description: "", kind: "task" }],
    }),
    part({
      id: "p2",
      name: "بخش دو",
      items: [{ id: "i2", name: "مورد دو", description: "", kind: "decision" }],
    }),
    part({
      id: "p3",
      name: "بخش سه",
      items: [{ id: "i3", name: "مورد سه", description: "", kind: "question" }],
    }),
  ];
}

function props(
  overrides: Partial<DesignIdeationPageProps> = {}
): DesignIdeationPageProps {
  return {
    projectName: "پروژهٔ آزمون",
    design: design(),
    parts: [],
    designs: [{ id: "d1", name: "طرح آزمون" }],
    view: 0,
    selectedPartId: null,
    error: null,
    onDismissError: vi.fn(),
    onGoStage: vi.fn(),
    onSelectPart: vi.fn(),
    onToggleShowAll: vi.fn(),
    onDesignField: vi.fn(),
    onNote: vi.fn(),
    onCapabilityStatus: vi.fn(),
    onAddCapability: vi.fn(),
    onRemoveCapability: vi.fn(),
    onVariantField: vi.fn(),
    onAddVariant: vi.fn(),
    onDeleteVariant: vi.fn(),
    onPartField: vi.fn(),
    onAddPart: vi.fn(() => true),
    onAttachPart: vi.fn(),
    onDetachPart: vi.fn(),
    onDeletePart: vi.fn(),
    onItemDone: vi.fn(),
    onAddItem: vi.fn(() => true),
    onCell: vi.fn(),
    onBack: vi.fn(),
    ...overrides,
  };
}

function renderPage(
  overrides: Partial<DesignIdeationPageProps> = {}
): string {
  return renderToStaticMarkup(<DesignIdeationPage {...props(overrides)} />);
}

function stageButton(html: string, stage: number): string {
  return (
    html.match(
      new RegExp(
        `<button[^>]*data-stage="${stage}"[^>]*>[\\s\\S]*?<\\/button>`
      )
    )?.[0] ?? ""
  );
}

describe("design ideation page structure", () => {
  it("shows the RTL header, six locked stages, next task and note box on a fresh design", () => {
    const html = renderPage();
    expect(html).toContain('dir="rtl"');
    expect(html).toContain('lang="fa"');
    expect(html).toContain("ایده‌پردازی طرح");
    expect(html).toContain("پروژه: پروژهٔ آزمون");
    expect(html).toContain("نمایش همه‌چیز");
    expect(html).toContain("data-node=\"core\"");
    expect(html).toContain("محصول نهایی");
    for (const stage of [1, 2, 3, 4, 5, 6]) {
      expect(stageButton(html, stage)).not.toBe("");
    }
    expect(stageButton(html, 1)).not.toContain("di-step-lock");
    expect(stageButton(html, 1)).not.toContain("🔒");
    for (const stage of [2, 3, 4, 5, 6]) {
      expect(stageButton(html, stage)).toContain("di-step-lock");
      expect(stageButton(html, stage)).toContain("🔒");
    }
    expect(html).toContain(
      "کار بعدی: محصول نهایی و نیاز را بنویس. بعد از آن مرحلهٔ «توانایی‌ها» باز می‌شود."
    );
    expect(html).not.toContain("برو به مرحلهٔ");
    expect(html).not.toContain("data-output");
    expect(html).toContain("محصول نهایی چیزی است که در پایان تحویل می‌شود");
    expect(html).toContain("نام طرح");
    expect(html).toContain("data-field=\"product\"");
    expect(html).toContain("data-field=\"need\"");
    expect(html).toContain("data-note=\"0\"");
    expect(html).toContain("نظر تو");
    expect(html).toContain(
      "هر چیزی که پیشنهادها نگفتند اینجا بنویس (اختیاری)."
    );
    expect(html).not.toContain("ماتریس بخش × نسخه");
  });

  it("shows the Go button but never switches the stage automatically", () => {
    const html = renderPage({
      design: design({ product: "محصول", need: "نیاز" }),
      view: 0,
    });
    expect(html).toContain(
      "کار بعدی: سه توانایی ثبت کن (الان 0). بعد از آن مرحلهٔ «شکل و نسخه‌ها» باز می‌شود."
    );
    expect(html).toContain("برو به مرحلهٔ «توانایی‌ها»");
    expect(stageButton(html, 2)).not.toContain("di-step-lock");
    expect(stageButton(html, 3)).toContain("di-step-lock");
    // view is still 0, so the first panel is rendered.
    expect(html).toContain("۱. محصول نهایی");
    expect(html).toContain("0 توانایی");
    expect(html).toContain("0 نسخه");
  });

  it("shows output buttons only once stage 6 is open, and showAll opens all locks", () => {
    const full = renderPage({
      design: fullDesign(),
      parts: fullParts(),
      view: 5,
    });
    expect(full).toContain("data-output=\"report\"");
    expect(full).toContain("data-output=\"build\"");
    expect(full).toContain("data-output=\"md\"");
    expect(full).toContain("۶. خروجی");
    expect(full).toContain("این بخش‌ها هنوز مورد باز دارند:");
    expect(full).toContain("بخش یک: 1 مورد باز");
    for (const stage of [1, 2, 3, 4, 5, 6]) {
      expect(stageButton(full, stage)).not.toContain("di-step-lock");
    }

    const showAll = renderPage({
      design: design({ showAll: true }),
      view: 0,
    });
    expect(showAll).toContain("همهٔ مرحله‌ها باز است.");
    expect(showAll).toContain("برو به مرحلهٔ «خروجی»");
    expect(showAll).toContain("data-output=\"report\"");
    expect(showAll).toContain("data-output=\"build\"");
    expect(showAll).toContain("data-output=\"md\"");
    for (const stage of [1, 2, 3, 4, 5, 6]) {
      expect(stageButton(showAll, stage)).not.toContain("di-step-lock");
    }
  });

  it("shows the output panel message when every item is done", () => {
    const doneParts = fullParts().map((entry) => ({
      ...entry,
      items: entry.items.map((item) => ({ ...item, done: true })),
    }));
    const html = renderPage({
      design: fullDesign(),
      parts: doneParts,
      view: 5,
    });
    expect(html).toContain("همهٔ موردها بسته است.");
  });

  it("renders all six guides and a separate note box for every stage", () => {
    for (let view = 0; view < 6; view += 1) {
      const html = renderPage({
        design: fullDesign(),
        parts: fullParts(),
        view,
      });
      expect(html).toContain(`data-note="${view}"`);
      expect(html).toContain(`یادداشت ${digits(view)}`);
      expect(html).toContain("نظر تو");
    }
  });

  it("shows a Persian error banner and keeps the page content", () => {
    const html = renderPage({ error: "ذخیره نشد؛ داده‌ها حفظ شد." });
    expect(html).toContain('role="alert"');
    expect(html).toContain("ذخیره نشد؛ داده‌ها حفظ شد.");
    expect(html).toContain("بستن");
    expect(html).toContain("ایده‌پردازی طرح");
  });

  it("switches the whole page to English and LTR when locale is en", () => {
    const html = renderPage({
      locale: "en",
      view: 4,
      design: fullDesign(),
      parts: fullParts(),
      selectedPartId: "p1",
    });
    expect(html).toContain('dir="ltr"');
    expect(html).toContain('lang="en"');
    expect(html).toContain("Plan ideation");
    expect(html).toContain("Project: پروژهٔ آزمون");
    expect(html).toContain("Show everything");
    expect(html).toContain("Final product");
    expect(html).toContain("Capabilities");
    expect(html).toContain("Form and variants");
    expect(html).toContain("Parts");
    expect(html).toContain("Tasks and matrix");
    expect(html).toContain("Output");
    expect(html).toContain("5. Tasks and matrix");
    expect(html).toContain("Item kind");
    expect(html).toContain("New item and Enter");
    expect(html).toContain("Task");
    expect(html).toContain("Decision");
    expect(html).toContain("Question");
    expect(html).toContain("Open part page");
    expect(html).toContain("open items");
    expect(html).toContain("Your note");
    expect(html).toContain("Write anything the suggestions did not cover");
    expect(html).toContain("Part × variant matrix");
    expect(html).not.toContain("ایده‌پردازی طرح");
    expect(html).not.toContain("مرحله");
    expect(html).not.toContain("پیشنهادها");
    expect(html).not.toContain("کارها و ماتریس");

    const stageOne = renderPage({
      locale: "en",
      view: 0,
      design: design(),
    });
    expect(stageOne).toContain("1. Final product");
    expect(stageOne).toContain("The final product is what gets delivered");
    expect(stageOne).toContain("The need it meets");
    expect(stageOne).toContain("Next task: Write the final product and the need.");
    expect(stageOne).toContain("Your note for stage Final product");

    const stageTwo = renderPage({
      locale: "en",
      design: design({ product: "x", need: "y" }),
      view: 0,
    });
    expect(stageTwo).toContain("Go to stage “Capabilities”");
    expect(stageTwo).toContain(
      "Next task: Record 3 capabilities (now 0)."
    );
  });

  it("renders the screen loading state in English with LTR direction", () => {
    const html = renderToStaticMarkup(
      <DesignIdeationScreen
        locale="en"
        projectId="p1"
        projectName="Demo"
      />
    );
    expect(html).toContain('dir="ltr"');
    expect(html).toContain('lang="en"');
    expect(html).toContain("Plan ideation");
    expect(html).toContain("Loading plan…");
    expect(html).not.toContain("ایده‌پردازی طرح");
  });
});

function digits(value: number): string {
  return ["۰", "۱", "۲", "۳", "۴", "۵"][value] ?? String(value);
}

describe("panel stages", () => {
  it("stage 1 offers clickable product and need suggestions", () => {
    const html = renderPage();
    expect(html).toContain(SUGGESTIONS.product[0]);
    expect(html).toContain(SUGGESTIONS.need[0]);
    expect(html).toContain("نیازی که برطرف می‌کند");
  });

  it("stage 2 lists capabilities with three statuses, delete, add and filtered suggestions", () => {
    const html = renderPage({
      view: 1,
      design: design({
        product: "محصول",
        need: "نیاز",
        capabilities: [
          { id: "c1", text: "نمایش اطلاعات", status: "required" },
          { id: "c2", text: "توانایی دوم", status: "optional" },
        ],
      }),
    });
    expect(html).toContain("۲. توانایی‌ها");
    expect(html).toContain("این طرح چه کارهایی باید بتواند بکند؟");
    expect(html).toContain("نمایش اطلاعات");
    expect((html.match(/نمایش اطلاعات/g) ?? []).length).toBe(1);
    expect(html).toContain("توانایی دوم");
    expect(html).toContain("لازم");
    expect(html).toContain("اختیاری");
    expect(html).toContain("بعداً");
    expect(html).toContain("حذف");
    expect(html).toContain("data-add=\"capability\"");
    expect(html).toContain("توانایی جدید و Enter");
    expect(html).toContain("ذخیره و بازیابی");
    expect(html).toContain("data-note=\"1\"");
  });

  it("stage 3 edits form and variants, confirms deletion, and adds suggestions without the old sketch", () => {
    const html = renderPage({
      view: 2,
      design: design({
        product: "محصول",
        need: "نیاز",
        form: "شکل کلی",
        capabilities: [
          { id: "c1", text: "توانایی اول", status: "required" },
          { id: "c2", text: "توانایی دوم", status: "required" },
          { id: "c3", text: "توانایی سوم", status: "required" },
        ],
        variants: [
          { id: "v1", name: "کوچک", description: "اندازهٔ کوچک" },
        ],
      }),
    });
    expect(html).toContain("۳. شکل و نسخه‌ها");
    expect(html).toContain("اول شکل کلی را توصیف کن");
    expect(html).toContain("شکل کلی");
    expect(html).toContain(SUGGESTIONS.form[0]);
    expect(html).toContain("data-variant-field=\"name\"");
    expect(html).toContain("data-variant-field=\"description\"");
    expect(html).toContain("+ نسخهٔ خالی");
    expect(html).toContain("متوسط");
    expect(html).toContain("بزرگ");
    expect(html).toContain("حذف");
    expect(html).not.toContain('viewBox="0 0 200 120"');
    expect(html).toContain("data-note=\"2\"");
  });

  it("stage 4 shows shared parts read-only with real design names and attaches real project parts", () => {
    const shared = part({
      id: "shared",
      name: "بخش مشترک",
      role: "نقش مشترک",
      usedByDesignIds: ["d1", "d2"],
    });
    const dedicated = part({
      id: "dedicated",
      name: "بخش اختصاصی",
      role: "نقش اختصاصی",
    });
    const other = part({
      id: "other",
      name: "بخش طرح دیگر",
      role: "نقش دیگر",
      usedByDesignIds: ["d2"],
    });
    const designs = [
      { id: "d1", name: "طرح آزمون" },
      { id: "d2", name: "طرح دیگر" },
    ];

    const html = renderPage({
      view: 3,
      design: fullDesign(),
      parts: [shared, dedicated, other],
      designs,
      selectedPartId: "shared",
    });
    expect(html).toContain("۴. بخش‌ها");
    expect(html).toContain("بخش مشترک");
    expect(html).toContain("بخش اختصاصی");
    expect(html).toContain("data-part=\"name\"");
    expect(html).toContain('readonly=""');
    expect(html).toContain('aria-readonly="true"');
    expect(html).toContain("طرح دیگر");
    expect(html).toContain("فقط‌خواندنی");
    expect(html).toContain("مشترک");
    expect(html).toContain("بخش طرح دیگر — طرح دیگر");
    expect(html).toContain("افزودن به این طرح");
    expect(html).toContain("data-add=\"part\"");
    expect(html).toContain("بخش جدید");
    expect(html).toContain("حذف بخش");
    expect(html).not.toMatch(/placeholder="مشترک با/);
    // The shared node has the distinct shared styling and label.
    expect(html).toMatch(/class="di-node di-sh[^"]*"[^>]*data-part-node="shared"/);
    expect(html).toContain("مشترک · 0 مورد باز");

    const dedicatedHtml = renderPage({
      view: 3,
      design: fullDesign(),
      parts: [shared, dedicated, other],
      designs,
      selectedPartId: "dedicated",
    });
    expect(dedicatedHtml).not.toContain('aria-readonly="true"');
    expect(dedicatedHtml).not.toContain("فقط‌خواندنی");
    expect(dedicatedHtml).toContain("نقش اختصاصی");
  });

  it("stage 5 shows items with optional kind/done, disabled part-page button, and matrix", () => {
    const selected = part({
      id: "p1",
      name: "بخش یک",
      items: [
        {
          id: "i1",
          name: "مورد بی‌نوع",
          description: "توضیح پنهان نباید دیده شود",
        },
        {
          id: "i2",
          name: "مورد بسته",
          description: "",
          kind: "task",
          done: true,
        },
        {
          id: "i3",
          name: "مورد باز",
          description: "",
          kind: "decision",
          done: false,
        },
      ],
    });
    const parts = [selected, part({ id: "p2", name: "بخش دو" }), part({ id: "p3", name: "بخش سه" })];
    const html = renderPage({
      view: 4,
      selectedPartId: "p1",
      design: fullDesign({
        cells: [{ partId: "p1", variantId: "v1", text: "باریک" }],
      }),
      parts,
    });
    expect(html).toContain("۵. کارها و ماتریس");
    expect(html).toContain("بخش یک (2)");
    expect(html).toContain("مورد بی‌نوع");
    expect(html).toContain("بدون نوع");
    expect(html).toContain("مورد بسته");
    expect(html).toContain("مورد باز");
    expect(html).not.toContain("توضیح پنهان نباید دیده شود");
    expect(html).toContain('type="checkbox"');
    expect((html.match(/checked=""/g) ?? []).length).toBe(1);
    expect(html).toContain("نوع مورد");
    expect(html).toContain("data-add=\"item\"");
    expect(html).toContain("مورد جدید و Enter");
    expect(html).toContain("title=\"فهرست چیزهایی که این بخش لازم دارد را بنویس\"");
    expect(html).toContain("title=\"جنس یا نوع این بخش را انتخاب کن\"");
    expect(html).toContain("title=\"آیا این بخش بین همهٔ نسخه‌ها یکی است؟\"");
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*title="به‌زودی"[^>]*>باز کردن صفحهٔ بخش<\/button>/);
    expect(html).toContain("به‌زودی");
    expect(html).toContain("ماتریس بخش × نسخه");
    expect(html).toContain("مثل بقیه");
    expect(html).toContain("aria-label=\"بخش یک در کوچک\"");
    expect(html).toContain("value=\"باریک\"");
    expect(html).toContain("data-note=\"4\"");
  });

  it("keeps the matrix hidden before stage 5 or when there are no parts", () => {
    const twoParts = renderPage({
      view: 2,
      design: fullDesign({
        variants: [{ id: "v1", name: "کوچک", description: "" }],
      }),
      parts: [part({ id: "p1" }), part({ id: "p2" })],
    });
    expect(twoParts).not.toContain("ماتریس بخش × نسخه");

    const noParts = renderPage({
      view: 4,
      design: fullDesign({ showAll: true }),
      parts: [],
    });
    expect(noParts).not.toContain("ماتریس بخش × نسخه");
  });
});

describe("page-local styling, sources and boundaries", () => {
  it("uses shared theme tokens, a 360px right panel in RTL, and a <900px stack", () => {
    expect(DESIGN_IDEATION_CSS).toContain("grid-template-columns: 360px minmax(0, 1fr)");
    expect(DESIGN_IDEATION_CSS).toContain('grid-template-areas: "panel canvas"');
    expect(DESIGN_IDEATION_CSS).toContain("@media (max-width: 900px)");
    expect(DESIGN_IDEATION_CSS).toContain('grid-template-areas:\n      "canvas"\n      "panel"');
    expect(DESIGN_IDEATION_CSS).toContain("width: 860px");
    expect(DESIGN_IDEATION_CSS).toContain("var(--card)");
    expect(DESIGN_IDEATION_CSS).toContain("var(--ivy)");
    expect(DESIGN_IDEATION_CSS).toContain("overflow: auto");
    const page = source("./DesignIdeationPage.tsx");
    expect(page).toContain("textDirection(locale)");
    expect(page).toContain("localeTag(locale)");
    expect(page).toContain("<style>{DESIGN_IDEATION_CSS}</style>");
  });

  it("saves text after 500 ms, uses port methods only and handles clipboard fallback", () => {
    expect(TEXT_SAVE_DELAY_MS).toBe(500);
    const screen = source("./DesignIdeationScreen.tsx");
    const page = source("./DesignIdeationPage.tsx");
    expect(screen).toContain("TEXT_SAVE_DELAY_MS");
    expect(screen).toContain("setTimeout");
    expect(screen).toContain("portRef.current.updateDesign");
    expect(screen).toContain("portRef.current.createPart");
    expect(screen).toContain("portRef.current.attachPart");
    expect(screen).toContain("portRef.current.detachPart");
    expect(screen).toContain("portRef.current.deletePart");
    expect(screen).toContain("portRef.current.updatePart");
    expect(screen).toContain("portRef.current.addItem");
    expect(screen).toContain("portRef.current.updateItem");
    expect(screen).toContain(".subscribe(");
    expect(screen).not.toContain("localStorage");
    expect(screen).not.toContain("invoke(");
    expect(page).toContain("navigator.clipboard");
    expect(page).toContain('document.execCommand("copy")');
    expect(page).toContain('"di-copied"');
    expect(page).toContain('"di-copy"');
    expect(page).toContain("readOnly");
    expect(page).toContain("role=\"dialog\"");
    expect(page).toContain("role=\"alertdialog\"");
    expect(page).toContain("reachedStage >= 5");
    expect(page).toContain("reachedStage >= 4");
  });

  it("uses the real Tauri port, migrates before load and creates a real design when needed", () => {
    const screen = source("./DesignIdeationScreen.tsx");
    expect(screen).toContain("createTauriDesignIdeationPort");
    expect(screen).not.toContain("dsn_dev");
    expect(screen).not.toContain("getDevDesignIdeationPort");
    expect(screen).toContain("activePort.migrate");
    expect(screen).toContain("activePort.listDesigns");
    expect(screen).toContain("activePort.createDesign");
    expect(screen).toContain("activePort.getDesign");
  });

  it("keeps all suggestion keys in one data file with generic values", () => {
    expect(Object.keys(SUGGESTIONS).sort()).toEqual([
      "capabilities",
      "form",
      "items",
      "need",
      "parts",
      "product",
      "variants",
    ]);
    expect(SUGGESTIONS.product.length).toBeGreaterThan(0);
    expect(SUGGESTIONS.need.length).toBeGreaterThan(0);
    expect(SUGGESTIONS.form.length).toBeGreaterThan(0);
    expect(SUGGESTIONS.capabilities).toContain("نمایش اطلاعات");
    expect(SUGGESTIONS.variants.map((entry) => entry.name)).toEqual([
      "کوچک",
      "متوسط",
      "بزرگ",
    ]);
    expect(SUGGESTIONS.parts.map((entry) => entry.name)).toEqual([
      "ساختار",
      "کنترل",
      "ظاهر",
      "محتوا",
    ]);
    expect(SUGGESTIONS.items.map((entry) => entry.kind)).toEqual([
      "task",
      "decision",
      "question",
    ]);
    for (const entry of SUGGESTIONS.variants) {
      expect(entry.description).toBe("");
    }
    for (const entry of SUGGESTIONS.parts) {
      expect(entry.role).toBe("");
    }
    const english = suggestionsFor("en");
    expect(english.capabilities).toContain("Save and retrieve");
    expect(english.variants.map((entry) => entry.name)).toEqual([
      "Small",
      "Medium",
      "Large",
    ]);
    expect(english.items.map((entry) => entry.label)).toEqual([
      "Task",
      "Decision",
      "Question",
    ]);
  });

  it("documents the port for the base executor and marks manager/base TODOs", () => {
    const model = source("./model.ts");
    expect(model).toContain("TODO(base)");
    expect(model).toContain("interface DesignIdeationPort");
    for (const method of [
      "getDesign",
      "updateDesign",
      "listDesigns",
      "listParts",
      "createPart",
      "updatePart",
      "attachPart",
      "detachPart",
      "deletePart",
      "addItem",
      "updateItem",
      "deleteItem",
      "subscribe",
      "newId",
    ]) {
      expect(model).toContain(method);
    }
    const gates = source("./gates.ts");
    expect(gates).toContain("TODO(manager)");
    expect(gates).toContain("TODO(base)");
    expect(gates).toContain("STAGE_THRESHOLDS");
    const page = source("./DesignIdeationPage.tsx");
    expect(page).toContain("TODO(manager)");
    expect(page).toContain("TODO(base)");
  });

  it("maps errors to Persian messages and never shows raw codes", () => {
    expect(errorMessage(new DesignIdeationError("design-name-duplicate"))).toContain(
      "نام دیگری انتخاب کن"
    );
    expect(errorMessage(new DesignIdeationError("part-shared-readonly"))).toContain(
      "بخش مشترک"
    );
    expect(errorMessage(new Error("boom"))).toBe(SAVE_ERROR_MESSAGE);
    expect(SAVE_ERROR_MESSAGE).not.toContain("boom");
    expect(LOAD_ERROR_MESSAGE).toContain("بارگذاری طرح");
    expect(COPY_ERROR_MESSAGE).toContain("کپی");
    expect(
      errorMessage(new DesignIdeationError("design-name-duplicate"), "en")
    ).toContain("Another plan");
  });

  it("registers only the minimal entry point in App.tsx", () => {
    const app = source("./../App.tsx");
    expect(app).toContain(
      'import { DesignIdeationScreen } from "./designIdeation/DesignIdeationScreen";'
    );
    expect(app).toContain('screen === "design-ideation"');
    expect(app).toContain("setScreen(\"design-ideation\")");
    expect(app).toContain("<DesignIdeationScreen");
    expect(app).toContain('onBack={() => setScreen("home")}');
  });

  it("contains no network calls and no sample mockup names in page sources", () => {
    const files = [
      "model.ts",
      "gates.ts",
      "layout.ts",
      "suggestions.ts",
      "report.ts",
      "inMemoryPort.ts",
      "messages.ts",
      "styles.ts",
      "DesignIdeationPage.tsx",
      "DesignIdeationScreen.tsx",
    ];
    for (const file of files) {
      const text = source(`./${file}`);
      expect(text).not.toContain("fetch(");
      expect(text).not.toContain("XMLHttpRequest");
      expect(text).not.toContain("https://");
      expect(text).not.toContain("http://");
    }
  });
});
