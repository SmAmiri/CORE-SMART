import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { FirstUse } from "./FirstUse";
import { BidiText } from "./bidi";

describe("first-use experience", () => {
  it("explains what to do when no folder is open and offers an obvious Open folder action", () => {
    const en = renderToStaticMarkup(
      <FirstUse locale="en" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(en).toContain("Open folder");
    expect(en).toContain("Choose the folder that contains your Markdown files");
    expect(en).toContain("Nothing in the folder is changed just by opening it.");
    expect(en).toContain('dir="ltr"');

    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(fa).toContain("باز کردن پوشه");
    expect(fa).toContain("پوشه‌ای را انتخاب کنید که فایل‌های مارکداون شما در آن است");
    expect(fa).toContain("با باز کردن پوشه، هیچ تغییری در آن ایجاد نمی‌شود.");
    expect(fa).toContain('dir="rtl"');
  });

  it("shows a visible language switch with Persian and English options", () => {
    const en = renderToStaticMarkup(
      <FirstUse locale="en" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(en).toContain("فارسی");
    expect(en).toContain("English");
    expect(en).toContain("Language");
    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(fa).toContain("زبان");
  });

  it("uses readable wording in the review queue and status form", () => {
    const en = renderToStaticMarkup(
      <FirstUse locale="en" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(en).not.toContain("Binding");
    expect(en).not.toContain("ordinal");
    expect(en).not.toContain("fingerprint");
  });

  it("confirms an approved change with the file name and new value in both locales", () => {
    const en = renderToStaticMarkup(
      <p role="status">
        <BidiText locale="en" id="approve-confirmation" args={{ file: "tasks.md", value: "done" }} dirs={{ file: "ltr" }} />
      </p>
    );
    expect(en).toContain("Approved:");
    expect(en).toContain('dir="ltr"');
    expect(en).toContain("tasks.md");
    expect(en).toContain("done");
    const fa = renderToStaticMarkup(
      <p role="status">
        <BidiText locale="fa" id="approve-confirmation" args={{ file: "tasks.md", value: "done" }} dirs={{ file: "ltr" }} />
      </p>
    );
    expect(fa).toContain("تأیید شد:");
    expect(fa).toContain('dir="ltr"');
    expect(fa).toContain("tasks.md");
    expect(fa).toContain("done");
  });
});

describe("projects screen", () => {
  const listed = [
    { hash: "a".repeat(64), name: "پروژه نمونه", opened_at: 1765267200000n, remembered: true },
    { hash: "b".repeat(64), name: "Second Synthetic", opened_at: 1765180800000n, remembered: false },
  ];

  it("offers opening or adding an existing project and lists known projects", () => {
    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={listed} onOpen={vi.fn()} onReopen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(fa).toContain("پروژه‌ها");
    expect(fa).toContain("باز کردن یا افزودن پروژهٔ موجود");
    expect(fa).toContain("پروژه‌های شما");
    expect(fa).toContain("پروژه نمونه");
    expect(fa).toContain("Second Synthetic");
    expect(fa).toContain("مسیر پوشه‌ها ذخیره نمی‌شود");
    // Open per project, forget only for the remembered one, the folder picker,
    // the location picker and the create button.
    expect(fa.match(/باز کردن پروژه نمونه|باز کردن <bdi[^>]*>پروژه نمونه/g)?.length).toBe(1);
    expect(fa.match(/فراموش کردن مسیر/g)?.length).toBe(1);
    expect(fa).toContain("مسیر ذخیره شده");
    expect(fa.match(/<button/g)?.length).toBe(listed.length + 1 + 1 + 2);
  });

  it("says plainly when the list is empty", () => {
    const en = renderToStaticMarkup(
      <FirstUse locale="en" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} />
    );
    expect(en).toContain("No projects in the list yet.");
    expect(en).not.toContain("Folder paths are not stored");
  });

  it("reports a folder that is not the chosen project without opening it", () => {
    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={listed} onOpen={vi.fn()} onLocale={vi.fn()} problem={{ kind: "mismatch", item: listed[0] }} />
    );
    expect(fa).toContain('role="alert"');
    expect(fa).toContain("پروژه نمونه");
    expect(fa).toContain("چیزی باز نشد");
  });

  it("reports a moved or deleted folder and offers choosing it again", () => {
    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={listed} onOpen={vi.fn()} onLocale={vi.fn()} problem={{ kind: "missing", item: listed[0] }} />
    );
    expect(fa).toContain("پیدا نشد؛ شاید جابه‌جا یا حذف شده باشد");
    expect(fa).toContain("انتخاب دوبارهٔ پوشه");
  });

  it("offers a new project with name, location and an explicit remember choice", () => {
    const fa = renderToStaticMarkup(
      <FirstUse locale="fa" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} parent="/synthetic/parent" />
    );
    expect(fa).toContain("پروژهٔ جدید");
    expect(fa).toContain("نام پروژه");
    expect(fa).toContain("انتخاب محل");
    expect(fa).toContain("/synthetic/parent");
    expect(fa).toContain("مسیر این پروژه ذخیره شود");
    // The remember box starts unticked: a path is stored only on explicit choice.
    expect(fa).not.toContain("checked");
    // No name yet, so the create button is disabled.
    expect(fa).toMatch(/<button type="submit" disabled="">ساخت پروژه<\/button>/);
  });

  it("shows each project error as a sentence in both locales", () => {
    for (const code of ["exists", "bad-name", "parent-missing", "profile-failed", "already-listed", "failed"] as const) {
      const en = renderToStaticMarkup(<FirstUse locale="en" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} error={code} />);
      const fa = renderToStaticMarkup(<FirstUse locale="fa" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} error={code} />);
      expect(en).not.toContain(`project-error-${code}`);
      expect(fa).not.toContain(`project-error-${code}`);
    }
    const fa = renderToStaticMarkup(<FirstUse locale="fa" recent={[]} onOpen={vi.fn()} onLocale={vi.fn()} error="exists" />);
    expect(fa).toContain("چیزی تغییر نکرد");
  });
});

describe("empty board guidance", () => {
  it("tells a first-time user what to do when no board exists", async () => {
    const { BoardPanel } = await import("./BoardPanel");
    const view = {
      has_manifest: true,
      binding: "",
      kind: "",
      state: "missing-binding",
      columns: [],
      diagnostics: [],
      total: 0,
    };
    const en = renderToStaticMarkup(
      <BoardPanel
        view={view}
        error={null}
        loading={false}
        locale="en"
        onSetupBoard={vi.fn()}
      />
    );
    expect(en).toContain("No board yet");
    expect(en).toContain("Set up a board");
    const fa = renderToStaticMarkup(
      <BoardPanel
        view={view}
        error={null}
        loading={false}
        locale="fa"
        onSetupBoard={vi.fn()}
      />
    );
    expect(fa).toContain("هنوز بورد کارها تنظیم نشده است");
    expect(fa).toContain("تنظیم بورد");
  });
});
