// Persian screen fixtures.
//
// These fixtures mirror the desktop screens with synthetic data only, so a
// before/after visual check can be rendered without a running Tauri shell.
// "after" uses the real components and the structured bidi helpers; "before"
// uses the catalogue and the plain interpolation that shipped before the
// Persian UX card, which is how the reported defects were produced.
//
// `PERSIAN_FIXTURE_OUT` writes the HTML pages used by
// scripts/persian-screenshots.sh; without it the test only renders and asserts.

import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import type { ReactElement } from "react";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { FluentBundle, FluentResource } from "@fluent/bundle";
import faSource from "../../../locales/fa/main.ftl?raw";
import enSource from "../../../locales/en/main.ftl?raw";
import { FirstUse } from "./FirstUse";
import { BoardSetupView } from "./BoardSetup";
import { BidiText } from "./bidi";
import { DiffView } from "./DiffView";
import type { OnboardReport } from "./generated/OnboardReport";
import type { TableCandidate } from "./generated/TableCandidate";
import type { Locale } from "./i18n";

type Mode = "before" | "after";
type T = (id: string, args?: Record<string, string | number>) => string;

const oldCatalogue = process.env.PERSIAN_FIXTURE_OLD_FA
  ? readFileSync(process.env.PERSIAN_FIXTURE_OLD_FA, "utf8")
  : faSource;

// `?raw` for a stylesheet is empty under the test transform, so the fixture
// reads the real file. The before images use the stylesheet that shipped then.
const currentCss = readFileSync(new URL("./styles.css", import.meta.url).pathname, "utf8");
const oldCss = process.env.PERSIAN_FIXTURE_OLD_CSS
  ? readFileSync(process.env.PERSIAN_FIXTURE_OLD_CSS, "utf8")
  : currentCss;

function translator(locale: Locale, mode: Mode): T {
  const source = locale === "en" ? enSource : mode === "before" ? oldCatalogue : faSource;
  const bundle = new FluentBundle(locale, {
    useIsolating: mode === "before",
  });
  bundle.addResource(new FluentResource(source));
  return (id, args) => {
    const message = bundle.getMessage(id);
    if (!message || message.value === null) return id;
    return bundle.formatPattern(message.value, args) ?? id;
  };
}

/** A mixed-direction value: plain text before, isolated element after. */
function V({
  mode,
  dir = "auto",
  code = false,
  children,
}: {
  mode: Mode;
  dir?: "auto" | "ltr";
  code?: boolean;
  children: string;
}) {
  if (mode === "before") return <>{children}</>;
  return (
    <bdi dir={dir} className={code ? "bidi-value bidi-code" : "bidi-value"} data-bidi={dir}>
      {children}
    </bdi>
  );
}

const candidate: TableCandidate = {
  relative: "notes/tasks.md",
  line: 12,
  ordinal: 0,
  rows: 4,
  usable: true,
  headers: ["کار", "وضعیت", "شناسه"],
  status_hint: "وضعیت",
  bound: false,
  hint_status: "وضعیت",
  hint_title: "کار",
  hint_id: "شناسه",
  reasons: ["status-exact"],
};

const report: OnboardReport = {
  has_manifest: true,
  scanned_files: 18,
  truncated: false,
  candidates: [candidate],
  frontmatter: [],
  diagnostics: [],
};

function shell(locale: Locale, children: ReactElement): ReactElement {
  return (
    <section className="shell" dir={locale === "fa" ? "rtl" : "ltr"} lang={locale}>
      {children}
    </section>
  );
}

function firstUse(mode: Mode, locale: Locale): ReactElement {
  const t = translator(locale, mode);
  if (mode === "after") {
    return shell(
      locale,
      <>
        <header className="shell-header">
          <h1>{t("app-name")}</h1>
          <p>{t("app-tagline")}</p>
        </header>
        <FirstUse
          locale={locale}
          recent={[{ name: "پروژه نمونه", hash: "3f9a2c71a55b", opened_at: 0n, remembered: false }]}
          onOpen={() => undefined}
          onLocale={() => undefined}
        />
      </>
    );
  }
  return shell(
    locale,
    <>
      <header className="shell-header">
        <h1>{t("app-name")}</h1>
        <p>{t("app-tagline")}</p>
      </header>
      <section className="shell-status first-use">
        <h2>{t("firstuse-title")}</h2>
        <p>{t("firstuse-help")}</p>
        <button type="button">{t("action-open-folder")}</button>
        <p>{t("firstuse-zero")}</p>
        <p>{t("firstuse-next")}</p>
        <label>
          {t("language-label")}
          <select defaultValue="fa">
            <option value="fa">{t("language-fa")}</option>
            <option value="en">{t("language-en")}</option>
          </select>
        </label>
        <ul>
          <li>پروژه‌های اخیر · 3f9a2c71</li>
        </ul>
      </section>
    </>
  );
}

