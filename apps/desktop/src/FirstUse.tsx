import { translate, textDirection, type Locale } from "./i18n";
import type { RecentWorkspace } from "./generated/RecentWorkspace";
import { BidiText } from "./bidi";
import { openedDate } from "./workspace";

/**
 * The projects screen: shown whenever no project is open. Opens or adds an
 * existing project by its folder and re-opens a listed one (ADR-0016: the list
 * keeps a path hash and a name, so the folder is picked again and checked).
 */
export function FirstUse({
  locale,
  recent,
  onOpen,
  onReopen,
  onLocale,
  currentHash = null,
  mismatch = null,
}: {
  locale: Locale;
  recent: RecentWorkspace[];
  onOpen: () => void;
  onReopen?: (item: RecentWorkspace) => void;
  onLocale: (locale: Locale) => void;
  currentHash?: string | null;
  mismatch?: string | null;
}) {
  return (
    <section className="shell-status first-use projects" dir={textDirection(locale)} aria-labelledby="projects-title">
      <h2 id="projects-title">{translate(locale, "firstuse-title")}</h2>
      {mismatch ? (
        <p role="alert">
          <BidiText locale={locale} id="projects-mismatch" args={{ name: mismatch }} />
        </p>
      ) : null}

      <div className="projects-open">
        <p>{translate(locale, "projects-open-help")}</p>
        <p>{translate(locale, "firstuse-help")}</p>
        <button type="button" onClick={onOpen}>
          {translate(locale, "action-open-folder")}
        </button>
        <p>{translate(locale, "firstuse-zero")}</p>
        <p>{translate(locale, "firstuse-next")}</p>
      </div>

      <h3>{translate(locale, "projects-list")}</h3>
      {recent.length === 0 ? (
        <p>{translate(locale, "projects-empty")}</p>
      ) : (
        <>
          <p className="projects-note">{translate(locale, "projects-reopen-help")}</p>
          <ul className="projects-list">
            {recent.map((item) => (
              <li key={item.hash} className={item.hash === currentHash ? "is-current" : undefined}>
                <button
                  type="button"
                  aria-current={item.hash === currentHash ? "true" : undefined}
                  onClick={() => onReopen?.(item)}
                >
                  <BidiText locale={locale} id="projects-open-item" args={{ name: item.name }} />
                </button>{" "}
                <span className="projects-meta">
                  <BidiText
                    locale={locale}
                    id="projects-last-opened"
                    args={{ date: openedDate(item.opened_at) }}
                    dirs={{ date: "ltr" }}
                  />
                  {item.hash === currentHash ? <> · {translate(locale, "projects-current")}</> : null}
                </span>
              </li>
            ))}
          </ul>
        </>
      )}

      <label>
        {translate(locale, "language-label")}
        <select value={locale} onChange={(event) => onLocale(event.target.value as Locale)}>
          <option value="fa">{translate(locale, "language-fa")}</option>
          <option value="en">{translate(locale, "language-en")}</option>
        </select>
      </label>
    </section>
  );
}
