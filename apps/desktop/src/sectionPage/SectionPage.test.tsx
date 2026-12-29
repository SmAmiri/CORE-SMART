import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { SectionPage, type SectionPageProps } from "./SectionPage";
import { SectionScreen } from "./SectionScreen";
import type { DesignSummary, Part } from "../designIdeation/model";

function makePart(overrides: Partial<Part> = {}): Part {
  return {
    id: "prt_1",
    projectId: "p1",
    name: "بخش چوبی",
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

const designs: DesignSummary[] = [
  { id: "d1", name: "پالاداریوم" },
  { id: "d2", name: "طرح ۲" },
];

const noopAsync = vi.fn(async () => true);

function render(overrides: Partial<SectionPageProps> = {}): string {
  const part = overrides.part ?? makePart();
  return renderToStaticMarkup(
    <SectionPage
      projectName="G&G-SMART"
      designName="پالاداریوم"
      activeDesignId="d1"
      part={part}
      parts={overrides.parts ?? [part]}
      designs={designs}
      error={null}
      onSelectPart={() => {}}
      onOpenIdeation={() => {}}
      onAddSubPart={async () => null}
      onUpdateSubPart={() => {}}
      onDeleteSubPart={noopAsync}
      onSetStatus={noopAsync}
      onAddItem={noopAsync}
      onUpdateItem={() => {}}
      onDeleteItem={noopAsync}
      onAddTask={noopAsync}
      onUpdateTask={() => {}}
      onDeleteTask={noopAsync}
      onReorderTasks={noopAsync}
      onSetCurrentTask={noopAsync}
      onCloseTask={noopAsync}
      onReopenTask={noopAsync}
      onAddDecision={noopAsync}
      onUpdateDecision={() => {}}
      onToggleDecision={noopAsync}
      onDeleteDecision={noopAsync}
      onAddProblem={noopAsync}
      onUpdateProblem={() => {}}
      onToggleProblem={noopAsync}
      onDeleteProblem={noopAsync}
      onAddLink={noopAsync}
      onDeleteLink={noopAsync}
      {...overrides}
    />
  );
}

describe("SectionPage", () => {
  it("renders the core, part buttons, shared labels and source link", () => {
    const shared = makePart({
      id: "prt_1",
      name: "سیستم هوشمند",
      usedByDesignIds: ["d1", "d2"],
      status: "working",
      items: [{ id: "i1", name: "برد", description: "کنترل" }],
      tasks: [
        {
          id: "t1",
          name: "کار باز",
          current: true,
          currentPoint: "نیمه",
          result: "",
          evidence: "",
          done: false,
        },
        {
          id: "t2",
          name: "کار بسته",
          current: false,
          currentPoint: "",
          result: "نتیجه",
          evidence: "شاهد",
          verdict: "pass",
          done: true,
        },
      ],
      decisions: [
        { id: "de1", text: "تصمیم باز", answer: "", done: false },
        { id: "de2", text: "تصمیم بسته", answer: "", done: true },
      ],
      problems: [{ id: "pr1", text: "مشکل", answer: "", done: false }],
      links: [
        { id: "l1", role: "reference", name: "سند مرجع", target: "" },
        { id: "l2", role: "archive", name: "آرشیو", target: "a.txt" },
      ],
    });
    const html = render({
      part: shared,
      parts: [shared, makePart({ id: "prt_2", name: "بخش دیگر", status: "done" })],
    });
    expect(html).toContain("G&amp;G-SMART");
    expect(html).toContain("پالاداریوم");
    expect(html).toContain("بخش مشترک");
    expect(html).toContain("مشترک با:");
    expect(html).toContain("طرح ۲");
    expect(html).not.toContain("مشترک با:</span><span class=\"sp-badge sp-shared\">پالاداریوم");
    expect(html).toContain("تغییر این بخش در همهٔ طرح‌هایی که از آن استفاده می‌کنند دیده می‌شود.");
    expect(html).toContain("دیدن در ایده‌پردازی");
    expect(html).toContain('aria-current="true"');
    expect(html).toContain("سیستم هوشمند، در حال کار");
    expect(html).toContain("بخش دیگر، کامل");
    // Counts: open tasks/decisions/problems and total items/links.
    expect(html).toContain("کارها به ترتیب (1)");
    expect(html).toContain("تصمیم‌ها (1)");
    expect(html).toContain("مشکلات (1)");
    expect(html).toContain("آنچه این بخش دارد (1)");
    expect(html).toContain("سندها و فایل‌ها (2)");
    // Only the tasks group is open by default.
    const detailsTags = html.match(/<details[^>]*>/g) ?? [];
    expect(detailsTags.filter((tag) => tag.includes(" open="))).toHaveLength(1);
    expect(detailsTags.find((tag) => tag.includes(" open="))).toContain("sp-fold");
    expect(html).toContain("● کار جاری");
    expect(html).toContain("✓ انجام‌شده");
    expect(html).toContain("قابل عبور");
    expect(html).toContain("از کارها حساب می‌شود");
  });

  it("shows manual status controls without tasks and a simple list for more than seven parts", () => {
    const current = makePart({ id: "prt_1", name: "بخش ۱" });
    const many = Array.from({ length: 8 }, (_, index) =>
      makePart({ id: `prt_${index + 1}`, name: `بخش ${index + 1}` })
    );
    const html = render({ part: current, parts: many });
    expect(html).toContain("sp-vine-list");
    expect(html).toContain('role="group" aria-label="وضعیت بخش"');
    expect(html).toContain("ویژهٔ این طرح");
    expect(html).not.toContain("بخش مشترک");
  });

  it("shows subpart buttons and selected subpart editing controls when present", () => {
    const part = makePart({
      subParts: [
        {
          id: "sub_1",
          name: "قسمت الف",
          description: "کار",
          items: [],
          tasks: [],
          decisions: [],
          problems: [],
          links: [],
          status: "empty",
        },
      ],
      subPartIds: ["sub_1"],
    });
    const html = render({ part });
    expect(html).toContain("قسمت‌ها (اختیاری)");
    expect(html).toContain("کل بخش");
    expect(html).toContain("قسمت الف");
  });

  it("switches the whole section page to English and LTR when locale is en", () => {
    const shared = makePart({
      name: "سیستم هوشمند",
      role: "نقش",
      usedByDesignIds: ["d1", "d2"],
      status: "working",
      items: [{ id: "i1", name: "برد", description: "کنترل" }],
      tasks: [
        {
          id: "t1",
          name: "کار باز",
          current: true,
          currentPoint: "نیمه",
          result: "",
          evidence: "",
          done: false,
        },
      ],
      decisions: [{ id: "de1", text: "تصمیم باز", answer: "", done: false }],
      problems: [{ id: "pr1", text: "مشکل", answer: "", done: false }],
    });
    const html = render({
      locale: "en",
      part: shared,
      parts: [shared],
    });
    expect(html).toContain('dir="ltr"');
    expect(html).toContain('lang="en"');
    expect(html).toContain("Project home");
    expect(html).toContain("Back to plan");
    expect(html).toContain("Plan parts");
    expect(html).toContain("Shared part");
    expect(html).toContain("Shared with:");
    expect(html).toContain("The part&#x27;s name and type are defined in ideation");
    expect(html).toContain("View in ideation");
    expect(html).toContain("Changes to this part are visible in all plans");
    expect(html).toContain("Subparts (optional)");
    expect(html).toContain("What this part has (1)");
    expect(html).toContain("Tasks in order (1)");
    expect(html).toContain("Decisions (1)");
    expect(html).toContain("Problems (1)");
    expect(html).toContain("Documents and files");
    expect(html).toContain("Part status");
    expect(html).toContain("In progress");
    expect(html).toContain("Tasks in order");
    expect(html).not.toContain("بخش مشترک");
    expect(html).not.toContain("وضعیت بخش");
    expect(html).not.toContain("کارها به ترتیب");

    const auto = render({
      locale: "en",
      part: makePart({
        tasks: [
          {
            id: "t1",
            name: "کار",
            current: false,
            currentPoint: "",
            result: "",
            evidence: "",
            done: false,
          },
        ],
      }),
    });
    expect(auto).toContain("In progress");
    expect(auto).toContain("calculated from tasks.");
  });

  it("renders the section screen loading state in English with LTR direction", () => {
    const html = renderToStaticMarkup(
      <SectionScreen
        locale="en"
        projectId="p1"
        projectName="Demo"
        partId="prt_1"
      />
    );
    expect(html).toContain('dir="ltr"');
    expect(html).toContain('lang="en"');
    expect(html).toContain("Loading part…");
    expect(html).not.toContain("در حال خواندن بخش");
  });
});