function boardSetup(mode: Mode, locale: Locale): ReactElement {
  const t = translator(locale, mode);
  if (mode === "after") {
    return shell(
      locale,
      <>
        <h3>{t("action-board")}</h3>
        <BoardSetupView
          locale={locale}
          report={report}
          selected={candidate}
          selectedFrontmatter={null}
          titleHeader="کار"
          statusHeader="وضعیت"
          idHeader=""
          glob="**/*.md"
          titleKey=""
          previewTotal={4}
          saved={null}
          error={false}
        />
      </>
    );
  }
  return shell(
    locale,
    <>
      <h3>{t("action-board")}</h3>
      <section className="decision-form board-setup">
        <h4>{t("setup-title")}</h4>
        <p className="help">{t("setup-help-table")}</p>
        <p>
          {t("setup-count", { count: "۱" })} · {t("setup-frontmatter-count", { count: "۰" })}
        </p>
        <ul>
          <li>
            <button type="button">
              notes/tasks.md · جدول 1 · کار | وضعیت | شناسه · وضعیت: وضعیت
            </button>
          </li>
        </ul>
        <p className="help">{t("setup-help-table")}</p>
        <label>
          {t("setup-map-title")}
          <select defaultValue="کار">
            <option>کار</option>
          </select>
        </label>
        <p className="help">{t("setup-help-title")}</p>
        <label>
          {t("setup-map-status")}
          <select defaultValue="وضعیت">
            <option>وضعیت</option>
          </select>
        </label>
        <p className="help">{t("setup-help-status")}</p>
        <h4>{t("setup-preview")}</h4>
        <p className="help">{t("setup-help-preview")}</p>
        <p>{t("board-card-count", { count: "۴" })}</p>
        <button type="button">{t("setup-confirm")}</button>
      </section>
    </>
  );
}

function statusChange(mode: Mode, locale: Locale): ReactElement {
  const t = translator(locale, mode);
  return shell(
    locale,
    <section className="board">
      <h3>{t("board-title")}</h3>
      <div className="board-columns">
        <section className="board-column">
          <h4>{t("pack-col-doing")}</h4>
          <ul>
            <li>
              <article role="button" className="board-card selected" tabIndex={0}>
                <b>
                  <V mode={mode}>نوشتن راهنمای شروع</V>
                </b>{" "}
                ·{" "}
                <V mode={mode} dir="auto">
                  در حال انجام
                </V>
              </article>
            </li>
            <li>
              <article role="button" className="board-card" tabIndex={0}>
                <b>
                  <V mode={mode} dir="ltr" code>
                    notes/tasks.md
                  </V>
                </b>{" "}
                ·{" "}
                <V mode={mode} dir="auto">
                  open
                </V>
              </article>
            </li>
          </ul>
        </section>
        <section className="board-column">
          <h4>{t("pack-col-done")}</h4>
          <ul>
            <li>
              <article role="button" className="board-card" tabIndex={0}>
                <b>
                  <V mode={mode}>بازبینی پیشنهاد تغییر</V>
                </b>{" "}
                ·{" "}
                <V mode={mode} dir="auto">
                  انجام‌شده
                </V>
              </article>
            </li>
          </ul>
        </section>
      </div>
      <section className="decision-form status-form">
        <h4>{t("status-change-title")}</h4>
        <p className="help">{t("status-help-select")}</p>
        <p>
          {t("status-selected")}{" "}
          <V mode={mode}>نوشتن راهنمای شروع</V>
        </p>
        <label>
          {t("status-new-value")}
          <select defaultValue="done">
            <option value="">{t("status-choose")}</option>
            <option value="open">open</option>
            <option value="done">done</option>
          </select>
        </label>
        <p className="help">{t("status-help-value")}</p>
        <label>
          {t("status-reason")}
          <textarea defaultValue="کار تمام شد و در جلسه بازبینی تأیید شد." />
        </label>
        <p className="help">{t("status-help-reason")}</p>
        <h4>{t("status-preview")}</h4>
        {mode === "before" ? (
          <div className="diff" dir="ltr">
            <p className="diff-removed">- | نوشتن راهنمای شروع | در حال انجام |</p>
            <p className="diff-added">+ | نوشتن راهنمای شروع | انجام‌شده |</p>
          </div>
        ) : (
          <DiffView
            before={"| نوشتن راهنمای شروع | در حال انجام |"}
            after={"| نوشتن راهنمای شروع | انجام‌شده |"}
            live
          />
        )}
        <p className="help">{t("status-help-preview")}</p>
        <button type="button">{t("status-create-proposal")}</button>
      </section>
    </section>
  );
}

