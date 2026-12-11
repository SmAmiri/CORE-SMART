import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(() => new Promise(() => undefined)) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));

import { IdeationSpace } from "./IdeationSpace";
import { opensOnIdeation } from "./App";
import type { HubView } from "./generated/HubView";

function render(locale: "fa" | "en") {
  return renderToStaticMarkup(
    <IdeationSpace locale={locale} root="/tmp/x" ideation={null} ideationBusy={false} onCreateFolders={() => undefined} />
  );
}

describe("IdeationSpace", () => {
  it("explains the space and shows every suggestion without requiring any", () => {
    const html = render("fa");
    expect(html).toContain("فضای ایده‌پردازی");
    expect(html).toContain("هیچ ترتیب یا بخش اجباری‌ای وجود ندارد");
    for (const title of ["ایدهٔ اصلی پروژه", "چشم‌انداز و هدف", "قلمرو و محدوده", "ایدهٔ تازه", "پرسش یا ابهام", "دسته‌بندی ایده‌ها", "ارتباط میان ایده‌ها", "تصویر یا الهام", "کمک هوش مصنوعی"]) {
      expect(html).toContain(title);
    }
    expect(html).not.toContain("<form");
    expect(html).toContain('dir="rtl"');
  });

  it("has English text too", () => {
    const html = render("en");
    expect(html).toContain("Ideation space");
    expect(html).toContain("Suggestions");
  });
});

describe("opensOnIdeation", () => {
  const view = (has_manifest: boolean) => ({ has_manifest }) as unknown as HubView;
  it("opens created projects and folders without a manifest on the ideation space", () => {
    expect(opensOnIdeation(view(false))).toBe(true);
    expect(opensOnIdeation(view(true), { origin: "created" } as never)).toBe(true);
    expect(opensOnIdeation(view(true), { origin: "existing" } as never)).toBe(false);
  });
});
