import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import type { Workshop } from "./generated/Workshop";
import { ProjectHome } from "./ProjectHome";
import { WorkshopPage } from "./WorkshopScreen";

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
  it("renders the entry button enabled, without the coming-soon badge, in both views", () => {
    for (const target of [{ kind: "project" as const }, { kind: "plan" as const, id: "p1" }]) {
      const html = homeHtml(target);
      expect(html).toMatch(/<button type="button">ورود به کارگاه ایده<\/button>/);
      expect(html).not.toContain("به‌زودی");
      expect(html).not.toMatch(/class="soon"/);
    }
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
    // Later-stage features are consciously not built.
    expect(screen).toContain("workshop-stage-not-built");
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