function review(mode: Mode, locale: Locale): ReactElement {
  const t = translator(locale, mode);
  return shell(
    locale,
    <section className="review-queue">
      <h3>{t("review-title")}</h3>
      <p role="status" className="approval-confirmation">
        {mode === "before" ? (
          t("approve-confirmation", { file: "control/tasks.md", value: "انجام‌شده" })
        ) : (
          <BidiText
            locale={locale}
            id="approve-confirmation"
            args={{ file: "control/tasks.md", value: "انجام‌شده" }}
            dirs={{ file: "ltr" }}
          />
        )}
      </p>
      <h4>{t("review-proposals")}</h4>
      <ul>
        <li>
          <V mode={mode} dir="ltr" code>
            3f9a2c71
          </V>{" "}
          ·{" "}
          <V mode={mode} dir="ltr" code>
            notes/tasks.md
          </V>{" "}
          · {t("status-pending")} · {t("origin-ai")} · {t("review-reason")}:{" "}
          <V mode={mode}>کار تمام شد</V>
        </li>
        <li>
          <V mode={mode} dir="ltr" code>
            a71c5b02
          </V>{" "}
          ·{" "}
          <V mode={mode} dir="ltr" code>
            control/plan.md
          </V>{" "}
          · {t("status-applied")} · {t("origin-human")} · {t("review-reason")}:{" "}
          <V mode={mode}>طرح به‌روز شد</V>
        </li>
        <li>
          <V mode={mode} dir="ltr" code>
            b02d9e41
          </V>{" "}
          ·{" "}
          <V mode={mode} dir="ltr" code>
            notes/notes.md
          </V>{" "}
          · {t("status-stale")} · {t("origin-ai")}
        </li>
      </ul>
      <h4>{t("review-audit")}</h4>
      <ul>
        <li>
          {t("audit-proposed")} ·{" "}
          <V mode={mode} dir="ltr" code>
            3f9a2c71
          </V>{" "}
          · {t("origin-ai")}
        </li>
        <li>
          {t("audit-applied")} ·{" "}
          <V mode={mode} dir="ltr" code>
            a71c5b02
          </V>{" "}
          · {t("origin-human")}
        </li>
      </ul>
    </section>
  );
}

const screens: Array<{
  name: string;
  render: (mode: Mode, locale: Locale) => ReactElement;
}> = [
  { name: "01-first-use", render: firstUse },
  { name: "02-board-setup", render: boardSetup },
  { name: "03-status-change", render: statusChange },
  { name: "04-review", render: review },
];

function page(body: string, locale: Locale, mode: Mode): string {
  const dir = locale === "fa" ? "rtl" : "ltr";
  const css = mode === "before" ? oldCss : currentCss;
  return `<!doctype html>
<html lang="${locale}" dir="${dir}">
<head><meta charset="utf-8"><title>CORE-SMART — Persian UX check</title>
<style>${css}
body { padding-block: 1.5rem; }
</style></head>
<body>${body}</body>
</html>`;
}

describe("Persian screen fixtures", () => {
  it("renders every fixture with isolated values", () => {
    for (const screen of screens) {
      const html = renderToStaticMarkup(screen.render("after", "fa"));
      expect(html).toContain('dir="rtl"');
      expect(html.length).toBeGreaterThan(200);
    }
    expect(renderToStaticMarkup(statusChange("after", "fa"))).toContain('dir="ltr"');
    expect(renderToStaticMarkup(review("after", "fa"))).toContain('class="bidi-value');
  });

  it("renders the English baseline left to right", () => {
    const html = renderToStaticMarkup(review("after", "en"));
    expect(html).toContain('dir="ltr"');
    expect(html).toContain("Review changes");
  });

  it("writes the screenshot pages when asked", () => {
    const out = process.env.PERSIAN_FIXTURE_OUT;
    if (!out) return;
    const modes: Mode[] = process.env.PERSIAN_FIXTURE_BEFORE === "1" ? ["before"] : ["after"];
    for (const mode of modes) {
      for (const locale of ["fa", "en"] as Locale[]) {
        mkdirSync(join(out, locale), { recursive: true });
        for (const screen of screens) {
          const html = page(renderToStaticMarkup(screen.render(mode, locale)), locale, mode);
          writeFileSync(join(out, locale, `${screen.name}.html`), html);
        }
      }
    }
  });
});
