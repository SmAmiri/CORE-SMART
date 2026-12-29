import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import type { Workshop } from "./generated/Workshop";
import { translate } from "./i18n";
import { ProjectHome } from "./ProjectHome";
import { workshopReportLabels, workshopWithAddedPart } from "./workshop";
import {
  ideaPoint,
  parseConvertError,
  sectionPoint,
  workshopCanvasHeight,
  WorkshopPage,
} from "./WorkshopScreen";

const source = (file: string): string =>
  readFileSync(new URL(file, import.meta.url).pathname, "utf8");

const emptyWorkshop: Workshop = {
  version: 1,
  description: "",
  ideas: [],
  section_texts: {},
  parts: [],
  notes: {},
  reached: 1,
  conversions: [],
};

function homeHtml(target: { kind: "project" } | { kind: "plan"; id: string } = { kind: "project" }): string {
  const outline =
    target.kind === "plan"
      ? { version: 1, project_summary: "", plans: [{ id: target.id, title: "طرح", summary: "" }], sections: [] }
      : null;
  return renderToStaticMarkup(
    <ProjectHome
      locale="fa"
      projectName="پروژهٔ نمونه"
      outline={outline}
      target={target}
      editing={false}
      draftTitle=""
      draftSummary=""
      busy={false}
      error={null}
      ideation={null}
      ideationBusy={false}
      onCreateIdeation={vi.fn()}
      onOpenWorkshop={vi.fn()}
      onEdit={vi.fn()}
      onDraftTitle={vi.fn()}
      onDraftSummary={vi.fn()}
      onSave={vi.fn()}
      onCancel={vi.fn()}
      onOpenPlan={vi.fn()}
      onBack={vi.fn()}
      onAddPlan={vi.fn()}
      onChangeProject={vi.fn()}
      onLocaleChange={vi.fn()}
      theme="light"
      onThemeChange={vi.fn()}
      toolsOpen={false}
      onTools={vi.fn()}
      tools={null}
    />
  );
}

const stageButton = (html: string, stage: number): string =>
  html.match(new RegExp(`<button[^>]*data-stage="${stage}"[^>]*>`))?.[0] ?? "";

