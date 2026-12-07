import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import enSource from "../../../locales/en/main.ftl?raw";
import faSource from "../../../locales/fa/main.ftl?raw";
import {
  applyDocumentLocale,
  translateParts,
  type DocumentRoot,
} from "./i18n";
import { BidiText } from "./bidi";

const idsOf = (source: string): string[] =>
  [...source.matchAll(/^([a-zA-Z][\w-]*)\s*=/gm)].map((match) => match[1]);

function valuesOf(source: string): Map<string, string> {
  const values = new Map<string, string>();
  for (const match of source.matchAll(/^([a-zA-Z][\w-]*)\s*=\s*(.*)$/gm)) {
    values.set(match[1], match[2]);
  }
  return values;
}

describe("document root language and direction", () => {
  it("switches lang and dir on the document root, not only the app container", () => {
    const root: DocumentRoot = { lang: "fa", dir: "rtl" };

    applyDocumentLocale("en", root);
    expect(root).toEqual({ lang: "en", dir: "ltr" });

    applyDocumentLocale("fa", root);
    expect(root).toEqual({ lang: "fa", dir: "rtl" });
  });
});

describe("mixed-direction values stay isolated", () => {
  it("keeps the Persian full stop outside an LTR file path", () => {
    const html = renderToStaticMarkup(
      <p>
        <BidiText
          locale="fa"
          id="error-manifest-not-found"
          args={{ file: "notes/tasks.md" }}
          dirs={{ file: "ltr" }}
        />
      </p>
    );
    expect(html).toContain('dir="ltr"');
    expect(html).toContain(">notes/tasks.md</bdi>");
    // The sentence ends with the Persian full stop, outside the isolated path.
    expect(html).toMatch(/<\/bdi>[^<]*\.<\/p>$/);
    expect(html).not.toMatch(/tasks\.md\.[^<]*<\/bdi>/);
  });

  it("isolates both the file name and the Persian status in an approval confirmation", () => {
    const html = renderToStaticMarkup(
      <p role="status" className="approval-confirmation">
        <BidiText
          locale="fa"
          id="approve-confirmation"
          args={{ file: "control/tasks.md", value: "انجام‌شده" }}
          dirs={{ file: "ltr" }}
        />
      </p>
    );
    expect(html).toContain('<bdi dir="ltr" class="bidi-value bidi-code"');
    expect(html).toContain(">control/tasks.md</bdi>");
    expect(html).toContain('<bdi dir="auto" class="bidi-value"');
    expect(html).toContain(">انجام‌شده</bdi>");
    expect(html).toContain("تأیید شد:");
    expect(html).toContain("«");
    expect(html).toContain("»");
  });

  it("renders a Latin identifier, Persian text and a number as separate elements", () => {
    const parts = translateParts("fa", "approve-confirmation", {
      file: "sprint-42.md",
      value: "۳",
    });
    expect(parts.length).toBeGreaterThanOrEqual(5);
    expect(parts.map((part) => part.kind)).toEqual([
      "text",
      "argument",
      "text",
      "argument",
      "text",
    ]);
    for (const part of parts) {
      if (part.kind !== "text") continue;
      expect(part.text).not.toContain("sprint-42.md");
      expect(part.text).not.toContain("۳ ");
    }

    const html = renderToStaticMarkup(
      <p>
        <BidiText
          locale="fa"
          id="approve-confirmation"
          args={{ file: "sprint-42.md", value: "۳" }}
          dirs={{ file: "ltr" }}
        />
      </p>
    );
    expect((html.match(/<bdi /g) ?? []).length).toBe(2);
    expect(html).toContain(">sprint-42.md</bdi>");
    expect(html).toContain(">۳</bdi>");
  });

  it("isolates counted values so Persian counters keep their punctuation", () => {
    const html = renderToStaticMarkup(
      <p>
        <BidiText locale="fa" id="board-card-count" args={{ count: "۱۲" }} />
      </p>
    );
    expect(html).toContain('<bdi dir="auto"');
    expect(html).toContain(">۱۲</bdi>");
  });
});

describe("Persian catalogue wording", () => {
  const faValues = valuesOf(faSource);
  const joined = [...faValues.values()].join("\n");

  it("does not contain the known mistranslations", () => {
    for (const phrase of [
      "ستون وضعیت مهم است",
      "سرستون مهم است",
      "جدول کاندید",
      "لاگ حسابرسی",
      "جادوگر مانیفست",
      "کابین استراتژیک",
      "منسوخ",
      "پروفایل",
      "فضای کاری",
      "درخواست تغییر",
      "ابتداکاری",
      "وضعیت جدیدی بگیرید",
    ]) {
      expect(joined, phrase).not.toContain(phrase);
    }
  });

  it("does not contain broken zero-width non-joiner forms", () => {
    for (const broken of [
      "پروژههای",
      "تصمیمها",
      "فایلهای",
      "جدولهای",
      "پوشههای",
      "نمیشود",
      "پیشنمایش",
      "بخشهای",
      "بهصورت",
      "انتخابشده",
      "انجامشده",
      "ایندکسشده",
      "ستونهای",
    ]) {
      expect(joined, broken).not.toContain(broken);
    }
  });

  it("uses Persian punctuation in translated sentences", () => {
    expect(joined).not.toMatch(/[,;?]/);
    for (const value of faValues.values()) {
      expect(value).not.toMatch(/\.\.\./);
    }
    expect(faValues.get("board-state-ambiguous-status-mapping")).toContain(
      "چند ستون می‌توانند ستون وضعیت باشند؛ یکی را انتخاب کنید."
    );
    expect(faValues.get("review-audit")).toBe("تاریخچهٔ تغییرات");
    expect(faValues.get("wizard-title")).toBe("راهنمای تنظیم پروژه");
  });

  it("does not embed direction marks inside translation strings", () => {
    for (const mark of ["\u200e", "\u200f", "\u202a", "\u202b", "\u202c", "\u2066", "\u2067", "\u2069"]) {
      expect(joined).not.toContain(mark);
    }
  });
});

describe("catalogue parity", () => {
  it("gives every English key exactly one Persian counterpart", () => {
    const en = idsOf(enSource);
    const fa = idsOf(faSource);
    expect(new Set(en).size).toBe(en.length);
    expect(new Set(fa).size).toBe(fa.length);
    expect(fa.length).toBe(en.length);
    expect(new Set(fa)).toEqual(new Set(en));
  });

  it("keeps every Persian value non-empty", () => {
    for (const [id, value] of valuesOf(faSource)) {
      expect(value.trim(), id).not.toBe("");
    }
    expect(valuesOf(faSource).size).toBe(idsOf(faSource).length);
  });
});
