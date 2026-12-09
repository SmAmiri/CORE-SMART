import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { DashboardPanel } from "./DashboardPanel";
import { currentRow, dashboardDiagnostic, openable, selectedRow, tasksForSection } from "./dashboard";
import type { DashboardView } from "./generated/DashboardView";
import type { CockpitView } from "./generated/CockpitView";

const field = (binding: string, relative: string, value: string | null) => ({
  binding,
  relative,
  value,
  date: "2026-10-08",
  state: value ? "valid" : "missing-field",
});

const view: DashboardView = {
  has_manifest: true,
  plans: { binding: "plans", relative: "path/plans.md", date: null, state: "valid", rows: [
    { key: "p1", row: 0, label: "", title: "Base form", status: "valid", current: false },
  ] },
  current_plan: field("current-plan", "status/plan.md", "First prototype"),
  sections: { binding: "sections", relative: "status/sections.md", date: "2026-10-08", state: "valid", rows: [
    { key: "s1", row: 0, label: "1", title: "Frame", status: "✓ done", current: false },
    { key: "s5", row: 1, label: "5", title: "Interior", status: "● current", current: true },
  ] },
  current_section: field("current-section", "status/sections.md", "Interior (section 5)"),
  tasks: { binding: "tasks", relative: "tasks.md", date: "2026-10-08", state: "valid", rows: [
    { key: "t1", row: 0, label: "1", title: "Water system design", status: "● current", current: true },
    { key: "t2", row: 1, label: "2", title: "Interior layout", status: "○ next", current: false },
  ] },
  tasks_section: "s5",
  current_task: field("current-task", "tasks.md", "Water system design"),
  current_point: field("current-point", "status/point.md", null),
  related: [
    { relative: "tasks.md", role: "binding", source: "tasks", is_folder: false },
    { relative: "docs/interior", role: "reference", source: "tasks", is_folder: true },
  ],
  diagnostics: [],
};

const cockpit: CockpitView = {
  has_manifest: true,
  slots: [
    { id: "current-plan", kind: "field", relative: "status/plan.md", present: true, entries: 1, date: "2026-10-04", freshness: "fresh", anomalies: [] },
  ],
  anomalies: [],
};

describe("dashboard helpers", () => {
  it("finds the one current row and keeps a still-existing selection", () => {
    expect(currentRow(view.sections)?.key).toBe("s5");
    expect(selectedRow(view.sections, null)?.key).toBe("s5");
    expect(selectedRow(view.sections, "s1")?.key).toBe("s1");
    expect(selectedRow(view.sections, "gone")?.key).toBe("s5");
  });

  it("shows tasks only for the section they belong to", () => {
    expect(tasksForSection(view, "s5")).toEqual({ kind: "tasks", rows: view.tasks.rows });
    expect(tasksForSection(view, "s1")).toEqual({ kind: "not-current" });
    expect(tasksForSection({ ...view, tasks_section: null }, "s5")).toEqual({ kind: "unknown-scope" });
    expect(tasksForSection({ ...view, tasks: { ...view.tasks, state: "missing-binding" } }, "s5")).toEqual({ kind: "unbound" });
  });

  it("splits diagnostic detail and refuses to open folders", () => {
    expect(dashboardDiagnostic("unmatched-current:sections")).toEqual({ key: "dashboard-diagnostic-unmatched-current", detail: "sections" });
    expect(openable("docs/interior", true)).toBe(false);
    expect(openable("tasks.md", false)).toBe(true);
  });
});

describe("dashboard panel", () => {
  const render = (locale: "en" | "fa") =>
    renderToStaticMarkup(
      <DashboardPanel
        locale={locale}
        projectName="Synthetic"
        view={view}
        cockpit={cockpit}
        onOpenFile={() => undefined}
        onTool={() => undefined}
        onRefresh={() => undefined}
      />
    );

  it("renders the plan, marks the current section and lists its tasks", () => {
    const html = render("en");
    expect(html).toContain("First prototype");
    expect(html).toContain('aria-current="step"');
    expect(html).toContain("Water system design");
    expect(html).toContain("Interior layout");
    expect(html).toContain("docs/interior");
    expect(html).toContain("</bdi> fresh");
  });

  it("uses approved Persian labels", () => {
    const html = render("fa");
    expect(html).toContain("داشبورد پروژه");
    expect(html).toContain("بخش‌های طرح");
    expect(html).toContain("کار جاری:");
    expect(html).toContain("بورد کارها");
    expect(html).not.toMatch(/>\s*dashboard-/);
  });
});
