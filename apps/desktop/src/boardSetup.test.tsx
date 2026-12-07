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
  frontmatter: [
    { key: "status", files: 3, hinted: true },
    { key: "owner", files: 1, hinted: false },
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
      selectedFrontmatter={null}
      titleHeader=""
      statusHeader=""
      idHeader=""
      glob="**/*.md"
      titleKey=""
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
    expect(html).toContain("Table");
    expect(html).toContain(">1</bdi>");
    expect(html).toContain(">2</bdi>");
    expect(html).toContain("Task | Status");
  });

  it("uses Persian digits and labels in the fa locale", () => {
    const html = render({ locale: "fa" });
    expect(html).toContain("جدول پیشنهادی");
    expect(html).toContain("۲");
    expect(html).toContain("جدول");
    expect(html).toContain(">۱<");
    expect(html).toContain('dir="rtl"');
    expect(html).not.toContain("2 candidate tables");
  });

  it("renders front-matter candidates next to tables and their mapping controls", () => {
    const html = render();
    expect(html).toContain("front-matter keys");
    expect(html).toContain("files");
    const selectedHtml = render({ selectedFrontmatter: report.frontmatter[0] });
    expect(selectedHtml).toContain("Status key");
    expect(selectedHtml).toContain("File glob");
    expect(selectedHtml).toContain("Title key (optional)");
    expect(selectedHtml).toContain("matching files");
  });

  it("shows no mapping controls before a human selects a table", () => {
    const html = render();
    expect(html).not.toContain("<select");
  });

  it("shows short helper text on every setup step", () => {
    const table = render({ selected, titleHeader: "Task", statusHeader: "Status" });
    expect(table).toContain("Pick the table that holds your tasks");
    expect(table).toContain("Choose the column that names each task.");
    expect(table).toContain("Choose the column that holds the current status.");
    expect(table).toContain("Optional: choose a column with a stable identifier.");
    expect(table).toContain("This is how many cards the board will show.");
    const frontmatter = render({ selectedFrontmatter: report.frontmatter[0] });
    expect(frontmatter).toContain("Pick the front-matter key that holds the status.");
    expect(frontmatter).toContain("Use a file pattern such as");
    expect(frontmatter).toContain(">notes/*.md</bdi>");
    expect(frontmatter).toContain("Optional: pick a key used as the card title.");
    const persian = render({
      selected,
      titleHeader: "Task",
      statusHeader: "Status",
      locale: "fa",
    });
    expect(persian).toContain("جدولی را انتخاب کنید که کارهای شما در آن است.");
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
        key: null,
        files: 0,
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
    expect(english).toContain("status: ");
    expect(english).toContain(">Status</bdi>");
    expect(english).toContain("title: ");
    expect(english).toContain(">Task</bdi>");
    const persian = render({ locale: "fa" });
    expect(persian).toContain("وضعیت: ");
    expect(persian).toContain(">Status</bdi>");
    expect(persian).toContain("عنوان: ");
    expect(persian).toContain(">کار</bdi>");
  });

  it("renders the empty discovery message", () => {
    const html = render({ report: { ...report, candidates: [], frontmatter: [] } });
    expect(html).toContain("No candidate tables found");
  });
});