describe("ideation workshop entry", () => {
  it("renders the project workshop entry and the plan design-ideation entry, without the coming-soon badge", () => {
    const project = homeHtml({ kind: "project" });
    expect(project).toMatch(/<button type="button">ورود به کارگاه ایده<\/button>/);
    expect(project).not.toContain("به‌زودی");
    expect(project).not.toMatch(/class="soon"/);

    const plan = homeHtml({ kind: "plan", id: "p1" });
    expect(plan).toContain("ورود به ایده‌پردازی طرح");
    expect(plan).not.toMatch(/<button type="button">ورود به کارگاه ایده<\/button>/);
    expect(plan).not.toContain("به‌زودی");
    expect(plan).not.toMatch(/class="soon"/);
  });

  it("wires the button click to opening the workshop screen in App", () => {
    const home = source("./ProjectHome.tsx");
    expect(home).toContain('onClick={onOpenWorkshop}');
    expect(home).toContain('{t("home-ideation-enter")}');

    const app = source("./App.tsx");
    expect(app).toContain('"workshop"');
    expect(app).toContain('onOpenWorkshop={() => setScreen("workshop")}');
    expect(app).toContain('screen === "workshop" ? (');
    expect(app).toContain("<WorkshopScreen");
    expect(app).toContain('onBack={() => setScreen("home")}');
    // The large shell header is hidden on the workshop, like the home; the
    // language and theme controls stay reachable from the home's tools.
    expect(app).toContain('onHomeChange(screen === "home" || screen === "workshop")');
    const route = app.slice(app.indexOf('screen === "workshop" ? ('), app.indexOf(') : (', app.indexOf('screen === "workshop" ? (')));
    expect(route).toContain("projectId={project?.id ?? \"\"}");
  });

  it("renders the six stages, next-work bar, canvas and entry panel", () => {
    const page = renderToStaticMarkup(
      <WorkshopPage
        locale="fa"
        projectName="پروژهٔ نمونه"
        state={{
          status: "ready",
          workshop: {
            ...emptyWorkshop,
            description: "ایده‌های اولیه",
            reached: 2,
            ideas: [
              { id: "i1", text: "ایده", tag: "", value: 3, difficulty: 3, scored: false, parked: false, picked: false, links: [] },
            ],
          },
        }}
        onBack={vi.fn()}
      />
    );
    expect(page).toContain("کارگاه ایده‌پردازی");
    expect(page).toContain("بازگشت به خانه");
    expect(page).toContain("ایده‌های اولیه");
    expect(page).toContain("ایده‌های ثبت‌شده");
    expect(page).toContain("پروژهٔ نمونه");
    for (const stage of [1, 2, 3, 4, 5, 6]) {
      expect(page).toContain(`data-stage="${stage}"`);
    }
    expect(page).toContain("workshop-steps");
    expect(page).toContain("workshop-next");
    expect(page).toContain("workshop-stage");
    expect(page).toContain("workshop-core");
    expect(page).toContain("workshop-side");
    expect(page).toContain("توضیح کارگاه");
    expect(page).toContain("ذخیرهٔ توضیح");
    expect(page).toContain("پیشنهاد برای شروع");
    expect(page).toContain("ثبت سریع ایده");
    expect(page).toContain("افزودن");
  });

  it("locks stages above reached and leaves reached stages open", () => {
    const fresh = renderToStaticMarkup(
      <WorkshopPage
        locale="fa"
        projectName="نمونه"
        state={{ status: "ready", workshop: emptyWorkshop }}
        onBack={vi.fn()}
      />
    );
    expect(stageButton(fresh, 1)).not.toBe("");
    expect(stageButton(fresh, 1)).not.toContain("disabled");
    for (const stage of [2, 3, 4, 5, 6]) {
      expect(stageButton(fresh, stage)).toContain("disabled");
      expect(stageButton(fresh, stage)).toContain("locked");
    }
    expect(fresh).toContain("کار بعدی: یک ایده ثبت کن");
    expect(fresh).not.toContain("برو به مرحلهٔ");

    const opened = renderToStaticMarkup(
      <WorkshopPage
        locale="fa"
        projectName="نمونه"
        state={{ status: "ready", workshop: { ...emptyWorkshop, reached: 3 } }}
        onBack={vi.fn()}
      />
    );
    for (const stage of [1, 2, 3]) {
      expect(stageButton(opened, stage)).not.toContain("disabled");
    }
    for (const stage of [4, 5, 6]) {
      expect(stageButton(opened, stage)).toContain("disabled");
    }
    expect(opened).toContain("برو به مرحلهٔ «امتیاز و ارتباط»");
  });

  it("runs the start stage through the existing workshop IPC without touching the contract", () => {
    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopLoad(projectId)");
    expect(screen).toContain("workshopSetDescription");
    expect(screen).toContain("workshopAddIdea");
    expect(screen).toContain("workshopRenameIdea");
    expect(screen).toContain("workshopDeleteIdea");
    // Unsaved drafts are warned on back and on unload rather than dropped.
    expect(screen).toContain("onClick={requestBack}");
    expect(screen).toContain("beforeunload");
    expect(screen).toContain("workshop-unsaved");
    expect(screen).toContain("workshop-leave-unsaved");
    // Later stages are built in this screen, not a placeholder.
    expect(screen).not.toContain("workshop-stage-not-built");
  });

  it("builds the categorize stage: tags, link-as-idea, text file and note", () => {
    const page = renderToStaticMarkup(
      <WorkshopPage
        locale="fa"
        projectId="p1"
        projectName="پروژهٔ نمونه"
        initialStage={2}
        state={{
          status: "ready",
          workshop: {
            ...emptyWorkshop,
            reached: 2,
            description: "توضیح",
            notes: { categorize: "نظر قبلی" },
            ideas: [
              { id: "i1", text: "ایدهٔ اول", tag: "مشکل", value: 3, difficulty: 3, scored: false, parked: false, picked: false, links: [] },
            ],
          },
        }}
        onBack={vi.fn()}
      />
    );
    expect(page).toContain("دسته‌بندی");
    expect(page).toContain("دسته‌های پیشنهادی");
    for (const tag of ["ویژگی", "مشکل", "خروجی", "فکر خام"]) {
      expect(page).toContain(tag);
    }
    expect(page).toContain("دستهٔ دلخواه");
    expect(page).toContain("ثبت دسته");
    expect(page).toContain("ایدهٔ اول");
    expect(page).toContain("وارد کردن مطلب موجود");
    expect(page).toContain("افزودن لینک");
    expect(page).toContain("فایل متنی");
    expect(page).toContain("انتخاب فایل متنی");
    expect(page).toContain("۱ مگابایت");
    expect(page).toContain("نظر تو");
    expect(page).toContain("نظر قبلی");
    expect(page).toContain("ذخیرهٔ نظر");
    expect(page).not.toContain("امکانات این مرحله هنوز ساخته نشده است");

    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopSetTag");
    expect(screen).toContain("workshopSetNote");
    expect(screen).toContain("workshopReadImportFile");
    expect(screen).toContain('"workshop-note-saved"');
    expect(screen).toContain('"categorize"');
    expect(screen).toContain('extensions: ["txt", "md"]');
    expect(screen).toContain("workshop-file-too-large");
  });

  it("keeps the workshop panel at 340px on the physical right and token colours", () => {
    const css = source("./styles.css");
    const side = css.slice(css.indexOf(".workshop-side {"), css.indexOf("}", css.indexOf(".workshop-side {")));
    expect(side).toContain("inline-size: 340px");
    expect(side).toContain("background: var(--card)");
    expect(side).toContain("color: var(--ink)");
    expect(css).toContain(".workshop-main {\n  display: grid;\n  grid-template-columns: minmax(0, 1fr) 340px;");
    expect(css).toContain("grid-template-columns: 340px minmax(0, 1fr);");
    expect(css).toContain("@media (max-width: 900px)");
  });

  it("shows the empty description, loading and path-not-saved error states", () => {
    const ready = renderToStaticMarkup(
      <WorkshopPage locale="fa" projectName="نمونه" state={{ status: "ready", workshop: emptyWorkshop }} onBack={vi.fn()} />
    );
    expect(ready).toContain("هنوز توضیحی برای کارگاه نوشته نشده است.");

    const loading = renderToStaticMarkup(
      <WorkshopPage locale="fa" projectName="نمونه" state={{ status: "loading" }} onBack={vi.fn()} />
    );
    expect(loading).toContain("در حال خواندن کارگاه…");

    const unsaved = renderToStaticMarkup(
      <WorkshopPage
        locale="fa"
        projectName="نمونه"
        state={{ status: "error", code: "project-path-not-saved" }}
        onBack={vi.fn()}
      />
    );
    expect(unsaved).toContain("مسیر این پروژه ذخیره نشده است");
  });
});

