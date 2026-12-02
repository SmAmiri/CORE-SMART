import { describe, expect, it } from "vitest";
import enSource from "../../../locales/en/main.ftl?raw";
import faSource from "../../../locales/fa/main.ftl?raw";
import { DEFAULT_LOCALE, RTL_LOCALE, textDirection, translate } from "./i18n";

const idsOf = (source: string): string[] =>
  [...source.matchAll(/^([a-zA-Z][\w-]*)\s*=/gm)].map((match) => match[1]);

describe("Fluent catalogues", () => {
  it("defines the same ids in en and fa", () => {
    expect(new Set(idsOf(enSource))).toEqual(new Set(idsOf(faSource)));
  });

  it("starts in RTL and can toggle to LTR", () => {
    expect(DEFAULT_LOCALE).toBe(RTL_LOCALE);
    expect(textDirection(DEFAULT_LOCALE)).toBe("rtl");
    expect(textDirection("en")).toBe("ltr");
  });

  it("translates through the shared ids", () => {
    expect(translate("en", "app-name")).toBe("CORE-SMART");
    expect(translate("fa", "action-switch-locale")).toBe("English");
    expect(translate("en", "action-switch-locale")).toBe("فارسی");
  });

  it("falls back to the id for an unknown key", () => {
    expect(translate("en", "not-a-key")).toBe("not-a-key");
  });
});
