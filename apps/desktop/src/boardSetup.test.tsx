import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { BoardSetupView } from "./BoardSetup";
import { candidateSetupKey } from "./boardSetup";
import type { OnboardReport } from "./generated/OnboardReport";
import type { TableCandidate } from "./generated/TableCandidate";

const report: OnboardReport = {
  has_manifest: false,
  candidates: [
    {
      relative: "tasks.md",
      ordinal: 0,
      line: 1,
      headers: ["Task", "Status"],
      rows: 2,
      bound: false,
      status_hint: "Status",
      usable: true,
      reasons: ["status-exact", "unbound"],
      hint_status: "Status",
      hint_title: "Task",
      hint_id: null,
    },
    {
      relative: "notes.md",
      ordinal: 1,
      line: 9,
      headers: ["کار", "وضعیت"],
      rows: 1,
      bound: false,
      status_hint: null,
      usable: true,
      reasons: ["status-absent", "unbound"],
      hint_status: null,
      hint_title: "کار",
      hint_id: null,
    },
  ],
  diagnostics: [],
  scanned_files: 2,
  truncated: false,
};

const selected: TableCandidate = report.candidates[0];

function render(overrides: Partial<Parameters<typeof BoardSetupView>[0]> = {}): string {
  return renderToStaticMarkup(
    <BoardSetupView
      locale="en"
      report={report}
      selected={null}
      titleHeader=""
      statusHeader=""
      idHeader=""
      previewTotal={0}
      saved={null}
      error={false}
      {...overrides}
    />
  );
}

describe("board setup view", () => {
  it("renders every discovered candidate with table number and headers", () => {
    const html = render();
    expect(html).toContain("tasks.md");
    expect(html).toContain("notes.md");
    expect(html).toContain("Table 1");
    expect(html).toContain("Table 2");
    expect(html).toContain("Task | Status");
  });

  it("uses Persian digits and labels in the fa locale", () => {
    const html = render({ locale: "fa" });
    expect(html).toContain("جدول کاندید");
    expect(html).toContain("۲");
    expect(html).toContain("جدول ۱");
    expect(html).toContain('dir="rtl"');
    expect(html).not.toContain("2 candidate tables");
  });

  it("shows no mapping controls before a human selects a table", () => {
    const html = render();
    expect(html).not.toContain("<select");
  });

  it("shows the mapping selects and disabled confirm for a selection", () => {
    const html = render({ selected, titleHeader: "Task", statusHeader: "Status" });
    expect(html).toContain("<select");
    expect(html).not.toMatch(/<button type="button" disabled="">/);
    const incomplete = render({ selected, titleHeader: "Task", statusHeader: "" });
    expect(incomplete).toMatch(/<button type="button" disabled="">/);
  });

  it("renders a validation error and a saved confirmation", () => {
    const error = render({ error: true });
    expect(error).toContain('role="alert"');
    expect(error).toContain("Could not save the board profile.");
    const saved = render({
      saved: {
        hash: "a".repeat(64),
        binding: "board",
        relative: "tasks.md",
        ordinal: 0,
        state: "active",
      },
    });
    expect(saved).toContain("Board profile saved");
  });

  it("keeps all controls native buttons and selects for keyboard reach", () => {
    const html = render({ selected, titleHeader: "Task", statusHeader: "Status" });
    expect(html).toContain("<button type=\"button\"");
    expect((html.match(/<select/g) ?? []).length).toBe(3);
    expect(html).not.toContain('tabindex="-1"');
  });

  it("keys candidates by relative file and ordinal", () => {
    expect(candidateSetupKey("tasks.md", 0)).toBe("tasks.md:0");
    expect(candidateSetupKey("tasks.md", 1)).not.toBe(candidateSetupKey("tasks.md", 0));
  });

  it("shows advisory hints as labels in both locales", () => {
    const english = render();
    expect(english).toContain("status: Status");
    expect(english).toContain("title: Task");
    const persian = render({ locale: "fa" });
    expect(persian).toContain("وضعیت: Status");
    expect(persian).toContain("عنوان: کار");
  });

  it("renders the empty discovery message", () => {
    const html = render({ report: { ...report, candidates: [] } });
    expect(html).toContain("No candidate tables found");
  });
});
