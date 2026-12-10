import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { ActiveProject, ProjectsScreen } from "./ProjectsScreen";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { Locale } from "./i18n";

const saved: ProjectSummary = {
  id: "a1",
  name: "Synthetic Alpha",
  origin: "existing",
  path_saved: true,
  last_opened_at: 2,
};
const unsaved: ProjectSummary = {
  id: "b2",
  name: "Synthetic Beta",
  origin: "created",
  path_saved: false,
  last_opened_at: 1,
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
      onPickLocation={vi.fn(async () => null)}
      onCreate={vi.fn()}
      {...extra}
    />
  );
}

describe("project list screen", () => {
  it("guides a first-time user in both languages", () => {
    const en = render("en", []);
    expect(en).toContain("Projects");
    expect(en).toContain("No projects yet");
    expect(en).toContain("Add existing project");
    expect(en).toContain("New project");
    expect(en).toContain('dir="ltr"');
    const fa = render("fa", []);
    expect(fa).toContain("پروژه‌ها");
    expect(fa).toContain("افزودن پروژهٔ موجود");
    expect(fa).toContain("پروژهٔ جدید");
    expect(fa).toContain('dir="rtl"');
  });

  it("asks for consent before saving a location: the box starts unticked", () => {
    const en = render("en", []);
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

  it("keeps Create disabled until a name and location are given", () => {
    const en = render("en", []);
    expect(en).toMatch(/<button type="submit" disabled="">Create project<\/button>/);
    expect(en).toContain("No location chosen");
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