type Selection = { kind: "idea"; id: string } | { kind: "section"; index: number };

function renderWorkshop(
  workshop: Workshop,
  options: {
    stage?: number;
    selection?: Selection;
    showAll?: boolean;
    projectName?: string;
  } = {}
): string {
  return renderToStaticMarkup(
    <WorkshopPage
      locale="fa"
      projectId="p1"
      projectName={options.projectName ?? "پروژهٔ نمونه"}
      state={{ status: "ready", workshop }}
      onBack={vi.fn()}
      initialStage={options.stage ?? 1}
      initialSelection={options.selection}
      initialShowAll={options.showAll ?? false}
    />
  );
}

const actionButton = (html: string, label: string): string =>
  html.match(
    new RegExp(`<button[^>]*>(?:(?!</button>).)*${label}(?:(?!</button>).)*</button>`)
  )?.[0] ?? "";

describe("ideation workshop stages 3 to 6", () => {
  const idea = (
    id: string,
    text: string,
    patch: Partial<Workshop["ideas"][number]> = {}
  ): Workshop["ideas"][number] => ({
    id,
    text,
    tag: "",
    value: 3,
    difficulty: 3,
    scored: false,
    parked: false,
    picked: false,
    links: [],
    ...patch,
  });

  it("opens stage 3 with idea scoring, parking, links, canvas strapline and note", () => {
    const workshop: Workshop = {
      ...emptyWorkshop,
      reached: 3,
      ideas: [
        idea("i1", "ایدهٔ اول", {
          value: 5,
          difficulty: 2,
          scored: true,
          links: ["i2"],
        }),
        idea("i2", "ایدهٔ دوم", { links: ["i1"] }),
        idea("i3", "ایدهٔ سوم", { parked: true }),
      ],
    };
    const page = renderWorkshop(workshop, {
      stage: 3,
      selection: { kind: "idea", id: "i1" },
    });
    expect(page).toContain("ارزش: ۵");
    expect(page).toContain("سختی: ۲");
    expect(page).toContain('type="range"');
    expect(page).toContain('aria-label="ارزش"');
    expect(page).toContain('aria-label="سختی"');
    expect(page).toContain("پارکینگ (برای بعد)");
    expect(page).toContain("وصل به");
    expect(page).toContain("ایدهٔ دوم");
    expect(page).toContain("workshop-link-line");
    expect(page).toContain("ارزش ۵ · سختی ۲");
    expect(page).toContain("بعداً");
    expect(page).toContain("workshop-idea-node parked");
    // The compare action unlocks at stage 4, not stage 3.
    expect(actionButton(page, "مقایسه")).toContain("hidden");
    expect(actionButton(page, "گزارش")).toContain("hidden");
    expect(page).not.toContain("workshop-section-node");

    const stage = renderWorkshop(workshop, { stage: 3 });
    expect(stage).toContain("روی هر ایده کلیک کن");
    expect(stage).toContain("✓ ایدهٔ اول");
    expect(stage).toContain("نظر تو");
    expect(stage).toContain("ذخیرهٔ نظر");

    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopSetScores");
    expect(screen).toContain("workshopSetParked");
    expect(screen).toContain("workshopLinkIdeas");
    expect(screen).toContain("workshopUnlinkIdeas");
    expect(screen).toContain('renderNote(current, "score_link")');
    expect(screen).toContain("scoreDrafts");
  });

  it("opens stage 4 with auto pick, manual picks, compare table and note", () => {
    const workshop: Workshop = {
      ...emptyWorkshop,
      reached: 4,
      ideas: [
        idea("i1", "ایدهٔ اول", { value: 5, difficulty: 1, scored: true }),
        idea("i2", "ایدهٔ دوم", {
          value: 4,
          difficulty: 2,
          scored: true,
          picked: true,
        }),
      ],
    };
    const page = renderWorkshop(workshop, { stage: 4 });
    expect(page).toContain("انتخاب پیشنهادی");
    expect(page).toContain("ایدهٔ اول — ارزش ۵، سختی ۱");
    expect(page).toContain("ایدهٔ دوم — ارزش ۴، سختی ۲");
    expect(page).toContain("چرا این‌ها؟ یا چرا چیز دیگری؟");
    expect(page).toContain("نظر تو");
    expect(actionButton(page, "مقایسه")).not.toContain("hidden");
    expect(actionButton(page, "مقایسه")).toContain('data-g="3"');
    expect(actionButton(page, "گزارش")).toContain("hidden");
    expect(page).not.toContain("workshop-section-node");
    expect(page).toContain("workshop-idea-node picked");

    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopSuggestPick");
    expect(screen).toContain("workshopSetPicked");
    expect(screen).toContain("workshopCompareRows");
    expect(screen).toContain("workshop-compare-table");
    expect(screen).toContain('renderNote(current, "choose", "workshop-note-placeholder-choose")');
  });

  it("opens stage 5 with the seven section nodes, design layout and note", () => {
    const workshop: Workshop = {
      ...emptyWorkshop,
      reached: 5,
      ideas: [idea("i1", "ایدهٔ اول", { picked: true, value: 4, difficulty: 2, scored: true })],
      section_texts: { problem_goal: "حل مشکل" },
      parts: [{ id: "p1", text: "هسته", shared: true }],
    };
    const page = renderWorkshop(workshop, { stage: 5 });
    expect((page.match(/workshop-section-node/g) ?? []).length).toBe(7);
    expect(page).toContain("مسئله و هدف");
    expect(page).toContain("مخاطب و سناریو");
    expect(page).toContain("محدوده");
    expect(page).toContain("قطعه‌ها");
    expect(page).toContain("سؤال‌ها و تصمیم‌ها");
    expect(page).toContain("نقشهٔ راه");
    expect(page).toContain("ریسک‌ها");
    expect(page).toContain("تکمیل شده");
    expect(page).toContain("height:600px");
    expect(page).toContain("نظر تو");
    expect(actionButton(page, "مقایسه")).not.toContain("hidden");
    expect(actionButton(page, "گزارش")).toContain("hidden");

    const sectionEditor = renderWorkshop(workshop, {
      stage: 5,
      selection: { kind: "section", index: 0 },
    });
    expect(sectionEditor).toContain("چه مشکلی حل می‌شود و موفقیت یعنی چه؟");
    expect(sectionEditor).toContain("موفقیت را با یک معیار قابل‌سنجش بنویس:");
    expect(sectionEditor).toContain("حل مشکل");
    expect(sectionEditor).toContain("ذخیرهٔ بخش");
    expect(sectionEditor).toContain("بازگشت به طراحی");

    const partsEditor = renderWorkshop(workshop, {
      stage: 5,
      selection: { kind: "section", index: 3 },
    });
    expect(partsEditor).toContain("پروژه از چه بخش‌هایی ساخته می‌شود؟");
    expect(partsEditor).toContain("هسته");
    expect(partsEditor).toContain("workshop-part-shared");
    expect(partsEditor).toContain("مشترک");
    expect(partsEditor).toContain("مشترک بین طرح‌ها");
    expect(partsEditor).toContain("افزودن قطعه");
    expect(partsEditor).toContain("حذف");
    expect(partsEditor).toContain("ذخیرهٔ نام");

    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopSetSectionText");
    expect(screen).toContain("workshopAddPart");
    expect(screen).toContain("workshopRenamePart");
    expect(screen).toContain("workshopSetPartShared");
    expect(screen).toContain("workshopDeletePart");
    expect(screen).toContain('renderNote(current, "design")');
  });

  it("opens stage 6 with outputs, report/build/copy/download/convert wiring and note", () => {
    const workshop: Workshop = {
      ...emptyWorkshop,
      reached: 6,
      notes: { output: "نگرانی آخر" },
      section_texts: { problem_goal: "الف", audience_scenario: "ب", scope: "ج" },
    };
    const page = renderWorkshop(workshop, { stage: 6 });
    expect(page).toContain("اول «گزارش» را بخوان، بعد «دستور ساخت» را بگیر");
    expect(page).toContain("آخرین نظر یا نگرانی‌ات پیش از ساخت.");
    expect(page).toContain("نگرانی آخر");
    for (const label of ["گزارش", "دستور ساخت", "دانلود Markdown", "تبدیل به طرح"]) {
      const button = actionButton(page, label);
      expect(button, label).toContain('data-g="5"');
      expect(button, label).not.toContain("hidden");
    }
    expect(actionButton(page, "مقایسه")).not.toContain("hidden");
    expect(page).toContain("workshop-section-node");

    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("workshopReport(\n        projectId,");
    expect(screen).toContain("workshopReportLabels(locale, projectName)");
    expect(screen).toContain("workshopInstructionText(");
    expect(screen).toContain('t("workshop-build-prefix")');
    expect(screen).toContain("saveDialog(");
    expect(screen).toContain("workshopExportReport(");
    expect(screen).toContain("workshopConvertToPlan(");
    expect(screen).toContain("workshopRecordConversion(");
    expect(screen).toContain("workshop-convert-confirm");
    expect(screen).toContain("failedPlanId");
    expect(screen).toContain("navigator.clipboard.writeText");
    expect(screen).toContain('renderNote(current, "output", "workshop-note-placeholder-output")');
  });

  it("shows a clear duplicate-name error in both locales and lets the user rename", () => {
    expect(translate("fa", "workshop-convert-duplicate-name")).toContain(
      "این نام قبلاً وجود دارد"
    );
    expect(translate("en", "workshop-convert-duplicate-name")).toContain(
      "This name already exists"
    );
    expect(parseConvertError({ error: "duplicateName", name: "طرح" })).toEqual({
      kind: "duplicate",
    });
    expect(
      parseConvertError(JSON.stringify({ error: "duplicateName", name: "طرح" }))
    ).toEqual({ kind: "duplicate" });
    expect(
      parseConvertError({
        error: "recordConversionFailed",
        code: "record-conversion-failed",
        plan_id: "dsn_1",
      })
    ).toEqual({ kind: "record", planId: "dsn_1" });
    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain('record.error === "duplicateName"');
    expect(screen).toContain('error: "workshop-convert-duplicate-name"');
    expect(screen).toContain("const locked = modal.busy || failedPlanId !== null");
    expect(screen).toContain("error: null");
  });

  it("show-all unlocks every stage and canvas layer without changing stored reached", () => {
    const fresh: Workshop = {
      ...emptyWorkshop,
      reached: 1,
      ideas: [idea("i1", "تنها ایده")],
    };
    const locked = renderWorkshop(fresh);
    for (const stage of [2, 3, 4, 5, 6]) {
      expect(stageButton(locked, stage)).toContain("disabled");
    }
    expect(locked).not.toContain("workshop-section-node");
    expect(actionButton(locked, "تبدیل به طرح")).toContain("hidden");

    const all = renderWorkshop(fresh, { showAll: true });
    for (const stage of [1, 2, 3, 4, 5, 6]) {
      expect(stageButton(all, stage)).not.toContain("disabled");
    }
    expect(all).toContain("workshop-section-node");
    expect(all).toContain("همهٔ مرحله‌ها باز است.");
    for (const label of ["مقایسه", "گزارش", "دستور ساخت", "دانلود Markdown", "تبدیل به طرح"]) {
      expect(actionButton(all, label)).not.toContain("hidden");
    }
    const screen = source("./WorkshopScreen.tsx");
    expect(screen).toContain("const [showAll, setShowAll] = useState(initialShowAll)");
    expect(screen).toContain("const effectiveReached = showAll ? 6 : reached");
  });

  it("lays out canvas points and heights like the mockup", () => {
    expect(ideaPoint(0, 4)).toEqual({ left: 430, top: 50 });
    expect(ideaPoint(1, 4).left).toBeCloseTo(760, 5);
    expect(ideaPoint(1, 4).top).toBeCloseTo(210, 5);
    expect(ideaPoint(0, 4, true)).toEqual({ left: 755, top: 490 });
    expect(ideaPoint(1, 4, true)).toEqual({ left: 540, top: 490 });
    expect(ideaPoint(4, 4, true)).toEqual({ left: 755, top: 570 });
    expect(sectionPoint(0)).toEqual({ left: 710, top: 60 });
    expect(sectionPoint(3)).toEqual({ left: 710, top: 360 });
    expect(sectionPoint(4)).toEqual({ left: 150, top: 60 });
    expect(sectionPoint(6)).toEqual({ left: 150, top: 260 });
    expect(workshopCanvasHeight(0, false)).toBe(430);
    expect(workshopCanvasHeight(5, true)).toBe(680);
  });

  it("builds report labels and the multiline build prefix from the catalogue", () => {
    const labels = workshopReportLabels("fa", "پروژهٔ نمونه");
    expect(labels.title).toBe("پروژهٔ نمونه");
    expect(labels.description).toBe("توضیح");
    expect(labels.section_titles).toHaveLength(6);
    expect(labels.note_titles).toHaveLength(5);
    expect(labels.section_titles[0]).toBe("مسئله و هدف");
    expect(labels.section_titles[5]).toBe("ریسک‌ها");
    expect(labels.note_titles).toEqual([
      "دسته‌بندی",
      "امتیاز و ارتباط",
      "انتخاب",
      "طراحی",
      "خروجی",
    ]);
    expect(labels.active_ideas).toBe("ایده‌های فعال");
    expect(labels.parked_ideas).toBe("پارکینگ");
    expect(labels.notes_title).toBe("نظرهای من");
    expect(labels.empty_marker).toBe("—");

    const prefixFa = translate("fa", "workshop-build-prefix");
    expect(prefixFa.split("\n")).toHaveLength(4);
    expect(prefixFa).toContain("تو مدل کدنویس این پروژه‌ای");
    expect(prefixFa).toContain("فقط موارد داخل محدوده را بساز");
    expect(prefixFa).toContain("پیش از کدنویسی بپرس");
    expect(prefixFa).toContain("منتظر تأیید بمان");
    const prefixEn = translate("en", "workshop-build-prefix");
    expect(prefixEn.split("\n")).toHaveLength(4);
  });

  it("updates a locally added part with the sticky reached rule", () => {
    const workshop: Workshop = {
      ...emptyWorkshop,
      reached: 5,
      section_texts: { problem_goal: "الف", audience_scenario: "ب" },
    };
    const part = { id: "p1", text: "هسته", shared: false };
    const updated = workshopWithAddedPart(workshop, part);
    expect(updated.parts).toEqual([part]);
    expect(updated.reached).toBe(6);
    expect(workshop.parts).toEqual([]);
  });

  it("styles the new workshop controls with shared tokens and hidden support", () => {
    const css = source("./styles.css");
    expect(css).toContain(".workshop-page [hidden] {\n  display: none !important;\n}");
    expect(css).toContain(".workshop-link-line");
    expect(css).toContain("stroke: var(--shared-border);");
    expect(css).toContain(".workshop-part-shared");
    expect(css).toContain("background: var(--shared-bg);");
    expect(css).toContain(".workshop-warning");
    expect(css).toContain(".workshop-slider");
    expect(css).toContain(".workshop-overlay");
    expect(css).toContain(".workshop-compare-table");
    expect(css).toContain("margin-inline-end: auto;");
    // Existing panel/responsive contract stays intact.
    expect(css).toContain(".workshop-main {\n  display: grid;\n  grid-template-columns: minmax(0, 1fr) 340px;");
    expect(css).toContain("@media (max-width: 900px)");
  });
});
