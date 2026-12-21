import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { ProjectsScreen } from "./ProjectsScreen";
import { ProjectHome } from "./ProjectHome";
import type { Locale } from "./i18n";

/**
 * The start page and the project home share one theme: the same tokens on
 * :root (light default, dark by the OS setting or data-theme="dark", light
 * forced by data-theme="light"), and neither page paints a fixed-colour box
 * of its own. The old start page kept its tokens on .startpage and put a
 * rounded paper-coloured box (border-radius: 14px) on the white window,
 * which showed as a dark box in the dark scheme only.
 */

const css = readFileSync(new URL("./styles.css", import.meta.url).pathname, "utf8");

/** The rule for `selector`, or "" when the stylesheet has none. */
function ruleFor(selector: string): string {
  const start = css.indexOf(selector);
  if (start < 0) return "";
  const open = css.indexOf("{", start);
  const close = css.indexOf("}", open);
  return close < 0 ? "" : css.slice(open + 1, close);
}

describe("shared theme tokens", () => {
  it("defines the light set once on :root with the home's current values", () => {
    const root = ruleFor(":root {");
    // paper/card/ivy are the home's (ADR-0034) values as measured; ink/mute
    // are its current colours. bud/on-ivy/err(err-bg) come from the mockup.
    expect(root).toContain("--paper: #f6f8f5;");
    expect(root).toContain("--card: #ffffff;");
    expect(root).toContain("--ink: #1f2a24;");
    expect(root).toContain("--mute: #4d5c52;");
    expect(root).toContain("--ivy: #2f6b4f;");
    expect(root).toContain("--bud: #a9cc58;");
    expect(root).toContain("--on-ivy: #f6faef;");
    expect(root).toContain("--err: #a63d2f;");
    expect(root).toContain("--err-bg: #f7e6e2;");
  });

  it("gives the dark values to the OS setting and to data-theme=dark, and light wins when forced", () => {
    const media = css.slice(
      css.indexOf("@media (prefers-color-scheme: dark)"),
      css.indexOf(":root[data-theme=\"dark\"]")
    );
    expect(media).toContain(':root:not([data-theme="light"])');
    for (const value of [
      "--paper: #121a15;",
      "--card: #1a251e;",
      "--ink: #e6eee3;",
      "--mute: #93a496;",
      "--line: #2c3b31;",
      "--ivy: #7fb68a;",
      "--bud: #a9cc58;",
      "--on-ivy: #10190f;",
      "--err: #f0a597;",
      "--err-bg: #3a1f1b;",
    ]) {
      expect(media).toContain(value);
    }
    const dark = ruleFor(':root[data-theme="dark"] {');
    expect(dark).toContain("--paper: #121a15;");
    expect(dark).toContain("--ivy: #7fb68a;");
    const light = ruleFor(':root[data-theme="light"] {');
    expect(light).toContain("--paper: #f6f8f5;");
    expect(light).toContain("--ivy: #2f6b4f;");
  });

  it("paints the native select from the tokens, not the engine's white face", () => {
    // A native <select> keeps the engine's own white face while its text comes
    // from `color: inherit` (--ink, light in the dark theme), so the language
    // switch showed white on white in dark mode. The closed control is painted
    // from the shared tokens on both themed pages, with its own arrow, so the
    // engine has no face of its own to paint.
    const rule = ruleFor(".startpage select");
    expect(rule).toContain("appearance: none;");
    expect(rule).toContain("background-color: var(--card);");
    expect(rule).toContain("background-image: var(--select-arrow);");
    expect(rule).toContain("color: var(--ink);");
    expect(rule).toContain("border: 1px solid var(--line);");

    // The arrow points on the inline-end side: right in LTR, left in RTL.
    expect(ruleFor('[dir="rtl"] .startpage select')).toContain(
      "background-position: left"
    );

    const selectorList = css.slice(
      css.indexOf(".startpage select"),
      css.indexOf("{", css.indexOf(".startpage select"))
    );
    // The start page's header sits outside .startpage, and the home keeps its
    // own language switch in the tools panel.
    expect(selectorList).toContain(".startpage-top select");
    expect(selectorList).toContain(".home-page select");
  });

  it("draws the select arrow in the theme's ink", () => {
    // The arrow is part of the face, so it is a token too: dark ink on the
    // light card and light ink on the dark card, never a fixed grey.
    expect(ruleFor(":root {")).toContain("--select-arrow:");
    const media = css.slice(
      css.indexOf("@media (prefers-color-scheme: dark)"),
      css.indexOf(':root[data-theme="dark"]')
    );
    expect(media).toContain("--select-arrow:");
    expect(ruleFor(':root[data-theme="dark"] {')).toContain("--select-arrow:");
    expect(ruleFor(':root[data-theme="light"] {')).toContain("--select-arrow:");

    const inkOf = (block: string) =>
      block.slice(block.indexOf("--select-arrow:"), block.indexOf(");", block.indexOf("--select-arrow:")));
    expect(inkOf(ruleFor(":root {"))).toContain("%231f2a24");
    expect(inkOf(ruleFor(':root[data-theme="dark"] {'))).toContain("%23e6eee3");
    expect(inkOf(ruleFor(':root[data-theme="light"] {'))).toContain("%231f2a24");
  });

  it("keeps the home's title and summary fields on the tokens while editing", () => {
    // The same white-face problem hits the two fields of the overview: they
    // set a border but no face, so dark mode wrote --ink (light) on white.
    const field = ruleFor(".home-overview input,");
    expect(field).toContain("background: var(--card);");
    expect(field).toContain("color: var(--ink);");
  });

  it("tells the engine the mode of the two themed pages and nowhere else", () => {
    // color-scheme makes the dropdown list and the scrollbars follow the same
    // mode as the tokens. It is scoped to the pages that paint from the
    // tokens: the screens that are still white must keep light controls.
    expect(ruleFor("body:has(.startpage),")).toContain("color-scheme: light;");
    expect(
      ruleFor(':root:not([data-theme="light"]) body:has(.startpage),')
    ).toContain("color-scheme: dark;");
    expect(
      ruleFor(':root[data-theme="dark"] body:has(.startpage),')
    ).toContain("color-scheme: dark;");
    expect(ruleFor(":root[data-theme=\"light\"] body:has(.startpage),")).toBe("");
    expect(css).not.toMatch(/^:root \{\s*color-scheme/m);
  });

  it("keeps the tokens on :root only: no page redefines them", () => {
    expect(ruleFor(".startpage {")).not.toContain("--paper:");
    expect(ruleFor(".home-page {")).not.toContain("--paper:");
    expect(ruleFor(".home-page {")).not.toContain("--home-bg");
    expect(css).not.toContain("--home-green");
    expect(css).not.toContain("--home-ink");
  });
});

describe("the two themed pages", () => {
  it("renders both roots from the shared class hook", () => {
    const start = renderToStaticMarkup(
      <ProjectsScreen
        locale={"en" as Locale}
        projects={[]}
        busy={false}
        rowError={null}
        error={null}
        notice={null}
        onAddExisting={vi.fn()}
        onOpen={vi.fn()}
        onReselect={vi.fn()}
        onForget={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onPickLocation={vi.fn(async () => null)}
        onStart={vi.fn()}
      />
    );
    expect(start).toContain('class="startpage"');
    const home = renderToStaticMarkup(
      <ProjectHome
        locale={"fa" as Locale}
        projectName="نمونه"
        outline={null}
        target={{ kind: "project" }}
        editing={false}
        draftTitle=""
        draftSummary=""
        busy={false}
        error={null}
        ideation={null}
        ideationBusy={false}
        onCreateIdeation={vi.fn()}
        onOpenWorkshop={vi.fn()}
        onEdit={vi.fn()}
        onDraftTitle={vi.fn()}
        onDraftSummary={vi.fn()}
        onSave={vi.fn()}
        onCancel={vi.fn()}
        onOpenPlan={vi.fn()}
        onBack={vi.fn()}
        onAddPlan={vi.fn()}
        onChangeProject={vi.fn()}
        onLocaleChange={vi.fn()}
        theme="light"
        onThemeChange={vi.fn()}
        toolsOpen={false}
        onTools={vi.fn()}
        tools={null}
      />
    );
    expect(home).toContain('class="home-page"');
  });

  it("leaves no fixed-colour box on the start page", () => {
    const startpage = ruleFor(".startpage {");
    expect(startpage).toContain("background: var(--paper);");
    expect(startpage).toContain("min-height: 100vh;");
    // The old rounded box is gone: no radius on the page itself, and no
    // fixed colour anywhere in the startpage rules.
    expect(startpage).not.toContain("border-radius");
    expect(startpage).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    const header = ruleFor(".startpage-top {");
    expect(header).toContain("background: var(--paper);");
    expect(css).toMatch(/body:has\(\.startpage\),\s*body:has\(\.home-page\) \{\s*background: var\(--paper\);/);
  });

  it("paints the home from the same paper and card", () => {
    const home = ruleFor(".home-page {");
    expect(home).toContain("background: var(--paper);");
    expect(home).toContain("color: var(--ink);");
    expect(home).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
  });
});
