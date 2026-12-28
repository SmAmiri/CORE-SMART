import { readFileSync } from "node:fs";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { ProjectHome, homeCrumbs, homeTarget, type HomeTarget } from "./ProjectHome";
import { canvasScale, SLOTS, slotFor, tendril } from "./homeGraph";
import type { IdeationView } from "./generated/IdeationView";
import type { Outline } from "./generated/Outline";
import type { Locale } from "./i18n";

const outline = (plans: { id: string; title: string; summary: string }[], summary = ""): Outline => ({
  version: 1,
  project_summary: summary,
  plans,
  sections: [],
});

const target: HomeTarget = { kind: "project" };

function render(extra: {
  locale?: Locale;
  outline?: Outline | null;
  target?: HomeTarget;
  editing?: boolean;
  ideation?: IdeationView | null;
  partInfo?: Record<string, { openItems: number; status: "empty" | "working" | "done" }>;
  onOpenPart?: (partId: string, designId?: string) => void;
  onOpenDesignIdeation?: (designId: string) => void;
  toolsOpen?: boolean;
  tools?: ReactNode;
} = {}): string {
  return renderToStaticMarkup(
    <ProjectHome
      locale={extra.locale ?? "fa"}
      projectName="پروژهٔ نمونه"
      outline={extra.outline ?? null}
      target={extra.target ?? target}
      editing={extra.editing ?? false}
      draftTitle=""
      draftSummary=""
      busy={false}
      error={null}
      ideation={extra.ideation ?? null}
      ideationBusy={false}
      onCreateIdeation={vi.fn()}
      onOpenWorkshop={vi.fn()}
      onOpenDesignIdeation={extra.onOpenDesignIdeation}
      onOpenPart={extra.onOpenPart}
      partInfo={extra.partInfo}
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
      toolsOpen={extra.toolsOpen ?? false}
      onTools={vi.fn()}
      tools={extra.tools ?? null}
    />
  );
}

