import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import {
  ActiveProject,
  ProjectStartCard,
  ProjectsScreen,
  buildStartRequest,
  createButtonDisabled,
  defaultNameStatus,
  asksDocuments,
  type StartStep,
  formatRelative,
  relativeBucket,
  inspectButtonDisabled,
  previewConfirmDisabled,
} from "./ProjectsScreen";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { InspectExistingProject } from "./generated/InspectExistingProject";
import type { Locale } from "./i18n";

const saved: ProjectSummary = {
  id: "a1",
  name: "Synthetic Alpha",
  origin: "existing",
  path_saved: true,
  last_opened_at: 2,
  start: null,
  path: "/synthetic/alpha",
  folder_missing: false,
};
const created: ProjectSummary = {
  id: "c3",
  name: "Synthetic Gamma",
  origin: "created",
  path_saved: true,
  last_opened_at: 1,
  start: null,
  path: "/synthetic/gamma",
  folder_missing: false,
};
const unsaved: ProjectSummary = {
  id: "b2",
  name: "Synthetic Beta",
  origin: "created",
  path_saved: false,
  last_opened_at: 1,
  start: { path: "partial-idea", name_status: "temporary", documents: "outline" },
  folder_missing: false,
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
      onRemove={vi.fn()}
      onRename={vi.fn()}
      onPickLocation={vi.fn(async () => null)}
      onStart={vi.fn()}
      {...extra}
    />
  );
}

