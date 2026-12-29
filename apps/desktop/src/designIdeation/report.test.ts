import { describe, expect, it } from "vitest";
import { buildInstruction, buildReport, BUILD_PROMPT_PREAMBLE } from "./report";
import type { Design, DesignSummary, Part } from "./model";

function design(overrides: Partial<Design> = {}): Design {
  return {
    id: "d1",
    projectId: "p1",
    name: "",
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
    id: "prt_1",
    projectId: "p1",
    name: "بخش آزمون",
    role: "",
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

describe("U3 — Markdown report", () => {
  it("writes — for every empty list and section of an empty design", () => {
    expect(buildReport(design(), [], [])).toBe(
      [
        "# —",
        "",
        "—",
        "",
        "## نیاز",
        "—",
        "",
        "## توانایی‌ها",
        "—",
        "",
        "## شکل و فرم",
        "—",
        "",
        "## نسخه‌ها",
        "—",
        "",
        "## بخش‌ها",
        "—",
        "",
        "## ماتریس بخش × نسخه",
        "—",
        "",
        "## نظرهای من",
        "—",
        "",
      ].join("\n")
    );
  });

  it("builds the full report in the mockup order", () => {
    const reportDesign = design({
      name: "طرح آزمون",
      product: "محصول نهایی آزمون",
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
      cells: [
        { partId: "prt_1", variantId: "v1", text: "باریک" },
        { partId: "prt_2", variantId: "v2", text: "پهن" },
      ],
      notes: { "0": "یادداشت اول", "2": "   ", "4": "یادداشت پنجم" },
    });
    const first = part({
      id: "prt_1",
      name: "بخش الف",
      role: "نقش الف",
      items: [
        {
          id: "i1",
          name: "کار اول",
          description: "توضیح پنهان",
          kind: "task",
          done: true,
        },
        {
          id: "i2",
          name: "کار دوم",
          description: "",
          kind: "task",
          done: false,
        },
        { id: "i3", name: "مورد بی‌نوع", description: "" },
      ],
    });
    const second = part({
      id: "prt_2",
      name: "بخش ب",
      role: "نقش ب",
      items: [],
    });

    const report = buildReport(reportDesign, [first, second], [
      { id: "d1", name: "طرح آزمون" },
    ]);

    expect(report).toBe(
      [
        "# طرح آزمون",
        "",
        "محصول نهایی آزمون",
        "",
        "## نیاز",
        "نیاز آزمون",
        "",
        "## توانایی‌ها",
        "- توانایی اول (لازم)",
        "- توانایی دوم (اختیاری)",
        "- توانایی سوم (بعداً)",
        "",
        "## شکل و فرم",
        "شکل آزمون",
        "",
        "## نسخه‌ها",
        "- کوچک: اندازهٔ کوچک",
        "- بزرگ: اندازهٔ بزرگ",
        "",
        "## بخش‌ها",
        "### بخش الف",
        "نقش الف",
        "- [x] کار: کار اول",
        "- [ ] کار: کار دوم",
        "- [ ] بدون نوع: مورد بی‌نوع",
        "",
        "### بخش ب",
        "نقش ب",
        "—",
        "",
        "## ماتریس بخش × نسخه",
        "| بخش | کوچک | بزرگ |",
        "|---|---|---|",
        "| بخش الف | باریک | مثل بقیه |",
        "| بخش ب | مثل بقیه | پهن |",
        "",
        "## نظرهای من",
        "- محصول نهایی: یادداشت اول",
        "- کارها و ماتریس: یادداشت پنجم",
        "",
      ].join("\n")
    );
    // Existing item descriptions are preserved in data but never shown here.
    expect(report).not.toContain("توضیح پنهان");
    // The section marked only with whitespace counts as no note.
    expect(report).not.toContain("شکل و نسخه‌ها:");
  });

  it("marks a shared part with real other-design names", () => {
    const reportsDesign = design({ id: "d1", name: "طرح من" });
    const shared = part({
      id: "prt_shared",
      name: "بخش مشترک",
      role: "نقش مشترک",
      usedByDesignIds: ["d1", "d2", "d3"],
      items: [{ id: "i1", name: "یک مورد", description: "" }],
    });
    const designs: DesignSummary[] = [
      { id: "d1", name: "طرح من" },
      { id: "d2", name: "طرح دوم" },
      { id: "d3", name: "طرح سوم" },
    ];
    const report = buildReport(reportsDesign, [shared], designs);
    expect(report).toContain(
      "### بخش مشترک (مشترک با طرح دوم، طرح سوم)\nنقش مشترک\n- [ ] بدون نوع: یک مورد"
    );
  });

  it("does not mark a part shared when this design is its only user", () => {
    const report = buildReport(
      design({ id: "d1" }),
      [part({ usedByDesignIds: ["d1"] })],
      [
        { id: "d1", name: "طرح من" },
        { id: "d2", name: "طرح دوم" },
      ]
    );
    expect(report).toContain("### بخش آزمون\n");
    expect(report).not.toContain("مشترک با");
  });

  it("writes notes only for stages that have a note", () => {
    const report = buildReport(
      design({ notes: { "1": "فقط این" } }),
      [],
      []
    );
    expect(report).toContain("## نظرهای من\n- توانایی‌ها: فقط این\n");
  });

  it("builds the English report and build instruction when locale is en", () => {
    const report = buildReport(
      design({
        name: "Test plan",
        product: "Test product",
        need: "Test need",
        capabilities: [
          { id: "c1", text: "First", status: "required" },
          { id: "c2", text: "Second", status: "optional" },
        ],
        variants: [{ id: "v1", name: "Small", description: "Tiny" }],
        notes: { "0": "First note" },
      }),
      [part({ id: "prt_1", name: "Part A", role: "Role A" })],
      [{ id: "d1", name: "Test plan" }],
      "en"
    );
    expect(report).toContain("# Test plan");
    expect(report).toContain("## Need");
    expect(report).toContain("## Capabilities");
    expect(report).toContain("- First (Required)");
    expect(report).toContain("## Form");
    expect(report).toContain("## Variants");
    expect(report).toContain("### Part A");
    expect(report).toContain("## Part × variant matrix");
    expect(report).toContain("| Part | Small |");
    expect(report).toContain("| Part A | Same as the others |");
    expect(report).toContain("## My notes");
    expect(report).toContain("- Final product: First note");
    expect(report).not.toContain("## نیاز");
    const instruction = buildInstruction(
      design({ name: "Test plan" }),
      [],
      [],
      "en"
    );
    expect(instruction).toContain(
      "You are the coding model of this project. Build the plan page below from this description."
    );
    expect(instruction).toContain("## Need");
  });

  it("builds the exact build instruction preamble followed by a blank line and report", () => {
    expect(BUILD_PROMPT_PREAMBLE).toBe(
      [
        "تو مدل کدنویس این پروژه‌ای. صفحهٔ طرح زیر را بر اساس این توضیح بساز.",
        "- هر بخش فقط یک کارت است و کار اصلی‌اش در صفحهٔ جدا انجام می‌شود.",
        "- بخش مشترک در هر دو طرح دیده می‌شود و فقط یک جا ویرایش می‌شود.",
        "- صفحه مرحله‌به‌مرحله است و مرحله‌ها با شرط باز می‌شوند.",
        "- اگر چیزی مبهم است، پیش از کدنویسی بپرس و اول برنامهٔ مرحله‌ای بده.",
      ].join("\n")
    );
    const d = design({ name: "طرح آزمون", product: "محصول" });
    const report = buildReport(d, [], []);
    expect(buildInstruction(d, [], [])).toBe(
      `${BUILD_PROMPT_PREAMBLE}\n\n${report}`
    );
  });
});
