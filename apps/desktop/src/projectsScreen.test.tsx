import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import {
  ActiveProject,
  IdeationNotice,
  ProjectStartCard,
  ProjectsScreen,
  buildStartRequest,
  defaultNameStatus,
  asksDocuments,
  type StartStep,
} from "./ProjectsScreen";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { Locale } from "./i18n";

const saved: ProjectSummary = {
  id: "a1",
  name: "Synthetic Alpha",
  origin: "existing",
  path_saved: true,
  last_opened_at: 2,
  start: null,
};
const unsaved: ProjectSummary = {
  id: "b2",
  name: "Synthetic Beta",
  origin: "created",
  path_saved: false,
  last_opened_at: 1,
  start: { path: "partial-idea", name_status: "temporary", documents: "outline" },
};

function render(
  locale: Locale,
  projects: ProjectSummary[],
  extra: Partial<Parameters<typeof ProjectsScreen>[0]> = {}
): string {
  return renderToStaticMarkup(
    <ProjectsScreen
      locale={locale}
      projects={projects}
      busy={false}
      rowError={null}
      error={null}
      notice={null}
      onAddExisting={vi.fn()}
      onOpen={vi.fn()}
      onReselect={vi.fn()}
      onForget={vi.fn()}
      onRename={vi.fn()}
      onPickLocation={vi.fn(async () => null)}
      onStart={vi.fn()}
      {...extra}
    />
  );
}

describe("project list screen", () => {
  it("opens on the start question with four ways in, in both languages", () => {
    const en = render("en", []);
    expect(en).toContain("What do you want to bring to life?");
    expect(en).toContain("I have a clear idea");
    expect(en).toContain("I have an idea, but it isn");
    expect(en).toContain("I don");
    expect(en).toContain("I have a project or plan and want to continue it");
    expect(en.match(/data-start=/g)?.length).toBe(4);
    expect(en).toContain('class="sapling"');
    expect(en).toContain('dir="ltr"');
    const fa = render("fa", []);
    expect(fa).toContain("می‌خواهی چه چیزی را به وجود بیاوری؟");
    expect(fa).toContain("ایدهٔ مشخصی دارم");
    expect(fa).toContain("پروژه یا طرحی دارم و می‌خواهم ادامه‌اش بدهم");
    expect(fa).toContain('dir="rtl"');
    // No form, no required field on the first screen.
    expect(fa).not.toContain("<form");
    expect(fa).not.toContain("<input");
  });

  it("asks for consent before saving a location: the box starts unticked", () => {
    const en = render("en", [], { initialStep: { kind: "existing" } });
    expect(en).toContain("Add existing project");
    expect(en).toContain("Remember this folder&#x27;s location on this computer");
    expect(en).not.toMatch(/type="checkbox"[^>]*checked/);
    expect(en).toContain("never inside the project");
  });

  it("lists each project with its location state and forget only when saved", () => {
    const en = render("en", [saved, unsaved]);
    expect(en).toContain("Synthetic Alpha");
    expect(en).toContain("Synthetic Beta");
    expect(en).toContain("Location saved");
    expect(en).toContain("Location not saved");
    expect(en.match(/Forget location/g)?.length).toBe(1);
    expect(en.match(/>Open</g)?.length).toBe(2);
    expect(en.match(/>Rename</g)?.length).toBe(2);
  });

  it("shows a clear error with Choose folder again for a moved folder", () => {
    const en = render("en", [saved], {
      rowError: { id: "a1", key: "error-project-folder-missing", reselect: true },
    });
    expect(en).toContain("The project folder wasn");
    expect(en).toContain("Choose folder again");
    const fa = render("fa", [saved], {
      rowError: { id: "a1", key: "error-project-folder-missing", reselect: true },
    });
    expect(fa).toContain("پوشهٔ پروژه پیدا نشد");
    expect(fa).toContain("انتخاب دوبارهٔ پوشه");
  });

  it("does not offer re-choosing for errors a new folder cannot fix", () => {
    const en = render("en", [], { error: "error-project-folder-exists" });
    expect(en).toContain("A folder with this name already exists there. Nothing was changed.");
    expect(en).not.toContain("Choose folder again");
  });

  it("keeps Create disabled until a location is chosen, never for a missing name", () => {
    const step: StartStep = { kind: "new", path: "no-idea" };
    const en = render("en", [], { initialStep: step });
    expect(en).toMatch(/<button type="submit" class="start-create" disabled="">Create project<\/button>/);
    expect(en).toContain("No location chosen");
    expect(en).toContain("Folder name:");
    expect(en).toContain("New project");
    // No idea yet: only the name and location are asked, not documents.
    expect(en).not.toContain("What do you already have?");
    expect(en).toMatch(/checked="" value="none"/);
  });

  it("asks what material exists only for an idea the user already has", () => {
    const en = render("en", [], { initialStep: { kind: "new", path: "partial-idea" } });
    expect(en).toContain("What do you already have?");
    expect(en).toContain("Part of the project is already built or running");
    expect(en).toMatch(/checked="" value="temporary"/);
    const fa = render("fa", [], { initialStep: { kind: "new", path: "defined-idea" } });
    expect(fa).toContain("چه چیزهایی از قبل داری؟");
    expect(fa).toContain("نام پوشه:");
  });
});

