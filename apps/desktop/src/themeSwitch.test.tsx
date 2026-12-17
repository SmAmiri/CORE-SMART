import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { ThemeSwitch } from "./ThemeSwitch";

describe("theme switch", () => {
  it("offers the two modes and marks the active one", () => {
    const light = renderToStaticMarkup(
      <ThemeSwitch locale="fa" theme="light" onChange={vi.fn()} />
    );
    expect(light).toContain('role="group"');
    expect(light).toContain('aria-label="تم"');
    expect(light).toContain("روشن");
    expect(light).toContain("تیره");
    expect(light).toMatch(/aria-pressed="true">روشن/);
    expect(light).toMatch(/aria-pressed="false">تیره/);

    const dark = renderToStaticMarkup(
      <ThemeSwitch locale="en" theme="dark" onChange={vi.fn()} />
    );
    expect(dark).toContain('aria-label="Theme"');
    expect(dark).toContain("Light");
    expect(dark).toContain("Dark");
    expect(dark).toMatch(/aria-pressed="false">Light/);
    expect(dark).toMatch(/aria-pressed="true">Dark/);
  });
});