describe("project list screen", () => {
  it("opens on the start page with core column, new button and empty state", () => {
    const en = render("en", []);
    expect(en).toContain("CORE");
    expect(en).toContain("New project");
    expect(en).toContain("No projects yet");
    expect(en).toContain('dir="ltr"');
    // The secondary add-existing button is enabled and replaces the old
    // disabled folder-opening path.
    expect(en).toContain('data-start="existing"');
    expect(en).toContain("Add existing project");
    expect(en).not.toMatch(/<button[^>]*disabled=""[^>]*data-start="existing"/);
    const fa = render("fa", []);
    expect(fa).toContain("پروژه‌ی تازه");
    expect(fa).toContain("هنوز پروژه‌ای ندارید");
    expect(fa).toContain('dir="rtl"');
    // Empty state has no form.
    expect(fa).not.toContain("<form");
  });

  it("shows the add-existing form: folder picker, inspect, cancel and unticked remember box", () => {
    const en = render("en", [], { initialStep: { kind: "existing" } });
    expect(en).toContain("Add existing project");
    expect(en).toContain("Choose a folder you already have");
    expect(en).toContain("Choose folder");
    expect(en).toContain("Inspect folder");
    expect(en).toContain("Cancel");
    expect(en).toContain("Remember this folder&#x27;s location on this computer");
    expect(en).not.toMatch(/type="checkbox"[^>]*checked/);
    expect(en).toContain("never inside the project");
    // Nothing can be inspected before a folder is chosen.
    expect(en).toMatch(/<button[^>]*disabled=""[^>]*>\s*Inspect folder/);
    expect(inspectButtonDisabled("", false)).toBe(true);
    expect(inspectButtonDisabled("   ", false)).toBe(true);
    expect(inspectButtonDisabled("/synthetic/article", false)).toBe(false);
    expect(inspectButtonDisabled("/synthetic/article", true)).toBe(true);
    expect(inspectButtonDisabled("/synthetic/article", false, true)).toBe(true);
  });

  it("shows the ordinary-folder preview: full path, editable name, exact file list, confirm and cancel", () => {
    const preview: InspectExistingProject = {
      path: "/synthetic/article",
      kind: "ordinary",
      suggested_name: "article",
      files_to_create: ["coresmart.toml"],
    };
    const en = render("en", [], {
      initialStep: { kind: "existing" },
      initialPreview: preview,
    });
    expect(en).toContain("Confirm adding existing project");
    expect(en).toContain("/synthetic/article");
    expect(en).toContain("Suggested project name (editable)");
    expect(en).toMatch(/name="existing-project-name"[^>]*value="article"/);
    expect(en).toContain("Files and folders that will be created in this folder");
    expect(en).toContain("coresmart.toml");
    expect(en).toContain("last file written");
    expect(en).toContain("added to the app&#x27;s list");
    expect(en).toContain("no &quot;ideation&quot; tree is created");
    expect(en).toContain("Create and add to list");
    expect(en).toContain("Cancel");
    expect(en).toContain("leaves no effect on disk");
    // The preview lists only the in-folder manifest, never application-data files.
    expect(en).not.toContain("projects.json");
    expect(en).not.toContain("profile");
    expect(previewConfirmDisabled("", false)).toBe(true);
    expect(previewConfirmDisabled("  ", false)).toBe(true);
    expect(previewConfirmDisabled("Article", false)).toBe(false);
    expect(previewConfirmDisabled("Article", true)).toBe(true);
    const source = readFileSync(new URL("./ProjectsScreen.tsx", import.meta.url).pathname, "utf8");
    expect(source).toContain("disabled={previewConfirmDisabled(previewName, busy)}");
    expect(source).toContain("submitAdd(preview.path, previewName.trim())");
    expect(source).toContain("submitAdd(result.path, null)");
    // Valid/registered folders and the confirm/cancel flows are wired.
    expect(source).toContain("result.kind === \"ordinary\"");
    expect(source).toContain("setView(\"existing\")");
    expect(source).toContain("onInspectExisting");
  });

  it("shows the add-error state with reason, choose-another-folder and untouched list", () => {
    const en = render("en", [saved], {
      initialStep: { kind: "existing" },
      initialAddError: "project-manifest-corrupt",
    });
    expect(en).toContain("corrupt");
    expect(en).toContain("Choose another folder");
    expect(en).toContain("untouched");
    expect(en).toContain("Synthetic Alpha");
    const fa = render("fa", [], {
      initialStep: { kind: "existing" },
      initialAddError: "project-manifest-unsupported",
    });
    expect(fa).toContain("پشتیبانی نمی‌شود");
    expect(fa).toContain("انتخاب پوشه‌ی دیگر");
    expect(fa).toContain("دست‌نخورده");
    // No preview confirm button in the error state.
    expect(fa).not.toContain("ساخت و افزودن به فهرست");
  });

  it("lists projects with path, relative time, rename and remove", () => {
    const en = render("en", [saved, created, unsaved]);
    const now = Date.now();
    expect(en).toContain("Synthetic Alpha");
    expect(en).toContain("Synthetic Gamma");
    expect(en).toContain("Synthetic Beta");
    // A saved path is shown for existing and created rows alike (ADR-0035).
    expect(en).toContain("/synthetic/alpha");
    expect(en).toContain("/synthetic/gamma");
    expect(en).toContain("Location not saved");
    expect(formatRelative("en", now, now)).toContain("Today");
    expect(formatRelative("en", now - 3 * 86_400_000, now)).toContain("3");
    expect(relativeBucket(now, now)).toEqual({ kind: "today" });
    expect(relativeBucket(now - 14 * 86_400_000, now)).toEqual({ kind: "weeks", count: 2 });
    expect(en.match(/Forget location/g) ?? []).toHaveLength(0);
    expect(en.match(/>Rename</g)?.length).toBe(3);
    expect(en.match(/data-remove=/g)?.length).toBe(3);
    expect(en).toContain("Remove from list");
    const fa = render("fa", [saved, created]);
    expect(fa.match(/data-remove=/g)?.length).toBe(2);
    expect(fa).toContain("/synthetic/gamma");
    expect(fa).toContain("/synthetic/alpha");
  });

  it("shows the simple form: name, parent folder, create and cancel, nothing on disk first", () => {
    const step: StartStep = { kind: "new", path: "defined-idea" };
    const en = render("en", [], { initialStep: step });
    expect(en).toContain("Project name");
    expect(en).toContain("Project folder");
    expect(en).toContain("Choose folder");
    expect(en).toContain("Create and open");
    // The create button stays disabled until a name is entered.
    expect(en).toMatch(/<button[^>]*disabled[^>]*>\s*Create and open/);
    expect(en).toContain("Cancel");
    expect(en).toContain("Nothing is written to disk");
    // No ADR-0030 questions in the simple form.
    expect(en).not.toContain("What do you already have?");
    expect(en).not.toContain("What is the project called?");
    const fa = render("fa", [], { initialStep: step });
    expect(fa).toContain("نام پروژه");
    expect(fa).toContain("پوشه‌ی پروژه");
    expect(fa).toContain("انتخاب پوشه");
    expect(fa).toContain("ساخت و باز کردن");
  });

  it("keeps create disabled when a name is entered but no parent folder is chosen", () => {
    expect(createButtonDisabled("My project", null, false)).toBe(true);
    expect(createButtonDisabled("My project", "", false)).toBe(true);
    expect(createButtonDisabled("   ", "/tmp/place", false)).toBe(true);
    expect(createButtonDisabled("My project", "/tmp/place", true)).toBe(true);
    expect(createButtonDisabled("My project", "/tmp/place", false)).toBe(false);
    // The rendered create button is wired to that condition.
    const source = readFileSync(new URL("./ProjectsScreen.tsx", import.meta.url).pathname, "utf8");
    expect(source).toContain("disabled={createButtonDisabled(name, parent, busy)}");
  });

  it("marks missing and unsaved rows with the badge and reconnects only those rows", () => {
    const missing = { ...created, id: "m9", name: "Gone Project", folder_missing: true };
    const en = render("en", [missing, created, unsaved]);
    expect(en).toContain("Gone Project");
    expect(en).toContain("Synthetic Gamma");
    expect(en.match(/Folder missing/g)?.length).toBe(2);
    expect(en.match(/data-choose-new=/g)?.length).toBe(2);
    expect(en).toContain('data-choose-new="m9"');
    expect(en).toContain('data-choose-new="b2"');
    expect(en).not.toContain('data-choose-new="c3"');
    expect(en).toContain("reconnects only this project");
    expect(en).not.toContain("Forget location");
    // The old banner above the list is gone.
    expect(en).not.toContain("found; it may have been moved or deleted");
    expect(en).toContain("Remove from list");
    const fa = render("fa", [missing]);
    expect(fa).toContain("پوشهٔ گم‌شده");
    expect(fa).toContain("انتخاب پوشهٔ جدید");
    expect(fa).not.toContain("فراموش کردن مسیر");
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