describe("start request", () => {
  it("suggests a name answer per path and asks documents only with an idea", () => {
    expect(defaultNameStatus("defined-idea")).toBe("definite");
    expect(defaultNameStatus("partial-idea")).toBe("temporary");
    expect(defaultNameStatus("no-idea")).toBe("none");
    expect(asksDocuments("no-idea")).toBe(false);
    expect(asksDocuments("partial-idea")).toBe(true);
  });

  it("turns an empty name into 'no name yet' and drops documents it did not ask", () => {
    expect(buildStartRequest("defined-idea", "definite", "  ", "outline")).toEqual({
      name: "",
      start: { path: "defined-idea", name_status: "none", documents: "outline" },
    });
    expect(buildStartRequest("no-idea", "temporary", " Seed ", "files")).toEqual({
      name: "Seed",
      start: { path: "no-idea", name_status: "temporary" },
    });
  });
});

describe("start card", () => {
  it("shows start answers open while the name is not settled, and nothing without answers", () => {
    const html = renderToStaticMarkup(
      <ProjectStartCard locale="fa" project={unsaved} onRename={vi.fn()} onUpdateStart={vi.fn()} />
    );
    expect(html).toContain("اطلاعات شروع پروژه");
    expect(html).toContain("<details class=\"project-start\" open=\"\"");
    expect(html).toContain("طرح یا مستندات اولیه دارم");
    const none = renderToStaticMarkup(
      <ProjectStartCard locale="fa" project={saved} onRename={vi.fn()} onUpdateStart={vi.fn()} />
    );
    expect(none).toBe("");
  });
});

describe("active project", () => {
  it("names the active project in both languages", () => {
    const en = renderToStaticMarkup(<ActiveProject locale="en" name="Synthetic Alpha" />);
    expect(en).toContain("Active project:");
    expect(en).toContain("Synthetic Alpha");
    const fa = renderToStaticMarkup(<ActiveProject locale="fa" name="Synthetic Alpha" />);
    expect(fa).toContain("پروژهٔ فعال:");
  });
});

describe("ideation notice", () => {
  const all = [
    "ایده‌پردازی",
    "ایده‌پردازی/ایده‌های خام",
    "ایده‌پردازی/الهامات و منابع",
    "ایده‌پردازی/توسعه و بررسی ایده‌ها",
    "ایده‌پردازی/ایده‌های منتخب",
    "ایده‌پردازی/گفت‌وگوها",
  ];
  const view = (present: string[], missing: string[], blocked: string[] = [], created: string[] = []) => ({
    present,
    missing,
    blocked,
    created,
  });

  it("offers to create the folders only when some are missing", () => {
    const html = renderToStaticMarkup(
      <IdeationNotice locale="fa" view={view([], all)} busy={false} onCreate={vi.fn()} />
    );
    expect(html).toContain("ساخت پوشه‌های ایده‌پردازی");
    expect(html).toContain("هیچ فایل یا پوشهٔ موجودی حذف");
    const none = renderToStaticMarkup(
      <IdeationNotice locale="fa" view={view(all, [])} busy={false} onCreate={vi.fn()} />
    );
    expect(none).toBe("");
  });

  it("confirms what was created and reports names taken by a file", () => {
    const created = renderToStaticMarkup(
      <IdeationNotice locale="en" view={view(all, [], [], all.slice(1))} busy={false} onCreate={vi.fn()} />
    );
    expect(created).toContain("Ideation folders are ready");
    expect(created).toContain("5");
    const blocked = renderToStaticMarkup(
      <IdeationNotice
        locale="fa"
        view={view([all[0]], [], [all[2]])}
        busy={false}
        onCreate={vi.fn()}
      />
    );
    expect(blocked).toContain("دست‌نخورده");
    expect(blocked).toContain("الهامات و منابع");
    expect(blocked).not.toContain("ساخت پوشه‌های ایده‌پردازی");
  });
});
