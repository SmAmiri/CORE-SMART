import { useState } from "react";
import { translate, textDirection, type Locale } from "./i18n";
import type { RecentWorkspace } from "./generated/RecentWorkspace";
import { BidiText, PathValue } from "./bidi";
import { openedDate, type ProjectErrorCode } from "./workspace";

/** A listed project that could not be opened, and why. */
export type ProjectProblem =
  | { kind: "mismatch"; item: RecentWorkspace }
  | { kind: "missing"; item: RecentWorkspace };

export type NewProjectRequest = { parent: string; name: string; remember: boolean };

/**
 * The projects screen, shown whenever no project is open (ADR-0029): open or
 * add an existing project, re-open a listed one (by its remembered folder, or
 * by picking the folder again), forget a remembered folder, re-link a moved
 * project and create a new one.
 */
export function FirstUse({
  locale,
  recent,
  onOpen,
  onReopen,
  onForget,
  onRelink,
  onChooseParent,
  onCreate,
  onLocale,
  problem = null,
  error = null,
  parent = null,
  busy = false,
}: {
  locale: Locale;
  recent: RecentWorkspace[];
  onOpen: () => void;
  onReopen?: (item: RecentWorkspace) => void;
  onForget?: (item: RecentWorkspace) => void;
  onRelink?: (item: RecentWorkspace) => void;
  onChooseParent?: () => void;
  onCreate?: (request: NewProjectRequest) => void;
  onLocale: (locale: Locale) => void;
  problem?: ProjectProblem | null;
  error?: ProjectErrorCode | null;
  parent?: string | null;
  busy?: boolean;
}) {
  const [name, setName] = useState("");
  const [remember, setRemember] = useState(false);
  const canCreate = Boolean(parent) && name.trim().length > 0 && !busy;
  return (
    <section className="shell-status first-use projects" dir={textDirection(locale)} aria-labelledby="projects-title">
      <h2 id="projects-title">{translate(locale, "firstuse-title")}</h2>
      {problem?.kind === "mismatch" ? (
        <p role="alert">
          <BidiText locale={locale} id="projects-mismatch" args={{ name: problem.item.name }} />
        </p>
      ) : null}
      {problem?.kind === "missing" ? (
        <p role="alert">
          <BidiText locale={locale} id="projects-missing" args={{ name: problem.item.name }} />{" "}
          <button type="button" onClick={() => onRelink?.(problem.item)}>
            {translate(locale, "projects-relink")}
          </button>
        </p>
      ) : null}
      {error ? <p role="alert">{translate(locale, `project-error-${error}`)}</p> : null}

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
              <li key={item.hash}>
                <button type="button" onClick={() => onReopen?.(item)}>
                  <BidiText locale={locale} id="projects-open-item" args={{ name: item.name }} />
                </button>{" "}
                <span className="projects-meta">
                  <BidiText
                    locale={locale}
                    id="projects-last-opened"
                    args={{ date: openedDate(item.opened_at) }}
                    dirs={{ date: "ltr" }}
                  />
                  {item.remembered ? <> · {translate(locale, "projects-remembered")}</> : null}
                </span>
                {item.remembered ? (
                  <button type="button" className="projects-secondary" onClick={() => onForget?.(item)}>
                    {translate(locale, "projects-forget")}
                  </button>
                ) : null}
              </li>
            ))}
          </ul>
        </>
      )}

      <h3>{translate(locale, "projects-new")}</h3>
      <form
        className="projects-new"
        onSubmit={(event) => {
          event.preventDefault();
          if (canCreate && parent) onCreate?.({ parent, name: name.trim(), remember });
        }}
      >
        <p>{translate(locale, "projects-new-help")}</p>
        <label>
          {translate(locale, "projects-new-name")}
          <input dir="auto" value={name} onChange={(event) => setName(event.target.value)} />
        </label>
        <p>
          {translate(locale, "projects-new-location")}:{" "}
          {parent ? <PathValue>{parent}</PathValue> : null}{" "}
          <button type="button" onClick={onChooseParent}>
            {translate(locale, "projects-new-choose")}
          </button>
        </p>
        <label>
          <input type="checkbox" checked={remember} onChange={(event) => setRemember(event.target.checked)} />
          {translate(locale, "projects-new-remember")}
        </label>
        <button type="submit" disabled={!canCreate}>
          {translate(locale, "projects-new-create")}
        </button>
      </form>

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