describe("project home graph", () => {
  it("draws the core, the top bar and no old header or cards", () => {
    const html = render();
    expect(html).toContain("home-topbar");
    expect(html).toContain("تغییر پروژه");
    expect(html).toContain("ابزارها");
    expect(html).toContain("نمای کلی");
    expect(html).toContain("ایده‌پردازی");
    expect(html).toContain("ورود به کارگاه ایده");
    expect(html).toContain("home-add");
    expect(html).not.toContain("project-overview");
    expect(html).not.toContain("project-ideation");
    expect(html).not.toContain("پروژهٔ فعال");
  });

  it("offers the ideation entry enabled and wired to open the workshop", () => {
    const html = render();
    expect(html).toMatch(/<button type="button">ورود به کارگاه ایده<\/button>/);
    expect(html).not.toContain("disabled");
    expect(html).not.toContain("به‌زودی");
  });

  it("shows one bud per plan with its name below it", () => {
    const html = render({ outline: outline([{ id: "a", title: "طرح یک", summary: "" }]) });
    expect(html.match(/class="home-bud"/g)?.length).toBe(1);
    expect(html).toContain("طرح یک");
  });

  it("hides every other circle inside one plan and shows only that plan", () => {
    const data = outline([
      { id: "a", title: "طرح یک", summary: "خلاصهٔ یک" },
      { id: "b", title: "طرح دو", summary: "" },
    ]);
    const html = render({ outline: data, target: { kind: "plan", id: "a" } });
    expect(html).not.toContain("home-bud");
    expect(html).toContain("خلاصهٔ یک");
    expect(html).not.toContain("طرح دو");
    // No bud tendril in a plan's view: its bud is hidden, so no path may be
    // left hanging in the air. The tendril svg holds no path at all.
    const tendrils = html.slice(
      html.indexOf("home-tendrils"),
      html.indexOf("</svg>", html.indexOf("home-tendrils"))
    );
    expect(tendrils).not.toContain("<path");
    expect(html).not.toContain(tendril(0));
    // The project view still draws every existing bud's tendril.
    const project = render({ outline: data });
    expect(project).toContain(tendril(0));
    expect(project).toContain(tendril(1));
  });

  it("shows the create-folders button in the project view when a folder is missing", () => {
    const ideation: IdeationView = {
      present: [],
      missing: ["ideas"],
      blocked: [],
      created: [],
    };
    const html = render({ ideation });
    expect(html).toContain("ideation-create");
    expect(html).toContain("ساخت پوشه‌های ایده‌پردازی");
    expect(html).toContain("ideation-help");
  });

  it("hides the create-folders button when no folder is missing or blocked", () => {
    const ideation: IdeationView = {
      present: ["ideas"],
      missing: [],
      blocked: [],
      created: [],
    };
    const html = render({ ideation });
    expect(html).not.toContain("ideation-create");
    expect(html).not.toContain("ساخت پوشه‌های ایده‌پردازی");
  });

  it("wires the create-folders button to onCreateIdeation", () => {
    const source = readFileSync(new URL("./ProjectHome.tsx", import.meta.url).pathname, "utf8");
    const start = source.indexOf("ideation-create");
    expect(start).toBeGreaterThan(-1);
    const block = source.slice(start, start + 400);
    expect(block).toContain("onClick={onCreateIdeation}");
  });

  it("offers the plan's own design ideation entry in a plan's view and hides the +", () => {
    const ideation: IdeationView = {
      present: [],
      missing: ["ideas"],
      blocked: [],
      created: [],
    };
    const html = render({
      outline: outline([{ id: "a", title: "طرح یک", summary: "" }]),
      target: { kind: "plan", id: "a" },
      ideation,
    });
    expect(html).toContain("ایده‌پردازی");
    expect(html).toContain("ورود به ایده‌پردازی طرح");
    expect(html).not.toMatch(/<button type="button">ورود به کارگاه ایده<\/button>/);
    expect(html).not.toContain("به‌زودی");
    // Project-level offers (create folders, blocked names) stay in the
    // project view; the + belongs to the project view too.
    expect(html).not.toContain("ideation-create");
    expect(html).not.toContain("home-add");
  });

  it("renders section pills with shared, exclusive and open-item meta", () => {
    const data: Outline = {
      version: 1,
      project_summary: "",
      plans: [
        { id: "a", title: "طرح یک", summary: "" },
        { id: "b", title: "طرح دو", summary: "" },
      ],
      sections: [
        { id: "p1", name: "بخش مشترک", plan_ids: ["a", "b"] },
        { id: "p2", name: "بخش ویژه", plan_ids: ["a"] },
        { id: "p3", name: "بخش بی‌طرح", plan_ids: [] },
      ],
    };
    const partInfo = {
      p1: { openItems: 2, status: "working" as const },
      p2: { openItems: 0, status: "done" as const },
    };
    const project = render({ outline: data, partInfo });
    expect(project).toContain("home-parts-project");
    expect(project).toContain("home-part shared");
    expect(project).toContain("مشترک بین ۲ طرح");
    expect(project).toContain("۲ مورد باز");
    expect(project).toContain("ویژهٔ طرح یک");
    expect(project).toContain("home-part unused");
    expect(project).toContain("بدون طرح");

    const plan = render({ outline: data, target: { kind: "plan", id: "a" }, partInfo });
    expect(plan).toContain("home-parts-plan");
    expect(plan).toContain("home-part shared");
    expect(plan).toContain("مشترک با طرح دو");
    expect(plan).toContain("اختصاصی این طرح");
    expect(plan).not.toContain("بخش بی‌طرح");
    // A plan's view shows only parts it uses, like the mockup's `mine`.
    const other = render({ outline: data, target: { kind: "plan", id: "b" }, partInfo });
    expect(other).toContain("بخش مشترک");
    expect(other).not.toContain("بخش ویژه");
    expect(other).not.toContain("اختصاصی این طرح");
  });

  it("wires pill clicks to the section page with the viewed plan", () => {
    const source = readFileSync(new URL("./ProjectHome.tsx", import.meta.url).pathname, "utf8");
    expect(source).toContain("onClick={() => onOpenPart?.(part.id, planId)}");
    expect(source).toContain('aria-label={t("home-part-open-page", { name: part.name })}');
  });

  it("draws the mockup's five tendril control points, keyed by slot end", () => {
    // docs/design/main-page-mockup.html line 33, mapped by the slot's end
    // coordinate rather than by index.
    const mockup: Record<string, number[]> = {
      "980,150": [890, 170, 930, 190],
      "980,530": [890, 510, 930, 490],
      "220,340": [300, 320, 270, 360],
      "250,590": [330, 540, 310, 570],
      "250,90": [330, 140, 310, 110],
    };
    expect(SLOTS.length).toBe(5);
    for (let slot = 0; slot < SLOTS.length; slot += 1) {
      const numbers = tendril(slot)
        .replace(/[MC]/g, " ")
        .trim()
        .split(/\s+/)
        .map(Number);
      // start x y, control 1 x y, control 2 x y, end x y
      expect(numbers.slice(2, 6)).toEqual(mockup[`${SLOTS[slot][0]},${SLOTS[slot][1]}`]);
      expect(numbers.slice(6)).toEqual(SLOTS[slot]);
    }
  });

  it("uses the project's own name and never a second copy in the core", () => {
    expect(homeCrumbs("نمونه", null, "…")).toEqual(["نمونه"]);
    expect(homeCrumbs("نمونه", { id: "a", title: "", summary: "" }, "بی‌نام")).toEqual([
      "نمونه",
      "بی‌نام",
    ]);
    expect(render()).toContain(">پروژهٔ نمونه</h1>");
    expect(homeTarget(outline([{ id: "a", title: "x", summary: "" }]), { kind: "plan", id: "gone" })).toBeNull();
  });

  it("fits the 1200 canvas into the window instead of scrolling sideways", () => {
    expect(canvasScale(1200)).toBe(1);
    expect(canvasScale(1300)).toBe(1);
    expect(canvasScale(1000)).toBeCloseTo(1000 / 1200);
    expect(canvasScale(600)).toBeCloseTo(0.5);
  });

  it("gives more than five plans distinct places that never overlap", () => {
    const places = Array.from({ length: 12 }, (_, index) => slotFor(index));
    const seen = new Set(places.map((place) => `${Math.round(place.left)},${Math.round(place.top)}`));
    expect(seen.size).toBe(places.length);
    for (let i = 0; i < places.length; i += 1) {
      for (let j = i + 1; j < places.length; j += 1) {
        const distance = Math.hypot(places[i].left - places[j].left, places[i].top - places[j].top);
        expect(distance).toBeGreaterThan(88);
      }
    }
  });

  it("starts every tendril at the core edge", () => {
    for (let slot = 0; slot < 5; slot += 1) {
      const path = tendril(slot);
      const [x, y] = path.slice(1).split(" ").map(Number);
      const distance = Math.hypot(x - 600, y - 340);
      expect(Math.round(distance)).toBe(270);
    }
  });

  it("keeps a direct project-hub button under Tools", () => {
    // The wiring lives in App.tsx's toolsArea (the same tools node the home
    // renders in its panel); pin both halves of that contract.
    const source = readFileSync(new URL("./App.tsx", import.meta.url).pathname, "utf8");
    const start = source.indexOf("const toolsArea");
    const end = source.indexOf("\n  );\n", start);
    expect(start).toBeGreaterThan(-1);
    expect(end).toBeGreaterThan(start);
    const toolsArea = source.slice(start, end);
    expect(toolsArea).toContain('onClick={() => setScreen("hub")}');
    expect(toolsArea).toContain('translate(locale, "action-hub")');

    const html = render({
      toolsOpen: true,
      tools: <button type="button">مرکز پروژه</button>,
    });
    expect(html).toContain('data-tools="open"');
    expect(html).toContain("مرکز پروژه");
  });

  it("offers the two themes in the home's tools panel", () => {
    // The home must expose the light mode the same way it exposes the
    // language: one switch in the tools panel, wired to the shell's handler.
    const html = render({ toolsOpen: true });
    const panel = html.slice(html.indexOf('data-tools="open"'));
    expect(panel).toContain("theme-switch");
    expect(panel).toContain("روشن");
    expect(panel).toContain("تیره");
  });

  it("hides the shell title and subtitle on the home and keeps the language switch under the tools", () => {
    // The home itself draws only the mockup's top bar: no shell title, no
    // subtitle, and the language switch sits in the tools panel after the
    // tools, on its own line.
    const html = render({ toolsOpen: true, tools: <button type="button">مرکز پروژه</button> });
    expect(html).not.toContain("CORE-SMART");
    expect(html).not.toContain("مرکز فرماندهی راهبردی پروژه");

    const panel = html.slice(html.indexOf('data-tools="open"'));
    expect(panel).toContain("مرکز پروژه");
    expect(panel).toContain("home-tools-language");
    expect(panel).toContain("<select");
    expect(panel).toContain("زبان");
    expect(panel).toContain("فارسی");
    expect(panel).toContain("English");
    expect(panel.indexOf("مرکز پروژه")).toBeLessThan(panel.indexOf("home-tools-language"));

    // The shell half of that contract: its header is dropped while an open
    // project reports the home or the full-page workshop; the start page gets
    // only brand + language (mockup, ADR-0035), other screens keep the header.
    const source = readFileSync(new URL("./App.tsx", import.meta.url).pathname, "utf8");
    expect(source).toContain('onHomeChange(screen === "home" || screen === "workshop")');
    expect(source).toContain("active !== null && onHome ? null : active !== null ? (");
    const header = source.slice(source.indexOf('<header className="shell-header">'));
    const headerBody = header.slice(0, header.indexOf("</header>"));
    expect(headerBody).toContain('className="language-switch"');
    expect(headerBody).toContain("app-tagline");
    expect(headerBody).toContain("language-label");
    // The home receives the shell's own handler, not a second one.
    expect(source).toContain("onLocaleChange={onLocaleChange}");
    expect(source).toContain("onLocaleChange={setLocale}");
  });

  it("keeps the + enabled in a fresh project and creates a named plan", () => {
    // A fresh project (no outline) still offers the dashed "+" and it is not
    // disabled: only an in-flight outline call (`busy`) disables it.
    const html = render();
    const add = html.match(/<button[^>]*class="home-add"[^>]*>/)?.[0] ?? "";
    expect(add).not.toBe("");
    expect(add).not.toContain("disabled");
    expect(add).toContain("aria-label=\"افزودن طرح تازه\"");

    // The click bridge, pinned end to end (the node test environment has no
    // DOM, so a real click cannot be dispatched here): the button calls
    // onAddPlan, the home receives handleAddPlan, and that handler always
    // passes a non-empty title, because the core rejects an empty one.
    const home = readFileSync(new URL("./ProjectHome.tsx", import.meta.url).pathname, "utf8");
    const addButton = home.slice(home.indexOf('className="home-add"'));
    expect(addButton.slice(0, addButton.indexOf(">"))).toContain("onClick={onAddPlan}");

    const app = readFileSync(new URL("./App.tsx", import.meta.url).pathname, "utf8");
    expect(app).toContain("onAddPlan={() => void handleAddPlan()}");
    const handler = app.slice(app.indexOf("async function handleAddPlan"));
    const body = handler.slice(0, handler.indexOf("\n  }"));
    expect(body).toContain('translate(locale, "home-plan-untitled")');
    expect(body).toContain("nextUntitledPlanTitle(");
    expect(body).toContain("outlineAddPlan(rootPath, title,");
    expect(body).not.toContain('outlineAddPlan(rootPath, "",');
  });

  it("lets clicks through the core overlay reach the buds and the +", () => {
    // The core is painted after (above) the buds and the "+" and covers the
    // whole canvas; without pointer-events it swallows their clicks (checked
    // with a headless browser: elementFromPoint over the + returned the core).
    const css = readFileSync(new URL("./styles.css", import.meta.url).pathname, "utf8");
    expect(css).toMatch(/\.home-core \{[^}]*pointer-events: none;/);
    expect(css).toMatch(/\.home-overview,\s*\.home-ideation \{\s*pointer-events: auto;/);
  });

  it("draws the core and buds from the shared theme tokens, not fixed colours", () => {
    // The home's SVG fills used to be hard-coded #ffffff/#2f6b4f (and the
    // tendrils #7fa68d), so the graph stayed light in the dark scheme.
    const home = readFileSync(new URL("./ProjectHome.tsx", import.meta.url).pathname, "utf8");
    expect(home).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(home).toContain('className="home-svg-card"');
    expect(home).toContain('className="home-svg-ivy"');
    expect(home).toContain('className="home-svg-line"');
    const css = readFileSync(new URL("./styles.css", import.meta.url).pathname, "utf8");
    expect(css).toMatch(/\.home-svg-card \{[^}]*fill: var\(--card\);/);
    expect(css).toMatch(/\.home-svg-ivy \{[^}]*fill: var\(--ivy\);/);
    expect(css).toMatch(/\.home-svg-line \{[^}]*stroke: var\(--line-strong\);/);
  });

  it("separates blocked ideation names in the current language", () => {
    const blocked = (names: string[]): IdeationView => ({
      present: [],
      missing: [],
      blocked: names,
      created: [],
    });
    const english = render({ locale: "en", ideation: blocked(["alpha", "beta"]) });
    expect(english).toContain("alpha, beta");
    expect(english).not.toContain("alpha،");

    const persian = render({ locale: "fa", ideation: blocked(["الف", "ب"]) });
    expect(persian).toContain("الف، ب");
  });
});
