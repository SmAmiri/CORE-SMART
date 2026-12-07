import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { BoardPanel } from "./BoardPanel";
import { cellDiff, CUSTOM_STATUS, formatCount, gitIndicatorMessage, gitIndicatorTone, originKey, statusChoices } from "./status";
import type { BoardView } from "./generated/BoardView";
import { translate } from "./i18n";

const view: BoardView = {
  has_manifest: true,
  binding: "tasks",
  kind: "table",
  state: "valid",
  columns: [
    {
      status: "done",
      name_key: null,
      cards: [
        { id: "tasks:1", title: "Alpha", status: "done", relative: "control/tasks.md", row: 1, row_hash: "a" },
      ],
    },
    {
      status: "open",
      name_key: null,
      cards: [
        { id: "tasks:2", title: "Beta", status: "open", relative: "control/tasks.md", row: 2, row_hash: "b" },
        { id: "tasks:3", title: "Gamma", status: "open", relative: "control/tasks.md", row: 3, row_hash: "c" },
      ],
    },
  ],
  diagnostics: [],
  total: 3,
};

describe("git approval indicator", () => {
  it("renders all four repository states in English and Persian using local digits", async () => {
    const clean = { state: "clean", last_commit_seconds: 7200, commit_on_apply: true };
    const other = { state: "dirty-other", last_commit_seconds: null, commit_on_apply: true };
    const target = { state: "dirty-target", last_commit_seconds: null, commit_on_apply: true };
    const outside = { state: "not-repository", last_commit_seconds: null, commit_on_apply: false };
    expect(gitIndicatorMessage("en", clean)).toContain("2 hours ago");
    expect(gitIndicatorMessage("fa", clean)).toContain("۲ ساعت پیش");
    expect(gitIndicatorMessage("en", other)).toContain("Approve is not blocked");
    expect(gitIndicatorMessage("fa", other)).toContain("تأیید شما مسدود نمی‌شود");
    expect(gitIndicatorMessage("en", target)).toContain("included in the same commit");
    expect(gitIndicatorMessage("fa", target)).toContain("در همان commit");
    expect(gitIndicatorMessage("en", outside)).toContain("cannot be undone automatically");
    expect(gitIndicatorMessage("fa", outside)).toContain("قابل بازگردانی نیست");
    expect([gitIndicatorTone("clean"), gitIndicatorTone("dirty-other"), gitIndicatorTone("dirty-target"), gitIndicatorTone("not-repository")]).toEqual(["success", "warning", "strong-warning", "neutral"]);
  });
});

describe("status change helpers", () => {
  it("offers distinct statuses from the table and a custom option sentinel", () => {
    expect(statusChoices(view)).toEqual(["done", "open"]);
    expect(CUSTOM_STATUS).toBe("__custom__");
  });

  it("renders a single-cell diff in both English and Persian", () => {
    expect(cellDiff("| Alpha | open |", "| Alpha | done |")).toEqual([
      { kind: "removed", text: "| Alpha | open |" },
      { kind: "added", text: "| Alpha | done |" },
    ]);
    const persian = cellDiff("| آلفا | پیشرو |", "| آلفا | تکمیلشده |");
    expect(persian.some((line) => line.kind === "removed")).toBe(true);
    expect(persian.some((line) => line.kind === "added")).toBe(true);
  });

  it("offers symbol-and-bold status values exactly as written", () => {
    const marked: BoardView = {
      ...view,
      columns: [
        {
          status: "● **جاری**",
          name_key: null,
          cards: [
            {
              id: "tasks:1",
              title: "آلفا",
              status: "● **جاری**",
              relative: "control/tasks.md",
              row: 1,
              row_hash: "a",
            },
          ],
        },
        {
          status: "○ پیشرو",
          name_key: null,
          cards: [
            {
              id: "tasks:2",
              title: "بتا",
              status: "○ پیشرو",
              relative: "control/tasks.md",
              row: 2,
              row_hash: "b",
            },
          ],
        },
      ],
    };
    expect(statusChoices(marked).sort()).toEqual(["○ پیشرو", "● **جاری**"]);
    expect(cellDiff("| آلفا | ● **جاری** |", "| آلفا | ● **تکمیلشده** |")).toEqual([
      { kind: "removed", text: "| آلفا | ● **جاری** |" },
      { kind: "added", text: "| آلفا | ● **تکمیلشده** |" },
    ]);
  });

  it("renders a front-matter value-line diff in both locales", () => {
    expect(cellDiff("status: open", "status: done")).toEqual([
      { kind: "removed", text: "status: open" },
      { kind: "added", text: "status: done" },
    ]);
    const persian = cellDiff("وضعیت: پیشرو", "وضعیت: تکمیل‌شده");
    expect(persian.some((line) => line.kind === "removed")).toBe(true);
    expect(persian.some((line) => line.kind === "added")).toBe(true);
  });

  it("labels a front-matter card with its file name and value", () => {
    const html = renderToStaticMarkup(
      <BoardPanel
        view={{
          ...view,
          kind: "frontmatter",
          columns: [
            {
              status: "open",
              name_key: null,
              cards: [
                {
                  id: "board-frontmatter:notes/a.md",
                  title: "a",
                  status: "open",
                  relative: "notes/a.md",
                  row: 0,
                  row_hash: "a".repeat(64),
                },
              ],
            },
          ],
        }}
        error={null}
        loading={false}
        locale="en"
      />
    );
    expect(html).toContain("notes/a.md");
    expect(html).toContain("open");
  });

  it("uses Persian digits for counts and localises origin", () => {
    expect(formatCount("fa", 12)).toBe("۱۲");
    expect(formatCount("en", 12)).toBe("12");
    expect(originKey("ai")).toBe("origin-ai");
    expect(originKey("human")).toBe("origin-human");
    expect(translate("en", "origin-ai")).toBe("AI");
    expect(translate("fa", "origin-ai")).toBe("هوش مصنوعی");
  });

  it("keeps board cards keyboard reachable when selection is enabled", () => {
    const html = renderToStaticMarkup(
      <BoardPanel
        view={view}
        error={null}
        loading={false}
        locale="fa"
        onSelectCard={vi.fn()}
        selectedId="tasks:1"
      />
    );
    expect(html).toContain('tabindex="0"');
    expect(html).toContain('role="button"');
    expect(html).toContain('aria-pressed="true"');
    expect(html).toContain("board-card selected");
  });

  it("renders stale and ambiguous profile states in both locales", () => {
    const stale = renderToStaticMarkup(
      <BoardPanel view={{ ...view, state: "stale-profile" }} error={null} loading={false} locale="en" />
    );
    expect(stale).toContain("Board profile is stale");
    expect(stale).not.toContain("/home/");
    const ambiguous = renderToStaticMarkup(
      <BoardPanel
        view={{ ...view, state: "ambiguous-profile" }}
        error={null}
        loading={false}
        locale="fa"
      />
    );
    expect(ambiguous).toContain("تنظیمات بورد مبهم است");
  });

  it("shows a shadowed profile as a diagnostic without hiding the board", () => {
    const html = renderToStaticMarkup(
      <BoardPanel
        view={{ ...view, diagnostics: ["saved profile is shadowed by the in-project manifest"] }}
        error={null}
        loading={false}
        locale="en"
      />
    );
    expect(html).toContain("shadowed");
    expect(html).toContain("Alpha");
  });
});
